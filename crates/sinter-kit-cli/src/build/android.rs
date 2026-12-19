//! `sinter-kit build --target android`: APK instalable sin NDK ni
//! Android Studio, patrón de rackai `android/build.sh`.
//!
//! Rust → cdylib arm64+x86_64 enlazado contra stubs de Bionic,
//! Java (Activity + AudioTrack + Canvas + MIDI USB) → dex, aapt
//! empaqueta, parche de manifiesto, zipalign y firma de depuración.
//! Requisitos: clang, lld, llvm-ar, JDK, aapt, dalvik-exchange,
//! zipalign, apksigner y un android.jar (API ≥ 23).

use super::android_decoder::DISPLAY_DECODER_JAVA;
use super::android_java::{MAIN_ACTIVITY_JAVA, NATIVE_JAVA};
use super::android_midi::MIDI_USB_JAVA;
use super::android_toolchain::{LINKER_SH, MAKE_STUBS_SH, PATCH_MANIFEST_PY, UNWIND_STUBS_C};
use super::android_tools::{check_tools, debug_keystore};
use super::android_view::PANEL_VIEW_JAVA;
use super::{run, verify_symbol, write_shim};
use crate::Options;
use std::path::{Path, PathBuf};
use std::process::Command;

const ABIS: [(&str, &str, &str); 2] = [
    (
        "aarch64-linux-android",
        "aarch64-linux-android21",
        "arm64-v8a",
    ),
    ("x86_64-linux-android", "x86_64-linux-android21", "x86_64"),
];

pub(super) fn build_android(
    options: &Options,
    project: &Path,
    package: &str,
    app_name: &str,
    snake: &str,
    shim: &Path,
    profile: &str,
) -> Result<PathBuf, String> {
    let android_jar = check_tools()?;
    write_shim(options, project, package, snake, shim)?;
    let app = shim.join("android");
    write_app_sources(&app, app_name)?;
    let out = shim.join("apk");
    let _ = std::fs::remove_dir_all(&out);
    for dir in ["classes", "lib/arm64-v8a", "lib/x86_64"] {
        std::fs::create_dir_all(out.join(dir)).map_err(|e| e.to_string())?;
    }
    for (target, triple, abi) in ABIS {
        build_rust_lib(options, shim, target, triple, abi, &out)?;
    }
    build_dex(&app, &android_jar, &out)?;
    let apk = package_apk(&app, &android_jar, &out)?;
    verify_symbol(
        &out.join("lib/arm64-v8a/libsinter_export.so"),
        "Java_com_sinterkit_app_Native_create",
    )?;
    let dist = project.join("dist");
    std::fs::create_dir_all(&dist).map_err(|e| e.to_string())?;
    let destination = dist.join(format!("{package}.apk"));
    std::fs::copy(&apk, &destination).map_err(|e| e.to_string())?;
    let _ = profile;
    Ok(destination)
}

fn build_rust_lib(
    options: &Options,
    shim: &Path,
    target: &str,
    triple: &str,
    abi: &str,
    out: &Path,
) -> Result<(), String> {
    let toolchain = shim.join("android/toolchain");
    let stubs = toolchain.join("stubs").join(abi);
    let mut make_stubs = Command::new("bash");
    make_stubs
        .arg(toolchain.join("make-stubs.sh"))
        .arg(triple)
        .arg(&stubs);
    run(&mut make_stubs, "make-stubs (clang/lld/llvm-ar)")?;
    let mut rustup = Command::new("rustup");
    rustup.args(["target", "add", target]);
    run(&mut rustup, "rustup target add")?;
    let linker_var = format!(
        "CARGO_TARGET_{}_LINKER",
        target.to_uppercase().replace('-', "_")
    );
    let mut cargo = Command::new("cargo");
    cargo
        .arg("build")
        .arg("--manifest-path")
        .arg(shim.join("Cargo.toml"))
        .args(["--target", target])
        .env(linker_var, toolchain.join("linker.sh"))
        .env("ANDROID_TRIPLE", triple)
        .env("ANDROID_STUBS", &stubs)
        .env("RUSTFLAGS", "-C panic=abort");
    if !options.debug {
        cargo.arg("--release");
    }
    run(&mut cargo, "cargo build (android)")?;
    let profile = if options.debug { "debug" } else { "release" };
    let library = shim
        .join("target")
        .join(target)
        .join(profile)
        .join("libsinter_export.so");
    std::fs::copy(
        &library,
        out.join("lib").join(abi).join("libsinter_export.so"),
    )
    .map_err(|e| format!("copiar {}: {e}", library.display()))?;
    Ok(())
}

fn build_dex(app: &Path, android_jar: &Path, out: &Path) -> Result<(), String> {
    let sources: Vec<PathBuf> = [
        "MainActivity",
        "Native",
        "PanelView",
        "DisplayDecoder",
        "MidiUsb",
    ]
    .iter()
    .map(|name| app.join(format!("src/com/sinterkit/app/{name}.java")))
    .collect();
    let mut javac = Command::new("javac");
    javac
        .args(["--release", "8", "-Xlint:-options", "-cp"])
        .arg(android_jar)
        .arg("-d")
        .arg(out.join("classes"))
        .args(&sources);
    run(&mut javac, "javac")?;
    let mut dex = Command::new("dalvik-exchange");
    dex.arg("--dex")
        .arg("--min-sdk-version=26")
        .arg(format!("--output={}", out.join("classes.dex").display()))
        .arg(out.join("classes"));
    run(&mut dex, "dalvik-exchange")
}

