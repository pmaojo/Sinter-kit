use super::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum TestDest {
    A,
    B,
}

#[test]
fn empty_matrix_resolves_nothing() {
    let matrix: ModMatrix<TestDest, 2> = ModMatrix::new();
    assert_eq!(matrix.route_count(), 0);
    let mut hits = 0;
    matrix.resolve(|_| 1.0, |_, _| hits += 1);
    assert_eq!(hits, 0);
}

#[test]
fn add_route_fills_slots_and_reports_full() {
    let mut matrix: ModMatrix<TestDest, 2> = ModMatrix::new();
    assert!(matrix.add_route(ModRoute::new(ModSource::Velocity, TestDest::A, 1.0)));
    assert!(matrix.add_route(ModRoute::new(ModSource::ModWheel, TestDest::B, 1.0)));
    assert_eq!(matrix.route_count(), 2);
    assert!(!matrix.add_route(ModRoute::new(ModSource::Aftertouch, TestDest::A, 1.0)));
}

#[test]
fn resolve_applies_depth_scaling() {
    let mut matrix: ModMatrix<TestDest, 4> = ModMatrix::new();
    matrix.add_route(ModRoute::new(ModSource::Lfo(0), TestDest::A, 2.0));

    let mut total = 0.0_f32;
    matrix.resolve(
        |source| match source {
            ModSource::Lfo(0) => 0.25,
            _ => 0.0,
        },
        |dest, value| {
            if dest == TestDest::A {
                total += value;
            }
        },
    );
    assert!((total - 0.5).abs() < 1e-6);
}

#[test]
fn disabled_routes_are_skipped() {
    let mut matrix: ModMatrix<TestDest, 2> = ModMatrix::new();
    let mut route = ModRoute::new(ModSource::Constant(1.0), TestDest::A, 1.0);
    route.enabled = false;
    matrix.add_route(route);

    let mut hits = 0;
    matrix.resolve(|_| 1.0, |_, _| hits += 1);
    assert_eq!(hits, 0);
}

#[test]
fn clear_removes_all_routes() {
    let mut matrix: ModMatrix<TestDest, 2> = ModMatrix::new();
    matrix.add_route(ModRoute::new(ModSource::Velocity, TestDest::A, 1.0));
    matrix.clear();
    assert_eq!(matrix.route_count(), 0);
}

#[test]
fn user_slots_build_routes_and_ignore_off_entries() {
    let mut m: ModMatrix<u8, USER_MOD_SLOTS> = ModMatrix::new();
    let slots = [
        UserModSlot {
            source: 1,
            dest: 2,
            amount: 0.5,
        },
        UserModSlot {
            source: 0,
            dest: 2,
            amount: 1.0,
        },
        UserModSlot {
            source: 8,
            dest: 0,
            amount: 1.0,
        },
        UserModSlot {
            source: 7,
            dest: 3,
            amount: -1.0,
        },
    ];
    rebuild_user_matrix(&mut m, &slots, |d| (d > 0).then_some(d));
    assert_eq!(m.route_count(), 2);
    let mut total = 0.0;
    m.resolve(
        |s| match s {
            ModSource::Lfo(0) => 1.0,
            ModSource::ModWheel => 0.5,
            _ => 0.0,
        },
        |d, v| total += v * f32::from(d),
    );
    assert!((total - (0.5 * 2.0 - 0.5 * 3.0)).abs() < 1e-6);
    assert!(user_mod_source(9).is_none());
}
