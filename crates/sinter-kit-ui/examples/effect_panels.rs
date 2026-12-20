//! Paneles de dispositivos de efecto en `studio_dark`: renderiza
//! varios a SVG en `demo/` para juzgarlos a ojo.

use sinter_kit_ui::svg::render_svg;
use sinter_kit_ui::{draw_panel, effect_panel, Theme};

fn main() {
    let theme = Theme::by_name("studio_dark").expect("tema studio_dark");
    for id in [
        "compressor",
        "graphic_eq",
        "delay",
        "phaser_flanger",
        "binaural_panner",
    ] {
        let panel = effect_panel(id).expect("dispositivo registrado");
        panel.validate().expect("panel válido");
        let dl = draw_panel(&panel, &theme);
        let svg = render_svg(&dl, &theme.font_family);
        let path = format!("demo/effect-{id}.svg");
        std::fs::write(&path, &svg).expect("escribir SVG");
        println!("{path}: {} bytes", svg.len());
    }
}
