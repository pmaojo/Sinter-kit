//! Panel demo con todos los elementos nuevos en tema classic_synth.

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, yaml};

fn main() {
    let text =
        std::fs::read_to_string("demo/panel-elements.yaml").expect("demo/panel-elements.yaml");
    let (panel, theme) = yaml::load_panel(&text, None).expect("panel válido");
    let dl = draw_panel(&panel, &theme);
    let svg = render_svg(&dl, &theme.font_family);
    std::fs::write("demo/panel-elements.svg", &svg).expect("escribir SVG");
    println!("demo/panel-elements.svg: {} bytes", svg.len());
}
