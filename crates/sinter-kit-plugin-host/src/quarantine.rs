//! Cuarentena persistente de plugins que han fallado en `preflight` o
//! provocado un fallo en ejecución. Si el binario cambia de `mtime`, la
//! entrada caduca automáticamente para permitir reintentar tras una
//! actualización del plugin.

use crate::types::PluginError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantineEntry {
    pub reason: String,
    /// Marca de tiempo de modificación del bundle en segundos Unix (0 si no disponible).
    pub mtime_secs: u64,
}

/// Registro persistente de plugins marcados como inestables.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Quarantine {
    entries: BTreeMap<String, QuarantineEntry>,
}

impl Quarantine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Carga desde disco; si el fichero no existe devuelve una cuarentena vacía.
    pub fn load(file: &Path) -> Result<Self, PluginError> {
        if !file.is_file() {
            return Ok(Self::new());
        }
        let raw = fs::read_to_string(file).map_err(|e| PluginError::Io(e.to_string()))?;
        serde_json::from_str(&raw).map_err(|e| PluginError::Io(e.to_string()))
    }

    /// Guarda la cuarentena en JSON legible.
    pub fn save(&self, file: &Path) -> Result<(), PluginError> {
        if let Some(parent) = file.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| PluginError::Io(e.to_string()))?;
            }
        }
        let json =
            serde_json::to_string_pretty(self).map_err(|e| PluginError::Io(e.to_string()))?;
        fs::write(file, json).map_err(|e| PluginError::Io(e.to_string()))
    }

    /// Devuelve la razón si el plugin sigue en cuarentena para su `mtime` actual.
    #[must_use]
    pub fn reason(&self, plugin_path: &Path) -> Option<&str> {
        let key = key_for(plugin_path);
        let entry = self.entries.get(&key)?;
        let current = path_mtime_secs(plugin_path);
        if entry.mtime_secs != 0 && current != 0 && current != entry.mtime_secs {
            return None;
        }
        Some(entry.reason.as_str())
    }

    #[must_use]
    pub fn is_quarantined(&self, plugin_path: &Path) -> bool {
        self.reason(plugin_path).is_some()
    }

    pub fn record_failure(&mut self, plugin_path: &Path, reason: impl Into<String>) {
        self.entries.insert(
            key_for(plugin_path),
            QuarantineEntry {
                reason: reason.into(),
                mtime_secs: path_mtime_secs(plugin_path),
            },
        );
    }

    pub fn clear(&mut self, plugin_path: &Path) -> bool {
        self.entries.remove(&key_for(plugin_path)).is_some()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

fn key_for(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn path_mtime_secs(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}
