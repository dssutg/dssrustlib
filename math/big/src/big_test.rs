use crate::big_test_util::*;
use crate::combinatorics::*;
use crate::common::*;
use crate::int::*;
use crate::radix::*;
use crate::rat::*;

#[test]
fn test_int_destroy() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut zero = Int::new();
    assert_eq!(
        int_set_from_integer(&mut a, -123456789i64, false),
        Error::None
    );
    assert_eq!(
        int_set_from_integer(&mut b, 987654321i64, false),
        Error::None
    );
    destroy(&mut a);
    destroy(&mut b);
    destroy(&mut zero);
    assert_eq!(a.used, 0);
    assert_eq!(a.digit.len(), 0);
    assert_eq!(a.digit.capacity(), 0);
    assert_eq!(a.sign, Sign::Zero_or_Positive);
    assert_eq!(a.flags, Flags::EMPTY);
    assert_eq!(b.used, 0);
    assert_eq!(zero.used, 0);
    destroy(&mut a);
    destroy(&mut b);
    destroy(&mut zero);
    assert_eq!(int_set_from_integer(&mut a, 42i32, false), Error::None);
    let value = get_i64(&a);
    assert_eq!(value, (42, Error::None));
    return;
}

#[test]
fn test_int_destroy_custom_allocator() {
    let mut a = Int::new();
    assert_eq!(
        int_set_from_integer(&mut a, 123456789i64, false),
        Error::None
    );
    destroy(&mut a);
    assert_eq!(a.used, 0);
    assert_eq!(a.digit.capacity(), 0);
    return;
}

#[test]
fn test_int_destroy_wipes_capacity() {
    // Rust drops the Vec, so this checks the observable reset state instead.
    let mut a = Int::new();
    assert_eq!(
        int_set_from_integer(&mut a, 123456789i64, false),
        Error::None
    );
    destroy(&mut a);
    assert_eq!(a.used, 0);
    assert_eq!(a.digit.len(), 0);
    assert_eq!(a.digit.capacity(), 0);
    assert_eq!(a.sign, Sign::Zero_or_Positive);
    assert_eq!(a.flags, Flags::EMPTY);
    return;
}

#[test]
fn test_permutations_and_combinations() {
    let mut calc = Int::new();
    let mut exp = Int::new();
    assert_eq!(
        permutations_without_repetition(&mut calc, 9000, 10),
        Error::None
    );
    assert_eq!(
        set_dec(&mut exp, "3469387884476822917768284664849390080000"),
        Error::None
    );
    assert_eq!(int_equals(&calc, &exp), (true, Error::None));

    assert_eq!(
        combinations_with_repetition(&mut calc, 9000, 10),
        Error::None
    );
    assert_eq!(
        set_dec(&mut exp, "965678962435231708695393645683400"),
        Error::None
    );
    assert_eq!(int_equals(&calc, &exp), (true, Error::None));

    assert_eq!(
        combinations_without_repetition(&mut calc, 9000, 10),
        Error::None
    );
    assert_eq!(
        set_dec(&mut exp, "956070294443568925751842114431600"),
        Error::None
    );
    assert_eq!(int_equals(&calc, &exp), (true, Error::None));
    return;
}

#[test]
fn test_rational_to_float() {
    let vectors: [(i64, i64, f64, f32, f16, bool); 4] = [
        (-1, 1, -1.0, -1.0, f16::from_f64(-1.0), true),
        (1, 4, 0.25, 0.25, f16::from_f64(0.25), true),
        (3, 4, 0.75, 0.75, f16::from_f64(0.75), true),
        (-3, 4, -0.75, -0.75, f16::from_f64(-0.75), true),
    ];
    let mut i = 0usize;
    while i < vectors.len() {
        let v = vectors[i];
        let mut r = Rat::default();
        assert_eq!(int_set_from_integer(&mut r.a, v.0, false), Error::None);
        assert_eq!(int_set_from_integer(&mut r.b, v.1, false), Error::None);
        let f64r = rat_to_f64(&r);
        assert_eq!(f64r.0, v.2);
        assert_eq!(f64r.1, v.5);
        assert_eq!(f64r.2, Error::None);
        let f32r = rat_to_f32(&r);
        assert_eq!(f32r.0, v.3);
        assert_eq!(f32r.1, v.5);
        assert_eq!(f32r.2, Error::None);
        let f16r = rat_to_f16(&r);
        assert_eq!(f16r.0, v.4);
        assert_eq!(f16r.1, v.5);
        assert_eq!(f16r.2, Error::None);
        i += 1;
    }
    return;
}

