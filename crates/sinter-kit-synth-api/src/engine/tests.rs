use super::adapter::SynthEngineAdapter;
use super::contract::SynthEngine;
use super::frame::{debug_assert_stereo_pair, AudioInstrument, StereoFrame};
use super::params::ParamDescriptor;
use super::testing;
use crate::event::EngineEvent;

struct SilentEngine;

impl SynthEngine for SilentEngine {
    fn process_block(
        &mut self,
        _output_l: &mut [f32],
        _output_r: &mut [f32],
        _events: &[EngineEvent],
        _sample_rate: f32,
    ) {
    }
    fn note_on(&mut self, _note: u8, _velocity: f32) {}
    fn note_off(&mut self, _note: u8) {}
    fn reset(&mut self) {}
    fn name(&self) -> &str {
        "Silent"
    }
}

#[test]
fn silent_engine_conformance() {
    let mut engine = SilentEngine;
    testing::assert_engine_contract(&mut engine);
}

#[test]
fn param_descriptor_normalized_scaling() {
    let desc = ParamDescriptor::normalized("Gain", 0.5);
    assert_eq!(desc.to_normalized(0.5), 0.5);
    assert_eq!(desc.from_normalized(0.5), 0.5);
    assert_eq!(desc.to_normalized(1.5), 1.0);
    assert_eq!(desc.to_normalized(-0.5), 0.0);
}

#[test]
fn param_descriptor_logarithmic_scaling() {
    let desc = ParamDescriptor::with_log_range("Cutoff", 20.0, 20000.0, 1000.0, "Hz");
    assert!(desc.is_logarithmic);

    let norm_at_20 = desc.to_normalized(20.0);
    assert!((norm_at_20 - 0.0).abs() < 1e-5);

    let norm_at_20k = desc.to_normalized(20000.0);
    assert!((norm_at_20k - 1.0).abs() < 1e-5);

    // A mitad del recorrido logarítmico debe ser sqrt(20 * 20000) = sqrt(400000) ~ 632.45 Hz
    let mid_freq = desc.from_normalized(0.5);
    let expected_mid = (20.0_f32 * 20000.0).sqrt();
    assert!((mid_freq - expected_mid).abs() < 1.0);

    let mut s = String::new();
    desc.write_value(&mut s, 1000.0).unwrap();
    assert_eq!(s, "1000.00 Hz");
}

#[test]
fn stereo_pair_debug_assertion() {
    let l = [0.0_f32; 16];
    let r = [0.0_f32; 16];
    debug_assert_stereo_pair(&l, &r);
}

#[test]
fn stereo_frame_to_i24_pair_clamps_and_scales() {
    assert_eq!(StereoFrame::ZERO.to_i24_pair(), [0, 0]);
    assert_eq!(
        StereoFrame::new(1.5, -1.5).to_i24_pair(),
        [8_388_607, -8_388_607]
    );
}

#[test]
fn synth_engine_adapter_processes_arbitrarily_sized_blocks() {
    struct ToneEngine {
        active: bool,
    }
    impl SynthEngine for ToneEngine {
        fn process_block(
            &mut self,
            output_l: &mut [f32],
            output_r: &mut [f32],
            _events: &[EngineEvent],
            _sample_rate: f32,
        ) {
            if self.active {
                for s in output_l.iter_mut() {
                    *s += 0.25;
                }
                for s in output_r.iter_mut() {
                    *s -= 0.25;
                }
            }
        }
        fn note_on(&mut self, _note: u8, velocity: f32) {
            self.active = velocity > 0.0;
        }
        fn note_off(&mut self, _note: u8) {
            self.active = false;
        }
        fn reset(&mut self) {
            self.active = false;
        }
        fn name(&self) -> &str {
            "Tone"
        }
    }

    let mut inst = SynthEngineAdapter::new(ToneEngine { active: false }, 44_100.0);
    let mut buf = [StereoFrame::ZERO; 200];
    inst.process(&mut buf);
    assert!(buf.iter().all(|&f| f == StereoFrame::ZERO));

    inst.note_on(60, 127);
    inst.process(&mut buf);
    assert!(buf.iter().all(|&f| f == StereoFrame::new(0.25, -0.25)));

    inst.note_off(60);
    inst.process(&mut buf);
    assert!(buf.iter().all(|&f| f == StereoFrame::ZERO));
}
