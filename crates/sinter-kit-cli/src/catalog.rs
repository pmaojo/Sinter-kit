//! `sinter-kit catalog`: exporta el catálogo declarativo de un proyecto
//! (`sinter.toml`, paneles YAML y bindings) en JSON para frontends web o MCP.

use sinter_kit_app::SinterManifest;
use sinter_kit_ui::yaml::load_panel;
use std::fs;
use std::path::{Path, PathBuf};

/// Genera y escribe (o imprime en stdout) el catálogo JSON del proyecto.
pub fn run(project: &Path, out: Option<&Path>) -> Result<(), String> {
    if !project.is_dir() {
        return Err(format!("no existe el directorio {}", project.display()));
    }
    let manifest_path = project.join("sinter.toml");
    let (name, archetype) = if manifest_path.is_file() {
        let raw = fs::read_to_string(&manifest_path)
            .map_err(|e| format!("no pude leer {}: {e}", manifest_path.display()))?;
        let m =
            SinterManifest::parse_toml(&raw).map_err(|e| format!("sinter.toml inválido: {e}"))?;
        (m.name, m.archetype.as_str().to_string())
    } else {
        let fallback = project
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("app")
            .to_string();
        (fallback, "instrument".to_string())
    };

    let root_theme = fs::read_to_string(project.join("theme.yaml")).ok();
    let mut panel_entries = Vec::new();
    let mut bindings = Vec::new();

    for path in collect_panel_files(project) {
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("no pude leer {}: {e}", path.display()))?;
        let (panel, _) = load_panel(&raw, root_theme.as_deref())
            .map_err(|e| format!("panel inválido {}: {e}", path.display()))?;
        let rel = path
            .strip_prefix(project)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        let mut count = 0usize;
        for comp in panel.rows.iter().flatten() {
            count += 1;
            if let Some(bind) = &comp.binding {
                if !bindings.iter().any(|b| b == bind) {
                    bindings.push(bind.clone());
                }
            }
        }
        panel_entries.push(format!(
            "{{\"path\":\"{}\",\"title\":\"{}\",\"controls\":{count}}}",
            escape(&rel),
            escape(&panel.title)
        ));
    }

    let bindings_json: Vec<String> = bindings
        .iter()
        .map(|b| format!("\"{}\"", escape(b)))
        .collect();
    let json = format!(
        "{{\n  \"name\": \"{}\",\n  \"archetype\": \"{}\",\n  \"panels\": [{}],\n  \"bindings\": [{}]\n}}\n",
        escape(&name),
        escape(&archetype),
        panel_entries.join(", "),
        bindings_json.join(", ")
    );

    if let Some(dest) = out {
        if let Some(parent) = dest.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("no pude crear {}: {e}", parent.display()))?;
            }
        }
        fs::write(dest, &json).map_err(|e| format!("no pude escribir {}: {e}", dest.display()))?;
        println!("catálogo exportado en {}", dest.display());
    } else {
        print!("{json}");
    }
    Ok(())
}

fn collect_panel_files(project: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let root = project.join("panel.yaml");
    if root.is_file() {
        out.push(root);
    }
    let dir = project.join("panels");
    if let Ok(entries) = fs::read_dir(&dir) {
        let mut extra: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && matches!(p.extension().and_then(|e| e.to_str()), Some("yaml" | "yml"))
            })
            .collect();
        extra.sort();
        out.extend(extra);
    }
    out
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
