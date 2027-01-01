//! `NamAmp` como motor del SDK: `SynthEngine` + `AudioInput` +
//! `Parameterized`, sea cual sea el backend interno.

use sinter_kit_synth_api::{AudioInput, EngineEvent, ParamDescriptor, Parameterized, SynthEngine};

use crate::{NamAmp, PARAMS};

impl SynthEngine for NamAmp {
    fn prepare(&mut self, _sample_rate: f32, max_block_size: usize) {
        self.fed.resize(max_block_size, 0.0);
        self.fed_len = 0;
    }
    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        _events: &[EngineEvent],
        _sample_rate: f32,
    ) {
        let n = output_l.len().min(self.fed_len);
        let mut mono = [0.0f32; 8192];
        let n = n.min(mono.len());
        mono[..n].copy_from_slice(&self.fed[..n]);
        self.process_in_place(&mut mono[..n]);
        for i in 0..n {
            output_l[i] += mono[i];
            if i < output_r.len() {
                output_r[i] += mono[i];
            }
        }
        self.fed_len = 0;
    }
    fn note_on(&mut self, _note: u8, _velocity: f32) {}
    fn note_off(&mut self, _note: u8) {}
    fn reset(&mut self) {
        self.model.reset();
        self.fed_len = 0;
    }
    fn name(&self) -> &str {
        &self.metadata.name
    }
}

impl AudioInput for NamAmp {
    fn feed_input(&mut self, input_l: &[f32], _input_r: &[f32]) {
        let n = input_l.len().min(self.fed.len());
        self.fed[..n].copy_from_slice(&input_l[..n]);
        self.fed_len = n;
    }
}

impl Parameterized for NamAmp {
    fn params(&self) -> &[ParamDescriptor] {
        PARAMS
    }
    fn set_param(&mut self, idx: u16, value: f32) {
        match idx {
            0 => self.set_input_gain_db(value),
            1 => self.set_output_gain_db(value),
            2 => self.set_bypass(value >= 0.5),
            _ => {}
        }
    }
    fn get_param(&self, idx: u16) -> f32 {
        match idx {
            0 => self.input_gain_db,
            1 => self.output_gain_db,
            2 => f32::from(u8::from(self.bypass)),
            _ => 0.0,
        }
    }
}
