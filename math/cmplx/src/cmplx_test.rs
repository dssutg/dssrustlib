// Every test vector and assertion is kept.

use crate::cmplx::*;
use crate::cmplx_invtrig::*;
use crate::cmplx_trig::*;
use crate::types::*;

fn ldexp_f64(x: f64, exp: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let bits = x.to_bits();
    let sign = bits & (1u64 << 63);
    let mut e = ((bits >> 52) & 0x7ff) as i32;
    let mut m = bits & ((1u64 << 52) - 1);
    if e == 0 {
        let mut shift = 0i32;
        while (m & (1u64 << 52)) == 0 {
            m <<= 1;
            shift += 1;
        }
        e = 1 - shift;
        m &= (1u64 << 52) - 1;
    }
    let new_e = e + exp;
    if new_e >= 0x7ff {
        return f64::from_bits(sign | (0x7ffu64 << 52));
    }
    if new_e <= 0 {
        let shift = 1 - new_e;
        if shift > 53 {
            return f64::from_bits(sign);
        }
        let full = m | (1u64 << 52);
        let rounded = round_shift_right(full, shift as u32);
        return f64::from_bits(sign | rounded);
    }
    return f64::from_bits(sign | ((new_e as u64) << 52) | m);
}

fn round_shift_right(v: u64, shift: u32) -> u64 {
    if shift == 0 {
        return v;
    }
    if shift >= 64 {
        return 0;
    }
    let q = v >> shift;
    let mask = (1u64 << shift) - 1;
    let rem = v & mask;
    let half = 1u64 << (shift - 1);
    if rem > half || (rem == half && (q & 1) != 0) {
        return q + 1;
    }
    return q;
}

fn same_f64(got: f64, want: f64) -> bool {
    if want.is_nan() {
        return got.is_nan();
    }
    return got == want && got.is_sign_negative() == want.is_sign_negative();
}

fn same_f32(got: f32, want: f32) -> bool {
    if want.is_nan() {
        return got.is_nan();
    }
    return got == want && got.is_sign_negative() == want.is_sign_negative();
}

fn same_f16(got: f16, want: f16) -> bool {
    if want.is_nan() {
        return got.is_nan();
    }
    return got == want && got.sign_bit() == want.sign_bit();
}

fn close_f64(got: f64, want: f64, max_ulps: i64) -> bool {
    if want.is_nan() || want.is_infinite() || want == 0.0 {
        return same_f64(got, want);
    }
    if got.is_nan() || got.is_infinite() || got.is_sign_negative() != want.is_sign_negative() {
        return false;
    }
    let g = got.abs().to_bits() as i64;
    let w = want.abs().to_bits() as i64;
    return (g - w).abs() <= max_ulps;
}

fn close_f32(got: f32, want: f32, max_ulps: i64) -> bool {
    if want.is_nan() || want.is_infinite() || want == 0.0 {
        return same_f32(got, want);
    }
    if got.is_nan() || got.is_infinite() || got.is_sign_negative() != want.is_sign_negative() {
        return false;
    }
    let g = got.abs().to_bits() as i64;
    let w = want.abs().to_bits() as i64;
    return (g - w).abs() <= max_ulps;
}

fn close_f16(got: f16, want: f16, max_ulps: i64) -> bool {
    if want.is_nan() || want.is_inf() || want == f16::ZERO {
        return same_f16(got, want);
    }
    if got.is_nan() || got.is_inf() || got.sign_bit() != want.sign_bit() {
        return false;
    }
    let g = (got.abs().to_bits()) as i64;
    let w = (want.abs().to_bits()) as i64;
    return (g - w).abs() <= max_ulps;
}

fn same_complex128(got: complex128, want: complex128) -> bool {
    return same_f64(got.real, want.real) && same_f64(got.imag, want.imag);
}

fn same_complex64(got: complex64, want: complex64) -> bool {
    return same_f32(got.real, want.real) && same_f32(got.imag, want.imag);
}

fn same_complex32(got: complex32, want: complex32) -> bool {
    return same_f16(got.real, want.real) && same_f16(got.imag, want.imag);
}

fn close_complex128(got: complex128, want: complex128, max_ulps: i64) -> bool {
    return close_f64(got.real, want.real, max_ulps) && close_f64(got.imag, want.imag, max_ulps);
}

fn close_complex64(got: complex64, want: complex64, max_ulps: i64) -> bool {
    return close_f32(got.real, want.real, max_ulps) && close_f32(got.imag, want.imag, max_ulps);
}

fn close_complex32(got: complex32, want: complex32, max_ulps: i64) -> bool {
    return close_f16(got.real, want.real, max_ulps) && close_f16(got.imag, want.imag, max_ulps);
}

struct Special {
    x: f64,
    y: f64,
    want: complex128,
    any_re_sign: bool,
    any_im_sign: bool,
}

fn same_special(got: complex128, want: complex128, any_re_sign: bool, any_im_sign: bool) -> bool {
    let re_ok: bool;
    if any_re_sign {
        re_ok = same_f64(got.real.abs(), want.real.abs());
    } else {
        re_ok = same_f64(got.real, want.real);
    }
    let im_ok: bool;
    if any_im_sign {
        im_ok = same_f64(got.imag.abs(), want.imag.abs());
    } else {
        im_ok = same_f64(got.imag, want.imag);
    }
    return re_ok && im_ok;
}

fn expect_conj_table(name: &str, f: fn(complex128) -> complex128, cases: &[Special]) {
    let signs: [f64; 2] = [1.0, -1.0];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut si = 0usize;
        while si < signs.len() {
            let sy = signs[si];
            let z = complex128::new(c.x, sy * c.y);
            let want = complex128::new(c.want.real, sy * c.want.imag);
            let got = f(z);
            assert!(
                same_special(got, want, c.any_re_sign, c.any_im_sign),
                "{}({}) = {}, want {}",
                name,
                fmt_complex128(z),
                fmt_complex128(got),
                fmt_complex128(want)
            );
            si += 1;
        }
        ci += 1;
    }
    return;
}

fn fmt_complex128(z: complex128) -> String {
    let mut s = String::new();
    s.push_str(&z.real.to_string());
    s.push('+');
    s.push_str(&z.imag.to_string());
    s.push('i');
    return s;
}

fn c_sinh_f64(y: f64) -> f64 {
    const NEAR_ZERO: f64 = 1.0 / ((1u64 << 27) as f64);
    let x = y;
    let a = x.abs();
    let r: f64;
    if a < NEAR_ZERO {
        return y;
    } else if a < 1.0 {
        let z = a * a;
        let mut p = 1.0 / 121645100408832000.0;
        p = p * z + 1.0 / 355687428096000.0;
        p = p * z + 1.0 / 1307674368000.0;
        p = p * z + 1.0 / 6227020800.0;
        p = p * z + 1.0 / 39916800.0;
        p = p * z + 1.0 / 362880.0;
        p = p * z + 1.0 / 5040.0;
        p = p * z + 1.0 / 120.0;
        p = p * z + 1.0 / 6.0;
        r = a + a * z * p;
    } else if a < 22.0 {
        let e = a.exp();
        r = 0.5 * (e - 1.0 / e);
    } else if a < 709.0 {
        r = 0.5 * a.exp();
    } else {
        let h = (0.5 * a).exp();
        r = (0.5 * h) * h;
    }
    return r.copysign(x);
}

fn c_cosh_f64(y: f64) -> f64 {
    const NEAR_ZERO: f64 = 1.0 / ((1u64 << 27) as f64);
    let a = y.abs();
    if a < NEAR_ZERO {
        return 1.0;
    }
    if a < 22.0 {
        let e = a.exp();
        return 0.5 * (e + 1.0 / e);
    }
    if a < 709.0 {
        return 0.5 * a.exp();
    }
    let h = (0.5 * a).exp();
    return (0.5 * h) * h;
}

fn expect_sinh_cosh_f64(x: f64, want_sinh: f64, want_cosh: f64) {
    let s = c_sinh_f64(x);
    assert!(
        close_f64(s, want_sinh, 2),
        "sinh({}) = {}, want {}",
        x,
        s,
        want_sinh
    );
    let c = c_cosh_f64(x);
    assert!(
        close_f64(c, want_cosh, 2),
        "cosh({}) = {}, want {}",
        x,
        c,
        want_cosh
    );
    return;
}

fn expect_sinh_cosh_f32(x: f32, want_sinh: f32, want_cosh: f32) {
    let s = c_sinh_f64(x as f64) as f32;
    assert!(
        close_f32(s, want_sinh, 2),
        "sinh({}) = {}, want {}",
        x,
        s,
        want_sinh
    );
    let c = c_cosh_f64(x as f64) as f32;
    assert!(
        close_f32(c, want_cosh, 2),
        "cosh({}) = {}, want {}",
        x,
        c,
        want_cosh
    );
    return;
}

