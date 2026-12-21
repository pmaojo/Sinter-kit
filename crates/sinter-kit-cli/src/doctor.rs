//! Comandos de salud y calidad: `doctor`, `test:rt` y `test:golden`.

use sinter_kit_app::SinterManifest;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Límite duro del repo (`AGENTS.md`): 300 líneas por fichero `.rs`.
pub const MAX_RUST_LINES: usize = 300;

/// Diagnóstico del proyecto: toolchain, `sinter.toml`, `vord.toml` y regla
/// de ≤300 líneas por fichero Rust.
pub fn run_doctor(project: &Path) -> Result<(), String> {
    let mut failures = Vec::new();

    match Command::new("rustc").arg("--version").output() {
        Ok(out) if out.status.success() => {
            println!("ok  rustc: {}", String::from_utf8_lossy(&out.stdout).trim());
        }
        _ => failures.push("rustc no encontrado en PATH".to_string()),
    }

    let manifest_path = project.join("sinter.toml");
    if manifest_path.is_file() {
        let raw = std::fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
        match SinterManifest::parse_toml(&raw) {
            Ok(m) => println!("ok  sinter.toml: {} ({})", m.name, m.archetype.as_str()),
            Err(e) => failures.push(format!("sinter.toml inválido: {e}")),
        }
    } else if project.join("Cargo.toml").is_file() {
        println!("ok  Cargo.toml presente (sin sinter.toml)");
    } else {
        failures.push(format!(
            "no se encontró Cargo.toml ni sinter.toml en {}",
            project.display()
        ));
    }

    if project.join("vord.toml").is_file() {
        println!("ok  vord.toml presente");
    } else {
        println!("info vord.toml no presente (opcional en proyectos iniciales)");
    }

    let oversized = find_oversized_rust_files(project, MAX_RUST_LINES)?;
    if oversized.is_empty() {
        println!("ok  todos los ficheros .rs cumplen ≤{MAX_RUST_LINES} líneas");
    } else {
        for (path, lines) in &oversized {
            failures.push(format!(
                "excede {MAX_RUST_LINES} líneas ({lines}): {}",
                path.display()
            ));
        }
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

/// Ejecuta los tests de seguridad en tiempo real del proyecto.
pub fn run_test_rt(project: &Path) -> Result<(), String> {
    run_cargo_test(project, "rt")
}

/// Ejecuta los tests de huellas *golden* del proyecto.
pub fn run_test_golden(project: &Path) -> Result<(), String> {
    run_cargo_test(project, "golden")
}

fn run_cargo_test(project: &Path, filter: &str) -> Result<(), String> {
    let status = Command::new("cargo")
        .arg("test")
        .arg(filter)
        .current_dir(project)
        .status()
        .map_err(|e| format!("no pude ejecutar cargo test: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo test {filter} falló con estado {status}"))
    }
}

/// Recorre `src/` y `crates/` buscando ficheros `.rs` que superen `max_lines`.
pub fn find_oversized_rust_files(
    root: &Path,
    max_lines: usize,
) -> Result<Vec<(PathBuf, usize)>, String> {
    let mut hits = Vec::new();
    for dir_name in ["src", "crates"] {
        let dir = root.join(dir_name);
        if dir.is_dir() {
            scan_dir(&dir, max_lines, &mut hits)?;
        }
    }
    hits.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(hits)
}

fn scan_dir(dir: &Path, max_lines: usize, hits: &mut Vec<(PathBuf, usize)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            let skip = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n == "target" || n.starts_with('.'));
            if !skip {
                scan_dir(&path, max_lines, hits)?;
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let lines = content.lines().count();
            if lines > max_lines {
                hits.push((path, lines));
            }
        }
    }
    Ok(())
}
