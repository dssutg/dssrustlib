// Every test vector and assertion is kept; allocator plumbing is replaced by ordinary Rust slices and `String`.

use crate::fixed::*;

fn floored_mod(a: i32, b: i32) -> i32 {
    let r = a % b;
    if r != 0 && ((r < 0) != (b < 0)) {
        return r + b;
    }
    return r;
}

fn append_u32_decimal(out: &mut Vec<u8>, value: u32) {
    if value == 0 {
        out.push(b'0');
        return;
    }
    let mut digits = [0u8; 10];
    let mut n = 0usize;
    let mut v = value;
    while v > 0 {
        digits[n] = b'0' + (v % 10) as u8;
        v /= 10;
        n += 1;
    }
    while n > 0 {
        n -= 1;
        out.push(digits[n]);
    }
    return;
}

#[test]
fn test_fixed_4_4_unsigned() {
    const I_SHIFT: u32 = 4;
    const F_MASK: u8 = 15;
    const F_ULP: f64 = 0.0625;
    let mut c = 0u32;
    while c < 256 {
        let raw = c as u8;
        let fv = Fixed::<u8, 4> { i: raw };
        let i = raw >> I_SHIFT;
        let f = raw & F_MASK;
        let expected = i as f64 + F_ULP * f as f64;
        assert!(
            to_f64(fv) == expected,
            "Expected Fixed(u8, 4)({}) to equal {:.5}, got {:.5}",
            raw,
            expected,
            to_f64(fv)
        );
        c += 1;
    }
    return;
}

#[test]
fn test_fixed_4_4_signed() {
    const I_SHIFT: u32 = 4;
    const F_MASK: i8 = 15;
    const F_ULP: f64 = 0.0625;
    let mut c = 0u32;
    while c < 256 {
        let raw = c as i8;
        let fv = Fixed::<i8, 4> { i: raw };
        let f = raw & F_MASK;
        let expected: f64;
        if c < 128 {
            let i = raw >> I_SHIFT;
            expected = i as f64 + F_ULP * f as f64;
        } else {
            let mut i: i8 = -8;
            i += (raw & 0b0111_0000) >> I_SHIFT;
            expected = i as f64 + F_ULP * f as f64;
        }
        assert!(
            to_f64(fv) == expected,
            "Expected Fixed(i8, 4)({}, {}) to equal {:.5}, got {:.5}",
            c,
            raw,
            expected,
            to_f64(fv)
        );
        c += 1;
    }
    return;
}

fn floor_div_i64(x: i64, y: i64, scale: u32, sat: bool) -> i64 {
    let n = (x as i128) << scale;
    let mut q = n / (y as i128);
    let r = n % (y as i128);
    if r != 0 && ((r < 0) != (y < 0)) {
        q -= 1;
    }
    if sat {
        let lo = i64::MIN as i128;
        let hi = i64::MAX as i128;
        if q < lo {
            q = lo;
        }
        if q > hi {
            q = hi;
        }
    }
    return q as i64;
}

fn udiv_u64(x: u64, y: u64, scale: u32, sat: bool) -> u64 {
    let mut q = ((x as u128) << scale) / (y as u128);
    if sat {
        let hi = u64::MAX as u128;
        if q > hi {
            q = hi;
        }
    }
    return q as u64;
}

#[test]
fn test_fixed_point_div_64() {
    let values: [i64; 10] = [
        1,
        -1,
        3,
        -7,
        1 << 40,
        -(1 << 40),
        123456789,
        -987654321,
        i64::MAX,
        i64::MIN + 1,
    ];
    let mut i = 0usize;
    while i < values.len() {
        let x = values[i];
        let mut j = 0usize;
        while j < values.len() {
            let y = values[j];
            assert_eq!(x.fixed_div(y, 62), floor_div_i64(x, y, 62, false));
            assert_eq!(x.fixed_div_sat(y, 62), floor_div_i64(x, y, 62, true));
            assert_eq!(x.fixed_div(y, 32), floor_div_i64(x, y, 32, false));
            assert_eq!(x.fixed_div_sat(y, 32), floor_div_i64(x, y, 32, true));

            let ux = x as u64;
            let uy = y as u64;
            assert_eq!(ux.fixed_div(uy, 64), udiv_u64(ux, uy, 64, false));
            assert_eq!(ux.fixed_div_sat(uy, 64), udiv_u64(ux, uy, 64, true));
            assert_eq!(ux.fixed_div(uy, 32), udiv_u64(ux, uy, 32, false));
            assert_eq!(ux.fixed_div_sat(uy, 32), udiv_u64(ux, uy, 32, true));
            j += 1;
        }
        i += 1;
    }
    return;
}

fn check_init_f64_i8_4(val: f64, raw: i8, ok: bool) {
    let mut x = Fixed::<i8, 4> { i: 0 };
    let got_ok = init_from_f64(&mut x, val);
    assert!(
        x.i == raw && got_ok == ok,
        "Fixed(i8, 4) from {}: expected {} ({}), got {} ({})",
        val,
        raw,
        ok,
        x.i,
        got_ok
    );
    return;
}

fn check_init_f64_u8_4(val: f64, raw: u8, ok: bool) {
    let mut x = Fixed::<u8, 4> { i: 0 };
    let got_ok = init_from_f64(&mut x, val);
    assert!(
        x.i == raw && got_ok == ok,
        "Fixed(u8, 4) from {}: expected {} ({}), got {} ({})",
        val,
        raw,
        ok,
        x.i,
        got_ok
    );
    return;
}

fn check_init_f64_i64_32(val: f64, raw: i64, ok: bool) {
    let mut x = Fixed::<i64, 32> { i: 0 };
    let got_ok = init_from_f64(&mut x, val);
    assert!(
        x.i == raw && got_ok == ok,
        "Fixed(i64, 32) from {}: expected {} ({}), got {} ({})",
        val,
        raw,
        ok,
        x.i,
        got_ok
    );
    return;
}

