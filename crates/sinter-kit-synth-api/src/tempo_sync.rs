//! Parámetros de velocidad o tiempo atados al tempo.
//!
//! Un parámetro sincronizado no guarda hercios ni milisegundos sino una **marca**: un número muy
//! negativo que dice la unidad y la división. Así viaja como un valor cualquiera (proyectos,
//! órdenes) y se convierte en el valor real, con el tempo que haya, justo antes de llegar al
//! motor ([`resolve`]).

/// Las marcas son `<= BASE`; ningún parámetro de audio llega tan abajo.
const BASE: f32 = -10_000.0;
const STRIDE: i32 = 100;

/// Redondeo con `libm` en ambas configuraciones: en `no_std` no hay `f32::round`, y con `std`
/// el cfg dejaba la función en `x.round()` (const), que clippy pide marcar `const fn` aunque la
/// rama `no_std` no pueda serlo.
fn round(x: f32) -> f32 {
    libm::roundf(x)
}

/// `f32::ln` (en `no_std` solo hay `libm`).
fn ln(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.ln()
    }
    #[cfg(not(feature = "std"))]
    {
        libm::logf(x)
    }
}

/// `true` si `name` contiene `needle` (en minúsculas) sin distinguir mayúsculas; sin asignar.
fn contains_ci(name: &str, needle: &str) -> bool {
    let (h, n) = (name.as_bytes(), needle.as_bytes());
    h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

/// Divisiones, de la más corta a la más larga: rótulo y duración en negras.
pub const DIVISIONS: [(&str, f32); 15] = [
    ("1/32", 0.125),
    ("1/16T", 1.0 / 6.0),
    ("1/16", 0.25),
    ("1/8T", 1.0 / 3.0),
    ("1/16.", 0.375),
    ("1/8", 0.5),
    ("1/4T", 2.0 / 3.0),
    ("1/8.", 0.75),
    ("1/4", 1.0),
    ("1/2T", 4.0 / 3.0),
    ("1/4.", 1.5),
    ("1/2", 2.0),
    ("1 BAR", 4.0),
    ("2 BAR", 8.0),
    ("4 BAR", 16.0),
];

/// En qué se mide el parámetro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeUnit {
    /// Velocidad de un LFO: un ciclo por división.
    Hertz,
    /// Tiempo en milisegundos.
    Millis,
    /// Tiempo en segundos.
    Seconds,
}

impl TimeUnit {
    /// La unidad de un parámetro que tiene sentido sincronizar, por su nombre y su unidad
    /// (`Hz`, `ms`, `s`): velocidades de LFO, vibrato o trémolo y tiempos de eco.
    #[must_use]
    pub fn of(name: &str, unit: &str) -> Option<Self> {
        let rate = (contains_ci(name, "rate") || contains_ci(name, "speed"))
            && !contains_ci(name, "sample");
        let echo = contains_ci(name, "delay time");
        match unit {
            "Hz" if rate => Some(Self::Hertz),
            "ms" if echo => Some(Self::Millis),
            "s" if echo => Some(Self::Seconds),
            _ => None,
        }
    }

    /// El valor real de la división `division` a `bpm`.
    #[must_use]
    pub fn value(self, division: usize, bpm: f32) -> f32 {
        let beats = DIVISIONS[division.min(DIVISIONS.len() - 1)].1;
        let seconds = beats * 60.0 / bpm.max(20.0);
        match self {
            Self::Hertz => 1.0 / seconds,
            Self::Millis => seconds * 1000.0,
            Self::Seconds => seconds,
        }
    }

    /// La marca que representa la división `division`.
    #[must_use]
    pub fn mark(self, division: usize) -> f32 {
        let division = division.min(DIVISIONS.len() - 1) as i32;
        BASE - (self as i32 * STRIDE + division) as f32
    }

    /// La división que corresponde a la posición `0..1` del mando: a la derecha, más rápido
    /// (en hercios) o más largo (en tiempo).
    #[must_use]
    pub fn division_at(self, position: f32) -> usize {
        let last = (DIVISIONS.len() - 1) as f32;
        let step = round(position.clamp(0.0, 1.0) * last);
        match self {
            Self::Hertz => (last - step) as usize,
            _ => step as usize,
        }
    }

    /// Inversa de [`Self::division_at`].
    #[must_use]
    pub fn position(self, division: usize) -> f32 {
        let last = (DIVISIONS.len() - 1) as f32;
        let step = division.min(DIVISIONS.len() - 1) as f32 / last;
        match self {
            Self::Hertz => 1.0 - step,
            _ => step,
        }
    }

    /// La división más parecida a `value` a `bpm`.
    #[must_use]
    pub fn nearest(self, value: f32, bpm: f32) -> usize {
        let distance = |d: usize| ln(self.value(d, bpm) / value.max(1e-3)).abs();
        (0..DIVISIONS.len())
            .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
            .unwrap_or(0)
    }
}

/// La unidad y la división de una marca; `None` si es un valor normal.
#[must_use]
pub fn parse(value: f32) -> Option<(TimeUnit, usize)> {
    if !value.is_finite() || value > BASE {
        return None;
    }
    let code = round(BASE - value) as i32;
    let unit = match code / STRIDE {
        0 => TimeUnit::Hertz,
        1 => TimeUnit::Millis,
        2 => TimeUnit::Seconds,
        _ => return None,
    };
    let division = (code % STRIDE) as usize;
    (division < DIVISIONS.len()).then_some((unit, division))
}

/// El valor que debe recibir el motor: convierte las marcas y deja lo demás como está.
#[must_use]
pub fn resolve(value: f32, bpm: f32) -> f32 {
    match parse(value) {
        Some((unit, division)) => unit.value(division, bpm),
        None => value,
    }
}

/// El rótulo de una marca (`"1/8"`).
#[must_use]
pub fn label(value: f32) -> Option<&'static str> {
    parse(value).map(|(_, division)| DIVISIONS[division].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_survive_a_round_trip_and_follow_the_tempo() {
        for unit in [TimeUnit::Hertz, TimeUnit::Millis, TimeUnit::Seconds] {
            for d in 0..DIVISIONS.len() {
                assert_eq!(parse(unit.mark(d)), Some((unit, d)));
                assert_eq!(unit.division_at(unit.position(d)), d);
            }
        }
        // Una negra a 120 BPM: 2 Hz, 500 ms.
        assert_eq!(resolve(TimeUnit::Hertz.mark(8), 120.0), 2.0);
        assert_eq!(resolve(TimeUnit::Millis.mark(8), 120.0), 500.0);
        assert_eq!(resolve(TimeUnit::Millis.mark(8), 60.0), 1000.0);
        assert_eq!(resolve(-60.0, 120.0), -60.0);
        assert_eq!(TimeUnit::of("Sample Rate", "Hz"), None);
        assert_eq!(TimeUnit::of("LFO 2 Rate", "Hz"), Some(TimeUnit::Hertz));
    }
}
