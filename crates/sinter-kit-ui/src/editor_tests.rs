//! Tests de edición de los tres editores y del gesto en el controlador.

use crate::color::Color;
use crate::component::{Component, ComponentKind};
use crate::editors::EditorDoc;
use crate::interactive::PanelController;
use crate::panel::Panel;
use crate::piano_roll::PianoRollDoc;
use crate::theme::Theme;
use crate::timeline::{Clip, TimelineDoc, Track};
use crate::waveform::{synthetic_loop, WaveformDoc};

#[test]
fn piano_roll_add_move_resize_delete_with_snap() {
    let mut doc = PianoRollDoc::new(48, 72);
    let idx = doc.add_note(1.13, 60, 0.9, 0.8);
    assert_eq!(doc.notes[idx].start_beats, 1.25); // snap a semicorchea
    assert_eq!(doc.notes[idx].len_beats, 1.0);
    doc.move_note(idx, 2.1, 64);
    assert_eq!(doc.notes[idx].start_beats, 2.0);
    assert_eq!(doc.notes[idx].midi, 64);
    doc.resize_note(idx, 3.6);
    assert_eq!(doc.notes[idx].len_beats, 1.5);
    assert_eq!(doc.note_at(2.5, 64), Some(idx));
    assert_eq!(doc.notes_at_beat(2.5).len(), 1);
    assert!(doc.delete_note(idx));
    assert!(doc.notes.is_empty());
    assert_eq!(doc.selected, None);
}

#[test]
fn beat_view_zoom_keeps_anchor_and_scroll_clamps() {
    let mut doc = PianoRollDoc::default();
    let anchor_x = doc.view.beat_to_x(8.0);
    doc.view.zoom_at(8.0, 2.0);
    assert!((doc.view.beat_to_x(8.0) - anchor_x).abs() < 0.01);
    doc.view.scroll_by(-100.0);
    assert_eq!(doc.view.scroll_beats, 0.0);
}

#[test]
fn timeline_move_resize_loop_and_delete() {
    let mut doc = TimelineDoc::default();
    let mut track = Track::new("Drums", Color::rgb(238, 106, 32));
    track
        .clips
        .push(Clip::new(0.0, 4.0, "Intro", Color::rgb(238, 106, 32)));
    doc.tracks.push(track);
    doc.tracks
        .push(Track::new("Bass", Color::rgb(62, 143, 138)));
    doc.move_clip(0, 0, 4.4, 1); // snap a negra y cambio de pista
    assert_eq!(doc.tracks[1].clips[0].start_beats, 4.0);
    assert_eq!(doc.selected, Some((1, 0)));
    doc.resize_clip(1, 0, 9.6);
    assert_eq!(doc.tracks[1].clips[0].len_beats, 6.0);
    doc.set_loop(0.2, 8.1);
    assert_eq!(doc.loop_region, Some((0.0, 8.0)));
    assert_eq!(doc.len_beats(), 10.0);
    assert!(doc.delete_clip(1, 0));
    assert_eq!(doc.selected, None);
}

#[test]
fn waveform_peaks_selection_trim_markers() {
    let samples: Vec<f32> = (0..44_100)
        .map(|i| (i as f32 / 44_100.0 * std::f32::consts::TAU * 10.0).sin() * 0.5)
        .collect();
    let mut doc = WaveformDoc::new(samples, 44_100);
    let peaks = doc.peaks(0.0, 1.0, 100);
    assert_eq!(peaks.len(), 100);
    assert!(peaks.iter().all(|(lo, hi)| *lo >= -0.51 && *hi <= 0.51));
    assert!(peaks.iter().any(|(_, hi)| *hi > 0.45));
    doc.select(0.8, 0.2);
    assert_eq!(doc.selection, Some((0.2, 0.8)));
    doc.set_trim_start(0.1);
    doc.set_trim_end(0.05); // no cruza el inicio
    assert!(doc.trim.1 > doc.trim.0);
    doc.add_marker(0.5);
    doc.add_marker(0.502); // duplicado a <5 ms
    doc.add_marker(0.25);
    assert_eq!(doc.markers, vec![0.25, 0.5]);
    let loop_samples = synthetic_loop(2, 120.0, 44_100);
    assert_eq!(loop_samples.len(), 176_400);
    assert!(loop_samples.iter().any(|s| s.abs() > 0.5));
}

