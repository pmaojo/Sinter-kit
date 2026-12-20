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