#[test]
fn bug_5931() {
    let mut numerator = Int::new();
    let mut divisor = Int::new();
    let mut quotient = Int::new();
    let mut remainder = Int::new();
    assert_eq!(set_dec(&mut numerator, "3351951982485649274893506249551461531869841455148098344430890360930192345844485855956241793418914802713278852793799976230545127411560969441984014513833901"), Error::None);
    assert_eq!(
        set_dec(
            &mut divisor,
            "115792089237316195423570985008687907853269984665640564039457584007908834671663"
        ),
        Error::None
    );
    assert_eq!(
        int_divmod(
            Some(&mut quotient),
            Some(&mut remainder),
            &numerator,
            &divisor
        ),
        Error::None
    );
    assert_eq!(
        to_dec(&quotient),
        "28948022309329048855892746252171976963317496166410141009864396001977208667923"
    );
    assert_eq!(
        to_dec(&remainder),
        "28948022309329048855892746252171976963317496166410141009864396001977208667952"
    );
    return;
}

#[test]
fn bug_8033() {
    let mut b = Int::new();
    let mut c = Int::new();
    let mut numerator = Int::new();
    let mut quotient = Int::new();
    let mut remainder = Int::new();
    assert_eq!(int_set_from_integer(&mut b, 1i32, false), Error::None);
    assert_eq!(shl_assign(&mut b, 10080), Error::None);
    let mut one = Int::new();
    let _ = int_set_from_integer(&mut one, 1i32, false);
    assert_eq!(add_assign(&mut b, &one), Error::None);
    let shifts: [isize; 5] = [0, 1, 64, 5000, 10080];
    let mut si = 0usize;
    while si < shifts.len() {
        let shift = shifts[si];
        assert_eq!(int_set_from_integer(&mut c, 1i32, false), Error::None);
        assert_eq!(shl_assign(&mut c, shift), Error::None);
        let mut one = Int::new();
        let _ = int_set_from_integer(&mut one, 1i32, false);
        assert_eq!(sub_assign(&mut c, &one), Error::None);
        assert_eq!(int_mul(&mut numerator, &b, &b), Error::None);
        assert_eq!(add_assign(&mut numerator, &c), Error::None);
        assert_eq!(
            int_divmod(Some(&mut quotient), Some(&mut remainder), &numerator, &b),
            Error::None
        );
        assert_eq!(int_compare(&quotient, &b).0, 0);
        assert_eq!(int_compare(&remainder, &c).0, 0);
        si += 1;
    }
    return;
}

#[test]
fn bug_rat_mul_rat_square() {
    let mut x = Rat::default();
    let mut square = Rat::default();
    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    assert_eq!(rat_mul_rat(&mut square, &x, &x), Error::None);
    let xcopy = x.clone();
    assert_eq!(rat_mul_rat(&mut x, &xcopy, &xcopy), Error::None);
    assert_eq!(to_dec(&square.a), "4");
    assert_eq!(to_dec(&square.b), "9");
    assert_eq!(to_dec(&x.a), "4");
    assert_eq!(to_dec(&x.b), "9");
    return;
}

#[test]
fn bug_int_random_previous_value() {
    let mut a = Int::new();
    let mut r = Int::new();
    assert_eq!(int_set_from_integer(&mut a, 1i32, false), Error::None);
    assert_eq!(shl_assign(&mut a, 1000), Error::None);
    let mut one = Int::new();
    let _ = int_set_from_integer(&mut one, 1i32, false);
    assert_eq!(sub_assign(&mut a, &one), Error::None);
    assert_eq!(neg_assign(&mut a), Error::None);
    assert_eq!(int_random(&mut a, 100), Error::None);
    assert_eq!(a.sign, Sign::Zero_or_Positive);
    let mut i = a.used;
    while i < a.digit.len() {
        assert_eq!(a.digit[i], 0, "digit {} above used is {:x}", i, a.digit[i]);
        i += 1;
    }
    assert_eq!(int_copy(&mut r, &a, false), Error::None);
    assert_eq!(shl_assign(&mut a, 70), Error::None);
    assert_eq!(shl_assign(&mut r, 70), Error::None);
    assert_eq!(int_equals(&a, &r), (true, Error::None));
    return;
}

#[test]
fn bug_set_stale_digits() {
    let mut a = Int::new();
    assert_eq!(int_set_from_integer(&mut a, 1i32, false), Error::None);
    assert_eq!(shl_assign(&mut a, 1000), Error::None);
    let mut one = Int::new();
    let _ = int_set_from_integer(&mut one, 1i32, false);
    assert_eq!(sub_assign(&mut a, &one), Error::None);
    assert_eq!(int_set_from_integer(&mut a, 0u64, false), Error::None);
    assert_eq!(a.used, 0);
    let mut i = a.used;
    while i < a.digit.len() {
        assert_eq!(
            a.digit[i], 0,
            "after set(u64(0)), digit {} above used is {:x}",
            i, a.digit[i]
        );
        i += 1;
    }
    assert_eq!(int_set_from_integer(&mut a, 1i32, false), Error::None);
    assert_eq!(shl_assign(&mut a, 1000), Error::None);
    let mut one = Int::new();
    let _ = int_set_from_integer(&mut one, 1i32, false);
    assert_eq!(sub_assign(&mut a, &one), Error::None);
    assert_eq!(int_set_from_integer(&mut a, i64::MIN, false), Error::None);
    let value = get_i64(&a);
    assert_eq!(value, (i64::MIN, Error::None));
    i = a.used;
    while i < a.digit.len() {
        assert_eq!(
            a.digit[i], 0,
            "after set(min(i64)), digit {} above used is {:x}",
            i, a.digit[i]
        );
        i += 1;
    }
    return;
}

