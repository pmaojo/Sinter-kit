//! Manifiesto `sinter.toml` y arquetipos oficiales del framework.
//!
//! Sin dependencias externas de TOML: el esquema es acotado y estable
//! (`[app]`, `[capabilities]`, `[targets]`).

use crate::error::AppError;

/// Arquetipo oficial de proyecto Sinter Kit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Archetype {
    Instrument,
    Effect,
    Groovebox,
    Daw,
    HardwareLcd,
}

impl Archetype {
    /// Identificador en CLI y `sinter.toml`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Instrument => "instrument",
            Self::Effect => "effect",
            Self::Groovebox => "groovebox",
            Self::Daw => "daw",
            Self::HardwareLcd => "hardware-lcd",
        }
    }

    /// Parsea el nombre de arquetipo usado en `--template` y `sinter.toml`.
    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw.trim() {
            "instrument" => Ok(Self::Instrument),
            "effect" => Ok(Self::Effect),
            "groovebox" => Ok(Self::Groovebox),
            "daw" => Ok(Self::Daw),
            "hardware-lcd" => Ok(Self::HardwareLcd),
            other => Err(AppError::Config(format!("arquetipo desconocido: {other}"))),
        }
    }

    /// Capacidades activas por defecto para este arquetipo.
    #[must_use]
    pub fn default_capabilities(self) -> Vec<String> {
        let caps: &[&str] = match self {
            Self::Instrument => &["audio-engine", "midi", "ui-binding", "persistence"],
            Self::Effect => &["audio-engine", "audio-input", "ui-binding", "persistence"],
            Self::Groovebox => &[
                "audio-engine",
                "transport",
                "sequencer",
                "midi",
                "ui-binding",
                "persistence",
            ],
            Self::Daw => &[
                "audio-engine",
                "mixer",
                "transport",
                "arrange",
                "automation",
                "midi",
                "ui-binding",
                "persistence",
            ],
            Self::HardwareLcd => &["audio-engine", "sequencer", "lcd-ui"],
        };
        caps.iter().map(|s| (*s).to_string()).collect()
    }
}

/// Manifiesto declarativo `sinter.toml` de una aplicación Sinter Kit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SinterManifest {
    pub schema: u32,
    pub name: String,
    pub archetype: Archetype,
    pub capabilities: Vec<String>,
    pub targets: Vec<String>,
}

impl SinterManifest {
    /// Crea un manifiesto por defecto para un nombre y arquetipo.
    #[must_use]
    pub fn for_archetype(name: impl Into<String>, archetype: Archetype) -> Self {
        let targets: &[&str] = match archetype {
            Archetype::HardwareLcd => &["lcd"],
            Archetype::Daw => &["standalone", "web"],
            _ => &["standalone", "clap", "vst3", "web"],
        };
        Self {
            schema: 1,
            name: name.into(),
            archetype,
            capabilities: archetype.default_capabilities(),
            targets: targets.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    /// Serializa a formato `sinter.toml` legible y determinista.
    #[must_use]
    pub fn to_toml(&self) -> String {
        let caps = format_list(&self.capabilities);
        let targets = format_list(&self.targets);
        format!(
            "schema = {}\n\n[app]\nname = \"{}\"\narchetype = \"{}\"\n\n\
             [capabilities]\nenabled = [{}]\n\n[targets]\nenabled = [{}]\n",
            self.schema,
            self.name,
            self.archetype.as_str(),
            caps,
            targets
        )
    }

    /// Parsea un `sinter.toml` generado por el framework.
    pub fn parse_toml(input: &str) -> Result<Self, AppError> {
        let mut schema = 1u32;
        let mut name = String::new();
        let mut archetype = None;
        let mut capabilities = Vec::new();
        let mut targets = Vec::new();
        let mut section = "";

        for raw_line in input.lines() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = &line[1..line.len() - 1];
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(AppError::Config(format!("línea inválida: {line}")));
            };
            let key = k.trim();
            let val = v.trim();
            match (section, key) {
                ("", "schema") => {
                    schema = val
                        .parse()
                        .map_err(|_| AppError::Config(format!("schema inválido: {val}")))?;
                }
                ("app", "name") => name = unquote(val)?,
                ("app", "archetype") => archetype = Some(Archetype::parse(&unquote(val)?)?),
                ("capabilities", "enabled") => capabilities = parse_list(val)?,
                ("targets", "enabled") => targets = parse_list(val)?,
                _ => {}
            }
        }
        if name.is_empty() {
            return Err(AppError::Config("falta app.name en sinter.toml".into()));
        }
        let archetype = archetype
            .ok_or_else(|| AppError::Config("falta app.archetype en sinter.toml".into()))?;
        Ok(Self {
            schema,
            name,
            archetype,
            capabilities,
            targets,
        })
    }
}

fn format_list(items: &[String]) -> String {
    items
        .iter()
        .map(|s| format!("\"{s}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

fn unquote(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        Ok(trimmed[1..trimmed.len() - 1].to_string())
    } else {
        Err(AppError::Config(format!("cadena sin comillas: {raw}")))
    }
}

fn parse_list(raw: &str) -> Result<Vec<String>, AppError> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
        return Err(AppError::Config(format!("lista inválida: {raw}")));
    }
    let inner = trimmed[1..trimmed.len() - 1].trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    inner.split(',').map(unquote).collect()
}
