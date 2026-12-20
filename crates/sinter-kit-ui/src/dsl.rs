//! DSL v1 en Rust: builder tipado y macro `panel!` que compilan al mismo
//! modelo que el cargador YAML. El DSL declara; no programa.

use crate::color::Color;
use crate::component::{Component, ComponentKind, FaderModel, KnobModel, RockerModel};
use crate::panel::Panel;

/// Builder de un componente dentro de una fila.
pub struct ComponentBuilder {
    comp: Component,
}

impl ComponentBuilder {
    #[must_use]
    pub fn label(mut self, label: &str) -> Self {
        self.comp.label = label.into();
        self
    }
    #[must_use]
    pub fn bind(mut self, binding: &str) -> Self {
        self.comp.binding = Some(binding.into());
        self
    }
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.comp.value = value.clamp(0.0, 1.0);
        self
    }
    #[must_use]
    pub fn value_r(mut self, value: f32) -> Self {
        self.comp.value_r = value.clamp(0.0, 1.0);
        self
    }
    #[must_use]
    pub fn default(mut self, default: f32) -> Self {
        self.comp.default = default.clamp(0.0, 1.0);
        self
    }
    #[must_use]
    pub fn build(self) -> Component {
        self.comp
    }
}

/// Builder de fila: añade componentes con modelo y binding.
#[derive(Default)]
pub struct RowBuilder {
    pub(crate) comps: Vec<Component>,
}

impl RowBuilder {
    pub(crate) fn add(&mut self, id: &str, kind: ComponentKind) -> &mut Self {
        self.comps.push(Component::new(id, kind));
        self
    }
    pub(crate) fn last(&mut self) -> &mut Component {
        self.comps.last_mut().expect("componente recién añadido")
    }
    pub fn knob(&mut self, id: &str, model: KnobModel) -> &mut Self {
        self.add(id, ComponentKind::Knob(model))
    }
    pub fn fader(&mut self, id: &str, model: FaderModel) -> &mut Self {
        self.add(id, ComponentKind::Fader(model))
    }
    pub fn vu_twin(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::VuTwin)
    }
    pub fn button(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::Button(color))
    }
    pub fn rocker(&mut self, id: &str, model: RockerModel) -> &mut Self {
        self.add(id, ComponentKind::Rocker(model))
    }
    pub fn led(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::Led(color))
    }
    pub fn led_button(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::LedButton(color))
    }
    pub fn bat_toggle(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::BatToggle)
    }
    pub fn membrane_button(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::MembraneButton(color))
    }
    pub fn latching_button(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::LatchingButton(color))
    }
    pub fn rotary_switch(&mut self, id: &str, positions: u8) -> &mut Self {
        self.add(id, ComponentKind::RotarySwitch(positions))
    }
    pub fn jack(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::Jack)
    }
    pub fn banana_jack(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::BananaJack(color))
    }
    pub fn preset_button(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::PresetButton(color))
    }
    pub fn led_display(&mut self, id: &str, text: &str) -> &mut Self {
        self.add(id, ComponentKind::LedDisplay);
        self.last().text = text.into();
        self
    }
    pub fn program_dial(&mut self, id: &str, categories: &str) -> &mut Self {
        let n = categories.split('|').count().clamp(2, 12) as u8;
        self.add(id, ComponentKind::ProgramDial(n));
        self.last().text = categories.into();
        self
    }
    pub fn backlit_button(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::BacklitButton(color))
    }
    pub fn mini_lcd(&mut self, id: &str, text: &str) -> &mut Self {
        self.add(id, ComponentKind::MiniLcd);
        self.last().text = text.into();
        self
    }
    pub fn lcd(&mut self, id: &str, text: &str) -> &mut Self {
        self.add(id, ComponentKind::Lcd);
        self.last().text = text.into();
        self
    }
    pub fn pad(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::Pad(color))
    }
    pub fn step_row(&mut self, id: &str, pattern: &str) -> &mut Self {
        self.add(id, ComponentKind::StepRow);
        self.last().steps = parse_steps(pattern);
        self
    }
    pub fn xy_pad(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::XyPad)
    }
    pub fn hslider(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::HSlider)
    }
    pub fn led_meter(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::LedMeter)
    }
    pub fn piano(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::Piano)
    }
    pub fn pitch_bend(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::PitchBend)
    }
    pub fn mod_wheel(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::ModWheel)
    }
    pub fn piano_roll(&mut self, id: &str, doc: crate::piano_roll::PianoRollDoc) -> &mut Self {
        self.add(id, ComponentKind::PianoRoll);
        self.last().editor = Some(crate::editors::EditorDoc::PianoRoll(doc));
        self
    }
    pub fn timeline(&mut self, id: &str, doc: crate::timeline::TimelineDoc) -> &mut Self {
        self.add(id, ComponentKind::Timeline);
        self.last().editor = Some(crate::editors::EditorDoc::Timeline(doc));
        self
    }
    pub fn waveform(&mut self, id: &str, doc: crate::waveform::WaveformDoc) -> &mut Self {
        self.add(id, ComponentKind::Waveform);
        self.last().editor = Some(crate::editors::EditorDoc::Waveform(doc));
        self
    }
    pub fn mixer_strip(&mut self, id: &str, ch: crate::mixer::ChannelStrip) -> &mut Self {
        self.add(id, ComponentKind::MixerStrip);
        self.last().editor = Some(crate::editors::EditorDoc::Mixer(ch));
        self
    }
    pub fn envelope(&mut self, id: &str, doc: crate::envelope::EnvelopeDoc) -> &mut Self {
        self.add(id, ComponentKind::Envelope);
        self.last().editor = Some(crate::editors::EditorDoc::Envelope(doc));
        self
    }
    pub fn eq_curve(&mut self, id: &str, doc: crate::eq::EqDoc) -> &mut Self {
        self.add(id, ComponentKind::EqCurve);
        self.last().editor = Some(crate::editors::EditorDoc::Eq(doc));
        self
    }
    pub fn transport_bar(
        &mut self,
        id: &str,
        doc: crate::transport_bar::TransportBarDoc,
    ) -> &mut Self {
        self.add(id, ComponentKind::TransportBar);
        self.last().editor = Some(crate::editors::EditorDoc::Transport(doc));
        self
    }
    pub fn patchbay(&mut self, id: &str, doc: crate::patchbay::PatchBayDoc) -> &mut Self {
        self.add(id, ComponentKind::PatchBay);
        self.last().editor = Some(crate::editors::EditorDoc::PatchBay(doc));
        self
    }
    /// Playhead/peak del último componente (StepRow/LedMeter).
    pub fn aux(&mut self, aux: f32) -> &mut Self {
        self.last().aux = aux.clamp(0.0, 1.0);
        self
    }
    /// Etiqueta del último componente añadido.
    pub fn label(&mut self, label: &str) -> &mut Self {
        self.last().label = label.into();
        self
    }
    /// Binding del último componente añadido.
    pub fn bind(&mut self, binding: &str) -> &mut Self {
        self.last().binding = Some(binding.into());
        self
    }
    /// Valor del último componente añadido.
    pub fn value(&mut self, value: f32) -> &mut Self {
        self.last().value = value.clamp(0.0, 1.0);
        self
    }
    /// Segundo canal (VU) del último componente.
    pub fn value_r(&mut self, value: f32) -> &mut Self {
        self.last().value_r = value.clamp(0.0, 1.0);
        self
    }
}

