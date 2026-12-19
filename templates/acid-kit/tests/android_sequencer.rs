//! Reproduce el camino Android completo sin móvil: toque en PLAY
//! sobre el panel real → runtime → bloques de audio. Sin play,
//! silencio; con play, la línea acid suena.

use acid_kit::Instrument;
use sinter_kit_host::android::{AndroidRuntime, TouchAction};

fn rms(blocks: &[f32]) -> f32 {
    (blocks.iter().map(|s| s * s).sum::<f32>() / blocks.len() as f32).sqrt()
}

#[test]
fn play_button_starts_sequencer_on_android_runtime() {
    let runtime =
        AndroidRuntime::<Instrument>::new(acid_kit::PANEL_YAML, acid_kit::THEME_YAML, 48_000.0)
            .expect("runtime");

    // Sin play: silencio.
    let mut out = vec![0.0f32; 256 * 2];
    let mut silent = Vec::new();
    for _ in 0..50 {
        runtime.render(&mut out);
        silent.extend_from_slice(&out);
    }
    assert!(rms(&silent) < 1e-4, "sin play RMS {}", rms(&silent));

    // Toque en el centro del botón PLAY del panel real.
    let (panel, _theme) = acid_kit::load_panel_app().expect("panel");
    let rects = panel.layout();
    let play = panel
        .rows
        .iter()
        .flatten()
        .zip(rects.iter())
        .find(|(c, _)| c.id == "play")
        .map(|(_, r)| *r)
        .expect("play en el panel");
    runtime.pointer(
        TouchAction::Down,
        play.x + play.w / 2.0,
        play.y + play.h / 2.0,
        1_000,
    );
    runtime.pointer(
        TouchAction::Up,
        play.x + play.w / 2.0,
        play.y + play.h / 2.0,
        1_100,
    );

    // ~2 segundos de bloques como el hilo AudioTrack (256 frames).
    let mut sounding = Vec::new();
    for _ in 0..375 {
        runtime.render(&mut out);
        sounding.extend_from_slice(&out);
    }
    // Playhead: la display list cambia al avanzar los pasos.
    let mut frames = Vec::new();
    for _ in 0..40 {
        for _ in 0..24 {
            runtime.render(&mut out);
        }
        if let Some(bytes) = runtime.display(0.016) {
            frames.push(bytes);
        }
    }
    let distinct = frames.windows(2).filter(|w| w[0] != w[1]).count();
    assert!(distinct > 5, "frames de playhead distintos: {distinct}");
    let peak = sounding.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak > 0.05, "con play pico {peak}");
    assert!(rms(&sounding) > 0.01, "con play RMS {}", rms(&sounding));
}

#[test]
fn piano_tap_then_play_still_sequences() {
    // Camino real: tocar el piano de edición y luego PLAY.
    let mut kit = Instrument::default();
    use acid_kit::export::idx;
    use sinter_kit_host::ExportableInstrument;
    kit.set_param(idx::PIANO, 0.5);
    kit.set_param(idx::PLAY, 1.0);
    let silence = vec![0.0f32; 512];
    let (mut l, mut r) = (vec![0.0f32; 512], vec![0.0f32; 512]);
    // Tras la preescucha la nota manual se libera y el patrón
    // vuelve a disparar pasos (antes quedaba clavada para siempre).
    for _ in 0..200 {
        kit.process(&silence, &silence, &mut l, &mut r, &[], 48_000.0);
    }
    assert!(!kit.engine().manual_active(), "nota manual clavada");
    let step_a = kit.engine().current_step();
    let mut heard = 0.0f32;
    for _ in 0..100 {
        kit.process(&silence, &silence, &mut l, &mut r, &[], 48_000.0);
        heard = heard.max(rms(&l));
    }
    assert_ne!(kit.engine().current_step(), step_a, "el paso no avanza");
    assert!(heard > 0.02, "el patrón no suena tras el piano: {heard}");
}
