//! Bloques de lógica musical: secuenciador por pasos, euclídeo,
//! arpegiador, escalas/cuantización y divisor de reloj.

/// Paso de secuenciador: nota opcional con velocidad y probabilidad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub note: Option<u8>,
    pub velocity: f32,
    pub probability: f32,
    pub gate: f32,
}
impl Step {
    #[must_use]
    pub fn note(note: u8) -> Self {
        Self {
            note: Some(note),
            velocity: 0.9,
            probability: 1.0,
            gate: 0.8,
        }
    }
    #[must_use]
    pub fn rest() -> Self {
        Self {
            note: None,
            velocity: 0.0,
            probability: 1.0,
            gate: 0.0,
        }
    }
}

/// Secuenciador por pasos con swing y probabilidad determinista.
#[derive(Debug, Clone)]
pub struct StepSequencer {
    pub steps: Vec<Step>,
    pos: usize,
    rng: u32,
    pub swing: f32,
}
impl StepSequencer {
    #[must_use]
    pub fn new(steps: Vec<Step>) -> Self {
        Self {
            steps,
            pos: 0,
            rng: 0x1234_5678,
            swing: 0.0,
        }
    }
    pub fn reset(&mut self) {
        self.pos = 0;
    }
    /// Avanza un paso; devuelve (paso, retardo por swing en fracciones de paso).
    pub fn advance(&mut self) -> Option<(Step, f32)> {
        if self.steps.is_empty() {
            return None;
        }
        let idx = self.pos % self.steps.len();
        let mut step = self.steps[idx];
        self.pos += 1;
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let roll = self.rng as f32 / u32::MAX as f32;
        if roll > step.probability.clamp(0.0, 1.0) {
            step.note = None;
        }
        let delay = if idx % 2 == 1 {
            self.swing.clamp(0.0, 0.75) * 0.5
        } else {
            0.0
        };
        Some((step, delay))
    }
}

/// Patrón euclídeo (Björklund): `pulses` golpes en `steps`, con rotación.
#[must_use]
pub fn euclidean(pulses: usize, steps: usize, rotation: usize) -> Vec<bool> {
    if steps == 0 {
        return Vec::new();
    }
    let pulses = pulses.min(steps);
    let mut pattern: Vec<bool> = (0..steps)
        .map(|i| (i * pulses) % steps < pulses && pulses > 0)
        .collect();
    // La fórmula anterior da el reparto maximalmente par; se rota al gusto.
    if steps > 0 {
        pattern.rotate_left(rotation % steps);
    }
    pattern
}

/// Modo de arpegiador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArpMode {
    Up,
    Down,
    UpDown,
    Random,
}

/// Arpegiador sobre notas retenidas.
#[derive(Debug, Clone)]
pub struct Arpeggiator {
    notes: Vec<u8>,
    pos: usize,
    dir: i32,
    rng: u32,
    pub mode: ArpMode,
    pub octaves: u8,
}
impl Arpeggiator {
    #[must_use]
    pub fn new(mode: ArpMode) -> Self {
        Self {
            notes: Vec::new(),
            pos: 0,
            dir: 1,
            rng: 0x9e37_79b9,
            mode,
            octaves: 1,
        }
    }
    pub fn set_notes(&mut self, mut notes: Vec<u8>) {
        notes.sort_unstable();
        notes.dedup();
        self.notes = notes;
        self.pos = 0;
    }
    pub fn next_note(&mut self) -> Option<u8> {
        if self.notes.is_empty() {
            return None;
        }
        let oct = self.octaves.max(1) as usize;
        let total = self.notes.len() * oct;
        let idx = match self.mode {
            ArpMode::Up => {
                let i = self.pos % total;
                self.pos += 1;
                i
            }
            ArpMode::Down => {
                let i = total - 1 - (self.pos % total);
                self.pos += 1;
                i
            }
            ArpMode::UpDown => {
                let i = self.pos;
                if total > 1 {
                    let next = self.pos as i32 + self.dir;
                    if next >= total as i32 || next < 0 {
                        self.dir = -self.dir;
                    }
                    self.pos = (self.pos as i32 + self.dir).clamp(0, total as i32 - 1) as usize;
                }
                i.min(total - 1)
            }
            ArpMode::Random => {
                self.rng ^= self.rng << 13;
                self.rng ^= self.rng >> 17;
                self.rng ^= self.rng << 5;
                (self.rng as usize) % total
            }
        };
        let base = self.notes[idx % self.notes.len()] as i32;
        let note = base + 12 * (idx / self.notes.len()) as i32;
        u8::try_from(note.clamp(0, 127)).ok()
    }
}

