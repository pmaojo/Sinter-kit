//! Panel demo del tema `orbital_poly` desde YAML: poli negro mate con
//! franjas naranja/rojo de sección, sliders finos de color, botones de
//! preset arcoíris y display LED rojo. Diseño propio sin marcas.
//!
//! Uso: cargo run -p sinter-kit-ui --example orbital_poly

use sinter_kit_ui::component::ComponentKind;
use sinter_kit_ui::draw_panel::draw_panel;
use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::yaml::load_panel;

fn main() {
    let yaml = std::fs::read_to_string("demo/panel-orbital.yaml").expect("demo/panel-orbital.yaml");
    let (panel, theme) = load_panel(&yaml, None).expect("YAML orbital_poly válido");
    assert_eq!(theme.name, "orbital_poly");
    assert!(theme.section_stripe.is_some());
    let presets = panel
        .rows
        .iter()
        .flatten()
        .filter(|c| matches!(c.kind, ComponentKind::PresetButton(_)))
        .count();
    assert_eq!(presets, 8);
    let svg = render_svg(&draw_panel(&panel, &theme), &theme.font_family);
    std::fs::create_dir_all("demo").expect("crear demo/");
    std::fs::write("demo/panel-orbital.svg", &svg).expect("escribir SVG");
    println!("demo/panel-orbital.svg: {} bytes", svg.len());
}
