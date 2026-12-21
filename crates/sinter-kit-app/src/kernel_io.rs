//! Rutinas auxiliares del App Kernel: persistencia, catálogo JSON,
//! sincronización con `PanelController` y telemetría de bloques.

use crate::binding::ParamOrigin;
use crate::error::AppError;
use crate::kernel::SinterApp;
use crate::types::{AudioTelemetry, UiEvent};
use sinter_kit_logic::{load_json, save_json, History};
use sinter_kit_ui::gesture::GesturePhase;
use sinter_kit_ui::PanelEvent;

impl SinterApp {
    /// Serializa el proyecto actual a JSON versionado (requiere `PersistenceProvider`).
    pub fn save_project_json(&self) -> Result<String, AppError> {
        if self.persistence_schema.is_none() {
            return Err(AppError::MissingCapability("persistence"));
        }
        save_json(&self.project).map_err(|e| AppError::Persistence(e.to_string()))
    }

    /// Restaura un proyecto desde JSON versionado.
    pub fn load_project_json(&mut self, json: &str) -> Result<(), AppError> {
        if self.persistence_schema.is_none() {
            return Err(AppError::MissingCapability("persistence"));
        }
        let loaded = load_json(json).map_err(|e| AppError::Persistence(e.to_string()))?;
        self.transport.tempo = loaded.tempo;
        self.project = loaded;
        self.history = History::default();
        self.ui_events.push(UiEvent::ProjectLoaded);
        Ok(())
    }

    /// Exporta el catálogo declarativo (dispositivos, parámetros, capacidades)
    /// en JSON ligero, listo para frontends web o MCP.
    #[must_use]
    pub fn catalog_json(&self) -> String {
        let caps = join_quoted(self.capabilities.iter().copied());
        let devices = join_quoted(self.device_ids.keys().map(String::as_str));
        let params: Vec<String> = self
            .params
            .iter()
            .map(|p| {
                format!(
                    "{{\"id\":\"{}\",\"value\":{:.4},\"default\":{:.4}}}",
                    p.id, p.value, p.default
                )
            })
            .collect();
        format!(
            "{{\"name\":\"{}\",\"capabilities\":[{}],\"devices\":[{}],\"params\":[{}]}}",
            self.name,
            caps,
            devices,
            params.join(",")
        )
    }

    pub(crate) fn sync_panel_binding(&mut self, binding_id: &str, value: f32) {
        let Some(ctrl) = self.panel.as_mut() else {
            return;
        };
        for comp in ctrl.panel.rows.iter_mut().flatten() {
            if comp.binding.as_deref() == Some(binding_id) {
                comp.value = value.clamp(0.0, 1.0);
            }
        }
    }

    pub(crate) fn apply_panel_events(&mut self, events: Vec<PanelEvent>) -> Result<(), AppError> {
        for ev in events {
            let binding = self
                .panel
                .as_ref()
                .and_then(|c| c.panel.rows.iter().flatten().find(|k| k.id == ev.id))
                .and_then(|k| k.binding.clone());
            let Some(binding) = binding else {
                continue;
            };
            match ev.phase {
                GesturePhase::Begin => self.params.begin_gesture(&binding)?,
                GesturePhase::Change => {
                    if self.params.set(&binding, ev.value, ParamOrigin::Ui)? {
                        self.forward_device_param(&binding, ev.value);
                        self.ui_events.push(UiEvent::ParamChanged {
                            id: binding,
                            value: ev.value,
                            origin: ParamOrigin::Ui,
                        });
                    }
                }
                GesturePhase::End | GesturePhase::Cancel => {
                    if ev.phase == GesturePhase::Cancel
                        && self.params.set(&binding, ev.value, ParamOrigin::Ui)?
                    {
                        self.forward_device_param(&binding, ev.value);
                        self.ui_events.push(UiEvent::ParamChanged {
                            id: binding.clone(),
                            value: ev.value,
                            origin: ParamOrigin::Ui,
                        });
                    }
                    if let Some((v, origin)) = self.params.end_gesture(&binding)? {
                        self.forward_device_param(&binding, v);
                        self.sync_panel_binding(&binding, v);
                        self.ui_events.push(UiEvent::ParamChanged {
                            id: binding,
                            value: v,
                            origin,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    pub(crate) fn update_telemetry(&mut self, out_l: &[f32], out_r: &[f32]) {
        let frames = out_l.len().min(out_r.len());
        if frames == 0 {
            return;
        }
        let (mut peak_l, mut peak_r, mut sum_l, mut sum_r) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for (&l, &r) in out_l[..frames].iter().zip(out_r[..frames].iter()) {
            peak_l = peak_l.max(l.abs());
            peak_r = peak_r.max(r.abs());
            sum_l += l * l;
            sum_r += r * r;
        }
        let n = frames as f32;
        self.telemetry = AudioTelemetry {
            peak_l,
            peak_r,
            rms_l: (sum_l / n).sqrt(),
            rms_r: (sum_r / n).sqrt(),
        };
    }
}

fn join_quoted<'a>(iter: impl Iterator<Item = &'a str>) -> String {
    iter.map(|s| format!("\"{s}\""))
        .collect::<Vec<_>>()
        .join(",")
}