#[test]
fn test_atoi() {
    let mut a = Int::new();
    let mut b = Int::new();
    let sizes: [isize; 4] = [8, 64, 200, 2048];
    let mut si = 0usize;
    while si < sizes.len() {
        let bits = sizes[si];
        let mut negi = 0usize;
        while negi < 2 {
            let negative = negi == 1;
            assert_eq!(int_random(&mut a, bits), Error::None);
            if negative {
                assert_eq!(neg_assign(&mut a), Error::None);
            }
            let mut radix = 2i8;
            while radix <= 64 {
                let size = radix_size(&a, radix, false);
                assert_eq!(size.1, Error::None);
                let mut buffer: Vec<u8> = Vec::with_capacity(size.0 as usize);
                let mut k = 0usize;
                while k < size.0 as usize {
                    buffer.push(0);
                    k += 1;
                }
                let written = _itoa_raw_old(&a, radix, &mut buffer, false);
                assert_eq!(written.1, Error::None);
                let mut input = String::new();
                let mut j = 0usize;
                while j < written.0 {
                    input.push(buffer[j] as char);
                    j += 1;
                }
                assert_eq!(int_atoi(&mut b, &input, radix, None), Error::None);
                let equal = int_equals(&a, &b);
                assert!(
                    equal.0,
                    "radix {}: atoi({:?}) read back a different number",
                    radix, input
                );
                radix += 1;
            }
            negi += 1;
        }
        si += 1;
    }

    struct Case {
        input: &'static str,
        radix: i8,
        err: Error,
        expected: &'static str,
        n: isize,
    }
    let cases: [Case; 31] = [
        Case {
            input: "1F",
            radix: 16,
            err: Error::None,
            expected: "31",
            n: 2,
        },
        Case {
            input: "-0",
            radix: 10,
            err: Error::None,
            expected: "0",
            n: 2,
        },
        Case {
            input: "+1",
            radix: 64,
            err: Error::None,
            expected: "3969",
            n: 2,
        },
        Case {
            input: "00000000000000000000000000000000000012",
            radix: 10,
            err: Error::None,
            expected: "12",
            n: 38,
        },
        Case {
            input: "1F\n",
            radix: 16,
            err: Error::Trailing_Whitespace,
            expected: "31",
            n: 2,
        },
        Case {
            input: "-ff\r\n",
            radix: 16,
            err: Error::Trailing_Whitespace,
            expected: "-255",
            n: 3,
        },
        Case {
            input: "123456789abcdef\n",
            radix: 16,
            err: Error::Trailing_Whitespace,
            expected: "81985529216486895",
            n: 15,
        },
        Case {
            input: "123456789abcdef0123 ",
            radix: 16,
            err: Error::Trailing_Whitespace,
            expected: "5373003642731685151011",
            n: 19,
        },
        Case {
            input: "123 \t\x0b\x0c\r\n",
            radix: 10,
            err: Error::Trailing_Whitespace,
            expected: "123",
            n: 3,
        },
        Case {
            input: "-12\0\0",
            radix: 10,
            err: Error::Trailing_Whitespace,
            expected: "-12",
            n: 3,
        },
        Case {
            input: "1234567890123456789012345\n",
            radix: 10,
            err: Error::Trailing_Whitespace,
            expected: "1234567890123456789012345",
            n: 25,
        },
        Case {
            input: "1Fg",
            radix: 16,
            err: Error::Invalid_Character,
            expected: "31",
            n: 2,
        },
        Case {
            input: "f.f",
            radix: 16,
            err: Error::Invalid_Character,
            expected: "15",
            n: 1,
        },
        Case {
            input: "-1x",
            radix: 16,
            err: Error::Invalid_Character,
            expected: "-1",
            n: 2,
        },
        Case {
            input: "123456789abcdef0123x",
            radix: 16,
            err: Error::Invalid_Character,
            expected: "5373003642731685151011",
            n: 19,
        },
        Case {
            input: "101012",
            radix: 2,
            err: Error::Invalid_Character,
            expected: "21",
            n: 5,
        },
        Case {
            input: "123x",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "123",
            n: 3,
        },
        Case {
            input: "12.3",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "12",
            n: 2,
        },
        Case {
            input: "-12x",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "-12",
            n: 3,
        },
        Case {
            input: "123456789012345678x",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "123456789012345678",
            n: 18,
        },
        Case {
            input: "1234567890123456789012345x",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "1234567890123456789012345",
            n: 25,
        },
        Case {
            input: "12a",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "12",
            n: 2,
        },
        Case {
            input: "1\n23",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "1",
            n: 1,
        },
        Case {
            input: "12 \nx",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "12",
            n: 2,
        },
        Case {
            input: " 12",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "0",
            n: 0,
        },
        Case {
            input: "-x",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "0",
            n: 0,
        },
        Case {
            input: "--1",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "0",
            n: 0,
        },
        Case {
            input: "-\n",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "0",
            n: 0,
        },
        Case {
            input: "- \r\n",
            radix: 16,
            err: Error::Invalid_Character,
            expected: "0",
            n: 0,
        },
        Case {
            input: "+1",
            radix: 10,
            err: Error::Invalid_Character,
            expected: "0",
            n: 0,
        },
        Case {
            input: "",
            radix: 10,
            err: Error::Empty_Input,
            expected: "0",
            n: 0,
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut n = -1isize;
        let err = int_atoi(&mut b, c.input, c.radix, Some(&mut n));
        let s = to_dec(&b);
        assert!(
            err == c.err && s == c.expected && n == c.n,
            "atoi({:?}, {}) = {:?}, {}, n = {}, expected {:?}, {}, n = {}",
            c.input,
            c.radix,
            err,
            s,
            n,
            c.err,
            c.expected,
            c.n
        );
        ci += 1;
    }
    let empty_cases: [(&str, i8); 3] = [("-", 16), ("\n", 10), (" \t\0", 16)];
    let mut ei = 0usize;
    while ei < empty_cases.len() {
        let mut n = -1isize;
        let err = int_atoi(&mut b, empty_cases[ei].0, empty_cases[ei].1, Some(&mut n));
        assert_eq!(err, Error::Empty_Input);
        assert_eq!(to_dec(&b), "0");
        assert_eq!(n, 0);
        ei += 1;
    }

    let n_cases: [(&str, isize); 14] = [
        ("12", 2),
        ("-12", 3),
        ("12x", 2),
        ("-12x", 3),
        ("12 \n", 2),
        ("-12\n", 3),
        ("-", 0),
        ("-x", 0),
        ("- \r\n", 0),
        ("--1", 0),
        ("x", 0),
        (" 12", 0),
        ("\n", 0),
        ("", 0),
    ];
    let mut ni = 0usize;
    while ni < n_cases.len() {
        let mut n = -1isize;
        let _ = int_atoi(&mut b, n_cases[ni].0, 10, Some(&mut n));
        assert_eq!(n, n_cases[ni].1, "atoi({:?}) n", n_cases[ni].0);
        ni += 1;
    }

    let mut n = -1isize;
    assert_eq!(
        int_atoi(&mut b, "12", 65, Some(&mut n)),
        Error::Invalid_Argument
    );
    assert_eq!(n, 0);
    return;
}

#[test]
fn test_digit_power_of_two() {
    let d: DIGIT = (1u64 << 32) | (1u64 << 30);
    let mut a = Int::new();
    let mut b = Int::new();
    let mut q = Int::new();
    assert_eq!(int_set_from_integer(&mut a, 3i32, false), Error::None);
    assert_eq!(int_mul_digit(&mut b, &a, d), Error::None);
    let product = get_u64(&b);
    assert_eq!(product, (3u64 * d, Error::None));
    let rem = int_divmod_digit(&mut q, &b, d);
    assert_eq!(rem, (0, Error::None));
    let quotient = get_u64(&q);
    assert_eq!(quotient, (3u64, Error::None));

    assert_eq!(int_set_from_integer(&mut a, 1u64 << 40, false), Error::None);
    assert_eq!(int_is_power_of_two(&a), (true, Error::None));
    assert_eq!(
        int_set_from_integer(&mut a, (1u64 << 32) | 1, false),
        Error::None
    );
    assert_eq!(int_is_power_of_two(&a), (false, Error::None));

    assert_eq!(int_set_from_integer(&mut a, 1i32, false), Error::None);
    assert_eq!(shl_assign(&mut a, 64), Error::None);
    let log_d = int_log(&a, d);
    assert_eq!(log_d, (1, Error::None));
    return;
}

#[test]
fn test_itoa() {
    let mut a = Int::new();
    assert_eq!(int_random(&mut a, 2048), Error::None);
    let mut radix = 2i8;
    while radix <= 64 {
        if platform_int_is_power_of_two(radix as isize) {
            radix += 1;
            continue;
        }
        let size = radix_size(&a, radix, false);
        assert_eq!(size.1, Error::None);
        let mut buffer_old: Vec<u8> = Vec::with_capacity(size.0 as usize);
        let mut buffer_new: Vec<u8> = Vec::with_capacity(size.0 as usize);
        let mut k = 0usize;
        while k < size.0 as usize {
            buffer_old.push(0);
            buffer_new.push(0);
            k += 1;
        }
        let written_old = _itoa_raw_old(&a, radix, &mut buffer_old, false);
        let written_new = _itoa_raw_full(&a, radix, &mut buffer_new, false);
        assert_eq!(written_old.1, Error::None);
        assert_eq!(written_new.1, Error::None);
        let mut str_old = String::new();
        let mut i = 0usize;
        while i < written_old.0 {
            str_old.push(buffer_old[i] as char);
            i += 1;
        }
        let mut str_new = String::new();
        i = 0;
        while i < written_new.0 {
            str_new.push(buffer_new[i] as char);
            i += 1;
        }
        assert_eq!(str_new, str_old);
        radix += 1;
    }

    assert_eq!(set_dec(&mut a, "2970714761494550000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000802525522395693895558562897961119110387707542077460459880227570865486047631557732177235787527971863645406120285117781450154113859156752194121206131440514109132606823127467068869589613665129498148285292867292641704871893467328665051712596763187306247339023362481"), Error::None);
    let size = radix_size(&a, 10, false);
    let mut buffer_old: Vec<u8> = Vec::with_capacity(size.0 as usize);
    let mut buffer_new: Vec<u8> = Vec::with_capacity(size.0 as usize);
    let mut k = 0usize;
    while k < size.0 as usize {
        buffer_old.push(0);
        buffer_new.push(0);
        k += 1;
    }
    let written_old = _itoa_raw_old(&a, 10, &mut buffer_old, false);
    let written_new = _itoa_raw_full(&a, 10, &mut buffer_new, false);
    let mut str_old = String::new();
    let mut i = 0usize;
    while i < written_old.0 {
        str_old.push(buffer_old[i] as char);
        i += 1;
    }
    let mut str_new = String::new();
    i = 0;
    while i < written_new.0 {
        str_new.push(buffer_new[i] as char);
        i += 1;
    }
    assert_eq!(str_new, str_old);
    return;
}

use crate::private::*;

struct Test_Rng {
    state: u64,
}

impl Test_Rng {
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        return z ^ (z >> 31);
    }
    fn next_below(&mut self, n: u64) -> u64 {
        return self.next_u64() % n;
    }
}

