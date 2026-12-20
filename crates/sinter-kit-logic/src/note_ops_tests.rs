use super::*;
use crate::note_edit::{find_notes, NoteEditOp, NoteQuery};
use crate::scales::ScaleKind;

fn n(start: f32, len: f32, midi: u8) -> Note {
    Note::new(start, len, midi, 0.8)
}

#[test]
fn split_and_join_round_trip() {
    let notes = vec![n(0.0, 2.0, 60), n(0.0, 1.0, 64)];
    let split = split_at(&notes, &[0], 0.5);
    assert_eq!(split.len(), 3);
    assert_eq!(split[0].len_beats, 0.5);
    let joined = join(&split, &[]);
    assert_eq!(joined.len(), 2);
    assert_eq!(joined.iter().find(|x| x.midi == 60).unwrap().len_beats, 2.0);
    let chopped = split_every(&notes, &[0], 0.5);
    assert_eq!(chopped.iter().filter(|x| x.midi == 60).count(), 4);
    // Sin selección = todas; split fuera de rango no toca nada.
    assert_eq!(split_at(&notes, &[], 99.0).len(), 2);
}

#[test]
fn quantize_legato_and_time() {
    let notes = vec![n(0.1, 0.4, 60), n(1.1, 0.4, 62), n(2.0, 0.4, 64)];
    let q = quantize(&notes, &[], 0.5, 1.0, false);
    assert_eq!(q[0].start_beats, 0.0);
    assert_eq!(q[1].start_beats, 1.0);
    let half = quantize(&notes, &[0], 0.5, 0.5, false);
    assert!((half[0].start_beats - 0.05).abs() < 1e-6);
    let leg = legato(&notes, &[], 0.05);
    assert!((leg[0].end_beats() - 1.05).abs() < 1e-6);
    assert_eq!(leg[2].len_beats, 0.4, "la última no se alarga");
    let shifted = shift_time(&notes, &[], -1.0);
    assert_eq!(shifted[0].start_beats, 0.0, "el grupo no baja de 0");
    let stretched = stretch_time(&notes, &[], 2.0, 0.0);
    assert!((stretched[1].start_beats - 2.2).abs() < 1e-6);
    assert!((stretched[1].len_beats - 0.8).abs() < 1e-6);
}

#[test]
fn transpose_fit_chance_velocity() {
    let notes = vec![n(0.0, 1.0, 61), n(1.0, 1.0, 126)];
    assert_eq!(transpose(&notes, &[0], 12)[0].midi, 73);
    assert_eq!(transpose(&notes, &[], 12)[1].midi, 127, "acotado");
    let scale = ScaleKind::Major.scale(0);
    assert_eq!(fit_to_scale(&notes, &[0], scale)[0].midi, 60);
    assert_eq!(transpose_in_scale(&notes, &[0], scale, 1)[0].midi, 62);
    let chanced = set_chance(&notes, &[0], 0.5);
    assert_eq!(chanced[0].chance, 0.5);
    assert_eq!(chanced[1].chance, 1.0);
    let ramp = velocity_ramp(&notes, &[], 0.2, 1.0);
    assert_eq!(ramp[0].velocity, 0.2);
    assert_eq!(ramp[1].velocity, 1.0);
    let human = humanize_velocity(&notes, &[], 0.1, 42);
    assert_eq!(human, humanize_velocity(&notes, &[], 0.1, 42));
    assert!(human.iter().all(|x| (0.7..=0.9).contains(&x.velocity)));
}

#[test]
fn find_and_menu_ops() {
    let mut notes = vec![n(0.0, 1.0, 60), n(1.0, 1.0, 61), n(2.0, 1.0, 60)];
    notes[1].chance = 0.5;
    notes[2].velocity = 0.3;
    let same = find_notes(
        &notes,
        &NoteQuery {
            midi: Some(60),
            ..Default::default()
        },
    );
    assert_eq!(same, vec![0, 2]);
    let out = find_notes(
        &notes,
        &NoteQuery {
            out_of_scale: Some(ScaleKind::Major.scale(0)),
            ..Default::default()
        },
    );
    assert_eq!(out, vec![1]);
    let soft = find_notes(
        &notes,
        &NoteQuery {
            velocity_range: Some((0.0, 0.5)),
            chance_below: Some(1.0),
            ..Default::default()
        },
    );
    assert!(soft.is_empty(), "filtros combinados con AND");
    let op = NoteEditOp::Transpose(7);
    assert_eq!(op.label(), "Transpose +7 st");
    assert_eq!(op.apply(&notes, &[0])[0].midi, 67);
}
