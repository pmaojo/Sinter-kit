//! Pruebas de integración para `harmony`, `midi_fx`, `sample_edit` y `sequencer_adv`.

use sinter_kit_logic::{
    apply_gain, diatonic_chord, fade_in, fade_out, nearest_zero_crossing, normalize, progression,
    remove_dc, reverse, slice_equal, trim, trim_silence, voice_lead, Chord, ChordFx, ChordQuality,
    ConditionalStep, Echo, FxNote, MidiFxChain, NoteRepeat, PolymeterSequencer, PolymeterTrack,
    SampleRegion, Scale, ScaleQuantize, Step, StepCondition, Transpose, VelocityDynamics,
};

#[test]
fn harmony_chords_progressions_and_voice_leading() {
    let cmaj = Chord::new(60, ChordQuality::Major);
    assert_eq!(cmaj.notes(), vec![60, 64, 67]);
    assert_eq!(cmaj.name(), "C");
    assert_eq!(cmaj.with_inversion(1).notes(), vec![64, 67, 72]);

    let c_scale = Scale::major(0);
    let vi = diatonic_chord(&c_scale, 60, 5, true).unwrap();
    assert_eq!(vi.quality, ChordQuality::Minor7);
    assert_eq!(vi.name(), "Am7");

    let prog = progression(&c_scale, 60, "I-V-vi-IV").unwrap();
    let names: Vec<String> = prog.iter().map(Chord::name).collect();
    assert_eq!(names, vec!["C", "G", "Am", "F"]);

    let led = voice_lead(&cmaj.notes(), prog[1]);
    assert_eq!(led.notes().len(), 3);
    // La inversión elegida debe estar más cerca de C que la fundamental G5.
    let dist = |c: Chord| -> u32 {
        c.notes()
            .iter()
            .zip(cmaj.notes())
            .map(|(a, b)| (i32::from(*a) - i32::from(b)).unsigned_abs())
            .sum()
    };
    assert!(dist(led) <= dist(prog[1]));
}

#[test]
fn midi_fx_chain_composes_all_stages() {
    let mut chain = MidiFxChain::new()
        .with(Transpose(1))
        .with(ScaleQuantize(Scale::major(0)))
        .with(ChordFx {
            intervals: vec![4, 7],
        })
        .with(VelocityDynamics {
            min: 0.2,
            max: 0.8,
            curve: 1.0,
            fixed: None,
        })
        .with(Echo {
            delay: 0.5,
            repeats: 1,
            feedback: 0.5,
        });

    assert_eq!(chain.len(), 5);
    let out = chain.process(vec![FxNote::new(0.0, 0.5, 60, 1.0)]);
    // 3 notas de acorde × (1 original + 1 eco) = 6 notas.
    assert_eq!(out.len(), 6);
    assert!((out[0].velocity - 0.8).abs() < 1e-4);
    assert!((out[3].beat - 0.5).abs() < 1e-6);
    assert!((out[3].velocity - 0.4).abs() < 1e-4);

    let mut rep = MidiFxChain::new().with(NoteRepeat {
        rate: 0.25,
        gate: 0.5,
    });
    let hits = rep.process(vec![FxNote::new(0.0, 1.0, 36, 0.9)]);
    assert_eq!(hits.len(), 4);
    assert!((hits[3].beat - 0.75).abs() < 1e-6);
}

#[test]
fn sample_edit_operations_preserve_invariants() {
    let raw = vec![0.0, 0.0, 0.2, 0.4, -0.2, 0.0];
    let trimmed = trim_silence(&raw, 0.01);
    assert_eq!(trimmed, vec![0.2, 0.4, -0.2]);

    let sub = trim(&raw, SampleRegion::new(2, 100));
    assert_eq!(sub.len(), 4);

    let mut buf = vec![0.5, 0.7, 0.9, 0.7];
    remove_dc(&mut buf);
    let mean: f32 = buf.iter().sum::<f32>() / buf.len() as f32;
    assert!(mean.abs() < 1e-5);

    let gain = normalize(&mut buf, 1.0);
    assert!(gain > 0.0);
    let peak = buf.iter().fold(0.0_f32, |a, &s| a.max(s.abs()));
    assert!((peak - 1.0).abs() < 1e-5);

    let mut ones = vec![1.0; 4];
    apply_gain(&mut ones, 0.5);
    fade_in(&mut ones, 2);
    fade_out(&mut ones, 2);
    assert_eq!(ones[0], 0.0);
    assert_eq!(ones[3], 0.0);

    let mut seq = vec![1.0, 2.0, 3.0];
    reverse(&mut seq);
    assert_eq!(seq, vec![3.0, 2.0, 1.0]);

    let wave = vec![-0.5, -0.2, 0.3, 0.8, 0.1];
    assert_eq!(nearest_zero_crossing(&wave, 3, 2), 2);

    let slices = slice_equal(100, 4);
    assert_eq!(slices.len(), 4);
    assert_eq!(slices[0], SampleRegion::new(0, 25));
    assert_eq!(slices[3], SampleRegion::new(75, 100));
}

#[test]
fn polymeter_sequencer_handles_lengths_and_conditions() {
    // Pista 0: 3 pasos; paso 0 siempre, paso 1 en vuelta 2 de cada 2, paso 2 solo en Fill.
    let t0 = PolymeterTrack::new(vec![
        ConditionalStep::from_step(Step::note(36)),
        ConditionalStep::from_step(Step::note(38))
            .with_condition(StepCondition::Every { hit: 2, cycle: 2 }),
        ConditionalStep::from_step(Step::note(42))
            .with_condition(StepCondition::Fill)
            .with_micro(0.1),
    ]);
    // Pista 1: 4 pasos (polimetría 3 contra 4).
    let t1 = PolymeterTrack::new(vec![
        ConditionalStep::from_step(Step::note(60)),
        ConditionalStep::from_step(Step::rest()),
        ConditionalStep::from_step(Step::note(64)).with_condition(StepCondition::NotFill),
        ConditionalStep::from_step(Step::note(67)).with_condition(StepCondition::Probability(1.0)),
    ]);

    let mut seq = PolymeterSequencer::new(vec![t0, t1], 42);
    let mut hits_t0 = Vec::new();
    for tick in 0..6 {
        seq.fill_active = tick == 5;
        let triggers = seq.tick();
        for tr in triggers {
            if tr.track_index == 0 {
                hits_t0.push((tick, tr.step_index, tr.step.note.unwrap()));
            }
        }
    }
    // Tick 0: paso 0 (vuelta 1) -> dispara.
    // Tick 1: paso 1 (vuelta 1, Every 2:2) -> NO dispara.
    // Tick 2: paso 2 (Fill=false) -> NO dispara.
    // Tick 3: paso 0 (vuelta 2) -> dispara.
    // Tick 4: paso 1 (vuelta 2, Every 2:2) -> dispara.
    // Tick 5: paso 2 (Fill=true) -> dispara.
    assert_eq!(
        hits_t0,
        vec![(0, 0, 36), (3, 0, 36), (4, 1, 38), (5, 2, 42)]
    );
    assert_eq!(seq.tracks[0].cycle(), 2);
    assert_eq!(seq.tracks[1].cursor(), 2);
}
