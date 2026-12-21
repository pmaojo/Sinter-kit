//! Pruebas de integración para `automation`, `arrange` y `session`.

use sinter_kit_logic::{
    warp_beat_to_sample, AutomationLane, AutomationMode, AutomationPlayer, Clip,
    CompiledArrangement, LaunchQuantize, Note, Project, SessionEvent, SessionGrid, SlotState,
    WarpMarker,
};

#[test]
fn automation_modes_respect_gestures_and_latch() {
    let mut project = Project::new("Auto");
    let t1 = project.add_track("Lead");
    let mut lane = AutomationLane::new("cutoff");
    lane.set_point(0.0, 0.2);
    lane.set_point(4.0, 0.8);
    project.track_mut(t1).unwrap().automation.push(lane);

    let mut player = AutomationPlayer::new();
    // Read interpola y no graba.
    assert!(!player.record_point(&mut project, t1, "cutoff", 2.0, 0.9));
    let vals = player.evaluate(&project, 2.0);
    assert_eq!(vals.len(), 1);
    assert!((vals[0].value - 0.5).abs() < 1e-4);

    // Touch solo graba durante el gesto y mientras se toca no emite lectura.
    player.set_mode(t1, "cutoff", AutomationMode::Touch);
    assert!(!player.record_point(&mut project, t1, "cutoff", 1.0, 0.95));
    player.begin_touch(t1, "cutoff");
    assert!(player.evaluate(&project, 1.0).is_empty());
    assert!(player.record_point(&mut project, t1, "cutoff", 1.0, 0.95));
    player.end_touch(t1, "cutoff");
    let after = player.evaluate(&project, 1.0);
    assert!((after[0].value - 0.95).abs() < 1e-4);

    // Latch mantiene el último valor tocado hasta on_transport_stop.
    player.set_mode(t1, "cutoff", AutomationMode::Latch);
    player.begin_touch(t1, "cutoff");
    assert!(player.record_point(&mut project, t1, "cutoff", 2.0, 0.33));
    player.end_touch(t1, "cutoff");
    assert!(player.record_point(&mut project, t1, "cutoff", 3.0, 0.99));
    let latched = player.evaluate(&project, 3.0);
    assert!((latched[0].value - 0.33).abs() < 1e-4);
    player.on_transport_stop();

    // Write graba sin gesto; Off no evalúa ni graba.
    player.set_mode(t1, "resonance", AutomationMode::Write);
    assert!(player.record_point(&mut project, t1, "resonance", 0.5, 0.7));
    player.set_mode(t1, "resonance", AutomationMode::Off);
    assert!(!player.record_point(&mut project, t1, "resonance", 1.0, 0.1));
    assert!(player
        .evaluate(&project, 0.5)
        .iter()
        .all(|v| v.param != "resonance"));
}

#[test]
fn arrange_compiles_audible_tracks_truncates_and_orders() {
    let mut project = Project::new("Arr");
    let t1 = project.add_track("Bass");
    let t2 = project.add_track("Pad");

    let c1 = Clip {
        id: 1,
        name: "A".into(),
        start_beats: 4.0,
        len_beats: 2.0,
        color: [0, 0, 0, 255],
        notes: vec![Note::new(0.0, 1.0, 48, 0.9), Note::new(1.0, 3.0, 50, 0.8)],
        audio_ref: None,
    };
    project.track_mut(t1).unwrap().clips.push(c1);

    let c2 = Clip {
        id: 2,
        name: "B".into(),
        start_beats: 0.0,
        len_beats: 4.0,
        color: [0, 0, 0, 255],
        notes: vec![Note::new(0.0, 1.0, 60, 0.7)],
        audio_ref: None,
    };
    project.track_mut(t2).unwrap().clips.push(c2);
    project.track_mut(t2).unwrap().muted = true;

    let arr = CompiledArrangement::compile(&project);
    assert_eq!(arr.len(), 4);

    // En beat 5.0: NoteOff de nota 48 antes que NoteOn de nota 50.
    let mid = arr.events_in_range(5.0, 5.5);
    assert_eq!(mid.len(), 2);
    assert!(!mid[0].is_note_on && mid[0].note == 48);
    assert!(mid[1].is_note_on && mid[1].note == 50);

    // NoteOff truncado en el borde del clip (6.0).
    let tail = arr.events_in_range(6.0, 6.1);
    assert_eq!(tail.len(), 1);
    assert!(!tail[0].is_note_on && tail[0].note == 50);

    // Solo en t2 silencia t1.
    project.track_mut(t2).unwrap().muted = false;
    project.track_mut(t2).unwrap().solo = true;
    let solo_arr = CompiledArrangement::compile(&project);
    assert_eq!(solo_arr.len(), 2);
    assert_eq!(solo_arr.events_in_range(0.0, 0.5)[0].track_id, t2);
}

