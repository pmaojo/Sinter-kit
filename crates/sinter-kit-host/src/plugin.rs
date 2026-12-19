//! Adaptador CLAP + VST3 sobre nice-plug 0.4.2 (fork mantenido de
//! NIH-plug; este último está en modo mantenimiento). Un solo
//! adaptador genérico: parámetros dinámicos desde
//! [`ExportableInstrument::PARAMS`], eventos MIDI completos y estado
//! extra persistido como campo del plugin.
//!
//! Editor gráfico: si el instrumento declara `PANEL_YAML`, el DAW
//! abre el panel del kit en una ventana baseview con raster
//! software; sin panel, UI genérica del DAW (ver `editor`).

use crate::{ExportableInstrument, HostEvent};
pub use nice_plug;
use nice_plug::prelude::*;
use params::DynamicParams;
use std::sync::{Arc, Mutex};

mod editor;
mod params;

pub use editor::{render_display_list, PanelEditor};

/// Plugin CLAP/VST3 genérico sobre un instrumento del SDK.
///
/// El shim que genera la CLI hace:
/// `nice_export_clap!(PluginAdapter<Instrument>);` y lo mismo con
/// `nice_export_vst3!`. Las macros deben vivir en el crate cdylib
/// final, por eso las genera la CLI y no esta librería.
pub struct PluginAdapter<I: ExportableInstrument> {
    instrument: I,
    params: Arc<DynamicParams>,
    state: Arc<Mutex<Vec<u8>>>,
    sample_rate: f32,
    events: Vec<HostEvent>,
    input_l: Vec<f32>,
    input_r: Vec<f32>,
}

impl<I: ExportableInstrument> Default for PluginAdapter<I> {
    fn default() -> Self {
        let state = Arc::new(Mutex::new(Vec::new()));
        Self {
            instrument: I::default(),
            params: Arc::new(DynamicParams::new(I::PARAMS, Arc::clone(&state))),
            state,
            sample_rate: 48_000.0,
            events: Vec::with_capacity(1024),
            input_l: Vec::new(),
            input_r: Vec::new(),
        }
    }
}

const STEREO_IN_OUT: &[AudioIOLayout] = &[AudioIOLayout {
    main_input_channels: NonZeroU32::new(2),
    main_output_channels: NonZeroU32::new(2),
    ..AudioIOLayout::const_default()
}];
const STEREO_OUT: &[AudioIOLayout] = &[AudioIOLayout {
    main_input_channels: None,
    main_output_channels: NonZeroU32::new(2),
    ..AudioIOLayout::const_default()
}];

