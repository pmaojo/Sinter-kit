//! `sinter-kit build`: genera el shim del formato, compila con
//! cargo y deja el artefacto verificado en `<proyecto>/dist/`.

use crate::Options;
use std::path::{Path, PathBuf};
use std::process::Command;
use web_page::index_html;

mod android;
mod android_decoder;
mod android_java;
mod android_midi;
mod android_toolchain;
mod android_tools;
mod android_view;
mod web_page;

pub struct Artifact {
    pub path: PathBuf,
    pub name: String,
}

pub fn build(options: &Options) -> Result<Artifact, String> {
    let project = options
        .project
        .canonicalize()
        .map_err(|e| format!("proyecto {}: {e}", options.project.display()))?;
    let package = package_name(&project)?;
    let snake = package.replace('-', "_");
    let shim = project
        .join("target/sinter-kit-export")
        .join(&options.target);
    if options.target == "ios" {
        return Err(
            "iOS no se compila sin Mac: hace falta Xcode, cuenta de              desarrollador y firmar; la estructura AUv3 está en              templates/ios/ y docs/exporting.md"
                .to_string(),
        );
    }
    if options.target == "android" {
        let profile = if options.debug { "debug" } else { "release" };
        let app_name = app_name(&project, &package);
        let artifact = android::build_android(
            options, &project, &package, &app_name, &snake, &shim, profile,
        )?;
        let size = artifact_size(&artifact);
        println!(
            "android listo: {} ({:.1} KiB)",
            artifact.display(),
            size as f64 / 1024.0
        );
        return Ok(Artifact {
            path: artifact,
            name: package,
        });
    }
    write_shim(options, &project, &package, &snake, &shim)?;
    let profile = if options.debug { "debug" } else { "release" };
    let mut cargo = Command::new("cargo");
    cargo
        .arg("build")
        .arg("--manifest-path")
        .arg(shim.join("Cargo.toml"));
    if !options.debug {
        cargo.arg("--release");
    }
    if options.target == "web" {
        cargo.args(["--target", "wasm32-unknown-unknown"]);
    }
    run(&mut cargo, "cargo build")?;
    let target_dir = shim.join("target");
    let dist = project.join("dist");
    std::fs::create_dir_all(&dist).map_err(|e| e.to_string())?;
    let artifact = match options.target.as_str() {
        "standalone" => {
            let binary = target_dir.join(profile).join(binary_name("sinter-export"));
            let destination = dist.join(binary_name(&package));
            copy(&binary, &destination)?;
            // Verificación real: el binario renderiza sin hardware.
            let mut check = Command::new(&destination);
            check.arg("--offline-check");
            run(&mut check, "offline-check del standalone")?;
            destination
        }
        "clap" => {
            let library = target_dir.join(profile).join(library_name("sinter_export"));
            let destination = dist.join(format!("{package}.clap"));
            copy(&library, &destination)?;
            verify_symbol(&destination, "clap_entry")?;
            destination
        }
        "vst3" => {
            let library = target_dir.join(profile).join(library_name("sinter_export"));
            let bundle = dist.join(format!("{package}.vst3"));
            let contents = bundle.join("Contents").join(vst3_arch_dir());
            std::fs::create_dir_all(&contents).map_err(|e| e.to_string())?;
            let destination = contents.join(library_name(&snake));
            copy(&library, &destination)?;
            verify_symbol(&destination, "GetPluginFactory")?;
            bundle
        }
        "web" => build_web(&project, &shim, profile, &dist)?,
        other => return Err(format!("target desconocido: {other}")),
    };
    let size = artifact_size(&artifact);
    println!(
        "{} listo: {} ({:.1} KiB)",
        options.target,
        artifact.display(),
        size as f64 / 1024.0
    );
    Ok(Artifact {
        path: artifact,
        name: package,
    })
}

