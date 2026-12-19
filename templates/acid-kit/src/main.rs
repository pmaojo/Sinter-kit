//! Binario Acid Kit: render offline del patrón demo + panel SVG.
//! Para la app interactiva: `sinter-kit build --target android|standalone`.

use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sample_rate = 48_000.0;
    let (left, right, stats) = acid_kit::render_demo(sample_rate);
    acid_kit::wav::write_wav_16(
        Path::new("acid-demo.wav"),
        &left,
        &right,
        sample_rate as u32,
    )?;
    std::fs::write("panel.svg", acid_kit::panel_svg()?)?;
    println!(
        "acid-demo.wav: {} frames, pico {:.3}, RMS {:.3}",
        stats.frames, stats.peak, stats.rms
    );
    println!("panel.svg: panel declarado en panel.yaml");
    Ok(())
}
