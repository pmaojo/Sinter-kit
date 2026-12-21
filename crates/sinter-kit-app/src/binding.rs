//! Registro y resolución de parámetros del App Kernel.
//!
//! Implementa la regla de prioridad de `spec/design.md` §4.2: durante un
//! gesto activo del usuario sobre un parámetro, los cambios externos
//! (automatización, MIDI, preset, host) se encolan y se aplican al
//! terminar el gesto, evitando peleas y saltos.

use crate::error::AppError;
use std::collections::BTreeMap;

/// Origen de un cambio de parámetro (para undo, automatización y telemetría).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamOrigin {
    Ui,
    Midi,
    Automation,
    Preset,
    Host,
    Api,
}

/// Estado normalizado (0..=1) de un parámetro enlazado.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamBinding {
    pub id: String,
    pub value: f32,
    pub default: f32,
    pub gesture_active: bool,
    pending_external: Option<(f32, ParamOrigin)>,
}

impl ParamBinding {
    #[must_use]
    pub fn new(id: impl Into<String>, default: f32) -> Self {
        let clamped = clamp_unit(default);
        Self {
            id: id.into(),
            value: clamped,
            default: clamped,
            gesture_active: false,
            pending_external: None,
        }
    }
}

/// Callback opcional que aplica un valor normalizado (0..=1) en el lado destino.
pub type ParamHook = Box<dyn FnMut(f32) + Send>;

struct Slot {
    binding: ParamBinding,
    hook: Option<ParamHook>,
}

/// Registro ordenado de parámetros enlazados (determinista para catálogo).
#[derive(Default)]
pub struct ParamRegistry {
    slots: BTreeMap<String, Slot>,
}

impl ParamRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registra (o actualiza el hook de) un parámetro por clave de binding.
    pub fn register(&mut self, id: impl Into<String>, default: f32, hook: Option<ParamHook>) {
        let key = id.into();
        if let Some(existing) = self.slots.get_mut(&key) {
            if hook.is_some() {
                existing.hook = hook;
            }
            return;
        }
        self.slots.insert(
            key.clone(),
            Slot {
                binding: ParamBinding::new(key, default),
                hook,
            },
        );
    }

    /// Número de parámetros registrados.
    #[must_use]
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Consulta el valor normalizado actual de un parámetro.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<f32> {
        self.slots.get(id).map(|s| s.binding.value)
    }

    /// Inicia un gesto de usuario sobre `id`.
    pub fn begin_gesture(&mut self, id: &str) -> Result<(), AppError> {
        let slot = self
            .slots
            .get_mut(id)
            .ok_or_else(|| AppError::UnknownParam(id.into()))?;
        slot.binding.gesture_active = true;
        Ok(())
    }

    /// Cierra un gesto de usuario y aplica el último valor externo si llegó
    /// durante el arrastre. Devuelve `Some((valor, origen))` si se aplicó.
    pub fn end_gesture(&mut self, id: &str) -> Result<Option<(f32, ParamOrigin)>, AppError> {
        let slot = self
            .slots
            .get_mut(id)
            .ok_or_else(|| AppError::UnknownParam(id.into()))?;
        slot.binding.gesture_active = false;
        if let Some((pending, origin)) = slot.binding.pending_external.take() {
            slot.binding.value = pending;
            if let Some(hook) = slot.hook.as_mut() {
                hook(pending);
            }
            return Ok(Some((pending, origin)));
        }
        Ok(None)
    }

    /// Aplica un valor normalizado respetando la prioridad del gesto activo.
    ///
    /// Devuelve `Ok(true)` si el valor efectivo cambió inmediatamente,
    /// `Ok(false)` si quedó diferido por gesto activo o sin cambio.
    pub fn set(&mut self, id: &str, value: f32, origin: ParamOrigin) -> Result<bool, AppError> {
        let slot = self
            .slots
            .get_mut(id)
            .ok_or_else(|| AppError::UnknownParam(id.into()))?;
        let clamped = clamp_unit(value);
        if slot.binding.gesture_active && origin != ParamOrigin::Ui {
            slot.binding.pending_external = Some((clamped, origin));
            return Ok(false);
        }
        if (slot.binding.value - clamped).abs() <= f32::EPSILON {
            return Ok(false);
        }
        slot.binding.value = clamped;
        if let Some(hook) = slot.hook.as_mut() {
            hook(clamped);
        }
        Ok(true)
    }

    /// Itera sobre todos los bindings registrados en orden estable.
    pub fn iter(&self) -> impl Iterator<Item = &ParamBinding> {
        self.slots.values().map(|s| &s.binding)
    }
}

fn clamp_unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
