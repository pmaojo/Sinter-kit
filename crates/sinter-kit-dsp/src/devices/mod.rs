//! Dispositivos de efecto del kit: registro declarativo (nombre,
//! grupo, parámetros físicos, tipo de gráfica) + constructor
//! [`create_effect`] que devuelve un [`EffectDevice`] listo para el
//! grafo/host. Reutiliza los bloques existentes (compresor, delay,
//! reverb, chorus, drive, filtros ZDF) y añade los que faltaban.
//! `process` no asigna: todo el estado nace en el constructor.

mod common;
mod defs_a;
mod defs_all;
mod defs_b;
mod distortion;
mod dynamics;
mod space;
mod tone;
mod utility;

pub use common::{db_to_gain, gain_to_db, Biquad, BiquadKind};

/// Máximo de parámetros por dispositivo (graphic EQ usa 10).
pub const MAX_PARAMS: usize = 12;

/// Familia del dispositivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectGroup {
    Dynamics,
    Tone,
    Distortion,
    SpaceMod,
    Utility,
}
impl EffectGroup {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Dynamics => "Dynamics",
            Self::Tone => "Tone",
            Self::Distortion => "Distortion",
            Self::SpaceMod => "Space / Mod",
            Self::Utility => "Utility",
        }
    }
}

/// Qué dibuja el panel del dispositivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlotKind {
    /// Curva de transferencia entrada→salida (dB o lineal).
    Transfer,
    /// Respuesta en magnitud frente a frecuencia (log).
    Response,
    /// Ecos/decaimiento en el tiempo.
    Echoes,
    /// Modulación (LFO) en el tiempo.
    Modulation,
    /// Imagen estéreo (ganancias L/R).
    Stereo,
}

/// Parámetro físico declarado: rango, defecto, unidad y taper log.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectParam {
    pub id: &'static str,
    pub label: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: &'static str,
    pub log: bool,
}

/// Definición declarativa de un dispositivo del registro.
#[derive(Debug, Clone, Copy)]
pub struct EffectDef {
    pub id: &'static str,
    pub name: &'static str,
    pub group: EffectGroup,
    pub plot: PlotKind,
    pub params: &'static [EffectParam],
}
impl EffectDef {
    #[must_use]
    pub fn param_index(&self, id: &str) -> Option<usize> {
        self.params.iter().position(|p| p.id == id)
    }
}

/// Todos los dispositivos registrados (35).
#[must_use]
pub fn effect_registry() -> &'static [EffectDef] {
    defs_all::ALL
}

/// Busca una definición por id (`"compressor"`, `"graphic_eq"`…).
#[must_use]
pub fn effect_def(id: &str) -> Option<&'static EffectDef> {
    effect_registry().iter().find(|d| d.id == id)
}

pub(crate) enum State {
    Dynamics(Box<dynamics::DynState>),
    Tone(Box<tone::ToneState>),
    Distortion(Box<distortion::DistState>),
    Space(Box<space::SpaceState>),
    Utility(Box<utility::UtilState>),
}

/// Un dispositivo instanciado: definición + valores + estado DSP.
/// El host lo envuelve como nodo externo: `process_block` tiene la
/// misma forma que el `process` de un nodo del grafo (in-place,
/// parámetros en orden de declaración).
pub struct EffectDevice {
    def: &'static EffectDef,
    values: [f32; MAX_PARAMS],
    state: State,
    sample_rate: f32,
}

/// Constructor para grafo/host: `None` si el id no está registrado.
#[must_use]
pub fn create_effect(id: &str, sample_rate: f32) -> Option<EffectDevice> {
    let def = effect_def(id)?;
    let mut values = [0.0; MAX_PARAMS];
    for (i, p) in def.params.iter().enumerate() {
        values[i] = p.default;
    }
    let state = match def.group {
        EffectGroup::Dynamics => State::Dynamics(Box::new(dynamics::DynState::new(sample_rate))),
        EffectGroup::Tone => State::Tone(Box::new(tone::ToneState::new(sample_rate))),
        EffectGroup::Distortion => {
            State::Distortion(Box::new(distortion::DistState::new(sample_rate)))
        }
        EffectGroup::SpaceMod => State::Space(Box::new(space::SpaceState::new(sample_rate))),
        EffectGroup::Utility => State::Utility(Box::new(utility::UtilState::new(sample_rate))),
    };
    Some(EffectDevice {
        def,
        values,
        state,
        sample_rate,
    })
}

