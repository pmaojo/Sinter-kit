//! Panel demo: 4 mixer strips, envolvente AHDSR y curva EQ.

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, yaml};

fn main() {
    let text = std::fs::read_to_string("demo/panel-mixer.yaml").expect("demo/panel-mixer.yaml");
    let (panel, theme) = yaml::load_panel(&text, None).expect("panel válido");
    let dl = draw_panel(&panel, &theme);
    let svg = render_svg(&dl, &theme.font_family);
    std::fs::write("demo/panel-mixer.svg", &svg).expect("escribir SVG");
    println!("demo/panel-mixer.svg: {} bytes", svg.len());
}
