//! Huellas golden de los 12 instrumentos: si un refactor cambia el
//! timbre de uno, este falla y lo nombra. Regenerar solo con cambio
//! intencionado:
//! `UPDATE_GOLDEN=1 cargo test -p sinter-kit-dsp --test golden_instruments`

use sinter_kit_dsp::{create_instrument, instrument_registry, Surface};
use sinter_kit_synth_api::{assert_golden_cases, fingerprint};

const SR: f32 = 48_000.0;

#[test]
fn instruments_match_golden() {
    let cases: Vec<(String, u64)> = instrument_registry()
        .iter()
        .map(|def| {
            let mut inst = create_instrument(def.id, SR).unwrap();
            let notes = [45u8, 52, 57, 64];
            let mut samples = Vec::with_capacity(96_000);
            for (step, &note) in notes.iter().enumerate() {
                match def.surface {
                    Surface::Pads => {
                        inst.trigger_pad(step * 2 % 16, 0.95);
                        inst.trigger_pad((step * 2 + 3) % 16, 0.8);
                    }
                    Surface::Pad => inst.note_on(note, 0.9),
                    Surface::Keyboard => {
                        inst.note_on(note, 0.9);
                        inst.note_on(note + 12, 0.7);
                    }
                }
                for i in 0..12_000 {
                    if i == 9_000 {
                        inst.note_off(note);
                        inst.note_off(note + 12);
                    }
                    let (l, r) = inst.process();
                    samples.push(l);
                    samples.push(r);
                }
            }
            (def.id.to_string(), fingerprint(&samples))
        })
        .collect();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/instruments.txt");
    assert_golden_cases(&cases, path);
}