fn expect_sinh_cosh_f16(x: f16, want_sinh: f16, want_cosh: f16) {
    let s = f16::from_f64(c_sinh_f64(x.to_f64()));
    assert!(
        close_f16(s, want_sinh, 2),
        "sinh({}) = {}, want {}",
        x.to_f64(),
        s.to_f64(),
        want_sinh.to_f64()
    );
    let c = f16::from_f64(c_cosh_f64(x.to_f64()));
    assert!(
        close_f16(c, want_cosh, 2),
        "cosh({}) = {}, want {}",
        x.to_f64(),
        c.to_f64(),
        want_cosh.to_f64()
    );
    return;
}

#[test]
fn test_is_inf_is_nan() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let parts: [f64; 6] = [0.0, 1.0, -2.5, inf, -inf, nan];
    let mut i = 0usize;
    while i < parts.len() {
        let re = parts[i];
        let mut j = 0usize;
        while j < parts.len() {
            let im = parts[j];
            let z = complex128::new(re, im);
            let want_inf = re.is_infinite() || im.is_infinite();
            let want_nan = !want_inf && (re.is_nan() || im.is_nan());

            assert_eq!(
                is_inf_complex128(z),
                want_inf,
                "is_inf({}) = {}, want {}",
                fmt_complex128(z),
                is_inf_complex128(z),
                want_inf
            );
            assert_eq!(
                is_nan_complex128(z),
                want_nan,
                "is_nan({}) = {}, want {}",
                fmt_complex128(z),
                is_nan_complex128(z),
                want_nan
            );

            let z64 = complex64::from_complex128(z);
            assert_eq!(
                is_inf_complex64(z64),
                want_inf,
                "is_inf(complex64({})) = {}, want {}",
                fmt_complex128(z),
                is_inf_complex64(z64),
                want_inf
            );
            assert_eq!(
                is_nan_complex64(z64),
                want_nan,
                "is_nan(complex64({})) = {}, want {}",
                fmt_complex128(z),
                is_nan_complex64(z64),
                want_nan
            );

            let z32 = complex32::from_complex128(z);
            assert_eq!(
                is_inf_complex32(z32),
                want_inf,
                "is_inf(complex32({})) = {}, want {}",
                fmt_complex128(z),
                is_inf_complex32(z32),
                want_inf
            );
            assert_eq!(
                is_nan_complex32(z32),
                want_nan,
                "is_nan(complex32({})) = {}, want {}",
                fmt_complex128(z),
                is_nan_complex32(z32),
                want_nan
            );
            j += 1;
        }
        i += 1;
    }
    return;
}

#[test]
fn test_nan_inf_constructors() {
    let n128 = nan_complex128();
    assert!(
        n128.real.is_nan() && n128.imag.is_nan(),
        "nan_complex128() = {}",
        fmt_complex128(n128)
    );
    let n64 = nan_complex64();
    assert!(
        n64.real.is_nan() && n64.imag.is_nan(),
        "nan_complex64() = {}",
        fmt_complex128(complex64::to_complex128(n64))
    );
    let n32 = nan_complex32();
    assert!(
        n32.real.is_nan() && n32.imag.is_nan(),
        "nan_complex32() = {}",
        fmt_complex128(complex32::to_complex128(n32))
    );

    let inf128 = inf_complex128();
    assert!(
        inf128.real.is_infinite() && inf128.imag.is_infinite(),
        "inf_complex128() = {}",
        fmt_complex128(inf128)
    );
    let inf64 = inf_complex64();
    assert!(
        inf64.real.is_infinite() && inf64.imag.is_infinite(),
        "inf_complex64() = {}",
        fmt_complex128(complex64::to_complex128(inf64))
    );
    let inf32 = inf_complex32();
    assert!(
        inf32.real.is_inf() && inf32.imag.is_inf(),
        "inf_complex32() = {}",
        fmt_complex128(complex32::to_complex128(inf32))
    );

    assert!(is_nan_complex128(n128) && !is_inf_complex128(n128));
    assert!(is_inf_complex128(inf128) && !is_nan_complex128(inf128));
    return;
}

#[test]
fn test_phase() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let pi = std::f64::consts::PI;

    let cases: [(complex128, f64); 31] = [
        (complex128::new(0.0, 0.0), 0.0),
        (complex128::new(0.0, neg_zero), neg_zero),
        (complex128::new(neg_zero, 0.0), pi),
        (complex128::new(neg_zero, neg_zero), -pi),
        (complex128::new(1.0, 0.0), 0.0),
        (complex128::new(1.0, neg_zero), neg_zero),
        (complex128::new(-1.0, 0.0), pi),
        (complex128::new(-1.0, neg_zero), -pi),
        (complex128::new(0.0, 1.0), pi / 2.0),
        (complex128::new(neg_zero, 1.0), pi / 2.0),
        (complex128::new(0.0, -1.0), -pi / 2.0),
        (complex128::new(neg_zero, -1.0), -pi / 2.0),
        (complex128::new(1.0, 1.0), pi / 4.0),
        (complex128::new(-1.0, 1.0), 3.0 * pi / 4.0),
        (complex128::new(-1.0, -1.0), -3.0 * pi / 4.0),
        (complex128::new(1.0, -1.0), -pi / 4.0),
        (complex128::new(inf, 0.0), 0.0),
        (complex128::new(inf, 1.0), 0.0),
        (complex128::new(inf, -1.0), neg_zero),
        (complex128::new(-inf, 0.0), pi),
        (complex128::new(-inf, neg_zero), -pi),
        (complex128::new(-inf, 1.0), pi),
        (complex128::new(-inf, -1.0), -pi),
        (complex128::new(1.0, inf), pi / 2.0),
        (complex128::new(1.0, -inf), -pi / 2.0),
        (complex128::new(inf, inf), pi / 4.0),
        (complex128::new(-inf, inf), 3.0 * pi / 4.0),
        (complex128::new(-inf, -inf), -3.0 * pi / 4.0),
        (complex128::new(inf, -inf), -pi / 4.0),
        (complex128::new(nan, 1.0), nan),
        (complex128::new(1.0, nan), nan),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let x = cases[i].0;
        let want = cases[i].1;
        let got = phase_complex128(x);
        assert!(
            close_f64(got, want, 2),
            "phase({}) = {}, want {}",
            fmt_complex128(x),
            got,
            want
        );
        let got64 = phase_complex64(complex64::from_complex128(x));
        assert!(
            close_f32(got64, want as f32, 2),
            "phase(complex64({})) = {}, want {}",
            fmt_complex128(x),
            got64,
            want as f32
        );
        let got32 = phase_complex32(complex32::from_complex128(x));
        assert!(
            close_f16(got32, f16::from_f64(want), 2),
            "phase(complex32({})) = {}, want {}",
            fmt_complex128(x),
            got32.to_f64(),
            f16::from_f64(want).to_f64()
        );
        i += 1;
    }
    return;
}

