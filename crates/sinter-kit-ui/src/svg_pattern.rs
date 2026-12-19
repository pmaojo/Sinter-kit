//! Patrones procedurales SVG por textura: moleteado, estrías, cepillado, papel.

use crate::display::Texture;
use std::fmt::Write as _;

/// Patrón procedural SVG por textura: moleteado, estrías, cepillado, papel.
pub fn pattern_def(id: usize, tex: Texture) -> String {
    match tex {
        Texture::Knurl { base, pitch } => {
            let hi = base.lighten(0.16).to_hex();
            let lo = base.darken(0.18).to_hex();
            format!("<pattern id=\"p{id}\" width=\"{pitch}\" height=\"{pitch}\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\">\
                <rect width=\"{pitch}\" height=\"{pitch}\" fill=\"{}\"/>\
                <path d=\"M0 {pitch} L{pitch} 0\" stroke=\"{hi}\" stroke-width=\"0.8\"/>\
                <path d=\"M0 0 L{pitch} {pitch}\" stroke=\"{lo}\" stroke-width=\"0.8\"/></pattern>",
                base.to_hex())
        }
        Texture::Ribbed { base, pitch } => {
            let hi = base.lighten(0.3).to_hex();
            let lo = base.darken(0.32).to_hex();
            format!("<pattern id=\"p{id}\" width=\"6\" height=\"{pitch}\" patternUnits=\"userSpaceOnUse\">\
                <rect width=\"6\" height=\"{pitch}\" fill=\"{}\"/>\
                <rect y=\"0\" width=\"6\" height=\"1.1\" fill=\"{hi}\"/>\
                <rect y=\"{:.1}\" width=\"6\" height=\"1.1\" fill=\"{lo}\"/></pattern>",
                base.to_hex(), pitch - 1.1)
        }
        Texture::Brushed { base } => format!(
            "<pattern id=\"p{id}\" width=\"4\" height=\"4\" patternUnits=\"userSpaceOnUse\">\
             <rect width=\"4\" height=\"4\" fill=\"{}\"/></pattern>",
            base.to_hex()
        ),
        Texture::Paper { base } => {
            // Grano determinista: puntos pseudoaleatorios por fórmula fija.
            let mut dots = String::new();
            for i in 0..70 {
                let x = (i * 37 % 97) as f32;
                let y = (i * 53 % 89) as f32;
                let dark = i % 3 == 0;
                let _ = write!(
                    dots,
                    "<circle cx=\"{x}\" cy=\"{y}\" r=\"0.8\" fill=\"{}\" fill-opacity=\"0.16\"/>",
                    if dark { "#8a6a3a" } else { "#fffdf0" }
                );
            }
            format!(
                "<pattern id=\"p{id}\" width=\"97\" height=\"89\" patternUnits=\"userSpaceOnUse\">\
                <rect width=\"97\" height=\"89\" fill=\"{}\"/>{dots}</pattern>",
                base.to_hex()
            )
        }
    }
}
