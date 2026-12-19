//! Panel demo: barra de transporte en reproducción con record armado
//! (parpadeo en fase encendida), BPM y posición visibles.
//!
//! Escribe `demo/panel-transport.svg` y, si `ffmpeg` está en el PATH
//! (como en los ejemplos de vídeo), también `demo/panel-transport.png`.

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, yaml};

fn main() {
    let text =
        std::fs::read_to_string("demo/panel-transport.yaml").expect("demo/panel-transport.yaml");
    let (panel, theme) = yaml::load_panel(&text, None).expect("panel válido");
    let dl = draw_panel(&panel, &theme);
    let svg = render_svg(&dl, &theme.font_family);
    std::fs::write("demo/panel-transport.svg", &svg).expect("escribir SVG");
    println!("demo/panel-transport.svg: {} bytes", svg.len());
    // PNG a 2x para juzgar iconos y LCD a zoom.
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-i",
            "demo/panel-transport.svg",
            "-vf",
            "scale=iw*2:ih*2",
            "-frames:v",
            "1",
            "demo/panel-transport.png",
        ])
        .status();
    match status {
        Ok(s) if s.success() => println!("demo/panel-transport.png: ok (ffmpeg, 2x)"),
        _ => println!("sin ffmpeg: convierte el SVG a demo/panel-transport.png a mano"),
    }
}
