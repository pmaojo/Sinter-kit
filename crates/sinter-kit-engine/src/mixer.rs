//! Primitivas de mezcla en tiempo real: `ChannelStrip`, `AuxBus` y `MasterBus`.

use crate::insert::InsertChain;
use crate::level_meter::LevelMeter;
use crate::pdc::DelayLine;
use std::f32::consts::FRAC_PI_4;
use std::sync::Arc;

/// Número fijo de buses auxiliares (envíos/retornos) por estudio.
pub const MAX_AUX_BUSES: usize = 4;

/// Canal de mezcla: ganancia lineal, paneo de potencia constante, mute/solo y envíos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelStrip {
    /// Ganancia lineal (`1.0` = 0 dB).
    pub gain: f32,
    /// Paneo `-1.0` (izquierda) .. `0.0` (centro) .. `1.0` (derecha).
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    /// Niveles lineales de envío a cada bus auxiliar (`0.0..=1.0`).
    pub sends: [f32; MAX_AUX_BUSES],
}

impl Default for ChannelStrip {
    fn default() -> Self {
        Self {
            gain: 1.0,
            pan: 0.0,
            mute: false,
            solo: false,
            sends: [0.0; MAX_AUX_BUSES],
        }
    }
}

impl ChannelStrip {
    /// Calcula `(gain_l, gain_r)` efectivos aplicando ley de potencia constante
    /// y la semántica estándar de mute/solo.
    #[inline]
    #[must_use]
    pub fn effective_gains(&self, any_solo: bool) -> (f32, f32) {
        if self.mute || (any_solo && !self.solo) {
            return (0.0, 0.0);
        }
        let g = if self.gain.is_finite() {
            self.gain.max(0.0)
        } else {
            0.0
        };
        let p = self.pan.clamp(-1.0, 1.0);
        // Ley de potencia constante normalizada: en p=0 ambos canales dan 1.0.
        let angle = (p + 1.0) * FRAC_PI_4;
        let norm = std::f32::consts::SQRT_2;
        (g * angle.cos() * norm, g * angle.sin() * norm)
    }
}

/// Bus auxiliar (retorno de efectos como reverb/delay) con insertos, PDC y medidor.
pub struct AuxBus {
    pub name: String,
    pub strip: ChannelStrip,
    pub inserts: InsertChain,
    pub meter: Arc<LevelMeter>,
    pub(crate) buf_l: Vec<f32>,
    pub(crate) buf_r: Vec<f32>,
    pub(crate) pdc: DelayLine,
}

impl AuxBus {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            strip: ChannelStrip::default(),
            inserts: InsertChain::new(),
            meter: Arc::new(LevelMeter::new()),
            buf_l: Vec::new(),
            buf_r: Vec::new(),
            pdc: DelayLine::default(),
        }
    }

    pub fn prepare(&mut self, sample_rate: f32, max_block_size: usize) {
        self.buf_l = vec![0.0; max_block_size];
        self.buf_r = vec![0.0; max_block_size];
        self.inserts.prepare(sample_rate, max_block_size);
        self.pdc.reset();
    }

    pub fn reset(&mut self) {
        self.buf_l.fill(0.0);
        self.buf_r.fill(0.0);
        self.inserts.reset();
        self.pdc.reset();
    }
}

/// Bus master con cadena de insertos, ganancia final, PDC de mezcla seca y medidor.
pub struct MasterBus {
    pub gain: f32,
    pub inserts: InsertChain,
    pub meter: Arc<LevelMeter>,
    pub(crate) dry_pdc: DelayLine,
}

impl Default for MasterBus {
    fn default() -> Self {
        Self {
            gain: 1.0,
            inserts: InsertChain::new(),
            meter: Arc::new(LevelMeter::new()),
            dry_pdc: DelayLine::default(),
        }
    }
}

impl MasterBus {
    pub fn prepare(&mut self, sample_rate: f32, max_block_size: usize) {
        self.inserts.prepare(sample_rate, max_block_size);
        self.dry_pdc.reset();
    }

    pub fn reset(&mut self) {
        self.inserts.reset();
        self.dry_pdc.reset();
    }
}

/// Suma `src` escalado por `(gl, gr)` sobre `dst` en los primeros `frames` samples.
#[inline]
pub(crate) fn mix_scaled(
    dst_l: &mut [f32],
    dst_r: &mut [f32],
    src_l: &[f32],
    src_r: &[f32],
    gl: f32,
    gr: f32,
    frames: usize,
) {
    for i in 0..frames {
        dst_l[i] += src_l[i] * gl;
        dst_r[i] += src_r[i] * gr;
    }
}
