//! Cadena de dispositivos horizontal: tarjetas con bypass, colapso y
//! reorden por arrastre, como la cadena de un DAW.

use crate::color::Color;

/// Una tarjeta de dispositivo en la cadena.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceCard {
    pub name: String,
    /// Tipo visible: EQ, COMP, DELAY…
    pub kind: String,
    pub color: Color,
    pub bypassed: bool,
    pub collapsed: bool,
    /// Valor principal 0..=1 (mini knob de la tarjeta).
    pub value: f32,
}

impl DeviceCard {
    #[must_use]
    pub fn new(name: &str, kind: &str, color: Color) -> Self {
        Self {
            name: name.into(),
            kind: kind.into(),
            color,
            bypassed: false,
            collapsed: false,
            value: 0.5,
        }
    }
    /// Ancho de la tarjeta según colapso.
    #[must_use]
    pub fn width(&self) -> f32 {
        if self.collapsed {
            54.0
        } else {
            190.0
        }
    }
}

/// Documento de la cadena de dispositivos.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceChainDoc {
    pub devices: Vec<DeviceCard>,
    pub selected: Option<usize>,
    /// Tarjeta en arrastre y posición del fantasma (coords de panel).
    pub drag_device: Option<usize>,
    pub drag_pos: (f32, f32),
    pub dragging: bool,
}

impl Default for DeviceChainDoc {
    fn default() -> Self {
        let d = |n: &str, k: &str, c: Color, v: f32| DeviceCard {
            value: v,
            ..DeviceCard::new(n, k, c)
        };
        Self {
            devices: vec![
                d("Ladder", "FILTER", Color::rgb(238, 106, 32), 0.68),
                d("Glue", "COMP", Color::rgb(62, 204, 92), 0.42),
                d("Tape Echo", "DELAY", Color::rgb(48, 140, 220), 0.35),
                d("Hall", "REVERB", Color::rgb(196, 84, 220), 0.28),
            ],
            selected: Some(0),
            drag_device: None,
            drag_pos: (0.0, 0.0),
            dragging: false,
        }
    }
}

impl DeviceChainDoc {
    pub fn toggle_bypass(&mut self, idx: usize) -> bool {
        match self.devices.get_mut(idx) {
            Some(d) => {
                d.bypassed = !d.bypassed;
                true
            }
            None => false,
        }
    }
    pub fn toggle_collapsed(&mut self, idx: usize) -> bool {
        match self.devices.get_mut(idx) {
            Some(d) => {
                d.collapsed = !d.collapsed;
                true
            }
            None => false,
        }
    }
    /// Mueve una tarjeta a otra posición (reorden por arrastre).
    pub fn move_device(&mut self, from: usize, to: usize) -> bool {
        if from >= self.devices.len() || to >= self.devices.len() || from == to {
            return false;
        }
        let card = self.devices.remove(from);
        self.devices.insert(to, card);
        self.selected = Some(to);
        true
    }
    pub fn remove_device(&mut self, idx: usize) -> bool {
        if idx >= self.devices.len() {
            return false;
        }
        self.devices.remove(idx);
        self.selected = None;
        true
    }
    /// Ancho total de la cadena con separaciones.
    #[must_use]
    pub fn total_width(&self, gap: f32) -> f32 {
        self.devices.iter().map(DeviceCard::width).sum::<f32>()
            + gap * self.devices.len().saturating_sub(1) as f32
    }
}
