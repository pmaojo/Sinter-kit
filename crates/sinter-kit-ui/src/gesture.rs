//! Gesto de control: drag vertical, Shift fino, rueda, doble clic y teclado.
//! Semántica heredada de Guitar Studio: 170 px de recorrido completo.

/// Píxeles de drag vertical para recorrer todo el rango.
pub const FULL_TRAVEL_PX: f32 = 170.0;
/// Factor de precisión con Shift.
pub const FINE_FACTOR: f32 = 0.1;
/// Paso de rueda por muesca.
pub const WHEEL_STEP: f32 = 0.02;
/// Paso de flecha de teclado.
pub const KEY_STEP: f32 = 0.01;

/// Fase del gesto, para que el host abra/cierre automatización.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GesturePhase {
    Begin,
    Change,
    End,
    Cancel,
}

/// Estado de un drag en curso sobre un valor normalizado.
#[derive(Debug, Clone, Copy)]
pub struct DragGesture {
    start_y: f32,
    start_value: f32,
    active: bool,
}

impl DragGesture {
    #[must_use]
    pub fn new() -> Self {
        Self {
            start_y: 0.0,
            start_value: 0.0,
            active: false,
        }
    }
    pub fn begin(&mut self, y: f32, value: f32) -> GesturePhase {
        self.start_y = y;
        self.start_value = value.clamp(0.0, 1.0);
        self.active = true;
        GesturePhase::Begin
    }
    /// Valor durante el drag; `None` si no hay drag activo.
    pub fn drag(&self, y: f32, fine: bool) -> Option<f32> {
        if !self.active {
            return None;
        }
        let scale = if fine { FINE_FACTOR } else { 1.0 };
        let delta = (self.start_y - y) / FULL_TRAVEL_PX * scale;
        Some((self.start_value + delta).clamp(0.0, 1.0))
    }
    pub fn end(&mut self) -> GesturePhase {
        self.active = false;
        GesturePhase::End
    }
    /// Cancela y devuelve el valor de partida para restaurarlo.
    pub fn cancel(&mut self) -> (GesturePhase, f32) {
        self.active = false;
        (GesturePhase::Cancel, self.start_value)
    }
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active
    }
}

impl Default for DragGesture {
    fn default() -> Self {
        Self::new()
    }
}

/// Rueda: `notches` positivo sube. Devuelve el nuevo valor normalizado.
#[must_use]
pub fn wheel(value: f32, notches: f32, fine: bool) -> f32 {
    let step = WHEEL_STEP * if fine { FINE_FACTOR } else { 1.0 };
    (value + notches * step).clamp(0.0, 1.0)
}

/// Tecla de ajuste reconocida por los componentes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjustKey {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
}

/// Aplica una tecla; `None` si el valor no cambia.
#[must_use]
pub fn key(value: f32, key: AdjustKey, fine: bool) -> Option<f32> {
    let step = KEY_STEP * if fine { FINE_FACTOR } else { 1.0 };
    let next = match key {
        AdjustKey::Up => value + step,
        AdjustKey::Down => value - step,
        AdjustKey::PageUp => value + step * 10.0,
        AdjustKey::PageDown => value - step * 10.0,
        AdjustKey::Home => 0.0,
        AdjustKey::End => 1.0,
    }
    .clamp(0.0, 1.0);
    if (next - value).abs() > f32::EPSILON {
        Some(next)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_full_travel_and_clamp() {
        let mut g = DragGesture::new();
        g.begin(200.0, 0.5);
        assert!((g.drag(200.0 - FULL_TRAVEL_PX / 2.0, false).unwrap() - 1.0).abs() < 1e-6);
        assert_eq!(g.drag(-10_000.0, false), Some(1.0));
        assert_eq!(g.drag(10_000.0, false), Some(0.0));
    }
    #[test]
    fn fine_drag_is_ten_times_slower() {
        let mut g = DragGesture::new();
        g.begin(0.0, 0.5);
        let coarse = g.drag(-17.0, false).unwrap();
        let fine = g.drag(-17.0, true).unwrap();
        assert!((coarse - 0.6).abs() < 1e-6);
        assert!((fine - 0.51).abs() < 1e-6);
    }
    #[test]
    fn cancel_restores_start() {
        let mut g = DragGesture::new();
        g.begin(10.0, 0.3);
        let _ = g.drag(-100.0, false);
        assert_eq!(g.cancel(), (GesturePhase::Cancel, 0.3));
        assert_eq!(g.drag(0.0, false), None);
    }
    #[test]
    fn wheel_and_keys() {
        assert!((wheel(0.5, 1.0, false) - 0.52).abs() < 1e-6);
        assert_eq!(key(1.0, AdjustKey::Up, false), None);
        assert_eq!(key(0.5, AdjustKey::Home, false), Some(0.0));
    }
}
