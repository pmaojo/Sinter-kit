//! `sinter-kit new`: crea un proyecto a partir de un arquetipo oficial
//! (`instrument`, `effect`, `groovebox`, `daw`, `hardware-lcd`) con
//! `sinter.toml` y dependencias por path al SDK local.

use crate::templates;
use sinter_kit_app::{Archetype, SinterManifest};
use std::path::{Path, PathBuf};

const INSTRUMENT_FILES: &[(&str, &str)] = &[
    (
        "src/lib.rs",
        include_str!("../../../templates/instrument-app/src/lib.rs"),
    ),
    (
        "src/synth.rs",
        include_str!("../../../templates/instrument-app/src/synth.rs"),
    ),
    (
        "src/export.rs",
        include_str!("../../../templates/instrument-app/src/export.rs"),
    ),
    (
        "src/wav.rs",
        include_str!("../../../templates/instrument-app/src/wav.rs"),
    ),
    (
        "src/main.rs",
        include_str!("../../../templates/instrument-app/src/main.rs"),
    ),
    (
        "panel.yaml",
        include_str!("../../../templates/instrument-app/panel.yaml"),
    ),
    (
        "theme.yaml",
        include_str!("../../../templates/instrument-app/theme.yaml"),
    ),
];

pub fn create(
    name: &str,
    template: Option<&str>,
    path: Option<PathBuf>,
    sdk: &Path,
) -> Result<(), String> {
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(format!("nombre de proyecto no válido: {name}"));
    }
    let archetype = match template {
        Some(raw) => Archetype::parse(raw).map_err(|e| e.to_string())?,
        None => Archetype::Instrument,
    };
    let root = path.unwrap_or_else(|| PathBuf::from(name));
    if root.exists()
        && root
            .read_dir()
            .map(|mut d| d.next().is_some())
            .unwrap_or(false)
    {
        return Err(format!("{} ya existe y no está vacío", root.display()));
    }
    let snake = name.replace('-', "_");
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;

    if archetype == Archetype::Instrument {
        write_instrument_files(&root, &snake)?;
    } else {
        write_archetype_files(&root, name, &snake, archetype)?;
    }

    let manifest = SinterManifest::for_archetype(name, archetype);
    std::fs::write(root.join("sinter.toml"), manifest.to_toml()).map_err(|e| e.to_string())?;

    let cargo_toml = build_cargo_toml(name, archetype, sdk)?;
    std::fs::write(root.join("Cargo.toml"), cargo_toml).map_err(|e| e.to_string())?;
    std::fs::write(root.join("README.md"), build_readme(name, archetype))
        .map_err(|e| e.to_string())?;

    println!(
        "proyecto '{}' ({}) creado en {}",
        name,
        archetype.as_str(),
        root.display()
    );
    println!("siguiente: cd {} && sinter-kit doctor", root.display());
    Ok(())
}

fn write_instrument_files(root: &Path, snake: &str) -> Result<(), String> {
    for (relative, content) in INSTRUMENT_FILES {
        let destination = root.join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let content = content.replace("instrument_app", snake);
        std::fs::write(&destination, content).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn write_archetype_files(
    root: &Path,
    name: &str,
    snake: &str,
    archetype: Archetype,
) -> Result<(), String> {
    std::fs::create_dir_all(root.join("src")).map_err(|e| e.to_string())?;
    std::fs::write(
        root.join("src/lib.rs"),
        templates::archetype_lib_rs(name, archetype),
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(
        root.join("src/main.rs"),
        templates::archetype_main_rs(snake),
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(
        root.join("panel.yaml"),
        templates::archetype_panel_yaml(name, archetype),
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(
        root.join("theme.yaml"),
        templates::archetype_theme_yaml(name),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn build_cargo_toml(name: &str, archetype: Archetype, sdk: &Path) -> Result<String, String> {
    let sdk = sdk.canonicalize().map_err(|e| e.to_string())?;
    let dep = |crate_name: &str| {
        format!(
            "{crate_name} = {{ path = \"{}\" }}",
            sdk.join("crates").join(crate_name).display()
        )
    };
    let mut deps = if archetype == Archetype::Instrument {
        vec![
            dep("sinter-kit-app"),
            dep("sinter-kit-dsp"),
            dep("sinter-kit-synth-api"),
            dep("sinter-kit-ui"),
            dep("sinter-kit-host"),
        ]
    } else {
        vec![
            dep("sinter-kit-app"),
            dep("sinter-kit-synth-api"),
            dep("sinter-kit-ui"),
        ]
    };
    if archetype == Archetype::HardwareLcd {
        deps.push(dep("sinter-kit-lcd"));
        deps.push(dep("sinter-kit-module-sdk"));
    } else if archetype == Archetype::Daw {
        deps.push(dep("sinter-kit-plugin-host"));
        deps.push(dep("sinter-kit-mcp"));
    }
    Ok(format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
         license = \"MIT OR Apache-2.0\"\n\n[dependencies]\n{}\n",
        deps.join("\n")
    ))
}

fn build_readme(name: &str, archetype: Archetype) -> String {
    format!(
        "# {name}\n\nProyecto Sinter Kit (arquetipo `{}`).\n\n```sh\n\
         sinter-kit doctor\n\
         sinter-kit make:instrument lead\n\
         sinter-kit build --target standalone\n```\n",
        archetype.as_str()
    )
}
