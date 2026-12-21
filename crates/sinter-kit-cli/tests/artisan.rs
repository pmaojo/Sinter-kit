//! Pruebas de integración de la CLI estilo Artisan (`sinter-kit`).

use std::path::PathBuf;
use std::process::Command;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_sinter-kit")
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sinter_kit_cli_{label}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn new_archetype_make_and_doctor_pass_end_to_end() {
    let root = temp_dir("e2e");
    let project = root.join("mi-estudio");

    let status = Command::new(cli_bin())
        .args(["new", "mi-estudio", "--template", "daw", "--path"])
        .arg(&project)
        .status()
        .unwrap();
    assert!(status.success(), "sinter-kit new --template daw falló");
    assert!(project.join("sinter.toml").is_file());
    assert!(project.join("Cargo.toml").is_file());
    assert!(project.join("src/lib.rs").is_file());

    for (cmd, name) in [
        ("make:instrument", "acid-lead"),
        ("make:effect", "tape-echo"),
        ("make:panel", "main"),
        ("make:theme", "obsidian"),
        ("make:preset-bank", "factory"),
    ] {
        let out = Command::new(cli_bin())
            .args([cmd, name, "--project"])
            .arg(&project)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{cmd} falló: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    assert!(project.join("src/dsp/acid_lead.rs").is_file());
    assert!(project.join("tests/acid_lead_rt.rs").is_file());
    assert!(project.join("src/dsp/tape_echo.rs").is_file());
    assert!(project.join("panels/main.yaml").is_file());
    assert!(project.join("themes/obsidian.yaml").is_file());
    assert!(project.join("src/presets/factory.rs").is_file());

    let doc_ok = Command::new(cli_bin())
        .args(["doctor", "--project"])
        .arg(&project)
        .output()
        .unwrap();
    assert!(
        doc_ok.status.success(),
        "doctor falló en proyecto limpio: {}",
        String::from_utf8_lossy(&doc_ok.stderr)
    );

    // Verifica que `doctor` rechaza un fichero `.rs` > 300 líneas.
    let big_file = project.join("src/too_big.rs");
    std::fs::write(&big_file, "// línea\n".repeat(305)).unwrap();
    let doc_fail = Command::new(cli_bin())
        .args(["doctor", "--project"])
        .arg(&project)
        .output()
        .unwrap();
    assert!(
        !doc_fail.status.success(),
        "doctor debería fallar cuando un .rs supera 300 líneas"
    );
    let stderr = String::from_utf8_lossy(&doc_fail.stderr);
    assert!(stderr.contains("excede 300 líneas"));

    // Verifica que `sinter-kit dev --once` valida paneles y temas YAML.
    let dev_ok = Command::new(cli_bin())
        .args(["dev", "--once", "--project"])
        .arg(&project)
        .output()
        .unwrap();
    assert!(
        dev_ok.status.success(),
        "dev --once falló: {}",
        String::from_utf8_lossy(&dev_ok.stderr)
    );
    // Verifica que `sinter-kit catalog --out` exporta el catálogo JSON.
    let catalog_path = project.join("dist/catalog.json");
    let cat_ok = Command::new(cli_bin())
        .args(["catalog", "--project"])
        .arg(&project)
        .arg("--out")
        .arg(&catalog_path)
        .output()
        .unwrap();
    assert!(
        cat_ok.status.success(),
        "catalog falló: {}",
        String::from_utf8_lossy(&cat_ok.stderr)
    );
    let cat_json = std::fs::read_to_string(&catalog_path).unwrap();
    assert!(cat_json.contains("\"archetype\": \"daw\""));
    assert!(cat_json.contains("\"master.gain\""));

    std::fs::write(
        project.join("panels/broken.yaml"),
        "schema: 1\nrows: [broken",
    )
    .unwrap();
    let dev_fail = Command::new(cli_bin())
        .args(["dev", "--once", "--project"])
        .arg(&project)
        .output()
        .unwrap();
    assert!(
        !dev_fail.status.success(),
        "dev --once debería fallar con YAML inválido"
    );

    let _ = std::fs::remove_dir_all(&root);
}
