//! Contrato host: un instrumento mínimo suena en render_check y su
//! estado hace ida y vuelta.

use sinter_kit_host::{render_check, ExportableInstrument, HostEvent, HostParam, InstrumentMeta};

struct Sine {
    phase: f32,
    note: Option<u8>,
    gain: f32,
}

impl Default for Sine {
    fn default() -> Self {
        Self {
            phase: 0.0,
            note: None,
            gain: 0.5,
        }
    }
}

impl ExportableInstrument for Sine {
    const META: InstrumentMeta = InstrumentMeta {
        name: "Sine",
        vendor: "Test",
        version: "0.1.0",
        url: "",
        email: "",
        clap_id: "dev.test.sine",
        vst3_id: *b"TestSine00000001",
        description: "seno de test",
    };
    const PARAMS: &'static [HostParam] = &[HostParam::normalized("gain", "Gain", 0.5)];

    fn process(
        &mut self,
        _il: &[f32],
        _ir: &[f32],
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[HostEvent],
        sample_rate: f32,
    ) {
        for event in events {
            match *event {
                HostEvent::NoteOn { note, .. } => self.note = Some(note),
                HostEvent::NoteOff { note, .. } if self.note == Some(note) => {
                    self.note = None;
                }
                _ => {}
            }
        }
        for (l, r) in output_l.iter_mut().zip(output_r.iter_mut()) {
            let sample = if self.note.is_some() {
                self.phase += 440.0 / sample_rate;
                (self.phase * std::f32::consts::TAU).sin() * self.gain
            } else {
                0.0
            };
            *l = sample;
            *r = sample;
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if index == 0 {
            self.gain = value;
        }
    }

    fn get_param(&self, index: usize) -> f32 {
        if index == 0 {
            self.gain
        } else {
            0.0
        }
    }

    fn save_state(&self) -> Vec<u8> {
        self.gain.to_le_bytes().to_vec()
    }

    fn load_state(&mut self, state: &[u8]) -> bool {
        match state.try_into() {
            Ok(bytes) => {
                self.gain = f32::from_le_bytes(bytes);
                true
            }
            Err(_) => false,
        }
    }
}

#[test]
fn render_check_suena_y_estado_ida_y_vuelta() {
    let mut sine = Sine::default();
    let (peak, rms) = render_check::<Sine>(48_000.0);
    assert!(peak > 0.4, "pico {peak}");
    assert!(rms > 0.1, "rms {rms}");
    sine.set_param(0, 0.75);
    let state = sine.save_state();
    let mut restored = Sine::default();
    assert!(restored.load_state(&state));
    assert_eq!(restored.get_param(0), 0.75);
    assert!(!restored.load_state(&[1, 2]));
}
