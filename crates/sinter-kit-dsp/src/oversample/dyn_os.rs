//! Factor variable, diezmador suelto y retardo de alineación del oversampler.

use super::{down_from, run, up_into, HalfbandStage, Oversampler, FIRST_K, NEXT_K};

#[derive(Debug, Clone)]
pub struct Decimator2x {
    stage: HalfbandStage,
}

impl Default for Decimator2x {
    fn default() -> Self {
        Self::new()
    }
}

impl Decimator2x {
    /// Calcula los coeficientes (fuera del hilo de audio).
    pub fn new() -> Self {
        Self {
            stage: HalfbandStage::new(FIRST_K),
        }
    }

    /// Vacía el estado.
    pub fn reset(&mut self) {
        self.stage.reset();
    }

    /// Retardo en muestras de la tasa base (`K - 1` del filtro de la etapa).
    pub fn latency_samples(&self) -> f32 {
        (self.stage.k - 1) as f32
    }

    /// Recibe dos muestras consecutivas a doble tasa (`first`, luego `second`) y devuelve una a
    /// la tasa base.
    #[inline]
    pub fn process(&mut self, first: f32, second: f32) -> f32 {
        self.stage.downsample(first, second)
    }
}

impl Oversampler<1> {
    /// Solo 2×: sube una muestra y devuelve el par `(par, impar)` a doble tasa, para procesar
    /// un bloque entero a la tasa alta entre [`Self::upsample`] y [`Self::downsample`] (en vez de
    /// muestra a muestra con [`Self::process`]). No mezcles ambas formas en la misma instancia.
    #[inline]
    pub fn upsample(&mut self, x: f32) -> (f32, f32) {
        self.stages[0].upsample(x)
    }

    /// Solo 2×: baja el par `(par, impar)` a la tasa original.
    #[inline]
    pub fn downsample(&mut self, even: f32, odd: f32) -> f32 {
        self.stages[0].downsample(even, odd)
    }
}

/// Factor de sobremuestreo elegible en tiempo de ejecución (ajuste global del DAW).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum OversampleFactor {
    /// Sin sobremuestreo: latencia 0, mínimo coste de CPU.
    Off = 0,
    /// 2×: suficiente para casi toda la saturación.
    #[default]
    X2 = 1,
    /// 4×: más limpio con distorsión fuerte.
    X4 = 2,
    /// 8×: máxima calidad, para renderizado.
    X8 = 3,
}

impl OversampleFactor {
    /// Convierte un valor guardado (0..=3); lo desconocido cae en el valor por defecto.
    #[must_use]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Off,
            2 => Self::X4,
            3 => Self::X8,
            _ => Self::X2,
        }
    }

    /// Multiplicador de la tasa (1, 2, 4 u 8).
    #[must_use]
    pub const fn multiplier(self) -> usize {
        1 << (self as usize)
    }

    /// Latencia de ida y vuelta en muestras base, redondeada al entero más cercano
    /// (0, 31, 39, 42). Es lo que declara el efecto y lo que retrasa su señal seca.
    #[must_use]
    pub const fn latency_samples(self) -> usize {
        match self {
            Self::Off => 0,
            Self::X2 => 31,
            Self::X4 => 39,
            Self::X8 => 42,
        }
    }
}

/// Sobremuestreador de factor variable: tiene preasignados 2×, 4× y 8× y activa el que toque.
/// Cambiar de factor reinicia su estado (un chasquido único, solo al cambiar el ajuste).
#[derive(Debug, Clone)]
pub struct DynOversampler {
    factor: OversampleFactor,
    /// Una sola cascada de 3 etapas; el factor usa las `n` primeras (2×: 1, 4×: 2, 8×: 3),
    /// idénticas a las de `Oversampler<n>`.
    stages: [HalfbandStage; 3],
}

