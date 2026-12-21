//! Tipos de error del App Kernel de Sinter Kit.

use std::fmt;

/// Error de construcción o ejecución del kernel de aplicación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    /// Fallo al cargar panel, tema o manifiesto.
    Config(String),
    /// Parámetro o binding no registrado.
    UnknownParam(String),
    /// Instrumento o efecto no registrado en el catálogo.
    UnknownDevice(String),
    /// Error de persistencia o serialización de proyecto.
    Persistence(String),
    /// Capacidad requerida por un comando no instalada mediante provider.
    MissingCapability(&'static str),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(msg) => write!(f, "configuración inválida: {msg}"),
            Self::UnknownParam(id) => write!(f, "parámetro desconocido: {id}"),
            Self::UnknownDevice(id) => write!(f, "dispositivo desconocido: {id}"),
            Self::Persistence(msg) => write!(f, "error de persistencia: {msg}"),
            Self::MissingCapability(cap) => write!(f, "capacidad no registrada: {cap}"),
        }
    }
}

impl std::error::Error for AppError {}