fn random_signed(rng: &mut Test_Rng, x: &mut Int, bits: isize) {
    if bits == 0 {
        let _ = int_set_from_integer(x, 0i32, false);
        return;
    }
    let _ = int_random(x, bits);
    if rng.next_below(2) == 0 {
        let c = x.clone();
        let _ = int_neg(x, &c);
    }
    return;
}

fn expect_quotient(
    q: &Int,
    want_q: &Int,
    rem: DIGIT,
    want_rem: u64,
    err: Error,
    a: &Int,
    d: DIGIT,
) {
    let equal = int_equals(q, want_q);
    let mut clamped = q.used == 0 || q.digit[q.used - 1] != 0;
    let mut i = q.used;
    while i < q.digit.len() {
        if q.digit[i] != 0 {
            clamped = false;
        }
        i += 1;
    }
    assert!(
        err == Error::None && equal.0 && clamped && rem == want_rem,
        "divmod_digit({}, {}) = {} (used {}), {}, {:?}; want {}, {}",
        to_dec(a),
        d,
        to_dec(q),
        q.used,
        rem,
        err,
        to_dec(want_q),
        want_rem
    );
    return;
}

fn check_divmod_digit(a: &Int, d: DIGIT) -> bool {
    let mut want_q = Int::new();
    let mut want_r = Int::new();
    let mut divisor = Int::new();
    let mut magnitude = Int::new();
    let _ = int_set_from_integer(&mut divisor, d, false);
    let _ = int_abs(&mut magnitude, a);
    let _ = int_divmod(Some(&mut want_q), Some(&mut want_r), &magnitude, &divisor);
    if a.sign == Sign::Negative {
        let _ = neg_assign(&mut want_q);
    }
    let want_rem = get_u64(&want_r).0;
    let mut want_mod = want_rem;
    if a.sign == Sign::Negative && want_rem != 0 {
        want_mod = d - want_rem;
    }
    let rem = int_mod_digit(a, d);
    assert!(
        rem.1 == Error::None && rem.0 == want_mod,
        "int_mod_digit({}, {}) = {}, {:?}; want {}",
        to_dec(a),
        d,
        rem.0,
        rem.1,
        want_mod
    );
    let rem2 = _private_int_mod_digit(a, d);
    assert_eq!(
        rem2,
        want_rem,
        "_private_int_mod_digit({}, {})",
        to_dec(a),
        d
    );

    let mut q = Int::new();
    let rem3 = int_divmod_digit(&mut q, a, d);
    expect_quotient(&q, &want_q, rem3.0, want_rem, rem3.1, a, d);

    let _ = int_copy(&mut q, a, false);
    let acopy = a.clone();
    let rem4 = int_divmod_digit(&mut q, &acopy, d);
    expect_quotient(&q, &want_q, rem4.0, want_rem, rem4.1, a, d);

    let _ = int_set_from_integer(&mut q, 1i32, false);
    let _ = shl_assign(&mut q, 5000);
    let _ = sub_digit_assign(&mut q, 1);
    let rem5 = int_divmod_digit(&mut q, a, d);
    expect_quotient(&q, &want_q, rem5.0, want_rem, rem5.1, a, d);
    return true;
}

