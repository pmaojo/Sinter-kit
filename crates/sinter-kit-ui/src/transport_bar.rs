//! Barra de transporte: modelo de vista sobre la máquina de estados de
//! `sinter-kit-logic` (`Transport`/`Tempo`/`TapTempo`). La UI no duplica
//! play/stop/record ni el avance: solo añade lo que es de superficie
//! (record armado con parpadeo, cuantización, metrónomo y formato LCD).
//!
//! Semántica de armado tipo DAW: `record` en parado arma/desarma (LED
//! parpadeante) sin arrancar; `play` con armado entra grabando; `record`
//! reproduciendo hace punch-in y grabando hace punch-out a reproducción.

use sinter_kit_logic::{
    MusicalPosition, TapTempo, Tempo, TimeSignature, Transport, TransportState,
};

/// Cuantización excluyente de la barra (selector segmentado).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Quantize {
    Quarter,
    Eighth,
    #[default]
    Sixteenth,
    ThirtySecond,
}

impl Quantize {
    pub const ALL: [Quantize; 4] = [
        Self::Quarter,
        Self::Eighth,
        Self::Sixteenth,
        Self::ThirtySecond,
    ];
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Quarter => "1/4",
            Self::Eighth => "1/8",
            Self::Sixteenth => "1/16",
            Self::ThirtySecond => "1/32",
        }
    }
    /// Longitud de la rejilla en negras (beats).
    #[must_use]
    pub fn beats(self) -> f64 {
        match self {
            Self::Quarter => 1.0,
            Self::Eighth => 0.5,
            Self::Sixteenth => 0.25,
            Self::ThirtySecond => 0.125,
        }
    }
    #[must_use]
    pub fn from_name(name: &str) -> Option<Quantize> {
        Self::ALL.into_iter().find(|q| q.label() == name)
    }
    #[must_use]
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|q| *q == self).unwrap_or(0)
    }
}

/// Qué subcontrol de la barra se toca (gesto y dibujo comparten zonas).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportControl {
    Play,
    Stop,
    Record,
    /// Display de posición: solo lectura en esta tanda.
    Position,
    /// Campo BPM: arrastre vertical.
    Bpm,
    BpmDown,
    BpmUp,
    Tap,
    /// Segmento de cuantización por índice en `Quantize::ALL`.
    Quantize(usize),
    Metronome,
}

/// Estado completo de la barra. El transporte y el tempo son de la capa
/// lógica; aquí vive solo el estado de superficie.
#[derive(Debug)]
pub struct TransportBarDoc {
    pub transport: Transport,
    pub signature: TimeSignature,
    /// Record armado: el próximo play graba; en parado el LED parpadea.
    pub record_armed: bool,
    /// Fase visible del parpadeo de armado (la avanza `tick`).
    pub blink_on: bool,
    blink_accum_s: f64,
    pub quantize: Quantize,
    pub metronome: bool,
    tap: TapTempo,
}

impl Clone for TransportBarDoc {
    fn clone(&self) -> Self {
        // La serie de taps en curso no se clona: es gesto efímero, no estado.
        Self {
            transport: self.transport.clone(),
            signature: self.signature,
            record_armed: self.record_armed,
            blink_on: self.blink_on,
            blink_accum_s: self.blink_accum_s,
            quantize: self.quantize,
            metronome: self.metronome,
            tap: TapTempo::default(),
        }
    }
}

impl PartialEq for TransportBarDoc {
    fn eq(&self, other: &Self) -> bool {
        self.transport.state() == other.transport.state()
            && self.transport.position_beats() == other.transport.position_beats()
            && self.transport.tempo == other.transport.tempo
            && self.transport.loop_region == other.transport.loop_region
            && self.signature == other.signature
            && self.record_armed == other.record_armed
            && self.blink_on == other.blink_on
            && self.quantize == other.quantize
            && self.metronome == other.metronome
    }
}

impl Default for TransportBarDoc {
    fn default() -> Self {
        Self::new(120.0)
    }
}

impl TransportBarDoc {
    /// Semiperíodo del parpadeo de armado.
    pub const BLINK_HALF_S: f64 = 0.5;

