//! Mesa completa sobre `ChannelStrip`: canales, retornos de los
//! sends y master, con suma de envíos pre/post-fader.

use crate::color::Color;
use crate::mixer::{ChannelStrip, StripKind};

/// Mesa completa: canales, retornos de sends y master.
#[derive(Debug, Clone, PartialEq)]
pub struct MixerDoc {
    pub channels: Vec<ChannelStrip>,
    pub returns: Vec<ChannelStrip>,
    pub master: ChannelStrip,
    /// Nombres de los dos buses de send (p. ej. `Reverb`, `Delay`).
    pub send_names: [String; 2],
    /// Strip seleccionado: índice en canales+retornos+master.
    pub selected: usize,
}

impl Default for MixerDoc {
    fn default() -> Self {
        let strip = |name: &str, kind: StripKind, color: Color| ChannelStrip {
            name: name.into(),
            kind,
            color,
            ..ChannelStrip::default()
        };
        let mut kick = strip("Kick", StripKind::Channel, Color::rgb(238, 106, 32));
        kick.send_a = 0.2;
        let mut snare = strip("Snare", StripKind::Channel, Color::rgb(62, 204, 92));
        snare.send_a = 0.45;
        snare.send_b = 0.25;
        let mut bass = strip("Bass", StripKind::Channel, Color::rgb(48, 140, 220));
        bass.pan = 0.5;
        let mut keys = strip("Keys", StripKind::Channel, Color::rgb(196, 84, 220));
        keys.send_a = 0.6;
        keys.send_b = 0.4;
        keys.pan = 0.65;
        Self {
            channels: vec![kick, snare, bass, keys],
            returns: vec![
                strip("Reverb", StripKind::Return, Color::rgb(120, 180, 255)),
                strip("Delay", StripKind::Return, Color::rgb(255, 190, 90)),
            ],
            master: strip("Master", StripKind::Master, Color::rgb(230, 230, 230)),
            send_names: ["Reverb".into(), "Delay".into()],
            selected: 0,
        }
    }
}

impl MixerDoc {
    /// Todos los strips en orden de mesa.
    pub fn strips(&self) -> Vec<&ChannelStrip> {
        self.channels
            .iter()
            .chain(&self.returns)
            .chain(std::iter::once(&self.master))
            .collect()
    }
    pub fn strip_mut(&mut self, idx: usize) -> Option<&mut ChannelStrip> {
        let n = self.channels.len();
        let r = self.returns.len();
        if idx < n {
            self.channels.get_mut(idx)
        } else if idx < n + r {
            self.returns.get_mut(idx - n)
        } else if idx == n + r {
            Some(&mut self.master)
        } else {
            None
        }
    }
    #[must_use]
    pub fn any_solo(&self) -> bool {
        self.channels.iter().chain(&self.returns).any(|c| c.solo)
    }
    /// Suma de envíos que llega a un retorno (0 = send A, 1 = B),
    /// ya con pre/post y mute de cada canal.
    #[must_use]
    pub fn return_input(&self, send: usize) -> f32 {
        self.channels.iter().map(|c| c.send_level(send == 1)).sum()
    }
    pub fn move_selection(&mut self, delta: i32) {
        let len = self.channels.len() + self.returns.len() + 1;
        self.selected = (self.selected as i32 + delta).clamp(0, len as i32 - 1) as usize;
    }
    /// Ajusta el fader del seleccionado (teclado/rueda).
    pub fn nudge_selected_fader(&mut self, delta: f32) {
        let idx = self.selected;
        if let Some(strip) = self.strip_mut(idx) {
            strip.fader = (strip.fader + delta).clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_returns_sum_sends_pre_post() {
        let mut mixer = MixerDoc::default();
        // Post-fader a unidad: 0,2+0,45+0+0,6.
        assert!((mixer.return_input(0) - 1.25).abs() < 1e-6);
        mixer.channels[1].mute = true;
        assert!(
            (mixer.return_input(0) - 0.8).abs() < 1e-6,
            "mute calla post"
        );
        mixer.channels[1].send_pre_a = true;
        assert!(
            (mixer.return_input(0) - 1.25).abs() < 1e-6,
            "pre ignora mute"
        );
        mixer.move_selection(99);
        assert_eq!(mixer.selected, 6);
        mixer.nudge_selected_fader(-0.25);
        assert_eq!(mixer.master.fader, 0.5);
    }
}
