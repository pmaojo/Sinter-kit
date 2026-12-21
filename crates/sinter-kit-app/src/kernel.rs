//! App Kernel (`SinterApp`): fachada headless única.
//!
//! Conecta motor RT (`EngineHost`), documento (`Project` + `History`),
//! transporte (`Transport`), `MidiLearn`, `ParamRegistry` y `PanelController`
//! sin depender de ningún renderer ni ventana.

use crate::binding::ParamRegistry;
use crate::error::AppError;
use crate::types::{AppCommand, AudioTelemetry, UiEvent};
use sinter_kit_engine::EngineHost;
use sinter_kit_logic::{Command, History, MidiLearn, Project, Tempo, Transport};
use sinter_kit_synth_api::{EngineEvent, EngineEventKind, EngineId};
use sinter_kit_ui::display::DisplayList;
use sinter_kit_ui::PanelController;
use std::collections::BTreeMap;

/// Aplicación ensamblada: núcleo headless reutilizable desde cualquier host.
pub struct SinterApp {
    pub(crate) name: String,
    pub(crate) capabilities: Vec<&'static str>,
    engine: EngineHost,
    pub(crate) device_ids: BTreeMap<String, EngineId>,
    pub(crate) device_param_routes: BTreeMap<String, (EngineId, u16)>,
    pending_events: Vec<EngineEvent>,
    pub(crate) project: Project,
    pub(crate) history: History,
    pub(crate) transport: Transport,
    midi_learn: MidiLearn,
    midi_learn_enabled: bool,
    pub(crate) persistence_schema: Option<u32>,
    pub(crate) params: ParamRegistry,
    pub(crate) panel: Option<PanelController>,
    pub(crate) ui_events: Vec<UiEvent>,
    pub(crate) telemetry: AudioTelemetry,
}

impl SinterApp {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_parts(
        name: String,
        capabilities: Vec<&'static str>,
        engine: EngineHost,
        device_ids: BTreeMap<String, EngineId>,
        device_param_routes: BTreeMap<String, (EngineId, u16)>,
        project: Project,
        history: History,
        transport: Transport,
        midi_learn: MidiLearn,
        midi_learn_enabled: bool,
        persistence_schema: Option<u32>,
        params: ParamRegistry,
        panel: Option<PanelController>,
    ) -> Self {
        Self {
            name,
            capabilities,
            engine,
            device_ids,
            device_param_routes,
            pending_events: Vec::with_capacity(256),
            project,
            history,
            transport,
            midi_learn,
            midi_learn_enabled,
            persistence_schema,
            params,
            panel,
            ui_events: Vec::new(),
            telemetry: AudioTelemetry::default(),
        }
    }

    pub(crate) fn enqueue_events(&mut self, events: Vec<EngineEvent>) {
        self.pending_events.extend(events);
    }

