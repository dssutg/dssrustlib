// Rust port of utils/math_test.odin: 4 tests with the same names, inputs, and
// expected values as the Odin originals. Odin's `defer delete(...)` bookkeeping
// maps onto Rust ownership; the package ships no allocator-tracking tests in
// Odin, so none are dropped here.

use crate::math::{digit_count_uint64, init_int_sin_table, int_sin, nearly_equal, IntSinAngles};
use std::f64::consts::PI;

// Slow but surely correct implementation of the same function.
fn digit_count_slow(x: u64) -> i64 {
    let mut n = x;
    if n == 0 {
        return 1;
    }
    let mut c = 0;
    while n > 0 {
        n /= 10;
        c += 1;
    }
    c
}

fn assert_count(x: u64) {
    let got = digit_count_uint64(x);
    let want = digit_count_slow(x);
    assert!(
        got == want,
        "digit_count_uint64({}) = {}; want {}",
        x,
        got,
        want
    );
}

#[test]
fn test_digit_count_uint64() {
    for i in 0..=(u16::MAX as u64) {
        let got = digit_count_uint64(i);
        let want = digit_count_slow(i);
        assert!(
            got == want,
            "digit_count_uint64({}) = {}; want {}",
            i,
            got,
            want
        );
    }

    for i in 4..=18 {
        let mut x: u64 = 1;
        for _ in 0..i {
            x *= 10;
        }
        assert_count(x);
    }

    assert_count(u64::MAX);
}

#[test]
fn test_nearly_equal() {
    // (a, b, eps, want)
    let cases: [(f64, f64, f64, bool); 6] = [
        (0.3, 0.30000000000000004, 0.0000001, true),
        (0.30000000000000004, 0.3, 0.0000001, true),
        (4.0, 4.0, 0.0, true),
        (5.0, 2.0, 0.0, false),
        (2.0, 5.0, 0.0, false),
        (2.0, 5.0, 100.0, true),
    ];

    for (a, b, eps, want) in cases {
        let got = nearly_equal(a, b, eps);
        assert!(
            got == want,
            "nearly_equal({}, {}, {}) = {}; want = {}",
            a,
            b,
            eps,
            got,
            want
        );
    }
}

#[test]
fn bench_int_sin() {
    init_int_sin_table();

    let iters = 100;
    for _ in 0..iters {
        for i in -512i64..=512i64 {
            let s = int_sin(i * IntSinAngles as i64 / 360);
            let _ = s;
        }
    }
}

#[test]
fn bench_sin() {
    let iters = 100;
    for _ in 0..iters {
        let mut i: f64 = -512.0;
        while i <= 512.0 {
            let s = (i * PI / 180.0).sin();
            let _ = s;
            i += 1.0;
        }
    }
}