fn check_init_f64_i128_64(val: f64, raw: i128, ok: bool) {
    let mut x = Fixed::<i128, 64> { i: 0 };
    let got_ok = init_from_f64(&mut x, val);
    assert!(
        x.i == raw && got_ok == ok,
        "Fixed(i128, 64) from {}: expected {} ({}), got {} ({})",
        val,
        raw,
        ok,
        x.i,
        got_ok
    );
    return;
}

fn check_init_f64_u128_0(val: f64, raw: u128, ok: bool) {
    let mut x = Fixed::<u128, 0> { i: 0 };
    let got_ok = init_from_f64(&mut x, val);
    assert!(
        x.i == raw && got_ok == ok,
        "Fixed(u128, 0) from {}: expected {} ({}), got {} ({})",
        val,
        raw,
        ok,
        x.i,
        got_ok
    );
    return;
}

fn check_init_f64_i32_16(val: f64, raw: i32, ok: bool) {
    let mut x = Fixed::<i32, 16> { i: 0 };
    let got_ok = init_from_f64(&mut x, val);
    assert!(
        x.i == raw && got_ok == ok,
        "Fixed(i32, 16) from {}: expected {} ({}), got {} ({})",
        val,
        raw,
        ok,
        x.i,
        got_ok
    );
    return;
}

#[test]
fn test_init_from_f64() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;

    check_init_f64_i8_4(0.0, 0, true);
    check_init_f64_i8_4(1.5, 24, true);
    check_init_f64_i8_4(-1.5, -24, true);
    check_init_f64_i8_4(1.99, 31, true);
    check_init_f64_i8_4(-1.99, -31, true);
    check_init_f64_i8_4(0.03, 0, true);
    check_init_f64_i8_4(7.9375, 127, true);
    check_init_f64_i8_4(-8.0, -128, true);
    check_init_f64_i8_4(8.0, 127, false);
    check_init_f64_i8_4(-8.0625, -128, false);
    check_init_f64_i8_4(1000.0, 127, false);
    check_init_f64_i8_4(-1e300, -128, false);
    check_init_f64_i8_4(inf, 127, false);
    check_init_f64_i8_4(-inf, -128, false);
    check_init_f64_i8_4(nan, 0, false);

    check_init_f64_u8_4(15.9375, 255, true);
    check_init_f64_u8_4(-0.03, 0, true);
    check_init_f64_u8_4(16.0, 255, false);
    check_init_f64_u8_4(-0.0625, 0, false);
    check_init_f64_u8_4(nan, 0, false);

    check_init_f64_i64_32(2147483647.5, 0x7fff_ffff_8000_0000, true);
    check_init_f64_i64_32(-2147483648.0, i64::MIN, true);
    check_init_f64_i64_32(2147483648.0, i64::MAX, false);
    check_init_f64_i64_32(1e10, i64::MAX, false);

    check_init_f64_i128_64(-9223372036854775808.0, i128::MIN, true);
    check_init_f64_i128_64(9223372036854775808.0, i128::MAX, false);

    check_init_f64_u128_0(
        170141183460469231731687303715884105728.0,
        170141183460469231731687303715884105728u128,
        true,
    );
    check_init_f64_u128_0(340282366920938463463374607431768211456.0, u128::MAX, false);

    check_init_f64_i32_16(1.5, 98304, true);
    check_init_f64_i32_16(-32769.0, i32::MIN, false);

    let mut c = 0u32;
    while c < 256 {
        let x = Fixed::<i8, 4> { i: c as i8 };
        let mut y = Fixed::<i8, 4> { i: 0 };
        let ok = init_from_f64(&mut y, to_f64(x));
        assert!(
            ok && x == y,
            "Fixed(i8, 4) round trip of {}: got {} ({})",
            x.i,
            y.i,
            ok
        );

        let ux = Fixed::<u8, 4> { i: c as u8 };
        let mut uy = Fixed::<u8, 4> { i: 0 };
        let ok2 = init_from_f64(&mut uy, to_f64(ux));
        assert!(
            ok2 && ux == uy,
            "Fixed(u8, 4) round trip of {}: got {} ({})",
            ux.i,
            uy.i,
            ok2
        );
        c += 1;
    }
    return;
}

fn check_init_from_parts_i8(w: u32) {
    let mut i = 0i32;
    while i < 256 {
        let mut f = 0i32;
        while f < 256 {
            let mut x = Fixed::<i8, 0> { i: 0 };
            // Use a match to select the compile-time width without a trait.
            match w {
                0 => {
                    let mut v = Fixed::<i8, 0> { i: 0 };
                    init_from_parts(&mut v, i as i8, f as i8);
                    x.i = v.i;
                }
                1 => {
                    let mut v = Fixed::<i8, 1> { i: 0 };
                    init_from_parts(&mut v, i as i8, f as i8);
                    x.i = v.i;
                }
                2 => {
                    let mut v = Fixed::<i8, 2> { i: 0 };
                    init_from_parts(&mut v, i as i8, f as i8);
                    x.i = v.i;
                }
                3 => {
                    let mut v = Fixed::<i8, 3> { i: 0 };
                    init_from_parts(&mut v, i as i8, f as i8);
                    x.i = v.i;
                }
                4 => {
                    let mut v = Fixed::<i8, 4> { i: 0 };
                    init_from_parts(&mut v, i as i8, f as i8);
                    x.i = v.i;
                }
                5 => {
                    let mut v = Fixed::<i8, 5> { i: 0 };
                    init_from_parts(&mut v, i as i8, f as i8);
                    x.i = v.i;
                }
                6 => {
                    let mut v = Fixed::<i8, 6> { i: 0 };
                    init_from_parts(&mut v, i as i8, f as i8);
                    x.i = v.i;
                }
                _ => {
                    let mut v = Fixed::<i8, 7> { i: 0 };
                    init_from_parts(&mut v, i as i8, f as i8);
                    x.i = v.i;
                }
            }
            let want = ((i * (1i32 << w) + (f & ((1i32 << w) - 1))) as i8) as i32;
            assert!(
                x.i as i32 == want,
                "Fixed(i8, {}) from parts {}, {}: expected {}, got {}",
                w,
                i as i8,
                f as i8,
                want,
                x.i
            );
            f += 1;
        }
        i += 1;
    }
    return;
}

