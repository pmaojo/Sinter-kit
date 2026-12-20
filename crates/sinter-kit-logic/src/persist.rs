//! Persistencia del documento: JSON/YAML con esquema versionado.
//!
//! El fichero lleva `schema` aparte del proyecto para poder migrar
//! formatos sin romper proyectos guardados. Errores legibles para UI.

use crate::document::Project;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::Path;

/// Versión actual del esquema de fichero de proyecto.
pub const SCHEMA: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct ProjectFile {
    schema: u32,
    project: Project,
}

/// Error de guardado/carga con mensaje listo para mostrar.
#[derive(Debug)]
pub enum PersistError {
    /// El texto no es un proyecto válido (sintaxis o validación).
    Invalid(String),
    /// Esquema de otra versión: no se adivina, se informa.
    UnsupportedSchema(u32),
    Io(std::io::Error),
}

impl fmt::Display for PersistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(msg) => write!(f, "proyecto inválido: {msg}"),
            Self::UnsupportedSchema(v) => {
                write!(
                    f,
                    "esquema de proyecto v{v} no soportado (esta versión lee v{SCHEMA})"
                )
            }
            Self::Io(e) => write!(f, "error de fichero: {e}"),
        }
    }
}

impl std::error::Error for PersistError {}

impl From<std::io::Error> for PersistError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

fn checked(file: ProjectFile) -> Result<Project, PersistError> {
    if file.schema != SCHEMA {
        return Err(PersistError::UnsupportedSchema(file.schema));
    }
    file.project.validate().map_err(PersistError::Invalid)?;
    Ok(file.project)
}

/// Serializa a JSON legible (diff-friendly).
pub fn save_json(project: &Project) -> Result<String, PersistError> {
    let file = ProjectFile {
        schema: SCHEMA,
        project: project.clone(),
    };
    serde_json::to_string_pretty(&file).map_err(|e| PersistError::Invalid(e.to_string()))
}

pub fn load_json(text: &str) -> Result<Project, PersistError> {
    let file: ProjectFile =
        serde_json::from_str(text).map_err(|e| PersistError::Invalid(e.to_string()))?;
    checked(file)
}

/// Serializa a YAML, el formato declarativo del SDK.
pub fn save_yaml(project: &Project) -> Result<String, PersistError> {
    let file = ProjectFile {
        schema: SCHEMA,
        project: project.clone(),
    };
    serde_yaml::to_string(&file).map_err(|e| PersistError::Invalid(e.to_string()))
}

pub fn load_yaml(text: &str) -> Result<Project, PersistError> {
    let file: ProjectFile =
        serde_yaml::from_str(text).map_err(|e| PersistError::Invalid(e.to_string()))?;
    checked(file)
}

/// Guarda según la extensión (`.json`, `.yaml`, `.yml`).
pub fn save_to_path(project: &Project, path: &Path) -> Result<(), PersistError> {
    let text = match extension(path).as_deref() {
        Some("json") => save_json(project)?,
        Some("yaml" | "yml") => save_yaml(project)?,
        _ => {
            return Err(PersistError::Invalid(
                "extensión no soportada: usa .json o .yaml".into(),
            ))
        }
    };
    std::fs::write(path, text)?;
    Ok(())
}

/// Carga según la extensión (`.json`, `.yaml`, `.yml`).
pub fn load_from_path(path: &Path) -> Result<Project, PersistError> {
    let text = std::fs::read_to_string(path)?;
    match extension(path).as_deref() {
        Some("json") => load_json(&text),
        Some("yaml" | "yml") => load_yaml(&text),
        _ => Err(PersistError::Invalid(
            "extensión no soportada: usa .json o .yaml".into(),
        )),
    }
}

fn extension(path: &Path) -> Option<String> {
    path.extension().map(|e| e.to_string_lossy().to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Clip, Note};

    fn demo() -> Project {
        let mut p = Project::new("Demo");
        let track = p.add_track("Bajo");
        let clip_id = p.alloc_id();
        p.track_mut(track).unwrap().clips.push(Clip {
            id: clip_id,
            name: "Línea".into(),
            start_beats: 0.0,
            len_beats: 4.0,
            color: [60, 160, 220, 255],
            notes: vec![Note {
                start_beats: 0.0,
                len_beats: 0.5,
                midi: 36,
                velocity: 0.9,
                chance: 1.0,
            }],
            audio_ref: None,
        });
        p
    }

    #[test]
    fn json_and_yaml_round_trip() {
        let p = demo();
        assert_eq!(load_json(&save_json(&p).unwrap()).unwrap(), p);
        assert_eq!(load_yaml(&save_yaml(&p).unwrap()).unwrap(), p);
    }

    #[test]
    fn errors_are_readable() {
        assert!(matches!(
            load_json("no es json"),
            Err(PersistError::Invalid(_))
        ));
        let future = save_json(&demo())
            .unwrap()
            .replace("\"schema\": 1", "\"schema\": 99");
        assert!(matches!(
            load_json(&future),
            Err(PersistError::UnsupportedSchema(99))
        ));
        let msg = load_json(&future).unwrap_err().to_string();
        assert!(msg.contains("v99"), "{msg}");
    }
}
