//! MIDI como modelo: mensajes, enrutado y learn. Sin puertos ni drivers:
//! el host entrega bytes, esta capa los interpreta y decide destinos.

use std::collections::HashMap;

/// Mensaje MIDI de canal. Canal 0..=15.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiMessage {
    NoteOff { channel: u8, note: u8, velocity: u8 },
    NoteOn { channel: u8, note: u8, velocity: u8 },
    ControlChange { channel: u8, cc: u8, value: u8 },
    ProgramChange { channel: u8, program: u8 },
    PitchBend { channel: u8, value: i16 },
}

impl MidiMessage {
    #[must_use]
    pub fn channel(&self) -> u8 {
        match *self {
            Self::NoteOff { channel, .. }
            | Self::NoteOn { channel, .. }
            | Self::ControlChange { channel, .. }
            | Self::ProgramChange { channel, .. }
            | Self::PitchBend { channel, .. } => channel,
        }
    }

    /// Parsea un mensaje de canal; `None` si no es válido o es de sistema.
    /// NoteOn con velocidad 0 se normaliza a NoteOff, como manda la norma.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let status = *bytes.first()?;
        let channel = status & 0x0F;
        let data = |i: usize| bytes.get(i).copied().filter(|b| b < &0x80);
        match status & 0xF0 {
            0x80 => Some(Self::NoteOff {
                channel,
                note: data(1)?,
                velocity: data(2)?,
            }),
            0x90 => {
                let (note, velocity) = (data(1)?, data(2)?);
                Some(if velocity == 0 {
                    Self::NoteOff {
                        channel,
                        note,
                        velocity: 0,
                    }
                } else {
                    Self::NoteOn {
                        channel,
                        note,
                        velocity,
                    }
                })
            }
            0xB0 => Some(Self::ControlChange {
                channel,
                cc: data(1)?,
                value: data(2)?,
            }),
            0xC0 => Some(Self::ProgramChange {
                channel,
                program: data(1)?,
            }),
            0xE0 => {
                let raw = u16::from(data(1)?) | (u16::from(data(2)?) << 7);
                Some(Self::PitchBend {
                    channel,
                    value: raw as i16 - 8192,
                })
            }
            _ => None,
        }
    }

    /// Serializa a bytes MIDI (2 o 3 según el mensaje).
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        match *self {
            Self::NoteOff {
                channel,
                note,
                velocity,
            } => {
                vec![0x80 | (channel & 0x0F), note & 0x7F, velocity & 0x7F]
            }
            Self::NoteOn {
                channel,
                note,
                velocity,
            } => {
                vec![0x90 | (channel & 0x0F), note & 0x7F, velocity & 0x7F]
            }
            Self::ControlChange { channel, cc, value } => {
                vec![0xB0 | (channel & 0x0F), cc & 0x7F, value & 0x7F]
            }
            Self::ProgramChange { channel, program } => {
                vec![0xC0 | (channel & 0x0F), program & 0x7F]
            }
            Self::PitchBend { channel, value } => {
                let raw = (i32::from(value) + 8192).clamp(0, 16_383) as u16;
                vec![
                    0xE0 | (channel & 0x0F),
                    (raw & 0x7F) as u8,
                    (raw >> 7) as u8,
                ]
            }
        }
    }
}

/// Ruta de entrada: filtra canal, remapea y transpone notas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MidiRoute {
    /// Canal de entrada aceptado; `None` = todos.
    pub input_channel: Option<u8>,
    /// Canal de salida; `None` = conserva el de entrada.
    pub output_channel: Option<u8>,
    pub transpose: i8,
}

impl MidiRoute {
    /// Aplica la ruta; `None` si el mensaje no entra por esta ruta o la
    /// nota transpuesta sale del rango MIDI.
    #[must_use]
    pub fn apply(&self, msg: MidiMessage) -> Option<MidiMessage> {
        if self.input_channel.is_some_and(|c| c != msg.channel()) {
            return None;
        }
        let channel = self.output_channel.unwrap_or_else(|| msg.channel());
        let note = |n: u8| -> Option<u8> {
            let shifted = i16::from(n) + i16::from(self.transpose);
            (0..=127).contains(&shifted).then_some(shifted as u8)
        };
        Some(match msg {
            MidiMessage::NoteOn {
                note: n, velocity, ..
            } => MidiMessage::NoteOn {
                channel,
                note: note(n)?,
                velocity,
            },
            MidiMessage::NoteOff {
                note: n, velocity, ..
            } => MidiMessage::NoteOff {
                channel,
                note: note(n)?,
                velocity,
            },
            MidiMessage::ControlChange { cc, value, .. } => {
                MidiMessage::ControlChange { channel, cc, value }
            }
            MidiMessage::ProgramChange { program, .. } => {
                MidiMessage::ProgramChange { channel, program }
            }
            MidiMessage::PitchBend { value, .. } => MidiMessage::PitchBend { channel, value },
        })
    }
}

/// MIDI learn: asigna CCs a parámetros por identidad (`filter.cutoff`).
#[derive(Debug, Default)]
pub struct MidiLearn {
    bindings: HashMap<(u8, u8), String>,
    learning: Option<String>,
}

impl MidiLearn {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// El próximo CC que llegue quedará asignado a este parámetro.
    pub fn learn_next(&mut self, param: &str) {
        self.learning = Some(param.into());
    }
    pub fn cancel_learn(&mut self) {
        self.learning = None;
    }
    #[must_use]
    pub fn is_learning(&self) -> bool {
        self.learning.is_some()
    }
    pub fn bind(&mut self, channel: u8, cc: u8, param: &str) {
        self.bindings.insert((channel, cc), param.into());
    }
    pub fn unbind_param(&mut self, param: &str) {
        self.bindings.retain(|_, p| p != param);
    }
    #[must_use]
    pub fn binding(&self, channel: u8, cc: u8) -> Option<&str> {
        self.bindings.get(&(channel, cc)).map(String::as_str)
    }

    /// Procesa un mensaje: si hay learn armado y llega un CC, lo asigna.
    /// Devuelve `(parámetro, valor normalizado)` si el CC está asignado.
    pub fn handle(&mut self, msg: MidiMessage) -> Option<(String, f32)> {
        let MidiMessage::ControlChange { channel, cc, value } = msg else {
            return None;
        };
        if let Some(param) = self.learning.take() {
            self.unbind_param(&param);
            self.bind(channel, cc, &param);
        }
        self.binding(channel, cc)
            .map(|param| (param.to_owned(), f32::from(value) / 127.0))
    }
}

#[cfg(test)]
#[path = "midi_tests.rs"]
mod tests;
