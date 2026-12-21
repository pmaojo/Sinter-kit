//! Pruebas de `StaticArena` y `SceneSequencer` (`no_std` + `no_alloc`).

use sinter_kit_module_sdk::{
    ArenaError, SceneDef, SceneSequencer, SceneStep, StaticArena, MAX_SCENE_CHANNELS,
};

#[test]
fn static_arena_places_aligned_values_and_resets() {
    let mut arena: StaticArena<64> = StaticArena::new();
    let a = arena.place(42u32).unwrap();
    let b = arena.place(3.5f64).unwrap();
    *a += 1;
    *b *= 2.0;
    assert_eq!(*a, 43);
    assert_eq!(*b, 7.0);
    assert!(arena.used_bytes() >= 12);

    // Pedir más de lo restante devuelve OutOfMemory.
    let err = arena.place([0u8; 64]).unwrap_err();
    assert!(matches!(err, ArenaError::OutOfMemory { .. }));

    arena.reset();
    assert_eq!(arena.used_bytes(), 0);
    assert_eq!(arena.remaining_bytes(), 64);
}

#[test]
fn scene_sequencer_switches_scene_on_loop_wrap_and_holds_sustain() {
    const S0: &[SceneStep] = &[
        SceneStep {
            channel: 0,
            step: 0,
            note: 36,
            velocity: 127,
        },
        SceneStep {
            channel: 2,
            step: 0,
            note: 60,
            velocity: 100,
        },
        SceneStep {
            channel: 0,
            step: 2,
            note: 38,
            velocity: 110,
        },
    ];
    const S1: &[SceneStep] = &[SceneStep {
        channel: 0,
        step: 0,
        note: 48,
        velocity: 120,
    }];
    const SCENES: &[SceneDef] = &[
        SceneDef {
            name: b"A",
            bpm: 120,
            length_steps: 4,
            steps: S0,
        },
        SceneDef {
            name: b"B",
            bpm: 120,
            length_steps: 4,
            steps: S1,
        },
    ];

    let mut seq = SceneSequencer::new(120);
    seq.sustain_mask = 1 << 2;
    seq.sustain_len = [4; MAX_SCENE_CHANNELS];
    seq.queue_scene(1);

    let mut events = Vec::new();
    // A 120 BPM y 48 kHz: 6000 muestras/paso -> 4 pasos = 24000 muestras.
    for _ in 0..200 {
        seq.advance_block(SCENES, 128, 48_000.0, |ch, n, _v, down| {
            events.push((ch, n, down));
        });
    }

    assert_eq!(seq.active_scene, 1);
    assert!(events.contains(&(0, 36, true)));
    assert!(events.contains(&(0, 38, true)));
    assert!(events.contains(&(2, 60, true)));
    assert!(events.contains(&(0, 48, true)));
}
