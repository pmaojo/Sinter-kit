//! Escritor WAV PCM 16-bit mínimo, sin dependencias: la plantilla no
//! necesita una librería de ficheros para demostrar que suena.

use std::io::Write;
use std::path::Path;

/// Escribe canales estéreo entrelazados como WAV 16-bit con dither simple.
///
/// El dither triangular evita la distorsión de truncamiento en colas
/// silenciosas; es determinista (semilla fija) para renders reproducibles.
pub fn write_wav_16(
    path: &Path,
    left: &[f32],
    right: &[f32],
    sample_rate: u32,
) -> std::io::Result<()> {
    let frames = left.len().min(right.len());
    let data_len = (frames * 4) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2u16.to_le_bytes()); // estéreo
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    let mut seed = 0x2545_F491u32;
    let mut dither = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed as f32 / u32::MAX as f32) - 0.5
    };
    for i in 0..frames {
        for sample in [left[i], right[i]] {
            let v = (sample.clamp(-1.0, 1.0) * 32_767.0 + dither() + dither())
                .round()
                .clamp(-32_768.0, 32_767.0) as i16;
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    std::fs::File::create(path)?.write_all(&out)
}
