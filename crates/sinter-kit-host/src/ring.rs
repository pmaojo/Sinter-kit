//! Anillo SPSC de eventos codificados en u64: MIDI/UI produce, el
//! callback de audio consume. Sin bloqueos ni asignaciones; si se
//! llena, el evento nuevo se descarta (mejor que bloquear audio).

use crate::HostEvent;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

const CAPACITY: usize = 1024;

pub struct EventRing {
    slots: Box<[AtomicU64]>,
    head: AtomicUsize,
    tail: AtomicUsize,
}

impl EventRing {
    pub fn new() -> Self {
        Self {
            slots: (0..CAPACITY).map(|_| AtomicU64::new(0)).collect(),
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    pub fn push(&self, event: HostEvent) {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        if tail.wrapping_sub(head) >= CAPACITY {
            return;
        }
        self.slots[tail % CAPACITY].store(encode(event), Ordering::Relaxed);
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
    }

    pub fn drain_into(&self, out: &mut Vec<HostEvent>) {
        let mut head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        while head != tail {
            let raw = self.slots[head % CAPACITY].load(Ordering::Relaxed);
            if let Some(event) = decode(raw) {
                out.push(event);
            }
            head = head.wrapping_add(1);
        }
        self.head.store(head, Ordering::Release);
    }
}

/// tag(4) | channel(4) | a(8) | valor f32 en bits(32). timing=0:
/// en standalone el evento entra al inicio del siguiente bloque.
fn encode(event: HostEvent) -> u64 {
    let (tag, channel, a, value) = match event {
        HostEvent::NoteOn {
            channel,
            note,
            velocity,
            ..
        } => (1u64, channel, note, velocity),
        HostEvent::NoteOff {
            channel,
            note,
            velocity,
            ..
        } => (2, channel, note, velocity),
        HostEvent::ControlChange {
            channel,
            controller,
            value,
            ..
        } => (3, channel, controller, value),
        HostEvent::PitchBend { channel, value, .. } => (4, channel, 0, value),
        HostEvent::ChannelPressure { channel, value, .. } => (5, channel, 0, value),
    };
    (tag << 60)
        | (u64::from(channel & 0x0f) << 56)
        | (u64::from(a) << 48)
        | u64::from(value.to_bits())
}

fn decode(raw: u64) -> Option<HostEvent> {
    let channel = ((raw >> 56) & 0x0f) as u8;
    let a = ((raw >> 48) & 0xff) as u8;
    let value = f32::from_bits((raw & 0xffff_ffff) as u32);
    Some(match raw >> 60 {
        1 => HostEvent::NoteOn {
            timing: 0,
            channel,
            note: a,
            velocity: value,
        },
        2 => HostEvent::NoteOff {
            timing: 0,
            channel,
            note: a,
            velocity: value,
        },
        3 => HostEvent::ControlChange {
            timing: 0,
            channel,
            controller: a,
            value,
        },
        4 => HostEvent::PitchBend {
            timing: 0,
            channel,
            value,
        },
        5 => HostEvent::ChannelPressure {
            timing: 0,
            channel,
            value,
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let ring = EventRing::new();
        ring.push(HostEvent::NoteOn {
            timing: 0,
            channel: 2,
            note: 60,
            velocity: 0.5,
        });
        ring.push(HostEvent::PitchBend {
            timing: 0,
            channel: 0,
            value: -0.25,
        });
        let mut out = Vec::new();
        ring.drain_into(&mut out);
        assert_eq!(out.len(), 2);
        assert!(matches!(
            out[0],
            HostEvent::NoteOn {
                channel: 2,
                note: 60,
                ..
            }
        ));
        assert!(matches!(out[1], HostEvent::PitchBend { value, .. } if value == -0.25));
    }
}
