use super::*;
use std::sync::Arc;
use std::thread;

#[test]
fn new_and_load() {
    let param = AtomicF32::new(0.75);
    assert_eq!(param.load(), 0.75);
}

#[test]
fn store_and_load() {
    let param = AtomicF32::new(0.0);
    param.store(0.42);
    assert_eq!(param.load(), 0.42);
}

#[test]
fn default_is_zero() {
    let param = AtomicF32::default();
    assert_eq!(param.load(), 0.0);
}

#[test]
fn swap_returns_previous() {
    let param = AtomicF32::new(1.0);
    let prev = param.swap(0.5);
    assert_eq!(prev, 1.0);
    assert_eq!(param.load(), 0.5);
}

#[test]
fn clone_is_independent() {
    let a = AtomicF32::new(0.8);
    let b = a.clone();
    b.store(0.2);
    assert_eq!(a.load(), 0.8);
    assert_eq!(b.load(), 0.2);
}

#[test]
fn handles_negative_values() {
    let param = AtomicF32::new(-1.0);
    assert_eq!(param.load(), -1.0);
    param.store(-0.5);
    assert_eq!(param.load(), -0.5);
}

#[test]
fn handles_special_values() {
    let param = AtomicF32::new(f32::INFINITY);
    assert!(param.load().is_infinite());

    param.store(f32::NEG_INFINITY);
    assert!(param.load().is_infinite());
    assert!(param.load().is_sign_negative());
}

#[test]
fn bit_level_fidelity() {
    let values = [
        0.0_f32,
        -0.0,
        1.0,
        -1.0,
        f32::MIN_POSITIVE,
        f32::MAX,
        f32::EPSILON,
        std::f32::consts::PI,
    ];
    for &v in &values {
        let param = AtomicF32::new(v);
        assert_eq!(
            param.load().to_bits(),
            v.to_bits(),
            "Fidelidad fallida para {v}"
        );
    }
}

#[test]
fn repr_transparent_layout() {
    assert_eq!(std::mem::size_of::<AtomicF32>(), std::mem::size_of::<f32>());
    assert_eq!(
        std::mem::align_of::<AtomicF32>(),
        std::mem::align_of::<AtomicU32>()
    );
}

#[test]
fn load_finite_sanitization() {
    let p = AtomicF32::new(0.5);
    assert_eq!(p.load_finite(1.0), 0.5);

    p.store(f32::NAN);
    assert_eq!(p.load_finite(0.0), 0.0);

    p.store(f32::INFINITY);
    assert_eq!(p.load_finite(-1.0), -1.0);
}

#[test]
fn store_clamped_bounds() {
    let p = AtomicF32::new(0.0);
    p.store_clamped(1.5, 0.0, 1.0);
    assert_eq!(p.load(), 1.0);

    p.store_clamped(-0.5, 0.0, 1.0);
    assert_eq!(p.load(), 0.0);

    p.store_clamped(f32::NAN, 0.2, 0.8);
    assert_eq!(p.load(), 0.2);
}

#[test]
fn fetch_add_and_update() {
    let p = AtomicF32::new(10.0);
    let prev = p.fetch_add(5.5, Ordering::SeqCst);
    assert_eq!(prev, 10.0);
    assert_eq!(p.load(), 15.5);

    let res = p.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| Some(v * 2.0));
    assert_eq!(res, Ok(15.5));
    assert_eq!(p.load(), 31.0);
}

#[test]
fn formatting_and_equality() {
    let a = AtomicF32::new(2.75);
    let b = AtomicF32::new(2.75);
    assert_eq!(a, b);
    assert_eq!(format!("{:?}", a), "AtomicF32(2.75)");
    assert_eq!(format!("{}", a), "2.75");
}

#[test]
fn multithreaded_torture_test_no_torn_reads() {
    let candidates = [
        0.0_f32,
        1.23456,
        -987.654,
        1e6,
        f32::MIN_POSITIVE,
        std::f32::consts::E,
    ];
    let param = Arc::new(AtomicF32::new(0.0));
    let num_iterations = 20_000;

    let writer_param = param.clone();
    let writer = thread::spawn(move || {
        for i in 0..num_iterations {
            let val = candidates[i % candidates.len()];
            writer_param.store(val);
        }
    });

    let reader_param = param.clone();
    let reader = thread::spawn(move || {
        for _ in 0..num_iterations {
            let observed = reader_param.load();
            assert!(
                candidates
                    .iter()
                    .any(|&c| c.to_bits() == observed.to_bits()),
                "Lectura fragmentada/corrupta detectada: {observed}"
            );
        }
    });

    writer.join().unwrap();
    reader.join().unwrap();
}
