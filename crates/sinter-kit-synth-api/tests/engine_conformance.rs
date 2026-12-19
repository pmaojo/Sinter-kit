//! Pruebas de integración para el arnés de conformidad `testing::assert_engine_contract`.

use sinter_kit_synth_api::{
    debug_assert_stereo_pair, testing, EngineEvent, ParamDescriptor, Parameterized, SynthEngine,
    VoiceManager,
};

/// Motor de referencia plenamente conforme.
struct ReferenceEngine {
    voices: VoiceManager,
    sample_rate: f32,
    params: [ParamDescriptor; 2],
}

impl ReferenceEngine {
    fn new() -> Self {
        Self {
            voices: VoiceManager::new(8),
            sample_rate: 44100.0,
            params: [
                ParamDescriptor::normalized("MasterVolume", 0.8),
                ParamDescriptor::with_log_range("Cutoff", 20.0, 20000.0, 1000.0, "Hz"),
            ],
        }
    }
}

impl SynthEngine for ReferenceEngine {
    fn prepare(&mut self, sample_rate: f32, _max_block_size: usize) {
        self.sample_rate = sample_rate;
        self.voices.set_fade_from_sample_rate(sample_rate, 2.0);
    }

    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        sample_rate: f32,
    ) {
        debug_assert_stereo_pair(output_l, output_r);

        for event in events {
            if let (Some(note), Some(vel)) = (event.note(), event.velocity()) {
                if event.is_note_on() {
                    self.note_on(note, vel);
                } else if event.is_note_off() {
                    self.note_off(note);
                }
            }
        }

        let dt = 1.0 / sample_rate;
        for (out_l, out_r) in output_l.iter_mut().zip(output_r.iter_mut()) {
            for voice in self.voices.voices_mut() {
                if voice.is_sounding() {
                    let freq = 440.0 * 2.0_f32.powf((voice.note as f32 - 69.0) / 12.0);
                    let phase = voice.playback_position as f32;
                    let sample = (phase * std::f32::consts::TAU).sin() * voice.velocity * 0.15;
                    let fade = voice.process_choke_fade();

                    *out_l += sample * fade;
                    *out_r += sample * fade;

                    voice.playback_position += (freq * dt) as f64;
                }
            }
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32) {
        self.voices.allocate(note, velocity, 0);
    }

    fn note_off(&mut self, note: u8) {
        self.voices.release_note(note);
    }

    fn reset(&mut self) {
        self.voices.kill_all();
    }

    fn active_voice_count(&self) -> usize {
        self.voices.active_count()
    }

    fn name(&self) -> &str {
        "ReferenceEngine"
    }
}

impl Parameterized for ReferenceEngine {
    fn params(&self) -> &[ParamDescriptor] {
        &self.params
    }
}

#[test]
fn test_conforming_reference_engine() {
    let mut engine = ReferenceEngine::new();
    testing::assert_engine_contract(&mut engine);
}

/// Motor deliberadamente defectuoso (genera NaN) para verificar que el arnés detecta violaciones.
struct BadNanEngine;

impl SynthEngine for BadNanEngine {
    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        _events: &[EngineEvent],
        _sample_rate: f32,
    ) {
        for s in output_l.iter_mut() {
            *s += f32::NAN;
        }
        for s in output_r.iter_mut() {
            *s += f32::NAN;
        }
    }

    fn note_on(&mut self, _note: u8, _velocity: f32) {}
    fn note_off(&mut self, _note: u8) {}
    fn reset(&mut self) {}
    fn name(&self) -> &str {
        "BadNanEngine"
    }
}

#[test]
#[should_panic(expected = "Muestra no finita")]
fn test_harness_catches_nan_violation() {
    let mut bad = BadNanEngine;
    testing::assert_engine_contract(&mut bad);
}