    #[must_use]
    pub fn new(bpm: f64) -> Self {
        Self {
            transport: Transport::new(Tempo::new(bpm)),
            signature: TimeSignature::default(),
            record_armed: false,
            blink_on: false,
            blink_accum_s: 0.0,
            quantize: Quantize::default(),
            metronome: false,
            tap: TapTempo::default(),
        }
    }
    #[must_use]
    pub fn state(&self) -> TransportState {
        self.transport.state()
    }
    #[must_use]
    pub fn bpm(&self) -> f64 {
        self.transport.tempo.bpm()
    }
    /// Fija el BPM acotado por `Tempo` (20..=400).
    pub fn set_bpm(&mut self, bpm: f64) {
        self.transport.tempo = Tempo::new(bpm);
    }
    pub fn nudge_bpm(&mut self, delta: f64) {
        self.set_bpm(self.bpm() + delta);
    }
    /// Arrastre vertical del campo BPM: `dy_px` positivo = subir.
    /// 2 px por BPM; con fino, 2 px por 0,1 BPM. Redondea a 0,1.
    pub fn drag_bpm(&mut self, start_bpm: f64, dy_px: f32, fine: bool) {
        let per_px = if fine { 0.05 } else { 0.5 };
        let bpm = start_bpm + f64::from(dy_px) * per_px;
        self.set_bpm((bpm * 10.0).round() / 10.0);
    }
    /// Tap tempo con instante monotónico en segundos; devuelve el BPM
    /// estimado cuando la serie ya da tempo (desde el segundo tap).
    pub fn tap_tempo(&mut self, now_s: f64) -> Option<f64> {
        let tempo = self.tap.tap(now_s)?;
        self.transport.tempo = tempo;
        Some(tempo.bpm())
    }
    pub fn press_play(&mut self) {
        if self.state() == TransportState::Stopped {
            if self.record_armed {
                self.transport.record();
                self.blink_on = true;
            } else {
                self.transport.play();
            }
        }
    }
    /// Stop de la capa lógica: detiene, y ya detenido vuelve al inicio.
    pub fn press_stop(&mut self) {
        self.transport.stop();
    }
    pub fn press_record(&mut self) {
        match self.state() {
            TransportState::Stopped => {
                self.record_armed = !self.record_armed;
                self.blink_on = self.record_armed;
                self.blink_accum_s = 0.0;
            }
            TransportState::Playing => {
                self.record_armed = true;
                self.blink_on = true;
                self.transport.record();
            }
            TransportState::Recording => self.transport.punch_out(),
        }
    }
    /// Segmentado excluyente: un solo valor, siempre.
    pub fn select_quantize(&mut self, index: usize) -> bool {
        match Quantize::ALL.get(index) {
            Some(q) => {
                self.quantize = *q;
                true
            }
            None => false,
        }
    }
    pub fn toggle_metronome(&mut self) {
        self.metronome = !self.metronome;
    }
    /// Avanza posición (lógica) y parpadeo de armado. Devuelve vueltas
    /// de loop completadas, como `Transport::advance`.
    pub fn tick(&mut self, dt_s: f64) -> u64 {
        let wraps = self.transport.advance(dt_s);
        if self.record_armed && self.state() != TransportState::Recording && dt_s > 0.0 {
            self.blink_accum_s += dt_s;
            while self.blink_accum_s >= Self::BLINK_HALF_S {
                self.blink_accum_s -= Self::BLINK_HALF_S;
                self.blink_on = !self.blink_on;
            }
        }
        wraps
    }
    #[must_use]
    pub fn position(&self) -> MusicalPosition {
        MusicalPosition::from_beats(self.transport.position_beats(), self.signature)
    }
    /// Posición LCD `compás.tiempo.semicorchea`, compás a 3 dígitos.
    #[must_use]
    pub fn position_text(&self) -> String {
        let p = self.position();
        format!("{:03}.{}.{}", p.bar, p.beat, p.sixteenth)
    }
    /// BPM para el campo: entero si es exacto, un decimal si no.
    #[must_use]
    pub fn bpm_text(&self) -> String {
        let bpm = self.bpm();
        if (bpm - bpm.round()).abs() < 0.05 {
            format!("{}", bpm.round() as i64)
        } else {
            format!("{bpm:.1}")
        }
    }
    #[must_use]
    pub fn signature_text(&self) -> String {
        format!(
            "{}/{}",
            self.signature.numerator, self.signature.denominator
        )
    }
    /// Despacha un toque sobre un subcontrol (sin arrastre BPM, que es
    /// gesto continuo). `now_s` monotónico para el tap. `true` si cambió.
    pub fn press(&mut self, control: TransportControl, now_s: f64) -> bool {
        match control {
            TransportControl::Play => self.press_play(),
            TransportControl::Stop => self.press_stop(),
            TransportControl::Record => self.press_record(),
            TransportControl::Position | TransportControl::Bpm => return false,
            TransportControl::BpmDown => self.nudge_bpm(-1.0),
            TransportControl::BpmUp => self.nudge_bpm(1.0),
            TransportControl::Tap => {
                let _ = self.tap_tempo(now_s);
            }
            TransportControl::Quantize(i) => return self.select_quantize(i),
            TransportControl::Metronome => self.toggle_metronome(),
        }
        true
    }
}

#[cfg(test)]
#[path = "transport_tests.rs"]
mod transport_tests;
