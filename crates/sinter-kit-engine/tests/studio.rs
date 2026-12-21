//! Pruebas de integración del motor multipista `StudioEngine`:
//! insertos, compensación de latencia (PDC), envíos a buses, mute/solo,
//! medidores atómicos, carga de callback y bounce WAV determinista.

use sinter_kit_engine::{
    bounce_studio, write_wav_i16, AudioEffect, BounceConfig, DelayLine, StudioEngine,
};
use sinter_kit_synth_api::{EngineEvent, EngineEventKind, SynthEngine};

/// Generador de impulso unitario en el primer sample tras NoteOn.
struct ImpulseSynth {
    pending: bool,
}

impl ImpulseSynth {
    fn new() -> Self {
        Self { pending: false }
    }
}

impl SynthEngine for ImpulseSynth {
    fn name(&self) -> &str {
        "impulse"
    }
    fn note_on(&mut self, _note: u8, _velocity: f32) {
        self.pending = true;
    }
    fn note_off(&mut self, _note: u8) {}
    fn reset(&mut self) {
        self.pending = false;
    }
    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        _sample_rate: f32,
    ) {
        for ev in events {
            if matches!(ev.kind, EngineEventKind::NoteOn { .. }) {
                self.pending = true;
            }
        }
        if self.pending && !output_l.is_empty() {
            output_l[0] += 1.0;
            output_r[0] += 1.0;
            self.pending = false;
        }
    }
}

/// Efecto de prueba con latencia fija declarada (simula look-ahead / plugin).
struct LatentEffect {
    delay: usize,
    line: DelayLine,
}

impl LatentEffect {
    fn new(delay: usize) -> Self {
        Self {
            delay,
            line: DelayLine::with_capacity(delay.max(1)),
        }
    }
}

impl AudioEffect for LatentEffect {
    fn name(&self) -> &str {
        "latent-fx"
    }
    fn process(&mut self, left: &mut [f32], right: &mut [f32], _sample_rate: f32) {
        self.line.process(left, right, self.delay);
    }
    fn latency_samples(&self) -> usize {
        self.delay
    }
    fn reset(&mut self) {
        self.line.reset();
    }
}

#[test]
fn pdc_aligns_latent_and_zero_latency_tracks_in_phase() {
    let mut studio = StudioEngine::new();
    let t_slow = studio.add_track("slow", Box::new(ImpulseSynth::new()));
    let t_fast = studio.add_track("fast", Box::new(ImpulseSynth::new()));
    studio
        .track_mut(t_slow)
        .unwrap()
        .inserts
        .push(Box::new(LatentEffect::new(4)));
    studio.prepare(48_000.0, 32);

    assert_eq!(studio.total_latency_samples(), 4);

    let events = [
        EngineEvent::note_on(t_slow, 60, 1.0),
        EngineEvent::note_on(t_fast, 60, 1.0),
    ];
    let (mut l, mut r) = (vec![0.0f32; 16], vec![0.0f32; 16]);
    studio.process_block(&mut l, &mut r, &events);

    // Ambas pistas llegan en fase exactamente en el sample 4 (1.0 + 1.0 = 2.0).
    for (idx, &sample) in l.iter().enumerate() {
        if idx == 4 {
            assert!(
                (sample - 2.0).abs() < 1e-5,
                "esperado 2.0 en sample 4, got {sample}"
            );
        } else {
            assert!(sample.abs() < 1e-6, "muestra inesperada en {idx}: {sample}");
        }
    }
    assert!(studio.master_meter().take().peak_l > 1.9);
    assert_eq!(studio.load().snapshot().callbacks, 1);
}

#[test]
fn aux_send_latency_aligns_dry_mix_and_solo_isolates_track() {
    let mut studio = StudioEngine::new();
    let t0 = studio.add_track("lead", Box::new(ImpulseSynth::new()));
    let t1 = studio.add_track("pad", Box::new(ImpulseSynth::new()));

    studio.track_mut(t0).unwrap().strip.sends[0] = 0.5;
    studio.track_mut(t0).unwrap().strip.solo = true;
    studio
        .bus_mut(0)
        .unwrap()
        .inserts
        .push(Box::new(LatentEffect::new(3)));
    studio.prepare(48_000.0, 32);

    let events = [
        EngineEvent::note_on(t0, 60, 1.0),
        EngineEvent::note_on(t1, 60, 1.0),
    ];
    let (mut l, mut r) = (vec![0.0f32; 16], vec![0.0f32; 16]);
    studio.process_block(&mut l, &mut r, &events);

    // Solo t0 suena (1.0 dry + 0.5 aux 0 = 1.5), alineados ambos en sample 3.
    assert!(
        (l[3] - 1.5).abs() < 1e-5,
        "esperado 1.5 en sample 3, got {}",
        l[3]
    );
    assert!(l[0].abs() < 1e-6);
}

#[test]
fn offline_bounce_is_deterministic_and_writes_valid_wav() {
    let make_studio = || {
        let mut s = StudioEngine::new();
        let id = s.add_track("t0", Box::new(ImpulseSynth::new()));
        s.track_mut(id)
            .unwrap()
            .inserts
            .push(Box::new(LatentEffect::new(2)));
        (s, id)
    };
    let (mut s1, id1) = make_studio();
    let (mut s2, id2) = make_studio();
    let cfg = BounceConfig {
        sample_rate: 48_000.0,
        block_size: 64,
        total_frames: 256,
    };
    let r1 = bounce_studio(&mut s1, cfg, &[(0, EngineEvent::note_on(id1, 60, 1.0))]);
    let r2 = bounce_studio(&mut s2, cfg, &[(0, EngineEvent::note_on(id2, 60, 1.0))]);

    assert_eq!(r1.left, r2.left);
    assert_eq!(r1.right, r2.right);
    assert!((r1.peak - 1.0).abs() < 1e-5);

    let wav_path =
        std::env::temp_dir().join(format!("sinter_engine_bounce_{}.wav", std::process::id()));
    write_wav_i16(&wav_path, &r1.left, &r1.right, 48_000).unwrap();
    let bytes = std::fs::read(&wav_path).unwrap();
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert_eq!(bytes.len(), 44 + 256 * 4);
    let _ = std::fs::remove_file(&wav_path);
}
