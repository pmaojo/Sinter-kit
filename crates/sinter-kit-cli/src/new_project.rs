//! `sinter-kit new`: copia la plantilla del SDK renombrada, con
//! dependencias por path al SDK local.

use std::path::{Path, PathBuf};

const FILES: &[(&str, &str)] = &[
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

pub fn create(name: &str, path: Option<PathBuf>, sdk: &Path) -> Result<(), String> {
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(format!("nombre de proyecto no válido: {name}"));
    }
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
    for (relative, content) in FILES {
        let destination = root.join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let content = content.replace("instrument_app", &snake);
        std::fs::write(&destination, content).map_err(|e| e.to_string())?;
    }
    let sdk = sdk.canonicalize().map_err(|e| e.to_string())?;
    let dep = |crate_name: &str| {
        format!(
            "{crate_name} = {{ path = \"{}\" }}",
            sdk.join("crates").join(crate_name).display()
        )
    };
    let cargo_toml = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
         license = \"MIT OR Apache-2.0\"\n\n[dependencies]\n{}\n{}\n{}\n{}\n{}\n",
        dep("sinter-kit-dsp"),
        dep("sinter-kit-engine"),
        dep("sinter-kit-synth-api"),
        dep("sinter-kit-ui"),
        dep("sinter-kit-host"),
    );
    std::fs::write(root.join("Cargo.toml"), cargo_toml).map_err(|e| e.to_string())?;
    std::fs::write(
        root.join("README.md"),
        format!(
            "# {name}\n\nInstrumento Sinter Kit. Exportar:\n\n```sh\n\
             sinter-kit build --target standalone\n\
             sinter-kit build --target clap\n\
             sinter-kit build --target vst3\n\
             sinter-kit build --target web\n```\n"
        ),
    )
    .map_err(|e| e.to_string())?;
    println!("proyecto creado en {}", root.display());
    println!(
        "siguiente: cd {} && sinter-kit build --target standalone",
        root.display()
    );
    Ok(())
}
