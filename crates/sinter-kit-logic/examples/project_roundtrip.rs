//! Ejemplo de la capa de lógica: crear proyecto, editar con undo,
//! transporte con loop, MIDI learn y guardar/cargar YAML.

use sinter_kit_logic::{
    load_yaml, save_yaml, AutomationLane, Clip, Command, History, LoopRegion, MidiLearn,
    MidiMessage, Note, Project, Tempo, Transport,
};

fn main() {
    let mut project = Project::new("Mi tema");
    project.tempo = Tempo::new(122.0);
    project.loop_region = LoopRegion::new(0.0, 8.0);
    let bass = project.add_track("Bajo");
    let clip_id = project.alloc_id();
    project
        .track_mut(bass)
        .expect("pista existe")
        .clips
        .push(Clip {
            id: clip_id,
            name: "Línea".into(),
            start_beats: 0.0,
            len_beats: 8.0,
            color: [60, 160, 220, 255],
            notes: Vec::new(),
            audio_ref: None,
        });
    let mut lane = AutomationLane::new("filter.cutoff");
    lane.set_point(0.0, 0.2);
    lane.set_point(8.0, 0.9);
    project
        .track_mut(bass)
        .expect("pista existe")
        .automation
        .push(lane);

    // Edición con undo: añadir notas y arrastrar una en un gesto.
    let mut history = History::new();
    for (i, midi) in [36_u8, 36, 39, 41].iter().enumerate() {
        history.execute(
            &mut project,
            Command::AddNote {
                track_id: bass,
                clip_id,
                note: Note {
                    start_beats: i as f32 * 2.0,
                    len_beats: 1.5,
                    midi: *midi,
                    velocity: 0.9,
                    chance: 1.0,
                },
            },
        );
    }
    let from = project.track(bass).expect("pista existe").clips[0].notes[3];
    history.begin_gesture();
    for step in 1..=8 {
        let mut to = from;
        to.start_beats = from.start_beats + step as f32 * 0.125;
        history.execute(
            &mut project,
            Command::MoveNote {
                track_id: bass,
                clip_id,
                index: 3,
                from,
                to,
            },
        );
    }
    history.end_gesture();
    println!(
        "entradas de undo tras gesto de 8 pasos: {}",
        history.undo_len()
    );
    history.undo(&mut project);
    println!(
        "nota tras undo del gesto: beat {}",
        project.track(bass).expect("pista existe").clips[0].notes[3].start_beats
    );
    history.redo(&mut project);

    // Transporte con loop y MIDI learn.
    let mut transport = Transport::new(project.tempo);
    transport.loop_region = project.loop_region;
    transport.play();
    let wraps = transport.advance(10.0);
    println!(
        "transporte: posición {:.2} beats, vueltas de loop {wraps}",
        transport.position_beats()
    );
    let mut learn = MidiLearn::new();
    learn.learn_next("filter.cutoff");
    let hit = learn.handle(MidiMessage::ControlChange {
        channel: 0,
        cc: 74,
        value: 96,
    });
    println!("midi learn: {hit:?}");

    // Persistencia YAML con esquema versionado.
    let yaml = save_yaml(&project).expect("serializar");
    let loaded = load_yaml(&yaml).expect("cargar");
    assert_eq!(loaded, project);
    println!("proyecto guardado y recargado: {} bytes YAML", yaml.len());
}