#[test]
fn controller_edits_piano_roll_by_pointer() {
    let mut panel = Panel::new("EDIT");
    let mut comp = Component::new("roll", ComponentKind::PianoRoll);
    comp.editor = Some(EditorDoc::PianoRoll(PianoRollDoc::new(48, 72)));
    panel.rows.push(vec![comp]);
    let mut ctl = PanelController::new(panel, Theme::classic_synth());
    let cell = ctl.panel.layout()[0];
    // Clic en zona vacía añade nota; arrastrar la redimensiona.
    let x = cell.x + 48.0 + 44.0; // beat 1
    let y = cell.y + 22.0 + 60.0;
    assert!(!ctl.pointer_down(x, y, 0).is_empty());
    ctl.pointer_move(x + 88.0, y, false);
    ctl.pointer_up();
    let comp = ctl.panel.get_mut("roll").unwrap();
    let Some(EditorDoc::PianoRoll(doc)) = &comp.editor else {
        panic!("editor piano roll");
    };
    assert_eq!(doc.notes.len(), 1);
    assert!(doc.notes[0].len_beats >= 2.0);
    // Clic secundario sobre la nota la borra.
    let note = doc.notes[0];
    let nx = cell.x + 48.0 + doc.view.beat_to_x(note.start_beats + 0.1);
    let rows = doc.high_midi - doc.low_midi + 1;
    let ny = crate::draw_piano_roll::piano_area(cell).y
        + f32::from(doc.high_midi - note.midi) * crate::draw_piano_roll::row_h(cell, rows)
        + 2.0;
    assert!(!ctl.pointer_down_secondary(nx, ny).is_empty());
    let comp = ctl.panel.get_mut("roll").unwrap();
    let Some(EditorDoc::PianoRoll(doc)) = &comp.editor else {
        panic!("editor piano roll");
    };
    assert!(doc.notes.is_empty());
}

#[test]
fn yaml_declares_editor_documents() {
    let yaml = "schema: 1\ntitle: EDIT\ntheme: classic_synth\nrows:\n  - - id: roll\n      kind: piano_roll\n      label: KEYS\n      low_midi: 48\n      high_midi: 72\n      playhead: 4.0\n      notes:\n        - {start: 0.0, len: 4.0, midi: 57, velocity: 0.7}\n        - {start: 0.0, len: 4.0, midi: 60, velocity: 0.6}\n  - - id: arr\n      kind: timeline\n      label: ARRANGER\n      loop_region: [0.0, 8.0]\n      tracks:\n        - name: Drums\n          color: \"#ee6a20\"\n          clips:\n            - {start: 0.0, len: 8.0, name: Groove}\n  - - id: wave\n      kind: waveform\n      label: LOOP\n      wave: {bars: 2, bpm: 120.0, markers: [0.5, 1.0], selection: [0.25, 1.25]}\n";
    let (panel, _theme) = crate::yaml::load_panel(yaml, None).unwrap();
    let roll = &panel.rows[0][0];
    let Some(EditorDoc::PianoRoll(doc)) = &roll.editor else {
        panic!("piano roll yaml");
    };
    assert_eq!(doc.notes.len(), 2);
    let arr = &panel.rows[1][0];
    let Some(EditorDoc::Timeline(doc)) = &arr.editor else {
        panic!("timeline yaml");
    };
    assert_eq!(doc.loop_region, Some((0.0, 8.0)));
    let wave = &panel.rows[2][0];
    let Some(EditorDoc::Waveform(doc)) = &wave.editor else {
        panic!("waveform yaml");
    };
    assert_eq!(doc.markers.len(), 2);
    assert!(doc.selection.is_some());
    assert!(doc.len_secs() > 3.9);
    // Ambos temas dibujan los tres editores sin panicar.
    for theme in [Theme::classic_synth(), Theme::modern_flat()] {
        let dl = crate::draw_panel(&panel, &theme);
        assert!(dl.shapes.len() > 3); // fondo + una capa por editor
    }
}
