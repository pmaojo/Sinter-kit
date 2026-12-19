//! NAM (Neural Amp Modeler) para Sinter Kit: carga modelos `.nam` e
//! infiere en tiempo real sin asignar en el bloque de audio.
//!
//! Soportado, verificado con los modelos locales reales: **WaveNet**
//! (incluida la forma A2/A2-Lite de 23 capas LeakyReLU), **SlimmableContainer**
//! (elige submodelo por calidad) y **LSTM**. No soportado: ConvNet, Linear,
//! FiLM activo, convoluciones agrupadas, post-stack head y gating blended;
//! el cargador lo dice con error claro en vez de sonar mal en silencio.

mod conv;
mod error;
mod lstm;
mod wavenet;

pub use error::{NamError, Result};

use lstm::Lstm;
use serde_json::Value;
use sinter_kit_synth_api::{AudioInput, EngineEvent, ParamDescriptor, Parameterized, SynthEngine};
use wavenet::WaveNet;

enum Model {
    WaveNet(WaveNet),
    Lstm(Lstm),
}

impl Model {
    fn process_block(&mut self, input: &[f32], out: &mut [f32]) {
        match self {
            Self::WaveNet(m) => m.process_block(input, out),
            Self::Lstm(m) => {
                for (i, o) in input.iter().zip(out.iter_mut()) {
                    *o = m.process_sample(*i);
                }
            }
        }
    }
    fn reset(&mut self) {
        match self {
            Self::WaveNet(m) => m.reset(),
            Self::Lstm(m) => m.reset(),
        }
    }
}

/// Metadatos del modelo tal como vienen en el `.nam`.
#[derive(Debug, Clone, Default)]
pub struct NamMetadata {
    pub name: String,
    pub architecture: String,
    pub sample_rate: f32,
    pub loudness_db: Option<f32>,
    pub gain: Option<f32>,
}

/// Amplificador NAM como efecto del SDK: `process_in_place` para el grafo,
/// y `SynthEngine` + `AudioInput` para el motor fino.
pub struct NamAmp {
    model: Model,
    metadata: NamMetadata,
    input_gain_db: f32,
    output_gain_db: f32,
    bypass: bool,
    fed: Vec<f32>,
    fed_len: usize,
}

const PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor::with_range("Input Gain", -24.0, 24.0, 0.0, "dB"),
    ParamDescriptor::with_range("Output Gain", -24.0, 24.0, 0.0, "dB"),
    ParamDescriptor::with_range("Bypass", 0.0, 1.0, 0.0, ""),
];

fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

impl NamAmp {
    /// Carga desde el texto JSON de un `.nam`. `quality` 0..=1 elige el
    /// submodelo en SlimmableContainer (0 = ligero, 1 = completo).
    pub fn from_json(json: &str, quality: f32) -> Result<Self> {
        let root: Value = serde_json::from_str(json)?;
        Self::from_value(&root, quality)
    }

    pub fn from_path(path: &std::path::Path, quality: f32) -> Result<Self> {
        Self::from_json(&std::fs::read_to_string(path)?, quality)
    }

    fn from_value(root: &Value, quality: f32) -> Result<Self> {
        let arch = root
            .get("architecture")
            .and_then(Value::as_str)
            .ok_or_else(|| NamError::Invalid("falta architecture".into()))?;
        if arch == "SlimmableContainer" {
            let subs = root["config"]["submodels"]
                .as_array()
                .ok_or_else(|| NamError::Invalid("faltan submodels".into()))?;
            let chosen = subs
                .iter()
                .find(|s| {
                    s.get("max_value").and_then(Value::as_f64).unwrap_or(1.0)
                        >= f64::from(quality.clamp(0.0, 1.0))
                })
                .or_else(|| subs.last())
                .ok_or_else(|| NamError::Invalid("submodels vacío".into()))?;
            let mut amp = Self::from_value(&chosen["model"], quality)?;
            amp.metadata.architecture = format!("SlimmableContainer/{}", amp.metadata.architecture);
            if let Some(name) = root["metadata"]["name"].as_str() {
                amp.metadata.name = name.to_string();
            }
            amp.metadata.sample_rate = root
                .get("sample_rate")
                .and_then(Value::as_f64)
                .unwrap_or(48_000.0) as f32;
            return Ok(amp);
        }
        let weights: Vec<f32> = root["weights"]
            .as_array()
            .ok_or_else(|| NamError::Invalid("faltan weights".into()))?
            .iter()
            .filter_map(Value::as_f64)
            .map(|w| w as f32)
            .collect();
        let model = match arch {
            "WaveNet" => Model::WaveNet(WaveNet::parse(&root["config"], &weights)?),
            "LSTM" => Model::Lstm(Lstm::parse(&root["config"], &weights)?),
            other => return Err(NamError::Unsupported(format!("arquitectura {other}"))),
        };
        let meta = &root["metadata"];
        Ok(Self {
            model,
            metadata: NamMetadata {
                name: meta["name"].as_str().unwrap_or("NAM").to_string(),
                architecture: arch.to_string(),
                sample_rate: root
                    .get("sample_rate")
                    .and_then(Value::as_f64)
                    .unwrap_or(48_000.0) as f32,
                loudness_db: meta["loudness"].as_f64().map(|v| v as f32),
                gain: meta["gain"].as_f64().map(|v| v as f32),
            },
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            bypass: false,
            fed: Vec::new(),
            fed_len: 0,
        })
    }

