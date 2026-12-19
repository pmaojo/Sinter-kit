//! Patchbay de cables: documento serializable de módulos, puertos jack y
//! cables. El modelo valida dirección, tipo de señal, duplicados y ciclos
//! de audio; el gesto y el dibujo consumen la misma geometría Bézier.
//!
//! Compatibilidad con `sinter-kit-graph`: las conexiones de audio mapean a
//! aristas `módulo → módulo` ([`PatchBayDoc::graph_edges`]) listas para
//! `Connection::new(from, to)`; CV/gate/MIDI son modulación, no aristas del
//! grafo de audio, y salen por [`PatchBayDoc::modulation_edges`]. El ciclo
//! de audio se rechaza aquí con la misma regla del grafo (la realimentación
//! solo existe declarada como feedback en el grafo, no como cable normal).

use crate::color::Color;
use serde::{Deserialize, Serialize};

/// Tipo de señal de un puerto; manda el color del jack y del cable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SignalKind {
    Audio,
    Cv,
    Gate,
    Midi,
}

impl SignalKind {
    pub const ALL: [SignalKind; 4] = [Self::Audio, Self::Cv, Self::Gate, Self::Midi];
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Audio => "audio",
            Self::Cv => "cv",
            Self::Gate => "gate",
            Self::Midi => "midi",
        }
    }
    #[must_use]
    pub fn from_name(name: &str) -> Option<SignalKind> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
    /// Color de cable/jack por señal (convención modular: audio cálido,
    /// CV azul, gate amarillo, MIDI verde).
    #[must_use]
    pub fn color(self) -> Color {
        match self {
            Self::Audio => Color::rgb(214, 64, 44),
            Self::Cv => Color::rgb(36, 96, 196),
            Self::Gate => Color::rgb(238, 178, 32),
            Self::Midi => Color::rgb(38, 156, 84),
        }
    }
}

/// Dirección de un puerto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PortDir {
    In,
    Out,
}

impl PortDir {
    #[must_use]
    pub fn from_name(name: &str) -> Option<PortDir> {
        match name {
            "in" => Some(Self::In),
            "out" => Some(Self::Out),
            _ => None,
        }
    }
}

/// Caja de módulo en coordenadas normalizadas 0..=1 de la celda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchModule {
    pub id: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Puerto jack: centro normalizado 0..=1 dentro de la celda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchPort {
    pub id: String,
    pub module: String,
    pub label: String,
    pub dir: PortDir,
    pub signal: SignalKind,
    pub x: f32,
    pub y: f32,
}

impl PatchPort {
    #[must_use]
    pub fn new(
        id: &str,
        module: &str,
        label: &str,
        dir: PortDir,
        signal: SignalKind,
        at: (f32, f32),
    ) -> PatchPort {
        PatchPort {
            id: id.into(),
            module: module.into(),
            label: label.into(),
            dir,
            signal,
            x: at.0,
            y: at.1,
        }
    }
}

/// Cable enchufado: `from` es salida, `to` es entrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchCable {
    pub from: String,
    pub to: String,
    /// Color propio `#rrggbb`; `None` = color de la señal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Cable fantasma en arrastre: puerto de origen y puntero normalizado.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchGhost {
    pub from: String,
    pub x: f32,
    pub y: f32,
}

/// Documento del patchbay (lo serializable + estado de superficie).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PatchBayDoc {
    #[serde(default)]
    pub modules: Vec<PatchModule>,
    #[serde(default)]
    pub ports: Vec<PatchPort>,
    #[serde(default)]
    pub cables: Vec<PatchCable>,
    /// Cable seleccionado (Delete lo quita). Estado de superficie.
    #[serde(skip)]
    pub selected: Option<usize>,
    #[serde(skip)]
    pub hover_port: Option<String>,
    #[serde(skip)]
    pub hover_cable: Option<usize>,
    #[serde(skip)]
    pub ghost: Option<PatchGhost>,
}

impl PatchBayDoc {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_module(&mut self, id: &str, label: &str, x: f32, y: f32, w: f32, h: f32) {
        self.modules.push(PatchModule {
            id: id.into(),
            label: label.into(),
            x,
            y,
            w,
            h,
        });
    }
    pub fn add_port(&mut self, port: PatchPort) {
        self.ports.push(port);
    }
    #[must_use]
    pub fn port(&self, id: &str) -> Option<&PatchPort> {
        self.ports.iter().find(|p| p.id == id)
    }
    /// Color efectivo de un cable (propio o de su señal).
    #[must_use]
    pub fn cable_color(&self, cable: &PatchCable) -> Color {
        cable
            .color
            .as_deref()
            .and_then(Color::from_hex)
            .or_else(|| self.port(&cable.from).map(|p| p.signal.color()))
            .unwrap_or(Color::rgb(200, 200, 200))
    }
    /// ¿Se pueden enchufar estos dos puertos? Error legible si no.
    pub fn compatible(&self, a: &str, b: &str) -> Result<(String, String), String> {
        let pa = self
            .port(a)
            .ok_or_else(|| format!("puerto desconocido: '{a}'"))?;
        let pb = self
            .port(b)
            .ok_or_else(|| format!("puerto desconocido: '{b}'"))?;
        if a == b {
            return Err(format!("un puerto no se enchufa a sí mismo: '{a}'"));
        }
        if pa.dir == pb.dir {
            return Err(format!(
                "dirección incompatible: '{a}' y '{b}' son {}",
                if pa.dir == PortDir::Out {
                    "salidas"
                } else {
                    "entradas"
                }
            ));
        }
        if pa.signal != pb.signal {
            return Err(format!(
                "señal incompatible: '{a}' es {} y '{b}' es {}",
                pa.signal.name(),
                pb.signal.name()
            ));
        }
        let (from, to) = if pa.dir == PortDir::Out {
            (a, b)
        } else {
            (b, a)
        };
        Ok((from.into(), to.into()))
    }
    /// Enchufa un cable (acepta los puertos en cualquier orden) y devuelve
    /// su índice. Una entrada admite un solo cable; una salida puede
    /// repartir a varias entradas. El audio no puede cerrar ciclo.
    pub fn connect(&mut self, a: &str, b: &str) -> Result<usize, String> {
        let (from, to) = self.compatible(a, b)?;
        if self.cables.iter().any(|c| c.from == from && c.to == to) {
            return Err(format!("cable duplicado: '{from}' → '{to}'"));
        }
        if self.cables.iter().any(|c| c.to == to) {
            return Err(format!(
                "la entrada '{to}' ya tiene cable (desenchufa antes)"
            ));
        }
        let signal = self.port(&from).map(|p| p.signal);
        if signal == Some(SignalKind::Audio) && self.audio_would_cycle(&from, &to) {
            return Err(format!(
                "ciclo de audio: '{from}' → '{to}' realimenta (exige un delay explícito)"
            ));
        }
        self.cables.push(PatchCable {
            from,
            to,
            color: None,
        });
        self.selected = Some(self.cables.len() - 1);
        Ok(self.cables.len() - 1)
    }
    pub fn disconnect(&mut self, idx: usize) -> bool {
        if idx >= self.cables.len() {
            return false;
        }
        self.cables.remove(idx);
        self.selected = None;
        self.hover_cable = None;
        true
    }
    pub fn remove_selected(&mut self) -> bool {
        self.selected.is_some_and(|idx| self.disconnect(idx))
    }
}

pub use crate::patchbay_geom::{cable_controls, cable_distance, cubic_point, port_point};

#[cfg(test)]
#[path = "patchbay_tests.rs"]
mod tests;
