//! Hoja de contactos con todo el catálogo de knobs en classic_synth.

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, yaml};

fn main() {
    let text = std::fs::read_to_string("demo/knob-catalog.yaml").expect("demo/knob-catalog.yaml");
    let (panel, theme) = yaml::load_panel(&text, None).expect("panel válido");
    let dl = draw_panel(&panel, &theme);
    let svg = render_svg(&dl, &theme.font_family);
    std::fs::write("demo/knob-catalog.svg", &svg).expect("escribir SVG");
    println!("demo/knob-catalog.svg: {} bytes", svg.len());
}
