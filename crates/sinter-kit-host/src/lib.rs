//! Capa host de Sinter Kit: un instrumento, cinco salidas.
//!
//! El instrumento implementa [`ExportableInstrument`] una vez; los
//! adaptadores lo exportan a standalone (cpal + midir + ventana
//! wgpu), CLAP y VST3 (nice-plug), web/WASM (wasm-bindgen + panel
//! Canvas2D) y Android (Activity Java + AudioTrack + Canvas vía
//! JNI, sin NDK). Sin features solo vive el contrato: el
//! instrumento no paga dependencias de host que no usa.
//!
//! Convención de proyecto exportable: la librería del instrumento
//! expone `pub type Instrument = ...`, `PANEL_YAML` y `THEME_YAML`;
//! la CLI `sinter-kit` genera el shim de cada formato a partir de eso.

// Sin unsafe salvo la impl de `Params` de nice-plug (trait unsafe por
// diseño: punteros a parámetros dentro de un Arc), acotada en plugin.rs.

#[cfg(feature = "android")]
pub mod android;
pub mod midi;
#[cfg(feature = "plugin")]
pub mod plugin;
#[cfg(any(feature = "standalone", feature = "android"))]
pub(crate) mod ring;
#[cfg(feature = "standalone")]
pub mod standalone;
#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub mod web;

/// Metadatos del instrumento: identidad en cada formato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstrumentMeta {
    pub name: &'static str,
    pub vendor: &'static str,
    pub version: &'static str,
    pub url: &'static str,
    pub email: &'static str,
    /// ID CLAP en notación de dominio inverso: `com.vendor.instrumento`.
    pub clap_id: &'static str,
    /// ID de clase VST3, 16 bytes únicos por instrumento.
    pub vst3_id: [u8; 16],
    pub description: &'static str,
}

/// Parámetro expuesto al host: ID estable, nombre, rango y defecto.
///
/// El `id` nunca cambia entre versiones: los DAW lo usan para
/// automatización y estado. El valor viaja en unidades físicas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostParam {
    pub id: &'static str,
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: &'static str,
    /// Escala logarítmica (frecuencias, tiempos).
    pub logarithmic: bool,
}

impl HostParam {
    #[must_use]
    pub const fn normalized(id: &'static str, name: &'static str, default: f32) -> Self {
        Self {
            id,
            name,
            min: 0.0,
            max: 1.0,
            default,
            unit: "",
            logarithmic: false,
        }
    }

    #[must_use]
    pub const fn with_range(
        id: &'static str,
        name: &'static str,
        min: f32,
        max: f32,
        default: f32,
        unit: &'static str,
    ) -> Self {
        Self {
            id,
            name,
            min,
            max,
            default,
            unit,
            logarithmic: false,
        }
    }

    /// Valor acotado al rango declarado.
    #[must_use]
    pub fn clamp(&self, value: f32) -> f32 {
        if value.is_finite() {
            value.clamp(self.min, self.max)
        } else {
            self.default
        }
    }

