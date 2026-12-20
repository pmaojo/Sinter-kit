//! Hoja de contacto audio-ui (familia instrumentos): seis paneles
//! `studio_dark` compuestos en `demo/panel-audio-ui.svg` y, si
//! `ffmpeg` está en el PATH, rasterizados a `demo/panel-audio-ui.png`
//! para juzgarlos a ojo.

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, instrument_panel, Theme};

fn main() {
    let theme = Theme::by_name("studio_dark").expect("tema studio_dark");
    let ids = [
        "organ",
        "poly_synth",
        "tape_keys",
        "string_machine",
        "sampler",
        "drum_synth",
    ];
    let mut cells: Vec<(f32, f32, String)> = Vec::new();
    for (index, id) in ids.iter().enumerate() {
        let panel = instrument_panel(id).expect("instrumento registrado");
        panel.validate().expect("panel válido");
        let dl = draw_panel(&panel, &theme);
        let svg = render_svg(&dl, &theme.font_family);
        // Contenido interno sin la etiqueta <svg> raíz, para anidar.
        let inner = svg
            .split_once('>')
            .and_then(|(_, rest)| rest.rsplit_once("</svg>"))
            .map(|(body, _)| body.to_string())
            .expect("SVG con raíz");
        // IDs de gradiente/filtro/clip únicos por panel anidado:
        // sin namespace, url(#g0) resuelve al primer panel.
        let mut inner = inner;
        for prefix in ["g", "f", "c"] {
            inner = inner
                .replace(&format!("id=\"{prefix}"), &format!("id=\"p{index}{prefix}"))
                .replace(&format!("url(#{prefix}"), &format!("url(#p{index}{prefix}"));
        }
        cells.push((dl.width, dl.height, inner));
    }
    let cols = 2usize;
    let gap = 28.0f32;
    let col_w = cells.iter().map(|c| c.0).fold(0.0f32, f32::max);
    let rows = cells.len().div_ceil(cols);
    let mut row_h = vec![0.0f32; rows];
    for (i, cell) in cells.iter().enumerate() {
        row_h[i / cols] = row_h[i / cols].max(cell.1);
    }
    let width = col_w * cols as f32 + gap * (cols + 1) as f32;
    let height: f32 = row_h.iter().sum::<f32>() + gap * (rows + 1) as f32;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.0}\" height=\"{height:.0}\" viewBox=\"0 0 {width:.0} {height:.0}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#101013\"/>\n"
    );
    let mut y = gap;
    for (i, (w, h, inner)) in cells.iter().enumerate() {
        if i > 0 && i % cols == 0 {
            y += row_h[i / cols - 1] + gap;
        }
        let x = gap + (i % cols) as f32 * (col_w + gap);
        out.push_str(&format!(
            "<svg x=\"{x:.0}\" y=\"{y:.0}\" width=\"{w:.0}\" height=\"{h:.0}\" viewBox=\"0 0 {w:.0} {h:.0}\">{inner}</svg>\n"
        ));
    }
    out.push_str("</svg>\n");
    std::fs::write("demo/panel-audio-ui.svg", &out).expect("escribir SVG");
    println!(
        "demo/panel-audio-ui.svg: {} bytes, hoja {width:.0}x{height:.0}",
        out.len()
    );
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-i",
            "demo/panel-audio-ui.svg",
            "-frames:v",
            "1",
            "demo/panel-audio-ui.png",
        ])
        .status();
    match status {
        Ok(s) if s.success() => println!("demo/panel-audio-ui.png: ok (ffmpeg)"),
        _ => println!("sin ffmpeg: convierte el SVG a demo/panel-audio-ui.png a mano"),
    }
}
