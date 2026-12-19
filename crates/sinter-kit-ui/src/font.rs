//! Fuente vectorial propia de trazos para etiquetas y escalas (MVP de
//! texto del design: sin shaping ni edición), compartida por los
//! renderers wgpu y software (editor de plugin). Rejilla 3x5, mayúsculas,
//! dígitos y signos de escala; minúsculas se pintan como mayúsculas.

/// Trazos de un glifo: polilíneas separadas por `;`, puntos `xy` en
/// rejilla x 0..=2, y 0..=4 (arriba→abajo).
fn glyph(c: char) -> &'static str {
    match c.to_ascii_uppercase() {
        'A' => "04 10 24;03 23",
        'B' => "00 04;00 20 22 02;02 22 24 04",
        'C' => "20 10 01 03 14 24",
        'D' => "00 04;00 10 21 23 14 04",
        'E' => "20 00 04 24;02 12",
        'F' => "20 00 04;02 12",
        'G' => "20 10 01 03 14 24 22 12",
        'H' => "00 04;20 24;02 22",
        'I' => "00 20;10 14;04 24",
        'J' => "20 24 14 03",
        'K' => "00 04;20 02 24",
        'L' => "00 04 24",
        'M' => "04 00 12 20 24",
        'N' => "04 00 24 20",
        'O' | '0' => "10 20 24 14 04 00 10",
        'P' => "04 00 20 22 02",
        'Q' => "10 20 24 14 04 00 10;12 24",
        'R' => "04 00 20 22 02;12 24",
        'S' | '5' => "20 10 01 12 23 14 04",
        'T' => "00 20;10 14",
        'U' => "00 04 14 24 20",
        'V' => "00 14 20",
        'W' => "00 04 12 24 20",
        'X' => "00 24;20 04",
        'Y' => "00 12 20;12 14",
        'Z' => "00 20 04 24",
        '1' => "01 10 14;04 24",
        '2' => "01 10 20 21 04 24",
        '3' => "00 20 22 02;02 22 24 04",
        '4' => "00 02 22;20 24",
        '6' => "20 10 01 03 14 24 23 12 02",
        '7' => "00 20 04",
        '8' => "10 20 22 02 00 10;02 22 24 14 04 02",
        '9' => "04 14 23 21 10 00 02 12 22",
        '-' => "02 22",
        '+' => "10 14;02 22",
        '.' => "14 14",
        '/' => "04 20",
        ':' => "11 11;13 13",
        _ => "",
    }
}

/// Ancho de avance por carácter para un tamaño de fuente dado.
#[must_use]
pub fn advance(size: f32, letter_spacing: f32) -> f32 {
    size * 0.62 + letter_spacing
}

/// Polilíneas del texto en coordenadas de panel. `pos` es la línea base
/// del primer carácter ya resuelta por ancla en el llamador vía `width`.
#[must_use]
pub fn text_polylines(
    content: &str,
    origin_x: f32,
    baseline_y: f32,
    size: f32,
    letter_spacing: f32,
) -> Vec<Vec<(f32, f32)>> {
    let glyph_w = size * 0.5;
    let glyph_h = size * 0.82;
    let top = baseline_y - glyph_h;
    let mut out = Vec::new();
    for (i, c) in content.chars().enumerate() {
        let x0 = origin_x + i as f32 * advance(size, letter_spacing);
        for stroke in glyph(c).split(';') {
            let mut line = Vec::new();
            for point in stroke.split_whitespace() {
                let bytes = point.as_bytes();
                if bytes.len() == 2 {
                    let gx = f32::from(bytes[0] - b'0') / 2.0;
                    let gy = f32::from(bytes[1] - b'0') / 4.0;
                    line.push((x0 + gx * glyph_w, top + gy * glyph_h));
                }
            }
            if !line.is_empty() {
                out.push(line);
            }
        }
    }
    out
}

/// Ancho total del texto (para anclas centro/derecha).
#[must_use]
pub fn text_width(content: &str, size: f32, letter_spacing: f32) -> f32 {
    let n = content.chars().count();
    if n == 0 {
        return 0.0;
    }
    (n - 1) as f32 * advance(size, letter_spacing) + size * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_and_scale_glyphs_exist() {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-+/.".chars() {
            assert!(!glyph(c).is_empty(), "sin glifo para {c}");
        }
        let lines = text_polylines("VU -20", 0.0, 20.0, 12.0, 1.0);
        assert!(lines.len() >= 5);
        assert!(text_width("MASTER", 12.0, 1.6) > 40.0);
    }
}
