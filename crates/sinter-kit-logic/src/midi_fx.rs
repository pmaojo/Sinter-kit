//! Cadena de efectos MIDI en el hilo de control: transposición,
//! cuantización a escala, acordes, eco, dinámica de velocidad y
//! note-repeat. Trabaja sobre notas con tiempo en beats, así se compone
//! igual en vivo (bloque a bloque) que offline sobre un clip.

use crate::sequencer::Scale;

/// Nota con tiempo musical que atraviesa la cadena.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FxNote {
    pub beat: f64,
    pub len: f64,
    pub note: u8,
    /// Velocidad normalizada 0..=1.
    pub velocity: f32,
}

impl FxNote {
    #[must_use]
    pub fn new(beat: f64, len: f64, note: u8, velocity: f32) -> Self {
        Self {
            beat,
            len,
            note,
            velocity,
        }
    }
}

/// Un efecto MIDI: transforma una lista de notas en otra.
pub trait MidiFx: Send {
    fn process(&mut self, input: Vec<FxNote>) -> Vec<FxNote>;
}

/// Desplaza todas las notas `semitones` (recorta a 0..=127).
#[derive(Debug, Clone, Copy)]
pub struct Transpose(pub i8);

impl MidiFx for Transpose {
    fn process(&mut self, mut input: Vec<FxNote>) -> Vec<FxNote> {
        for n in &mut input {
            n.note = (i16::from(n.note) + i16::from(self.0)).clamp(0, 127) as u8;
        }
        input
    }
}

/// Lleva cada nota a la más cercana de la escala.
#[derive(Debug, Clone, Copy)]
pub struct ScaleQuantize(pub Scale);

impl MidiFx for ScaleQuantize {
    fn process(&mut self, mut input: Vec<FxNote>) -> Vec<FxNote> {
        for n in &mut input {
            n.note = self.0.quantize(n.note);
        }
        input
    }
}

/// Añade notas a intervalos fijos de cada nota (acorde paralelo).
#[derive(Debug, Clone, Default)]
pub struct ChordFx {
    pub intervals: Vec<i8>,
}

impl MidiFx for ChordFx {
    fn process(&mut self, input: Vec<FxNote>) -> Vec<FxNote> {
        let mut out = Vec::with_capacity(input.len() * (1 + self.intervals.len()));
        for n in input {
            out.push(n);
            for &iv in &self.intervals {
                let note = i16::from(n.note) + i16::from(iv);
                if (0..=127).contains(&note) {
                    out.push(FxNote {
                        note: note as u8,
                        ..n
                    });
                }
            }
        }
        out
    }
}

/// Eco MIDI: `repeats` copias cada `delay` beats, velocidad × `feedback`.
#[derive(Debug, Clone, Copy)]
pub struct Echo {
    pub delay: f64,
    pub repeats: u8,
    pub feedback: f32,
}

impl MidiFx for Echo {
    fn process(&mut self, input: Vec<FxNote>) -> Vec<FxNote> {
        let mut out = Vec::with_capacity(input.len() * (1 + usize::from(self.repeats)));
        for n in input {
            out.push(n);
            let mut vel = n.velocity;
            for k in 1..=self.repeats {
                vel *= self.feedback.clamp(0.0, 1.0);
                if vel <= 0.001 {
                    break;
                }
                out.push(FxNote {
                    beat: n.beat + self.delay * f64::from(k),
                    velocity: vel,
                    ..n
                });
            }
        }
        out
    }
}

/// Curva de velocidad: `min + (max - min) * v^curve`; `curve` < 1 comprime
/// hacia fuerte, > 1 hacia suave. `fixed` ignora la entrada.
#[derive(Debug, Clone, Copy)]
pub struct VelocityDynamics {
    pub min: f32,
    pub max: f32,
    pub curve: f32,
    pub fixed: Option<f32>,
}

impl Default for VelocityDynamics {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 1.0,
            curve: 1.0,
            fixed: None,
        }
    }
}

impl MidiFx for VelocityDynamics {
    fn process(&mut self, mut input: Vec<FxNote>) -> Vec<FxNote> {
        for n in &mut input {
            n.velocity = match self.fixed {
                Some(v) => v,
                None => {
                    let shaped = n.velocity.clamp(0.0, 1.0).powf(self.curve.max(0.01));
                    self.min + (self.max - self.min) * shaped
                }
            }
            .clamp(0.0, 1.0);
        }
        input
    }
}

/// Note-repeat de pad: trocea cada nota en golpes de `rate` beats con
/// `gate` (0..1) de duración relativa, como mantener un pad con repeat.
#[derive(Debug, Clone, Copy)]
pub struct NoteRepeat {
    pub rate: f64,
    pub gate: f64,
}

impl MidiFx for NoteRepeat {
    fn process(&mut self, input: Vec<FxNote>) -> Vec<FxNote> {
        if self.rate <= 0.0 {
            return input;
        }
        let mut out = Vec::new();
        for n in input {
            let hits = (n.len / self.rate).ceil().max(1.0) as usize;
            for k in 0..hits {
                let beat = n.beat + self.rate * k as f64;
                let len = (self.rate * self.gate.clamp(0.05, 1.0)).min(n.beat + n.len - beat);
                out.push(FxNote { beat, len, ..n });
            }
        }
        out
    }
}

/// Cadena ordenada de efectos; la salida se ordena por beat y nota.
#[derive(Default)]
pub struct MidiFxChain {
    stages: Vec<Box<dyn MidiFx>>,
}

impl MidiFxChain {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Añade un efecto al final (estilo builder).
    #[must_use]
    pub fn with(mut self, fx: impl MidiFx + 'static) -> Self {
        self.stages.push(Box::new(fx));
        self
    }

    pub fn push(&mut self, fx: impl MidiFx + 'static) {
        self.stages.push(Box::new(fx));
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.stages.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stages.is_empty()
    }

    pub fn process(&mut self, input: Vec<FxNote>) -> Vec<FxNote> {
        let mut notes = input;
        for stage in &mut self.stages {
            notes = stage.process(notes);
        }
        notes.sort_by(|a, b| a.beat.total_cmp(&b.beat).then(a.note.cmp(&b.note)));
        notes
    }
}
