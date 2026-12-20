//! Teclado de la familia workstation (ver `workstation_input`).

use crate::component::ComponentKind;
use crate::editors::EditorDoc;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};
use sinter_kit_logic::NoteEditOp;

impl PanelController {
    /// Teclado con un componente de la familia enfocado.
    pub(crate) fn workstation_key(
        &mut self,
        id: &str,
        key_name: &str,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        match (&comp.kind, &mut comp.editor) {
            (ComponentKind::PianoRoll, Some(EditorDoc::PianoRoll(doc))) => {
                let grid = doc.view.snap_beats;
                let op = match key_name {
                    "q" | "Q" => NoteEditOp::Quantize {
                        grid_beats: grid,
                        strength: if fine { 0.5 } else { 1.0 },
                    },
                    "l" | "L" => NoteEditOp::Legato { gap_beats: 0.02 },
                    "j" | "J" => NoteEditOp::Join,
                    "s" | "S" => NoteEditOp::SplitAt(doc.playhead_beats),
                    "ArrowUp" => NoteEditOp::Transpose(if fine { 12 } else { 1 }),
                    "ArrowDown" => NoteEditOp::Transpose(if fine { -12 } else { -1 }),
                    "ArrowRight" => NoteEditOp::ShiftTime(grid),
                    "ArrowLeft" => NoteEditOp::ShiftTime(-grid),
                    "+" | "=" => NoteEditOp::ScaleVelocity(1.1),
                    "-" => NoteEditOp::ScaleVelocity(0.9),
                    "c" | "C" => NoteEditOp::SetChance(0.5),
                    "f" | "F" => match doc.active_scale() {
                        Some(scale) => NoteEditOp::FitToScale(scale),
                        None => return Some(Vec::new()),
                    },
                    _ => return None,
                };
                doc.apply_op(&op);
            }
            (ComponentKind::Scrubber, Some(EditorDoc::Scrubber(doc))) => {
                let step = if fine { 1.0 } else { 4.0 };
                match key_name {
                    "ArrowRight" => doc.seek_by(step),
                    "ArrowLeft" => doc.seek_by(-step),
                    "Home" => doc.seek(0.0),
                    "End" => doc.seek(doc.len_beats),
                    "[" => {
                        doc.step_cue(-1);
                    }
                    "]" => {
                        doc.step_cue(1);
                    }
                    " " | "Space" => doc.playing = !doc.playing,
                    _ => return None,
                }
            }
            (ComponentKind::Rack, Some(EditorDoc::Rack(doc))) => match key_name {
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" => {
                    doc.selected_macro = key_name.parse::<usize>().unwrap_or(1) - 1;
                }
                "ArrowUp" | "ArrowRight" => {
                    let idx = doc.selected_macro;
                    let value = doc.macros[idx].value + if fine { 0.01 } else { 0.05 };
                    doc.set_macro(idx, value);
                }
                "ArrowDown" | "ArrowLeft" => {
                    let idx = doc.selected_macro;
                    let value = doc.macros[idx].value - if fine { 0.01 } else { 0.05 };
                    doc.set_macro(idx, value);
                }
                "m" | "M" => {
                    if let Some(i) = doc.selected_chain {
                        doc.toggle_chain_mute(i);
                    }
                }
                "s" | "S" => {
                    if let Some(i) = doc.selected_chain {
                        doc.toggle_chain_solo(i);
                    }
                }
                _ => return None,
            },
            (ComponentKind::DeviceBrowser, Some(EditorDoc::DeviceBrowser(doc))) => match key_name {
                "ArrowRight" => doc.move_selection(1, 0),
                "ArrowLeft" => doc.move_selection(-1, 0),
                "ArrowDown" => doc.move_selection(0, 1),
                "ArrowUp" => doc.move_selection(0, -1),
                "f" | "F" => {
                    if let Some((s, i)) = doc.selected {
                        doc.toggle_favorite(s, i);
                    }
                }
                "Backspace" => {
                    let mut q = doc.query.clone();
                    q.pop();
                    doc.set_query(&q);
                }
                key if key.chars().count() == 1 => {
                    let q = format!("{}{key}", doc.query);
                    doc.set_query(&q);
                }
                _ => return None,
            },
            (ComponentKind::Mixer, Some(EditorDoc::MixerDesk(doc))) => match key_name {
                "ArrowRight" => doc.move_selection(1),
                "ArrowLeft" => doc.move_selection(-1),
                "ArrowUp" | "+" => doc.nudge_selected_fader(if fine { 0.01 } else { 0.05 }),
                "ArrowDown" | "-" => doc.nudge_selected_fader(if fine { -0.01 } else { -0.05 }),
                "m" | "M" => {
                    let idx = doc.selected;
                    if let Some(s) = doc.strip_mut(idx) {
                        s.mute = !s.mute;
                    }
                }
                "s" | "S" => {
                    let idx = doc.selected;
                    if let Some(s) = doc.strip_mut(idx) {
                        s.solo = !s.solo;
                    }
                }
                _ => return None,
            },
            (ComponentKind::ScaleMenu, Some(EditorDoc::ScaleMenu(doc))) => match key_name {
                "ArrowDown" => doc.move_highlight(1),
                "ArrowUp" => doc.move_highlight(-1),
                "Enter" | " " => {
                    doc.choose(doc.highlighted);
                }
                _ => return None,
            },
            (ComponentKind::NoteEditMenu, Some(EditorDoc::NoteEditMenu(doc))) => match key_name {
                "ArrowDown" => doc.move_highlight(1),
                "ArrowUp" => doc.move_highlight(-1),
                "Enter" | " " => {
                    if let Some(op) = doc.ops().get(doc.highlighted) {
                        doc.last_op = Some(op.label());
                    }
                }
                _ => return None,
            },
            (ComponentKind::NoteFind, Some(EditorDoc::NoteFind(doc))) => match key_name {
                "ArrowDown" | "ArrowRight" => {
                    let idx = (doc.mode as usize + 1) % crate::note_menu::NoteFindMode::ALL.len();
                    doc.mode = crate::note_menu::NoteFindMode::ALL[idx];
                }
                "ArrowUp" | "ArrowLeft" => {
                    let len = crate::note_menu::NoteFindMode::ALL.len();
                    doc.mode =
                        crate::note_menu::NoteFindMode::ALL[(doc.mode as usize + len - 1) % len];
                }
                _ => return None,
            },
            (ComponentKind::SoundReadout, Some(EditorDoc::SoundReadout(doc))) => match key_name {
                "r" | "R" => doc.reset_peak(),
                _ => return None,
            },
            _ => return None,
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }
}
