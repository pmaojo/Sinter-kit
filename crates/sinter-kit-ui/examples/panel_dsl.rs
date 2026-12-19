//! Ejemplo: panel solo UI con el DSL Rust tipado.
//!
//! Enseña: declarar knobs/fader/VU con `panel!`, dibujar a display list y
//! renderizar SVG sin ventana ni GPU. Correr:
//! `cargo run -p sinter-kit-ui --example panel_dsl`
//! Salida esperada: nº de primitivas y `panel-dsl.svg` en el directorio actual.

use sinter_kit_ui::color::Color;
use sinter_kit_ui::{draw_panel, panel, Theme};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = panel! {
        title: "SINTER KIT",
        theme: "classic",
        row {
            knob cutoff ChickenHead label "CUTOFF" bind "filter.cutoff" value 0.72;
            knob resonance KnurledAlu label "RESONANCE" bind "filter.resonance" value 0.45;
            knob_color drive (Color::rgb(210, 52, 44)) label "DRIVE" value 0.35;
            vu master label "MASTER" value 0.8 value_r 0.74;
        }
        row {
            fader level MixerConcave label "LEVEL" bind "amp.level" value 0.68;
            fader_color send (Color::rgb(232, 140, 48)) label "SEND" value 0.42;
        }
    }?;
    let theme = Theme::classic_hardware();
    let dl = draw_panel(&panel, &theme);
    let svg = sinter_kit_ui::svg::render_svg(&dl, &theme.font_family);
    std::fs::write("panel-dsl.svg", &svg)?;
    println!(
        "panel '{}': {}x{} px, {} primitivas, panel-dsl.svg {} bytes",
        panel.title,
        dl.width as i32,
        dl.height as i32,
        dl.shapes.len(),
        svg.len()
    );
    Ok(())
}
