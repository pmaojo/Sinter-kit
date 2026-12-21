//! Reproductor y grabador de automatización (`Read`, `Touch`, `Latch`, `Write`).
//!
//! Opera sobre las [`AutomationLane`] de cada [`crate::Track`] del
//! [`Project`] en el hilo de control, respetando gestos activos para no
//! pelear con el usuario. Un parámetro se identifica por `(pista, nombre)`.

use crate::document::{AutomationLane, Project};
use std::collections::BTreeMap;

/// Modo de automatización estándar de DAW.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutomationMode {
    Off,
    #[default]
    Read,
    /// Graba mientras el usuario sostiene el control; al soltar vuelve a leer.
    Touch,
    /// Graba al tocar y mantiene el último valor hasta parar el transporte.
    Latch,
    /// Sobrescribe continuamente con el valor actual mientras reproduce.
    Write,
}

/// Valor evaluado de un parámetro automatizado.
#[derive(Debug, Clone, PartialEq)]
pub struct AutomationValue {
    pub track_id: u64,
    pub param: String,
    pub value: f32,
}

#[derive(Debug, Clone, Default)]
struct ParamState {
    mode: AutomationMode,
    touched: bool,
    latched_value: Option<f32>,
}

type Key = (u64, String);

fn key(track_id: u64, param: &str) -> Key {
    (track_id, param.to_string())
}

/// Evalúa y graba automatización sobre un [`Project`].
#[derive(Debug, Default)]
pub struct AutomationPlayer {
    states: BTreeMap<Key, ParamState>,
}

impl AutomationPlayer {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_mode(&mut self, track_id: u64, param: &str, mode: AutomationMode) {
        let entry = self.states.entry(key(track_id, param)).or_default();
        entry.mode = mode;
        if mode != AutomationMode::Latch {
            entry.latched_value = None;
        }
    }

    #[must_use]
    pub fn mode(&self, track_id: u64, param: &str) -> AutomationMode {
        self.states
            .get(&key(track_id, param))
            .map_or(AutomationMode::Read, |s| s.mode)
    }

    /// Marca el inicio de un gesto de usuario sobre el parámetro.
    pub fn begin_touch(&mut self, track_id: u64, param: &str) {
        self.states.entry(key(track_id, param)).or_default().touched = true;
    }

    /// Marca el fin del gesto. En `Touch` vuelve a leer la lane; en
    /// `Latch` el último valor sigue mandando hasta el Stop.
    pub fn end_touch(&mut self, track_id: u64, param: &str) {
        if let Some(st) = self.states.get_mut(&key(track_id, param)) {
            st.touched = false;
        }
    }

    /// Libera todos los valores *latched* (al pulsar Stop en el transporte).
    pub fn on_transport_stop(&mut self) {
        for st in self.states.values_mut() {
            st.touched = false;
            st.latched_value = None;
        }
    }

    /// Registra un punto si el modo del parámetro permite escritura ahora.
    ///
    /// Devuelve `true` si el punto se escribió (la pista debe existir).
    pub fn record_point(
        &mut self,
        project: &mut Project,
        track_id: u64,
        param: &str,
        beat: f32,
        value: f32,
    ) -> bool {
        let st = self.states.entry(key(track_id, param)).or_default();
        let value = value.clamp(0.0, 1.0);
        let can_write = match st.mode {
            AutomationMode::Off | AutomationMode::Read => false,
            AutomationMode::Touch => st.touched,
            AutomationMode::Latch => {
                if st.touched {
                    st.latched_value = Some(value);
                }
                st.latched_value.is_some()
            }
            AutomationMode::Write => true,
        };
        if !can_write {
            return false;
        }
        // En Latch sin gesto se escribe el valor retenido, no el entrante.
        let written = if st.mode == AutomationMode::Latch && !st.touched {
            st.latched_value.unwrap_or(value)
        } else {
            value
        };
        let Some(track) = project.track_mut(track_id) else {
            return false;
        };
        let lane = match track.automation.iter().position(|l| l.param == param) {
            Some(i) => &mut track.automation[i],
            None => {
                track.automation.push(AutomationLane::new(param));
                let last = track.automation.len() - 1;
                &mut track.automation[last]
            }
        };
        lane.set_point(beat, written);
        true
    }

    /// Evalúa todas las lanes en `beat`, omitiendo parámetros en `Off` o
    /// sostenidos por el usuario (su gesto manda).
    #[must_use]
    pub fn evaluate(&self, project: &Project, beat: f32) -> Vec<AutomationValue> {
        let mut out = Vec::new();
        for track in &project.tracks {
            for lane in &track.automation {
                let st = self.states.get(&key(track.id, &lane.param));
                let mode = st.map_or(AutomationMode::Read, |s| s.mode);
                if mode == AutomationMode::Off || st.is_some_and(|s| s.touched) {
                    continue;
                }
                let latched = st.and_then(|s| s.latched_value);
                if let Some(value) = latched.or_else(|| lane.value_at(beat)) {
                    out.push(AutomationValue {
                        track_id: track.id,
                        param: lane.param.clone(),
                        value,
                    });
                }
            }
        }
        out
    }
}
