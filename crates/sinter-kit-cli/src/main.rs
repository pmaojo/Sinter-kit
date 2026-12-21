//! `sinter-kit`: CLI estilo Artisan y toolset de compilación del framework.
//!
//! ```text
//! sinter-kit new <nombre> [--template instrument|effect|groovebox|daw|hardware-lcd] [--path <dir>]
//! sinter-kit make:instrument|effect|panel|theme|preset-bank <nombre> [--project <dir>]
//! sinter-kit dev [--project <dir>] [--once] [--interval <ms>]
//! sinter-kit catalog [--project <dir>] [--out <path>]
//! sinter-kit doctor [--project <dir>]
//! sinter-kit test:rt | test:golden [--project <dir>]
//! sinter-kit build --target standalone|clap|vst3|web|android [--project <dir>] [--debug]
//! sinter-kit package --target <formato> [--project <dir>]
//! ```

mod build;
mod catalog;
mod dev;
mod doctor;
mod make;
mod new_project;
mod package;
mod templates;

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
    let project = || {
        flag_value(&args, "--project")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    };

    if let Some(kind) = command.strip_prefix("make:") {
        let name = args
            .get(1)
            .ok_or_else(|| format!("uso: sinter-kit make:{kind} <nombre> [--project <dir>]"))?;
        return make::run(kind, name, &project());
    }

    match command {
        "new" => {
            let name = args
                .get(1)
                .ok_or("uso: sinter-kit new <nombre> [--template <arquetipo>] [--path <dir>]")?;
            let template = flag_value(&args, "--template");
            let path = flag_value(&args, "--path").map(PathBuf::from);
            new_project::create(name, template.as_deref(), path, &sdk_path(&args)?)
        }
        "dev" => {
            let once = args.iter().any(|a| a == "--once");
            let interval = flag_value(&args, "--interval")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(300);
            dev::run(&project(), once, interval)
        }
        "catalog" => {
            let out = flag_value(&args, "--out").map(PathBuf::from);
            catalog::run(&project(), out.as_deref())
        }
        "doctor" => doctor::run_doctor(&project()),
        "test:rt" => doctor::run_test_rt(&project()),
        "test:golden" => doctor::run_test_golden(&project()),
        "build" | "package" => {
            let options = Options {
                target: flag_value(&args, "--target")
                    .ok_or("falta --target standalone|clap|vst3|web|android")?,
                project: project(),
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
        "sinter-kit — CLI del framework y SDK Sinter Kit\n\n\
         sinter-kit new <nombre> [--template instrument|effect|groovebox|daw|hardware-lcd] [--path <dir>]\n\
         sinter-kit make:instrument|effect|panel|theme|preset-bank <nombre> [--project <dir>]\n\
         sinter-kit dev [--project <dir>] [--once] [--interval <ms>]\n\
         sinter-kit catalog [--project <dir>] [--out <path>]\n\
         sinter-kit doctor [--project <dir>]\n\
         sinter-kit test:rt | test:golden [--project <dir>]\n\
         sinter-kit build --target standalone|clap|vst3|web|android [--project <dir>] [--debug]\n\
         sinter-kit package --target <formato> [--project <dir>]\n\n\
         Artefactos en <proyecto>/dist/. Ver docs/exporting.md."
    );
}
