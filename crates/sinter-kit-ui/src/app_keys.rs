//! Teclado y rueda de la capa aplicación.

use crate::component::ComponentKind;
use crate::display::Rect;
use crate::draw_app_browser::{browser_list_area, preset_list_area, visible_rows};
use crate::editors::EditorDoc;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};

impl PanelController {
    /// Tecla con un componente de aplicación enfocado.
    pub(crate) fn app_key(
        &mut self,
        id: &str,
        key_name: &str,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        let kind = self.panel.get_mut(id).map(|c| c.kind);
        if !matches!(
            kind,
            Some(
                ComponentKind::SessionGrid
                    | ComponentKind::AutomationLane
                    | ComponentKind::Browser
                    | ComponentKind::PresetList
                    | ComponentKind::ContextMenu
                    | ComponentKind::ModalDialog
                    | ComponentKind::Dropdown
                    | ComponentKind::NumberField
                    | ComponentKind::DeviceChain
            )
        ) {
            return None;
        }
        let comp = self.panel.get_mut(id)?;
        match &mut comp.editor {
            Some(EditorDoc::SessionGrid(doc)) => {
                let (t, s) = doc.selected.unwrap_or((0, 0));
                match key_name {
                    "ArrowRight" => {
                        doc.selected = Some(((t + 1).min(doc.tracks.len().saturating_sub(1)), s))
                    }
                    "ArrowLeft" => doc.selected = Some((t.saturating_sub(1), s)),
                    "ArrowDown" => {
                        doc.selected = Some((t, (s + 1).min(doc.scenes.len().saturating_sub(1))))
                    }
                    "ArrowUp" => doc.selected = Some((t, s.saturating_sub(1))),
                    " " | "Space" | "Enter" => {
                        doc.launch_clip(t, s);
                    }
                    "m" | "M" => {
                        doc.toggle_mute(t);
                    }
                    "s" | "S" => {
                        doc.toggle_solo(t);
                    }
                    _ => return Some(Vec::new()),
                }
            }
            Some(EditorDoc::AutomationLane(doc)) => {
                let step = if fine { 0.01 } else { 0.05 };
                match key_name {
                    "Tab" => {
                        let n = doc.points.len();
                        if n > 0 {
                            doc.selected = Some(doc.selected.map_or(0, |i| (i + 1) % n));
                        }
                    }
                    "ArrowUp" | "ArrowDown" => {
                        if let Some(i) = doc.selected {
                            let p = doc.points[i];
                            let d = if key_name == "ArrowUp" { step } else { -step };
                            doc.move_point(i, p.beat, p.value + d);
                        }
                    }
                    "ArrowRight" | "ArrowLeft" => {
                        if let Some(i) = doc.selected {
                            let p = doc.points[i];
                            let d = if key_name == "ArrowRight" {
                                0.25
                            } else {
                                -0.25
                            };
                            doc.move_point(i, p.beat + d, p.value);
                        }
                    }
                    "Delete" | "Backspace" => {
                        if let Some(i) = doc.selected {
                            doc.remove_point(i);
                        }
                    }
                    _ => return Some(Vec::new()),
                }
            }
            Some(EditorDoc::Browser(doc)) => match key_name {
                "ArrowDown" => doc.move_selection(1),
                "ArrowUp" => doc.move_selection(-1),
                "ArrowRight" => {
                    if let Some(i) = doc.selected {
                        if doc.nodes[i].is_folder() && !doc.nodes[i].expanded {
                            doc.toggle(i);
                        }
                    }
                }
                "ArrowLeft" => {
                    if let Some(i) = doc.selected {
                        if doc.nodes[i].is_folder() && doc.nodes[i].expanded {
                            doc.toggle(i);
                        }
                    }
                }
                "Enter" | " " | "Space" => {
                    if let Some(i) = doc.selected {
                        doc.toggle(i);
                    }
                }
                "Backspace" => {
                    let mut q = doc.query.clone();
                    q.pop();
                    doc.set_query(&q);
                }
                "Escape" => doc.set_query(""),
                k if k.chars().count() == 1 => {
                    let q = format!("{}{k}", doc.query);
                    doc.set_query(&q);
                }
                _ => return Some(Vec::new()),
            },
            Some(EditorDoc::PresetList(doc)) => match key_name {
                "ArrowDown" | "ArrowRight" => doc.step(1),
                "ArrowUp" | "ArrowLeft" => doc.step(-1),
                "f" | "F" | "*" => {
                    if let Some(i) = doc.selected {
                        doc.toggle_favorite(i);
                    }
                }
                _ => return Some(Vec::new()),
            },
            Some(EditorDoc::ContextMenu(doc)) => match key_name {
                "ArrowDown" => {
                    doc.open = true;
                    doc.move_highlight(1);
                }
                "ArrowUp" => {
                    doc.open = true;
                    doc.move_highlight(-1);
                }
                "Enter" | " " | "Space" => {
                    if doc.open {
                        if let Some(i) = doc.highlighted {
                            doc.choose(i);
                        }
                    } else {
                        doc.open = true;
                    }
                }
                "Escape" => doc.open = false,
                _ => return Some(Vec::new()),
            },
            Some(EditorDoc::ModalDialog(doc)) => match key_name {
                "Tab" | "ArrowRight" | "ArrowLeft" => {
                    if !doc.buttons.is_empty() {
                        let d = if key_name == "ArrowLeft" { -1 } else { 1 };
                        doc.focused =
                            (doc.focused as i32 + d).rem_euclid(doc.buttons.len() as i32) as usize;
                    }
                }
                "Enter" | " " | "Space" => {
                    if doc.open {
                        doc.press_button(doc.focused);
                    } else {
                        doc.reopen();
                    }
                }
                "Escape" => {
                    if doc.open {
                        doc.press_button(0);
                    }
                }
                _ => return Some(Vec::new()),
            },
            Some(EditorDoc::Dropdown(doc)) => match key_name {
                "ArrowDown" => {
                    if doc.open {
                        doc.move_highlight(1);
                    } else {
                        doc.choose((doc.selected + 1).min(doc.options.len().saturating_sub(1)));
                    }
                }
                "ArrowUp" => {
                    if doc.open {
                        doc.move_highlight(-1);
                    } else {
                        doc.choose(doc.selected.saturating_sub(1));
                    }
                }
                "Enter" | " " | "Space" => {
                    if doc.open {
                        doc.choose(doc.highlighted);
                    } else {
                        doc.toggle_open();
                    }
                }
                "Escape" => doc.open = false,
                k if k.chars().count() == 1 => {
                    doc.type_ahead(k.chars().next().unwrap());
                }
                _ => return Some(Vec::new()),
            },
            Some(EditorDoc::NumberField(doc)) => {
                if doc.editing.is_some() {
                    doc.edit_key(key_name);
                } else {
                    match key_name {
                        "ArrowUp" | "ArrowRight" => doc.nudge(1.0, fine),
                        "ArrowDown" | "ArrowLeft" => doc.nudge(-1.0, fine),
                        "PageUp" => doc.nudge(10.0, fine),
                        "PageDown" => doc.nudge(-10.0, fine),
                        "Home" => doc.set_value(doc.min),
                        "End" => doc.set_value(doc.max),
                        "Enter" | "F2" => doc.begin_edit(),
                        k if k.chars().count() == 1
                            && k.chars()
                                .next()
                                .is_some_and(|c| c.is_ascii_digit() || c == '-') =>
                        {
                            doc.editing = Some(k.into());
                        }
                        _ => return Some(Vec::new()),
                    }
                }
            }
            Some(EditorDoc::DeviceChain(doc)) => {
                let i = doc.selected.unwrap_or(0);
                match key_name {
                    "ArrowRight" => {
                        doc.selected = Some((i + 1).min(doc.devices.len().saturating_sub(1)))
                    }
                    "ArrowLeft" => doc.selected = Some(i.saturating_sub(1)),
                    "b" | "B" => {
                        doc.toggle_bypass(i);
                    }
                    "c" | "C" => {
                        doc.toggle_collapsed(i);
                    }
                    "Delete" | "Backspace" => {
                        doc.remove_device(i);
                    }
                    _ => return Some(Vec::new()),
                }
            }
            _ => return None,
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }

    /// Rueda sobre un componente de aplicación.
    pub(crate) fn app_wheel(
        &mut self,
        id: &str,
        cell: Rect,
        notches: f32,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        match &mut comp.editor {
            Some(EditorDoc::Browser(doc)) => {
                let rows = visible_rows(browser_list_area(cell));
                let max = doc.visible_indices().len().saturating_sub(rows);
                doc.scroll =
                    (doc.scroll as i32 - notches.signum() as i32).clamp(0, max as i32) as usize;
            }
            Some(EditorDoc::PresetList(doc)) => {
                let rows = visible_rows(preset_list_area(cell));
                let max = doc.visible_indices().len().saturating_sub(rows);
                doc.scroll =
                    (doc.scroll as i32 - notches.signum() as i32).clamp(0, max as i32) as usize;
            }
            Some(EditorDoc::NumberField(doc)) => {
                doc.nudge(f64::from(notches.signum()), fine);
            }
            Some(EditorDoc::Dropdown(doc)) => {
                if doc.open {
                    doc.move_highlight(-notches.signum() as i32);
                } else {
                    let next = (doc.selected as i32 - notches.signum() as i32)
                        .clamp(0, doc.options.len().saturating_sub(1) as i32);
                    doc.choose(next as usize);
                }
            }
            Some(EditorDoc::ContextMenu(doc)) => {
                doc.open = true;
                doc.move_highlight(-notches.signum() as i32);
            }
            _ => return None,
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }
}