fn check_init_from_parts_u8(w: u32) {
    let mut i = 0i32;
    while i < 256 {
        let mut f = 0i32;
        while f < 256 {
            let got: u8;
            match w {
                0 => {
                    let mut v = Fixed::<u8, 0> { i: 0 };
                    init_from_parts(&mut v, i as u8, f as u8);
                    got = v.i;
                }
                1 => {
                    let mut v = Fixed::<u8, 1> { i: 0 };
                    init_from_parts(&mut v, i as u8, f as u8);
                    got = v.i;
                }
                2 => {
                    let mut v = Fixed::<u8, 2> { i: 0 };
                    init_from_parts(&mut v, i as u8, f as u8);
                    got = v.i;
                }
                3 => {
                    let mut v = Fixed::<u8, 3> { i: 0 };
                    init_from_parts(&mut v, i as u8, f as u8);
                    got = v.i;
                }
                4 => {
                    let mut v = Fixed::<u8, 4> { i: 0 };
                    init_from_parts(&mut v, i as u8, f as u8);
                    got = v.i;
                }
                5 => {
                    let mut v = Fixed::<u8, 5> { i: 0 };
                    init_from_parts(&mut v, i as u8, f as u8);
                    got = v.i;
                }
                6 => {
                    let mut v = Fixed::<u8, 6> { i: 0 };
                    init_from_parts(&mut v, i as u8, f as u8);
                    got = v.i;
                }
                7 => {
                    let mut v = Fixed::<u8, 7> { i: 0 };
                    init_from_parts(&mut v, i as u8, f as u8);
                    got = v.i;
                }
                _ => {
                    let mut v = Fixed::<u8, 8> { i: 0 };
                    init_from_parts(&mut v, i as u8, f as u8);
                    got = v.i;
                }
            }
            let want = ((i * (1i32 << w) + (f & ((1i32 << w) - 1))) as u8) as i32;
            assert!(
                got as i32 == want,
                "Fixed(u8, {}) from parts {}, {}: expected {}, got {}",
                w,
                i as u8,
                f as u8,
                want,
                got
            );
            f += 1;
        }
        i += 1;
    }
    return;
}

#[test]
fn test_init_from_parts_8() {
    let mut w = 0u32;
    while w < 8 {
        check_init_from_parts_i8(w);
        w += 1;
    }
    let mut wu = 0u32;
    while wu <= 8 {
        check_init_from_parts_u8(wu);
        wu += 1;
    }
    return;
}

fn check_to_f64_i64(w: u32, raw: i64, want: f64) {
    let got: f64;
    match w {
        0 => got = to_f64(Fixed::<i64, 0> { i: raw }),
        32 => got = to_f64(Fixed::<i64, 32> { i: raw }),
        _ => got = to_f64(Fixed::<i64, 63> { i: raw }),
    }
    assert!(
        got == want,
        "Fixed(i64, {})({}): expected {}, got {}",
        w,
        raw,
        want,
        got
    );
    return;
}

fn check_to_f64_u64(w: u32, raw: u64, want: f64) {
    let got: f64;
    match w {
        0 => got = to_f64(Fixed::<u64, 0> { i: raw }),
        32 => got = to_f64(Fixed::<u64, 32> { i: raw }),
        _ => got = to_f64(Fixed::<u64, 64> { i: raw }),
    }
    assert!(
        got == want,
        "Fixed(u64, {})({}): expected {}, got {}",
        w,
        raw,
        want,
        got
    );
    return;
}

fn check_to_f64_i128(w: u32, raw: i128, want: f64) {
    let got: f64;
    match w {
        0 => got = to_f64(Fixed::<i128, 0> { i: raw }),
        64 => got = to_f64(Fixed::<i128, 64> { i: raw }),
        _ => got = to_f64(Fixed::<i128, 127> { i: raw }),
    }
    assert!(
        got == want,
        "Fixed(i128, {})({}): expected {}, got {}",
        w,
        raw,
        want,
        got
    );
    return;
}

fn check_to_f64_u128(w: u32, raw: u128, want: f64) {
    let got: f64;
    match w {
        0 => got = to_f64(Fixed::<u128, 0> { i: raw }),
        64 => got = to_f64(Fixed::<u128, 64> { i: raw }),
        _ => got = to_f64(Fixed::<u128, 128> { i: raw }),
    }
    assert!(
        got == want,
        "Fixed(u128, {})({}): expected {}, got {}",
        w,
        raw,
        want,
        got
    );
    return;
}

