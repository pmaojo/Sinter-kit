//! Compensación de latencia (PDC): línea de retardo estéreo preasignada.
//!
//! Cuando una pista o bus introduce latencia (limitador look-ahead, plugin
//! externo, oversampling), las demás pistas se retrasan con [`DelayLine`]
//! para llegar en fase al mezclador. Cero asignaciones en `process`.

/// Retardo máximo compensable en muestras (~341 ms a 48 kHz).
pub const MAX_COMPENSATION: usize = 16_384;

/// Línea de retardo estéreo fija y preasignada para PDC.
pub struct DelayLine {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write: usize,
    capacity: usize,
}

impl Default for DelayLine {
    fn default() -> Self {
        Self::with_capacity(MAX_COMPENSATION)
    }
}

impl DelayLine {
    /// Preasigna la línea de retardo para hasta `max_delay` muestras.
    #[must_use]
    pub fn with_capacity(max_delay: usize) -> Self {
        let capacity = (max_delay.clamp(1, MAX_COMPENSATION) + 1).next_power_of_two();
        Self {
            buf_l: vec![0.0; capacity],
            buf_r: vec![0.0; capacity],
            write: 0,
            capacity,
        }
    }

    /// Borra el historial acumulado.
    pub fn reset(&mut self) {
        self.buf_l.fill(0.0);
        self.buf_r.fill(0.0);
        self.write = 0;
    }

    /// Retrasa `left`/`right` en su sitio `delay` muestras.
    ///
    /// Si `delay == 0`, no hace trabajo ni toca el búfer. Sin asignaciones.
    #[inline]
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32], delay: usize) {
        if delay == 0 {
            return;
        }
        let d = delay.min(self.capacity - 1);
        let mask = self.capacity - 1;
        let frames = left.len().min(right.len());
        let mut w = self.write;
        for i in 0..frames {
            self.buf_l[w] = left[i];
            self.buf_r[w] = right[i];
            let r = w.wrapping_sub(d) & mask;
            left[i] = self.buf_l[r];
            right[i] = self.buf_r[r];
            w = (w + 1) & mask;
        }
        self.write = w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delays_impulse_by_exact_sample_count() {
        let mut dl = DelayLine::with_capacity(64);
        let mut l = [0.0f32; 8];
        let mut r = [0.0f32; 8];
        l[0] = 1.0;
        r[0] = -1.0;
        dl.process(&mut l, &mut r, 3);
        assert_eq!(l.iter().position(|&s| s == 1.0), Some(3));
        assert_eq!(r.iter().position(|&s| s == -1.0), Some(3));
    }

    #[test]
    fn zero_delay_is_passthrough() {
        let mut dl = DelayLine::with_capacity(16);
        let mut l = [0.25, 0.5, 0.75, 1.0];
        let mut r = l;
        dl.process(&mut l, &mut r, 0);
        assert_eq!(l, [0.25, 0.5, 0.75, 1.0]);
    }
}
