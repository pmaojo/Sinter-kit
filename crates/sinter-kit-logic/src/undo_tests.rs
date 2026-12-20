use super::*;

fn project_with_note() -> (Project, u64, u64) {
    let mut p = Project::new("Demo");
    let track_id = p.add_track("Sinth");
    let clip_id = p.alloc_id();
    p.track_mut(track_id).unwrap().clips.push(Clip {
        id: clip_id,
        name: "Frase".into(),
        start_beats: 0.0,
        len_beats: 4.0,
        color: [255, 128, 0, 255],
        notes: vec![Note {
            start_beats: 0.0,
            len_beats: 1.0,
            midi: 60,
            velocity: 0.8,
            chance: 1.0,
        }],
        audio_ref: None,
    });
    (p, track_id, clip_id)
}

#[test]
fn undo_redo_round_trip() {
    let (mut p, track_id, clip_id) = project_with_note();
    let mut h = History::new();
    let note = Note {
        start_beats: 1.0,
        len_beats: 0.5,
        midi: 64,
        velocity: 0.7,
        chance: 1.0,
    };
    h.execute(
        &mut p,
        Command::AddNote {
            track_id,
            clip_id,
            note,
        },
    );
    assert_eq!(p.track(track_id).unwrap().clips[0].notes.len(), 2);
    assert!(h.undo(&mut p));
    assert_eq!(p.track(track_id).unwrap().clips[0].notes.len(), 1);
    assert!(h.redo(&mut p));
    assert_eq!(p.track(track_id).unwrap().clips[0].notes.len(), 2);
    assert!(h.undo(&mut p));
    h.execute(
        &mut p,
        Command::SetTempo {
            from: Tempo::new(120.0),
            to: Tempo::new(90.0),
        },
    );
    assert!(!h.can_redo(), "editar tras undo limpia redo");
}

#[test]
fn gesture_coalesces_into_one_undo() {
    let (mut p, track_id, clip_id) = project_with_note();
    let mut h = History::new();
    let from = p.track(track_id).unwrap().clips[0].notes[0];
    h.begin_gesture();
    for step in 1..=10 {
        let mut to = from;
        to.start_beats = step as f32 * 0.25;
        h.execute(
            &mut p,
            Command::MoveNote {
                track_id,
                clip_id,
                index: 0,
                from,
                to,
            },
        );
    }
    h.end_gesture();
    assert_eq!(h.undo_len(), 1, "diez pasos, una entrada");
    assert!(h.undo(&mut p));
    assert_eq!(
        p.track(track_id).unwrap().clips[0].notes[0].start_beats,
        0.0
    );
    assert!(h.redo(&mut p));
    assert_eq!(
        p.track(track_id).unwrap().clips[0].notes[0].start_beats,
        2.5
    );
}
