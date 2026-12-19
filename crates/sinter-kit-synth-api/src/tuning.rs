//! Referencia de afinación global (A4) compartida por todos los motores.
//!
//! # Por qué existe
//! Cada motor calculaba su frecuencia con el literal `440.0 * 2^((nota - 69) / 12)` repetido en
//! una docena de crates, así que el evento de afinación del host -- definido en [`crate::event`] desde
//! el primer día y expuesto por Tauri y por el servidor MCP -- no tenía absolutamente nada
//! detrás: nadie lo consumía y no existía ningún punto donde aplicarlo sin tocar los 12 motores
//! a la vez con un parámetro nuevo por motor.
//!
//! Aquí la referencia vive en un único `AtomicU32` de proceso y [`midi_to_freq`] es la conversión
//! que todos usan. Cambiar la afinación master es una escritura atómica; todos los motores la
//! ven en su siguiente nota.
//!
//! # Seguridad en tiempo real (AGENTS.md §1)
//! La lectura es un `Ordering::Relaxed` sobre un atómico: no bloquea, no asigna y no puede entrar
//! en pánico, así que es válida en el callback de audio -- las restricciones de §1 prohíben
//! locks y asignaciones, no estado atómico compartido (el propio crate ya usa `AtomicF32` para
//! la telemetría audio -> control). Es estado global de proceso a conciencia: la afinación de
//! concierto es una propiedad del instrumento entero, no de una instancia de motor, y pasarla
//! por parámetro obligaría a que cada motor la duplicase y a mantener 12 copias en sincronía.

#[cfg(feature = "std")]
use core::sync::atomic::{AtomicBool, AtomicU64};
use core::sync::atomic::{AtomicU32, Ordering};

/// Afinación por defecto: La4 = 440 Hz (afinación de concierto ISO 16).
pub const DEFAULT_MASTER_TUNE_HZ: f32 = 440.0;

/// Límites que acepta [`set_master_tune_hz`], los mismos que documenta
/// el evento de afinación del host y que ofrece el panel global del host.
pub const MIN_MASTER_TUNE_HZ: f32 = 435.0;
/// Extremo superior del rango de afinación aceptado (ver [`MIN_MASTER_TUNE_HZ`]).
pub const MAX_MASTER_TUNE_HZ: f32 = 445.0;

/// Tempo maestro por defecto en BPM (sincronía de retardos internos y LFOs de motores).
pub const DEFAULT_MASTER_BPM: f32 = 120.0;
/// Tempo maestro mínimo aceptado en BPM.
pub const MIN_MASTER_BPM: f32 = 30.0;
/// Tempo maestro máximo aceptado en BPM.
pub const MAX_MASTER_BPM: f32 = 300.0;

/// Bits del `f32` de la afinación actual (un `AtomicF32` no existe en `std`; el patrón
/// `to_bits`/`from_bits` es el mismo que usa `crate::atomic_f32`).
static MASTER_TUNE_BITS: AtomicU32 = AtomicU32::new(DEFAULT_MASTER_TUNE_HZ.to_bits());
/// Bits del `f32` del tempo maestro actual en BPM.
static MASTER_BPM_BITS: AtomicU32 = AtomicU32::new(DEFAULT_MASTER_BPM.to_bits());

/// Fija la afinación de referencia de La4 en Hz, recortada al rango válido. Llamable desde
/// cualquier hilo; la ve el siguiente `midi_to_freq` de cualquier motor.
#[inline]
pub fn set_master_tune_hz(freq_hz: f32) {
    let clamped = if freq_hz.is_finite() {
        freq_hz.clamp(MIN_MASTER_TUNE_HZ, MAX_MASTER_TUNE_HZ)
    } else {
        DEFAULT_MASTER_TUNE_HZ
    };
    MASTER_TUNE_BITS.store(clamped.to_bits(), Ordering::Relaxed);
}

/// Afinación de referencia de La4 en Hz.
#[inline]
#[must_use]
pub fn master_tune_hz() -> f32 {
    f32::from_bits(MASTER_TUNE_BITS.load(Ordering::Relaxed))
}

/// Fija el tempo maestro global en BPM, recortado a `30.0..=300.0`. Llamable desde cualquier
/// hilo; lo leen sin bloqueo los retardos internos de los sintetizadores (p. ej. `an instrument crate`).
#[inline]
pub fn set_master_bpm(bpm: f32) {
    let clamped = if bpm.is_finite() {
        bpm.clamp(MIN_MASTER_BPM, MAX_MASTER_BPM)
    } else {
        DEFAULT_MASTER_BPM
    };
    MASTER_BPM_BITS.store(clamped.to_bits(), Ordering::Relaxed);
}

