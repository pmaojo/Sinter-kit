//! Android: Activity Java + AudioTrack + Canvas vía JNI.
//!
//! Patrón probado en rackai `android/`: sin NDK ni Oboe. La
//! Activity que genera la CLI (`com.sinterkit.app`) dibuja la
//! display list del panel en un Canvas, manda toques y MIDI USB, y
//! un hilo tira bloques de audio con `AudioTrack` bloqueante. El
//! shim del proyecto solo invoca [`export_android_instrument!`].

mod encode;
mod runtime;

pub use encode::encode_display_list;
pub use runtime::{AndroidRuntime, TouchAction};

/// Genera los símbolos JNI de `com.sinterkit.app.Native` para un
/// instrumento. Uso en el shim que genera la CLI:
///
/// ```ignore
/// sinter_kit_host::export_android_instrument!(
///     mi_sinte::Instrument, mi_sinte::PANEL_YAML, mi_sinte::THEME_YAML);
/// ```
#[macro_export]
macro_rules! export_android_instrument {
    ($instrument:ty, $panel:expr, $theme:expr) => {
        type SinterAndroidRuntime = $crate::android::AndroidRuntime<$instrument>;

        fn sinter_runtime<'a>(handle: i64) -> Option<&'a SinterAndroidRuntime> {
            if handle == 0 {
                None
            } else {
                // SAFETY: el handle lo creó `create` con Box::into_raw
                // y solo lo libera `destroy`; Java no lo inventa.
                Some(unsafe { &*(handle as *const SinterAndroidRuntime) })
            }
        }

        #[no_mangle]
        pub extern "system" fn Java_com_sinterkit_app_Native_create<'caller>(
            _env: $crate::android::jni::EnvUnowned<'caller>,
            _class: $crate::android::jni::objects::JClass<'caller>,
            sample_rate: i32,
        ) -> i64 {
            match SinterAndroidRuntime::new($panel, $theme, sample_rate.max(8_000) as f32) {
                Ok(runtime) => Box::into_raw(Box::new(runtime)) as i64,
                Err(_) => 0,
            }
        }

        #[no_mangle]
        pub extern "system" fn Java_com_sinterkit_app_Native_destroy<'caller>(
            _env: $crate::android::jni::EnvUnowned<'caller>,
            _class: $crate::android::jni::objects::JClass<'caller>,
            handle: i64,
        ) {
            if handle != 0 {
                // SAFETY: ver `sinter_runtime`; un solo destroy.
                drop(unsafe { Box::from_raw(handle as *mut SinterAndroidRuntime) });
            }
        }

        #[no_mangle]
        pub extern "system" fn Java_com_sinterkit_app_Native_render<'caller>(
            mut env: $crate::android::jni::EnvUnowned<'caller>,
            _class: $crate::android::jni::objects::JClass<'caller>,
            handle: i64,
            out: $crate::android::jni::objects::JFloatArray<'caller>,
            frames: i32,
        ) {
            let Some(runtime) = sinter_runtime(handle) else {
                return;
            };
            let frames = frames.clamp(0, 4096) as usize;
            thread_local! {
                static SCRATCH: std::cell::RefCell<Vec<f32>> =
                    const { std::cell::RefCell::new(Vec::new()) };
            }
            let outcome = env.with_env(|env| -> Result<(), $crate::android::jni::errors::Error> {
                SCRATCH.with(|scratch| {
                    let mut buffer = scratch.borrow_mut();
                    buffer.resize(frames * 2, 0.0);
                    runtime.render(&mut buffer);
                    env.set_float_array_region(&out, 0, &buffer)
                })
            });
            outcome.resolve::<$crate::android::jni::errors::ThrowRuntimeExAndDefault>();
        }

        #[no_mangle]
        pub extern "system" fn Java_com_sinterkit_app_Native_pointer<'caller>(
            _env: $crate::android::jni::EnvUnowned<'caller>,
            _class: $crate::android::jni::objects::JClass<'caller>,
            handle: i64,
            action: i32,
            x: f32,
            y: f32,
            now_ms: i64,
        ) {
            if let Some(runtime) = sinter_runtime(handle) {
                let action = match action {
                    0 => $crate::android::TouchAction::Down,
                    1 => $crate::android::TouchAction::Move,
                    _ => $crate::android::TouchAction::Up,
                };
                runtime.pointer(action, x, y, now_ms.max(0) as u64);
            }
        }

        #[no_mangle]
        pub extern "system" fn Java_com_sinterkit_app_Native_midi<'caller>(
            mut env: $crate::android::jni::EnvUnowned<'caller>,
            _class: $crate::android::jni::objects::JClass<'caller>,
            handle: i64,
            data: $crate::android::jni::objects::JByteArray<'caller>,
            count: i32,
        ) {
            let Some(runtime) = sinter_runtime(handle) else {
                return;
            };
            let outcome = env.with_env(|env| -> Result<(), $crate::android::jni::errors::Error> {
                let bytes = env.convert_byte_array(&data)?;
                let count = (count.max(0) as usize).min(bytes.len());
                runtime.midi(&bytes[..count]);
                Ok(())
            });
            outcome.resolve::<$crate::android::jni::errors::ThrowRuntimeExAndDefault>();
        }

        #[no_mangle]
        pub extern "system" fn Java_com_sinterkit_app_Native_display<'caller>(
            mut env: $crate::android::jni::EnvUnowned<'caller>,
            _class: $crate::android::jni::objects::JClass<'caller>,
            handle: i64,
            dt: f32,
        ) -> $crate::android::jni::sys::jbyteArray {
            let Some(bytes) = sinter_runtime(handle).and_then(|r| r.display(dt)) else {
                return std::ptr::null_mut();
            };
            let outcome = env.with_env(
                |env| -> Result<
                    $crate::android::jni::sys::jbyteArray,
                    $crate::android::jni::errors::Error,
                > { Ok(env.byte_array_from_slice(&bytes)?.into_raw()) },
            );
            outcome.resolve::<$crate::android::jni::errors::ThrowRuntimeExAndDefault>()
        }

        #[no_mangle]
        pub extern "system" fn Java_com_sinterkit_app_Native_panelSize<'caller>(
            mut env: $crate::android::jni::EnvUnowned<'caller>,
            _class: $crate::android::jni::objects::JClass<'caller>,
            handle: i64,
            out: $crate::android::jni::objects::JFloatArray<'caller>,
        ) {
            let Some(runtime) = sinter_runtime(handle) else {
                return;
            };
            let (w, h) = runtime.panel_size();
            let outcome = env.with_env(|env| -> Result<(), $crate::android::jni::errors::Error> {
                env.set_float_array_region(&out, 0, &[w, h])
            });
            outcome.resolve::<$crate::android::jni::errors::ThrowRuntimeExAndDefault>();
        }
    };
}

/// Reexport para la macro: el shim no depende de `jni` directamente.
pub use jni;
