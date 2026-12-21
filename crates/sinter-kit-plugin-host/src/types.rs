//! Tipos y contratos base para alojar plugins de terceros (CLAP/VST3).

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};

/// Formato binario del plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginFormat {
    Clap,
    Vst3,
}

impl PluginFormat {
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Clap => "clap",
            Self::Vst3 => "vst3",
        }
    }
}

/// Categoría funcional del plugin dentro del mezclador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginCategory {
    Instrument,
    Effect,
    Analyzer,
}

/// Metadatos de un plugin descubierto al escanear un bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginDescriptor {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub format: PluginFormat,
    pub category: PluginCategory,
    pub path: PathBuf,
}

/// Parámetro expuesto por una instancia de plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginParamInfo {
    pub id: u32,
    pub name: String,
    pub default: f32,
    pub min: f32,
    pub max: f32,
}

/// Errores del subsistema de hosting de plugins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginError {
    Quarantined { path: PathBuf, reason: String },
    PreflightFailed { path: PathBuf, reason: String },
    BackendMissing(PluginFormat),
    NotFound(String),
    LoadFailed(String),
    Io(String),
}

impl fmt::Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Quarantined { path, reason } => {
                write!(f, "plugin en cuarentena ({}): {reason}", path.display())
            }
            Self::PreflightFailed { path, reason } => {
                write!(f, "preflight fallido ({}): {reason}", path.display())
            }
            Self::BackendMissing(fmt) => write!(f, "sin backend registrado para {fmt:?}"),
            Self::NotFound(id) => write!(f, "plugin no encontrado: {id}"),
            Self::LoadFailed(msg) => write!(f, "fallo al cargar plugin: {msg}"),
            Self::Io(msg) => write!(f, "error de E/S en plugin-host: {msg}"),
        }
    }
}

impl std::error::Error for PluginError {}

/// Instancia cargada de un plugin (instrumento o efecto).
pub trait HostedPlugin: Send {
    fn descriptor(&self) -> &PluginDescriptor;
    fn prepare(&mut self, sample_rate: f32, max_block_size: usize);
    /// Procesa audio estéreo in-place. Para instrumentos, `left`/`right`
    /// llegan con silencio o mezcla previa; el sandbox se encarga del aislamiento.
    fn process_audio(&mut self, left: &mut [f32], right: &mut [f32]) -> Result<(), String>;
    fn note_on(&mut self, _note: u8, _velocity: f32) {}
    fn note_off(&mut self, _note: u8) {}
    fn params(&self) -> &[PluginParamInfo] {
        &[]
    }
    fn set_param(&mut self, _id: u32, _value: f32) {}
    fn latency_samples(&self) -> usize {
        0
    }
    fn save_state(&self) -> Vec<u8> {
        Vec::new()
    }
    fn load_state(&mut self, _bytes: &[u8]) -> Result<(), String> {
        Ok(())
    }
    fn reset(&mut self) {}
}

/// Backend enchufable por formato (`Clap` o `Vst3`).
pub trait PluginBackend: Send + Sync {
    fn format(&self) -> PluginFormat;
    fn scan(&self, path: &Path) -> Result<Vec<PluginDescriptor>, PluginError>;
    fn instantiate(
        &self,
        descriptor: &PluginDescriptor,
    ) -> Result<Box<dyn HostedPlugin>, PluginError>;
}
