//! Parámetro flotante atómico libre de bloqueos.
//!
//! Implementación de `AtomicF32` sin dependencias externas basada en `AtomicU32`
//! estándar y transmutación de bits IEEE 754 de `f32` mediante `to_bits()` / `from_bits()`.
//!
//! Esto permite que el hilo de la GUI escriba parámetros continuos (volumen, paneo, cutoff)
//! y el hilo de audio los lea en cada frame con `Ordering::Relaxed`, sin primitivas bloqueantes.

use core::fmt;
use core::sync::atomic::{AtomicU32, Ordering};

/// Parámetro flotante de 32 bits con acceso atómico libre de bloqueos.
///
/// Diseñado para compartir valores continuos entre el hilo de la GUI y el hilo de audio
/// sin contención. Internamente almacena la representación binaria IEEE 754 del `f32`
/// en un `AtomicU32`.
///
/// # Garantías de Seguridad en Tiempo Real
/// - Todas las operaciones (`load`, `store`) son libres de bloqueos y libres de espera (*lock-free & wait-free*).
/// - No realizan asignaciones dinámicas en el heap ni llamadas al sistema.
/// - El ordenamiento `Relaxed` es suficiente para parámetros de audio donde la coherencia
///   eventual entre hilos es imperceptible acústicamente.
///
/// # Ejemplo
/// ```
/// use sinter_kit_synth_api::AtomicF32;
///
/// let volume = AtomicF32::new(0.75);
///
/// // Hilo GUI: actualiza el volumen
/// volume.store(0.5);
///
/// // Hilo Audio: lee el volumen actual
/// let current = volume.load();
/// assert_eq!(current, 0.5);
/// ```
#[repr(transparent)]
pub struct AtomicF32 {
    bits: AtomicU32,
}

impl AtomicF32 {
    /// Crea un nuevo `AtomicF32` con el valor inicial especificado.
    #[inline]
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self {
            bits: AtomicU32::new(value.to_bits()),
        }
    }

    /// Lee el valor actual con ordenamiento relajado (`Relaxed`).
    #[inline]
    #[must_use]
    pub fn load(&self) -> f32 {
        f32::from_bits(self.bits.load(Ordering::Relaxed))
    }

    /// Almacena un nuevo valor con ordenamiento relajado (`Relaxed`).
    #[inline]
    pub fn store(&self, value: f32) {
        self.bits.store(value.to_bits(), Ordering::Relaxed);
    }

    /// Lee el valor actual sanitizado: si es NaN o infinito, devuelve `fallback`.
    ///
    /// Esta función protege el pipeline DSP contra contaminación por NaN/Inf.
    #[inline]
    #[must_use]
    pub fn load_finite(&self, fallback: f32) -> f32 {
        let val = self.load();
        if val.is_finite() {
            val
        } else {
            fallback
        }
    }

    /// Almacena un valor acotándolo estrictamente entre `min` y `max`.
    /// Si el valor es NaN, almacena `min`.
    #[inline]
    pub fn store_clamped(&self, value: f32, min: f32, max: f32) {
        let sanitized = if value.is_nan() {
            min
        } else {
            value.clamp(min, max)
        };
        self.store(sanitized);
    }

    /// Lee el valor actual con un ordenamiento de memoria específico.
    #[inline]
    #[must_use]
    pub fn load_with(&self, ordering: Ordering) -> f32 {
        f32::from_bits(self.bits.load(ordering))
    }

    /// Almacena un valor con un ordenamiento de memoria específico.
    #[inline]
    pub fn store_with(&self, value: f32, ordering: Ordering) {
        self.bits.store(value.to_bits(), ordering);
    }

    /// Intercambia atómicamente el valor almacenado por uno nuevo,
    /// devolviendo el valor anterior.
    #[inline]
    pub fn swap(&self, value: f32) -> f32 {
        f32::from_bits(self.bits.swap(value.to_bits(), Ordering::Relaxed))
    }

    /// Suma atómicamente un valor en coma flotante utilizando un bucle CAS (*Compare-And-Swap*).
    /// Devuelve el valor previo.
    #[inline]
    pub fn fetch_add(&self, val: f32, ordering: Ordering) -> f32 {
        let mut current_bits = self.bits.load(Ordering::Relaxed);
        loop {
            let current_val = f32::from_bits(current_bits);
            let new_val = current_val + val;
            let new_bits = new_val.to_bits();
            match self.bits.compare_exchange_weak(
                current_bits,
                new_bits,
                ordering,
                Ordering::Relaxed,
            ) {
                Ok(_) => return current_val,
                Err(actual) => current_bits = actual,
            }
        }
    }

    /// Actualiza atómicamente el valor aplicando una función arbitraria.
    #[inline]
    pub fn fetch_update<F>(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        mut f: F,
    ) -> Result<f32, f32>
    where
        F: FnMut(f32) -> Option<f32>,
    {
        let mut prev = self.bits.load(fetch_order);
        while let Some(next_val) = f(f32::from_bits(prev)) {
            match self
                .bits
                .compare_exchange_weak(prev, next_val.to_bits(), set_order, fetch_order)
            {
                Ok(_) => return Ok(f32::from_bits(prev)),
                Err(actual) => prev = actual,
            }
        }
        Err(f32::from_bits(prev))
    }
}

impl Default for AtomicF32 {
    fn default() -> Self {
        Self::new(0.0)
    }
}

impl Clone for AtomicF32 {
    fn clone(&self) -> Self {
        Self::new(self.load())
    }
}

impl From<f32> for AtomicF32 {
    fn from(val: f32) -> Self {
        Self::new(val)
    }
}

impl PartialEq for AtomicF32 {
    fn eq(&self, other: &Self) -> bool {
        self.load().to_bits() == other.load().to_bits()
    }
}

impl fmt::Debug for AtomicF32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("AtomicF32").field(&self.load()).finish()
    }
}

impl fmt::Display for AtomicF32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.load())
    }
}

#[cfg(test)]
mod tests;
