//! Renders de referencia ("golden"): huella estable de lo que suena un
//! motor o bloque para un guion fijo de notas y controladores.
//!
//! Sirven para refactorizar DSP con la garantía de que no cambia ni una
//! muestra: la huella antes y después tiene que ser la misma.
//! `UPDATE_GOLDEN=1` reescribe el fichero de referencia; sin él, cualquier
//! diferencia hace fallar la prueba y nombra los casos que cambiaron.
//! Regenerar solo cuando el cambio de timbre es intencionado, y revisar el
//! diff de huellas como se revisa un cambio de sonido.
//!
//! Portado de `rackai-synth-api` adaptado al contrato segregado del kit:
//! el guion usa [`EngineEvent`] genérico y los casos de parche/preset piden
//! las capacidades [`Parameterized`]/[`PresetBank`] solo a quien las tiene.

use crate::event::{EngineEvent, EngineEventKind, EngineId};
use crate::{PresetBank, SynthEngine};

const SR: f32 = 48_000.0;
const BLOCK: usize = 128;
const BLOCKS: usize = 200;

/// Huella FNV-1a de un buffer de muestras (bits exactos, orden incluido).
#[must_use]
pub fn fingerprint(samples: &[f32]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for sample in samples {
        for byte in sample.to_bits().to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}

/// Notas y controladores del guion, por bloque.
fn script(block: usize) -> (Vec<EngineEvent>, Vec<(bool, u8, f32)>) {
    let ev = |kind| EngineEvent {
        target: EngineId::BROADCAST,
        kind,
    };
    let events = match block {
        0 => vec![ev(EngineEventKind::ControlChange {
            controller: 1,
            value: 0.6,
        })],
        40 => vec![
            ev(EngineEventKind::PitchBend { value: 0.5 }),
            ev(EngineEventKind::ControlChange {
                controller: 74,
                value: 0.8,
            }),
        ],
        150 => vec![ev(EngineEventKind::ControlChange {
            controller: 123,
            value: 0.0,
        })],
        _ => vec![],
    };
    let notes = match block {
        0 => vec![(true, 48, 0.9), (true, 55, 0.7)],
        60 => vec![(false, 48, 0.0)],
        80 => vec![(true, 60, 1.0)],
        110 => vec![(false, 55, 0.0), (true, 72, 0.5)],
        _ => vec![],
    };
    (events, notes)
}

/// Huella del render de `engine` tal como está configurado, con el guion fijo.
pub fn render_engine(engine: &mut dyn SynthEngine) -> u64 {
    engine.prepare(SR, BLOCK);
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let (mut l, mut r) = (vec![0.0f32; BLOCK], vec![0.0f32; BLOCK]);
    for block in 0..BLOCKS {
        let (events, notes) = script(block);
        for (on, note, vel) in notes {
            if on {
                engine.note_on(note, vel);
            } else {
                engine.note_off(note);
            }
        }
        l.fill(0.0);
        r.fill(0.0);
        engine.process_block(&mut l, &mut r, &events, SR);
        for sample in l.iter().chain(&r) {
            for byte in sample.to_bits().to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
    hash
}

/// Huellas de todos los casos de un motor: `default`, `patch` (cada mando a
/// un punto distinto de su recorrido) y un caso por preset de fábrica.
pub fn digests<T: SynthEngine + PresetBank>(make: &dyn Fn() -> T) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    out.push(("default".to_string(), render_engine(&mut make())));
    let mut patched = make();
    for i in 0..patched.params().len() {
        let d = patched.params()[i].clone();
        let v = d.min + (d.max - d.min) * (0.25 + 0.5 * ((i * 7 % 11) as f32 / 11.0));
        patched.set_param(i as u16, v);
    }
    out.push(("patch".to_string(), render_engine(&mut patched)));
    for idx in 0..make().preset_count() {
        let mut engine = make();
        let name = engine.preset_name(idx).to_string();
        assert!(engine.load_preset(idx), "preset {idx} {name}");
        out.push((
            format!("preset {idx:03} {name}"),
            render_engine(&mut engine),
        ));
    }
    out
}

/// Compara casos `(nombre, huella)` con el fichero `path`, o lo reescribe
/// con `UPDATE_GOLDEN=1`. Formato: una línea `huella_hex<TAB>nombre`.
///
/// # Panics
/// Si algún caso difiere de la referencia, sobran casos o falta el fichero.
pub fn assert_golden_cases(cases: &[(String, u64)], path: &str) {
    let text: String = cases
        .iter()
        .map(|(n, h)| format!("{h:016x}\t{n}\n"))
        .collect();
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        if let Some(dir) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(dir).expect("directorio de referencias");
        }
        std::fs::write(path, text).expect("escribir referencia");
        return;
    }
    let want = std::fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("falta {path}: genérala con UPDATE_GOLDEN=1"));
    let want: Vec<(&str, &str)> = want.lines().filter_map(|l| l.split_once('\t')).collect();
    let mut changed = Vec::new();
    for (name, hash) in cases {
        let hash = format!("{hash:016x}");
        match want.iter().find(|(_, n)| n == name) {
            Some((h, _)) if *h == hash => {}
            _ => changed.push(name.clone()),
        }
    }
    let removed = want.len().saturating_sub(cases.len());
    assert!(
        changed.is_empty() && removed == 0,
        "{} casos cambiaron ({removed} faltan): {:?}",
        changed.len(),
        &changed[..changed.len().min(10)]
    );
}

/// Atajo: huellas de `make()` comparadas con `path` (ver [`assert_golden_cases`]).
///
/// # Panics
/// Si algún caso difiere de la referencia o falta el fichero.
pub fn assert_golden<T: SynthEngine + PresetBank>(make: &dyn Fn() -> T, path: &str) {
    assert_golden_cases(&digests(make), path);
}
