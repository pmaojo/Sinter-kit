//! `sinter-kit dev`: vigilancia y recarga en caliente de paneles y temas YAML.
//!
//! Usa sondeo ligero de `mtime` (sin dependencias externas) para revalidar
//! `panel.yaml`, `theme.yaml`, `panels/*.yaml` y `themes/*.yaml` al guardar.
//! Con `--once` ejecuta una sola pasada y devuelve error si algún fichero falla.

use sinter_kit_ui::yaml::load_panel;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

const MINIMAL_PANEL: &str = "\
schema: 1
title: theme-check
theme: classic
rows:
  - - id: k_check
      kind: knob
      model: knurled_alu
      label: CHK
      bind: chk
      value: 0.5
";

/// Ejecuta `sinter-kit dev` sobre `project`.
pub fn run(project: &Path, once: bool, interval_ms: u64) -> Result<(), String> {
    if !project.is_dir() {
        return Err(format!("no existe el directorio {}", project.display()));
    }
    let mut snapshot = scan_yaml_files(project);
    let ok = validate_all(project, &snapshot);
    if once {
        return if ok {
            Ok(())
        } else {
            Err("validación YAML fallida en sinter-kit dev --once".into())
        };
    }

    println!(
        "sinter-kit dev: vigilando {} fichero(s) YAML en {} (Ctrl+C para salir)",
        snapshot.len(),
        project.display()
    );
    let sleep_dur = Duration::from_millis(interval_ms.max(50));
    loop {
        thread::sleep(sleep_dur);
        let next = scan_yaml_files(project);
        if next != snapshot {
            println!("sinter-kit dev: cambio detectado, recargando...");
            let _ = validate_all(project, &next);
            snapshot = next;
        }
    }
}

fn scan_yaml_files(project: &Path) -> BTreeMap<PathBuf, Option<SystemTime>> {
    let mut map = BTreeMap::new();
    for single in ["panel.yaml", "theme.yaml"] {
        let p = project.join(single);
        if p.is_file() {
            map.insert(p.clone(), mtime(&p));
        }
    }
    for dir_name in ["panels", "themes"] {
        let dir = project.join(dir_name);
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() && is_yaml(&p) {
                    map.insert(p.clone(), mtime(&p));
                }
            }
        }
    }
    map
}

fn is_yaml(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("yaml" | "yml")
    )
}

fn mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok()?.modified().ok()
}

fn validate_all(project: &Path, files: &BTreeMap<PathBuf, Option<SystemTime>>) -> bool {
    if files.is_empty() {
        println!(
            "sinter-kit dev: sin ficheros panel/theme YAML en {}",
            project.display()
        );
        return true;
    }
    let root_theme = fs::read_to_string(project.join("theme.yaml")).ok();
    let mut all_ok = true;

    for path in files.keys() {
        let rel = path.strip_prefix(project).unwrap_or(path);
        let is_theme = rel == Path::new("theme.yaml") || rel.starts_with("themes");
        let content = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("  [ERR] {}: {e}", rel.display());
                all_ok = false;
                continue;
            }
        };
        if is_theme {
            match load_panel(MINIMAL_PANEL, Some(&content)) {
                Ok((_, theme)) => {
                    println!(
                        "  [OK]  {} (tema válido, base={})",
                        rel.display(),
                        theme.name
                    );
                }
                Err(e) => {
                    eprintln!("  [ERR] {}: {e}", rel.display());
                    all_ok = false;
                }
            }
        } else {
            match load_panel(&content, root_theme.as_deref()) {
                Ok((panel, _)) => {
                    let count: usize = panel.rows.iter().map(Vec::len).sum();
                    println!("  [OK]  {} ({count} controles)", rel.display());
                }
                Err(e) => {
                    eprintln!("  [ERR] {}: {e}", rel.display());
                    all_ok = false;
                }
            }
        }
    }
    all_ok
}