/// Patrón de pasos `x...x...` a bitmask (16 pasos).
#[must_use]
pub fn parse_steps(pattern: &str) -> u32 {
    pattern
        .chars()
        .take(16)
        .enumerate()
        .filter(|(_, c)| matches!(c, 'x' | 'X' | '1'))
        .fold(0u32, |acc, (i, _)| acc | (1 << i))
}

/// Builder de panel.
pub struct PanelBuilder {
    panel: Panel,
}

impl PanelBuilder {
    #[must_use]
    pub fn new(title: &str) -> Self {
        Self {
            panel: Panel::new(title),
        }
    }
    #[must_use]
    pub fn theme(mut self, theme_name: &str) -> Self {
        self.panel.theme_name = theme_name.into();
        self
    }
    #[must_use]
    pub fn wood_cheeks(mut self, on: bool) -> Self {
        self.panel.wood_cheeks = on;
        self
    }
    #[must_use]
    pub fn row(mut self, build: impl FnOnce(&mut RowBuilder)) -> Self {
        let mut row = RowBuilder::default();
        build(&mut row);
        self.panel.rows.push(row.comps);
        self.panel.row_sections.push(None);
        self
    }
    /// Fila con etiqueta de sección serigrafiada sobre ella.
    #[must_use]
    pub fn section_row(mut self, name: &str, build: impl FnOnce(&mut RowBuilder)) -> Self {
        let mut row = RowBuilder::default();
        build(&mut row);
        self.panel.rows.push(row.comps);
        self.panel.row_sections.push(Some(name.into()));
        self
    }
    /// Cierra y valida; error legible si el panel es inválido.
    pub fn build(self) -> Result<Panel, String> {
        self.panel.validate()?;
        Ok(self.panel)
    }
}

#[cfg(test)]
#[path = "dsl_tests.rs"]
mod tests;
