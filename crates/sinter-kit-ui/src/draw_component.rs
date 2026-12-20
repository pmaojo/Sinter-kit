//! Despacho de dibujo por tipo de componente a su modelo.

use crate::component::{Component, ComponentKind};
use crate::display::{Rect, Shape};
use crate::draw_app_automation::draw_automation_lane;
use crate::draw_app_browser::{draw_browser, draw_preset_list};
use crate::draw_app_controls::{draw_context_menu, draw_dropdown};
use crate::draw_app_device::draw_device_chain;
use crate::draw_app_dialog::draw_modal_dialog;
use crate::draw_app_number::draw_number_field;
use crate::draw_app_session::draw_session_grid;
use crate::draw_banana::draw_banana_jack;
use crate::draw_buttons::{
    draw_latching_button, draw_led_button, draw_membrane_button, draw_preset_button,
};
use crate::draw_curves::{draw_envelope, draw_eq};
use crate::draw_displays::{draw_lcd, draw_led_display, draw_led_meter, draw_step_row};
use crate::draw_fader::{draw_button, draw_fader};
use crate::draw_fields::draw_field;
use crate::draw_keys::{draw_piano, draw_wheel};
use crate::draw_knob::draw_knob;
use crate::draw_live::{draw_pad_grid, draw_spectrum, draw_tuner};
use crate::draw_micro::{draw_backlit_button, draw_program_dial};
use crate::draw_micro_lcd::draw_mini_lcd;
use crate::draw_mixer::draw_mixer_strip;
use crate::draw_mixer_full::draw_mixer;
use crate::draw_note_menu::{draw_note_edit_menu, draw_note_find, draw_scale_menu};
use crate::draw_pads::{draw_hslider, draw_pad, draw_xy_pad};
use crate::draw_patchbay::draw_patchbay;
use crate::draw_piano_roll::draw_piano_roll;
use crate::draw_plot::draw_plot;
use crate::draw_rack::draw_rack;
use crate::draw_rocker::draw_rocker;
use crate::draw_shelves::draw_device_browser;
use crate::draw_switches::{draw_bat_toggle, draw_jack, draw_led, draw_rotary_switch};
use crate::draw_timeline::draw_timeline;
use crate::draw_transport::draw_transport_bar;
use crate::draw_vu::draw_vu_twin;
use crate::draw_waveform::draw_waveform;
use crate::draw_workstation::{draw_scrubber, draw_sound_readout};
use crate::theme::Theme;

/// Dibuja un componente en su celda.
#[must_use]
pub fn draw_component(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    match comp.kind {
        ComponentKind::Knob(model) => draw_knob(theme, cell, comp, model),
        ComponentKind::Fader(model) => draw_fader(theme, cell, comp, model),
        ComponentKind::VuTwin => draw_vu_twin(theme, cell, comp),
        ComponentKind::Button(color) => draw_button(theme, cell, comp, color),
        ComponentKind::Rocker(model) => draw_rocker(theme, cell, comp, model),
        ComponentKind::Led(color) => draw_led(theme, cell, comp, color),
        ComponentKind::LedButton(color) => draw_led_button(theme, cell, comp, color),
        ComponentKind::BatToggle => draw_bat_toggle(theme, cell, comp),
        ComponentKind::MembraneButton(color) => draw_membrane_button(theme, cell, comp, color),
        ComponentKind::LatchingButton(color) => draw_latching_button(theme, cell, comp, color),
        ComponentKind::RotarySwitch(n) => draw_rotary_switch(theme, cell, comp, n),
        ComponentKind::Jack => draw_jack(theme, cell, comp),
        ComponentKind::BananaJack(color) => draw_banana_jack(theme, cell, comp, color),
        ComponentKind::Lcd => draw_lcd(theme, cell, comp),
        ComponentKind::LedDisplay => draw_led_display(theme, cell, comp),
        ComponentKind::PresetButton(c) => draw_preset_button(theme, cell, comp, c),
        ComponentKind::Pad(color) => draw_pad(theme, cell, comp, color),
        ComponentKind::StepRow => draw_step_row(theme, cell, comp),
        ComponentKind::XyPad => draw_xy_pad(theme, cell, comp),
        ComponentKind::HSlider => draw_hslider(theme, cell, comp),
        ComponentKind::LedMeter => draw_led_meter(theme, cell, comp),
        ComponentKind::Piano => draw_piano(theme, cell, comp),
        ComponentKind::PitchBend => draw_wheel(theme, cell, comp, true),
        ComponentKind::ModWheel => draw_wheel(theme, cell, comp, false),
        ComponentKind::PianoRoll => draw_piano_roll(theme, cell, comp),
        ComponentKind::Timeline => draw_timeline(theme, cell, comp),
        ComponentKind::Waveform => draw_waveform(theme, cell, comp),
        ComponentKind::MixerStrip => draw_mixer_strip(theme, cell, comp),
        ComponentKind::Envelope => draw_envelope(theme, cell, comp),
        ComponentKind::EqCurve => draw_eq(theme, cell, comp),
        ComponentKind::TransportBar => draw_transport_bar(theme, cell, comp),
        ComponentKind::PatchBay => draw_patchbay(theme, cell, comp),
        ComponentKind::ProgramDial(n) => draw_program_dial(theme, cell, comp, n),
        ComponentKind::BacklitButton(c) => draw_backlit_button(theme, cell, comp, c),
        ComponentKind::MiniLcd => draw_mini_lcd(theme, cell, comp),
        ComponentKind::SessionGrid => draw_session_grid(theme, cell, comp),
        ComponentKind::AutomationLane => draw_automation_lane(theme, cell, comp),
        ComponentKind::Browser => draw_browser(theme, cell, comp),
        ComponentKind::PresetList => draw_preset_list(theme, cell, comp),
        ComponentKind::ContextMenu => draw_context_menu(theme, cell, comp),
        ComponentKind::ModalDialog => draw_modal_dialog(theme, cell, comp),
        ComponentKind::Dropdown => draw_dropdown(theme, cell, comp),
        ComponentKind::NumberField => draw_number_field(theme, cell, comp),
        ComponentKind::DeviceChain => draw_device_chain(theme, cell, comp),
        ComponentKind::ParameterField
        | ComponentKind::SliderField
        | ComponentKind::ChoiceField
        | ComponentKind::SwitchField
        | ComponentKind::SelectField
        | ComponentKind::RangeField
        | ComponentKind::TextField
        | ComponentKind::ColorField
        | ComponentKind::ActionField
        | ComponentKind::ValueDisplay => draw_field(theme, cell, comp),
        ComponentKind::SpectrumAnalyzer => draw_spectrum(theme, cell, comp),
        ComponentKind::Tuner => draw_tuner(theme, cell, comp),
        ComponentKind::PadGrid => draw_pad_grid(theme, cell, comp),
        ComponentKind::Scrubber => draw_scrubber(theme, cell, comp),
        ComponentKind::Rack => draw_rack(theme, cell, comp),
        ComponentKind::DeviceBrowser => draw_device_browser(theme, cell, comp),
        ComponentKind::Mixer => draw_mixer(theme, cell, comp),
        ComponentKind::SoundReadout => draw_sound_readout(theme, cell, comp),
        ComponentKind::ScaleMenu => draw_scale_menu(theme, cell, comp),
        ComponentKind::NoteEditMenu => draw_note_edit_menu(theme, cell, comp),
        ComponentKind::NoteFind => draw_note_find(theme, cell, comp),
        ComponentKind::Plot => draw_plot(theme, cell, comp),
    }
}
