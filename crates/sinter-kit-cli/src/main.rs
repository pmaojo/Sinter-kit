//! `sinter-kit`: toolset de compilación del SDK.
//!
//! ```text
//! sinter-kit new <nombre> [--path <dir>]
//! sinter-kit build --target standalone|clap|vst3|web|android [--project <dir>] [--debug]
//! sinter-kit package --target <formato> [--project <dir>]
//! ```
//!
//! Un proyecto exportable es un crate que expone `Instrument`,
//! `PANEL_YAML` y `THEME_YAML` (ver `templates/instrument-app`).
//! La CLI genera un shim por formato en
//! `<proyecto>/target/sinter-kit-export/` y deja el artefacto en
//! `<proyecto>/dist/`.

mod build;
mod new_project;
mod package;

use std::path::PathBuf;

pub struct Options {
    pub target: String,
    pub project: PathBuf,
    pub debug: bool,
    pub sdk: PathBuf,
}

fn main() {
    if let Err(error) = run(std::env::args().skip(1).collect()) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let Some(command) = args.first().map(String::as_str) else {
        print_help();
        return Ok(());
    };
    match command {
        "new" => {
            let name = args.get(1).ok_or("uso: sinter-kit new <nombre>")?;
            let path = flag_value(&args, "--path").map(PathBuf::from);
            new_project::create(name, path, &sdk_path(&args)?)
        }
        "build" | "package" => {
            let options = Options {
                target: flag_value(&args, "--target")
                    .ok_or("falta --target standalone|clap|vst3|web|android")?,
                project: flag_value(&args, "--project")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from(".")),
                debug: args.iter().any(|a| a == "--debug"),
                sdk: sdk_path(&args)?,
            };
            let artifact = build::build(&options)?;
            if command == "package" {
                package::package(&options, &artifact)
            } else {
                Ok(())
            }
        }
        "--help" | "-h" | "help" => {
            print_help();
            Ok(())
        }
        other => Err(format!("comando desconocido: {other} (prueba --help)")),
    }
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == flag)
        .map(|pair| pair[1].clone())
}

/// Raíz del SDK: `--sdk`, `$SINTER_KIT_HOME` o la del repo donde se
/// compiló la CLI (toolset de desarrollo; al publicar crates.io las
/// dependencias pasarán a versión).
fn sdk_path(args: &[String]) -> Result<PathBuf, String> {
    let path = flag_value(args, "--sdk")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("SINTER_KIT_HOME").map(PathBuf::from))
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .unwrap_or_else(|_| PathBuf::from("."))
        });
    if path.join("crates/sinter-kit-host").is_dir() {
        Ok(path)
    } else {
        Err(format!(
            "no encuentro el SDK en {} (usa --sdk o SINTER_KIT_HOME)",
            path.display()
        ))
    }
}

fn print_help() {
    println!(
        "sinter-kit — toolset de compilación de Sinter Kit\n\n\
         sinter-kit new <nombre> [--path <dir>]\n\
         sinter-kit build --target standalone|clap|vst3|web|android [--project <dir>] [--debug]\n\
         sinter-kit package --target <formato> [--project <dir>]\n\n\
         Artefactos en <proyecto>/dist/. Ver docs/exporting.md."
    );
}
