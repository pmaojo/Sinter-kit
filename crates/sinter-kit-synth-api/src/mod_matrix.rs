//! Matriz de modulación de capacidad fija, reutilizable por cualquier `SynthEngine`.
//!
//! Desacopla el enrutamiento fuente→destino de la propiedad de las fuentes (LFOs,
//! envolventes...): la matriz solo guarda las rutas activas. El motor que la usa
//! resuelve el valor de cada [`ModSource`] y aplica el resultado a sus propios
//! parámetros mediante closures, sin ninguna asignación de memoria en el hilo de audio.
//!
//! # Ejemplo
//!
//! ```
//! use sinter_kit_synth_api::mod_matrix::{ModMatrix, ModRoute, ModSource};
//!
//! #[derive(Debug, Clone, Copy, PartialEq)]
//! enum Dest {
//!     Pitch,
//!     FilterCutoff,
//! }
//!
//! let mut matrix: ModMatrix<Dest, 4> = ModMatrix::new();
//! matrix.add_route(ModRoute::new(ModSource::Lfo(0), Dest::Pitch, 0.05));
//! matrix.add_route(ModRoute::new(ModSource::Envelope(0), Dest::FilterCutoff, 4000.0));
//!
//! let mut pitch_offset = 0.0_f32;
//! let mut cutoff_offset = 0.0_f32;
//! matrix.resolve(
//!     |source| match source {
//!         ModSource::Lfo(_) => 0.5,
//!         ModSource::Envelope(_) => 0.8,
//!         _ => 0.0,
//!     },
//!     |dest, value| match dest {
//!         Dest::Pitch => pitch_offset += value,
//!         Dest::FilterCutoff => cutoff_offset += value,
//!     },
//! );
//! assert!((pitch_offset - 0.025).abs() < 1e-6);
//! assert!((cutoff_offset - 3200.0).abs() < 1e-3);
//! ```

/// Fuente de una ruta de modulación.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModSource {
    /// Salida de un LFO libre, identificado por índice (0..N) dentro del motor.
    Lfo(u8),
    /// Salida de una envolvente, identificada por índice (0..N) dentro del motor.
    Envelope(u8),
    /// Velocidad de la nota que disparó la voz (0.0..1.0).
    Velocity,
    /// Presión de aftertouch del pad/tecla (0.0..1.0).
    Aftertouch,
    /// Posición de la rueda de modulación (0.0..1.0).
    ModWheel,
    /// Seguimiento de teclado de la nota: `(nota - 60) / 60`, aprox. `-1.0..+1.0`.
    KeyTrack,
    /// Valor constante fijo, útil como offset/bias.
    Constant(f32),
}

/// Número de rutas configurables por el usuario en los motores sustractivos.
pub const USER_MOD_SLOTS: usize = 4;

/// Etiquetas de las fuentes del selector "Mod N Source" (el índice 0 es "Off").
pub const USER_MOD_SOURCE_LABELS: [&str; 9] = [
    "Off",
    "LFO 1",
    "LFO 2",
    "Filter Env",
    "Pitch Env",
    "Velocity",
    "Aftertouch",
    "Mod Wheel",
    "Key Track",
];

/// Traduce el índice del selector "Mod N Source" a su [`ModSource`] (`None` = Off o inválido).
///
/// Convención de los motores: `Lfo(0)` = LFO 1 de la voz, `Lfo(1)` = LFO 2 global,
/// `Envelope(0)` = envolvente de filtro, `Envelope(1)` = envolvente de tono.
#[must_use]
pub const fn user_mod_source(index: u8) -> Option<ModSource> {
    match index {
        1 => Some(ModSource::Lfo(0)),
        2 => Some(ModSource::Lfo(1)),
        3 => Some(ModSource::Envelope(0)),
        4 => Some(ModSource::Envelope(1)),
        5 => Some(ModSource::Velocity),
        6 => Some(ModSource::Aftertouch),
        7 => Some(ModSource::ModWheel),
        8 => Some(ModSource::KeyTrack),
        _ => None,
    }
}

