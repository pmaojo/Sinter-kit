//! Binario de la plantilla: render offline + panel SVG, sin GPU ni audio.
//!
//! Uso: `cargo run -p instrument-app` escribe `render.wav` y `panel.svg`
//! en el directorio actual e imprime pico/RMS del render.

use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sample_rate = 48_000.0;
    let (left, right, stats) = instrument_app::render_phrase(sample_rate)?;
    instrument_app::wav::write_wav_16(Path::new("render.wav"), &left, &right, sample_rate as u32)?;
    std::fs::write("panel.svg", instrument_app::panel_svg()?)?;
    println!(
        "render.wav: {} frames, pico {:.3}, RMS {:.3}",
        stats.frames, stats.peak, stats.rms
    );
    println!("panel.svg: panel declarado en panel.yaml, tema en theme.yaml");
    Ok(())
}