#[test]
fn test_divmod_digit() {
    let mut rng = Test_Rng { state: 0x12345678 };
    let divisors: [DIGIT; 14] = [
        1,
        2,
        3,
        5,
        7,
        10,
        1u64 << 31,
        1u64 << 62,
        1u64 << 63,
        (1u64 << 62) + 1,
        (1u64 << 63) - 1,
        (1u64 << 63) + 1,
        _DIGIT_MAX,
        1_000_000_000_000_000_000,
    ];
    let sizes: [isize; 11] = [0, 1, 62, 63, 64, 126, 127, 128, 200, 1000, 4000];
    let mut a = Int::new();
    let mut si = 0usize;
    while si < sizes.len() {
        let bits = sizes[si];
        let mut rep = 0usize;
        while rep < 4 {
            random_signed(&mut rng, &mut a, bits);
            let mut di = 0usize;
            while di < divisors.len() {
                assert!(check_divmod_digit(&a, divisors[di]));
                di += 1;
            }
            let mut k = 0usize;
            while k < 8 {
                let shift = rng.next_below(64) as u32;
                let d = rng.next_u64() >> shift;
                if d != 0 {
                    assert!(check_divmod_digit(&a, d));
                }
                k += 1;
            }
            rep += 1;
        }
        si += 1;
    }
    let mut q = Int::new();
    let _ = int_set_from_integer(&mut a, 12345i32, false);
    let r1 = int_divmod_digit(&mut q, &a, 0);
    assert_eq!(r1.1, Error::Division_by_Zero);
    let r2 = int_mod_digit(&a, 0);
    assert_eq!(r2.1, Error::Division_by_Zero);
    return;
}

