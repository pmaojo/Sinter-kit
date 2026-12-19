//! Cero asignaciones en `process` del patch modular (con feedback),
//! con el mismo arnés contador que `sinter-kit-synth-api`.

use sinter_kit_graph::{modular_patch, GraphRuntime};
use sinter_kit_synth_api::SynthEngine;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct CountingAlloc;

thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        TRACKING.with(|t| {
            if t.get() {
                COUNT.with(|c| c.set(c.get() + 1));
            }
        });
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        TRACKING.with(|t| {
            if t.get() {
                COUNT.with(|c| c.set(c.get() + 1));
            }
        });
        System.dealloc(ptr, layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        TRACKING.with(|t| {
            if t.get() {
                COUNT.with(|c| c.set(c.get() + 1));
            }
        });
        System.realloc(ptr, layout, size)
    }
}

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

#[test]
fn process_allocates_nothing() {
    let mut rt = GraphRuntime::build(&modular_patch()).unwrap();
    rt.prepare(48_000.0, 128);
    rt.note_on(45, 0.9);
    let cutoff = rt.param_handle("filter", "cutoff").unwrap();
    let (mut l, mut r) = ([0.0f32; 128], [0.0f32; 128]);
    for _ in 0..50 {
        l.fill(0.0);
        r.fill(0.0);
        rt.process(&mut l, &mut r);
    }
    COUNT.with(|c| c.set(0));
    TRACKING.with(|t| t.set(true));
    for i in 0..500 {
        cutoff.set(400.0 + i as f32 * 4.0);
        l.fill(0.0);
        r.fill(0.0);
        rt.process(&mut l, &mut r);
    }
    TRACKING.with(|t| t.set(false));
    assert_eq!(COUNT.with(Cell::get), 0, "process no debe asignar");
    assert!(l.iter().any(|s| s.abs() > 0.001), "y debe sonar");
}
