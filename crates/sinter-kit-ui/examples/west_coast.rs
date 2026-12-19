//! Panel demo del tema `west_coast` desde YAML: aluminio claro cepillado,
//! knobs azules con línea blanca y banana jacks de colores, tipo módulo
//! eurorack. Diseño propio sin marcas de terceros.
//!
//! Uso: cargo run -p sinter-kit-ui --example west_coast

use sinter_kit_ui::draw_panel::draw_panel;
use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::yaml::load_panel;

fn main() {
    let yaml =
        std::fs::read_to_string("demo/panel-west-coast.yaml").expect("demo/panel-west-coast.yaml");
    let (panel, theme) = load_panel(&yaml, None).expect("YAML west_coast válido");
    assert_eq!(theme.name, "west_coast");
    let svg = render_svg(&draw_panel(&panel, &theme), &theme.font_family);
    std::fs::create_dir_all("demo").expect("crear demo/");
    std::fs::write("demo/panel-west-coast.svg", &svg).expect("escribir SVG");
    println!("demo/panel-west-coast.svg: {} bytes", svg.len());
}