#[test]
fn test_to_f64_wide() {
    check_to_f64_i64(0, i64::MAX, (1u64 << 63) as f64);
    check_to_f64_i64(0, i64::MIN, -((1u64 << 63) as f64));
    check_to_f64_i64(0, (1i64 << 53) + 1, (1i64 << 53) as f64);
    check_to_f64_i64(0, (1i64 << 53) + 3, ((1i64 << 53) + 4) as f64);
    check_to_f64_i64(0, -((1i64 << 53) + 1), -((1i64 << 53) as f64));
    check_to_f64_i64(32, i64::MAX, (1u64 << 31) as f64);
    check_to_f64_i64(32, 1, 1.0 / ((1u64 << 32) as f64));
    check_to_f64_i64(63, -1, -1.0 / ((1u64 << 63) as f64));
    check_to_f64_u64(0, u64::MAX, 2.0f64.powi(64));
    check_to_f64_u64(0, (1u64 << 63) + (1u64 << 10), (1u64 << 63) as f64);
    check_to_f64_u64(
        0,
        (1u64 << 63) + (1u64 << 10) + 1,
        ((1u64 << 63) + (1u64 << 11)) as f64,
    );
    check_to_f64_u64(64, u64::MAX, 1.0);
    check_to_f64_u64(64, 1u64 << 63, 0.5);
    check_to_f64_i128(0, (1i128 << 100) + (1i128 << 47), (1i128 << 100) as f64);
    check_to_f64_i128(
        0,
        (1i128 << 100) + (1i128 << 47) + 1,
        ((1i128 << 100) + (1i128 << 48)) as f64,
    );
    check_to_f64_i128(
        0,
        (1i128 << 100) + (3i128 << 47),
        ((1i128 << 100) + (1i128 << 49)) as f64,
    );
    check_to_f64_i128(
        0,
        -((1i128 << 100) + (1i128 << 47) + 1),
        -(((1i128 << 100) + (1i128 << 48)) as f64),
    );
    check_to_f64_i128(64, i128::MAX, (1u128 << 63) as f64);
    check_to_f64_i128(64, i128::MIN, -((1u128 << 63) as f64));
    check_to_f64_i128(127, i128::MIN, -1.0);
    check_to_f64_u128(0, u128::MAX, 2.0f64.powi(128));
    check_to_f64_u128(
        0,
        (1u128 << 127) + (1u128 << 74) + 1,
        ((1u128 << 127) + (1u128 << 75)) as f64,
    );
    check_to_f64_u128(64, 1, 1.0 / ((1u128 << 64) as f64));
    check_to_f64_u128(128, u128::MAX, 1.0);
    return;
}

#[test]
fn test_add_sub_wrap() {
    let mut a = 0u32;
    while a < 256 {
        let mut b = 0u32;
        while b < 256 {
            let x = Fixed4_4 { i: a as i8 };
            let y = Fixed4_4 { i: b as i8 };
            assert!(
                add(x, y).i == (a as i8).wrapping_add(b as i8),
                "Fixed4_4 {} + {}: got {}",
                x.i,
                y.i,
                add(x, y).i
            );
            assert!(
                sub(x, y).i == (a as i8).wrapping_sub(b as i8),
                "Fixed4_4 {} - {}: got {}",
                x.i,
                y.i,
                sub(x, y).i
            );

            let ux = Fixed::<u8, 4> { i: a as u8 };
            let uy = Fixed::<u8, 4> { i: b as u8 };
            assert!(
                add(ux, uy).i == (a as u8).wrapping_add(b as u8),
                "Fixed(u8, 4) {} + {}: got {}",
                ux.i,
                uy.i,
                add(ux, uy).i
            );
            assert!(
                sub(ux, uy).i == (a as u8).wrapping_sub(b as u8),
                "Fixed(u8, 4) {} - {}: got {}",
                ux.i,
                uy.i,
                sub(ux, uy).i
            );
            b += 1;
        }
        a += 1;
    }
    assert_eq!(
        add(Fixed16_16 { i: i32::MAX }, Fixed16_16 { i: 1 }).i,
        i32::MIN
    );
    assert_eq!(
        sub(Fixed16_16 { i: i32::MIN }, Fixed16_16 { i: 1 }).i,
        i32::MAX
    );
    assert_eq!(
        sub(Fixed::<u128, 64> { i: 0 }, Fixed::<u128, 64> { i: 1 }).i,
        u128::MAX
    );
    return;
}

fn check_write_8_signed(w: u32) {
    let mut scale = 1i32;
    let mut k = 0u32;
    while k < w {
        scale *= 5;
        k += 1;
    }
    let mut c = 0u32;
    while c < 256 {
        let raw = c as i8;
        let got: String;
        match w {
            0 => got = to_string(Fixed::<i8, 0> { i: raw }),
            1 => got = to_string(Fixed::<i8, 1> { i: raw }),
            2 => got = to_string(Fixed::<i8, 2> { i: raw }),
            3 => got = to_string(Fixed::<i8, 3> { i: raw }),
            4 => got = to_string(Fixed::<i8, 4> { i: raw }),
            5 => got = to_string(Fixed::<i8, 5> { i: raw }),
            6 => got = to_string(Fixed::<i8, 6> { i: raw }),
            _ => got = to_string(Fixed::<i8, 7> { i: raw }),
        }
        let mut want: Vec<u8> = Vec::with_capacity(32);
        let mut value = raw as i32;
        if value < 0 {
            want.push(b'-');
            value = -value;
        }
        append_u32_decimal(&mut want, (value >> w) as u32);
        let fraction = value & ((1i32 << w) - 1);
        if fraction != 0 {
            want.push(b'.');
            let mut digits = fraction * scale;
            let mut digits_buf = [0u8; 8];
            let mut kk = w as i32;
            while kk > 0 {
                digits_buf[(kk - 1) as usize] = b'0' + (digits % 10) as u8;
                digits /= 10;
                kk -= 1;
            }
            let mut idx = 0usize;
            while idx < w as usize {
                want.push(digits_buf[idx]);
                idx += 1;
            }
            while want.len() > 0 && want[want.len() - 1] == b'0' {
                want.pop();
            }
        }
        let want_str = match std::str::from_utf8(&want) {
            Ok(v) => v,
            Err(_) => "",
        };
        assert_eq!(
            got, want_str,
            "Fixed(i8, {})({}): expected {:?}, got {:?}",
            w, raw, want_str, got
        );
        c += 1;
    }
    return;
}

