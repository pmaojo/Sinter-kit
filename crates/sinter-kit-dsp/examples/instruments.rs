//! Instrumentos del registro: frase offline por instrumento con
//! pico/RMS (y un preset por instrumento). Sin tarjeta de sonido.
//! `cargo run -p sinter-kit-dsp --example instruments`

use sinter_kit_dsp::{create_instrument, instrument_registry, Instrument, Surface};

const SR: f32 = 48_000.0;

fn phrase(inst: &mut Instrument) -> (f32, f32) {
    let (mut peak, mut sum_sq) = (0.0f32, 0.0f64);
    let notes = [45u8, 52, 57, 64];
    for (step, &note) in notes.iter().enumerate() {
        match inst.def().surface {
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
            peak = peak.max(l.abs()).max(r.abs());
            sum_sq += f64::from(l * l + r * r) * 0.5;
        }
    }
    (peak, (sum_sq / 48_000.0).sqrt() as f32)
}

fn main() {
    println!("registro: {} instrumentos", instrument_registry().len());
    for def in instrument_registry() {
        let mut inst = create_instrument(def.id, SR).expect("registrado");
        let (peak, rms) = phrase(&mut inst);
        // Segundo preset como muestra de la librería propia.
        let preset = &def.presets[1.min(def.presets.len() - 1)];
        inst.apply_preset(1.min(def.presets.len() - 1));
        let (p_peak, p_rms) = phrase(&mut inst);
        println!(
            "{:<18} pico {peak:.3}  RMS {rms:.3}   preset {:<16} pico {p_peak:.3}  RMS {p_rms:.3}",
            def.id, preset.name
        );
    }
}
