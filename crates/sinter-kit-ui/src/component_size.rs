//! Tamaños de celda de layout por tipo de componente.

use crate::component::{Component, ComponentKind, FaderModel, KnobModel};

impl Component {
    /// Tamaño de celda de layout según el tipo.
    #[must_use]
    pub fn cell_size(&self) -> (f32, f32) {
        match self.kind {
            ComponentKind::Knob(KnobModel::MiniColor(_)) => (74.0, 104.0),
            ComponentKind::Knob(KnobModel::StarBakelite) => (132.0, 150.0),
            ComponentKind::Knob(_) => (112.0, 134.0),
            ComponentKind::Fader(FaderModel::PanelBank) => (210.0, 196.0),
            ComponentKind::Fader(FaderModel::SlimColor(_)) => (64.0, 176.0),
            ComponentKind::Fader(_) => (84.0, 196.0),
            ComponentKind::VuTwin => (300.0, 150.0),
            ComponentKind::Button(_) | ComponentKind::Rocker(_) => (84.0, 104.0),
            ComponentKind::Led(_) => (64.0, 92.0),
            ComponentKind::LedButton(_) | ComponentKind::BatToggle => (84.0, 104.0),
            ComponentKind::MembraneButton(_) => (104.0, 104.0),
            ComponentKind::LatchingButton(_) => (84.0, 104.0),
            ComponentKind::RotarySwitch(_) => (112.0, 134.0),
            ComponentKind::Jack | ComponentKind::BananaJack(_) => (84.0, 104.0),
            ComponentKind::Lcd => (280.0, 104.0),
            ComponentKind::LedDisplay => (196.0, 104.0),
            ComponentKind::PresetButton(_) => (64.0, 84.0),
            ComponentKind::ProgramDial(_) => (360.0, 216.0),
            ComponentKind::BacklitButton(_) => (72.0, 84.0),
            ComponentKind::MiniLcd => (252.0, 168.0),
            ComponentKind::Pad(_) => (104.0, 116.0),
            ComponentKind::StepRow => (560.0, 96.0),
            ComponentKind::XyPad => (196.0, 196.0),
            ComponentKind::HSlider => (280.0, 84.0),
            ComponentKind::LedMeter => (84.0, 196.0),
            ComponentKind::Piano => (560.0, 150.0),
            ComponentKind::PitchBend | ComponentKind::ModWheel => (72.0, 196.0),
            ComponentKind::PianoRoll => (880.0, 320.0),
            ComponentKind::Timeline => (880.0, 280.0),
            ComponentKind::Waveform => (880.0, 240.0),
            ComponentKind::MixerStrip => (205.0, 600.0),
            ComponentKind::Envelope => (430.0, 300.0),
            ComponentKind::EqCurve => (430.0, 300.0),
            ComponentKind::TransportBar => (1040.0, 152.0),
            ComponentKind::PatchBay => (1040.0, 520.0),
            ComponentKind::SessionGrid => (700.0, 360.0),
            ComponentKind::AutomationLane => (700.0, 240.0),
            ComponentKind::Browser => (326.0, 360.0),
            ComponentKind::PresetList => (326.0, 240.0),
            ComponentKind::ContextMenu => (300.0, 280.0),
            ComponentKind::ModalDialog => (620.0, 260.0),
            ComponentKind::Dropdown => (300.0, 240.0),
            ComponentKind::NumberField => (240.0, 120.0),
            ComponentKind::DeviceChain => (1040.0, 200.0),
            ComponentKind::ParameterField
            | ComponentKind::SliderField
            | ComponentKind::ChoiceField
            | ComponentKind::SwitchField
            | ComponentKind::RangeField
            | ComponentKind::TextField
            | ComponentKind::ColorField
            | ComponentKind::ActionField
            | ComponentKind::ValueDisplay => (320.0, 64.0),
            ComponentKind::SelectField => (320.0, 220.0),
            ComponentKind::SpectrumAnalyzer => (520.0, 260.0),
            ComponentKind::Tuner => (360.0, 220.0),
            ComponentKind::PadGrid => (420.0, 420.0),
            ComponentKind::Scrubber => (880.0, 110.0),
            ComponentKind::Rack => (1040.0, 360.0),
            ComponentKind::DeviceBrowser => (760.0, 380.0),
            ComponentKind::Mixer => (1040.0, 420.0),
            ComponentKind::SoundReadout => (360.0, 170.0),
            ComponentKind::ScaleMenu => (300.0, 560.0),
            ComponentKind::NoteEditMenu => (320.0, 560.0),
            ComponentKind::NoteFind => (320.0, 240.0),
            ComponentKind::Plot => (430.0, 260.0),
        }
    }
}