#[test]
fn test_digit_reciprocal() {
    let mut rng = Test_Rng { state: 0xabcdef };
    let mut all_ones = Int::new();
    let mut two_64 = Int::new();
    let _ = set_u128(&mut all_ones, u128::MAX);
    let _ = int_set_from_integer(&mut two_64, 1i32, false);
    let _ = shl_assign(&mut two_64, 64);
    let divisors: [DIGIT; 14] = [
        1,
        2,
        3,
        5,
        7,
        10,
        1u64 << 31,
        1u64 << 62,
        1u64 << 63,
        (1u64 << 62) + 1,
        (1u64 << 63) - 1,
        (1u64 << 63) + 1,
        _DIGIT_MAX,
        1_000_000_000_000_000_000,
    ];
    let mut di = 0usize;
    while di < divisors.len() {
        let d = divisors[di];
        let r = _private_digit_reciprocal(d);
        let mut shifted = Int::new();
        let mut want = Int::new();
        let _ = int_set_from_integer(&mut shifted, d, false);
        let _ = shl_assign(&mut shifted, r.shift as isize);
        let _ = int_div(&mut want, &all_ones, &shifted);
        let _ = sub_assign(&mut want, &two_64);
        let want_reciprocal = get_u64(&want).0;
        let want_divisor = get_u64(&shifted).0;
        assert!(
            r.divisor == want_divisor && (r.divisor >> 63) == 1 && r.reciprocal == want_reciprocal,
            "reciprocal of {}: {:?}",
            d,
            r
        );
        di += 1;
    }
    let mut k = 0usize;
    while k < 1000 {
        let shift = rng.next_below(64) as u32;
        let d = rng.next_u64() >> shift;
        if d != 0 {
            let r = _private_digit_reciprocal(d);
            let mut shifted = Int::new();
            let mut want = Int::new();
            let _ = int_set_from_integer(&mut shifted, d, false);
            let _ = shl_assign(&mut shifted, r.shift as isize);
            let _ = int_div(&mut want, &all_ones, &shifted);
            let _ = sub_assign(&mut want, &two_64);
            let want_reciprocal = get_u64(&want).0;
            let want_divisor = get_u64(&shifted).0;
            assert!(
                r.divisor == want_divisor
                    && (r.divisor >> 63) == 1
                    && r.reciprocal == want_reciprocal,
                "reciprocal of {}: {:?}",
                d,
                r
            );
        }
        k += 1;
    }
    return;
}

fn check_round_trip(a: &Int, radix: i8) -> bool {
    let s = int_itoa_string(a, radix, false);
    assert_eq!(s.1, Error::None, "itoa({}, {})", to_dec(a), radix);
    let mut b = Int::new();
    let err = int_atoi(&mut b, &s.0, radix, None);
    let equal = int_equals(&b, a);
    assert!(
        err == Error::None && equal.0,
        "atoi(itoa({}, {}) = {:?}) = {}, {:?}",
        to_dec(a),
        radix,
        s.0,
        to_dec(&b),
        err
    );
    return true;
}

