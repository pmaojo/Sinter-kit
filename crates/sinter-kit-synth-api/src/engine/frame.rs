/// Comprueba en compilaciones debug que el par de búfers estéreo tiene idéntica longitud.
/// No tiene costo en builds `--release`.
#[inline]
pub fn debug_assert_stereo_pair(output_l: &[f32], output_r: &[f32]) {
    debug_assert_eq!(
        output_l.len(),
        output_r.len(),
        "Los búfers de audio estéreo (izquierdo y derecho) deben tener la misma longitud"
    );
}

/// Muestra PCM estéreo en formato `f32` independiente del hardware.
///
/// Los backends convierten este formato común al formato nativo de su DAC/DMA.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StereoFrame {
    /// Canal izquierdo normalizado en `[-1.0, 1.0]`.
    pub l: f32,
    /// Canal derecho normalizado en `[-1.0, 1.0]`.
    pub r: f32,
}

impl StereoFrame {
    /// Silencio estéreo `(0.0, 0.0)`.
    pub const ZERO: Self = Self { l: 0.0, r: 0.0 };

    /// Construye un frame estéreo a partir de sus canales izquierdo y derecho.
    #[inline]
    #[must_use]
    pub const fn new(l: f32, r: f32) -> Self {
        Self { l, r }
    }

    /// Convierte el frame normalizado `[-1.0, 1.0]` a PCM firmado de 24 bits alineado en `i32`
    /// .
    #[inline]
    #[must_use]
    pub fn to_i24_pair(self) -> [i32; 2] {
        const SCALE: f32 = 8_388_607.0; // (1 << 23) - 1
        [
            (self.l.clamp(-1.0, 1.0) * SCALE) as i32,
            (self.r.clamp(-1.0, 1.0) * SCALE) as i32,
        ]
    }
}

/// Abstracción de instrumento DSP independiente del hardware y apta para entornos sin `std`.
///
/// Permite ejecutar el mismo instrumento en escritorio y en objetivos
/// embebidos mediante un adaptador fino.
pub trait AudioInstrument {
    /// Dispara una nota MIDI (`0..=127`) con velocidad MIDI (`0..=127`).
    fn note_on(&mut self, note: u8, velocity: u8);

    /// Libera una nota MIDI (`0..=127`).
    fn note_off(&mut self, note: u8);

    /// Renderiza un bloque de audio estéreo en `output`.
    fn process(&mut self, output: &mut [StereoFrame]);
}