    /// Posición normalizada 0..=1 (panel) → valor físico.
    /// Logarítmica si `logarithmic` y `min > 0`; lineal en el resto.
    #[must_use]
    pub fn from_normalized(&self, normalized: f32) -> f32 {
        let n = if normalized.is_finite() {
            normalized.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if self.logarithmic && self.min > 0.0 && self.max > self.min {
            self.min * (self.max / self.min).powf(n)
        } else {
            self.min + (self.max - self.min) * n
        }
    }

    /// Valor físico → posición normalizada 0..=1 (panel).
    #[must_use]
    pub fn to_normalized(&self, value: f32) -> f32 {
        let v = self.clamp(value);
        let n = if self.logarithmic && self.min > 0.0 && self.max > self.min {
            (v / self.min).ln() / (self.max / self.min).ln()
        } else if (self.max - self.min).abs() > f32::EPSILON {
            (v - self.min) / (self.max - self.min)
        } else {
            0.0
        };
        if n.is_finite() {
            n.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// Evento de entrada con posición dentro del bloque.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HostEvent {
    NoteOn {
        timing: u32,
        channel: u8,
        note: u8,
        velocity: f32,
    },
    NoteOff {
        timing: u32,
        channel: u8,
        note: u8,
        velocity: f32,
    },
    ControlChange {
        timing: u32,
        channel: u8,
        controller: u8,
        value: f32,
    },
    PitchBend {
        timing: u32,
        channel: u8,
        /// -1..=1, 0 es centro.
        value: f32,
    },
    ChannelPressure {
        timing: u32,
        channel: u8,
        value: f32,
    },
}

impl HostEvent {
    #[must_use]
    pub fn timing(&self) -> u32 {
        match *self {
            Self::NoteOn { timing, .. }
            | Self::NoteOff { timing, .. }
            | Self::ControlChange { timing, .. }
            | Self::PitchBend { timing, .. }
            | Self::ChannelPressure { timing, .. } => timing,
        }
    }
}

/// Instrumento exportable: el contrato único de la capa host.
///
/// `process` corre en el hilo de audio: nada de asignar, bloquear,
/// E/S ni panics. La salida se sobrescribe (no se suma): el host ya
/// copió la entrada si el instrumento la consume. Parámetros y
/// estado se aplican con snap, sin rampa, al cargar preset/estado.
pub trait ExportableInstrument: Default + Send + 'static {
    const META: InstrumentMeta;
    const PARAMS: &'static [HostParam];
    /// `true` si consume audio de entrada (efecto); `false` si es
    /// generador/instrumento puro.
    const AUDIO_INPUT: bool = false;
    /// Panel declarado (YAML del SDK) para las carcasas con ventana:
    /// editor gráfico del plugin y standalone. `None` = sin panel; el
    /// DAW muestra su UI genérica. El binding de cada componente es
    /// el `id` del parámetro host que controla.
    const PANEL_YAML: Option<&'static str> = None;
    /// Tema del panel; `None` = tema por nombre del propio panel.
    const THEME_YAML: Option<&'static str> = None;

    /// Prepara para sample rate y bloque máximo: aquí se preasigna.
    fn prepare(&mut self, _sample_rate: f32, _max_block: usize) {}

    /// Procesa un bloque estéreo sobrescribiendo `output_l/r`.
    #[allow(clippy::too_many_arguments)]
    fn process(
        &mut self,
        input_l: &[f32],
        input_r: &[f32],
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[HostEvent],
        sample_rate: f32,
    );

    /// Establece un parámetro por índice, en unidades físicas.
    fn set_param(&mut self, index: usize, value: f32);
    /// Valor actual de un parámetro por índice.
    fn get_param(&self, index: usize) -> f32;

    /// Estado extra más allá de los parámetros (vacío por defecto).
    /// Los hosts guardan los parámetros por su cuenta; esto es para
    /// lo que no cabe en un parámetro (tablas, muestras, documento).
    fn save_state(&self) -> Vec<u8> {
        Vec::new()
    }

    /// Restaura el estado de [`Self::save_state`]. `false` si el blob
    /// no es válido; el instrumento queda como estaba.
    fn load_state(&mut self, _state: &[u8]) -> bool {
        true
    }

    /// Silencia voces y limpia estado de render.
    fn reset(&mut self) {}

    /// Feedback instrumento → panel por binding: `(valor, aux)`
    /// normalizados, p. ej. playhead de un secuenciador en `aux` o
    /// LED resincronizados tras cargar un patrón. `None` = el panel
    /// manda. Lo consultan las carcasas con panel (Android) al
    /// repintar; nunca en el hilo de audio.
    fn panel_feedback(&self, _binding: &str) -> Option<(f32, f32)> {
        None
    }

    /// Latencia que introduce, en muestras.
    fn latency_samples(&self) -> u32 {
        0
    }
}

/// Render offline de verificación: una nota, pico y RMS medidos.
///
/// Es la prueba de que el instrumento suena sin DAW, GPU ni tarjeta:
/// la usan los tests y la CLI tras compilar cada formato.
pub fn render_check<I: ExportableInstrument>(sample_rate: f32) -> (f32, f32) {
    let mut instrument = I::default();
    instrument.prepare(sample_rate, 512);
    let total = sample_rate as usize;
    let (mut peak, mut sum_sq) = (0.0f32, 0.0f32);
    let mut pos = 0;
    while pos < total {
        let n = 512.min(total - pos);
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        let silence = vec![0.0f32; n];
        let mut events = Vec::new();
        if pos == 0 {
            events.push(HostEvent::NoteOn {
                timing: 0,
                channel: 0,
                note: 69,
                velocity: 0.9,
            });
        }
        if pos + n >= total / 2 && pos < total / 2 {
            events.push(HostEvent::NoteOff {
                timing: (total / 2 - pos) as u32,
                channel: 0,
                note: 69,
                velocity: 0.0,
            });
        }
        instrument.process(&silence, &silence, &mut l, &mut r, &events, sample_rate);
        for s in &l {
            peak = peak.max(s.abs());
            sum_sq += s * s;
        }
        pos += n;
    }
    (peak, (sum_sq / total as f32).sqrt())
}
