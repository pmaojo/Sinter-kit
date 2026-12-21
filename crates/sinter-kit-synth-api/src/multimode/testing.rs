//! Comprobaciones compartidas por todos los instrumentos compuestos con
//! [`MultiMode`]: la fusión no puede perder ni cambiar ninguna muestra.

use super::{ModeCore, MultiMode};
use crate::{EngineEvent, EngineEventKind, EngineId, Parameterized, PresetBank, SynthEngine};

const SR: f32 = 48_000.0;
const BLOCK: usize = 128;

fn controllers(block: usize, target: EngineId) -> Vec<EngineEvent> {
    match block {
        0 => vec![EngineEvent {
            target,
            kind: EngineEventKind::ControlChange {
                controller: 1,
                value: 0.6,
            },
        }],
        3 => vec![EngineEvent {
            target,
            kind: EngineEventKind::PitchBend { value: 0.5 },
        }],
        _ => Vec::new(),
    }
}

fn notes(block: usize) -> Vec<(bool, u8, f32)> {
    match block {
        0 => vec![(true, 48, 0.9), (true, 55, 0.7)],
        6 => vec![(false, 48, 0.0)],
        8 => vec![(true, 60, 1.0)],
        _ => Vec::new(),
    }
}

/// Comprueba que la cara `mode` de `poly` suena bit a bit igual que `core`
/// suelto con el mismo parche, las mismas notas y los mismos controladores.
pub fn assert_face_matches_core(
    poly: &mut MultiMode,
    mode: usize,
    core: &mut dyn ModeCore,
    core_target: Option<EngineId>,
) {
    let face = poly.mode_name(mode);
    poly.set_param(0, mode as f32);
    let offset = poly.mode_offset(mode);
    let n = core.params().len();
    assert_eq!(poly.mode_params(mode).len(), n, "{face}: bloque incompleto");
    for i in 0..n {
        let d = core.params()[i].clone();
        let v = d.min + (d.max - d.min) * (0.25 + 0.5 * ((i * 7 % 11) as f32 / 11.0));
        core.set_param(i as u16, v);
        poly.set_param((offset + i) as u16, v);
    }
    poly.prepare(SR, BLOCK);
    core.prepare(SR, BLOCK);
    let id = poly.target_id();
    let mut peak = 0.0f32;
    for b in 0..16 {
        let mut poly_ev = controllers(b, id);
        let mut core_ev = controllers(b, core_target.unwrap_or(EngineId::BROADCAST));
        for (on, note, vel) in notes(b) {
            match (on, core_target) {
                (true, Some(cid)) => {
                    poly_ev.push(EngineEvent::note_on(id, note, vel));
                    core_ev.push(EngineEvent::note_on(cid, note, vel));
                }
                (false, Some(cid)) => {
                    poly_ev.push(EngineEvent::note_off(id, note));
                    core_ev.push(EngineEvent::note_off(cid, note));
                }
                (true, None) => {
                    poly_ev.push(EngineEvent::note_on(id, note, vel));
                    core.note_on(note, vel);
                }
                (false, None) => {
                    poly_ev.push(EngineEvent::note_off(id, note));
                    core.note_off(note);
                }
            }
        }
        let (mut al, mut ar) = (vec![0.0f32; BLOCK], vec![0.0f32; BLOCK]);
        let (mut bl, mut br) = (vec![0.0f32; BLOCK], vec![0.0f32; BLOCK]);
        poly.process_block(&mut al, &mut ar, &poly_ev, SR);
        core.process_block(&mut bl, &mut br, &core_ev, SR);
        assert_eq!(
            (&al, &ar),
            (&bl, &br),
            "{face}: bloque {b} difiere del núcleo suelto"
        );
        peak = al.iter().chain(&ar).fold(peak, |m, s| m.max(s.abs()));
    }
    assert!(peak > 1e-4, "{face}: la cara no suena");
}

/// Comprueba que el layout es `[Mode, bloque 0, bloque 1, ...]` sin huecos y
/// que la lista de presets cubre todos los núcleos con su cara en categoría.
pub fn assert_layout_and_presets(poly: &mut MultiMode, cores: &[Box<dyn ModeCore>]) {
    assert_eq!(poly.params()[0].name, "Mode");
    assert_eq!(poly.mode_count(), cores.len());
    let mut next = 1;
    for (m, core) in cores.iter().enumerate() {
        assert_eq!(poly.mode_offset(m), next, "bloque {m}");
        next += core.params().len();
    }
    assert_eq!(poly.params().len(), next);
    let total: usize = cores.iter().map(|c| c.preset_count()).sum();
    assert_eq!(poly.preset_count(), total, "faltan presets de alguna cara");
    let mut idx = 0;
    for (m, core) in cores.iter().enumerate() {
        for local in 0..core.preset_count() {
            assert_eq!(poly.preset_name(idx), core.preset_name(local));
            assert!(
                poly.preset_category(idx).starts_with(poly.mode_name(m)),
                "categoría sin cara: {}",
                poly.preset_category(idx)
            );
            assert!(
                poly.load_preset(idx),
                "{} preset {local}",
                poly.mode_name(m)
            );
            assert_eq!(poly.mode(), m, "el preset no cambió de cara");
            idx += 1;
        }
    }
    assert!(!poly.load_preset(total));
    assert_eq!(poly.preset_name(total), "");
}

/// Comprueba que cargar un preset no hereda valores de otras caras y deja
/// el bloque de su cara idéntico al del núcleo suelto.
pub fn assert_presets_are_clean(
    make: &dyn Fn() -> MultiMode,
    mode: usize,
    core: &mut dyn ModeCore,
) {
    if core.preset_count() == 0 {
        return;
    }
    let mut poly = make();
    let fresh = make();
    for m in 0..poly.mode_count() {
        let i = poly.mode_offset(m) as u16;
        let d = poly.params()[usize::from(i)].clone();
        poly.set_param(i, d.min + 0.9 * (d.max - d.min));
    }
    let first = (0..poly.preset_count())
        .find(|&i| poly.preset_category(i).starts_with(poly.mode_name(mode)))
        .expect("la cara no tiene presets");
    for local in [0, core.preset_count() - 1] {
        assert!(poly.load_preset(first + local));
        assert!(core.load_preset(local));
        let off = poly.mode_offset(mode);
        for i in 0..core.params().len() {
            assert_eq!(poly.get_param((off + i) as u16), core.get_param(i as u16));
        }
        for m in (0..poly.mode_count()).filter(|&m| m != mode) {
            let i = poly.mode_offset(m) as u16;
            assert_eq!(poly.get_param(i), fresh.get_param(i), "heredó de otra cara");
        }
    }
}
