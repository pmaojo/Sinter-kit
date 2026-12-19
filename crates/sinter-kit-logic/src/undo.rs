//! Undo/redo por comandos, con coalescencia de gestos: los comandos con
//! la misma clave entre `begin_gesture`/`end_gesture` se funden en una
//! sola entrada que revierte al estado inicial del gesto.

use crate::document::{Clip, Note, Project, Track};
use crate::time::Tempo;

/// Comando reversible: cada variante guarda lo necesario para aplicar/revertir.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    AddTrack {
        track: Track,
    },
    RemoveTrack {
        track: Track,
        index: usize,
    },
    RenameTrack {
        id: u64,
        from: String,
        to: String,
    },
    AddClip {
        track_id: u64,
        clip: Clip,
    },
    RemoveClip {
        track_id: u64,
        clip: Clip,
    },
    AddNote {
        track_id: u64,
        clip_id: u64,
        note: Note,
    },
    RemoveNote {
        track_id: u64,
        clip_id: u64,
        note: Note,
    },
    /// Mover/redimensionar nota; coalescible por gesto.
    MoveNote {
        track_id: u64,
        clip_id: u64,
        index: usize,
        from: Note,
        to: Note,
    },
    /// Cambiar tempo; coalescible por gesto (arrastre del campo BPM).
    SetTempo {
        from: Tempo,
        to: Tempo,
    },
    SetTrackMuted {
        id: u64,
        from: bool,
        to: bool,
    },
}

impl Command {
    /// Clave de coalescencia: comandos seguidos con la misma clave dentro
    /// de un gesto se funden. `None` = nunca se funde.
    #[must_use]
    pub fn coalesce_key(&self) -> Option<String> {
        match self {
            Self::MoveNote {
                track_id,
                clip_id,
                index,
                ..
            } => Some(format!("move-note:{track_id}:{clip_id}:{index}")),
            Self::SetTempo { .. } => Some("set-tempo".into()),
            _ => None,
        }
    }

    /// Funde `next` sobre `self` conservando el `from` original.
    fn absorb(&mut self, next: &Self) -> bool {
        match (self, next) {
            (Self::MoveNote { to, .. }, Self::MoveNote { to: next_to, .. }) => {
                *to = *next_to;
                true
            }
            (Self::SetTempo { to, .. }, Self::SetTempo { to: next_to, .. }) => {
                *to = *next_to;
                true
            }
            _ => false,
        }
    }

    pub fn apply(&self, project: &mut Project) {
        match self {
            Self::AddTrack { track } => project.tracks.push(track.clone()),
            Self::RemoveTrack { track, .. } => project.tracks.retain(|t| t.id != track.id),
            Self::RenameTrack { id, to, .. } => {
                if let Some(t) = project.track_mut(*id) {
                    t.name.clone_from(to);
                }
            }
            Self::AddClip { track_id, clip } => {
                if let Some(t) = project.track_mut(*track_id) {
                    t.clips.push(clip.clone());
                }
            }
            Self::RemoveClip { track_id, clip } => {
                if let Some(t) = project.track_mut(*track_id) {
                    t.clips.retain(|c| c.id != clip.id);
                }
            }
            Self::AddNote {
                track_id,
                clip_id,
                note,
            } => {
                if let Some(c) = clip_mut(project, *track_id, *clip_id) {
                    c.notes.push(*note);
                }
            }
            Self::RemoveNote {
                track_id,
                clip_id,
                note,
            } => {
                if let Some(c) = clip_mut(project, *track_id, *clip_id) {
                    if let Some(i) = c.notes.iter().position(|n| n == note) {
                        c.notes.remove(i);
                    }
                }
            }
            Self::MoveNote {
                track_id,
                clip_id,
                index,
                to,
                ..
            } => {
                if let Some(n) = note_mut(project, *track_id, *clip_id, *index) {
                    *n = *to;
                }
            }
            Self::SetTempo { to, .. } => project.tempo = *to,
            Self::SetTrackMuted { id, to, .. } => {
                if let Some(t) = project.track_mut(*id) {
                    t.muted = *to;
                }
            }
        }
    }

    pub fn revert(&self, project: &mut Project) {
        match self {
            Self::AddTrack { track } => project.tracks.retain(|t| t.id != track.id),
            Self::RemoveTrack { track, index } => {
                let at = (*index).min(project.tracks.len());
                project.tracks.insert(at, track.clone());
            }
            Self::RenameTrack { id, from, .. } => {
                if let Some(t) = project.track_mut(*id) {
                    t.name.clone_from(from);
                }
            }
            Self::AddClip { track_id, clip } => Self::RemoveClip {
                track_id: *track_id,
                clip: clip.clone(),
            }
            .apply(project),
            Self::RemoveClip { track_id, clip } => Self::AddClip {
                track_id: *track_id,
                clip: clip.clone(),
            }
            .apply(project),
            Self::AddNote {
                track_id,
                clip_id,
                note,
            } => Self::RemoveNote {
                track_id: *track_id,
                clip_id: *clip_id,
                note: *note,
            }
            .apply(project),
            Self::RemoveNote {
                track_id,
                clip_id,
                note,
            } => Self::AddNote {
                track_id: *track_id,
                clip_id: *clip_id,
                note: *note,
            }
            .apply(project),
            Self::MoveNote {
                track_id,
                clip_id,
                index,
                from,
                ..
            } => {
                if let Some(n) = note_mut(project, *track_id, *clip_id, *index) {
                    *n = *from;
                }
            }
            Self::SetTempo { from, .. } => project.tempo = *from,
            Self::SetTrackMuted { id, from, .. } => {
                if let Some(t) = project.track_mut(*id) {
                    t.muted = *from;
                }
            }
        }
    }
}

fn clip_mut(project: &mut Project, track_id: u64, clip_id: u64) -> Option<&mut Clip> {
    project
        .track_mut(track_id)?
        .clips
        .iter_mut()
        .find(|c| c.id == clip_id)
}

fn note_mut(project: &mut Project, track_id: u64, clip_id: u64, index: usize) -> Option<&mut Note> {
    clip_mut(project, track_id, clip_id)?.notes.get_mut(index)
}

/// Historial de undo/redo.
#[derive(Debug, Default)]
pub struct History {
    undo_stack: Vec<Command>,
    redo_stack: Vec<Command>,
    gesture_open: bool,
}

impl History {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    pub fn begin_gesture(&mut self) {
        self.gesture_open = true;
    }
    pub fn end_gesture(&mut self) {
        self.gesture_open = false;
    }
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
    #[must_use]
    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    /// Aplica el comando y lo registra; dentro de un gesto, funde con el
    /// anterior si comparten clave de coalescencia.
    pub fn execute(&mut self, project: &mut Project, command: Command) {
        command.apply(project);
        self.redo_stack.clear();
        if self.gesture_open {
            if let (Some(key), Some(last)) = (command.coalesce_key(), self.undo_stack.last_mut()) {
                if last.coalesce_key().as_deref() == Some(key.as_str()) && last.absorb(&command) {
                    return;
                }
            }
        }
        self.undo_stack.push(command);
    }

    pub fn undo(&mut self, project: &mut Project) -> bool {
        match self.undo_stack.pop() {
            Some(command) => {
                command.revert(project);
                self.redo_stack.push(command);
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self, project: &mut Project) -> bool {
        match self.redo_stack.pop() {
            Some(command) => {
                command.apply(project);
                self.undo_stack.push(command);
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
#[path = "undo_tests.rs"]
mod tests;