fn package_apk(app: &Path, android_jar: &Path, out: &Path) -> Result<PathBuf, String> {
    let unsigned = out.join("unsigned.apk");
    let mut aapt = Command::new("aapt");
    aapt.arg("package")
        .arg("-f")
        .arg("-M")
        .arg(app.join("AndroidManifest.xml"))
        .arg("-S")
        .arg(app.join("res"))
        .arg("-I")
        .arg(android_jar)
        .args(["--min-sdk-version", "26", "--target-sdk-version", "30"])
        .arg("-F")
        .arg(&unsigned);
    run(&mut aapt, "aapt package")?;
    let mut add = Command::new("aapt");
    add.arg("add")
        .arg(&unsigned)
        .args([
            "classes.dex",
            "lib/arm64-v8a/libsinter_export.so",
            "lib/x86_64/libsinter_export.so",
        ])
        .current_dir(out);
    run(&mut add, "aapt add")?;
    // aapt1 solo conoce hasta API 23: targetSdk moderno y exported.
    let patched = out.join("patched.apk");
    let mut patch = Command::new("python3");
    patch
        .arg("-I")
        .arg(app.join("toolchain/patch_manifest.py"))
        .arg(&unsigned)
        .arg(&patched)
        .arg("35");
    run(&mut patch, "patch_manifest.py")?;
    let aligned = out.join("aligned.apk");
    let mut zipalign = Command::new("zipalign");
    zipalign.args(["-f", "-p", "4"]).arg(&patched).arg(&aligned);
    run(&mut zipalign, "zipalign")?;
    let keystore = debug_keystore()?;
    let signed = out.join("signed.apk");
    let mut sign = Command::new("apksigner");
    sign.arg("sign")
        .arg("--ks")
        .arg(&keystore)
        .args([
            "--ks-pass",
            "pass:android",
            "--key-pass",
            "pass:android",
            "--ks-key-alias",
            "sinter-kit",
        ])
        .arg("--out")
        .arg(&signed)
        .arg(&aligned);
    run(&mut sign, "apksigner sign")?;
    let mut verify = Command::new("apksigner");
    verify.arg("verify").arg(&signed);
    run(&mut verify, "apksigner verify")?;
    Ok(signed)
}

fn write_app_sources(app: &Path, app_name: &str) -> Result<(), String> {
    let java = app.join("src/com/sinterkit/app");
    let toolchain = app.join("toolchain");
    std::fs::create_dir_all(&java).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&toolchain).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(app.join("res/values")).map_err(|e| e.to_string())?;
    for (name, source) in [
        ("Native.java", NATIVE_JAVA),
        ("MainActivity.java", MAIN_ACTIVITY_JAVA),
        ("PanelView.java", PANEL_VIEW_JAVA),
        ("DisplayDecoder.java", DISPLAY_DECODER_JAVA),
        ("MidiUsb.java", MIDI_USB_JAVA),
    ] {
        std::fs::write(java.join(name), source).map_err(|e| e.to_string())?;
    }
    for (name, source) in [
        ("linker.sh", LINKER_SH),
        ("make-stubs.sh", MAKE_STUBS_SH),
        ("unwind_stubs.c", UNWIND_STUBS_C),
        ("patch_manifest.py", PATCH_MANIFEST_PY),
    ] {
        std::fs::write(toolchain.join(name), source).map_err(|e| e.to_string())?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for name in ["linker.sh", "make-stubs.sh"] {
            let path = toolchain.join(name);
            let mut permissions = std::fs::metadata(&path)
                .map_err(|e| e.to_string())?
                .permissions();
            permissions.set_mode(0o755);
            std::fs::set_permissions(&path, permissions).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(app.join("AndroidManifest.xml"), manifest(app_name))
        .map_err(|e| e.to_string())?;
    std::fs::write(
        app.join("res/values/strings.xml"),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources/>\n",
    )
    .map_err(|e| e.to_string())
}

/// Paquete fijo `com.sinterkit.app`: los símbolos JNI dependen de
/// él. Dos instrumentos del SDK no conviven en el mismo móvil
/// hasta que el paquete sea configurable (declarado en docs).
fn manifest(app_name: &str) -> String {
    let label = app_name
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="com.sinterkit.app"
    android:versionCode="1"
    android:versionName="0.1.0">
    <uses-sdk android:minSdkVersion="26" android:targetSdkVersion="30" />
    <uses-feature android:name="android.software.midi" android:required="false" />
    <uses-feature android:name="android.hardware.audio.low_latency" android:required="false" />
    <application
        android:label="{label}"
        android:allowBackup="true"
        android:hardwareAccelerated="true">
        <activity
            android:name=".MainActivity"
            android:launchMode="singleTask"
            android:screenOrientation="sensorLandscape"
            android:configChanges="orientation|screenSize|keyboardHidden|screenLayout|smallestScreenSize|uiMode"
            android:theme="@android:style/Theme.Black.NoTitleBar.Fullscreen">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
"#
    )
}
