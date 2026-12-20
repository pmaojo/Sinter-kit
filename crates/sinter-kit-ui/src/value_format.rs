//! Formato de lectura de valores de audio (Value Display / Parameter
//! Field): tempo, nivel, frecuencia, pan, porcentaje, semitonos y
//! tiempo en cifras estables, y parseo de lo tecleado. Implementación
//! propia; el valor real lo decide el motor, aquí solo se lee/escribe.

/// Cómo se lee un valor real en pantalla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ValueFormat {
    /// Número con la unidad declarada en el campo.
    #[default]
    Plain,
    /// BPM, un decimal si lo hay (`120`, `121.5 BPM`).
    Tempo,
    /// dB con signo; `-inf` bajo -90 dB.
    LevelDb,
    /// Hz bajo 1 kHz, kHz encima.
    Frequency,
    /// -1..=1 → `L42`, `C`, `R17`.
    Pan,
    /// 0..=1 → `42 %`.
    Percent,
    /// Semitonos con signo (`+7 st`, `-12 st`).
    Semitones,
    /// Segundos: ms bajo 1 s, `1:23.4` encima de un minuto.
    Time,
}

impl ValueFormat {
    /// Nombre en DSL/YAML.
    #[must_use]
    pub fn from_name(name: &str) -> Option<ValueFormat> {
        Some(match name {
            "plain" | "number" => Self::Plain,
            "tempo" | "bpm" => Self::Tempo,
            "level" | "db" | "level_db" => Self::LevelDb,
            "frequency" | "hz" => Self::Frequency,
            "pan" => Self::Pan,
            "percent" | "%" => Self::Percent,
            "semitones" | "st" => Self::Semitones,
            "time" | "seconds" => Self::Time,
            _ => return None,
        })
    }
    /// Nombre canónico.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Tempo => "tempo",
            Self::LevelDb => "level_db",
            Self::Frequency => "frequency",
            Self::Pan => "pan",
            Self::Percent => "percent",
            Self::Semitones => "semitones",
            Self::Time => "time",
        }
    }
    /// Lee `value` (real) con `decimals`/`unit` para `Plain`.
    #[must_use]
    pub fn format(self, value: f64, decimals: u8, unit: &str) -> String {
        match self {
            Self::Plain if unit.is_empty() => trim_zero(value, decimals),
            Self::Plain => format!("{} {unit}", trim_zero(value, decimals)),
            Self::Tempo => format!("{} BPM", trim_zero(value, 1)),
            Self::LevelDb if value <= -90.0 => "-inf dB".into(),
            Self::LevelDb => format!("{value:+.1} dB"),
            Self::Frequency if value.abs() >= 1000.0 => {
                format!("{} kHz", trim_zero(value / 1000.0, 2))
            }
            Self::Frequency => format!("{} Hz", trim_zero(value, 1)),
            Self::Pan => {
                let v = value.clamp(-1.0, 1.0);
                if v.abs() < 0.005 {
                    "C".into()
                } else if v < 0.0 {
                    format!("L{:.0}", -v * 100.0)
                } else {
                    format!("R{:.0}", v * 100.0)
                }
            }
            Self::Percent => format!("{} %", trim_zero(value * 100.0, decimals.min(1))),
            Self::Semitones => format!("{value:+.0} st"),
            Self::Time => format_time(value),
        }
    }
    /// Parsea lo tecleado (`1.2k`, `-6db`, `L40`, `42%`, `1:30`, `250ms`).
    /// `None` si no encaja; el campo conserva el valor anterior.
    #[must_use]
    pub fn parse(self, text: &str) -> Option<f64> {
        let t = text.trim().to_lowercase().replace(',', ".");
        if t.is_empty() {
            return None;
        }
        match self {
            Self::Pan => {
                if t == "c" || t == "center" || t == "centre" {
                    return Some(0.0);
                }
                let (sign, rest) = if let Some(r) = t.strip_prefix('l') {
                    (-1.0, r)
                } else if let Some(r) = t.strip_prefix('r') {
                    (1.0, r)
                } else {
                    return t.parse::<f64>().ok().map(|v| v.clamp(-1.0, 1.0));
                };
                rest.trim()
                    .parse::<f64>()
                    .ok()
                    .map(|v| sign * (v / 100.0).clamp(0.0, 1.0))
            }
            Self::Time => parse_time(&t),
            Self::Frequency => {
                if let Some(r) = t.strip_suffix("khz") {
                    r.trim().parse::<f64>().ok().map(|v| v * 1000.0)
                } else if let Some(r) = t.strip_suffix('k') {
                    r.trim().parse::<f64>().ok().map(|v| v * 1000.0)
                } else {
                    strip_unit(&t, &["hz"])
                }
            }
            Self::Percent => t
                .strip_suffix('%')
                .map_or_else(|| t.parse::<f64>().ok(), |r| r.trim().parse::<f64>().ok())
                .map(|v| v / 100.0),
            Self::LevelDb => {
                if t.starts_with("-inf") {
                    Some(-90.0)
                } else {
                    strip_unit(&t, &["db"])
                }
            }
            Self::Tempo => strip_unit(&t, &["bpm"]),
            Self::Semitones => strip_unit(&t, &["st", "semi", "semitones"]),
            Self::Plain => t
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<f64>().ok()),
        }
    }
}

