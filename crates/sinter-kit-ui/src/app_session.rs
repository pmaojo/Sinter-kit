//! Matriz de sesión: clips lanzables por pista/escena con estados de
//! DAW (parado, en cola parpadeante, sonando con progreso, grabando),
//! cabeceras de pista con mute/solo/arm/medidor y lanzamiento de escena.
//! La cuantización es a compás: `tick` aplica las colas al cruzar el
//! borde; la app puede forzar con `apply_queued`.

use crate::color::Color;

/// Estado de un clip de sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClipState {
    #[default]
    Stopped,
    /// Lanzado, esperando el borde de cuantización (parpadea).
    Queued,
    Playing,
    /// Sonando y pedido parar en el borde (parpadea).
    QueuedStop,
    Recording,
}

/// Un clip en una celda de la matriz.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionClip {
    pub name: String,
    pub len_bars: f32,
    pub state: ClipState,
    /// Progreso dentro del clip 0..=1 (sonando/grabando).
    pub progress: f32,
}

impl SessionClip {
    #[must_use]
    pub fn new(name: &str, len_bars: f32) -> Self {
        Self {
            name: name.into(),
            len_bars: len_bars.max(0.25),
            state: ClipState::Stopped,
            progress: 0.0,
        }
    }
}

/// Pista de sesión: cabecera + columna de clips por escena.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionTrack {
    pub name: String,
    pub color: Color,
    pub muted: bool,
    pub solo: bool,
    pub armed: bool,
    /// Nivel del medidor mini 0..=1 (lo alimenta la app).
    pub level: f32,
    pub clips: Vec<Option<SessionClip>>,
}

impl SessionTrack {
    #[must_use]
    pub fn new(name: &str, color: Color, scenes: usize) -> Self {
        Self {
            name: name.into(),
            color,
            muted: false,
            solo: false,
            armed: false,
            level: 0.0,
            clips: vec![None; scenes],
        }
    }
}

/// Documento de la matriz de sesión.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionGridDoc {
    pub tracks: Vec<SessionTrack>,
    pub scenes: Vec<String>,
    /// Celda seleccionada (pista, escena).
    pub selected: Option<(usize, usize)>,
    /// Fase visible del parpadeo de cola.
    pub blink_on: bool,
    blink_accum_s: f32,
    /// Fase dentro del compás 0..=1 para aplicar colas en el borde.
    bar_phase: f32,
}

impl Default for SessionGridDoc {
    fn default() -> Self {
        let colors = [
            Color::rgb(238, 106, 32),
            Color::rgb(62, 204, 92),
            Color::rgb(48, 140, 220),
            Color::rgb(196, 84, 220),
        ];
        let names = ["DRUMS", "BASS", "KEYS", "LEAD"];
        Self {
            tracks: names
                .iter()
                .zip(colors)
                .map(|(n, c)| SessionTrack::new(n, c, 4))
                .collect(),
            scenes: (1..=4).map(|i| format!("SCENE {i}")).collect(),
            selected: None,
            blink_on: true,
            blink_accum_s: 0.0,
            bar_phase: 0.0,
        }
    }
}