pub(super) fn write_shim(
    options: &Options,
    project: &Path,
    package: &str,
    snake: &str,
    shim: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(shim.join("src")).map_err(|e| e.to_string())?;
    let host = options.sdk.join("crates/sinter-kit-host");
    let (features, crate_type) = match options.target.as_str() {
        "standalone" => ("standalone", "bin"),
        "clap" | "vst3" => ("plugin", "cdylib"),
        "android" => ("android", "cdylib"),
        "web" => ("web", "cdylib"),
        other => return Err(format!("target desconocido: {other}")),
    };
    let lib_section = if crate_type == "cdylib" {
        "[lib]\nname = \"sinter_export\"\ncrate-type = [\"cdylib\"]\n"
    } else {
        "[[bin]]\nname = \"sinter-export\"\npath = \"src/main.rs\"\n"
    };
    let cargo_toml = format!(
        "[package]\nname = \"sinter-export-{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [workspace]\n\n{lib_section}\n[dependencies]\n\
         {package} = {{ path = \"{}\" }}\n\
         sinter-kit-host = {{ path = \"{}\", features = [\"{features}\"] }}\n",
        options.target,
        project.display(),
        host.display()
    );
    // La macro de wasm-bindgen emite rutas ::wasm_bindgen: el shim web
    // necesita la dependencia directa, en la misma versión que el host.
    let cargo_toml = if options.target == "web" {
        format!("{cargo_toml}wasm-bindgen = \"0.2.130\"\n")
    } else {
        cargo_toml
    };
    std::fs::write(shim.join("Cargo.toml"), cargo_toml).map_err(|e| e.to_string())?;
    let source = match options.target.as_str() {
        "standalone" => format!(
            "fn main() {{\n    if let Err(error) = sinter_kit_host::standalone::run_standalone::<{snake}::Instrument>({snake}::PANEL_YAML, {snake}::THEME_YAML) {{\n        eprintln!(\"error: {{error}}\");\n        std::process::exit(1);\n    }}\n}}\n"
        ),
        "clap" => format!(
            "use sinter_kit_host::plugin::PluginAdapter;\n\
             sinter_kit_host::plugin::nice_plug::prelude::nice_export_clap!(PluginAdapter<{snake}::Instrument>);\n"
        ),
        "vst3" => format!(
            "use sinter_kit_host::plugin::PluginAdapter;\n\
             sinter_kit_host::plugin::nice_plug::prelude::nice_export_vst3!(PluginAdapter<{snake}::Instrument>);\n"
        ),
        "web" => format!(
            "sinter_kit_host::export_web_instrument!({snake}::Instrument);\n\
             pub use sinter_kit_host::web::SinterPanelWeb;\n"
        ),
        "android" => format!(
            "sinter_kit_host::export_android_instrument!({snake}::Instrument, {snake}::PANEL_YAML, {snake}::THEME_YAML);\n"
        ),
        _ => unreachable!(),
    };
    let file = if crate_type == "bin" {
        "src/main.rs"
    } else {
        "src/lib.rs"
    };
    std::fs::write(shim.join(file), source).map_err(|e| e.to_string())?;
    Ok(())
}

fn build_web(project: &Path, shim: &Path, profile: &str, dist: &Path) -> Result<PathBuf, String> {
    let wasm = shim
        .join("target/wasm32-unknown-unknown")
        .join(profile)
        .join("sinter_export.wasm");
    let out = dist.join("web");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let mut bindgen = Command::new("wasm-bindgen");
    bindgen
        .arg(&wasm)
        .args(["--target", "web", "--out-dir"])
        .arg(&out)
        .args(["--out-name", "instrument"]);
    run(
        &mut bindgen,
        "wasm-bindgen (instala wasm-bindgen-cli 0.2.130)",
    )?;
    let panel = std::fs::read_to_string(project.join("panel.yaml")).unwrap_or_default();
    let theme = std::fs::read_to_string(project.join("theme.yaml")).unwrap_or_default();
    std::fs::write(out.join("index.html"), index_html(&panel, &theme))
        .map_err(|e| e.to_string())?;
    Ok(out)
}

fn toml_name(project: &Path, section: &str) -> Option<String> {
    let toml = std::fs::read_to_string(project.join("Cargo.toml")).ok()?;
    let mut inside = false;
    for line in toml.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == section;
        } else if inside && line.starts_with("name") {
            if let Some(name) = line.split('"').nth(1).filter(|n| !n.trim().is_empty()) {
                return Some(name.to_string());
            }
        }
    }
    None
}

pub fn package_name(project: &Path) -> Result<String, String> {
    toml_name(project, "[package]")
        .ok_or_else(|| "sin package.name en el Cargo.toml del proyecto".to_string())
}

/// Nombre visible: `[package.metadata.sinter-kit] name` o el paquete legible.
pub fn app_name(project: &Path, package: &str) -> String {
    toml_name(project, "[package.metadata.sinter-kit]").unwrap_or_else(|| package.replace('-', " "))
}

pub(super) fn run(command: &mut Command, what: &str) -> Result<(), String> {
    let status = command
        .status()
        .map_err(|e| format!("{what}: no se pudo ejecutar: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{what} falló con {status}"))
    }
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::copy(from, to)
        .map(|_| ())
        .map_err(|e| format!("copiar {} → {}: {e}", from.display(), to.display()))
}

pub(super) fn verify_symbol(path: &Path, symbol: &str) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if bytes
        .windows(symbol.len())
        .any(|window| window == symbol.as_bytes())
    {
        Ok(())
    } else {
        Err(format!(
            "{} no exporta {symbol}: no es un plugin válido",
            path.display()
        ))
    }
}

fn artifact_size(path: &Path) -> u64 {
    if path.is_dir() {
        std::fs::read_dir(path)
            .map(|entries| entries.flatten().map(|e| artifact_size(&e.path())).sum())
            .unwrap_or(0)
    } else {
        std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
    }
}

fn binary_name(stem: &str) -> String {
    if cfg!(windows) {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    }
}
fn library_name(stem: &str) -> String {
    if cfg!(windows) {
        format!("{stem}.dll")
    } else if cfg!(target_os = "macos") {
        format!("lib{stem}.dylib")
    } else {
        format!("lib{stem}.so")
    }
}
fn vst3_arch_dir() -> &'static str {
    if cfg!(windows) {
        "x86_64-win"
    } else if cfg!(target_os = "macos") {
        "MacOS"
    } else {
        "x86_64-linux"
    }
}
