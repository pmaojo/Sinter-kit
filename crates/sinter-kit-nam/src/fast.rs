//! Backend rápido por defecto (feature `fast`, en `default`):
//! NeuralAmpModeler-rs 5.0 (Apache-2.0), medido 3,8-22x más rápido
//! que el motor propio en A2 con correlación 1,0. Solo se compila
//! donde corre —aarch64 (NEON) o x86_64 con AVX2 (x86-64-v3)—; en
//! WASM/Android/x86 genérico, o con `--no-default-features`, manda
//! automáticamente el motor propio portable ([`crate::NamAmp`]).
//!
//! Nota verificada en 5.0.0: `update_weights_crossfaded` existe solo en
//! el A2 dinámico del crate, no en el `StaticModel` que devuelve su
//! cargador; aquí no se promete hasta que el crate lo exponga ahí.

use neural_amp_modeler_rs::models::NamModel;
use neural_amp_modeler_rs::prelude::{ChannelMode, LoadedModelPair, ModelLoader};

use crate::{NamError, Result};

/// Amplificador NAM con el motor NeuralAmpModeler-rs. Misma forma de uso
/// que [`crate::NamAmp`]: efecto mono in-place, sin asignar al procesar.
pub struct FastNamAmp {
    pair: LoadedModelPair,
    /// Fuente retenida para `reset` (el crate no expone reset).
    source: (Vec<u8>, String),
    input_gain_db: f32,
    output_gain_db: f32,
    bypass: bool,
    scratch: Vec<f32>,
}

fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

impl FastNamAmp {
    pub fn from_path(path: &std::path::Path) -> Result<Self> {
        let bytes = std::fs::read(path)?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "model.nam".into());
        Self::from_bytes(&bytes, &name)
    }

    pub fn from_bytes(bytes: &[u8], name: &str) -> Result<Self> {
        let pair = ModelLoader::from_bytes_named(bytes, name)
            .channel_mode(ChannelMode::Mono)
            .load_with_system_capture()
            .map_err(|e| NamError::Invalid(format!("NeuralAmpModeler-rs: {e}")))?;
        Self::from_pair(pair, (bytes.to_vec(), name.to_string()))
    }

    fn from_pair(pair: LoadedModelPair, source: (Vec<u8>, String)) -> Result<Self> {
        if pair.mono().is_none() {
            return Err(NamError::Invalid("sin modelo mono".into()));
        }
        Ok(Self {
            pair,
            source,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            bypass: false,
            scratch: vec![0.0; 8192],
        })
    }

    pub fn architecture(&self) -> &str {
        &self.pair.architecture
    }
    pub fn sample_rate(&self) -> u32 {
        self.pair.sample_rate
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

    /// Estado limpio recargando el modelo desde la fuente retenida.
    /// Asigna: es operación de control, no de bloque de audio.
    pub fn reset(&mut self) {
        if let Ok(fresh) = Self::from_bytes(&self.source.0, &self.source.1) {
            let (gi, go, bypass) = (self.input_gain_db, self.output_gain_db, self.bypass);
            *self = fresh;
            self.input_gain_db = gi;
            self.output_gain_db = go;
            self.bypass = bypass;
        }
    }

    /// Efecto mono in-place. Sin asignaciones: scratch preasignado.
    pub fn process_in_place(&mut self, buffer: &mut [f32]) {
        if self.bypass {
            return;
        }
        let (gi, go) = (
            db_to_gain(self.input_gain_db),
            db_to_gain(self.output_gain_db),
        );
        let Self { pair, scratch, .. } = self;
        let Some(model) = pair.left_mut() else {
            return;
        };
        for chunk in buffer.chunks_mut(scratch.len()) {
            let n = chunk.len();
            for (dst, src) in scratch.iter_mut().zip(chunk.iter()) {
                *dst = src * gi;
            }
            // process(input, output) con buffers distintos: salida al chunk.
            let input = &scratch[..n];
            model.process(input, chunk);
            for sample in chunk.iter_mut() {
                *sample *= go;
            }
        }
    }
}