#[test]
fn test_sqrt() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;

    let specials: [Special; 19] = [
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(0.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: neg_zero,
            y: 0.0,
            want: complex128::new(0.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -1.0,
            y: inf,
            want: complex128::new(inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: inf,
            want: complex128::new(inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: inf,
            want: complex128::new(inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 0.0,
            want: complex128::new(0.0, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 1.0,
            want: complex128::new(0.0, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: nan,
            want: complex128::new(nan, inf),
            any_re_sign: false,
            any_im_sign: true,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(inf, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    expect_conj_table("sqrt", sqrt_complex128, &specials);

    let cases: [(complex128, complex128); 15] = [
        (complex128::new(-4.0, 0.0), complex128::new(0.0, 2.0)),
        (complex128::new(-4.0, neg_zero), complex128::new(0.0, -2.0)),
        (
            complex128::new(4.0, neg_zero),
            complex128::new(2.0, neg_zero),
        ),
        (
            complex128::new(2.0, 0.0),
            complex128::new(1.4142135623730951, 0.0),
        ),
        (complex128::new(3.0, 4.0), complex128::new(2.0, 1.0)),
        (complex128::new(-3.0, 4.0), complex128::new(1.0, 2.0)),
        (complex128::new(-3.0, -4.0), complex128::new(1.0, -2.0)),
        (
            complex128::new(0.5, -2.0),
            complex128::new(1.1317139242778693, -0.8836155308755133),
        ),
        (complex128::new(1.0, 1e-20), complex128::new(1.0, 5e-21)),
        (complex128::new(-1.0, 1e-20), complex128::new(5e-21, 1.0)),
        (
            complex128::new(1e300, 1e300),
            complex128::new(1.09868411346781e150, 4.550898605622274e149),
        ),
        (
            complex128::new(1e-300, 1e-300),
            complex128::new(1.09868411346781e-150, 4.5508986056222734e-151),
        ),
        (
            complex128::new(1.7e308, 1.7e308),
            complex128::new(1.4325088230154573e154, 5.933645827121221e153),
        ),
        (
            complex128::new(-1.7e308, 1.0),
            complex128::new(3.8348249442368524e-155, 1.3038404810405297e154),
        ),
        (
            complex128::new(1e-310, 3e-310),
            complex128::new(1.4426152744526806e-155, 1.039778260055569e-155),
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = sqrt_complex128(cases[i].0);
        assert!(
            close_complex128(got, cases[i].1, 2),
            "sqrt({}) = {}, want {}",
            fmt_complex128(cases[i].0),
            fmt_complex128(got),
            fmt_complex128(cases[i].1)
        );
        i += 1;
    }

    let got64 = sqrt_complex64(complex64::from_complex128(complex128::new(3.0, 4.0)));
    assert!(
        close_complex64(got64, complex64::new(2.0, 1.0), 2),
        "sqrt(complex64(3+4i)) = {}, want 2+1i",
        fmt_complex128(complex64::to_complex128(got64))
    );
    let got32 = sqrt_complex32(complex32::from_complex128(complex128::new(-3.0, -4.0)));
    assert!(
        close_complex32(
            got32,
            complex32::new(f16::from_f64(1.0), f16::from_f64(-2.0)),
            2
        ),
        "sqrt(complex32(-3-4i)) = {}, want 1-2i",
        fmt_complex128(complex32::to_complex128(got32))
    );
    return;
}

#[test]
fn test_exp_special_values() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let specials: [Special; 21] = [
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(1.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: neg_zero,
            y: 0.0,
            want: complex128::new(1.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 0.0,
            want: complex128::new(0.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 1.0,
            want: complex128::new(0.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 2.0,
            want: complex128::new(neg_zero, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 4.0,
            want: complex128::new(neg_zero, neg_zero),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 2.0,
            want: complex128::new(-inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 4.0,
            want: complex128::new(-inf, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: inf,
            want: complex128::new(0.0, 0.0),
            any_re_sign: true,
            any_im_sign: true,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(inf, nan),
            any_re_sign: true,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: nan,
            want: complex128::new(0.0, 0.0),
            any_re_sign: true,
            any_im_sign: true,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(inf, nan),
            any_re_sign: true,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    expect_conj_table("exp", exp_complex128, &specials);
    return;
}

#[test]
fn test_ln_special_values() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let pi = std::f64::consts::PI;
    let specials: [Special; 19] = [
        Special {
            x: neg_zero,
            y: 0.0,
            want: complex128::new(-inf, pi),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(-inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(inf, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(inf, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -1.0,
            y: inf,
            want: complex128::new(inf, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 0.0,
            want: complex128::new(inf, pi),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 1.0,
            want: complex128::new(inf, pi),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: inf,
            want: complex128::new(inf, 3.0 * pi / 4.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(inf, pi / 4.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: nan,
            want: complex128::new(inf, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(inf, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: inf,
            want: complex128::new(inf, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    expect_conj_table("ln", ln_complex128, &specials);
    return;
}

#[test]
fn test_polar_rect() {
    let neg_zero = -0.0f64;
    let pi = std::f64::consts::PI;
    let polars: [(complex128, f64, f64); 6] = [
        (complex128::new(3.0, 4.0), 5.0, 0.9272952180016122),
        (complex128::new(1.0, 1.0), 1.4142135623730951, pi / 4.0),
        (
            complex128::new(-1e-5, 2.0),
            2.000000000025,
            1.5708013267948966,
        ),
        (complex128::new(-2.0, 0.0), 2.0, pi),
        (complex128::new(-2.0, neg_zero), 2.0, -pi),
        (complex128::new(0.0, -3.0), 3.0, -pi / 2.0),
    ];
    let mut i = 0usize;
    while i < polars.len() {
        let x = polars[i].0;
        let want_r = polars[i].1;
        let want_t = polars[i].2;
        let pr = polar_complex128(x);
        assert!(
            close_f64(pr.0, want_r, 2) && close_f64(pr.1, want_t, 2),
            "polar({}) = ({}, {}), want ({}, {})",
            fmt_complex128(x),
            pr.0,
            pr.1,
            want_r,
            want_t
        );
        let pr64 = polar_complex64(complex64::from_complex128(x));
        assert!(
            close_f32(pr64.0, want_r as f32, 2) && close_f32(pr64.1, want_t as f32, 2),
            "polar(complex64({})) = ({}, {}), want ({}, {})",
            fmt_complex128(x),
            pr64.0,
            pr64.1,
            want_r as f32,
            want_t as f32
        );
        i += 1;
    }

    let zs: [complex128; 10] = [
        complex128::new(3.0, 4.0),
        complex128::new(-3.0, 4.0),
        complex128::new(-3.0, -4.0),
        complex128::new(3.0, -4.0),
        complex128::new(1e-300, 2e-300),
        complex128::new(1e300, -1e299),
        complex128::new(0.0, 2.0),
        complex128::new(-0.5, 0.0),
        complex128::new(1e-8, 1.0),
        complex128::new(-7.25, 1e-9),
    ];
    let mut zi = 0usize;
    while zi < zs.len() {
        let z = zs[zi];
        let pr = polar_complex128(z);
        let w = rect_complex128(pr.0, pr.1);
        let err = abs_complex128(w - z) / abs_complex128(z);
        assert!(
            err <= 4.0 * f64::EPSILON,
            "rect(polar({})) = {}, relative error {}",
            fmt_complex128(z),
            fmt_complex128(w),
            err
        );

        let z64 = complex64::from_complex128(z);
        if (z64.real == 0.0 && z64.imag == 0.0) || is_inf_complex64(z64) {
            zi += 1;
            continue;
        }
        let pr64 = polar_complex64(z64);
        let w64 = rect_complex64(pr64.0, pr64.1);
        let err64 = abs_complex64(w64 - z64) / abs_complex64(z64);
        assert!(
            err64 <= 4.0 * f32::EPSILON,
            "rect(polar(complex64({}))) = {}, relative error {}",
            fmt_complex128(z),
            fmt_complex128(complex64::to_complex128(w64)),
            err64
        );
        zi += 1;
    }
    return;
}

#[test]
fn test_abs_non_finite() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let cases: [(complex128, f64); 8] = [
        (complex128::new(inf, inf), inf),
        (complex128::new(-inf, nan), inf),
        (complex128::new(nan, inf), inf),
        (complex128::new(nan, -inf), inf),
        (complex128::new(0.0, nan), nan),
        (complex128::new(nan, 0.0), nan),
        (complex128::new(neg_zero, neg_zero), 0.0),
        (complex128::new(3.0, -4.0), 5.0),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let x = cases[i].0;
        let want = cases[i].1;
        let got128 = abs_complex128(x);
        assert!(
            same_f64(got128, want),
            "abs({}) = {}, want {}",
            fmt_complex128(x),
            got128,
            want
        );
        let got64 = abs_complex64(complex64::from_complex128(x));
        assert!(
            same_f32(got64, want as f32),
            "abs(complex64({})) = {}, want {}",
            fmt_complex128(x),
            got64,
            want as f32
        );
        let got32 = abs_complex32(complex32::from_complex128(x));
        assert!(
            same_f16(got32, f16::from_f64(want)),
            "abs(complex32({})) = {}, want {}",
            fmt_complex128(x),
            got32.to_f64(),
            f16::from_f64(want).to_f64()
        );
        i += 1;
    }

    let pr = polar_complex128(complex128::new(0.0, nan));
    assert!(
        pr.0.is_nan() && pr.1.is_nan(),
        "polar(0+NaN i) = ({}, {}), want (NaN, NaN)",
        pr.0,
        pr.1
    );
    return;
}

#[test]
fn test_sinh_cosh() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let cases: [(f64, f64, f64); 13] = [
        (0.0, 0.0, 1.0),
        (neg_zero, neg_zero, 1.0),
        (inf, inf, inf),
        (-inf, -inf, inf),
        (nan, nan, nan),
        (1e-20, 1e-20, 1.0),
        (1e-10, 1e-10, 1.0),
        (0.5, 0.52109530549374738, 1.1276259652063807),
        (-0.5, -0.52109530549374738, 1.1276259652063807),
        (1.0, 1.1752011936438014, 1.5430806348152437),
        (21.9, 1621881641.7888238, 1621881641.7888238),
        (710.4, 1.6663642832806496e308, 1.6663642832806496e308),
        (-710.4, -1.6663642832806496e308, 1.6663642832806496e308),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        expect_sinh_cosh_f64(cases[i].0, cases[i].1, cases[i].2);
        i += 1;
    }
    expect_sinh_cosh_f32(89.4, 3.34886272e38, 3.34886272e38);
    expect_sinh_cosh_f16(
        f16::from_f64(11.09),
        f16::from_f64(32864.0),
        f16::from_f64(32864.0),
    );
    return;
}

#[test]
fn test_atan2_quadrant() {
    let neg_zero = -0.0f64;
    let pi = std::f64::consts::PI;
    let cases: [(f64, f64, f64); 6] = [
        (-1e-300, -1e300, -pi),
        (1e-300, -1e300, pi),
        (-1.0, -1.0, -3.0 * pi / 4.0),
        (1.0, -1.0, 3.0 * pi / 4.0),
        (0.0, -1.0, pi),
        (neg_zero, -1.0, -pi),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = cases[i].0.atan2(cases[i].1);
        assert!(
            close_f64(got, cases[i].2, 2),
            "atan2({}, {}) = {}, want {}",
            cases[i].0,
            cases[i].1,
            got,
            cases[i].2
        );
        i += 1;
    }
    return;
}

#[test]
fn test_log10() {
    let inf = f64::INFINITY;
    let neg_zero = -0.0f64;
    let pi = std::f64::consts::PI;
    let ln10 = std::f64::consts::LN_10;
    let cases: [(complex128, complex128); 7] = [
        (complex128::new(10.0, 0.0), complex128::new(1.0, 0.0)),
        (
            complex128::new(0.0, 100.0),
            complex128::new(2.0, pi / (2.0 * ln10)),
        ),
        (complex128::new(-1.0, 0.0), complex128::new(0.0, pi / ln10)),
        (complex128::new(0.0, 0.0), complex128::new(-inf, 0.0)),
        (
            complex128::new(0.0, neg_zero),
            complex128::new(-inf, neg_zero),
        ),
        (
            complex128::new(neg_zero, 0.0),
            complex128::new(-inf, pi / ln10),
        ),
        (
            complex128::new(neg_zero, neg_zero),
            complex128::new(-inf, -pi / ln10),
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let x = cases[i].0;
        let want = cases[i].1;
        let got128 = log10_complex128(x);
        assert!(
            close_complex128(got128, want, 2),
            "log10({}) = {}, want {}",
            fmt_complex128(x),
            fmt_complex128(got128),
            fmt_complex128(want)
        );
        let got64 = log10_complex64(complex64::from_complex128(x));
        assert!(
            close_complex64(got64, complex64::from_complex128(want), 2),
            "log10(complex64({})) = {}, want {}",
            fmt_complex128(x),
            fmt_complex128(complex64::to_complex128(got64)),
            fmt_complex128(want)
        );
        let got32 = log10_complex32(complex32::from_complex128(x));
        assert!(
            close_complex32(got32, complex32::from_complex128(want), 2),
            "log10(complex32({})) = {}, want {}",
            fmt_complex128(x),
            fmt_complex128(complex32::to_complex128(got32)),
            fmt_complex128(want)
        );
        i += 1;
    }
    return;
}

#[test]
fn test_rect_group() {
    let zs: [complex128; 4] = [
        complex128::new(3.0, 4.0),
        complex128::new(-5.0, 12.0),
        complex128::new(-8.0, -15.0),
        complex128::new(7.0, -24.0),
    ];
    let mut i = 0usize;
    while i < zs.len() {
        let z = zs[i];
        let pr = polar_complex128(z);
        let w = rect_complex128(pr.0, pr.1);
        assert!(
            close_complex128(w, z, 2),
            "rect(polar({})) = {}",
            fmt_complex128(z),
            fmt_complex128(w)
        );

        let z64 = complex64::from_complex128(z);
        let pr64 = polar_complex64(z64);
        let w64 = rect_complex64(pr64.0, pr64.1);
        assert!(
            close_complex64(w64, z64, 2),
            "rect(polar(complex64({}))) = {}",
            fmt_complex128(z),
            fmt_complex128(complex64::to_complex128(w64))
        );

        let z32 = complex32::from_complex128(z);
        let pr32 = polar_complex32(z32);
        let w32 = rect_complex32(pr32.0, pr32.1);
        assert!(
            close_complex32(w32, z32, 2),
            "rect(polar(complex32({}))) = {}",
            fmt_complex128(z),
            fmt_complex128(complex32::to_complex128(w32))
        );
        i += 1;
    }

    let got = rect_complex128(2.0, std::f64::consts::FRAC_PI_2);
    let want = complex128::new(1.2246467991473532e-16, 2.0);
    assert!(
        close_complex128(got, want, 2),
        "rect(2, pi/2) = {}, want {}",
        fmt_complex128(got),
        fmt_complex128(want)
    );
    return;
}

struct Trig_Fn {
    name: &'static str,
    c128: fn(complex128) -> complex128,
    c64: fn(complex64) -> complex64,
    c32: fn(complex32) -> complex32,
}

#[test]
fn test_trig_groups() {
    let fns: [Trig_Fn; 7] = [
        Trig_Fn {
            name: "sin",
            c128: sin_complex128,
            c64: sin_complex64,
            c32: sin_complex32,
        },
        Trig_Fn {
            name: "cos",
            c128: cos_complex128,
            c64: cos_complex64,
            c32: cos_complex32,
        },
        Trig_Fn {
            name: "tan",
            c128: tan_complex128,
            c64: tan_complex64,
            c32: tan_complex32,
        },
        Trig_Fn {
            name: "cot",
            c128: cot_complex128,
            c64: cot_complex64,
            c32: cot_complex32,
        },
        Trig_Fn {
            name: "sinh",
            c128: sinh_complex128,
            c64: sinh_complex64,
            c32: sinh_complex32,
        },
        Trig_Fn {
            name: "cosh",
            c128: cosh_complex128,
            c64: cosh_complex64,
            c32: cosh_complex32,
        },
        Trig_Fn {
            name: "tanh",
            c128: tanh_complex128,
            c64: tanh_complex64,
            c32: tanh_complex32,
        },
    ];
    let zs: [complex128; 3] = [
        complex128::new(0.5, -0.25),
        complex128::new(-1.25, 2.0),
        complex128::new(0.75, 1.5),
    ];
    let mut fi = 0usize;
    while fi < fns.len() {
        let f = &fns[fi];
        let mut zi = 0usize;
        while zi < zs.len() {
            let z = zs[zi];
            let z64 = complex64::from_complex128(z);
            let got64 = (f.c64)(z64);
            let want64 = complex64::from_complex128((f.c128)(complex64::to_complex128(z64)));
            assert!(
                same_complex64(got64, want64),
                "{}(complex64({})) = {}, want {}",
                f.name,
                fmt_complex128(z),
                fmt_complex128(complex64::to_complex128(got64)),
                fmt_complex128(complex64::to_complex128(want64))
            );

            let z32 = complex32::from_complex128(z);
            let got32 = (f.c32)(z32);
            let want32 = complex32::from_complex128((f.c128)(complex32::to_complex128(z32)));
            assert!(
                same_complex32(got32, want32),
                "{}(complex32({})) = {}, want {}",
                f.name,
                fmt_complex128(z),
                fmt_complex128(complex32::to_complex128(got32)),
                fmt_complex128(complex32::to_complex128(want32))
            );
            zi += 1;
        }
        fi += 1;
    }
    return;
}

#[test]
fn test_pow_zero_base_nan_exponent() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let xs: [complex128; 4] = [
        complex128::new(0.0, 0.0),
        complex128::new(neg_zero, 0.0),
        complex128::new(0.0, neg_zero),
        complex128::new(neg_zero, neg_zero),
    ];
    let ys: [complex128; 2] = [complex128::new(nan, inf), complex128::new(nan, -inf)];
    let want = complex128::new(nan, nan);
    let mut xi = 0usize;
    while xi < xs.len() {
        let x = xs[xi];
        let mut yi = 0usize;
        while yi < ys.len() {
            let y = ys[yi];
            let got128 = pow_complex128(x, y);
            assert!(
                same_complex128(got128, want),
                "pow({}, {}) = {}, want NaN",
                fmt_complex128(x),
                fmt_complex128(y),
                fmt_complex128(got128)
            );
            let got64 = pow_complex64(complex64::from_complex128(x), complex64::from_complex128(y));
            assert!(
                same_complex64(got64, complex64::from_complex128(want)),
                "pow(complex64({}), complex64({})) = {}, want NaN",
                fmt_complex128(x),
                fmt_complex128(y),
                fmt_complex128(complex64::to_complex128(got64))
            );
            let got32 = pow_complex32(complex32::from_complex128(x), complex32::from_complex128(y));
            assert!(
                same_complex32(got32, complex32::from_complex128(want)),
                "pow(complex32({}), complex32({})) = {}, want NaN",
                fmt_complex128(x),
                fmt_complex128(y),
                fmt_complex128(complex32::to_complex128(got32))
            );
            yi += 1;
        }
        xi += 1;
    }
    return;
}

#[test]
fn test_pow_real_result() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let cases: [(complex128, complex128, complex128); 6] = [
        (
            complex128::new(2.0, 0.0),
            complex128::new(3.0, 0.0),
            complex128::new(8.0, 0.0),
        ),
        (
            complex128::new(1e200, 0.0),
            complex128::new(2.0, 0.0),
            complex128::new(inf, 0.0),
        ),
        (
            complex128::new(inf, 0.0),
            complex128::new(2.0, 0.0),
            complex128::new(inf, 0.0),
        ),
        (
            complex128::new(inf, 0.0),
            complex128::new(0.5, 0.0),
            complex128::new(inf, 0.0),
        ),
        (
            complex128::new(inf, 0.0),
            complex128::new(0.0, 0.0),
            complex128::new(1.0, 0.0),
        ),
        (
            complex128::new(nan, 0.0),
            complex128::new(0.0, 0.0),
            complex128::new(nan, nan),
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = pow_complex128(cases[i].0, cases[i].1);
        assert!(
            same_complex128(got, cases[i].2),
            "pow({}, {}) = {}, want {}",
            fmt_complex128(cases[i].0),
            fmt_complex128(cases[i].1),
            fmt_complex128(got),
            fmt_complex128(cases[i].2)
        );
        i += 1;
    }

    let got64 = pow_complex64(
        complex64::from_complex128(complex128::new(1e-30, 0.0)),
        complex64::from_complex128(complex128::new(-2.0, 0.0)),
    );
    let want64 = complex64::new(f32::INFINITY, -0.0f32);
    assert!(
        same_complex64(got64, want64),
        "pow(complex64(1e-30), -2) = {}, want {}",
        fmt_complex128(complex64::to_complex128(got64)),
        fmt_complex128(complex64::to_complex128(want64))
    );
    return;
}

#[test]
fn test_rect_real_result() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let cases: [(f64, f64, complex128); 6] = [
        (inf, 0.0, complex128::new(inf, 0.0)),
        (-inf, 0.0, complex128::new(-inf, neg_zero)),
        (inf, neg_zero, complex128::new(inf, neg_zero)),
        (0.0, inf, complex128::new(nan, nan)),
        (0.0, -inf, complex128::new(nan, nan)),
        (0.0, nan, complex128::new(nan, nan)),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let r = cases[i].0;
        let theta = cases[i].1;
        let want = cases[i].2;
        let got128 = rect_complex128(r, theta);
        assert!(
            same_complex128(got128, want),
            "rect({}, {}) = {}, want {}",
            r,
            theta,
            fmt_complex128(got128),
            fmt_complex128(want)
        );
        let got64 = rect_complex64(r as f32, theta as f32);
        assert!(
            same_complex64(got64, complex64::from_complex128(want)),
            "rect(f32({}), f32({})) = {}, want {}",
            r,
            theta,
            fmt_complex128(complex64::to_complex128(got64)),
            fmt_complex128(want)
        );
        let got32 = rect_complex32(f16::from_f64(r), f16::from_f64(theta));
        assert!(
            same_complex32(got32, complex32::from_complex128(want)),
            "rect(f16({}), f16({})) = {}, want {}",
            r,
            theta,
            fmt_complex128(complex32::to_complex128(got32)),
            fmt_complex128(want)
        );
        i += 1;
    }
    return;
}

#[test]
fn test_sqrt_imaginary_axis() {
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let tiny = ldexp_f64(1.0, -1074);
    let tiny_root = 1.5717277847026288e-162;
    let small = ldexp_f64(1.0, -1031);
    let small_root = ldexp_f64(1.0, -516);
    let cases: [(complex128, complex128); 9] = [
        (
            complex128::new(0.0, tiny),
            complex128::new(tiny_root, tiny_root),
        ),
        (
            complex128::new(neg_zero, tiny),
            complex128::new(tiny_root, tiny_root),
        ),
        (
            complex128::new(0.0, -tiny),
            complex128::new(tiny_root, -tiny_root),
        ),
        (
            complex128::new(neg_zero, -tiny),
            complex128::new(tiny_root, -tiny_root),
        ),
        (
            complex128::new(0.0, small),
            complex128::new(small_root, small_root),
        ),
        (complex128::new(0.0, 8.0), complex128::new(2.0, 2.0)),
        (complex128::new(0.0, -8.0), complex128::new(2.0, -2.0)),
        (complex128::new(nan, 0.0), complex128::new(nan, nan)),
        (complex128::new(nan, neg_zero), complex128::new(nan, nan)),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = sqrt_complex128(cases[i].0);
        assert!(
            same_complex128(got, cases[i].1),
            "sqrt({}) = {}, want {}",
            fmt_complex128(cases[i].0),
            fmt_complex128(got),
            fmt_complex128(cases[i].1)
        );
        i += 1;
    }
    return;
}

#[test]
fn test_exp_overflow() {
    let inf = f64::INFINITY;
    let neg_zero = -0.0f64;
    let pi = std::f64::consts::PI;
    let cases: [(complex128, complex128); 6] = [
        (complex128::new(710.0, 0.0), complex128::new(inf, 0.0)),
        (
            complex128::new(710.0, neg_zero),
            complex128::new(inf, neg_zero),
        ),
        (complex128::new(-746.0, 1.0), complex128::new(0.0, 0.0)),
        (complex128::new(-746.0, 2.0), complex128::new(neg_zero, 0.0)),
        (
            complex128::new(1.0, 1.0),
            complex128::new(1.4686939399158851, 2.2873552871788423),
        ),
        (
            complex128::new(1.0, pi / 2.0),
            complex128::new(1.664467570201392e-16, std::f64::consts::E),
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = exp_complex128(cases[i].0);
        assert!(
            close_complex128(got, cases[i].1, 2),
            "exp({}) = {}, want {}",
            fmt_complex128(cases[i].0),
            fmt_complex128(got),
            fmt_complex128(cases[i].1)
        );
        i += 1;
    }

    let got = exp_complex128(complex128::new(710.0, 0.8));
    let want = complex128::new(1.5564391422313159e308, 1.6025697525437586e308);
    assert!(
        close_complex128(got, want, 4),
        "exp(710+0.8i) = {}, want {}",
        fmt_complex128(got),
        fmt_complex128(want)
    );

    let got64 = exp_complex64(complex64::from_complex128(complex128::new(89.0, 0.0)));
    let want64 = complex64::new(f32::INFINITY, 0.0f32);
    assert!(
        same_complex64(got64, want64),
        "exp(complex64(89+0i)) = {}, want {}",
        fmt_complex128(complex64::to_complex128(got64)),
        fmt_complex128(complex64::to_complex128(want64))
    );
    return;
}

#[test]
fn test_ln_without_abs() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let eps = ldexp_f64(1.0, -30);
    let pi = std::f64::consts::PI;
    let cases: [(complex128, complex128); 8] = [
        (
            complex128::new(1.7e308, 1.7e308),
            complex128::new(710.07341048350827, pi / 4.0),
        ),
        (
            complex128::new(1.0, 1e-8),
            complex128::new(4.9999999999999999e-17, 1e-8),
        ),
        (
            complex128::new(0.6, 0.8),
            complex128::new(2.2204460492503132e-17, 0.9272952180016123),
        ),
        (
            complex128::new(1.0, eps),
            complex128::new(4.3368086899420177e-19, 9.3132257461547852e-10),
        ),
        (
            complex128::new(1e-310, 1e-310),
            complex128::new(-713.45480523787421, pi / 4.0),
        ),
        (complex128::new(-1.0, 0.0), complex128::new(0.0, pi)),
        (
            complex128::new(neg_zero, neg_zero),
            complex128::new(-inf, -pi),
        ),
        (complex128::new(nan, inf), complex128::new(inf, nan)),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = ln_complex128(cases[i].0);
        assert!(
            close_complex128(got, cases[i].1, 2),
            "ln({}) = {}, want {}",
            fmt_complex128(cases[i].0),
            fmt_complex128(got),
            fmt_complex128(cases[i].1)
        );
        i += 1;
    }
    return;
}

#[test]
fn test_sin_cos_sinh_cosh() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let sinh_cases: [Special; 13] = [
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(0.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(0.0, nan),
            any_re_sign: true,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(0.0, nan),
            any_re_sign: true,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 2.0,
            want: complex128::new(-inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(inf, nan),
            any_re_sign: true,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(inf, nan),
            any_re_sign: true,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    let cosh_cases: [Special; 13] = [
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(1.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(nan, 0.0),
            any_re_sign: false,
            any_im_sign: true,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(nan, 0.0),
            any_re_sign: false,
            any_im_sign: true,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 2.0,
            want: complex128::new(-inf, inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(inf, nan),
            any_re_sign: true,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(inf, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, 0.0),
            any_re_sign: false,
            any_im_sign: true,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    let signs: [f64; 2] = [1.0, -1.0];
    let mut ci = 0usize;
    while ci < sinh_cases.len() {
        let c = &sinh_cases[ci];
        let mut sxi = 0usize;
        while sxi < signs.len() {
            let sx = signs[sxi];
            let mut syi = 0usize;
            while syi < signs.len() {
                let sy = signs[syi];
                let z = complex128::new(sx * c.x, sy * c.y);
                let want = complex128::new(sx * c.want.real, sy * c.want.imag);
                let got = sinh_complex128(z);
                assert!(
                    same_special(got, want, c.any_re_sign, c.any_im_sign),
                    "sinh({}) = {}, want {}",
                    fmt_complex128(z),
                    fmt_complex128(got),
                    fmt_complex128(want)
                );
                let zs = complex128::new(z.imag, -z.real);
                let got_sin = sin_complex128(zs);
                let want_sin = complex128::new(want.imag, -want.real);
                assert!(
                    same_special(got_sin, want_sin, c.any_im_sign, c.any_re_sign),
                    "sin({}) = {}, want {}",
                    fmt_complex128(zs),
                    fmt_complex128(got_sin),
                    fmt_complex128(want_sin)
                );
                syi += 1;
            }
            sxi += 1;
        }
        ci += 1;
    }
    let mut cci = 0usize;
    while cci < cosh_cases.len() {
        let c = &cosh_cases[cci];
        let mut sxi = 0usize;
        while sxi < signs.len() {
            let sx = signs[sxi];
            let mut syi = 0usize;
            while syi < signs.len() {
                let sy = signs[syi];
                let z = complex128::new(sx * c.x, sy * c.y);
                let want = complex128::new(c.want.real, sx * sy * c.want.imag);
                let got = cosh_complex128(z);
                assert!(
                    same_special(got, want, c.any_re_sign, c.any_im_sign),
                    "cosh({}) = {}, want {}",
                    fmt_complex128(z),
                    fmt_complex128(got),
                    fmt_complex128(want)
                );
                let zs = complex128::new(z.imag, -z.real);
                let got_cos = cos_complex128(zs);
                assert!(
                    same_special(got_cos, want, c.any_re_sign, c.any_im_sign),
                    "cos({}) = {}, want {}",
                    fmt_complex128(zs),
                    fmt_complex128(got_cos),
                    fmt_complex128(want)
                );
                syi += 1;
            }
            sxi += 1;
        }
        cci += 1;
    }

    struct Case {
        name: &'static str,
        f: fn(complex128) -> complex128,
        x: complex128,
        want: complex128,
    }
    let cases: [Case; 7] = [
        Case {
            name: "sin",
            f: sin_complex128,
            x: complex128::new(0.0, 710.0),
            want: complex128::new(0.0, 1.1169973830808555e308),
        },
        Case {
            name: "cos",
            f: cos_complex128,
            x: complex128::new(0.0, 710.0),
            want: complex128::new(1.1169973830808555e308, neg_zero),
        },
        Case {
            name: "sinh",
            f: sinh_complex128,
            x: complex128::new(710.4, 0.5),
            want: complex128::new(1.4623722367640471e308, 7.9889759402263215e307),
        },
        Case {
            name: "sinh",
            f: sinh_complex128,
            x: complex128::new(-710.4, -0.5),
            want: complex128::new(-1.4623722367640471e308, -7.9889759402263215e307),
        },
        Case {
            name: "cosh",
            f: cosh_complex128,
            x: complex128::new(710.4, 0.5),
            want: complex128::new(1.4623722367640471e308, 7.9889759402263215e307),
        },
        Case {
            name: "sin",
            f: sin_complex128,
            x: complex128::new(0.0, 1e-20),
            want: complex128::new(0.0, 1e-20),
        },
        Case {
            name: "sinh",
            f: sinh_complex128,
            x: complex128::new(1e-10, 1.0),
            want: complex128::new(5.4030230586813976e-11, 0.8414709848078965),
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = (cases[i].f)(cases[i].x);
        assert!(
            close_complex128(got, cases[i].want, 2),
            "{}({}) = {}, want {}",
            cases[i].name,
            fmt_complex128(cases[i].x),
            fmt_complex128(got),
            fmt_complex128(cases[i].want)
        );
        i += 1;
    }
    return;
}

#[test]
fn test_tan_tanh_cot() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let tanh_cases: [Special; 13] = [
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(0.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(1.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(1.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 2.0,
            want: complex128::new(1.0, neg_zero),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(1.0, 0.0),
            any_re_sign: false,
            any_im_sign: true,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(1.0, 0.0),
            any_re_sign: false,
            any_im_sign: true,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    let signs: [f64; 2] = [1.0, -1.0];
    let mut ci = 0usize;
    while ci < tanh_cases.len() {
        let c = &tanh_cases[ci];
        let mut sxi = 0usize;
        while sxi < signs.len() {
            let sx = signs[sxi];
            let mut syi = 0usize;
            while syi < signs.len() {
                let sy = signs[syi];
                let z = complex128::new(sx * c.x, sy * c.y);
                let want = complex128::new(sx * c.want.real, sy * c.want.imag);
                let got = tanh_complex128(z);
                assert!(
                    same_special(got, want, c.any_re_sign, c.any_im_sign),
                    "tanh({}) = {}, want {}",
                    fmt_complex128(z),
                    fmt_complex128(got),
                    fmt_complex128(want)
                );

                let zt = complex128::new(z.imag, -z.real);
                let want_tan = complex128::new(want.imag, -want.real);
                let got_tan = tan_complex128(zt);
                assert!(
                    same_special(got_tan, want_tan, c.any_im_sign, c.any_re_sign),
                    "tan({}) = {}, want {}",
                    fmt_complex128(zt),
                    fmt_complex128(got_tan),
                    fmt_complex128(want_tan)
                );

                if c.x == 0.0 && c.y == 0.0 {
                    syi += 1;
                    continue;
                }
                let want_cot = complex128::new(want.imag, want.real);
                let got_cot = cot_complex128(zt);
                assert!(
                    same_special(got_cot, want_cot, c.any_im_sign, c.any_re_sign),
                    "cot({}) = {}, want {}",
                    fmt_complex128(zt),
                    fmt_complex128(got_cot),
                    fmt_complex128(want_cot)
                );
                syi += 1;
            }
            sxi += 1;
        }
        ci += 1;
    }

    struct Case {
        name: &'static str,
        f: fn(complex128) -> complex128,
        x: complex128,
        want: complex128,
    }
    let cases: [Case; 4] = [
        Case {
            name: "tan",
            f: tan_complex128,
            x: complex128::new(1.0, 400.0),
            want: complex128::new(0.0, 1.0),
        },
        Case {
            name: "tanh",
            f: tanh_complex128,
            x: complex128::new(400.0, 1.0),
            want: complex128::new(1.0, 0.0),
        },
        Case {
            name: "tan",
            f: tan_complex128,
            x: complex128::new(1.7e308, 0.0),
            want: complex128::new(-0.74079573698442525, 0.0),
        },
        Case {
            name: "cot",
            f: cot_complex128,
            x: complex128::new(1e-20, 0.0),
            want: complex128::new(1e20, neg_zero),
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = (cases[i].f)(cases[i].x);
        assert!(
            close_complex128(got, cases[i].want, 2),
            "{}({}) = {}, want {}",
            cases[i].name,
            fmt_complex128(cases[i].x),
            fmt_complex128(got),
            fmt_complex128(cases[i].want)
        );
        i += 1;
    }

    let got = tanh_complex128(complex128::new(0.0, std::f64::consts::FRAC_PI_2));
    let want = complex128::new(0.0, 16331239353195370.0);
    assert!(
        close_complex128(got, want, 2),
        "tanh(0+pi i/2) = {}, want {}",
        fmt_complex128(got),
        fmt_complex128(want)
    );

    let zs: [complex128; 3] = [
        complex128::new(0.5, 0.25),
        complex128::new(-1.25, 2.0),
        complex128::new(3.0, -0.75),
    ];
    let mut zi = 0usize;
    while zi < zs.len() {
        let z = zs[zi];
        let p = tan_complex128(z) * cot_complex128(z);
        assert!(
            abs_complex128(p - complex128::new(1.0, 0.0)) < 4.0 * f64::EPSILON,
            "tan({})*cot({}) = {}, want 1",
            fmt_complex128(z),
            fmt_complex128(z),
            fmt_complex128(p)
        );
        zi += 1;
    }
    return;
}

#[test]
fn test_asin_acos_asinh_acosh() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let pi = std::f64::consts::PI;
    let signs: [f64; 2] = [1.0, -1.0];

    let asinh_cases: [Special; 13] = [
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(0.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(inf, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(inf, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(inf, pi / 4.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(inf, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: inf,
            want: complex128::new(inf, nan),
            any_re_sign: true,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    let mut ci = 0usize;
    while ci < asinh_cases.len() {
        let c = &asinh_cases[ci];
        let mut sxi = 0usize;
        while sxi < signs.len() {
            let sx = signs[sxi];
            let mut syi = 0usize;
            while syi < signs.len() {
                let sy = signs[syi];
                let z = complex128::new(sx * c.x, sy * c.y);
                let want = complex128::new(sx * c.want.real, sy * c.want.imag);
                let got = asinh_complex128(z);
                assert!(
                    same_special(got, want, c.any_re_sign, c.any_im_sign),
                    "asinh({}) = {}, want {}",
                    fmt_complex128(z),
                    fmt_complex128(got),
                    fmt_complex128(want)
                );
                let zs = complex128::new(z.imag, -z.real);
                let want_asin = complex128::new(want.imag, -want.real);
                let got_asin = asin_complex128(zs);
                assert!(
                    same_special(got_asin, want_asin, c.any_im_sign, c.any_re_sign),
                    "asin({}) = {}, want {}",
                    fmt_complex128(zs),
                    fmt_complex128(got_asin),
                    fmt_complex128(want_asin)
                );
                syi += 1;
            }
            sxi += 1;
        }
        ci += 1;
    }

    let acos_cases: [Special; 20] = [
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(pi / 2.0, neg_zero),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: neg_zero,
            y: 0.0,
            want: complex128::new(pi / 2.0, neg_zero),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(pi / 2.0, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: neg_zero,
            y: nan,
            want: complex128::new(pi / 2.0, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(pi / 2.0, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(pi / 2.0, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -1.0,
            y: inf,
            want: complex128::new(pi / 2.0, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 0.0,
            want: complex128::new(pi, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 1.0,
            want: complex128::new(pi, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(0.0, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(0.0, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: inf,
            want: complex128::new(3.0 * pi / 4.0, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(pi / 4.0, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: nan,
            want: complex128::new(nan, inf),
            any_re_sign: false,
            any_im_sign: true,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(nan, inf),
            any_re_sign: false,
            any_im_sign: true,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: inf,
            want: complex128::new(nan, -inf),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    let mut ai = 0usize;
    while ai < acos_cases.len() {
        let c = &acos_cases[ai];
        let mut syi = 0usize;
        while syi < signs.len() {
            let sy = signs[syi];
            let z = complex128::new(c.x, sy * c.y);
            let want = complex128::new(c.want.real, sy * c.want.imag);
            let got = acos_complex128(z);
            assert!(
                same_special(got, want, c.any_re_sign, c.any_im_sign),
                "acos({}) = {}, want {}",
                fmt_complex128(z),
                fmt_complex128(got),
                fmt_complex128(want)
            );
            syi += 1;
        }
        ai += 1;
    }

    let acosh_cases: [Special; 19] = [
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(0.0, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: neg_zero,
            y: 0.0,
            want: complex128::new(0.0, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(inf, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(inf, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -1.0,
            y: inf,
            want: complex128::new(inf, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 0.0,
            want: complex128::new(inf, pi),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: 1.0,
            want: complex128::new(inf, pi),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: inf,
            want: complex128::new(inf, 3.0 * pi / 4.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(inf, pi / 4.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: -inf,
            y: nan,
            want: complex128::new(inf, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(inf, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: inf,
            want: complex128::new(inf, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    let mut aci = 0usize;
    while aci < acosh_cases.len() {
        let c = &acosh_cases[aci];
        let mut syi = 0usize;
        while syi < signs.len() {
            let sy = signs[syi];
            let z = complex128::new(c.x, sy * c.y);
            let want = complex128::new(c.want.real, sy * c.want.imag);
            let got = acosh_complex128(z);
            assert!(
                same_special(got, want, c.any_re_sign, c.any_im_sign),
                "acosh({}) = {}, want {}",
                fmt_complex128(z),
                fmt_complex128(got),
                fmt_complex128(want)
            );
            syi += 1;
        }
        aci += 1;
    }

    let e = 1.0 / ((1u64 << 30) as f64);
    struct Case {
        name: &'static str,
        f: fn(complex128) -> complex128,
        x: complex128,
        want: complex128,
    }
    let cases: [Case; 41] = [
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(0.0, 1e10),
            want: complex128::new(0.0, 23.7189981105004),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(1e200, 1.0),
            want: complex128::new(pi / 2.0, 461.2101657793691),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(1e200, 1.0),
            want: complex128::new(1e-200, -461.2101657793691),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(0.0, 1e4),
            want: complex128::new(0.0, 9.903487555036127),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(0.5, 1e-20),
            want: complex128::new(0.5235987755982989, 1.1547005383792515e-20),
        },
        Case {
            name: "asinh",
            f: asinh_complex128,
            x: complex128::new(1e-20, 0.8),
            want: complex128::new(1.6666666666666668e-20, 0.9272952180016123),
        },
        Case {
            name: "acosh",
            f: acosh_complex128,
            x: complex128::new(0.5, neg_zero),
            want: complex128::new(0.0, -1.0471975511965979),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(1.0 + e, 0.0),
            want: complex128::new(pi / 2.0, 4.315837287180596e-05),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(1.0 - e, e),
            want: complex128::new(1.5707489093762534, 1.964093789905154e-05),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(1.0 + e, e),
            want: complex128::new(1.570776685857008, 4.741741863889765e-05),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(-1.0 - e, -e),
            want: complex128::new(-1.570776685857008, -4.741741863889765e-05),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(1.0 + e, 0.0),
            want: complex128::new(0.0, -4.315837287180596e-05),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(1.0 - e, e),
            want: complex128::new(4.7417418643209126e-05, -1.964093789905154e-05),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(-1.0 + e, e),
            want: complex128::new(3.14154523617115, -1.964093789905154e-05),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(-1.0 - e, -e),
            want: complex128::new(3.1415730126519046, 4.741741863889765e-05),
        },
        Case {
            name: "asinh",
            f: asinh_complex128,
            x: complex128::new(0.0, 1.0 + e),
            want: complex128::new(4.315837287180596e-05, pi / 2.0),
        },
        Case {
            name: "asinh",
            f: asinh_complex128,
            x: complex128::new(e, 1.0 - e),
            want: complex128::new(1.964093789905154e-05, 1.5707489093762534),
        },
        Case {
            name: "asinh",
            f: asinh_complex128,
            x: complex128::new(-e, -1.0 - e),
            want: complex128::new(-4.741741863889765e-05, -1.570776685857008),
        },
        Case {
            name: "acosh",
            f: acosh_complex128,
            x: complex128::new(1.0 + e, 0.0),
            want: complex128::new(4.315837287180596e-05, 0.0),
        },
        Case {
            name: "acosh",
            f: acosh_complex128,
            x: complex128::new(1.0 - e, e),
            want: complex128::new(1.964093789905154e-05, 4.7417418643209126e-05),
        },
        Case {
            name: "acosh",
            f: acosh_complex128,
            x: complex128::new(-1.0 + e, -e),
            want: complex128::new(1.964093789905154e-05, -3.14154523617115),
        },
        Case {
            name: "acosh",
            f: acosh_complex128,
            x: complex128::new(-1.0 - e, e),
            want: complex128::new(4.741741863889765e-05, 3.1415730126519046),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(2.0, 0.0),
            want: complex128::new(pi / 2.0, 1.3169578969248168),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(2.0, neg_zero),
            want: complex128::new(pi / 2.0, -1.3169578969248168),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(-2.0, 0.0),
            want: complex128::new(-pi / 2.0, 1.3169578969248168),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(-2.0, neg_zero),
            want: complex128::new(-pi / 2.0, -1.3169578969248168),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(2.0, 0.0),
            want: complex128::new(0.0, -1.3169578969248168),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(2.0, neg_zero),
            want: complex128::new(0.0, 1.3169578969248168),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(-2.0, 0.0),
            want: complex128::new(pi, -1.3169578969248168),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(-2.0, neg_zero),
            want: complex128::new(pi, 1.3169578969248168),
        },
        Case {
            name: "asinh",
            f: asinh_complex128,
            x: complex128::new(0.0, 2.0),
            want: complex128::new(1.3169578969248168, pi / 2.0),
        },
        Case {
            name: "asinh",
            f: asinh_complex128,
            x: complex128::new(neg_zero, 2.0),
            want: complex128::new(-1.3169578969248168, pi / 2.0),
        },
        Case {
            name: "asinh",
            f: asinh_complex128,
            x: complex128::new(0.0, -2.0),
            want: complex128::new(1.3169578969248168, -pi / 2.0),
        },
        Case {
            name: "asinh",
            f: asinh_complex128,
            x: complex128::new(neg_zero, -2.0),
            want: complex128::new(-1.3169578969248168, -pi / 2.0),
        },
        Case {
            name: "acosh",
            f: acosh_complex128,
            x: complex128::new(0.5, 0.0),
            want: complex128::new(0.0, 1.0471975511965979),
        },
        Case {
            name: "acosh",
            f: acosh_complex128,
            x: complex128::new(-2.0, 0.0),
            want: complex128::new(1.3169578969248168, pi),
        },
        Case {
            name: "acosh",
            f: acosh_complex128,
            x: complex128::new(-2.0, neg_zero),
            want: complex128::new(1.3169578969248168, -pi),
        },
        Case {
            name: "asin",
            f: asin_complex128,
            x: complex128::new(6e299, 8e299),
            want: complex128::new(0.6435011087932844, 691.4686750787737),
        },
        Case {
            name: "acos",
            f: acos_complex128,
            x: complex128::new(-6e299, 8e299),
            want: complex128::new(2.214297435588181, -691.4686750787737),
        },
        Case {
            name: "asinh",
            f: asinh_complex128,
            x: complex128::new(6e299, -8e299),
            want: complex128::new(691.4686750787737, -0.9272952180016122),
        },
        Case {
            name: "acosh",
            f: acosh_complex128,
            x: complex128::new(-6e299, -8e299),
            want: complex128::new(691.4686750787737, -2.214297435588181),
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = (cases[i].f)(cases[i].x);
        assert!(
            close_complex128(got, cases[i].want, 2),
            "{}({}) = {}, want {}",
            cases[i].name,
            fmt_complex128(cases[i].x),
            fmt_complex128(got),
            fmt_complex128(cases[i].want)
        );
        i += 1;
    }
    return;
}

#[test]
fn test_atan_atanh() {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let neg_zero = -0.0f64;
    let pi = std::f64::consts::PI;
    let signs: [f64; 2] = [1.0, -1.0];

    let atanh_cases: [Special; 14] = [
        Special {
            x: 0.0,
            y: 0.0,
            want: complex128::new(0.0, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: nan,
            want: complex128::new(0.0, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: 0.0,
            want: complex128::new(inf, 0.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 0.0,
            y: inf,
            want: complex128::new(0.0, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: inf,
            want: complex128::new(0.0, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: 1.0,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 0.0,
            want: complex128::new(0.0, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: 1.0,
            want: complex128::new(0.0, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: inf,
            want: complex128::new(0.0, pi / 2.0),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: inf,
            y: nan,
            want: complex128::new(0.0, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 0.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: 1.0,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: inf,
            want: complex128::new(0.0, pi / 2.0),
            any_re_sign: true,
            any_im_sign: false,
        },
        Special {
            x: nan,
            y: nan,
            want: complex128::new(nan, nan),
            any_re_sign: false,
            any_im_sign: false,
        },
    ];
    let mut ci = 0usize;
    while ci < atanh_cases.len() {
        let c = &atanh_cases[ci];
        let mut sxi = 0usize;
        while sxi < signs.len() {
            let sx = signs[sxi];
            let mut syi = 0usize;
            while syi < signs.len() {
                let sy = signs[syi];
                let z = complex128::new(sx * c.x, sy * c.y);
                let want = complex128::new(sx * c.want.real, sy * c.want.imag);
                let got = atanh_complex128(z);
                assert!(
                    same_special(got, want, c.any_re_sign, c.any_im_sign),
                    "atanh({}) = {}, want {}",
                    fmt_complex128(z),
                    fmt_complex128(got),
                    fmt_complex128(want)
                );
                let zs = complex128::new(z.imag, -z.real);
                let want_atan = complex128::new(want.imag, -want.real);
                let got_atan = atan_complex128(zs);
                assert!(
                    same_special(got_atan, want_atan, c.any_im_sign, c.any_re_sign),
                    "atan({}) = {}, want {}",
                    fmt_complex128(zs),
                    fmt_complex128(got_atan),
                    fmt_complex128(want_atan)
                );
                syi += 1;
            }
            sxi += 1;
        }
        ci += 1;
    }

    struct Case {
        name: &'static str,
        f: fn(complex128) -> complex128,
        x: complex128,
        want: complex128,
    }
    let cases: [Case; 18] = [
        Case {
            name: "atan",
            f: atan_complex128,
            x: complex128::new(0.0, 2.0),
            want: complex128::new(pi / 2.0, 0.5493061443340549),
        },
        Case {
            name: "atan",
            f: atan_complex128,
            x: complex128::new(neg_zero, 2.0),
            want: complex128::new(-pi / 2.0, 0.5493061443340549),
        },
        Case {
            name: "atan",
            f: atan_complex128,
            x: complex128::new(0.0, -2.0),
            want: complex128::new(pi / 2.0, -0.5493061443340549),
        },
        Case {
            name: "atan",
            f: atan_complex128,
            x: complex128::new(neg_zero, -2.0),
            want: complex128::new(-pi / 2.0, -0.5493061443340549),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(2.0, 0.0),
            want: complex128::new(0.5493061443340549, pi / 2.0),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(2.0, neg_zero),
            want: complex128::new(0.5493061443340549, -pi / 2.0),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(-2.0, 0.0),
            want: complex128::new(-0.5493061443340549, pi / 2.0),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(-2.0, neg_zero),
            want: complex128::new(-0.5493061443340549, -pi / 2.0),
        },
        Case {
            name: "atan",
            f: atan_complex128,
            x: complex128::new(0.28, 0.96),
            want: complex128::new(pi / 4.0, 0.9729550745276566),
        },
        Case {
            name: "atan",
            f: atan_complex128,
            x: complex128::new(1e-200, 1.0),
            want: complex128::new(pi / 4.0, 230.60508288968455),
        },
        Case {
            name: "atan",
            f: atan_complex128,
            x: complex128::new(2e154, 0.5),
            want: complex128::new(pi / 2.0, 1.25e-309),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(1.0, 1e-10),
            want: complex128::new(11.8594990552502, 0.7853981634224483),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(0.5, 0.0),
            want: complex128::new(0.5493061443340549, 0.0),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(1e-20, 1e-20),
            want: complex128::new(1e-20, 1e-20),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(0.6, 0.8),
            want: complex128::new(0.34657359027997264, pi / 4.0),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(-0.6, -0.8),
            want: complex128::new(-0.34657359027997264, -pi / 4.0),
        },
        Case {
            name: "atan",
            f: atan_complex128,
            x: complex128::new(0.6, 0.8),
            want: complex128::new(pi / 4.0, 0.5493061443340549),
        },
        Case {
            name: "atanh",
            f: atanh_complex128,
            x: complex128::new(6e299, 8e299),
            want: complex128::new(6e-301, pi / 2.0),
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let got = (cases[i].f)(cases[i].x);
        assert!(
            close_complex128(got, cases[i].want, 2),
            "{}({}) = {}, want {}",
            cases[i].name,
            fmt_complex128(cases[i].x),
            fmt_complex128(got),
            fmt_complex128(cases[i].want)
        );
        i += 1;
    }
    let extra: [Case; 1] = [Case {
        name: "atan",
        f: atan_complex128,
        x: complex128::new(-6e299, 8e299),
        want: complex128::new(-pi / 2.0, 7.999999999999999e-301),
    }];
    let mut j = 0usize;
    while j < extra.len() {
        let got = (extra[j].f)(extra[j].x);
        assert!(
            close_complex128(got, extra[j].want, 2),
            "{}({}) = {}, want {}",
            extra[j].name,
            fmt_complex128(extra[j].x),
            fmt_complex128(got),
            fmt_complex128(extra[j].want)
        );
        j += 1;
    }
    return;
}