fn strip_unit(t: &str, units: &[&str]) -> Option<f64> {
    let mut s = t;
    for u in units {
        if let Some(r) = s.strip_suffix(u) {
            s = r.trim();
            break;
        }
    }
    s.parse::<f64>().ok()
}

fn parse_time(t: &str) -> Option<f64> {
    if let Some(r) = t.strip_suffix("ms") {
        return r.trim().parse::<f64>().ok().map(|v| v / 1000.0);
    }
    let t = t.strip_suffix('s').map_or(t, str::trim);
    if let Some((m, s)) = t.split_once(':') {
        let (m, s) = (m.trim().parse::<f64>().ok()?, s.trim().parse::<f64>().ok()?);
        return Some(m * 60.0 + s);
    }
    t.parse::<f64>().ok()
}

fn format_time(secs: f64) -> String {
    let sign = if secs < 0.0 { "-" } else { "" };
    let a = secs.abs();
    if a < 1.0 {
        format!("{sign}{:.0} ms", a * 1000.0)
    } else if a < 60.0 {
        format!("{sign}{} s", trim_zero(a, 2))
    } else {
        let m = (a / 60.0).floor();
        format!("{sign}{m:.0}:{:04.1}", a - m * 60.0)
    }
}

/// Fijo con `decimals`, sin ceros de cola (`120.0` → `120`).
fn trim_zero(value: f64, decimals: u8) -> String {
    let s = format!("{:.*}", usize::from(decimals), value);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::ValueFormat::*;
    #[test]
    fn formats_read_like_audio() {
        assert_eq!(Tempo.format(120.0, 0, ""), "120 BPM");
        assert_eq!(LevelDb.format(-6.25, 0, ""), "-6.2 dB");
        assert_eq!(LevelDb.format(-120.0, 0, ""), "-inf dB");
        assert_eq!(Frequency.format(440.0, 0, ""), "440 Hz");
        assert_eq!(Frequency.format(12_500.0, 0, ""), "12.5 kHz");
        assert_eq!(Pan.format(-0.42, 0, ""), "L42");
        assert_eq!(Pan.format(0.0, 0, ""), "C");
        assert_eq!(Percent.format(0.425, 0, ""), "42 %");
        assert_eq!(Semitones.format(7.0, 0, ""), "+7 st");
        assert_eq!(Time.format(0.25, 0, ""), "250 ms");
        assert_eq!(Time.format(83.4, 0, ""), "1:23.4");
    }
    #[test]
    fn parse_roundtrips() {
        assert_eq!(Frequency.parse("1.2k"), Some(1200.0));
        assert_eq!(Pan.parse("L40"), Some(-0.4));
        assert_eq!(Percent.parse("42%"), Some(0.42));
        assert_eq!(Time.parse("1:30"), Some(90.0));
        assert_eq!(Time.parse("250ms"), Some(0.25));
        assert_eq!(LevelDb.parse("-6 db"), Some(-6.0));
        assert_eq!(Tempo.parse("basura"), None);
    }
}
