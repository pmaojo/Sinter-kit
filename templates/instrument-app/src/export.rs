//! El instrumento de la plantilla como exportable: el mismo sinte
//! suena en standalone, CLAP, VST3 y web vía `sinter-kit-host`.
//! Los ids de parámetro son los bindings del panel YAML.

use crate::synth::{MonoSynth, Params};
use sinter_kit_host::{ExportableInstrument, HostEvent, HostParam, InstrumentMeta};
use sinter_kit_synth_api::{EngineEvent, SynthEngine};

/// Instrumento exportable de la plantilla (convención del SDK:
/// la CLI busca este tipo como `Instrument` en la raíz del crate).
#[derive(Default)]
pub struct TemplateInstrument {
    synth: MonoSynth,
    params: Params,
}

impl Default for MonoSynth {
    fn default() -> Self {
        Self::new(Params::default())
    }
}

impl ExportableInstrument for TemplateInstrument {
    const META: InstrumentMeta = InstrumentMeta {
        name: "Sinter Mono",
        vendor: "Sinter Kit",
        version: "0.1.0",
        url: "https://github.com/pmaojo/Sinter-kit",
        email: "",
        clap_id: "dev.sinter-kit.mono",
        vst3_id: *b"SinterMonoSynth1",
        description: "Sinte monofónico de la plantilla de Sinter Kit",
    };
    const PANEL_YAML: Option<&'static str> = Some(crate::PANEL_YAML);
    const THEME_YAML: Option<&'static str> = Some(crate::THEME_YAML);
    const PARAMS: &'static [HostParam] = &[
        HostParam::normalized("filter.cutoff", "Cutoff", 0.72),
        HostParam::normalized("filter.resonance", "Resonance", 0.45),
        HostParam::normalized("amp.level", "Level", 0.68),
    ];

    fn process(
        &mut self,
        _input_l: &[f32],
        _input_r: &[f32],
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[HostEvent],
        sample_rate: f32,
    ) {
        output_l.fill(0.0);
        output_r.fill(0.0);
        // Eventos del host → eventos del motor, sin asignar en RT
        // más allá de este búfer de pila acotado.
        let mut engine_events = [EngineEvent::note_off(sinter_kit_synth_api::EngineId(0), 0); 64];
        let mut count = 0;
        for event in events {
            if count >= engine_events.len() {
                break;
            }
            let converted = match *event {
                HostEvent::NoteOn { note, velocity, .. } => Some(EngineEvent::note_on(
                    sinter_kit_synth_api::EngineId(0),
                    note,
                    velocity,
                )),
                HostEvent::NoteOff { note, .. } => Some(EngineEvent::note_off(
                    sinter_kit_synth_api::EngineId(0),
                    note,
                )),
                _ => None,
            };
            if let Some(converted) = converted {
                engine_events[count] = converted;
                count += 1;
            }
        }
        self.synth
            .process_block(output_l, output_r, &engine_events[..count], sample_rate);
    }

    fn set_param(&mut self, index: usize, value: f32) {
        let value = value.clamp(0.0, 1.0);
        match index {
            0 => self.params.cutoff = value,
            1 => self.params.resonance = value,
            2 => self.params.level = value,
            _ => return,
        }
        let binding = Self::PARAMS[index].id;
        self.synth.set_binding(binding, value);
    }

    fn get_param(&self, index: usize) -> f32 {
        match index {
            0 => self.params.cutoff,
            1 => self.params.resonance,
            2 => self.params.level,
            _ => 0.0,
        }
    }

    fn reset(&mut self) {
        self.synth.reset();
    }
}