impl<I: ExportableInstrument> Plugin for PluginAdapter<I> {
    const NAME: &'static str = I::META.name;
    const VENDOR: &'static str = I::META.vendor;
    const URL: &'static str = I::META.url;
    const EMAIL: &'static str = I::META.email;
    const VERSION: &'static str = I::META.version;
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = if I::AUDIO_INPUT {
        STEREO_IN_OUT
    } else {
        STEREO_OUT
    };
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type Editor = PanelEditor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        Arc::clone(&self.params) as Arc<dyn Params>
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        PanelEditor::new(
            I::PARAMS,
            Arc::clone(&self.params),
            I::PANEL_YAML?,
            I::THEME_YAML,
            I::META.name,
        )
    }

    fn activate(
        &mut self,
        _layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl ActivateContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate;
        let max_block = buffer_config.max_buffer_size as usize;
        self.input_l = vec![0.0; max_block];
        self.input_r = vec![0.0; max_block];
        self.instrument.prepare(self.sample_rate, max_block);
        // Estado restaurado por el host antes de activar: snap.
        if let Ok(state) = self.state.lock() {
            if !state.is_empty() {
                self.instrument.load_state(&state);
            }
        }
        for (index, descriptor) in I::PARAMS.iter().enumerate() {
            self.instrument
                .set_param(index, descriptor.clamp(self.params.value(index)));
        }
        context.set_latency_samples(self.instrument.latency_samples());
        true
    }

    fn reset(&mut self) {
        self.instrument.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        for (index, descriptor) in I::PARAMS.iter().enumerate() {
            self.instrument
                .set_param(index, descriptor.clamp(self.params.value(index)));
        }
        self.events.clear();
        while let Some(event) = context.next_event() {
            if let Some(host_event) = convert_event(event) {
                self.events.push(host_event);
            }
        }
        let samples = buffer.samples();
        let channels = buffer.as_slice();
        if channels.len() < 2 {
            return ProcessStatus::Normal;
        }
        // La entrada llega copiada en la salida: se aparta antes de
        // sobrescribir. Búferes preasignados en activate.
        if I::AUDIO_INPUT {
            self.input_l[..samples].copy_from_slice(&channels[0][..samples]);
            self.input_r[..samples].copy_from_slice(&channels[1][..samples]);
        } else {
            self.input_l[..samples].fill(0.0);
            self.input_r[..samples].fill(0.0);
        }
        let (input_l, input_r) = (&self.input_l[..samples], &self.input_r[..samples]);
        let (left, right) = channels.split_at_mut(1);
        self.instrument.process(
            input_l,
            input_r,
            &mut left[0][..samples],
            &mut right[0][..samples],
            &self.events,
            self.sample_rate,
        );
        ProcessStatus::Normal
    }

    fn deactivate(&mut self) {
        // Última foto del estado extra para que el host lo persista.
        if let Ok(mut state) = self.state.lock() {
            *state = self.instrument.save_state();
        }
    }
}

fn convert_event(event: NoteEvent<()>) -> Option<HostEvent> {
    Some(match event {
        NoteEvent::NoteOn {
            timing,
            channel,
            key,
            velocity,
            ..
        } => HostEvent::NoteOn {
            timing,
            channel: channel.number().unwrap_or(0),
            note: key.number()?,
            velocity,
        },
        NoteEvent::NoteOff {
            timing,
            channel,
            key,
            velocity,
            ..
        } => HostEvent::NoteOff {
            timing,
            channel: channel.number().unwrap_or(0),
            note: key.number()?,
            velocity,
        },
        NoteEvent::Choke {
            timing,
            channel,
            key,
            ..
        } => HostEvent::NoteOff {
            timing,
            channel: channel.number().unwrap_or(0),
            note: key.number()?,
            velocity: 0.0,
        },
        NoteEvent::MidiCC {
            timing,
            channel,
            cc,
            value,
        } => HostEvent::ControlChange {
            timing,
            channel,
            controller: cc,
            value,
        },
        NoteEvent::MidiPitchBend {
            timing,
            channel,
            value,
        } => HostEvent::PitchBend {
            timing,
            channel,
            value: value * 2.0 - 1.0,
        },
        NoteEvent::MidiChannelPressure {
            timing,
            channel,
            pressure,
        } => HostEvent::ChannelPressure {
            timing,
            channel,
            value: pressure,
        },
        _ => return None,
    })
}

impl<I: ExportableInstrument> ClapPlugin for PluginAdapter<I> {
    const CLAP_ID: &'static str = I::META.clap_id;
    const CLAP_DESCRIPTION: Option<&'static str> = Some(I::META.description);
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = if I::AUDIO_INPUT {
        &[ClapFeature::AudioEffect, ClapFeature::Stereo]
    } else {
        &[
            ClapFeature::Instrument,
            ClapFeature::Synthesizer,
            ClapFeature::Stereo,
        ]
    };
}

impl<I: ExportableInstrument> Vst3Plugin for PluginAdapter<I> {
    const VST3_CLASS_ID: [u8; 16] = I::META.vst3_id;
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = if I::AUDIO_INPUT {
        &[Vst3SubCategory::Fx, Vst3SubCategory::Stereo]
    } else {
        &[
            Vst3SubCategory::Instrument,
            Vst3SubCategory::Synth,
            Vst3SubCategory::Stereo,
        ]
    };
}
