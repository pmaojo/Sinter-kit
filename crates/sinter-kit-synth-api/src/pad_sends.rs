//! Envíos por pieza de una batería a los cuatro buses del mezclador (reverb, delay, chorus y eco
//! de cinta). El motor suma cada pieza con [`PadSends::add`] mientras la renderiza y entrega los
//! buses en `process_extra_sends` / `process_extra_sends_fx34`.
//!
//! Real-time-safe: los búferes se reservan en [`PadSends::new`] y [`PadSends::prepare`]; el
//! resto no asigna memoria. Lo que no quepa en el búfer se descarta.

/// Buses de envío.
pub const SEND_BUSES: usize = 4;

/// Nombres de los envíos, en el orden de los buses.
pub const SEND_NAMES: [&str; SEND_BUSES] = ["Reverb", "Delay", "Chorus", "Tape Echo"];

const DEFAULT_BLOCK: usize = 4096;

/// Niveles de envío de `PADS` piezas y los cuatro buses que alimentan.
#[derive(Debug, Clone)]
pub struct PadSends<const PADS: usize> {
    levels: [[f32; SEND_BUSES]; PADS],
    left: [Vec<f32>; SEND_BUSES],
    right: [Vec<f32>; SEND_BUSES],
}

impl<const PADS: usize> Default for PadSends<PADS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PADS: usize> PadSends<PADS> {
    /// Número de parámetros que ocupan: uno por pieza y bus.
    pub const PARAMS: usize = PADS * SEND_BUSES;

    /// Todos los envíos a cero.
    #[must_use]
    pub fn new() -> Self {
        Self {
            levels: [[0.0; SEND_BUSES]; PADS],
            left: std::array::from_fn(|_| vec![0.0; DEFAULT_BLOCK]),
            right: std::array::from_fn(|_| vec![0.0; DEFAULT_BLOCK]),
        }
    }

    /// Reserva búferes para bloques de hasta `max_block` muestras (hilo de control).
    pub fn prepare(&mut self, max_block: usize) {
        for b in self.left.iter_mut().chain(self.right.iter_mut()) {
            if b.len() < max_block {
                b.resize(max_block, 0.0);
            }
        }
    }

    /// Vacía los buses antes de renderizar un bloque de `frames` muestras.
    pub fn clear(&mut self, frames: usize) {
        for b in self.left.iter_mut().chain(self.right.iter_mut()) {
            let n = frames.min(b.len());
            b[..n].fill(0.0);
        }
    }

    /// Fija el envío número `index` (`pieza * 4 + bus`).
    pub fn set(&mut self, index: usize, value: f32) {
        let value = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if let Some(level) = self
            .levels
            .get_mut(index / SEND_BUSES)
            .and_then(|p| p.get_mut(index % SEND_BUSES))
        {
            *level = value;
        }
    }

    /// Valor del envío número `index`.
    #[must_use]
    pub fn get(&self, index: usize) -> f32 {
        self.levels
            .get(index / SEND_BUSES)
            .and_then(|p| p.get(index % SEND_BUSES))
            .copied()
            .unwrap_or(0.0)
    }

    /// `true` si la pieza manda algo a algún bus.
    #[must_use]
    pub fn is_sending(&self, pad: usize) -> bool {
        self.levels
            .get(pad)
            .is_some_and(|p| p.iter().any(|&l| l > 0.0))
    }

    /// Suma la muestra `frame` de la pieza `pad` a los buses según sus niveles.
    #[inline]
    pub fn add(&mut self, pad: usize, frame: usize, l: f32, r: f32) {
        let Some(levels) = self.levels.get(pad) else {
            return;
        };
        for (bus, &level) in levels.iter().enumerate() {
            if level > 0.0 {
                if let (Some(a), Some(b)) = (
                    self.left[bus].get_mut(frame),
                    self.right[bus].get_mut(frame),
                ) {
                    *a += l * level;
                    *b += r * level;
                }
            }
        }
    }

    fn drain(&self, bus: usize, out_l: &mut [f32], out_r: &mut [f32]) {
        for (o, s) in out_l.iter_mut().zip(&self.left[bus]) {
            *o += *s;
        }
        for (o, s) in out_r.iter_mut().zip(&self.right[bus]) {
            *o += *s;
        }
    }

    /// Para `SynthEngine::process_extra_sends`.
    pub fn reverb_delay(
        &self,
        reverb_l: &mut [f32],
        reverb_r: &mut [f32],
        delay_l: &mut [f32],
        delay_r: &mut [f32],
    ) {
        self.drain(0, reverb_l, reverb_r);
        self.drain(1, delay_l, delay_r);
    }

    /// Para `SynthEngine::process_extra_sends_fx34`.
    pub fn chorus_echo(
        &self,
        chorus_l: &mut [f32],
        chorus_r: &mut [f32],
        echo_l: &mut [f32],
        echo_r: &mut [f32],
    ) {
        self.drain(2, chorus_l, chorus_r);
        self.drain(3, echo_l, echo_r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_pad_feeds_only_the_buses_it_sends_to() {
        let mut s = PadSends::<2>::new();
        s.set(4 + 2, 0.5); // pieza 2 -> chorus
        s.clear(4);
        s.add(0, 0, 1.0, 1.0);
        s.add(1, 0, 1.0, 1.0);
        let (mut a, mut b, mut c, mut d) = ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
        s.reverb_delay(&mut a, &mut b, &mut c, &mut d);
        assert_eq!((a[0], c[0]), (0.0, 0.0));
        s.chorus_echo(&mut a, &mut b, &mut c, &mut d);
        assert_eq!((a[0], c[0]), (0.5, 0.0));
        s.add(1, 10_000, 1.0, 1.0); // fuera del búfer: se descarta
    }
}
