//! Vista de sesión (matriz pistas × escenas) con lanzamiento cuantizado.

/// Cuantización de lanzamiento de clips y escenas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LaunchQuantize {
    Immediate,
    Beat,
    #[default]
    Bar,
    TwoBars,
    FourBars,
}

impl LaunchQuantize {
    /// Duración de la rejilla en beats (0.0 para lanzamiento inmediato).
    #[must_use]
    pub fn grid_beats(self, beats_per_bar: f64) -> f64 {
        let bar = beats_per_bar.max(1.0);
        match self {
            Self::Immediate => 0.0,
            Self::Beat => 1.0,
            Self::Bar => bar,
            Self::TwoBars => bar * 2.0,
            Self::FourBars => bar * 4.0,
        }
    }
}

/// Estado de un slot de la matriz de sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SlotState {
    #[default]
    Empty,
    Stopped,
    Queued,
    Playing,
    Stopping,
}

/// Evento emitido al cruzar una frontera de cuantización.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionEvent {
    ClipStarted { track: usize, scene: usize },
    TrackStopped { track: usize },
}

/// Matriz de clips `tracks × scenes` con cola de lanzamiento cuantizado.
#[derive(Debug, Clone)]
pub struct SessionGrid {
    tracks: usize,
    scenes: usize,
    pub quantize: LaunchQuantize,
    slots: Vec<SlotState>,
}

impl SessionGrid {
    #[must_use]
    pub fn new(tracks: usize, scenes: usize) -> Self {
        Self {
            tracks,
            scenes,
            quantize: LaunchQuantize::Bar,
            slots: vec![SlotState::Empty; tracks * scenes],
        }
    }

    fn idx(&self, track: usize, scene: usize) -> Option<usize> {
        (track < self.tracks && scene < self.scenes).then_some(track * self.scenes + scene)
    }

    /// Marca un slot como poblado con un clip detenido.
    pub fn set_clip(&mut self, track: usize, scene: usize, present: bool) {
        if let Some(i) = self.idx(track, scene) {
            self.slots[i] = if present {
                SlotState::Stopped
            } else {
                SlotState::Empty
            };
        }
    }

    #[must_use]
    pub fn state(&self, track: usize, scene: usize) -> SlotState {
        self.idx(track, scene)
            .map_or(SlotState::Empty, |i| self.slots[i])
    }

    /// Solicita lanzar el clip `(track, scene)`.
    pub fn launch_clip(&mut self, track: usize, scene: usize) -> Vec<SessionEvent> {
        let Some(target) = self.idx(track, scene) else {
            return Vec::new();
        };
        if self.slots[target] == SlotState::Empty {
            return Vec::new();
        }
        if self.quantize == LaunchQuantize::Immediate {
            return self.activate_now(track, scene);
        }
        for s in 0..self.scenes {
            let i = track * self.scenes + s;
            if self.slots[i] == SlotState::Queued {
                self.slots[i] = SlotState::Stopped;
            }
        }
        self.slots[target] = SlotState::Queued;
        Vec::new()
    }

    /// Solicita lanzar toda una escena (una fila entera de clips).
    pub fn launch_scene(&mut self, scene: usize) -> Vec<SessionEvent> {
        let mut events = Vec::new();
        for track in 0..self.tracks {
            events.extend(self.launch_clip(track, scene));
        }
        events
    }

    /// Programa la parada de una pista en la próxima frontera de cuantización.
    pub fn stop_track(&mut self, track: usize) -> Vec<SessionEvent> {
        if track >= self.tracks {
            return Vec::new();
        }
        if self.quantize == LaunchQuantize::Immediate {
            return self.stop_now(track);
        }
        for s in 0..self.scenes {
            let i = track * self.scenes + s;
            if self.slots[i] == SlotState::Playing {
                self.slots[i] = SlotState::Stopping;
            } else if self.slots[i] == SlotState::Queued {
                self.slots[i] = SlotState::Stopped;
            }
        }
        Vec::new()
    }

    /// Avanza el reloj de sesión `[prev_beat, next_beat)` y dispara los clips
    /// o paradas en cola si se cruza una frontera de cuantización.
    pub fn advance(
        &mut self,
        prev_beat: f64,
        next_beat: f64,
        beats_per_bar: f64,
    ) -> Vec<SessionEvent> {
        let grid = self.quantize.grid_beats(beats_per_bar);
        if grid <= 0.0 || next_beat <= prev_beat {
            return Vec::new();
        }
        let prev_q = (prev_beat / grid).floor() as i64;
        let next_q = (next_beat / grid).floor() as i64;
        if next_q <= prev_q {
            return Vec::new();
        }
        let mut events = Vec::new();
        for track in 0..self.tracks {
            let queued = (0..self.scenes).find(|&s| self.state(track, s) == SlotState::Queued);
            if let Some(scene) = queued {
                events.extend(self.activate_now(track, scene));
                continue;
            }
            let stopping = (0..self.scenes).any(|s| self.state(track, s) == SlotState::Stopping);
            if stopping {
                events.extend(self.stop_now(track));
            }
        }
        events
    }

    fn activate_now(&mut self, track: usize, scene: usize) -> Vec<SessionEvent> {
        for s in 0..self.scenes {
            let i = track * self.scenes + s;
            if self.slots[i] != SlotState::Empty {
                self.slots[i] = if s == scene {
                    SlotState::Playing
                } else {
                    SlotState::Stopped
                };
            }
        }
        vec![SessionEvent::ClipStarted { track, scene }]
    }

    fn stop_now(&mut self, track: usize) -> Vec<SessionEvent> {
        let mut stopped = false;
        for s in 0..self.scenes {
            let i = track * self.scenes + s;
            if matches!(
                self.slots[i],
                SlotState::Playing | SlotState::Stopping | SlotState::Queued
            ) {
                self.slots[i] = SlotState::Stopped;
                stopped = true;
            }
        }
        if stopped {
            vec![SessionEvent::TrackStopped { track }]
        } else {
            Vec::new()
        }
    }
}
