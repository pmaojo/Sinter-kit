//! Interpolación lineal de línea de retardo, compartida por los efectos y sintetizadores del
//! workspace que implementan sus propios buffers circulares de delay (comb filters, chorus,
//! flangers, reverbs). Antes de esta extracción la misma función vivía duplicada al menos 11
//! veces en `effects crates`, `an instrument crate` y `an instrument crate`.

/// Lee `buf` en la posición `write_idx - delay_samples` (buffer circular), interpolando
/// linealmente entre las dos muestras vecinas cuando `delay_samples` no es un entero.
#[inline(always)]
#[must_use]
pub fn read_interpolated(buf: &[f32], write_idx: usize, delay_samples: f32) -> f32 {
    let len = buf.len();
    let len_f = len as f32;
    let mut read_pos = write_idx as f32 - delay_samples;
    while read_pos < 0.0 {
        read_pos += len_f;
    }
    let fl = crate::math::floorf(read_pos);
    let idx0 = (fl as usize) % len;
    let idx1 = (idx0 + 1) % len;
    let frac = read_pos - fl;
    buf[idx0] * (1.0 - frac) + buf[idx1] * frac
}