#[test]
fn warp_beat_to_sample_interpolates_and_falls_back() {
    let s = warp_beat_to_sample(&[], 2.0, 120.0, 48_000.0);
    assert!((s - 48_000.0).abs() < 1e-3);

    let markers = [
        WarpMarker {
            beat: 0.0,
            sample: 0.0,
        },
        WarpMarker {
            beat: 2.0,
            sample: 40_000.0,
        },
        WarpMarker {
            beat: 4.0,
            sample: 100_000.0,
        },
    ];
    assert!((warp_beat_to_sample(&markers, 1.0, 120.0, 48_000.0) - 20_000.0).abs() < 1e-3);
    assert!((warp_beat_to_sample(&markers, 3.0, 120.0, 48_000.0) - 70_000.0).abs() < 1e-3);
    assert!((warp_beat_to_sample(&markers, 5.0, 120.0, 48_000.0) - 130_000.0).abs() < 1e-3);
}

#[test]
fn session_grid_quantized_launch_scene_and_stop() {
    let mut grid = SessionGrid::new(2, 2);
    grid.quantize = LaunchQuantize::Bar;
    grid.set_clip(0, 0, true);
    grid.set_clip(1, 0, true);
    grid.set_clip(0, 1, true);

    assert!(grid.launch_scene(0).is_empty());
    assert_eq!(grid.state(0, 0), SlotState::Queued);
    assert_eq!(grid.state(1, 0), SlotState::Queued);

    // Dentro del mismo compás no se dispara.
    assert!(grid.advance(0.5, 3.9, 4.0).is_empty());

    // Al cruzar beat 4.0 arrancan ambos clips de la escena 0.
    let evs = grid.advance(3.9, 4.1, 4.0);
    assert_eq!(
        evs,
        vec![
            SessionEvent::ClipStarted { track: 0, scene: 0 },
            SessionEvent::ClipStarted { track: 1, scene: 0 },
        ]
    );
    assert_eq!(grid.state(0, 0), SlotState::Playing);

    // Parar pista 1 y lanzar escena 1 en pista 0 al siguiente compás.
    assert!(grid.stop_track(1).is_empty());
    assert_eq!(grid.state(1, 0), SlotState::Stopping);
    assert!(grid.launch_clip(0, 1).is_empty());

    let evs2 = grid.advance(7.5, 8.0, 4.0);
    assert_eq!(
        evs2,
        vec![
            SessionEvent::ClipStarted { track: 0, scene: 1 },
            SessionEvent::TrackStopped { track: 1 },
        ]
    );
    assert_eq!(grid.state(0, 0), SlotState::Stopped);
    assert_eq!(grid.state(0, 1), SlotState::Playing);
    assert_eq!(grid.state(1, 0), SlotState::Stopped);

    // Modo inmediato dispara al instante.
    grid.quantize = LaunchQuantize::Immediate;
    let imm = grid.stop_track(0);
    assert_eq!(imm, vec![SessionEvent::TrackStopped { track: 0 }]);
}
