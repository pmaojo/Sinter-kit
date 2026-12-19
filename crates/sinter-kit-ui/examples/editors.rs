//! Panel demo de editores: piano roll, timeline y forma de onda.

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, yaml};

fn main() {
    let text = std::fs::read_to_string("demo/panel-editors.yaml").expect("demo/panel-editors.yaml");
    let (panel, theme) = yaml::load_panel(&text, None).expect("panel válido");
    let dl = draw_panel(&panel, &theme);
    let svg = render_svg(&dl, &theme.font_family);
    std::fs::write("demo/panel-editors.svg", &svg).expect("escribir SVG");
    println!("demo/panel-editors.svg: {} bytes", svg.len());
}