impl EffectDevice {
    #[must_use]
    pub fn def(&self) -> &'static EffectDef {
        self.def
    }
    /// Valores actuales en orden de declaración.
    #[must_use]
    pub fn values(&self) -> &[f32] {
        &self.values[..self.def.params.len()]
    }
    /// Fija un parámetro por id (clamp a su rango). `false` si no existe.
    pub fn set_param(&mut self, id: &str, value: f32) -> bool {
        match self.def.param_index(id) {
            Some(i) => {
                self.set_param_at(i, value);
                true
            }
            None => false,
        }
    }
    /// Fija un parámetro por índice de declaración (clamp a su rango).
    pub fn set_param_at(&mut self, index: usize, value: f32) {
        if let Some(p) = self.def.params.get(index) {
            self.values[index] = value.clamp(p.min.min(p.max), p.min.max(p.max));
        }
    }
    /// Procesa una muestra estéreo. Sin asignar.
    pub fn process(&mut self, input: (f32, f32)) -> (f32, f32) {
        self.process_sr(input, self.sample_rate)
    }
    /// Como [`Self::process`] con la tasa del bloque (grafo/host).
    pub fn process_sr(&mut self, input: (f32, f32), sample_rate: f32) -> (f32, f32) {
        let v = &self.values;
        match &mut self.state {
            State::Dynamics(s) => dynamics::process(self.def.id, s, v, input, None, sample_rate),
            State::Tone(s) => tone::process(self.def.id, s, v, input, sample_rate),
            State::Distortion(s) => distortion::process(self.def.id, s, v, input, sample_rate),
            State::Space(s) => space::process(self.def.id, s, v, input, sample_rate),
            State::Utility(s) => utility::process(self.def.id, s, v, input, sample_rate),
        }
    }
    /// Ducker con sidechain externo (el resto ignora `sidechain`).
    pub fn process_with_sidechain(
        &mut self,
        input: (f32, f32),
        sidechain: (f32, f32),
    ) -> (f32, f32) {
        if let State::Dynamics(s) = &mut self.state {
            dynamics::process(
                self.def.id,
                s,
                &self.values,
                input,
                Some(sidechain),
                self.sample_rate,
            )
        } else {
            self.process(input)
        }
    }
    /// Bloque in-place con parámetros en orden de declaración: la
    /// forma que espera un nodo externo del grafo. Sin asignar.
    pub fn process_block(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        params: &[f32],
        sample_rate: f32,
    ) {
        for (i, &p) in params.iter().enumerate() {
            self.set_param_at(i, p);
        }
        for i in 0..left.len().min(right.len()) {
            let out = self.process_sr((left[i], right[i]), sample_rate);
            left[i] = out.0;
            right[i] = out.1;
        }
    }
    /// Puntos (x, y) normalizados 0..=1 de la gráfica del panel,
    /// calculados desde los parámetros actuales (no dibujados a ojo):
    /// transferencia de dinámica/distorsión, respuesta EQ/filtro,
    /// ecos de delay/reverb/stutter, LFO o imagen estéreo.
    pub fn plot_points(&self, out: &mut [(f32, f32)]) {
        let n = out.len().max(2);
        for (i, slot) in out.iter_mut().enumerate() {
            let x = i as f32 / (n - 1) as f32;
            *slot = (x, self.plot_y(x));
        }
    }
    fn plot_y(&self, x: f32) -> f32 {
        let v = &self.values;
        match self.def.group {
            EffectGroup::Dynamics => dynamics::plot_y(self.def.id, v, x),
            EffectGroup::Tone => tone::plot_y(self.def.id, v, x, self.sample_rate),
            EffectGroup::Distortion => distortion::plot_y(self.def.id, v, x),
            EffectGroup::SpaceMod => space::plot_y(self.def.id, v, x),
            EffectGroup::Utility => utility::plot_y(self.def.id, v, x),
        }
        .clamp(0.0, 1.0)
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
