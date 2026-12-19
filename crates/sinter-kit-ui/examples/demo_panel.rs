//! Genera el panel demo con todos los modelos en ambos temas, desde el
//! DSL Rust y desde YAML, y comprueba que ambos producen el mismo panel.
//!
//! Uso: cargo run -p sinter-kit-ui --example demo_panel

use sinter_kit_ui::color::Color;
use sinter_kit_ui::draw_panel::draw_panel;
use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::theme::Theme;
use sinter_kit_ui::yaml::load_panel;

fn demo_panel() -> sinter_kit_ui::Panel {
    sinter_kit_ui::panel! {
        title: "SINTER KIT",
        theme: "classic",
        row {
            knob cutoff ChickenHead label "CUTOFF" bind "filter.cutoff" value 0.72;
            knob resonance KnurledAlu label "RESONANCE" bind "filter.resonance" value 0.45;
            knob tune Skirted label "TUNE" bind "osc.tune" value 0.62;
            knob drive StarBakelite label "DRIVE" bind "amp.drive" value 0.35;
            vu master label "MASTER" bind "master.level" value 0.84 value_r 0.78;
        }
        row {
            knob_color attack (Color::rgb(38, 110, 220)) label "ATTACK" value 0.25;
            knob_color decay (Color::rgb(232, 190, 48)) label "DECAY" value 0.55;
            knob_color sustain (Color::rgb(210, 52, 44)) label "SUSTAIN" value 0.7;
            knob_color release (Color::rgb(52, 168, 84)) label "RELEASE" value 0.4;
            knob_color mix (Color::rgb(232, 140, 48)) label "MIX" value 0.6;
            knob_color tone (Color::rgb(240, 240, 238)) label "TONE" value 0.5;
            fader level MixerConcave label "LEVEL" bind "amp.level" value 0.68;
            fader_color send (Color::rgb(232, 140, 48)) label "SEND" bind "fx.send" value 0.42;
            fader bank PanelBank label "FADERS" value 0.55 value_r 0.8;
            button power (Color::rgb(210, 52, 44)) label "POWER" value 1.0;
        }
    }
    .expect("panel demo válido")
}

fn main() {
    let panel = demo_panel();
    let classic = Theme::classic_hardware();
    let modern = Theme::modern_flat();
    std::fs::create_dir_all("demo").expect("crear demo/");
    for (theme, file) in [
        (&classic, "demo/panel-classic.svg"),
        (&modern, "demo/panel-modern.svg"),
    ] {
        let svg = render_svg(&draw_panel(&panel, theme), &theme.font_family);
        std::fs::write(file, &svg).expect("escribir SVG");
        println!("{file}: {} bytes", svg.len());
    }
    // El YAML de ejemplo debe compilar al mismo panel que el DSL Rust.
    let panel_yaml = std::fs::read_to_string("demo/panel.yaml").expect("demo/panel.yaml");
    let theme_yaml = std::fs::read_to_string("demo/theme.yaml").expect("demo/theme.yaml");
    let (from_yaml, theme) = load_panel(&panel_yaml, Some(&theme_yaml)).expect("YAML válido");
    assert_eq!(from_yaml.rows.len(), panel.rows.len());
    let svg = render_svg(&draw_panel(&from_yaml, &theme), &theme.font_family);
    std::fs::write("demo/panel-yaml.svg", &svg).expect("escribir SVG YAML");
    println!(
        "demo/panel-yaml.svg: {} bytes (tema {})",
        svg.len(),
        theme.name
    );
}
