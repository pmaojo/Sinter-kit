//! Panel demo del tema `classic_synth` desde YAML: panel negro mate,
//! knobs con falda de aluminio, rockers de color y laterales de madera.
//! Inspiración de época, diseño propio sin marcas de terceros.
//!
//! Uso: cargo run -p sinter-kit-ui --example classic_synth

use sinter_kit_ui::draw_panel::draw_panel;
use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::yaml::load_panel;

fn main() {
    let yaml = std::fs::read_to_string("demo/panel-classic-synth.yaml")
        .expect("demo/panel-classic-synth.yaml");
    let (panel, theme) = load_panel(&yaml, None).expect("YAML classic_synth válido");
    assert_eq!(theme.name, "classic_synth");
    assert!(panel.wood_cheeks);
    let svg = render_svg(&draw_panel(&panel, &theme), &theme.font_family);
    std::fs::create_dir_all("demo").expect("crear demo/");
    std::fs::write("demo/panel-classic-synth.svg", &svg).expect("escribir SVG");
    println!("demo/panel-classic-synth.svg: {} bytes", svg.len());
}