/// Tempo maestro global actual en BPM.
#[inline]
#[must_use]
pub fn master_bpm() -> f32 {
    f32::from_bits(MASTER_BPM_BITS.load(Ordering::Relaxed))
}

/// Instantánea lock-free del transporte del host para plugins VST3/CLAP y motores.
#[cfg(feature = "std")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostTransport {
    /// Whether the host transport is currently playing.
    pub playing: bool,
    /// Current host tempo in BPM.
    pub bpm: f32,
    /// Current musical position in quarter-note beats.
    pub beat_pos: f64,
    /// Current audio sample position.
    pub sample_pos: u64,
    /// Active audio sample rate in Hz.
    pub sample_rate: f32,
    /// Time signature numerator (e.g. `4`).
    pub time_sig_num: u8,
    /// Time signature denominator (e.g. `4`).
    pub time_sig_den: u8,
}

#[cfg(feature = "std")]
static HOST_PLAYING: AtomicBool = AtomicBool::new(false);
#[cfg(feature = "std")]
static HOST_BEAT_BITS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "std")]
static HOST_SAMPLE_POS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "std")]
static HOST_SR_BITS: AtomicU32 = AtomicU32::new(44100.0_f32.to_bits());
#[cfg(feature = "std")]
static HOST_TIME_SIG: AtomicU32 = AtomicU32::new((4 << 8) | 4);

/// Publica el estado de transporte del host desde el hilo de audio sin bloquear ni asignar.
#[cfg(feature = "std")]
#[inline]
pub fn set_host_transport(t: HostTransport) {
    set_master_bpm(t.bpm);
    HOST_PLAYING.store(t.playing, Ordering::Relaxed);
    HOST_BEAT_BITS.store(t.beat_pos.to_bits(), Ordering::Relaxed);
    HOST_SAMPLE_POS.store(t.sample_pos, Ordering::Relaxed);
    HOST_SR_BITS.store(t.sample_rate.max(1.0).to_bits(), Ordering::Relaxed);
    let packed_sig = (u32::from(t.time_sig_num.max(1)) << 8) | u32::from(t.time_sig_den.max(1));
    HOST_TIME_SIG.store(packed_sig, Ordering::Relaxed);
}

/// Lee el estado actual de transporte del host (lock-free, seguro en el callback de audio).
#[cfg(feature = "std")]
#[inline]
#[must_use]
pub fn host_transport() -> HostTransport {
    let packed_sig = HOST_TIME_SIG.load(Ordering::Relaxed);
    HostTransport {
        playing: HOST_PLAYING.load(Ordering::Relaxed),
        bpm: master_bpm(),
        beat_pos: f64::from_bits(HOST_BEAT_BITS.load(Ordering::Relaxed)),
        sample_pos: HOST_SAMPLE_POS.load(Ordering::Relaxed),
        sample_rate: f32::from_bits(HOST_SR_BITS.load(Ordering::Relaxed)),
        time_sig_num: ((packed_sig >> 8) & 0xFF) as u8,
        time_sig_den: (packed_sig & 0xFF) as u8,
    }
}

/// Frecuencia en Hz de una nota MIDI, respetando la afinación master actual.
///
/// Sustituye al literal `440.0 * 2^((nota - 69) / 12)` que cada motor llevaba por su cuenta:
/// llamar aquí es lo que hace que el evento de afinación del host afine el instrumento entero.
#[inline]
#[must_use]
pub fn midi_to_freq(note: f32) -> f32 {
    master_tune_hz() * crate::math::powf(2.0_f32, (note - 69.0) / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un solo test para todo el módulo: el estado es global de proceso, así que dos tests que
    /// escribiesen la afinación a la vez se pisarían entre ellos (los tests de un binario
    /// corren en hilos paralelos por defecto).
    #[test]
    fn master_tune_moves_every_note_and_clamps_out_of_range() {
        set_master_tune_hz(DEFAULT_MASTER_TUNE_HZ);
        assert!((midi_to_freq(69.0) - 440.0).abs() < 1e-3);
        assert!((midi_to_freq(57.0) - 220.0).abs() < 1e-3);

        set_master_tune_hz(442.0);
        assert!((midi_to_freq(69.0) - 442.0).abs() < 1e-3);
        assert!((midi_to_freq(81.0) - 884.0).abs() < 1e-2);

        // Fuera de rango y valores no finitos no pueden dejar el instrumento desafinado.
        set_master_tune_hz(1000.0);
        assert!((master_tune_hz() - MAX_MASTER_TUNE_HZ).abs() < 1e-3);
        set_master_tune_hz(f32::NAN);
        assert!((master_tune_hz() - DEFAULT_MASTER_TUNE_HZ).abs() < 1e-3);

        set_master_tune_hz(DEFAULT_MASTER_TUNE_HZ);
    }
}
