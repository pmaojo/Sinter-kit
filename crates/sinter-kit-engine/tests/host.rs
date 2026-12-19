use sinter_kit_engine::EngineHost;
use sinter_kit_synth_api::{EngineEvent, EngineId, SynthEngine};

/// Motor de prueba: suma una constante por nota activa.
struct ConstantEngine {
    level: f32,
    active: usize,
    prepared_rate: f32,
}

impl SynthEngine for ConstantEngine {
    fn prepare(&mut self, sample_rate: f32, _max_block_size: usize) {
        self.prepared_rate = sample_rate;
    }

    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        _sample_rate: f32,
    ) {
        for event in events {
            if event.is_note_on() {
                self.active += 1;
            } else if event.is_note_off() {
                self.active = self.active.saturating_sub(1);
            }
        }
        let sample = self.level * self.active as f32;
        for (l, r) in output_l.iter_mut().zip(output_r.iter_mut()) {
            *l += sample;
            *r += sample;
        }
    }

    fn note_on(&mut self, _note: u8, _velocity: f32) {
        self.active += 1;
    }

    fn note_off(&mut self, _note: u8) {
        self.active = self.active.saturating_sub(1);
    }

    fn reset(&mut self) {
        self.active = 0;
    }

    fn active_voice_count(&self) -> usize {
        self.active
    }

    fn name(&self) -> &str {
        "constant"
    }
}

fn constant(level: f32) -> Box<ConstantEngine> {
    Box::new(ConstantEngine {
        level,
        active: 0,
        prepared_rate: 0.0,
    })
}

#[test]
fn events_route_only_to_their_engine() {
    let mut host = EngineHost::new();
    let a = host.register(constant(0.25));
    let _b = host.register(constant(0.5));
    host.prepare(48_000.0, 128);

    let mut l = [0.0_f32; 4];
    let mut r = [0.0_f32; 4];
    host.process_block(&mut l, &mut r, &[EngineEvent::note_on(a, 60, 1.0)]);
    assert_eq!(l, [0.25; 4]);
    assert_eq!(host.active_voice_count(), 1);
}

#[test]
fn broadcast_reaches_every_engine_and_mix_is_additive() {
    let mut host = EngineHost::new();
    host.register(constant(0.25));
    host.register(constant(0.5));
    host.prepare(48_000.0, 128);

    let mut l = [1.0_f32; 2];
    let mut r = [1.0_f32; 2];
    host.process_block(
        &mut l,
        &mut r,
        &[EngineEvent::note_on(EngineId::BROADCAST, 60, 1.0)],
    );
    assert_eq!(l, [1.75; 2]);
    host.reset();
    assert_eq!(host.active_voice_count(), 0);
}

#[test]
fn unknown_destination_is_ignored() {
    let mut host = EngineHost::new();
    host.register(constant(0.25));
    host.prepare(48_000.0, 128);
    host.note_on(EngineId(99), 60, 1.0);
    assert_eq!(host.active_voice_count(), 0);
    assert_eq!(host.engine_name(EngineId(0)), Some("constant"));
    assert_eq!(host.engine_name(EngineId(99)), None);
}
