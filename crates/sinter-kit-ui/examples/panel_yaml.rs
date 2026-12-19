//! Ejemplo: panel YAML multi-fichero (panel + tema como datos).
//!
//! Enseña: cargar `demo/panel.yaml` + `demo/theme.yaml` al mismo modelo que
//! el DSL Rust y renderizar SVG. Correr:
//! `cargo run -p sinter-kit-ui --example panel_yaml`
//! Salida esperada: título, componentes enlazados y `panel-yaml.svg`.

use sinter_kit_ui::draw_panel;
use sinter_kit_ui::yaml::load_panel;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let demo = concat!(env!("CARGO_MANIFEST_DIR"), "/../../demo");
    let panel_yaml = std::fs::read_to_string(format!("{demo}/panel.yaml"))?;
    let theme_yaml = std::fs::read_to_string(format!("{demo}/theme.yaml"))?;
    let (panel, theme) = load_panel(&panel_yaml, Some(&theme_yaml))?;

    let bound: Vec<String> = panel
        .rows
        .iter()
        .flatten()
        .filter_map(|c| c.binding.as_ref().map(|b| format!("{}->{b}", c.id)))
        .collect();
    let dl = draw_panel(&panel, &theme);
    let svg = sinter_kit_ui::svg::render_svg(&dl, &theme.font_family);
    std::fs::write("panel-yaml.svg", &svg)?;
    println!("panel '{}' tema '{}'", panel.title, panel.theme_name);
    println!("bindings: {}", bound.join(", "));
    println!(
        "{} primitivas, panel-yaml.svg {} bytes",
        dl.shapes.len(),
        svg.len()
    );
    Ok(())
}
