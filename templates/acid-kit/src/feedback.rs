//! Feedback motor → panel de Acid Kit: playhead y LED vivos.

use crate::export::AcidKit;
use crate::presets::PRESETS;

/// Verdad del motor para el panel: playhead sobre el botón del
/// paso que suena y LED/selectores resincronizados al cambiar
/// patrón, banco, preset o paso editado.
pub fn panel_feedback(kit: &AcidKit, binding: &str) -> Option<(f32, f32)> {
    let e = &kit.engine;
    let on = |b: bool| if b { 1.0 } else { 0.0 };
    match binding {
        "seq.play" => Some((on(e.playing), 0.0)),
        "seq.pattern" => Some((e.pattern_index as f32 / 7.0, 0.0)),
        "seq.bank" => Some((e.bank as f32 / 3.0, 0.0)),
        "preset" => {
            let i = PRESETS.iter().position(|p| p.name == e.preset.name)?;
            Some((i as f32 / 7.0, 0.0))
        }
        "edit.step" => Some((kit.edit_step as f32 / 15.0, 0.0)),
        "edit.accent" => Some((on(e.pattern[kit.edit_step].accent), 0.0)),
        "edit.slide" => Some((on(e.pattern[kit.edit_step].slide), 0.0)),
        _ => {
            let step: usize = binding.strip_prefix("step.")?.parse().ok()?;
            if step >= 16 {
                return None;
            }
            let head = e.playing && e.current_step() == step;
            Some((on(e.pattern[step].gate), on(head)))
        }
    }
}