/// Configuración cruda de una ruta de usuario tal y como la guardan los parámetros del motor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UserModSlot {
    /// Índice de fuente (0 = Off), ver [`USER_MOD_SOURCE_LABELS`].
    pub source: u8,
    /// Índice de destino propio del motor (0 = Off).
    pub dest: u8,
    /// Cantidad bipolar `-1.0..=+1.0`.
    pub amount: f32,
}

impl UserModSlot {
    /// Ranura vacía (sin efecto).
    pub const OFF: Self = Self {
        source: 0,
        dest: 0,
        amount: 0.0,
    };
}

/// Reconstruye `matrix` a partir de las ranuras; `dest_of` convierte el índice de destino del
/// motor (≥ 1) en su `enum`. Sin asignaciones: la matriz es de capacidad fija.
pub fn rebuild_user_matrix<D: Copy>(
    matrix: &mut ModMatrix<D, USER_MOD_SLOTS>,
    slots: &[UserModSlot; USER_MOD_SLOTS],
    dest_of: impl Fn(u8) -> Option<D>,
) {
    matrix.clear();
    for slot in slots {
        if let (Some(src), Some(dest)) = (user_mod_source(slot.source), dest_of(slot.dest)) {
            if slot.amount != 0.0 {
                matrix.add_route(ModRoute::new(src, dest, slot.amount));
            }
        }
    }
}

/// Una ruta individual de la matriz: fuente de modulación, destino y profundidad.
#[derive(Debug, Clone, Copy)]
pub struct ModRoute<D> {
    /// Fuente de la modulación.
    pub source: ModSource,
    /// Parámetro de destino, definido por el motor que usa la matriz.
    pub destination: D,
    /// Profundidad aplicada: `valor_final = valor_fuente * depth`.
    pub depth: f32,
    /// Si `false`, la ruta se ignora en `resolve` sin eliminarla de la matriz.
    pub enabled: bool,
}

impl<D> ModRoute<D> {
    /// Crea una ruta activa (`enabled = true`) con la profundidad especificada.
    #[must_use]
    pub const fn new(source: ModSource, destination: D, depth: f32) -> Self {
        Self {
            source,
            destination,
            depth,
            enabled: true,
        }
    }
}

/// Matriz de modulación de capacidad fija `SLOTS`, sin asignación dinámica.
///
/// `D` enumera los parámetros modulables del motor que la utiliza (normalmente un
/// `enum` propio del motor, ej. `FmModDest::OperatorLevel(u8)`).
#[derive(Debug, Clone)]
pub struct ModMatrix<D, const SLOTS: usize> {
    routes: [Option<ModRoute<D>>; SLOTS],
}

impl<D: Copy, const SLOTS: usize> ModMatrix<D, SLOTS> {
    /// Crea una matriz vacía.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            routes: [None; SLOTS],
        }
    }

    /// Añade una ruta en el primer slot libre. Devuelve `false` si la matriz está llena.
    pub fn add_route(&mut self, route: ModRoute<D>) -> bool {
        for slot in &mut self.routes {
            if slot.is_none() {
                *slot = Some(route);
                return true;
            }
        }
        false
    }

    /// Elimina todas las rutas registradas.
    pub const fn clear(&mut self) {
        self.routes = [None; SLOTS];
    }

    /// Número de rutas actualmente registradas (habilitadas o no).
    #[must_use]
    pub fn route_count(&self) -> usize {
        self.routes.iter().filter(|r| r.is_some()).count()
    }

    /// Resuelve todas las rutas habilitadas: para cada una, obtiene el valor de su
    /// fuente mediante `source_lookup`, lo multiplica por `depth` y entrega el
    /// resultado a `apply(destination, value)`. No asigna memoria.
    pub fn resolve(
        &self,
        mut source_lookup: impl FnMut(ModSource) -> f32,
        mut apply: impl FnMut(D, f32),
    ) {
        for route in self.routes.iter().flatten() {
            if !route.enabled {
                continue;
            }
            let value = source_lookup(route.source) * route.depth;
            apply(route.destination, value);
        }
    }
}

impl<D: Copy, const SLOTS: usize> Default for ModMatrix<D, SLOTS> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
