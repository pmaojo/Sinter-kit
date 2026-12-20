//! Rack de dispositivos: cadenas paralelas (cada una con su cadena
//! de tarjetas, ganancia, pan, mute/solo) y 8 macros que mapean a
//! parámetros con rango y curva, como un instrument/effect rack.
//! El modelo decide valores; el host aplica los `(target, valor)`.

use crate::app_device::DeviceCard;
use crate::color::Color;

/// Curva de mapeo de macro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MacroCurve {
    #[default]
    Linear,
    /// Suave al principio (x²).
    Exponential,
    /// Suave al final (√x).
    Logarithmic,
    /// Invertida (1−x).
    Inverted,
}

impl MacroCurve {
    #[must_use]
    pub fn apply(self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        match self {
            Self::Linear => x,
            Self::Exponential => x * x,
            Self::Logarithmic => x.sqrt(),
            Self::Inverted => 1.0 - x,
        }
    }
    #[must_use]
    pub fn from_name(name: &str) -> Option<MacroCurve> {
        Some(match name {
            "linear" => Self::Linear,
            "exponential" | "exp" => Self::Exponential,
            "logarithmic" | "log" => Self::Logarithmic,
            "inverted" | "inv" => Self::Inverted,
            _ => return None,
        })
    }
}

/// Un destino mapeado desde una macro: parámetro y rango de salida.
#[derive(Debug, Clone, PartialEq)]
pub struct MacroMapping {
    /// Identidad del parámetro, p. ej. `chain0.filter.cutoff`.
    pub target: String,
    pub min: f32,
    pub max: f32,
    pub curve: MacroCurve,
}

impl MacroMapping {
    #[must_use]
    pub fn new(target: &str, min: f32, max: f32) -> Self {
        Self {
            target: target.into(),
            min,
            max,
            curve: MacroCurve::Linear,
        }
    }
    /// Valor de salida para una posición de macro 0..=1.
    #[must_use]
    pub fn value_at(&self, macro_value: f32) -> f32 {
        self.min + (self.max - self.min) * self.curve.apply(macro_value)
    }
}

/// Uno de los 8 macros del rack.
#[derive(Debug, Clone, PartialEq)]
pub struct RackMacro {
    pub name: String,
    pub value: f32,
    pub mappings: Vec<MacroMapping>,
}

impl RackMacro {
    #[must_use]
    pub fn new(name: &str, value: f32) -> Self {
        Self {
            name: name.into(),
            value: value.clamp(0.0, 1.0),
            mappings: Vec::new(),
        }
    }
}

/// Cadena paralela del rack.
#[derive(Debug, Clone, PartialEq)]
pub struct RackChain {
    pub name: String,
    pub color: Color,
    pub devices: Vec<DeviceCard>,
    /// Ganancia de cadena 0..=1 (0,75 ≈ unidad, como el fader).
    pub gain: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
}

impl RackChain {
    #[must_use]
    pub fn new(name: &str, color: Color) -> Self {
        Self {
            name: name.into(),
            color,
            devices: Vec::new(),
            gain: 0.75,
            pan: 0.5,
            mute: false,
            solo: false,
        }
    }
    #[must_use]
    pub fn audible(&self, any_solo: bool) -> bool {
        !self.mute && (!any_solo || self.solo)
    }
}

/// Documento del rack: 8 macros + cadenas paralelas.
#[derive(Debug, Clone, PartialEq)]
pub struct RackDoc {
    pub macros: [RackMacro; 8],
    pub chains: Vec<RackChain>,
    pub selected_chain: Option<usize>,
    pub selected_macro: usize,
}

