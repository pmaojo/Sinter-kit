//! Editores con estado de documento: piano roll, timeline y forma de onda.
//! El modelo y la edición viven en el núcleo, testeables sin renderer;
//! el dibujo consume estos documentos vía display list.

use crate::app_automation::AutomationLaneDoc;
use crate::app_browser::{BrowserDoc, PresetListDoc};
use crate::app_controls::{ContextMenuDoc, DialogDoc, DropdownDoc};
use crate::app_device::DeviceChainDoc;
use crate::app_number::NumberFieldDoc;
use crate::app_session::SessionGridDoc;
use crate::device_browser::DeviceBrowserDoc;
use crate::envelope::EnvelopeDoc;
use crate::eq::EqDoc;
use crate::fields::FieldDoc;
use crate::live_displays::{PadGridDoc, SpectrumDoc, TunerDoc};
use crate::mixer::ChannelStrip;
use crate::mixer_doc::MixerDoc;
use crate::note_menu::{NoteEditMenuDoc, NoteFindDoc, ScaleMenuDoc};
use crate::patchbay::PatchBayDoc;
use crate::piano_roll::PianoRollDoc;
use crate::plot::PlotDoc;
use crate::rack::RackDoc;
use crate::readout::SoundReadoutDoc;
use crate::scrubber::ScrubberDoc;
use crate::timeline::TimelineDoc;
use crate::transport_bar::TransportBarDoc;
use crate::waveform::WaveformDoc;

/// Documento de un componente editor (uno por componente).
#[derive(Debug, Clone, PartialEq)]
pub enum EditorDoc {
    PianoRoll(PianoRollDoc),
    Timeline(TimelineDoc),
    Waveform(WaveformDoc),
    Mixer(ChannelStrip),
    Envelope(EnvelopeDoc),
    Eq(EqDoc),
    Transport(TransportBarDoc),
    PatchBay(PatchBayDoc),
    SessionGrid(SessionGridDoc),
    AutomationLane(AutomationLaneDoc),
    Browser(BrowserDoc),
    PresetList(PresetListDoc),
    ContextMenu(ContextMenuDoc),
    ModalDialog(DialogDoc),
    Dropdown(DropdownDoc),
    NumberField(NumberFieldDoc),
    DeviceChain(DeviceChainDoc),
    Field(FieldDoc),
    Spectrum(SpectrumDoc),
    Tuner(TunerDoc),
    PadGrid(PadGridDoc),
    Scrubber(ScrubberDoc),
    Rack(Box<RackDoc>),
    DeviceBrowser(DeviceBrowserDoc),
    MixerDesk(MixerDoc),
    SoundReadout(SoundReadoutDoc),
    ScaleMenu(ScaleMenuDoc),
    NoteEditMenu(NoteEditMenuDoc),
    NoteFind(NoteFindDoc),
    Plot(PlotDoc),
}

/// Vista horizontal en beats: scroll, zoom y rejilla de snap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeatView {
    /// Beat visible en el borde izquierdo del área de edición.
    pub scroll_beats: f32,
    /// Zoom horizontal: píxeles por beat.
    pub px_per_beat: f32,
    pub beats_per_bar: u32,
    /// Rejilla de snap en beats (1.0 = negra, 0.25 = semicorchea).
    pub snap_beats: f32,
}

impl Default for BeatView {
    fn default() -> Self {
        Self {
            scroll_beats: 0.0,
            px_per_beat: 44.0,
            beats_per_bar: 4,
            snap_beats: 0.25,
        }
    }
}

impl BeatView {
    /// Ajusta un beat a la rejilla (sin bajar de 0).
    #[must_use]
    pub fn snap(&self, beat: f32) -> f32 {
        if self.snap_beats <= 0.0 {
            return beat.max(0.0);
        }
        (beat / self.snap_beats).round() * self.snap_beats.max(0.0)
    }
    /// X local dentro del área de edición para un beat.
    #[must_use]
    pub fn beat_to_x(&self, beat: f32) -> f32 {
        (beat - self.scroll_beats) * self.px_per_beat
    }
    /// Beat para una X local dentro del área de edición.
    #[must_use]
    pub fn x_to_beat(&self, x: f32) -> f32 {
        self.scroll_beats + x / self.px_per_beat.max(1.0)
    }
    /// Zoom centrado en un beat ancla (el beat no se mueve en pantalla).
    pub fn zoom_at(&mut self, anchor_beat: f32, factor: f32) {
        let x = self.beat_to_x(anchor_beat);
        self.px_per_beat = (self.px_per_beat * factor).clamp(8.0, 240.0);
        self.scroll_beats = (anchor_beat - x / self.px_per_beat).max(0.0);
    }
    /// Desplaza la vista; nunca antes del beat 0.
    pub fn scroll_by(&mut self, beats: f32) {
        self.scroll_beats = (self.scroll_beats + beats).max(0.0);
    }
}

/// ¿Es tecla negra este número MIDI?
#[must_use]
pub fn is_black_key(midi: u8) -> bool {
    matches!(midi % 12, 1 | 3 | 6 | 8 | 10)
}

/// Nombre de nota con octava, p. ej. `C4`, `F#3`.
#[must_use]
pub fn note_name(midi: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!(
        "{}{}",
        NAMES[(midi % 12) as usize],
        i16::from(midi) / 12 - 1
    )
}

#[cfg(test)]
#[path = "editor_tests.rs"]
mod editor_tests;