    pub fn metadata(&self) -> &NamMetadata {
        &self.metadata
    }
    pub fn set_input_gain_db(&mut self, db: f32) {
        self.input_gain_db = db.clamp(-24.0, 24.0);
    }
    pub fn set_output_gain_db(&mut self, db: f32) {
        self.output_gain_db = db.clamp(-24.0, 24.0);
    }
    pub fn set_bypass(&mut self, bypass: bool) {
        self.bypass = bypass;
    }
    /// Muestras de historia que el modelo necesita para asentarse.
    pub fn receptive_field(&self) -> usize {
        match &self.model {
            Model::WaveNet(m) => m.receptive_field(),
            Model::Lstm(_) => 0,
        }
    }

    /// Efecto mono in-place. Sin asignaciones: todo el estado vive en el modelo.
    pub fn process_in_place(&mut self, buffer: &mut [f32]) {
        if self.bypass {
            return;
        }
        let (gi, go) = (
            db_to_gain(self.input_gain_db),
            db_to_gain(self.output_gain_db),
        );
        let mut input = [0.0f32; 256];
        for chunk in buffer.chunks_mut(256) {
            for (dst, src) in input.iter_mut().zip(chunk.iter()) {
                *dst = src * gi;
            }
            let n = chunk.len();
            self.model.process_block(&input[..n], chunk);
            for sample in chunk.iter_mut() {
                *sample *= go;
            }
        }
    }
}

impl SynthEngine for NamAmp {
    fn prepare(&mut self, _sample_rate: f32, max_block_size: usize) {
        self.fed.resize(max_block_size, 0.0);
        self.fed_len = 0;
    }
    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        _events: &[EngineEvent],
        _sample_rate: f32,
    ) {
        let n = output_l.len().min(self.fed_len);
        let mut mono = [0.0f32; 8192];
        let n = n.min(mono.len());
        mono[..n].copy_from_slice(&self.fed[..n]);
        self.process_in_place(&mut mono[..n]);
        for i in 0..n {
            output_l[i] += mono[i];
            if i < output_r.len() {
                output_r[i] += mono[i];
            }
        }
        self.fed_len = 0;
    }
    fn note_on(&mut self, _note: u8, _velocity: f32) {}
    fn note_off(&mut self, _note: u8) {}
    fn reset(&mut self) {
        self.model.reset();
        self.fed_len = 0;
    }
    fn name(&self) -> &str {
        &self.metadata.name
    }
}

impl AudioInput for NamAmp {
    fn feed_input(&mut self, input_l: &[f32], _input_r: &[f32]) {
        let n = input_l.len().min(self.fed.len());
        self.fed[..n].copy_from_slice(&input_l[..n]);
        self.fed_len = n;
    }
}

impl Parameterized for NamAmp {
    fn params(&self) -> &[ParamDescriptor] {
        PARAMS
    }
    fn set_param(&mut self, idx: u16, value: f32) {
        match idx {
            0 => self.set_input_gain_db(value),
            1 => self.set_output_gain_db(value),
            2 => self.set_bypass(value >= 0.5),
            _ => {}
        }
    }
    fn get_param(&self, idx: u16) -> f32 {
        match idx {
            0 => self.input_gain_db,
            1 => self.output_gain_db,
            2 => f32::from(u8::from(self.bypass)),
            _ => 0.0,
        }
    }
}