impl Default for RackDoc {
    fn default() -> Self {
        let macro_names = [
            "Cutoff", "Reso", "Drive", "Space", "Motion", "Tone", "Width", "Mix",
        ];
        let mut macros: [RackMacro; 8] =
            std::array::from_fn(|i| RackMacro::new(macro_names[i], 0.5));
        macros[0]
            .mappings
            .push(MacroMapping::new("chain0.filter.cutoff", 0.1, 1.0));
        macros[3].mappings.push(MacroMapping {
            curve: MacroCurve::Exponential,
            ..MacroMapping::new("chain1.reverb.mix", 0.0, 0.8)
        });
        let mut dry = RackChain::new("Dry", Color::rgb(238, 106, 32));
        dry.devices = vec![
            DeviceCard::new("Ladder", "FILTER", Color::rgb(238, 106, 32)),
            DeviceCard::new("Glue", "COMP", Color::rgb(62, 204, 92)),
        ];
        let mut wet = RackChain::new("Wet", Color::rgb(48, 140, 220));
        wet.devices = vec![
            DeviceCard::new("Tape Echo", "DELAY", Color::rgb(48, 140, 220)),
            DeviceCard::new("Hall", "REVERB", Color::rgb(196, 84, 220)),
        ];
        wet.gain = 0.6;
        Self {
            macros,
            chains: vec![dry, wet],
            selected_chain: Some(0),
            selected_macro: 0,
        }
    }
}

impl RackDoc {
    /// Fija un macro y devuelve los `(target, valor)` a aplicar.
    pub fn set_macro(&mut self, idx: usize, value: f32) -> Vec<(String, f32)> {
        let Some(m) = self.macros.get_mut(idx) else {
            return Vec::new();
        };
        m.value = value.clamp(0.0, 1.0);
        self.selected_macro = idx;
        m.mappings
            .iter()
            .map(|map| (map.target.clone(), map.value_at(m.value)))
            .collect()
    }

    /// Todos los valores mapeados actuales (al cargar el rack).
    #[must_use]
    pub fn mapped_values(&self) -> Vec<(String, f32)> {
        self.macros
            .iter()
            .flat_map(|m| {
                m.mappings
                    .iter()
                    .map(|map| (map.target.clone(), map.value_at(m.value)))
            })
            .collect()
    }

    /// Añade una cadena paralela vacía; devuelve su índice.
    pub fn add_chain(&mut self, name: &str, color: Color) -> usize {
        self.chains.push(RackChain::new(name, color));
        self.selected_chain = Some(self.chains.len() - 1);
        self.chains.len() - 1
    }
    pub fn remove_chain(&mut self, idx: usize) -> bool {
        if idx >= self.chains.len() || self.chains.len() <= 1 {
            return false;
        }
        self.chains.remove(idx);
        self.selected_chain = Some(idx.min(self.chains.len() - 1));
        true
    }
    pub fn toggle_chain_mute(&mut self, idx: usize) -> bool {
        match self.chains.get_mut(idx) {
            Some(c) => {
                c.mute = !c.mute;
                true
            }
            None => false,
        }
    }
    pub fn toggle_chain_solo(&mut self, idx: usize) -> bool {
        match self.chains.get_mut(idx) {
            Some(c) => {
                c.solo = !c.solo;
                true
            }
            None => false,
        }
    }
    #[must_use]
    pub fn any_solo(&self) -> bool {
        self.chains.iter().any(|c| c.solo)
    }
    /// Bypass de un dispositivo de una cadena.
    pub fn toggle_device_bypass(&mut self, chain: usize, device: usize) -> bool {
        match self
            .chains
            .get_mut(chain)
            .and_then(|c| c.devices.get_mut(device))
        {
            Some(d) => {
                d.bypassed = !d.bypassed;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macros_map_and_chains_solo() {
        let mut rack = RackDoc::default();
        let out = rack.set_macro(0, 1.0);
        assert_eq!(out, vec![("chain0.filter.cutoff".into(), 1.0)]);
        let out = rack.set_macro(3, 0.5);
        assert!((out[0].1 - 0.2).abs() < 1e-6, "curva exponencial");
        assert_eq!(rack.mapped_values().len(), 2);
        assert!(rack.toggle_chain_solo(1));
        assert!(!rack.chains[0].audible(rack.any_solo()));
        assert!(rack.chains[1].audible(rack.any_solo()));
        let idx = rack.add_chain("Sub", Color::rgb(1, 2, 3));
        assert!(rack.remove_chain(idx));
        assert!(rack.toggle_device_bypass(0, 0));
        assert!(rack.chains[0].devices[0].bypassed);
    }
}
