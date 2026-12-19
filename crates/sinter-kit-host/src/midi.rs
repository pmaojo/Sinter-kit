//! Bytes MIDI crudos → [`HostEvent`]: lo que comparten standalone
//! (midir) y cualquier host que entregue MIDI sin parsear.

use crate::HostEvent;

/// Parsea un mensaje MIDI de canal. `None` si no es un evento que el
/// instrumento consuma (SysEx, reloj, mensajes de sistema...).
#[must_use]
pub fn parse_midi(bytes: &[u8], timing: u32) -> Option<HostEvent> {
    let status = *bytes.first()?;
    let channel = status & 0x0f;
    let data = |i: usize| bytes.get(i).copied().map(|b| b & 0x7f);
    match status & 0xf0 {
        0x90 => {
            let (note, velocity) = (data(1)?, data(2)?);
            if velocity == 0 {
                Some(HostEvent::NoteOff {
                    timing,
                    channel,
                    note,
                    velocity: 0.0,
                })
            } else {
                Some(HostEvent::NoteOn {
                    timing,
                    channel,
                    note,
                    velocity: f32::from(velocity) / 127.0,
                })
            }
        }
        0x80 => Some(HostEvent::NoteOff {
            timing,
            channel,
            note: data(1)?,
            velocity: f32::from(data(2)?) / 127.0,
        }),
        0xb0 => Some(HostEvent::ControlChange {
            timing,
            channel,
            controller: data(1)?,
            value: f32::from(data(2)?) / 127.0,
        }),
        0xd0 => Some(HostEvent::ChannelPressure {
            timing,
            channel,
            value: f32::from(data(1)?) / 127.0,
        }),
        0xe0 => {
            let raw = u16::from(data(1)?) | (u16::from(data(2)?) << 7);
            Some(HostEvent::PitchBend {
                timing,
                channel,
                value: (f32::from(raw) - 8192.0) / 8192.0,
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_on_y_velocidad_cero_es_note_off() {
        assert_eq!(
            parse_midi(&[0x93, 69, 127], 5),
            Some(HostEvent::NoteOn {
                timing: 5,
                channel: 3,
                note: 69,
                velocity: 1.0
            })
        );
        assert!(matches!(
            parse_midi(&[0x90, 69, 0], 0),
            Some(HostEvent::NoteOff { note: 69, .. })
        ));
    }

    #[test]
    fn bend_centrado_y_sysex_ignorado() {
        assert_eq!(
            parse_midi(&[0xe0, 0x00, 0x40], 0),
            Some(HostEvent::PitchBend {
                timing: 0,
                channel: 0,
                value: 0.0
            })
        );
        assert_eq!(parse_midi(&[0xf0, 0x7e, 0xf7], 0), None);
        assert_eq!(parse_midi(&[], 0), None);
    }
}
