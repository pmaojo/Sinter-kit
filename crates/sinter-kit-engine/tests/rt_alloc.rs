//! Verifica mecánicamente cero asignaciones en `StudioEngine::process_block`
//! y en `ReclaimerHandle::retire` usando un `GlobalAlloc` contador.

use sinter_kit_engine::{AudioEffect, DelayLine, Reclaimer, StudioEngine};
use sinter_kit_synth_api::{EngineEvent, EngineEventKind, SynthEngine};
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
static ALLOC: CountingAlloc = CountingAlloc;

fn assert_zero_allocs(f: impl FnOnce()) {
    COUNT.with(|c| c.set(0));
    TRACKING.with(|t| t.set(true));
    f();
    TRACKING.with(|t| t.set(false));
    let count = COUNT.with(Cell::get);
    assert_eq!(count, 0, "se detectaron {count} asignaciones en ruta RT");
}

struct RtSine {
    phase: f32,
    gate: bool,
}

impl SynthEngine for RtSine {
    fn name(&self) -> &str {
        "rt-sine"
    }
    fn note_on(&mut self, _note: u8, _velocity: f32) {
        self.gate = true;
    }
    fn note_off(&mut self, _note: u8) {
        self.gate = false;
    }
    fn reset(&mut self) {
        self.gate = false;
        self.phase = 0.0;
    }
    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        sample_rate: f32,
    ) {
        for ev in events {
            match ev.kind {
                EngineEventKind::NoteOn { note, velocity } => self.note_on(note, velocity),
                EngineEventKind::NoteOff { note } => self.note_off(note),
                _ => {}
            }
        }
        if !self.gate {
            return;
        }
        let inc = std::f32::consts::TAU * 440.0 / sample_rate;
        for (l, r) in output_l.iter_mut().zip(output_r.iter_mut()) {
            let s = self.phase.sin() * 0.25;
            *l += s;
            *r += s;
            self.phase = (self.phase + inc) % std::f32::consts::TAU;
        }
    }
}

struct RtDelay(DelayLine);
impl AudioEffect for RtDelay {
    fn name(&self) -> &str {
        "rt-delay"
    }
    fn process(&mut self, l: &mut [f32], r: &mut [f32], _sr: f32) {
        self.0.process(l, r, 4);
    }
    fn latency_samples(&self) -> usize {
        4
    }
}

#[test]
fn studio_process_block_and_reclaimer_retire_zero_allocations() {
    let mut studio = StudioEngine::new();
    let t0 = studio.add_track(
        "t0",
        Box::new(RtSine {
            phase: 0.0,
            gate: false,
        }),
    );
    let t1 = studio.add_track(
        "t1",
        Box::new(RtSine {
            phase: 0.0,
            gate: false,
        }),
    );
    studio
        .track_mut(t0)
        .unwrap()
        .inserts
        .push(Box::new(RtDelay(DelayLine::with_capacity(16))));
    studio.track_mut(t0).unwrap().strip.sends[0] = 0.3;
    studio.prepare(48_000.0, 256);

    let mut out_l = vec![0.0f32; 256];
    let mut out_r = vec![0.0f32; 256];
    let events = [
        EngineEvent::note_on(t0, 60, 0.8),
        EngineEvent::note_on(t1, 64, 0.8),
    ];

    let (reclaimer, handle) = Reclaimer::<Vec<f32>>::spawn(16);
    let retired_buf = Box::new(vec![0.0f32; 128]);

    assert_zero_allocs(|| {
        studio.process_block(&mut out_l, &mut out_r, &events);
        studio.process_block(&mut out_l, &mut out_r, &[]);
        assert!(handle.retire(retired_buf).is_ok());
    });

    drop(reclaimer);
    assert!(out_l.iter().any(|&s| s.abs() > 0.05));
}
