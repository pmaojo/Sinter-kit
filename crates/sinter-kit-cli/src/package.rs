//! `sinter-kit package`: zip del artefacto con README de
//! instalación por formato, listo para compartir.

use crate::build::Artifact;
use crate::Options;
use std::io::Write;
use std::path::Path;

pub fn package(options: &Options, artifact: &Artifact) -> Result<(), String> {
    let dist = artifact
        .path
        .parent()
        .ok_or("artefacto sin directorio padre")?;
    let zip_path = dist.join(format!("{}-{}.zip", artifact.name, options.target));
    let file = std::fs::File::create(&zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let zip_options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    add_path(&mut zip, &artifact.path, zip_options)?;
    zip.start_file("README.md", zip_options)
        .map_err(|e| e.to_string())?;
    zip.write_all(readme(&artifact.name, &options.target).as_bytes())
        .map_err(|e| e.to_string())?;
    zip.finish().map_err(|e| e.to_string())?;
    let size = std::fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(0);
    println!(
        "paquete listo: {} ({:.1} KiB)",
        zip_path.display(),
        size as f64 / 1024.0
    );
    Ok(())
}

fn add_path(
    zip: &mut zip::ZipWriter<std::fs::File>,
    path: &Path,
    options: zip::write::SimpleFileOptions,
) -> Result<(), String> {
    add_path_inner(zip, path, path.parent().unwrap_or(path), options)
}

fn add_path_inner(
    zip: &mut zip::ZipWriter<std::fs::File>,
    path: &Path,
    base: &Path,
    options: zip::write::SimpleFileOptions,
) -> Result<(), String> {
    if path.is_dir() {
        for entry in std::fs::read_dir(path).map_err(|e| e.to_string())? {
            add_path_inner(
                zip,
                &entry.map_err(|e| e.to_string())?.path(),
                base,
                options,
            )?;
        }
        return Ok(());
    }
    let name = path
        .strip_prefix(base)
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .replace('\\', "/");
    // Ejecutable en el zip: standalone y binarios de plugin.
    let options = options.unix_permissions(0o755);
    zip.start_file(name, options).map_err(|e| e.to_string())?;
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    zip.write_all(&bytes).map_err(|e| e.to_string())?;
    Ok(())
}

fn readme(name: &str, target: &str) -> String {
    let install = match target {
        "clap" => format!(
            "Copia `{name}.clap` a la carpeta CLAP de tu sistema \
             (`~/.clap` en Linux, `~/Library/Audio/Plug-Ins/CLAP` en macOS, \
             `%COMMONPROGRAMFILES%\\CLAP` en Windows) y reescanea plugins en tu DAW."
        ),
        "vst3" => format!(
            "Copia la carpeta `{name}.vst3` a la carpeta VST3 de tu sistema \
             (`~/.vst3` en Linux, `~/Library/Audio/Plug-Ins/VST3` en macOS, \
             `%COMMONPROGRAMFILES%\\VST3` en Windows) y reescanea plugins en tu DAW."
        ),
        "web" => "Sirve la carpeta `web/` con cualquier servidor estático \
                  (p. ej. `python3 -m http.server`) y abre `index.html`. \
                  El audio requiere gesto del usuario: botón «Activar audio»."
            .to_string(),
        "android" => format!(
            "Instala `{name}.apk` en el móvil (adb install o abriéndolo; \
             firmado con clave de depuración, Android pedirá permitir \
             orígenes desconocidos). Panel táctil, MIDI USB si conectas uno."
        ),
        _ => format!(
            "Ejecuta `./{name}`. Teclado A-K toca notas; si hay un puerto MIDI, \
             se conecta al primero. `--offline-check` verifica sin hardware."
        ),
    };
    format!(
        "# {name} ({target})\n\nHecho con Sinter Kit. {install}\n\n\
         Sin firmar: en macOS/Windows el sistema puede pedir confirmación \
         la primera vez.\n"
    )
}
