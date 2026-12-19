//! Panel demo del tema `micro_graphite` desde YAML: dial de programa
//! con categorías, mini LCD a color, knobs de edición 1-5 y botones
//! translúcidos retroiluminados. Diseño propio sin marcas.
//!
//! Uso: cargo run -p sinter-kit-ui --example micro_graphite

use sinter_kit_ui::component::ComponentKind;
use sinter_kit_ui::draw_panel::draw_panel;
use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::yaml::load_panel;

fn main() {
    let yaml = std::fs::read_to_string("demo/panel-micro.yaml").expect("demo/panel-micro.yaml");
    let (panel, theme) = load_panel(&yaml, None).expect("YAML micro_graphite válido");
    assert_eq!(theme.name, "micro_graphite");
    let count = |pred: fn(&ComponentKind) -> bool| {
        panel
            .rows
            .iter()
            .flatten()
            .filter(|c| pred(&c.kind))
            .count()
    };
    assert_eq!(count(|k| matches!(k, ComponentKind::ProgramDial(8))), 1);
    assert_eq!(count(|k| matches!(k, ComponentKind::MiniLcd)), 1);
    assert_eq!(count(|k| matches!(k, ComponentKind::BacklitButton(_))), 13);
    let svg = render_svg(&draw_panel(&panel, &theme), &theme.font_family);
    std::fs::create_dir_all("demo").expect("crear demo/");
    std::fs::write("demo/panel-micro.svg", &svg).expect("escribir SVG");
    println!("demo/panel-micro.svg: {} bytes", svg.len());
}
