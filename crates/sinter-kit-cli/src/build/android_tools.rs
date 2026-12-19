//! Herramientas del sistema para el APK y clave de depuración.

use super::run;
use std::path::PathBuf;
use std::process::Command;

/// Clave de depuración local (fuera del repo), como rackai: el APK
/// instala en cualquier móvil; para Play hace falta clave propia.
pub(super) fn debug_keystore() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let keystore = home.join(".android/sinter-kit-debug.keystore");
    if !keystore.exists() {
        if let Some(parent) = keystore.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut keytool = Command::new("keytool");
        keytool
            .args(["-genkeypair", "-keystore"])
            .arg(&keystore)
            .args([
                "-storepass",
                "android",
                "-keypass",
                "android",
                "-alias",
                "sinter-kit",
                "-keyalg",
                "RSA",
                "-keysize",
                "2048",
                "-validity",
                "10000",
                "-dname",
                "CN=Sinter Kit Debug,O=Sinter Kit",
            ]);
        run(&mut keytool, "keytool (clave de depuración)")?;
    }
    Ok(keystore)
}

/// Herramientas del sistema y android.jar; error con la lista de
/// lo que falta y cómo instalarlo, sin NDK.
pub(super) fn check_tools() -> Result<PathBuf, String> {
    let mut missing = Vec::new();
    for tool in [
        "cargo",
        "rustup",
        "clang",
        "ld.lld",
        "llvm-ar",
        "javac",
        "keytool",
        "aapt",
        "dalvik-exchange",
        "zipalign",
        "apksigner",
        "python3",
    ] {
        if !on_path(tool) {
            missing.push(tool);
        }
    }
    let jar = android_jar();
    if jar.is_none() {
        missing.push("android.jar (API ≥ 23)");
    }
    if missing.is_empty() {
        Ok(jar.unwrap())
    } else {
        Err(format!(
            "faltan herramientas Android: {}. En Debian/Ubuntu: \
             apt install default-jdk-headless aapt apksigner zipalign \
             dalvik-exchange android-sdk-platform-23 clang lld llvm. \
             O apunta ANDROID_HOME/ANDROID_JAR a un SDK existente. \
             No hace falta NDK.",
            missing.join(", ")
        ))
    }
}

fn on_path(tool: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(tool).is_file()))
        .unwrap_or(false)
}

fn android_jar() -> Option<PathBuf> {
    if let Some(jar) = std::env::var_os("ANDROID_JAR").map(PathBuf::from) {
        if jar.is_file() {
            return Some(jar);
        }
    }
    let mut candidates = vec![PathBuf::from(
        "/usr/lib/android-sdk/platforms/android-23/android.jar",
    )];
    for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Some(home) = std::env::var_os(var).map(PathBuf::from) {
            if let Ok(entries) = std::fs::read_dir(home.join("platforms")) {
                let mut jars: Vec<PathBuf> = entries
                    .flatten()
                    .map(|e| e.path().join("android.jar"))
                    .filter(|p| p.is_file())
                    .collect();
                jars.sort();
                candidates.extend(jars.into_iter().rev());
            }
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}
