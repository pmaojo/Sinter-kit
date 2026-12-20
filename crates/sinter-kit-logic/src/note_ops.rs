//! Operaciones de edición de notas como funciones puras sobre `Note`:
//! el menú de edición de un DAW (split/join/quantize/legato/tiempo/
//! transpose/fit-to-scale/chance/velocity) y la búsqueda de notas.
//! Sin estado ni UI: entra una lista y una selección, sale una lista
//! nueva ordenada por inicio. Selección vacía = todas las notas,
//! como en el menú de un DAW sin selección.

use crate::document::Note;
use crate::sequencer::Scale;

const EPS: f32 = 1e-4;

/// Índices efectivos: la selección válida, o todas si viene vacía.
fn effective(notes: &[Note], selection: &[usize]) -> Vec<usize> {
    if selection.is_empty() {
        return (0..notes.len()).collect();
    }
    let mut idx: Vec<usize> = selection
        .iter()
        .copied()
        .filter(|&i| i < notes.len())
        .collect();
    idx.sort_unstable();
    idx.dedup();
    idx
}

fn sorted(mut notes: Vec<Note>) -> Vec<Note> {
    notes.sort_by(|a, b| {
        a.start_beats
            .total_cmp(&b.start_beats)
            .then(a.midi.cmp(&b.midi))
    });
    notes
}

/// Aplica `f` solo a las notas seleccionadas.
fn map_selected(notes: &[Note], selection: &[usize], f: impl Fn(&mut Note)) -> Vec<Note> {
    let sel = effective(notes, selection);
    let mut out = notes.to_vec();
    for i in sel {
        f(&mut out[i]);
    }
    sorted(out)
}

/// Parte las notas seleccionadas que cruzan `at_beats` en dos.
#[must_use]
pub fn split_at(notes: &[Note], selection: &[usize], at_beats: f32) -> Vec<Note> {
    let sel = effective(notes, selection);
    let mut out = Vec::with_capacity(notes.len());
    for (i, note) in notes.iter().enumerate() {
        if sel.contains(&i)
            && note.start_beats < at_beats - EPS
            && at_beats < note.end_beats() - EPS
        {
            out.push(Note {
                len_beats: at_beats - note.start_beats,
                ..*note
            });
            out.push(Note {
                start_beats: at_beats,
                len_beats: note.end_beats() - at_beats,
                ..*note
            });
        } else {
            out.push(*note);
        }
    }
    sorted(out)
}

/// Parte las seleccionadas en trozos de `grid_beats` (chop).
#[must_use]
pub fn split_every(notes: &[Note], selection: &[usize], grid_beats: f32) -> Vec<Note> {
    if grid_beats <= EPS {
        return notes.to_vec();
    }
    let sel = effective(notes, selection);
    let mut out = Vec::new();
    for (i, note) in notes.iter().enumerate() {
        if !sel.contains(&i) {
            out.push(*note);
            continue;
        }
        let mut start = note.start_beats;
        while start < note.end_beats() - EPS {
            let len = grid_beats.min(note.end_beats() - start);
            out.push(Note {
                start_beats: start,
                len_beats: len,
                ..*note
            });
            start += len;
        }
    }
    sorted(out)
}

/// Une notas seleccionadas de igual altura que se tocan o solapan;
/// la velocidad/chance resultantes son las de la primera del grupo.
#[must_use]
pub fn join(notes: &[Note], selection: &[usize]) -> Vec<Note> {
    let sel = effective(notes, selection);
    let mut chosen: Vec<Note> = sel.iter().map(|&i| notes[i]).collect();
    chosen.sort_by(|a, b| {
        a.midi
            .cmp(&b.midi)
            .then(a.start_beats.total_cmp(&b.start_beats))
    });
    let mut merged: Vec<Note> = Vec::new();
    for note in chosen {
        match merged.last_mut() {
            Some(last) if last.midi == note.midi && note.start_beats <= last.end_beats() + EPS => {
                last.len_beats = last.end_beats().max(note.end_beats()) - last.start_beats;
            }
            _ => merged.push(note),
        }
    }
    let mut out: Vec<Note> = notes
        .iter()
        .enumerate()
        .filter(|(i, _)| !sel.contains(i))
        .map(|(_, n)| *n)
        .collect();
    out.extend(merged);
    sorted(out)
}

/// Cuantiza inicios a la rejilla con fuerza 0..=1 (1 = a la rejilla);
/// con `ends`, también los finales (longitud mínima de media rejilla).
#[must_use]
pub fn quantize(
    notes: &[Note],
    selection: &[usize],
    grid_beats: f32,
    strength: f32,
    ends: bool,
) -> Vec<Note> {
    if grid_beats <= EPS {
        return notes.to_vec();
    }
    let s = strength.clamp(0.0, 1.0);
    let snap = |beat: f32| beat + ((beat / grid_beats).round() * grid_beats - beat) * s;
    map_selected(notes, selection, |n| {
        let end = snap(n.end_beats());
        n.start_beats = snap(n.start_beats).max(0.0);
        if ends {
            n.len_beats = (end - n.start_beats).max(grid_beats * 0.5);
        }
    })
}