fn check_write_8_unsigned(w: u32) {
    let mut scale = 1i32;
    let mut k = 0u32;
    while k < w {
        scale *= 5;
        k += 1;
    }
    let mut c = 0u32;
    while c < 256 {
        let raw = c as u8;
        let got: String;
        match w {
            0 => got = to_string(Fixed::<u8, 0> { i: raw }),
            1 => got = to_string(Fixed::<u8, 1> { i: raw }),
            2 => got = to_string(Fixed::<u8, 2> { i: raw }),
            3 => got = to_string(Fixed::<u8, 3> { i: raw }),
            4 => got = to_string(Fixed::<u8, 4> { i: raw }),
            5 => got = to_string(Fixed::<u8, 5> { i: raw }),
            6 => got = to_string(Fixed::<u8, 6> { i: raw }),
            7 => got = to_string(Fixed::<u8, 7> { i: raw }),
            _ => got = to_string(Fixed::<u8, 8> { i: raw }),
        }
        let mut want: Vec<u8> = Vec::with_capacity(32);
        let value = raw as i32;
        append_u32_decimal(&mut want, (value >> w) as u32);
        let fraction = value & ((1i32 << w) - 1);
        if fraction != 0 {
            want.push(b'.');
            let mut digits = fraction * scale;
            let mut digits_buf = [0u8; 8];
            let mut kk = w as i32;
            while kk > 0 {
                digits_buf[(kk - 1) as usize] = b'0' + (digits % 10) as u8;
                digits /= 10;
                kk -= 1;
            }
            let mut idx = 0usize;
            while idx < w as usize {
                want.push(digits_buf[idx]);
                idx += 1;
            }
            while want.len() > 0 && want[want.len() - 1] == b'0' {
                want.pop();
            }
        }
        let want_str = match std::str::from_utf8(&want) {
            Ok(v) => v,
            Err(_) => "",
        };
        assert_eq!(
            got, want_str,
            "Fixed(u8, {})({}): expected {:?}, got {:?}",
            w, raw, want_str, got
        );
        c += 1;
    }
    return;
}

#[test]
fn test_write_8() {
    let mut w = 0u32;
    while w < 8 {
        check_write_8_signed(w);
        w += 1;
    }
    let mut wu = 0u32;
    while wu <= 8 {
        check_write_8_unsigned(wu);
        wu += 1;
    }
    return;
}

fn check_write_wide_i16(w: u32, raw: i16, want: &str) {
    let got: String;
    match w {
        0 => got = to_string(Fixed::<i16, 0> { i: raw }),
        _ => got = to_string(Fixed::<i16, 15> { i: raw }),
    }
    assert_eq!(
        got, want,
        "Fixed(i16, {})({}): expected {:?}, got {:?}",
        w, raw, want, got
    );
    return;
}

fn check_write_wide_i32(w: u32, raw: i32, want: &str) {
    let got: String;
    match w {
        16 => got = to_string(Fixed::<i32, 16> { i: raw }),
        _ => got = to_string(Fixed::<i32, 31> { i: raw }),
    }
    assert_eq!(
        got, want,
        "Fixed(i32, {})({}): expected {:?}, got {:?}",
        w, raw, want, got
    );
    return;
}

fn check_write_wide_i64(w: u32, raw: i64, want: &str) {
    let got: String;
    match w {
        0 => got = to_string(Fixed::<i64, 0> { i: raw }),
        _ => got = to_string(Fixed::<i64, 32> { i: raw }),
    }
    assert_eq!(
        got, want,
        "Fixed(i64, {})({}): expected {:?}, got {:?}",
        w, raw, want, got
    );
    return;
}

fn check_write_wide_u64(w: u32, raw: u64, want: &str) {
    let got: String;
    match w {
        32 => got = to_string(Fixed::<u64, 32> { i: raw }),
        _ => got = to_string(Fixed::<u64, 0> { i: raw }),
    }
    assert_eq!(
        got, want,
        "Fixed(u64, {})({}): expected {:?}, got {:?}",
        w, raw, want, got
    );
    return;
}

fn check_write_wide_i128(w: u32, raw: i128, want: &str) {
    let got: String;
    match w {
        0 => got = to_string(Fixed::<i128, 0> { i: raw }),
        64 => got = to_string(Fixed::<i128, 64> { i: raw }),
        _ => got = to_string(Fixed::<i128, 127> { i: raw }),
    }
    assert_eq!(
        got, want,
        "Fixed(i128, {})({}): expected {:?}, got {:?}",
        w, raw, want, got
    );
    return;
}

#[test]
fn test_write_wide() {
    check_write_wide_i16(0, i16::MIN, "-32768");
    check_write_wide_i16(15, i16::MIN, "-1");
    check_write_wide_i32(16, i32::MIN, "-32768");
    check_write_wide_i32(16, -1, "-0.0000152587890625");
    check_write_wide_i32(31, i32::MIN, "-1");
    check_write_wide_i64(0, i64::MIN, "-9223372036854775808");
    check_write_wide_i64(32, i64::MIN, "-2147483648");
    check_write_wide_i64(32, -1, "-0.00000000023283064365386962890625");
    check_write_wide_u64(32, u64::MAX, "4294967295.99999999976716935634613037109375");
    check_write_wide_i128(0, i128::MIN, "-170141183460469231731687303715884105728");
    check_write_wide_i128(64, i128::MIN, "-9223372036854775808");
    check_write_wide_i128(127, i128::MIN, "-1");

    let s = to_string(Fixed16_16 { i: 0x1_8000 });
    assert_eq!(s, "1.5");
    return;
}

