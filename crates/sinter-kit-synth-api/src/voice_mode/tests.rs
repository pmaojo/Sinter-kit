use super::*;

#[test]
fn mode_params_round_trip() {
    for m in [
        VoiceMode::Poly,
        VoiceMode::Mono,
        VoiceMode::Legato,
        VoiceMode::Unison,
    ] {
        assert_eq!(VoiceMode::from_param(m.to_param()), m);
    }
    assert_eq!(VoiceMode::from_param(99.0), VoiceMode::Unison);
    assert_eq!(VoiceMode::from_param(f32::NAN), VoiceMode::Poly);
    for m in [
        PortamentoMode::Off,
        PortamentoMode::Always,
        PortamentoMode::Legato,
    ] {
        assert_eq!(PortamentoMode::from_param(m.to_param()), m);
    }
}

#[test]
fn portamento_reaches_the_target_in_the_set_time() {
    let mut p = Portamento::new();
    p.mode = PortamentoMode::Always;
    p.time_s = 0.01;
    p.set_target(60.0, false, 48_000.0);
    assert_eq!(p.current(), 60.0, "la primera nota salta (ya estaba ahí)");
    p.set_target(72.0, false, 48_000.0);
    assert!(p.is_gliding());
    let mut prev = p.current();
    for _ in 0..480 {
        let v = p.advance();
        assert!(v >= prev, "monótono");
        prev = v;
    }
    assert_eq!(p.current(), 72.0);
    assert!(!p.is_gliding());
}

#[test]
fn legato_portamento_only_glides_when_a_note_is_held() {
    let mut p = Portamento::new();
    p.mode = PortamentoMode::Legato;
    p.time_s = 0.1;
    p.set_target(60.0, false, 48_000.0);
    p.set_target(67.0, false, 48_000.0);
    assert_eq!(p.current(), 67.0, "sin nota pulsada salta");
    p.set_target(55.0, true, 48_000.0);
    assert!(p.is_gliding());
    p.mode = PortamentoMode::Off;
    p.set_target(40.0, true, 48_000.0);
    assert_eq!(p.current(), 40.0);
}

#[test]
fn unison_is_symmetric_and_keeps_level() {
    let u = UnisonSpread {
        voices: 4,
        detune_cents: 30.0,
        spread: 1.0,
    };
    assert!((u.detune_cents_for(0) + 15.0).abs() < 1e-4);
    assert!((u.detune_cents_for(3) - 15.0).abs() < 1e-4);
    assert!((u.pan(0) + 1.0).abs() < 1e-6 && (u.pan(3) - 1.0).abs() < 1e-6);
    let power: f32 = (0..4)
        .map(|i| {
            let (l, r) = u.gains(i);
            l * l + r * r
        })
        .sum();
    assert!((power - 1.0).abs() < 1e-4, "potencia total {power}");
    let one = UnisonSpread::new();
    assert_eq!(one.freq_ratio(0), 1.0);
    assert_eq!(one.pan(0), 0.0);
    // Más voces que el máximo, o índices fuera de rango, no hacen panic.
    let wild = UnisonSpread {
        voices: 200,
        detune_cents: -5.0,
        spread: 9.0,
    };
    assert_eq!(wild.count(), MAX_UNISON_VOICES);
    assert!(wild.freq_ratio(999).is_finite());
}

#[test]
fn note_stack_returns_to_the_previous_note() {
    let mut s = NoteStack::new();
    assert!(!s.press(60));
    assert!(s.press(64), "64 se liga a 60");
    assert_eq!(s.top(), Some(64));
    assert_eq!(s.release(64), Some(60), "vuelve a 60");
    assert_eq!(s.release(60), None);
    assert!(s.is_empty());
    // Soltar una nota que no es la de arriba no cambia la sonante.
    s.press(60);
    s.press(64);
    assert_eq!(s.release(60), None);
    assert_eq!(s.top(), Some(64));
    // Desbordar la pila no hace panic.
    for n in 0..40 {
        s.press(n);
    }
    assert_eq!(s.top(), Some(39));
}

#[test]
fn legato_does_not_retrigger_linked_notes() {
    assert!(retriggers(VoiceMode::Mono, true));
    assert!(!retriggers(VoiceMode::Legato, true));
    assert!(retriggers(VoiceMode::Legato, false));
}