    pub(crate) fn forward_device_param(&mut self, param_id: &str, value: f32) {
        if let Some(&(target, index)) = self.device_param_routes.get(param_id) {
            self.pending_events.push(EngineEvent {
                target,
                kind: EngineEventKind::ParamChange { index, value },
            });
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn capabilities(&self) -> &[&'static str] {
        &self.capabilities
    }

    #[must_use]
    pub fn has_capability(&self, name: &str) -> bool {
        self.capabilities.contains(&name)
    }

    #[must_use]
    pub fn params(&self) -> &ParamRegistry {
        &self.params
    }

    #[must_use]
    pub fn transport(&self) -> &Transport {
        &self.transport
    }

    #[must_use]
    pub fn project(&self) -> &Project {
        &self.project
    }

    #[must_use]
    pub fn midi_learn_mut(&mut self) -> Option<&mut MidiLearn> {
        self.midi_learn_enabled.then_some(&mut self.midi_learn)
    }

    #[must_use]
    pub fn telemetry(&self) -> AudioTelemetry {
        self.telemetry
    }

    /// Display list del panel activo (si se instaló `UiBindingProvider`).
    #[must_use]
    pub fn display_list(&self) -> Option<DisplayList> {
        self.panel.as_ref().map(PanelController::display_list)
    }

    /// Drena los eventos de UI acumulados desde la última llamada.
    pub fn drain_ui_events(&mut self) -> Vec<UiEvent> {
        std::mem::take(&mut self.ui_events)
    }

    /// Despacha un comando de control y actualiza estado, motor y eventos UI.
    pub fn dispatch(&mut self, cmd: AppCommand) -> Result<(), AppError> {
        match cmd {
            AppCommand::SetParam { id, value, origin } => {
                if self.params.set(&id, value, origin)? {
                    self.forward_device_param(&id, value);
                    self.sync_panel_binding(&id, value);
                    self.ui_events
                        .push(UiEvent::ParamChanged { id, value, origin });
                }
            }
            AppCommand::BeginGesture { id } => self.params.begin_gesture(&id)?,
            AppCommand::EndGesture { id } => {
                if let Some((value, origin)) = self.params.end_gesture(&id)? {
                    self.forward_device_param(&id, value);
                    self.sync_panel_binding(&id, value);
                    self.ui_events
                        .push(UiEvent::ParamChanged { id, value, origin });
                }
            }
            AppCommand::NoteOn {
                device,
                note,
                velocity,
            } => {
                let target = self.resolve_device(&device)?;
                self.pending_events
                    .push(EngineEvent::note_on(target, note, velocity));
            }
            AppCommand::NoteOff { device, note } => {
                let target = self.resolve_device(&device)?;
                self.pending_events
                    .push(EngineEvent::note_off(target, note));
            }
            AppCommand::Play => {
                self.transport.play();
                self.ui_events
                    .push(UiEvent::TransportChanged(self.transport.state()));
            }
            AppCommand::Stop => {
                self.transport.stop();
                self.ui_events
                    .push(UiEvent::TransportChanged(self.transport.state()));
            }
            AppCommand::SetTempo(bpm) => {
                let cmd = Command::SetTempo {
                    from: self.project.tempo,
                    to: Tempo::new(bpm),
                };
                self.history.execute(&mut self.project, cmd);
                self.transport.tempo = self.project.tempo;
                self.ui_events
                    .push(UiEvent::TempoChanged(self.project.tempo.bpm()));
            }
            AppCommand::Undo => {
                if self.history.undo(&mut self.project) {
                    self.transport.tempo = self.project.tempo;
                    self.ui_events
                        .push(UiEvent::TempoChanged(self.project.tempo.bpm()));
                }
            }
            AppCommand::Redo => {
                if self.history.redo(&mut self.project) {
                    self.transport.tempo = self.project.tempo;
                    self.ui_events
                        .push(UiEvent::TempoChanged(self.project.tempo.bpm()));
                }
            }
            AppCommand::PointerDown { x, y, now_ms } => {
                let events = self.panel_mut()?.pointer_down(x, y, now_ms);
                self.apply_panel_events(events)?;
            }
            AppCommand::PointerMove { x, y, fine } => {
                let events = self.panel_mut()?.pointer_move(x, y, fine);
                self.apply_panel_events(events)?;
            }
            AppCommand::PointerUp => {
                let events = self.panel_mut()?.pointer_up();
                self.apply_panel_events(events)?;
            }
        }
        Ok(())
    }

    /// Renderiza un bloque estéreo sumando la salida de los dispositivos
    /// registrados y actualiza la telemetría de pico/RMS.
    pub fn process_block(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        self.engine
            .process_block(out_l, out_r, &self.pending_events);
        self.pending_events.clear();
        self.update_telemetry(out_l, out_r);
    }

    fn panel_mut(&mut self) -> Result<&mut PanelController, AppError> {
        self.panel
            .as_mut()
            .ok_or(AppError::MissingCapability("ui-binding"))
    }

    fn resolve_device(&self, key: &str) -> Result<EngineId, AppError> {
        self.device_ids
            .get(key)
            .copied()
            .ok_or_else(|| AppError::UnknownDevice(key.into()))
    }
}
