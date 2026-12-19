//! Balística de aguja VU: nivel RMS con integración ~300 ms y muelle
//! amortiguado para la aguja. Vive en la UI, nunca en el hilo de audio.

/// Escala VU clásica: -20..=+3 dB, 0 VU en el borde de la zona roja.
pub const VU_MIN_DB: f32 = -20.0;
pub const VU_MAX_DB: f32 = 3.0;
/// Referencia: 0 VU equivale a este nivel dBFS RMS (convención habitual).
pub const VU_REFERENCE_DBFS: f32 = -18.0;

/// dBFS RMS → dB VU.
#[must_use]
pub fn dbfs_to_vu(dbfs: f32) -> f32 {
    dbfs - VU_REFERENCE_DBFS
}

/// dB VU → posición de aguja 0..=1 con la compresión de escala clásica:
/// la mitad del recorrido cubre -20..-7 y el resto -7..+3.
#[must_use]
pub fn vu_to_position(vu_db: f32) -> f32 {
    // Tabla de la cara clásica (dB, posición), interpolación lineal.
    const SCALE: [(f32, f32); 10] = [
        (-20.0, 0.00),
        (-10.0, 0.30),
        (-7.0, 0.44),
        (-5.0, 0.55),
        (-3.0, 0.67),
        (-2.0, 0.74),
        (-1.0, 0.81),
        (0.0, 0.88),
        (1.0, 0.92),
        (3.0, 1.00),
    ];
    if vu_db <= SCALE[0].0 {
        return 0.0;
    }
    for w in SCALE.windows(2) {
        let (d0, p0) = w[0];
        let (d1, p1) = w[1];
        if vu_db <= d1 {
            return p0 + (p1 - p0) * (vu_db - d0) / (d1 - d0);
        }
    }
    1.0
}

/// Aguja con muelle: persigue la posición objetivo con sobreimpulso leve,
/// como el galvanómetro real. Integración semi-implícita estable a 60 Hz.
#[derive(Debug, Clone, Copy)]
pub struct Needle {
    pub position: f32,
    velocity: f32,
}

impl Needle {
    #[must_use]
    pub fn new() -> Self {
        Self {
            position: 0.0,
            velocity: 0.0,
        }
    }
    /// Avanza `dt` segundos hacia `target` (0..=1).
    pub fn update(&mut self, dt: f32, target: f32) {
        // ~2.5 Hz naturales, amortiguación 0.55: llega en ~300 ms con
        // un sobreimpulso pequeño, sin oscilar como un metrónomo.
        const OMEGA: f32 = 15.7;
        const ZETA: f32 = 0.55;
        let dt = dt.clamp(0.0, 0.05);
        let accel = OMEGA * OMEGA * (target - self.position) - 2.0 * ZETA * OMEGA * self.velocity;
        self.velocity += accel * dt;
        self.position += self.velocity * dt;
        // Tope físico de la aguja con rebote suave.
        if self.position < -0.02 {
            self.position = -0.02;
            self.velocity = self.velocity.abs() * 0.3;
        }
        if self.position > 1.03 {
            self.position = 1.03;
            self.velocity = -self.velocity.abs() * 0.3;
        }
    }
}

impl Default for Needle {
    fn default() -> Self {
        Self::new()
    }
}

/// Medidor VU completo: RMS integrado + aguja.
#[derive(Debug, Clone, Copy)]
pub struct VuMeter {
    mean_square: f32,
    pub needle: Needle,
}

impl VuMeter {
    #[must_use]
    pub fn new() -> Self {
        Self {
            mean_square: 0.0,
            needle: Needle::new(),
        }
    }
    /// Alimenta con el RMS lineal del bloque y avanza la aguja `dt`.
    pub fn update(&mut self, dt: f32, block_rms: f32) {
        // Integración VU: constante de tiempo ~150 ms por polo (300 ms total).
        let alpha = 1.0 - (-dt.max(0.0) / 0.15).exp();
        let ms = block_rms * block_rms;
        self.mean_square += (ms - self.mean_square) * alpha;
        let dbfs = 10.0 * self.mean_square.max(1e-12).log10();
        let target = vu_to_position(dbfs_to_vu(dbfs));
        self.needle.update(dt, target);
    }
    /// Nivel actual en dB VU.
    #[must_use]
    pub fn level_vu_db(&self) -> f32 {
        dbfs_to_vu(10.0 * self.mean_square.max(1e-12).log10())
    }
}

impl Default for VuMeter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scale_anchors() {
        assert_eq!(vu_to_position(-20.0), 0.0);
        assert!((vu_to_position(0.0) - 0.88).abs() < 1e-6);
        assert_eq!(vu_to_position(3.0), 1.0);
        assert_eq!(vu_to_position(-60.0), 0.0);
    }
    #[test]
    fn needle_settles_near_target() {
        let mut n = Needle::new();
        for _ in 0..240 {
            n.update(1.0 / 60.0, 0.88);
        }
        assert!((n.position - 0.88).abs() < 0.01);
    }
    #[test]
    fn reference_level_reads_zero_vu() {
        let mut vu = VuMeter::new();
        let rms = 10f32.powf(VU_REFERENCE_DBFS / 20.0);
        for _ in 0..600 {
            vu.update(1.0 / 60.0, rms);
        }
        assert!(vu.level_vu_db().abs() < 0.1);
        assert!((vu.needle.position - 0.88).abs() < 0.02);
    }
    #[test]
    fn silence_falls_to_rest() {
        let mut vu = VuMeter::new();
        for _ in 0..60 {
            vu.update(1.0 / 60.0, 0.5);
        }
        for _ in 0..600 {
            vu.update(1.0 / 60.0, 0.0);
        }
        assert!(vu.needle.position < 0.02);
    }
}