/// Legato: cada seleccionada se alarga hasta el inicio de la siguiente
/// nota (de la selección, cualquier altura) menos `gap_beats`.
#[must_use]
pub fn legato(notes: &[Note], selection: &[usize], gap_beats: f32) -> Vec<Note> {
    let sel = effective(notes, selection);
    let mut starts: Vec<f32> = sel.iter().map(|&i| notes[i].start_beats).collect();
    starts.sort_by(f32::total_cmp);
    map_selected(notes, selection, |n| {
        if let Some(next) = starts.iter().find(|&&s| s > n.start_beats + EPS) {
            n.len_beats = (next - gap_beats.max(0.0) - n.start_beats).max(EPS);
        }
    })
}

/// Desplaza en el tiempo (nudge); el grupo no baja del beat 0.
#[must_use]
pub fn shift_time(notes: &[Note], selection: &[usize], delta_beats: f32) -> Vec<Note> {
    let sel = effective(notes, selection);
    let min_start = sel
        .iter()
        .map(|&i| notes[i].start_beats)
        .fold(f32::MAX, f32::min);
    let delta = if min_start == f32::MAX {
        0.0
    } else {
        delta_beats.max(-min_start)
    };
    map_selected(notes, selection, |n| n.start_beats += delta)
}

/// Escala el tiempo (stretch) alrededor de `anchor_beats`: inicios y
/// longitudes se multiplican por `factor` (2 = doble de lento).
#[must_use]
pub fn stretch_time(
    notes: &[Note],
    selection: &[usize],
    factor: f32,
    anchor_beats: f32,
) -> Vec<Note> {
    let factor = factor.clamp(0.05, 16.0);
    map_selected(notes, selection, |n| {
        n.start_beats = (anchor_beats + (n.start_beats - anchor_beats) * factor).max(0.0);
        n.len_beats = (n.len_beats * factor).max(EPS);
    })
}

/// Transpone semitonos, acotado al rango MIDI.
#[must_use]
pub fn transpose(notes: &[Note], selection: &[usize], semitones: i32) -> Vec<Note> {
    map_selected(notes, selection, |n| {
        n.midi = (i32::from(n.midi) + semitones).clamp(0, 127) as u8;
    })
}

/// Transpone grados dentro de la escala (la nota primero se ajusta).
#[must_use]
pub fn transpose_in_scale(
    notes: &[Note],
    selection: &[usize],
    scale: Scale,
    steps: i32,
) -> Vec<Note> {
    map_selected(notes, selection, |n| {
        let mut midi = scale.quantize(n.midi);
        let dir = steps.signum();
        for _ in 0..steps.abs() {
            let mut next = i32::from(midi) + dir;
            while (0..=127).contains(&next) && !scale.contains(next as u8) {
                next += dir;
            }
            if !(0..=127).contains(&next) {
                break;
            }
            midi = next as u8;
        }
        n.midi = midi;
    })
}

/// Ajusta cada altura a la nota de escala más cercana.
#[must_use]
pub fn fit_to_scale(notes: &[Note], selection: &[usize], scale: Scale) -> Vec<Note> {
    map_selected(notes, selection, |n| n.midi = scale.quantize(n.midi))
}

/// Fija el chance (probabilidad de sonar) de la selección.
#[must_use]
pub fn set_chance(notes: &[Note], selection: &[usize], chance: f32) -> Vec<Note> {
    map_selected(notes, selection, |n| n.chance = chance.clamp(0.0, 1.0))
}

/// Fija la velocidad de la selección.
#[must_use]
pub fn set_velocity(notes: &[Note], selection: &[usize], velocity: f32) -> Vec<Note> {
    map_selected(notes, selection, |n| n.velocity = velocity.clamp(0.0, 1.0))
}

/// Escala velocidades por un factor (crescendo global si > 1).
#[must_use]
pub fn scale_velocity(notes: &[Note], selection: &[usize], factor: f32) -> Vec<Note> {
    map_selected(notes, selection, |n| {
        n.velocity = (n.velocity * factor).clamp(0.0, 1.0)
    })
}

/// Rampa de velocidad por orden de inicio: de `from` a `to`.
#[must_use]
pub fn velocity_ramp(notes: &[Note], selection: &[usize], from: f32, to: f32) -> Vec<Note> {
    let mut sel = effective(notes, selection);
    sel.sort_by(|&a, &b| notes[a].start_beats.total_cmp(&notes[b].start_beats));
    let mut out = notes.to_vec();
    let n = sel.len();
    for (rank, i) in sel.into_iter().enumerate() {
        let t = if n <= 1 {
            0.0
        } else {
            rank as f32 / (n - 1) as f32
        };
        out[i].velocity = (from + (to - from) * t).clamp(0.0, 1.0);
    }
    sorted(out)
}

/// Humaniza velocidad ±`amount` con semilla determinista (xorshift).
#[must_use]
pub fn humanize_velocity(notes: &[Note], selection: &[usize], amount: f32, seed: u32) -> Vec<Note> {
    let mut rng = seed.max(1);
    let mut roll = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng as f32 / u32::MAX as f32
    };
    let sel = effective(notes, selection);
    let mut out = notes.to_vec();
    for i in sel {
        let jitter = (roll() * 2.0 - 1.0) * amount.clamp(0.0, 1.0);
        out[i].velocity = (out[i].velocity + jitter).clamp(0.0, 1.0);
    }
    sorted(out)
}

#[cfg(test)]
#[path = "note_ops_tests.rs"]
mod tests;
