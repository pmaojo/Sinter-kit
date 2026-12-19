use crate::component::{Component, ComponentKind};
use crate::draw_curves::{curve_area, db_to_y, env_to_px, freq_to_x};
use crate::editors::EditorDoc;
use crate::interactive::PanelController;
use crate::panel::Panel;
use crate::theme::Theme;

#[test]
fn strip_envelope_eq_gesture_and_yaml() {
    // YAML declara los tres documentos al mismo modelo.
    let yaml = "schema: 1\ntitle: M\ntheme: classic_synth\nrows:\n  - - id: ch\n      kind: mixer_strip\n      label: CH\n      channel: {fader: 0.8, mute: true}\n    - id: env\n      kind: envelope\n      envelope: {attack: 0.1, sustain: 0.5}\n    - id: eq\n      kind: eq_curve\n      bands: [{kind: peak, freq: 1000, gain: 4, q: 1}]\n";
    let (panel, theme) = crate::yaml::load_panel(yaml, None).unwrap();
    assert!(matches!(panel.rows[0][0].editor, Some(EditorDoc::Mixer(_))));
    assert!(matches!(
        panel.rows[0][1].editor,
        Some(EditorDoc::Envelope(_))
    ));
    assert!(matches!(panel.rows[0][2].editor, Some(EditorDoc::Eq(_))));

    // Gesto: mute bascula, fader absoluto, nodo ADSR y nodo EQ se mueven.
    let mut p = Panel::new("T");
    p.rows.push(vec![
        Component::new("ch", ComponentKind::MixerStrip),
        Component::new("env", ComponentKind::Envelope),
        Component::new("eq", ComponentKind::EqCurve),
    ]);
    let mut c = PanelController::new(p, Theme::classic_synth());
    let rects = c.panel.layout();
    let (strip, env_cell, eq_cell) = (rects[0], rects[1], rects[2]);
    // Mute en su zona.
    let _ = c.pointer_down(strip.x + 30.0, strip.y + 286.0, 0);
    let _ = c.pointer_up();
    // Fader: clic cerca del fondo y arrastre arriba.
    let _ = c.pointer_down(strip.x + 44.0, strip.y + 530.0, 100);
    let _ = c.pointer_move(strip.x + 44.0, strip.y + 340.0, false);
    let _ = c.pointer_up();
    // Nodo de ataque de la envolvente.
    let (doc_attack, total) = match &c.panel.rows[0][1].editor {
        Some(EditorDoc::Envelope(d)) => (d.attack, d.total_secs()),
        _ => unreachable!(),
    };
    let area = curve_area(env_cell);
    let doc = crate::envelope::EnvelopeDoc::default();
    let node = env_to_px(area, &doc, doc_attack, 1.0);
    let _ = total;
    let _ = c.pointer_down(node.x, node.y, 200);
    let _ = c.pointer_move(node.x + 60.0, node.y + 30.0, false);
    let _ = c.pointer_up();
    // Nodo peak del EQ (banda 2 por defecto) y rueda de Q.
    let eq_doc = crate::eq::EqDoc::default();
    let area = curve_area(eq_cell);
    let band = eq_doc.bands[2];
    let px = freq_to_x(area, band.freq);
    let py = db_to_y(area, &eq_doc, band.gain_db);
    let _ = c.pointer_down(px, py, 300);
    let _ = c.pointer_move(px + 50.0, py - 40.0, false);
    let _ = c.pointer_up();
    let _ = c.wheel(px + 50.0, py - 40.0, 1.0, false);

    match &c.panel.rows[0][0].editor {
        Some(EditorDoc::Mixer(ch)) => {
            assert!(ch.mute);
            assert!(ch.fader > 0.85, "fader {}", ch.fader);
        }
        _ => unreachable!(),
    }
    match &c.panel.rows[0][1].editor {
        Some(EditorDoc::Envelope(d)) => assert!(d.attack > doc_attack),
        _ => unreachable!(),
    }
    match &c.panel.rows[0][2].editor {
        Some(EditorDoc::Eq(d)) => {
            assert!(d.bands[2].freq > band.freq);
            assert!(d.bands[2].gain_db > band.gain_db);
            assert!(d.bands[2].q > band.q);
        }
        _ => unreachable!(),
    }
    let _ = theme;
}