/// Escala como intervalos desde la raíz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scale {
    pub root: u8,
    pub intervals: &'static [u8],
}
pub const MAJOR: &[u8] = &[0, 2, 4, 5, 7, 9, 11];
pub const MINOR: &[u8] = &[0, 2, 3, 5, 7, 8, 10];
pub const DORIAN: &[u8] = &[0, 2, 3, 5, 7, 9, 10];
pub const PENTATONIC: &[u8] = &[0, 2, 4, 7, 9];
pub const MINOR_PENTATONIC: &[u8] = &[0, 3, 5, 7, 10];
pub const PHRYGIAN_DOMINANT: &[u8] = &[0, 1, 4, 5, 7, 8, 10];

impl Scale {
    #[must_use]
    pub fn major(root: u8) -> Self {
        Self {
            root: root % 12,
            intervals: MAJOR,
        }
    }
    #[must_use]
    pub fn minor(root: u8) -> Self {
        Self {
            root: root % 12,
            intervals: MINOR,
        }
    }
    /// Cuantiza una nota MIDI a la nota de escala más cercana.
    #[must_use]
    pub fn quantize(&self, note: u8) -> u8 {
        let mut best = note;
        let mut best_dist = i32::MAX;
        for cand in 0..=127i32 {
            let pc = (cand - self.root as i32).rem_euclid(12) as u8;
            if self.intervals.contains(&pc) {
                let dist = (cand - note as i32).abs();
                if dist < best_dist {
                    best_dist = dist;
                    best = cand as u8;
                }
            }
        }
        best
    }
    /// Nota del grado `degree` (0-based, puede pasar de octava) sobre `base`.
    #[must_use]
    pub fn degree(&self, base: u8, degree: i32) -> u8 {
        let n = self.intervals.len() as i32;
        let oct = degree.div_euclid(n);
        let idx = degree.rem_euclid(n) as usize;
        (base as i32 + self.intervals[idx] as i32 + 12 * oct).clamp(0, 127) as u8
    }
}

/// Divisor/multiplicador de reloj: emite pulso cada `divide` pulsos.
#[derive(Debug, Clone)]
pub struct ClockDivider {
    pub divide: u32,
    count: u32,
}
impl ClockDivider {
    #[must_use]
    pub fn new(divide: u32) -> Self {
        Self {
            divide: divide.max(1),
            count: 0,
        }
    }
    pub fn tick(&mut self) -> bool {
        let fire = self.count.is_multiple_of(self.divide.max(1));
        self.count = self.count.wrapping_add(1);
        fire
    }
    pub fn reset(&mut self) {
        self.count = 0;
    }
}

/// Frecuencia de una nota MIDI.
#[must_use]
pub fn note_freq(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn euclidean_tresillo() {
        assert_eq!(euclidean(3, 8, 0).iter().filter(|&&b| b).count(), 3);
        assert_eq!(euclidean(5, 8, 0).iter().filter(|&&b| b).count(), 5);
        assert!(euclidean(0, 8, 0).iter().all(|&b| !b));
    }
    #[test]
    fn arp_and_scale() {
        let mut arp = Arpeggiator::new(ArpMode::Up);
        arp.set_notes(vec![64, 60, 67]);
        arp.octaves = 2;
        let seq: Vec<u8> = (0..6).filter_map(|_| arp.next_note()).collect();
        assert_eq!(seq, vec![60, 64, 67, 72, 76, 79]);
        let scale = Scale::minor(9); // La menor
        assert_eq!(scale.quantize(61), 60);
        assert_eq!(scale.degree(57, 7), 69);
    }
    #[test]
    fn sequencer_and_divider() {
        let mut seq = StepSequencer::new(vec![Step::note(60), Step::rest()]);
        assert_eq!(seq.advance().unwrap().0.note, Some(60));
        assert_eq!(seq.advance().unwrap().0.note, None);
        let mut div = ClockDivider::new(4);
        let fires: Vec<bool> = (0..8).map(|_| div.tick()).collect();
        assert_eq!(
            fires,
            vec![true, false, false, false, true, false, false, false]
        );
    }
}
