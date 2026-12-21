//! Tipos de mensaje y telemetría del App Kernel.

use crate::binding::ParamOrigin;
use sinter_kit_logic::TransportState;

/// Comandos de control que cualquier carcasa (wgpu, web, React, TUI, MCP)
/// envía al núcleo de la aplicación.
#[derive(Debug, Clone, PartialEq)]
pub enum AppCommand {
    SetParam {
        id: String,
        value: f32,
        origin: ParamOrigin,
    },
    BeginGesture {
        id: String,
    },
    EndGesture {
        id: String,
    },
    NoteOn {
        device: String,
        note: u8,
        velocity: f32,
    },
    NoteOff {
        device: String,
        note: u8,
    },
    Play,
    Stop,
    SetTempo(f64),
    Undo,
    Redo,
    PointerDown {
        x: f32,
        y: f32,
        now_ms: u64,
    },
    PointerMove {
        x: f32,
        y: f32,
        fine: bool,
    },
    PointerUp,
}

/// Eventos que el núcleo emite hacia la carcasa/UI tras procesar comandos.
#[derive(Debug, Clone, PartialEq)]
pub enum UiEvent {
    ParamChanged {
        id: String,
        value: f32,
        origin: ParamOrigin,
    },
    TransportChanged(TransportState),
    TempoChanged(f64),
    ProjectLoaded,
}

/// Telemetría estéreo agregada del último bloque procesado.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AudioTelemetry {
    pub peak_l: f32,
    pub peak_r: f32,
    pub rms_l: f32,
    pub rms_r: f32,
}
