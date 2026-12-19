//! Panel demo: modular pequeño cableado (osc→filtro→vca→out, LFO→cutoff,
//! gate→env→vca, pitch y MIDI del secuenciador) en classic_synth y en
//! west_coast con banana jacks, desde la misma declaración YAML.
//!
//! Escribe `demo/panel-patchbay.svg/.png` y `demo/panel-patchbay-west.svg/.png`
//! (PNG vía `ffmpeg` si está en el PATH, como el resto de ejemplos).

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, yaml, Theme};

fn render(panel: &sinter_kit_ui::Panel, theme: &Theme, name: &str) {
    let dl = draw_panel(panel, theme);
    let svg = render_svg(&dl, &theme.font_family);
    std::fs::write(format!("demo/{name}.svg"), &svg).expect("escribir SVG");
    println!("demo/{name}.svg: {} bytes", svg.len());
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-i",
            &format!("demo/{name}.svg"),
            "-vf",
            "scale=iw*2:ih*2",
            "-frames:v",
            "1",
            &format!("demo/{name}.png"),
        ])
        .status();
    match status {
        Ok(s) if s.success() => println!("demo/{name}.png: ok (ffmpeg, 2x)"),
        _ => println!("sin ffmpeg: convierte el SVG a demo/{name}.png a mano"),
    }
}

fn main() {
    let text =
        std::fs::read_to_string("demo/panel-patchbay.yaml").expect("demo/panel-patchbay.yaml");
    let (panel, theme) = yaml::load_panel(&text, None).expect("panel válido");
    render(&panel, &theme, "panel-patchbay");
    render(&panel, &Theme::west_coast(), "panel-patchbay-west");
}
