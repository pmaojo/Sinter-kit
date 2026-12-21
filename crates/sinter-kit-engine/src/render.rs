//! Bounce / render offline determinista de un [`StudioEngine`] y exportación
//! a WAV PCM de 16 bits sin dependencias externas.

use crate::studio::StudioEngine;
use sinter_kit_synth_api::EngineEvent;
use std::io::{self, Write};
use std::path::Path;

/// Configuración de render offline.
#[derive(Debug, Clone, Copy)]
pub struct BounceConfig {
    pub sample_rate: f32,
    pub block_size: usize,
    pub total_frames: usize,
}

/// Resultado de un bounce offline con métricas de nivel.
#[derive(Debug, Clone)]
pub struct BounceResult {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
    pub peak: f32,
    pub rms: f32,
}

/// Renderiza `studio` de forma determinista con los eventos programados
/// `(frame, EngineEvent)` en bloques fijos de `config.block_size`.
pub fn bounce_studio(
    studio: &mut StudioEngine,
    config: BounceConfig,
    scheduled: &[(usize, EngineEvent)],
) -> BounceResult {
    let block = config.block_size.max(32);
    studio.prepare(config.sample_rate, block);

    let mut events = scheduled.to_vec();
    events.sort_by_key(|(frame, _)| *frame);

    let mut left = vec![0.0f32; config.total_frames];
    let mut right = vec![0.0f32; config.total_frames];
    let mut block_events = Vec::new();
    let mut cursor = 0usize;
    let mut pos = 0usize;

    while pos < config.total_frames {
        let end = (pos + block).min(config.total_frames);
        block_events.clear();
        while cursor < events.len() && events[cursor].0 < end {
            block_events.push(events[cursor].1);
            cursor += 1;
        }
        studio.process_block(&mut left[pos..end], &mut right[pos..end], &block_events);
        pos = end;
    }

    let mut peak = 0.0f32;
    let mut sum_sq = 0.0f32;
    for (&l, &r) in left.iter().zip(right.iter()) {
        peak = peak.max(l.abs()).max(r.abs());
        sum_sq += 0.5 * (l * l + r * r);
    }
    let rms = if config.total_frames > 0 {
        (sum_sq / config.total_frames as f32).sqrt()
    } else {
        0.0
    };

    BounceResult {
        left,
        right,
        peak,
        rms,
    }
}

/// Escribe un fichero WAV estéreo PCM de 16 bits (little-endian).
pub fn write_wav_i16(path: &Path, left: &[f32], right: &[f32], sample_rate: u32) -> io::Result<()> {
    let frames = left.len().min(right.len());
    let data_bytes = (frames * 4) as u32;
    let mut file = std::fs::File::create(path)?;

    file.write_all(b"RIFF")?;
    file.write_all(&(36 + data_bytes).to_le_bytes())?;
    file.write_all(b"WAVE")?;
    file.write_all(b"fmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?; // PCM
    file.write_all(&2u16.to_le_bytes())?; // Stereo
    file.write_all(&sample_rate.to_le_bytes())?;
    file.write_all(&(sample_rate * 4).to_le_bytes())?;
    file.write_all(&4u16.to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&data_bytes.to_le_bytes())?;

    for i in 0..frames {
        let l = (left[i].clamp(-1.0, 1.0) * 32_767.0).round() as i16;
        let r = (right[i].clamp(-1.0, 1.0) * 32_767.0).round() as i16;
        file.write_all(&l.to_le_bytes())?;
        file.write_all(&r.to_le_bytes())?;
    }
    Ok(())
}
