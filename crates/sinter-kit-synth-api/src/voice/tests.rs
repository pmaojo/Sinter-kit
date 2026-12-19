use super::*;

#[test]
fn voice_lifecycle() {
    let mut voice = Voice::new();
    assert!(voice.is_idle());
    assert!(!voice.is_sounding());

    voice.trigger(60, 0.8, 0, 1);
    assert_eq!(voice.state, VoiceState::Active);
    assert!(voice.is_sounding());

    voice.release();
    assert_eq!(voice.state, VoiceState::Releasing);
    assert!(voice.is_sounding());

    voice.kill();
    assert!(voice.is_idle());
}

#[test]
fn voice_choke_exponential_decay() {
    let mut voice = Voice::new();
    voice.trigger(36, 1.0, 1, 1);
    voice.choke(10); // Fade de 10 muestras

    let mut prev_gain = 1.0_f32;
    for _ in 0..9 {
        let gain = voice.process_choke_fade();
        assert!(gain < prev_gain, "Ganancia debe decrecer monótonamente");
        assert!(gain > 0.0);
        prev_gain = gain;
    }

    // Muestra 10 debe llegar al final de la rampa y matar la voz
    let final_gain = voice.process_choke_fade();
    assert_eq!(final_gain, 0.0);
    assert!(voice.is_idle());
}

#[test]
fn voice_manager_allocation() {
    let mut mgr = VoiceManager::new(4);
    assert_eq!(mgr.active_count(), 0);

    let idx = mgr.allocate(60, 0.8, 0);
    assert!(idx.is_some());
    assert_eq!(mgr.active_count(), 1);
}

#[test]
fn choke_group_silences_same_group() {
    let mut mgr = VoiceManager::new(4);

    let idx1 = mgr.allocate(36, 1.0, 1).unwrap();
    assert_eq!(mgr.voices()[idx1].state, VoiceState::Active);

    let _idx2 = mgr.allocate(38, 0.9, 1).unwrap();
    assert!(matches!(
        mgr.voices()[idx1].state,
        VoiceState::Choked { .. }
    ));
}

#[test]
fn different_choke_groups_coexist() {
    let mut mgr = VoiceManager::new(4);

    let idx1 = mgr.allocate(36, 1.0, 1).unwrap();
    let idx2 = mgr.allocate(38, 0.9, 2).unwrap();

    assert_eq!(mgr.voices()[idx1].state, VoiceState::Active);
    assert_eq!(mgr.voices()[idx2].state, VoiceState::Active);
}

#[test]
fn stale_note_off_does_not_cut_retriggered_note() {
    let mut mgr = VoiceManager::new(4);
    let first = mgr.allocate(60, 0.8, 0).unwrap();
    let second = mgr.allocate(60, 0.9, 0).unwrap();
    mgr.release_note(60);
    assert_eq!(mgr.voices()[first].state, VoiceState::Releasing);
    assert_eq!(mgr.voices()[second].state, VoiceState::Active);
    mgr.release_note(60);
    assert_eq!(mgr.voices()[second].state, VoiceState::Releasing);
}

#[test]
fn generation_release_only_touches_that_trigger() {
    let mut mgr = VoiceManager::new(4);
    let first = mgr.allocate(60, 0.8, 0).unwrap();
    let serial = mgr.voices()[first].start_serial;
    let second = mgr.allocate(60, 0.9, 0).unwrap();
    mgr.release_note_generation(60, serial);
    assert_eq!(mgr.voices()[first].state, VoiceState::Releasing);
    assert_eq!(mgr.voices()[second].state, VoiceState::Active);
}

#[test]
fn oldest_voice_stealing_ordering() {
    let mut mgr = VoiceManager::new(3);

    let idx0 = mgr.allocate(60, 1.0, 0).unwrap(); // Serial 1 (oldest)
    let _idx1 = mgr.allocate(62, 1.0, 0).unwrap(); // Serial 2
    let idx2 = mgr.allocate(64, 1.0, 0).unwrap(); // Serial 3 (newest)
    assert_eq!(mgr.active_count(), 3);

    // Al asignar una 4ª voz, debe robar la voz más antigua (idx0 con serial 1)
    let stolen = mgr.allocate(65, 1.0, 0).unwrap();
    assert_eq!(stolen, idx0, "Debe robar la voz más antigua (idx0)");

    // Ahora idx1 (serial 2) es la más antigua. Ponemos idx2 en releasing:
    mgr.voices_mut()[idx2].release();

    // Debe preferir robar la voz en releasing (idx2) antes que la active (idx1):
    let stolen_rel = mgr.allocate(67, 1.0, 0).unwrap();
    assert_eq!(stolen_rel, idx2, "Debe priorizar robar voces en Releasing");
}

#[test]
fn release_note_and_release_all() {
    let mut mgr = VoiceManager::new(4);
    mgr.allocate(60, 1.0, 0);
    mgr.allocate(62, 1.0, 0);

    mgr.release_note(60);
    let voice_60 = mgr.voices().iter().find(|v| v.note == 60).unwrap();
    assert_eq!(voice_60.state, VoiceState::Releasing);

    mgr.release_all();
    let voice_62 = mgr.voices().iter().find(|v| v.note == 62).unwrap();
    assert_eq!(voice_62.state, VoiceState::Releasing);
}

#[test]
fn degenerate_zero_polyphony_clamps_to_one() {
    let mut mgr = VoiceManager::new(0);
    assert_eq!(mgr.max_polyphony(), 1);
    let v = mgr.allocate(60, 0.8, 0);
    assert!(v.is_some());
}

#[test]
fn velocity_sanitization() {
    let mut voice = Voice::new();
    voice.trigger(60, 2.5, 0, 1);
    assert_eq!(voice.velocity, 1.0);

    voice.trigger(60, -0.5, 0, 2);
    assert_eq!(voice.velocity, 0.0);

    voice.trigger(60, f32::NAN, 0, 3);
    assert_eq!(voice.velocity, 0.0);
}

#[test]
fn kill_all_resets_everything() {
    // `kill_all` es la ruta de parada de emergencia (panic stop): debe dejar
    // el pool completamente inactivo sin importar el estado previo de cada voz.
    let mut mgr = VoiceManager::new(4);
    mgr.allocate(60, 1.0, 0);
    mgr.allocate(62, 1.0, 1);
    mgr.allocate(64, 1.0, 1); // deja la anterior en estado Choked
    mgr.release_note(60); // y esta en estado Releasing
    assert!(mgr.active_count() > 0);

    mgr.kill_all();

    assert_eq!(mgr.active_count(), 0);
    assert!(mgr.voices().iter().all(Voice::is_idle));
    assert!(mgr.voices().iter().all(|v| v.fade_gain == 1.0));
}