#[test]
fn test_itoa_round_trip() {
    let mut rng = Test_Rng { state: 0x5555 };
    let mut a = Int::new();
    let b = Int::new();
    let mut ten = Int::new();
    let sizes: [isize; 8] = [1, 63, 64, 126, 127, 200, 1000, 4000];
    let mut si = 0usize;
    while si < sizes.len() {
        random_signed(&mut rng, &mut a, sizes[si]);
        let mut radix = 2i8;
        while radix <= 64 {
            assert!(check_round_trip(&a, radix));
            radix += 1;
        }
        si += 1;
    }
    let _ = int_set_from_integer(&mut ten, 10i32, false);
    let exponents: [isize; 9] = [1, 17, 18, 19, 35, 36, 37, 54, 100];
    let mut ei = 0usize;
    while ei < exponents.len() {
        let _ = int_pow(&mut a, &ten, exponents[ei]);
        assert!(check_round_trip(&a, 10));
        let _ = sub_digit_assign(&mut a, 1);
        assert!(check_round_trip(&a, 10));
        ei += 1;
    }
    let _ = b;
    return;
}

fn euclid_gcd(g: &mut Int, a: &Int, b: &Int) {
    let mut x = Int::new();
    let mut y = Int::new();
    let mut r = Int::new();
    let _ = int_abs(&mut x, a);
    let _ = int_abs(&mut y, b);
    while !internal_int_is_zero(&y) {
        let _ = int_mod(&mut r, &x, &y);
        let tmp = x;
        x = y;
        y = r;
        r = tmp;
    }
    let _ = int_copy(g, &x, false);
    return;
}

fn expect_gcd_int(got: &Int, want: &Int, err: Error, what: &str, a: &Int, b: &Int) {
    let equal = int_equals(got, want);
    assert!(
        err == Error::None && equal.0 && got.sign != Sign::Negative,
        "{} ({}, {}) = {}, {:?}; want {}",
        what,
        to_dec(a),
        to_dec(b),
        to_dec(got),
        err,
        to_dec(want)
    );
    return;
}

fn check_gcd(a: &Int, b: &Int) -> bool {
    let mut want_gcd = Int::new();
    let mut want_lcm = Int::new();
    euclid_gcd(&mut want_gcd, a, b);
    if internal_int_is_zero(&want_gcd) {
        let _ = int_set_from_integer(&mut want_lcm, 0i32, false);
    } else {
        let _ = int_mul(&mut want_lcm, a, b);
        let _ = abs_assign(&mut want_lcm);
        let wlcopy = want_lcm.clone();
        let _ = int_div(&mut want_lcm, &wlcopy, &want_gcd);
    }
    let mut g = Int::new();
    let mut l = Int::new();
    let err = int_gcd(&mut g, a, b);
    expect_gcd_int(&g, &want_gcd, err, "gcd", a, b);
    let err = int_gcd_lcm(Some(&mut g), Some(&mut l), a, b);
    expect_gcd_int(&g, &want_gcd, err, "gcd_lcm gcd", a, b);
    expect_gcd_int(&l, &want_lcm, err, "gcd_lcm lcm", a, b);

    let _ = int_copy(&mut g, a, false);
    let acopy = a.clone();
    let err = int_gcd(&mut g, &acopy, b);
    expect_gcd_int(&g, &want_gcd, err, "gcd res=a", a, b);

    let _ = int_copy(&mut g, b, false);
    let bcopy = b.clone();
    let err = int_gcd(&mut g, a, &bcopy);
    expect_gcd_int(&g, &want_gcd, err, "gcd res=b", a, b);

    let _ = int_copy(&mut l, a, false);
    let acopy2 = a.clone();
    let err = int_lcm(&mut l, &acopy2, b);
    expect_gcd_int(&l, &want_lcm, err, "lcm res=a", a, b);

    let _ = int_copy(&mut g, a, false);
    let gcopy = g.clone();
    let err = int_gcd(&mut g, &gcopy, &gcopy);
    let _ = int_abs(&mut l, a);
    expect_gcd_int(&g, &l, err, "gcd res=a=b", a, a);
    return true;
}

#[test]
fn test_gcd_random() {
    let mut rng = Test_Rng { state: 0x7777 };
    let mut a = Int::new();
    let mut b = Int::new();
    let sizes: [isize; 13] = [1, 30, 62, 63, 64, 100, 126, 127, 128, 200, 500, 1000, 3000];
    let mut ai = 0usize;
    while ai < sizes.len() {
        let mut bi = 0usize;
        while bi < sizes.len() {
            let mut rep = 0usize;
            while rep < 3 {
                random_signed(&mut rng, &mut a, sizes[ai]);
                random_signed(&mut rng, &mut b, sizes[bi]);
                assert!(check_gcd(&a, &b));
                rep += 1;
            }
            bi += 1;
        }
        ai += 1;
    }
    return;
}

