//! Panel demo de la familia workstation en `studio_dark`: transporte
//! con loop/punch/count-in, piano roll con velocity lane y escala,
//! scrubber, rack, estanterías, readout, mesa y menús de notas.

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, yaml};

fn main() {
    let text = std::fs::read_to_string("demo/panel-workstation.yaml")
        .expect("demo/panel-workstation.yaml");
    let (panel, theme) = yaml::load_panel(&text, None).expect("panel válido");
    let dl = draw_panel(&panel, &theme);
    let svg = render_svg(&dl, &theme.font_family);
    std::fs::write("demo/panel-workstation.svg", &svg).expect("escribir SVG");
    println!("demo/panel-workstation.svg: {} bytes", svg.len());
}