impl Default for DynOversampler {
    fn default() -> Self {
        Self {
            factor: OversampleFactor::default(),
            stages: core::array::from_fn(|j| {
                HalfbandStage::new(if j == 0 { FIRST_K } else { NEXT_K })
            }),
        }
    }
}

impl DynOversampler {
    /// Con factor inicial explícito (las voces nacen en `Off`, el drive en 2×).
    #[must_use]
    pub fn with_factor(factor: OversampleFactor) -> Self {
        let mut os = Self::default();
        os.set_factor(factor);
        os
    }

    /// Factor activo.
    #[must_use]
    pub fn factor(&self) -> OversampleFactor {
        self.factor
    }

    /// Cambia de factor; devuelve `true` si cambió (el llamador ajusta su latencia).
    pub fn set_factor(&mut self, factor: OversampleFactor) -> bool {
        if factor == self.factor {
            return false;
        }
        self.factor = factor;
        self.reset();
        true
    }

    /// Latencia actual en muestras base.
    #[must_use]
    pub fn latency_samples(&self) -> usize {
        self.factor.latency_samples()
    }

    /// Borra el estado de todos los filtros.
    pub fn reset(&mut self) {
        for s in &mut self.stages {
            s.reset();
        }
    }

    /// Sube una muestra a `factor().multiplier()` muestras a tasa alta (`out` de ese largo).
    #[inline]
    pub fn upsample_into(&mut self, x: f32, out: &mut [f32]) {
        match self.factor {
            OversampleFactor::Off => out[0] = x,
            OversampleFactor::X2 => up_into(&mut self.stages[..1], x, out),
            OversampleFactor::X4 => up_into(&mut self.stages[..2], x, out),
            OversampleFactor::X8 => up_into(&mut self.stages[..3], x, out),
        }
    }

    /// Baja `factor().multiplier()` muestras a tasa alta a una a tasa base.
    #[inline]
    pub fn downsample_from(&mut self, hi: &[f32]) -> f32 {
        match self.factor {
            OversampleFactor::Off => hi[0],
            OversampleFactor::X2 => down_from(&mut self.stages[..1], hi),
            OversampleFactor::X4 => down_from(&mut self.stages[..2], hi),
            OversampleFactor::X8 => down_from(&mut self.stages[..3], hi),
        }
    }

    /// Procesa una muestra con `f` a la tasa alta (o a la base si está apagado).
    #[inline]
    pub fn process(&mut self, x: f32, mut f: impl FnMut(f32) -> f32) -> f32 {
        match self.factor {
            OversampleFactor::Off => f(x),
            OversampleFactor::X2 => run(&mut self.stages[..1], x, &mut f),
            OversampleFactor::X4 => run(&mut self.stages[..2], x, &mut f),
            OversampleFactor::X8 => run(&mut self.stages[..3], x, &mut f),
        }
    }
}

/// Retardo corto de latencia variable (0..=`MAX`) para alinear la señal seca con la ruta
/// sobremuestreada. Sin asignaciones.
#[derive(Debug, Clone)]
pub struct AlignDelay {
    buf: [f32; Self::LEN],
    pos: usize,
}

impl Default for AlignDelay {
    fn default() -> Self {
        Self {
            buf: [0.0; Self::LEN],
            pos: 0,
        }
    }
}

impl AlignDelay {
    /// Retardo máximo en muestras (el de 8×).
    pub const MAX: usize = 42;
    const LEN: usize = Self::MAX + 1;

    /// Vacía el anillo.
    pub fn reset(&mut self) {
        self.buf = [0.0; Self::LEN];
        self.pos = 0;
    }

    /// Mete `x` y devuelve la muestra de hace `delay` pasos (`delay` se recorta a `MAX`).
    #[inline]
    pub fn tick(&mut self, x: f32, delay: usize) -> f32 {
        let delay = delay.min(Self::MAX);
        self.buf[self.pos] = x;
        let read = (self.pos + Self::LEN - delay) % Self::LEN;
        self.pos = (self.pos + 1) % Self::LEN;
        self.buf[read]
    }
}
