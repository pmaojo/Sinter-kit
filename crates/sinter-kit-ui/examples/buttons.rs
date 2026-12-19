//! Panel demo de botones clásicos y sus estados (referencia 2026-12-19).

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, yaml};

fn main() {
    let text = std::fs::read_to_string("demo/panel-buttons.yaml").expect("demo/panel-buttons.yaml");
    let (panel, theme) = yaml::load_panel(&text, None).expect("panel válido");
    let dl = draw_panel(&panel, &theme);
    let svg = render_svg(&dl, &theme.font_family);
    std::fs::write("demo/panel-buttons.svg", &svg).expect("escribir SVG");
    println!("demo/panel-buttons.svg: {} bytes", svg.len());
}
