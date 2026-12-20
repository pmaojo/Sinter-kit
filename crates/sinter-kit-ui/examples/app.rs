//! Panel demo de la capa aplicación: mini DAW con transporte, sesión,
//! browser, automation, presets, device chain, dropdown, número, menú
//! contextual y diálogo, declarado en `demo/panel-app.yaml`.
//!
//! Escribe `demo/panel-app.svg` y, si `ffmpeg` está en el PATH,
//! también `demo/panel-app.png`.

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, yaml};

fn main() {
    let text = std::fs::read_to_string("demo/panel-app.yaml").expect("demo/panel-app.yaml");
    let (panel, theme) = yaml::load_panel(&text, None).expect("panel válido");
    let dl = draw_panel(&panel, &theme);
    let svg = render_svg(&dl, &theme.font_family);
    std::fs::write("demo/panel-app.svg", &svg).expect("escribir SVG");
    println!(
        "demo/panel-app.svg: {} bytes, panel {:.0}x{:.0}",
        svg.len(),
        dl.width,
        dl.height
    );
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-i",
            "demo/panel-app.svg",
            "-frames:v",
            "1",
            "demo/panel-app.png",
        ])
        .status();
    match status {
        Ok(s) if s.success() => println!("demo/panel-app.png: ok (ffmpeg)"),
        _ => println!("sin ffmpeg: convierte el SVG a demo/panel-app.png a mano"),
    }
}
