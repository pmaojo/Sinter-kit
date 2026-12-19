//! Tira de valores 0..1 del chicken-head: juzgar que el sombreado de
//! la cresta cambia de forma continua al girar (luz fija en el panel).
//!
//! Uso: `cargo run -p sinter-kit-ui --example chicken_strip`
//! escribe `demo/chicken-strip.svg` desde la raíz del repo.

use sinter_kit_ui::draw_panel;
use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::yaml::load_panel;

fn main() {
    let mut yaml = String::from("schema: 1\ntitle: CUTOFF 0..1\ntheme: classic_synth\nrows:\n  -");
    for i in 0..=10 {
        let v = i as f32 / 10.0;
        yaml.push_str(&format!(
            "\n    - {{id: k{i}, kind: knob, model: chicken_head, label: '{v:.1}', value: {v}}}"
        ));
    }
    yaml.push('\n');
    let (panel, theme) = load_panel(&yaml, None).expect("panel válido");
    let svg = render_svg(&draw_panel(&panel, &theme), &theme.font_family);
    std::fs::write("demo/chicken-strip.svg", &svg).expect("escribir SVG");
    println!("demo/chicken-strip.svg: {} bytes", svg.len());
}
