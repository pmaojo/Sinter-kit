//! Verificación estricta de seguridad en tiempo real (Real-Time Safety & Zero-Allocation).
//!
//! Utiliza un `GlobalAlloc` personalizado con contador thread-local para asegurar que
//! las operaciones de audio en caliente no realizan absolutamente ninguna asignación
//! dinámica en el heap (`malloc` / `realloc`) en el hilo de procesamiento.

use sinter_kit_synth_api::{AtomicF32, EngineEvent, EngineId, ParamDescriptor, VoiceManager};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::Ordering;

struct CountingAlloc;

thread_local! {
    static TRACKING_ENABLED: Cell<bool> = const { Cell::new(false) };
    static ALLOC_COUNT: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        TRACKING_ENABLED.with(|enabled| {
            if enabled.get() {
                ALLOC_COUNT.with(|c| c.set(c.get() + 1));
            }
        });
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        TRACKING_ENABLED.with(|enabled| {
            if enabled.get() {
                ALLOC_COUNT.with(|c| c.set(c.get() + 1));
            }
        });
        System.dealloc(ptr, layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        TRACKING_ENABLED.with(|enabled| {
            if enabled.get() {
                ALLOC_COUNT.with(|c| c.set(c.get() + 1));
            }
        });
        System.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

fn assert_zero_allocations<R>(f: impl FnOnce() -> R) -> R {
    ALLOC_COUNT.with(|c| c.set(0));
    TRACKING_ENABLED.with(|e| e.set(true));
    let result = f();
    TRACKING_ENABLED.with(|e| e.set(false));
    let count = ALLOC_COUNT.with(|c| c.get());
    assert_eq!(
        count, 0,
        "¡Violación de tiempo real! Se detectaron {count} asignaciones en la ruta crítica"
    );
    result
}

#[test]
fn test_voice_manager_hot_path_zero_allocations() {
    // 1. Construcción (único punto donde se permite preasignar memoria)
    let mut mgr = VoiceManager::new(16);
    mgr.set_fade_from_sample_rate(48000.0, 2.0);

    // 2. Ejecución bajo monitoreo estricto de cero asignaciones
    assert_zero_allocations(|| {
        // Llenar el pool de voces
        for note in 36..52 {
            let v = mgr.allocate(note, 0.8, 1);
            assert!(v.is_some());
        }

        // Provocar robos de voces continuos
        for note in 52..80 {
            let v = mgr.allocate(note, 0.9, 2);
            assert!(v.is_some());
        }

        // Ejecutar rampa de atenuación choke
        for voice in mgr.voices_mut() {
            let _ = voice.process_choke_fade();
        }

        // Liberar notas y panic stop
        for note in 36..80 {
            mgr.release_note(note);
        }
        mgr.release_all();
        mgr.kill_all();
    });
}

#[test]
fn test_atomic_f32_zero_allocations() {
    let param = AtomicF32::new(0.5);

    assert_zero_allocations(|| {
        for i in 0..10_000 {
            param.store(i as f32 * 0.01);
            let val = param.load();
            let _ = param.load_finite(0.0);
            param.store_clamped(val + 1.0, 0.0, 100.0);
            let _ = param.swap(val);
            let _ = param.fetch_add(0.1, Ordering::Relaxed);
            let _ = param.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some(v * 0.99));
        }
    });
}

#[test]
fn test_param_descriptor_scaling_zero_allocations() {
    let desc = ParamDescriptor::with_log_range("Cutoff", 20.0, 20000.0, 1000.0, "Hz");

    assert_zero_allocations(|| {
        for i in 0..5_000 {
            let norm = (i as f32) / 5000.0;
            let hz = desc.from_normalized(norm);
            let back_norm = desc.to_normalized(hz);
            assert!((norm - back_norm).abs() < 1e-4);
        }
    });
}

#[test]
fn test_engine_events_zero_allocations() {
    assert_zero_allocations(|| {
        for note in 0..128 {
            let ev = EngineEvent::note_on(EngineId(2), note, 0.75);
            assert!(ev.is_note_on());
            assert_eq!(ev.note(), Some(note));
            assert_eq!(ev.velocity(), Some(0.75));
            assert_eq!(ev.target, EngineId(2));

            let off = ev.to_note_off().unwrap();
            assert!(off.is_note_off());
            assert_eq!(off.note(), Some(note));
        }
    });
}

#[test]
#[should_panic(expected = "Violación de tiempo real")]
fn negative_control_harness_detects_allocation() {
    assert_zero_allocations(|| {
        let v: Vec<u8> = Vec::with_capacity(1024);
        std::hint::black_box(&v);
    });
}
