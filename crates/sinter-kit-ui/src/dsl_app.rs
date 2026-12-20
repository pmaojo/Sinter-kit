//! Métodos DSL de la capa aplicación (sesión, automation, browser,
//! presets, menú, diálogo, dropdown, número, device chain).

use crate::component::ComponentKind;
use crate::dsl::RowBuilder;
use crate::editors::EditorDoc;

impl RowBuilder {
    pub fn session_grid(&mut self, id: &str, doc: crate::app_session::SessionGridDoc) -> &mut Self {
        self.add(id, ComponentKind::SessionGrid);
        self.last().editor = Some(EditorDoc::SessionGrid(doc));
        self
    }
    pub fn automation_lane(
        &mut self,
        id: &str,
        doc: crate::app_automation::AutomationLaneDoc,
    ) -> &mut Self {
        self.add(id, ComponentKind::AutomationLane);
        self.last().editor = Some(EditorDoc::AutomationLane(doc));
        self
    }
    pub fn browser(&mut self, id: &str, doc: crate::app_browser::BrowserDoc) -> &mut Self {
        self.add(id, ComponentKind::Browser);
        self.last().editor = Some(EditorDoc::Browser(doc));
        self
    }
    pub fn preset_list(&mut self, id: &str, doc: crate::app_browser::PresetListDoc) -> &mut Self {
        self.add(id, ComponentKind::PresetList);
        self.last().editor = Some(EditorDoc::PresetList(doc));
        self
    }
    pub fn context_menu(
        &mut self,
        id: &str,
        doc: crate::app_controls::ContextMenuDoc,
    ) -> &mut Self {
        self.add(id, ComponentKind::ContextMenu);
        self.last().editor = Some(EditorDoc::ContextMenu(doc));
        self
    }
    pub fn modal_dialog(&mut self, id: &str, doc: crate::app_controls::DialogDoc) -> &mut Self {
        self.add(id, ComponentKind::ModalDialog);
        self.last().editor = Some(EditorDoc::ModalDialog(doc));
        self
    }
    pub fn dropdown(&mut self, id: &str, doc: crate::app_controls::DropdownDoc) -> &mut Self {
        self.add(id, ComponentKind::Dropdown);
        self.last().editor = Some(EditorDoc::Dropdown(doc));
        self
    }
    pub fn number_field(&mut self, id: &str, doc: crate::app_number::NumberFieldDoc) -> &mut Self {
        self.add(id, ComponentKind::NumberField);
        self.last().editor = Some(EditorDoc::NumberField(doc));
        self
    }
    pub fn device_chain(&mut self, id: &str, doc: crate::app_device::DeviceChainDoc) -> &mut Self {
        self.add(id, ComponentKind::DeviceChain);
        self.last().editor = Some(EditorDoc::DeviceChain(doc));
        self
    }
}

impl RowBuilder {
    /// Campo de la familia fields (parameter/slider/choice/…/value).
    pub fn field(&mut self, id: &str, doc: crate::fields::FieldDoc) -> &mut Self {
        use crate::fields::FieldKind;
        let kind = match doc.kind {
            FieldKind::Parameter => ComponentKind::ParameterField,
            FieldKind::Slider => ComponentKind::SliderField,
            FieldKind::Choice => ComponentKind::ChoiceField,
            FieldKind::Switch => ComponentKind::SwitchField,
            FieldKind::Select => ComponentKind::SelectField,
            FieldKind::Range => ComponentKind::RangeField,
            FieldKind::Text => ComponentKind::TextField,
            FieldKind::Color => ComponentKind::ColorField,
            FieldKind::Action => ComponentKind::ActionField,
            FieldKind::ValueDisplay => ComponentKind::ValueDisplay,
        };
        self.add(id, kind);
        self.last().value = doc.event_value();
        self.last().editor = Some(EditorDoc::Field(doc));
        self
    }
    pub fn spectrum_analyzer(
        &mut self,
        id: &str,
        doc: crate::live_displays::SpectrumDoc,
    ) -> &mut Self {
        self.add(id, ComponentKind::SpectrumAnalyzer);
        self.last().editor = Some(EditorDoc::Spectrum(doc));
        self
    }
    pub fn tuner(&mut self, id: &str, doc: crate::live_displays::TunerDoc) -> &mut Self {
        self.add(id, ComponentKind::Tuner);
        self.last().editor = Some(EditorDoc::Tuner(doc));
        self
    }
    pub fn pad_grid(&mut self, id: &str, doc: crate::live_displays::PadGridDoc) -> &mut Self {
        self.add(id, ComponentKind::PadGrid);
        self.last().editor = Some(EditorDoc::PadGrid(doc));
        self
    }
    pub fn scrubber(&mut self, id: &str, doc: crate::scrubber::ScrubberDoc) -> &mut Self {
        self.add(id, ComponentKind::Scrubber);
        self.last().editor = Some(EditorDoc::Scrubber(doc));
        self
    }
    pub fn rack(&mut self, id: &str, doc: crate::rack::RackDoc) -> &mut Self {
        self.add(id, ComponentKind::Rack);
        self.last().editor = Some(EditorDoc::Rack(Box::new(doc)));
        self
    }
    pub fn device_browser(
        &mut self,
        id: &str,
        doc: crate::device_browser::DeviceBrowserDoc,
    ) -> &mut Self {
        self.add(id, ComponentKind::DeviceBrowser);
        self.last().editor = Some(EditorDoc::DeviceBrowser(doc));
        self
    }
    pub fn mixer(&mut self, id: &str, doc: crate::mixer_doc::MixerDoc) -> &mut Self {
        self.add(id, ComponentKind::Mixer);
        self.last().editor = Some(EditorDoc::MixerDesk(doc));
        self
    }
    pub fn sound_readout(&mut self, id: &str, doc: crate::readout::SoundReadoutDoc) -> &mut Self {
        self.add(id, ComponentKind::SoundReadout);
        self.last().editor = Some(EditorDoc::SoundReadout(doc));
        self
    }
    pub fn scale_menu(&mut self, id: &str, doc: crate::note_menu::ScaleMenuDoc) -> &mut Self {
        self.add(id, ComponentKind::ScaleMenu);
        self.last().editor = Some(EditorDoc::ScaleMenu(doc));
        self
    }
    pub fn note_edit_menu(
        &mut self,
        id: &str,
        doc: crate::note_menu::NoteEditMenuDoc,
    ) -> &mut Self {
        self.add(id, ComponentKind::NoteEditMenu);
        self.last().editor = Some(EditorDoc::NoteEditMenu(doc));
        self
    }
    pub fn note_find(&mut self, id: &str, doc: crate::note_menu::NoteFindDoc) -> &mut Self {
        self.add(id, ComponentKind::NoteFind);
        self.last().editor = Some(EditorDoc::NoteFind(doc));
        self
    }
}
