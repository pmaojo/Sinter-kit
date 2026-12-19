//! Comandos de carga masiva de datos PCM (Sample Import / Chop Mode) hacia un
//! [`crate::SynthEngine`], transportados por un canal SPSC dedicado y separado del canal
//! de eventos en tiempo real ([`crate::EngineEvent`]).
//!
//! # Nota de Tiempo Real
//! A diferencia de `EngineEvent` (que es `Copy` y nunca asigna memoria), estos comandos
//! transportan buffers PCM completos (`Vec<f32>`) y por tanto SÍ pueden reservar o liberar
//! memoria al consumirse. Están pensados para una cadencia extremadamente baja — una acción
//! manual disparada por el usuario desde la GUI (importar un `.WAV`, mapear un Chop a los 16
//! pads) — nunca por cada muestra de audio. El propio decodificado de archivo (E/S real)
//! **debe** ocurrir en el hilo de la GUI antes de construir el comando; el hilo de audio solo
//! copia los buffers ya decodificados a sus estructuras internas.

/// Comando de carga de muestras PCM ya decodificadas, dirigido a un pad (0..15) por
/// convención de edición del control-plane.
#[derive(Debug, Clone)]
pub enum SampleLoadCommand {
    /// Carga un buffer PCM estéreo ya decodificado (ej. desde un `.WAV` importado) y lo
    /// asigna a la capa indicada de un pad.
    LoadToPad {
        /// Identificador de pad (0..15).
        pad_id: u8,
        /// Capa destino dentro del pad (0..3).
        layer_idx: u8,
        /// Nombre legible de la muestra.
        name: String,
        /// Canal izquierdo.
        data_l: Vec<f32>,
        /// Canal derecho.
        data_r: Vec<f32>,
        /// Frecuencia de muestreo del buffer.
        sample_rate: f32,
    },
    /// Mapea una lista de rebanadas (Chop Mode) ya calculadas y recortadas a pads
    /// consecutivos a partir de `start_pad`.
    ChopAndLoad {
        /// Primer pad destino (0..15); las rebanadas siguientes ocupan los pads consecutivos.
        start_pad: u8,
        /// Prefijo de nombre para cada pad mapeado (ej. "Chop" → "Chop 1", "Chop 2", ...).
        name_prefix: String,
        /// Rebanadas ya recortadas del buffer origen, en orden `(canal L, canal R)`.
        slices: Vec<(Vec<f32>, Vec<f32>)>,
        /// Frecuencia de muestreo compartida por todas las rebanadas.
        sample_rate: f32,
    },
    /// Carga un kit completo de 16 pads atómicamente al DrumSampler.
    LoadKit {
        /// Lista de 16 pads con `(nombre, data_l, data_r, choke_group)`.
        pads: Vec<(String, Vec<f32>, Vec<f32>, u8)>,
        /// Frecuencia de muestreo de las muestras.
        sample_rate: f32,
    },
}