#[test]
fn test_write_short_dst() {
    let mut short = [0u8; 2];
    assert_eq!(write(&mut short, Fixed16_16 { i: 3 << 15 }), "");
    assert_eq!(short, [0u8; 2]);

    let mut exact = [0u8; 3];
    assert_eq!(write(&mut exact, Fixed16_16 { i: 3 << 15 }), "1.5");

    let mut empty: [u8; 0] = [];
    assert_eq!(write(&mut empty, Fixed16_16 { i: 0 }), "");

    let mut negative = [0u8; 4];
    assert_eq!(write(&mut negative[..3], Fixed16_16 { i: -3 << 15 }), "");
    assert_eq!(write(&mut negative, Fixed16_16 { i: -3 << 15 }), "-1.5");
    return;
}

fn check_floor_ceil_round_signed(w: u32) {
    let s = 1i32 << w;
    let mut c = 0u32;
    while c < 256 {
        let raw = c as i8;
        let v = raw as i32;
        let rem = floored_mod(v, s);
        let f = (v - rem) / s;
        let want_ceil = f + if rem != 0 { 1 } else { 0 };
        let want_round = f + if 2 * rem >= s { 1 } else { 0 };
        let (got_floor, got_ceil, got_round): (i32, i32, i32);
        match w {
            0 => {
                let x = Fixed::<i8, 0> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
            1 => {
                let x = Fixed::<i8, 1> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
            2 => {
                let x = Fixed::<i8, 2> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
            4 => {
                let x = Fixed::<i8, 4> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
            _ => {
                let x = Fixed::<i8, 7> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
        }
        assert_eq!(got_floor, f, "Fixed(i8, {}) floor({})", w, v);
        assert_eq!(got_ceil, want_ceil, "Fixed(i8, {}) ceil({})", w, v);
        assert_eq!(got_round, want_round, "Fixed(i8, {}) round({})", w, v);
        c += 1;
    }
    return;
}

fn check_floor_ceil_round_unsigned(w: u32) {
    let s = 1i32 << w;
    let mut c = 0u32;
    while c < 256 {
        let raw = c as u8;
        let v = raw as i32;
        let rem = v % s;
        let f = (v - rem) / s;
        let want_ceil = f + if rem != 0 { 1 } else { 0 };
        let want_round = f + if 2 * rem >= s { 1 } else { 0 };
        let (got_floor, got_ceil, got_round): (i32, i32, i32);
        match w {
            0 => {
                let x = Fixed::<u8, 0> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
            1 => {
                let x = Fixed::<u8, 1> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
            4 => {
                let x = Fixed::<u8, 4> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
            7 => {
                let x = Fixed::<u8, 7> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
            _ => {
                let x = Fixed::<u8, 8> { i: raw };
                got_floor = floor(x) as i32;
                got_ceil = ceil(x) as i32;
                got_round = round(x) as i32;
            }
        }
        assert_eq!(got_floor, f, "Fixed(u8, {}) floor({})", w, v);
        assert_eq!(got_ceil, want_ceil, "Fixed(u8, {}) ceil({})", w, v);
        assert_eq!(got_round, want_round, "Fixed(u8, {}) round({})", w, v);
        c += 1;
    }
    return;
}

#[test]
fn test_floor_ceil_round_8() {
    let signed_widths: [u32; 5] = [0, 1, 2, 4, 7];
    let mut i = 0usize;
    while i < signed_widths.len() {
        check_floor_ceil_round_signed(signed_widths[i]);
        i += 1;
    }
    let unsigned_widths: [u32; 5] = [0, 1, 4, 7, 8];
    let mut j = 0usize;
    while j < unsigned_widths.len() {
        check_floor_ceil_round_unsigned(unsigned_widths[j]);
        j += 1;
    }
    return;
}

#[test]
fn test_floor_ceil_round_limits() {
    const ONE_AND_A_HALF: i32 = 3 << 15;
    let mut x = Fixed16_16 { i: ONE_AND_A_HALF };
    assert_eq!(floor(x), 1);
    assert_eq!(ceil(x), 2);
    assert_eq!(round(x), 2);

    x = Fixed16_16 { i: -ONE_AND_A_HALF };
    assert_eq!(floor(x), -2);
    assert_eq!(ceil(x), -1);
    assert_eq!(round(x), -1);

    x = Fixed16_16 { i: -(1 << 16) };
    assert_eq!(floor(x), -1);
    assert_eq!(ceil(x), -1);
    assert_eq!(round(x), -1);

    x = Fixed16_16 { i: i32::MAX };
    assert_eq!(floor(x), 32767);
    assert_eq!(ceil(x), 32768);
    assert_eq!(round(x), 32768);

    x = Fixed16_16 { i: i32::MIN };
    assert_eq!(floor(x), -32768);
    assert_eq!(ceil(x), -32768);
    assert_eq!(round(x), -32768);

    let y = Fixed::<i64, 63> { i: i64::MAX };
    assert_eq!(floor(y), 0);
    assert_eq!(ceil(y), 1);
    assert_eq!(round(y), 1);

    let z = Fixed::<u128, 128> { i: u128::MAX };
    assert_eq!(floor(z), 0);
    assert_eq!(ceil(z), 1);
    assert_eq!(round(z), 1);
    return;
}

fn check_to_string_u64_64(raw: u64, want: &str) {
    assert_eq!(to_string(Fixed::<u64, 64> { i: raw }), want);
    return;
}

fn check_to_string_i64_40(raw: i64, want: &str) {
    assert_eq!(to_string(Fixed::<i64, 40> { i: raw }), want);
    return;
}

fn check_to_string_u128_128(raw: u128, want: &str) {
    assert_eq!(to_string(Fixed::<u128, 128> { i: raw }), want);
    return;
}

fn check_to_string_u128_125(raw: u128, want: &str) {
    assert_eq!(to_string(Fixed::<u128, 125> { i: raw }), want);
    return;
}

fn check_to_string_u128_0(raw: u128, want: &str) {
    assert_eq!(to_string(Fixed::<u128, 0> { i: raw }), want);
    return;
}

fn check_to_string_i128_64(raw: i128, want: &str) {
    assert_eq!(to_string(Fixed::<i128, 64> { i: raw }), want);
    return;
}

fn check_to_string_i128_127(raw: i128, want: &str) {
    assert_eq!(to_string(Fixed::<i128, 127> { i: raw }), want);
    return;
}

fn check_to_string_i8_7(raw: i8, want: &str) {
    assert_eq!(to_string(Fixed::<i8, 7> { i: raw }), want);
    return;
}

fn check_to_string_i8_0(raw: i8, want: &str) {
    assert_eq!(to_string(Fixed::<i8, 0> { i: raw }), want);
    return;
}

#[test]
fn test_write_long() {
    check_to_string_u64_64(
        u64::MAX,
        "0.9999999999999999999457898913757247782996273599565029144287109375",
    );
    check_to_string_i64_40(
        i64::MIN + 1,
        "-8388607.9999999999990905052982270717620849609375",
    );
    check_to_string_i64_40(-1, "-0.0000000000009094947017729282379150390625");
    check_to_string_u128_128(
        1,
        "0.00000000000000000000000000000000000000293873587705571876992184134305561419454666389193021880377187926569604314863681793212890625",
    );
    check_to_string_u128_125(
        u128::MAX,
        "7.99999999999999999999999999999999999997649011298355424984062526925555508644362668886455824956982496587443165481090545654296875",
    );
    check_to_string_u128_0(u128::MAX, "340282366920938463463374607431768211455");
    check_to_string_i128_64(i128::MIN, "-9223372036854775808");
    check_to_string_i128_127(i128::MIN, "-1");
    check_to_string_i8_7(i8::MIN, "-1");
    check_to_string_i8_0(i8::MIN, "-128");
    return;
}

fn check_mul_div_signed(w: u32) {
    let lo = i8::MIN as i32;
    let hi = i8::MAX as i32;
    let mut a = 0u32;
    while a < 256 {
        let mut b = 0u32;
        while b < 256 {
            // Use a match to instantiate the width.
            let (u, v): (i32, i32) = (a as i8 as i32, b as i8 as i32);
            let m = (u * v) >> w;
            let got_mul: i32;
            let got_mul_sat: i32;
            let got_div: i32;
            let got_div_sat: i32;
            match w {
                0 => {
                    let xx = Fixed::<i8, 0> { i: a as i8 };
                    let yy = Fixed::<i8, 0> { i: b as i8 };
                    got_mul = mul(xx, yy).i as i32;
                    got_mul_sat = mul_sat(xx, yy).i as i32;
                    if v == 0 {
                        b += 1;
                        continue;
                    }
                    let n = u << 0;
                    let d = (n - floored_mod(n, v)) / v;
                    got_div = div(xx, yy).i as i32;
                    got_div_sat = div_sat(xx, yy).i as i32;
                    assert_eq!(got_mul, (m as i8) as i32);
                    assert_eq!(got_mul_sat, clamp_i32(m, lo, hi));
                    assert_eq!(got_div, (d as i8) as i32);
                    assert_eq!(got_div_sat, clamp_i32(d, lo, hi));
                }
                1 => {
                    let xx = Fixed::<i8, 1> { i: a as i8 };
                    let yy = Fixed::<i8, 1> { i: b as i8 };
                    got_mul = mul(xx, yy).i as i32;
                    got_mul_sat = mul_sat(xx, yy).i as i32;
                    if v == 0 {
                        b += 1;
                        continue;
                    }
                    let n = u << 1;
                    let d = (n - floored_mod(n, v)) / v;
                    got_div = div(xx, yy).i as i32;
                    got_div_sat = div_sat(xx, yy).i as i32;
                    assert_eq!(got_mul, (m as i8) as i32);
                    assert_eq!(got_mul_sat, clamp_i32(m, lo, hi));
                    assert_eq!(got_div, (d as i8) as i32);
                    assert_eq!(got_div_sat, clamp_i32(d, lo, hi));
                }
                4 => {
                    let xx = Fixed::<i8, 4> { i: a as i8 };
                    let yy = Fixed::<i8, 4> { i: b as i8 };
                    got_mul = mul(xx, yy).i as i32;
                    got_mul_sat = mul_sat(xx, yy).i as i32;
                    if v == 0 {
                        b += 1;
                        continue;
                    }
                    let n = u << 4;
                    let d = (n - floored_mod(n, v)) / v;
                    got_div = div(xx, yy).i as i32;
                    got_div_sat = div_sat(xx, yy).i as i32;
                    assert_eq!(got_mul, (m as i8) as i32);
                    assert_eq!(got_mul_sat, clamp_i32(m, lo, hi));
                    assert_eq!(got_div, (d as i8) as i32);
                    assert_eq!(got_div_sat, clamp_i32(d, lo, hi));
                }
                _ => {
                    let xx = Fixed::<i8, 7> { i: a as i8 };
                    let yy = Fixed::<i8, 7> { i: b as i8 };
                    got_mul = mul(xx, yy).i as i32;
                    got_mul_sat = mul_sat(xx, yy).i as i32;
                    if v == 0 {
                        b += 1;
                        continue;
                    }
                    let n = u << 7;
                    let d = (n - floored_mod(n, v)) / v;
                    got_div = div(xx, yy).i as i32;
                    got_div_sat = div_sat(xx, yy).i as i32;
                    assert_eq!(got_mul, (m as i8) as i32);
                    assert_eq!(got_mul_sat, clamp_i32(m, lo, hi));
                    assert_eq!(got_div, (d as i8) as i32);
                    assert_eq!(got_div_sat, clamp_i32(d, lo, hi));
                }
            }
            b += 1;
        }
        a += 1;
    }
    return;
}

fn clamp_i32(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo {
        return lo;
    }
    if v > hi {
        return hi;
    }
    return v;
}

fn check_mul_div_unsigned(w: u32) {
    let lo = 0i32;
    let hi = u8::MAX as i32;
    let mut a = 0u32;
    while a < 256 {
        let mut b = 0u32;
        while b < 256 {
            let u = a as i32;
            let v = b as i32;
            let m = (u * v) >> w;
            let got_mul: i32;
            let got_mul_sat: i32;
            let got_div: i32;
            let got_div_sat: i32;
            match w {
                0 => {
                    let xx = Fixed::<u8, 0> { i: a as u8 };
                    let yy = Fixed::<u8, 0> { i: b as u8 };
                    got_mul = mul(xx, yy).i as i32;
                    got_mul_sat = mul_sat(xx, yy).i as i32;
                    if v == 0 {
                        b += 1;
                        continue;
                    }
                    let n = u << 0;
                    let d = (n - (n % v)) / v;
                    got_div = div(xx, yy).i as i32;
                    got_div_sat = div_sat(xx, yy).i as i32;
                    assert_eq!(got_mul, (m as u8) as i32);
                    assert_eq!(got_mul_sat, clamp_i32(m, lo, hi));
                    assert_eq!(got_div, (d as u8) as i32);
                    assert_eq!(got_div_sat, clamp_i32(d, lo, hi));
                }
                1 => {
                    let xx = Fixed::<u8, 1> { i: a as u8 };
                    let yy = Fixed::<u8, 1> { i: b as u8 };
                    got_mul = mul(xx, yy).i as i32;
                    got_mul_sat = mul_sat(xx, yy).i as i32;
                    if v == 0 {
                        b += 1;
                        continue;
                    }
                    let n = u << 1;
                    let d = (n - (n % v)) / v;
                    got_div = div(xx, yy).i as i32;
                    got_div_sat = div_sat(xx, yy).i as i32;
                    assert_eq!(got_mul, (m as u8) as i32);
                    assert_eq!(got_mul_sat, clamp_i32(m, lo, hi));
                    assert_eq!(got_div, (d as u8) as i32);
                    assert_eq!(got_div_sat, clamp_i32(d, lo, hi));
                }
                4 => {
                    let xx = Fixed::<u8, 4> { i: a as u8 };
                    let yy = Fixed::<u8, 4> { i: b as u8 };
                    got_mul = mul(xx, yy).i as i32;
                    got_mul_sat = mul_sat(xx, yy).i as i32;
                    if v == 0 {
                        b += 1;
                        continue;
                    }
                    let n = u << 4;
                    let d = (n - (n % v)) / v;
                    got_div = div(xx, yy).i as i32;
                    got_div_sat = div_sat(xx, yy).i as i32;
                    assert_eq!(got_mul, (m as u8) as i32);
                    assert_eq!(got_mul_sat, clamp_i32(m, lo, hi));
                    assert_eq!(got_div, (d as u8) as i32);
                    assert_eq!(got_div_sat, clamp_i32(d, lo, hi));
                }
                _ => {
                    let xx = Fixed::<u8, 8> { i: a as u8 };
                    let yy = Fixed::<u8, 8> { i: b as u8 };
                    got_mul = mul(xx, yy).i as i32;
                    got_mul_sat = mul_sat(xx, yy).i as i32;
                    if v == 0 {
                        b += 1;
                        continue;
                    }
                    let n = u << 8;
                    let d = (n - (n % v)) / v;
                    got_div = div(xx, yy).i as i32;
                    got_div_sat = div_sat(xx, yy).i as i32;
                    assert_eq!(got_mul, (m as u8) as i32);
                    assert_eq!(got_mul_sat, clamp_i32(m, lo, hi));
                    assert_eq!(got_div, (d as u8) as i32);
                    assert_eq!(got_div_sat, clamp_i32(d, lo, hi));
                }
            }
            b += 1;
        }
        a += 1;
    }
    return;
}

#[test]
fn test_mul_div_8() {
    let signed_widths: [u32; 4] = [0, 1, 4, 7];
    let mut i = 0usize;
    while i < signed_widths.len() {
        check_mul_div_signed(signed_widths[i]);
        i += 1;
    }
    let unsigned_widths: [u32; 4] = [0, 1, 4, 8];
    let mut j = 0usize;
    while j < unsigned_widths.len() {
        check_mul_div_unsigned(unsigned_widths[j]);
        j += 1;
    }
    return;
}

#[test]
fn test_mul_div_wide() {
    assert_eq!((1i32 << 29).fixed_div_sat(3i32 << 28, 31), 1431655765);
    assert_eq!((u32::MAX - 3).fixed_div_sat(1u32 << 31, 32), u32::MAX);
    assert_eq!(
        (5u64 << 61).fixed_mul_sat(566489329403328680u64, 61),
        2832446647016643400u64
    );

    assert_eq!(
        (3i128 << 64).fixed_div(5i128 << 63, 64),
        22136092888451461939i128
    );
    assert_eq!(
        (-(7i128 << 64)).fixed_div(3i128 << 64, 64),
        -43042402838655620438i128
    );
    assert_eq!(i128::MIN.fixed_div_sat(-1i128, 64), i128::MAX);
    assert_eq!(
        (3u128 << 64).fixed_div(5u128 << 63, 64),
        22136092888451461939u128
    );
    assert_eq!(((-3i128) << 63).fixed_mul(5i128 << 63, 64), -(15i128 << 62));

    assert_eq!((-7i64).fixed_mul(3i64, 0), -21);
    assert_eq!((-7i64).fixed_div(2i64, 0), -4);
    assert_eq!(i64::MAX.fixed_mul_sat(2i64, 0), i64::MAX);
    assert_eq!(7u64.fixed_div_sat(2u64, 0), 3);
    return;
}
