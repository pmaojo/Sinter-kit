//! Implementaciones de [`Parameterized`] y [`PresetBank`] para [`MultiMode`].

use super::MultiMode;
use crate::{ParamDescriptor, Parameterized, PresetBank};

impl Parameterized for MultiMode {
    fn params(&self) -> &[ParamDescriptor] {
        &self.params
    }

    fn set_param(&mut self, idx: u16, value: f32) {
        let idx = usize::from(idx);
        if idx == 0 {
            if value.is_finite() {
                self.set_mode(value.round().max(0.0) as usize);
            }
        } else if let Some((m, local)) = self.locate(idx) {
            self.cores[m].set_param(local, value);
        }
    }

    fn get_param(&self, idx: u16) -> f32 {
        let idx = usize::from(idx);
        if idx == 0 {
            self.mode as f32
        } else {
            self.locate(idx)
                .map_or(0.0, |(m, local)| self.cores[m].get_param(local))
        }
    }
}

impl PresetBank for MultiMode {
    fn preset_count(&self) -> usize {
        self.presets.len()
    }

    fn preset_name(&self, idx: usize) -> &str {
        self.presets
            .get(idx)
            .map_or("", |&(m, local)| self.cores[m].preset_name(local))
    }

    fn preset_category(&self, idx: usize) -> &str {
        self.categories.get(idx).map_or("", String::as_str)
    }

    fn load_preset(&mut self, idx: usize) -> bool {
        let Some(&(mode, local)) = self.presets.get(idx) else {
            return false;
        };
        for i in 1..self.defaults.len() {
            let value = self.defaults[i];
            self.set_param(i as u16, value);
        }
        self.set_mode(mode);
        self.cores[mode].load_preset(local)
    }
}
