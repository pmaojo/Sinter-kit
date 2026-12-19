//! Patrones acid propios: 8 patrones base × 4 bancos (transposición
//! y rotación por banco) = 32 patrones, más presets de sonido.
//! Sin material de terceros: líneas escritas para esta app.

/// Un paso del secuenciador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// Nota MIDI.
    pub note: u8,
    pub gate: bool,
    pub accent: bool,
    pub slide: bool,
}

impl Step {
    const fn n(note: u8) -> Self {
        Self {
            note,
            gate: true,
            accent: false,
            slide: false,
        }
    }
    const fn a(note: u8) -> Self {
        Self {
            note,
            gate: true,
            accent: true,
            slide: false,
        }
    }
    const fn s(note: u8) -> Self {
        Self {
            note,
            gate: true,
            accent: false,
            slide: true,
        }
    }
    const fn off(note: u8) -> Self {
        Self {
            note,
            gate: false,
            accent: false,
            slide: false,
        }
    }
}

/// Patrón de 16 pasos editable.
pub type Pattern = [Step; 16];

const fn pat(steps: [Step; 16]) -> Pattern {
    steps
}

/// Los 8 patrones base (raíz La menor / Do, registro grave).
pub const BASE_PATTERNS: [Pattern; 8] = [
    // 0: línea clásica con slides a la octava.
    pat([
        Step::a(45),
        Step::off(45),
        Step::n(45),
        Step::s(57),
        Step::n(45),
        Step::off(45),
        Step::a(48),
        Step::n(45),
        Step::a(45),
        Step::off(45),
        Step::n(43),
        Step::s(45),
        Step::n(50),
        Step::off(50),
        Step::a(48),
        Step::s(45),
    ]),
    // 1: insistente en raíz, acentos sincopados.
    pat([
        Step::a(45),
        Step::n(45),
        Step::off(45),
        Step::a(45),
        Step::n(45),
        Step::s(48),
        Step::off(45),
        Step::n(45),
        Step::a(45),
        Step::n(45),
        Step::off(45),
        Step::a(52),
        Step::n(50),
        Step::s(48),
        Step::off(45),
        Step::n(43),
    ]),
    // 2: menor melódica ascendente.
    pat([
        Step::a(41),
        Step::off(41),
        Step::n(44),
        Step::n(46),
        Step::a(48),
        Step::off(48),
        Step::s(51),
        Step::n(48),
        Step::a(46),
        Step::off(46),
        Step::n(44),
        Step::s(41),
        Step::n(39),
        Step::off(39),
        Step::a(41),
        Step::s(44),
    ]),
    // 3: huecos y respuesta aguda.
    pat([
        Step::a(36),
        Step::off(36),
        Step::off(36),
        Step::n(48),
        Step::off(36),
        Step::a(39),
        Step::off(39),
        Step::s(43),
        Step::a(36),
        Step::off(36),
        Step::n(46),
        Step::off(46),
        Step::a(48),
        Step::s(46),
        Step::n(43),
        Step::off(36),
    ]),
    // 4: cromática tensa.
    pat([
        Step::a(45),
        Step::n(46),
        Step::off(45),
        Step::s(45),
        Step::a(48),
        Step::n(47),
        Step::off(45),
        Step::n(45),
        Step::a(45),
        Step::n(46),
        Step::off(45),
        Step::s(50),
        Step::a(48),
        Step::n(46),
        Step::s(45),
        Step::off(45),
    ]),
    // 5: octavas saltarinas.
    pat([
        Step::a(40),
        Step::n(52),
        Step::off(40),
        Step::n(40),
        Step::a(52),
        Step::off(40),
        Step::n(43),
        Step::s(52),
        Step::a(40),
        Step::n(52),
        Step::off(40),
        Step::n(47),
        Step::a(45),
        Step::s(43),
        Step::n(40),
        Step::off(40),
    ]),
    // 6: lenta y espaciosa (para decay largo).
    pat([
        Step::a(43),
        Step::off(43),
        Step::off(43),
        Step::s(50),
        Step::off(50),
        Step::off(43),
        Step::a(46),
        Step::off(46),
        Step::a(41),
        Step::off(41),
        Step::off(41),
        Step::s(48),
        Step::off(48),
        Step::a(50),
        Step::s(46),
        Step::off(43),
    ]),
    // 7: densa, casi sin huecos.
    pat([
        Step::a(47),
        Step::n(47),
        Step::n(50),
        Step::s(54),
        Step::n(52),
        Step::a(50),
        Step::n(47),
        Step::s(45),
        Step::a(47),
        Step::n(47),
        Step::n(50),
        Step::s(57),
        Step::n(54),
        Step::a(52),
        Step::s(50),
        Step::n(47),
    ]),
];

/// Transposición de cada banco en semitonos.
pub const BANK_TRANSPOSE: [i16; 4] = [0, 3, 5, 7];

/// Patrón efectivo de banco+patrón: transpone y rota por banco para
/// que los 32 no sean el mismo dibujo en otro tono.
#[must_use]
pub fn pattern_at(bank: usize, index: usize) -> Pattern {
    let base = BASE_PATTERNS[index % 8];
    let shift = BANK_TRANSPOSE[bank % 4];
    let rotate = (bank % 4) * 4;
    let mut out = base;
    for i in 0..16 {
        let mut step = base[(i + rotate) % 16];
        step.note = (i16::from(step.note) + shift).clamp(24, 84) as u8;
        out[i] = step;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banks_give_32_distinct_patterns() {
        let mut seen = Vec::new();
        for bank in 0..4 {
            for index in 0..8 {
                let p = pattern_at(bank, index);
                assert!(p.iter().any(|s| s.gate && s.accent));
                assert!(p.iter().any(|s| s.slide));
                assert!(!seen.contains(&p), "patrón repetido {bank}/{index}");
                seen.push(p);
            }
        }
        assert_eq!(seen.len(), 32);
    }
}