impl SessionGridDoc {
    #[must_use]
    pub fn new(tracks: Vec<SessionTrack>, scenes: Vec<String>) -> Self {
        Self {
            tracks,
            scenes,
            selected: None,
            blink_on: true,
            blink_accum_s: 0.0,
            bar_phase: 0.0,
        }
    }
    /// ¿Suena esta pista? Solo manda sobre mute, como en un DAW.
    #[must_use]
    pub fn audible(&self, track: usize) -> bool {
        let any_solo = self.tracks.iter().any(|t| t.solo);
        self.tracks
            .get(track)
            .is_some_and(|t| !t.muted && (!any_solo || t.solo))
    }
    /// Lanza/para un clip: parado→cola, cola→cancelar, sonando→cola de
    /// parada. En pista armada, celda vacía entra grabando en cola.
    /// Devuelve `true` si algo cambió.
    pub fn launch_clip(&mut self, track: usize, scene: usize) -> bool {
        self.selected = Some((track, scene));
        let Some(t) = self.tracks.get_mut(track) else {
            return false;
        };
        let Some(cell) = t.clips.get_mut(scene) else {
            return false;
        };
        match cell {
            None => {
                if t.armed {
                    *cell = Some(SessionClip {
                        name: "REC".into(),
                        len_bars: 4.0,
                        state: ClipState::Queued,
                        progress: 0.0,
                    });
                    true
                } else {
                    false
                }
            }
            Some(clip) => {
                clip.state = match clip.state {
                    ClipState::Stopped => ClipState::Queued,
                    ClipState::Queued => ClipState::Stopped,
                    ClipState::Playing | ClipState::Recording => ClipState::QueuedStop,
                    ClipState::QueuedStop => ClipState::Playing,
                };
                true
            }
        }
    }
    /// Lanza una escena: encola sus clips y para el resto en el borde.
    pub fn launch_scene(&mut self, scene: usize) -> bool {
        if scene >= self.scenes.len() {
            return false;
        }
        for t in &mut self.tracks {
            for (i, cell) in t.clips.iter_mut().enumerate() {
                if let Some(clip) = cell {
                    clip.state = if i == scene {
                        match clip.state {
                            ClipState::Playing | ClipState::Recording => clip.state,
                            _ => ClipState::Queued,
                        }
                    } else {
                        match clip.state {
                            ClipState::Playing | ClipState::Recording => ClipState::QueuedStop,
                            _ => ClipState::Stopped,
                        }
                    };
                }
            }
        }
        true
    }
    /// Aplica las colas ya (borde de cuantización): un clip sonando por
    /// pista; el que entra apaga al anterior de su pista.
    pub fn apply_queued(&mut self) {
        for t in &mut self.tracks {
            let entering = t
                .clips
                .iter()
                .position(|c| c.as_ref().is_some_and(|c| c.state == ClipState::Queued));
            for (i, cell) in t.clips.iter_mut().enumerate() {
                if let Some(clip) = cell {
                    clip.state = match clip.state {
                        ClipState::Queued => {
                            clip.progress = 0.0;
                            if t.armed && clip.name == "REC" {
                                ClipState::Recording
                            } else {
                                ClipState::Playing
                            }
                        }
                        ClipState::QueuedStop => ClipState::Stopped,
                        ClipState::Playing | ClipState::Recording
                            if entering.is_some_and(|e| e != i) =>
                        {
                            ClipState::Stopped
                        }
                        s => s,
                    };
                }
            }
        }
    }
    /// Avanza parpadeo, progreso y borde de compás según tempo.
    pub fn tick(&mut self, dt_s: f32, bpm: f32) {
        if dt_s <= 0.0 {
            return;
        }
        self.blink_accum_s += dt_s;
        while self.blink_accum_s >= 0.25 {
            self.blink_accum_s -= 0.25;
            self.blink_on = !self.blink_on;
        }
        let beats = dt_s * bpm.max(1.0) / 60.0;
        self.bar_phase += beats / 4.0;
        if self.bar_phase >= 1.0 {
            self.bar_phase %= 1.0;
            self.apply_queued();
        }
        for t in &mut self.tracks {
            for cell in t.clips.iter_mut().flatten() {
                if matches!(cell.state, ClipState::Playing | ClipState::Recording) {
                    cell.progress = (cell.progress + beats / (cell.len_bars * 4.0)) % 1.0;
                }
            }
        }
    }
    pub fn toggle_mute(&mut self, track: usize) -> bool {
        self.flip(track, |t| &mut t.muted)
    }
    pub fn toggle_solo(&mut self, track: usize) -> bool {
        self.flip(track, |t| &mut t.solo)
    }
    pub fn toggle_arm(&mut self, track: usize) -> bool {
        self.flip(track, |t| &mut t.armed)
    }
    fn flip(&mut self, track: usize, get: impl Fn(&mut SessionTrack) -> &mut bool) -> bool {
        match self.tracks.get_mut(track) {
            Some(t) => {
                let flag = get(t);
                *flag = !*flag;
                true
            }
            None => false,
        }
    }
}