#[test]
fn test_gcd_common_factor() {
    let mut rng = Test_Rng { state: 0x8888 };
    let mut a = Int::new();
    let mut b = Int::new();
    let mut g = Int::new();
    let factor_sizes: [isize; 7] = [1, 20, 63, 64, 126, 200, 1000];
    let sizes: [isize; 5] = [1, 63, 64, 300, 1000];
    let mut fi = 0usize;
    while fi < factor_sizes.len() {
        let mut ai = 0usize;
        while ai < sizes.len() {
            let mut bi = 0usize;
            while bi < sizes.len() {
                random_signed(&mut rng, &mut g, factor_sizes[fi]);
                random_signed(&mut rng, &mut a, sizes[ai]);
                random_signed(&mut rng, &mut b, sizes[bi]);
                let acopy = a.clone();
                let _ = int_mul(&mut a, &acopy, &g);
                let bcopy = b.clone();
                let _ = int_mul(&mut b, &bcopy, &g);
                assert!(check_gcd(&a, &b));
                bi += 1;
            }
            ai += 1;
        }
        fi += 1;
    }
    return;
}

#[test]
fn test_gcd_fibonacci() {
    let mut rng = Test_Rng { state: 0x9999 };
    let mut f0 = Int::new();
    let mut f1 = Int::new();
    let mut s0 = Int::new();
    let mut s1 = Int::new();
    let mut factor = Int::new();
    let _ = int_set_from_integer(&mut f0, 0i32, false);
    let _ = int_set_from_integer(&mut f1, 1i32, false);
    random_signed(&mut rng, &mut factor, 100);
    let _ = abs_assign(&mut factor);
    let _ = add_digit_assign(&mut factor, 1);
    let checked: [isize; 11] = [2, 3, 50, 91, 92, 93, 180, 500, 1000, 2000, 4000];
    let mut k = 0usize;
    let mut n = 1isize;
    while n <= 4000 {
        let _ = add_assign(&mut f0, &f1);
        swap(&mut f0, &mut f1);
        if k < checked.len() && n == checked[k] {
            k += 1;
            assert!(check_gcd(&f1, &f0));
            let _ = int_mul(&mut s0, &f0, &factor);
            let _ = int_mul(&mut s1, &f1, &factor);
            assert!(check_gcd(&s1, &s0));
        }
        n += 1;
    }
    return;
}

#[test]
fn test_gcd_shapes() {
    let mut rng = Test_Rng { state: 0xaaaa };
    let mut a = Int::new();
    let mut b = Int::new();
    let mut c = Int::new();
    let shifts: [isize; 6] = [0, 1, 62, 63, 64, 130];
    let mut i = 0usize;
    while i < shifts.len() {
        let mut j = 0usize;
        while j < shifts.len() {
            random_signed(&mut rng, &mut a, 200);
            random_signed(&mut rng, &mut b, 150);
            let _ = shl_assign(&mut a, shifts[i]);
            let _ = shl_assign(&mut b, shifts[j]);
            assert!(check_gcd(&a, &b));
            j += 1;
        }
        i += 1;
    }
    let bit_counts: [isize; 11] = [1, 2, 62, 63, 64, 126, 189, 252, 300, 504, 1000];
    let mut ni = 0usize;
    while ni < bit_counts.len() {
        let mut mi = 0usize;
        while mi < bit_counts.len() {
            let _ = int_set_from_integer(&mut a, 1i32, false);
            let _ = shl_assign(&mut a, bit_counts[ni]);
            let _ = sub_digit_assign(&mut a, 1);
            let _ = int_set_from_integer(&mut b, 1i32, false);
            let _ = shl_assign(&mut b, bit_counts[mi]);
            let _ = sub_digit_assign(&mut b, 1);
            assert!(check_gcd(&a, &b));
            mi += 1;
        }
        ni += 1;
    }
    let sizes: [isize; 5] = [1, 63, 64, 200, 1000];
    let mut si = 0usize;
    while si < sizes.len() {
        random_signed(&mut rng, &mut a, sizes[si]);
        assert!(check_gcd(&a, &a));
        let _ = int_neg(&mut b, &a);
        assert!(check_gcd(&a, &b));
        random_signed(&mut rng, &mut c, 100);
        let _ = int_mul(&mut b, &a, &c);
        assert!(check_gcd(&a, &b));
        assert!(check_gcd(&b, &a));
        let mut one = Int::new();
        let _ = int_set_from_integer(&mut one, 1i32, false);
        let _ = int_add(&mut b, &a, &one);
        assert!(check_gcd(&a, &b));
        let _ = int_set_from_integer(&mut b, 0i32, false);
        assert!(check_gcd(&a, &b));
        assert!(check_gcd(&b, &a));
        assert!(check_gcd(&b, &b));
        si += 1;
    }
    return;
}
