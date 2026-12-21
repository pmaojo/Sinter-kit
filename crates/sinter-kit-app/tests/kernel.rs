//! Pruebas de integración del App Kernel (`sinter-kit-app`).

use sinter_kit_app::{
    AppBuilder, AppCommand, Archetype, AudioEngineProvider, MidiProvider, ParamOrigin,
    PersistenceProvider, SinterManifest, TransportProvider, UiBindingProvider, UiEvent,
};
use sinter_kit_logic::TransportState;
use sinter_kit_synth_api::{EngineEvent, SynthEngine};
use std::sync::{Arc, Mutex};

/// Motor de prueba mínimo: onda senoidal que suma en `output_l/r`.
struct SineTestSynth {
    phase: f32,
    freq: f32,
    gate: bool,
    gain: Arc<Mutex<f32>>,
}

impl SineTestSynth {
    fn new(gain: Arc<Mutex<f32>>) -> Self {
        Self {
            phase: 0.0,
            freq: 440.0,
            gate: false,
            gain,
        }
    }
}

impl SynthEngine for SineTestSynth {
    fn name(&self) -> &str {
        "sine-test"
    }

    fn note_on(&mut self, note: u8, _velocity: f32) {
        self.freq = 440.0 * 2.0f32.powf((f32::from(note) - 69.0) / 12.0);
        self.gate = true;
    }

    fn note_off(&mut self, _note: u8) {
        self.gate = false;
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.gate = false;
    }

    fn active_voice_count(&self) -> usize {
        usize::from(self.gate)
    }

    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        sample_rate: f32,
    ) {
        for ev in events {
            match ev.kind {
                sinter_kit_synth_api::EngineEventKind::NoteOn { note, velocity } => {
                    self.note_on(note, velocity);
                }
                sinter_kit_synth_api::EngineEventKind::NoteOff { note } => self.note_off(note),
                _ => {}
            }
        }
        if !self.gate {
            return;
        }
        let gain = *self.gain.lock().unwrap();
        let inc = std::f32::consts::TAU * self.freq / sample_rate;
        for (l, r) in output_l.iter_mut().zip(output_r.iter_mut()) {
            let s = self.phase.sin() * gain;
            *l += s;
            *r += s;
            self.phase = (self.phase + inc) % std::f32::consts::TAU;
        }
    }
}

const TEST_PANEL_YAML: &str = "\
schema: 1
title: Test Panel
theme: classic
rows:
  - - id: k_gain
      kind: knob
      model: knurled_alu
      label: GAIN
      bind: synth.gain
      value: 0.5
";

#[test]
fn app_builder_wires_providers_panel_audio_and_telemetry() {
    let gain = Arc::new(Mutex::new(0.5f32));
    let gain_hook = Arc::clone(&gain);

    let mut app = AppBuilder::new("demo-synth")
        .with(
            AudioEngineProvider::new()
                .sample_rate(48_000.0)
                .max_block_size(256),
        )
        .with(TransportProvider::default().bpm(128.0))
        .with(MidiProvider::default().with_learn())
        .with(PersistenceProvider::versioned(1))
        .with(UiBindingProvider::from_yaml(TEST_PANEL_YAML, None))
        .register_device("lead", Box::new(SineTestSynth::new(Arc::clone(&gain))))
        .bind_param("synth.gain", 0.5, move |v| {
            *gain_hook.lock().unwrap() = v;
        })
        .build()
        .expect("app build");

    assert!(app.has_capability("audio-engine"));
    assert!(app.has_capability("ui-binding"));
    assert!(app.display_list().is_some());
    assert_eq!(app.params().get("synth.gain"), Some(0.5));

    app.dispatch(AppCommand::SetParam {
        id: "synth.gain".into(),
        value: 0.8,
        origin: ParamOrigin::Ui,
    })
    .unwrap();
    assert!((*gain.lock().unwrap() - 0.8).abs() < 1e-6);

    app.dispatch(AppCommand::NoteOn {
        device: "lead".into(),
        note: 69,
        velocity: 0.9,
    })
    .unwrap();

    let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
    app.process_block(&mut l, &mut r);
    assert!(app.telemetry().peak_l > 0.5);
    assert!(app.telemetry().rms_r > 0.3);

    let catalog = app.catalog_json();
    assert!(catalog.contains("\"lead\""));
    assert!(catalog.contains("\"synth.gain\""));
}

#[test]
fn active_gesture_defers_external_updates_until_end() {
    let mut app = AppBuilder::new("gesture-test")
        .with(AudioEngineProvider::new())
        .bind_param("cutoff", 0.4, |_| {})
        .build()
        .unwrap();

    app.dispatch(AppCommand::BeginGesture {
        id: "cutoff".into(),
    })
    .unwrap();
    app.dispatch(AppCommand::SetParam {
        id: "cutoff".into(),
        value: 0.9,
        origin: ParamOrigin::Automation,
    })
    .unwrap();
    // Durante el gesto, la automatización no pisa el valor actual.
    assert_eq!(app.params().get("cutoff"), Some(0.4));

    app.dispatch(AppCommand::EndGesture {
        id: "cutoff".into(),
    })
    .unwrap();
    // Al soltar, se aplica el último valor externo recibido.
    assert_eq!(app.params().get("cutoff"), Some(0.9));
    let events = app.drain_ui_events();
    assert!(events.contains(&UiEvent::ParamChanged {
        id: "cutoff".into(),
        value: 0.9,
        origin: ParamOrigin::Automation,
    }));
}

#[test]
fn transport_undo_and_persistence_roundtrip() {
    let mut app = AppBuilder::new("studio-test")
        .with(TransportProvider::default().bpm(120.0))
        .with(PersistenceProvider::versioned(1))
        .build()
        .unwrap();

    app.dispatch(AppCommand::Play).unwrap();
    assert_eq!(app.transport().state(), TransportState::Playing);

    app.dispatch(AppCommand::SetTempo(135.0)).unwrap();
    assert!((app.project().tempo.bpm() - 135.0).abs() < 1e-6);

    app.dispatch(AppCommand::Undo).unwrap();
    assert!((app.project().tempo.bpm() - 120.0).abs() < 1e-6);

    app.dispatch(AppCommand::Redo).unwrap();
    assert!((app.project().tempo.bpm() - 135.0).abs() < 1e-6);

    let saved = app.save_project_json().unwrap();
    app.dispatch(AppCommand::SetTempo(90.0)).unwrap();
    app.load_project_json(&saved).unwrap();
    assert!((app.project().tempo.bpm() - 135.0).abs() < 1e-6);
}

#[test]
fn manifest_toml_roundtrip() {
    let manifest = SinterManifest::for_archetype("mi-daw", Archetype::Daw);
    let serialized = manifest.to_toml();
    let parsed = SinterManifest::parse_toml(&serialized).unwrap();
    assert_eq!(parsed, manifest);
}
