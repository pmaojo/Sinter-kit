//! Envolvente AHDSR: modelo con nodos arrastrables y snap opcional.
//! Tiempos en segundos, niveles 0..=1; la curva se evalúa de verdad
//! (segmentos exponenciales tipo RC) para dibujo y para audio.

/// Nodo editable de la envolvente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvNode {
    Attack,
    Hold,
    Decay,
    Sustain,
    Release,
}

/// Documento de envolvente AHDSR (hold 0 = ADSR clásico).
#[derive(Debug, Clone, PartialEq)]
pub struct EnvelopeDoc {
    pub attack: f32,
    pub hold: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    /// Nivel pico (normalmente 1).
    pub peak: f32,
    /// Snap de tiempos en segundos (0 = libre).
    pub snap_secs: f32,
    pub selected: Option<EnvNode>,
}

impl Default for EnvelopeDoc {
    fn default() -> Self {
        Self {
            attack: 0.08,
            hold: 0.0,
            decay: 0.35,
            sustain: 0.62,
            release: 0.6,
            peak: 1.0,
            snap_secs: 0.0,
            selected: None,
        }
    }
}

impl EnvelopeDoc {
    /// Duración total dibujada: ataque+hold+decay+meseta+release.
    #[must_use]
    pub fn total_secs(&self) -> f32 {
        self.attack + self.hold + self.decay + self.sustain_hold() + self.release
    }
    /// Meseta de sustain dibujada (proporcional, con mínimo visible).
    #[must_use]
    pub fn sustain_hold(&self) -> f32 {
        (self.decay * 0.6).max(0.25)
    }
    /// Puntos (t, nivel) de los nodos en orden.
    #[must_use]
    pub fn nodes(&self) -> [(EnvNode, f32, f32); 5] {
        let a = self.attack;
        let h = a + self.hold;
        let d = h + self.decay;
        let s = d + self.sustain_hold();
        [
            (EnvNode::Attack, a, self.peak),
            (EnvNode::Hold, h, self.peak),
            (EnvNode::Decay, d, self.sustain),
            (EnvNode::Sustain, s, self.sustain),
            (EnvNode::Release, s + self.release, 0.0),
        ]
    }
    fn snap(&self, secs: f32) -> f32 {
        if self.snap_secs > 0.0 {
            (secs / self.snap_secs).round() * self.snap_secs
        } else {
            secs
        }
    }
    /// Arrastra un nodo a (t, nivel) absolutos; cada nodo manda en su
    /// parámetro sin romper el orden de la envolvente.
    pub fn drag_node(&mut self, node: EnvNode, t: f32, level: f32) {
        let level = level.clamp(0.0, 1.0);
        match node {
            EnvNode::Attack => {
                self.attack = self.snap(t).clamp(0.001, 4.0);
                self.peak = level.max(0.05);
            }
            EnvNode::Hold => {
                self.hold = self.snap(t - self.attack).clamp(0.0, 4.0);
            }
            EnvNode::Decay => {
                self.decay = self.snap(t - self.attack - self.hold).clamp(0.005, 8.0);
                self.sustain = level;
            }
            EnvNode::Sustain => self.sustain = level,
            EnvNode::Release => {
                let start = self.attack + self.hold + self.decay + self.sustain_hold();
                self.release = self.snap(t - start).clamp(0.005, 8.0);
            }
        }
        self.selected = Some(node);
    }
    /// Nivel en el instante t de la fase de ataque/decay/sustain
    /// (sin release: el release empieza al soltar la tecla).
    #[must_use]
    pub fn level_at(&self, t: f32) -> f32 {
        if t <= 0.0 {
            return 0.0;
        }
        if t < self.attack {
            return self.peak * (1.0 - (-3.0 * t / self.attack).exp()) / (1.0 - (-3.0f32).exp());
        }
        let t = t - self.attack;
        if t < self.hold {
            return self.peak;
        }
        let t = t - self.hold;
        if t < self.decay {
            let k = (-3.0 * t / self.decay).exp();
            return self.sustain + (self.peak - self.sustain) * k;
        }
        self.sustain
    }
    /// Nivel durante el release, `t` desde que se soltó.
    #[must_use]
    pub fn release_at(&self, t: f32) -> f32 {
        if t >= self.release {
            return 0.0;
        }
        self.sustain * (-3.0 * t.max(0.0) / self.release).exp()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_and_levels() {
        let mut env = EnvelopeDoc::default();
        assert!(env.level_at(0.0).abs() < 1e-6);
        assert!((env.level_at(env.attack) - env.peak).abs() < 0.02);
        assert!((env.level_at(10.0) - env.sustain).abs() < 1e-6);
        assert_eq!(env.release_at(env.release), 0.0);
        env.snap_secs = 0.05;
        env.drag_node(EnvNode::Attack, 0.13, 0.9);
        assert!((env.attack - 0.15).abs() < 1e-6);
        assert!((env.peak - 0.9).abs() < 1e-6);
        env.drag_node(EnvNode::Decay, env.attack + 0.5, 0.4);
        assert!((env.sustain - 0.4).abs() < 1e-6);
        let nodes = env.nodes();
        assert!(nodes.windows(2).all(|w| w[1].1 >= w[0].1));
    }
}
