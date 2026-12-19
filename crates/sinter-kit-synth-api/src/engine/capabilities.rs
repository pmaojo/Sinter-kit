//! Capacidades opcionales de un motor, segregadas del núcleo RT.
//!
//! Cada trait es una capacidad que un motor declara implementándola; el host
//! pide solo la que necesita. Ninguna es obligatoria para sonar.

use super::params::{FactoryPreset, ParamDescriptor};
use crate::sample_command::SampleLoadCommand;

/// Motor con parámetros expuestos a la interfaz.
pub trait Parameterized {
    /// Descriptores para autogenerar interfaz.
    fn params(&self) -> &[ParamDescriptor] {
        &[]
    }

    /// Establece un parámetro por índice, en su rango físico.
    fn set_param(&mut self, _param_idx: u16, _value: f32) {}

    /// Valor actual de un parámetro por índice.
    fn get_param(&self, _param_idx: u16) -> f32 {
        0.0
    }
}

/// Motor con banco de presets de fábrica.
pub trait PresetBank: Parameterized {
    /// Banco de presets (vacío si no tiene).
    fn factory_presets(&self) -> &'static [FactoryPreset] {
        &[]
    }

    /// Número de presets seleccionables.
    fn preset_count(&self) -> usize {
        self.factory_presets().len()
    }

    /// Nombre del preset `idx` (`""` si no existe).
    fn preset_name(&self, idx: usize) -> &str {
        self.factory_presets().get(idx).map_or("", |p| p.name)
    }

    /// Categoría del preset `idx` (`""` si no existe).
    fn preset_category(&self, idx: usize) -> &str {
        self.factory_presets().get(idx).map_or("", |p| p.category)
    }

    /// Carga el preset `idx`; `false` si no existe.
    ///
    /// Por defecto restaura todos los parámetros a su defecto y luego aplica
    /// los del preset, sin heredar residuos. No es operación de tiempo real.
    fn load_preset(&mut self, idx: usize) -> bool {
        let Some(preset) = self.factory_presets().get(idx) else {
            return false;
        };
        for i in 0..self.params().len() {
            let default = self.params()[i].default;
            self.set_param(i as u16, default);
        }
        for &(name, value) in preset.values {
            if let Some(i) = self.params().iter().position(|d| d.name == name) {
                self.set_param(i as u16, value);
            }
        }
        true
    }
}

/// Motor que aporta envíos por voz a buses auxiliares, además de la mezcla
/// seca de `process_block`. Los búferes llegan a cero y se suma (`+=`).
pub trait ExtraSends {
    /// Envíos a los buses 1 y 2 (p. ej. reverb y delay del host).
    #[allow(unused_variables)]
    fn process_extra_sends(
        &mut self,
        reverb_l: &mut [f32],
        reverb_r: &mut [f32],
        delay_l: &mut [f32],
        delay_r: &mut [f32],
    ) {
    }

    /// Envíos a los buses 3 y 4 del host.
    #[allow(unused_variables)]
    fn process_extra_sends_fx34(
        &mut self,
        chorus_l: &mut [f32],
        chorus_r: &mut [f32],
        space_l: &mut [f32],
        space_r: &mut [f32],
    ) {
    }
}

/// Motor que consume audio de entrada real (micrófono/línea) por bloque.
pub trait AudioInput {
    /// Alimenta la entrada capturada para este bloque. Mismas restricciones
    /// RT que `process_block`.
    fn feed_input(&mut self, _input_l: &[f32], _input_r: &[f32]) {}
}

/// Motor basado en muestras que acepta comandos de carga ya decodificadas.
///
/// Puede asignar memoria: solo se invoca por acción manual del usuario,
/// nunca por bloque de audio.
pub trait SampleHost {
    /// Aplica un comando de carga de muestras.
    fn handle_sample_command(&mut self, _cmd: &SampleLoadCommand) {}
}
