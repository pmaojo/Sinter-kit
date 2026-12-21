//! Validación previa (*preflight*) antes de cargar un plugin en el proceso
//! principal. Si el sondeo falla o cae, la ruta queda registrada en
//! [`Quarantine`] para no repetir el cuelgue en el siguiente arranque.

use crate::quarantine::Quarantine;
use crate::types::{PluginDescriptor, PluginError};
use std::path::Path;
use std::process::Command;

/// Resultado del chequeo de preflight para un plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreflightOutcome {
    Passed,
    Failed(String),
}

/// Estrategia de sondeo: en producción suele lanzar un subproceso hijo
/// (`ChildProcessProbe`); en pruebas puede inyectarse un *probe* determinista.
pub trait PreflightProbe: Send + Sync {
    fn probe(&self, descriptor: &PluginDescriptor) -> PreflightOutcome;
}

/// Sondeo mediante subproceso aislado: ejecuta `<helper_bin> --probe <path>`.
#[derive(Debug, Clone)]
pub struct ChildProcessProbe {
    pub helper_bin: String,
}

impl ChildProcessProbe {
    #[must_use]
    pub fn new(helper_bin: impl Into<String>) -> Self {
        Self {
            helper_bin: helper_bin.into(),
        }
    }
}

impl PreflightProbe for ChildProcessProbe {
    fn probe(&self, descriptor: &PluginDescriptor) -> PreflightOutcome {
        let output = Command::new(&self.helper_bin)
            .arg("--probe")
            .arg(&descriptor.path)
            .output();
        match output {
            Ok(out) if out.status.success() => PreflightOutcome::Passed,
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let msg = if stderr.is_empty() {
                    format!("subproceso terminó con estado {}", out.status)
                } else {
                    stderr
                };
                PreflightOutcome::Failed(msg)
            }
            Err(e) => PreflightOutcome::Failed(format!("no se pudo lanzar preflight: {e}")),
        }
    }
}

/// Sondeo ligero por defecto que solo comprueba existencia de ruta.
#[derive(Debug, Default, Clone, Copy)]
pub struct FileExistsProbe;

impl PreflightProbe for FileExistsProbe {
    fn probe(&self, descriptor: &PluginDescriptor) -> PreflightOutcome {
        if Path::new(&descriptor.path).exists() {
            PreflightOutcome::Passed
        } else {
            PreflightOutcome::Failed("ruta de plugin inexistente".into())
        }
    }
}

/// Ejecuta `probe` sobre `descriptor`, consultando y actualizando `quarantine`.
pub fn run_preflight(
    probe: &dyn PreflightProbe,
    descriptor: &PluginDescriptor,
    quarantine: &mut Quarantine,
) -> Result<(), PluginError> {
    if let Some(reason) = quarantine.reason(&descriptor.path) {
        return Err(PluginError::Quarantined {
            path: descriptor.path.clone(),
            reason: reason.to_string(),
        });
    }
    match probe.probe(descriptor) {
        PreflightOutcome::Passed => Ok(()),
        PreflightOutcome::Failed(reason) => {
            quarantine.record_failure(&descriptor.path, reason.clone());
            Err(PluginError::PreflightFailed {
                path: descriptor.path.clone(),
                reason,
            })
        }
    }
}
