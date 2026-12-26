use crate::big_test_util::*;
use crate::combinatorics::*;
use crate::common::*;
use crate::int::*;
use crate::logical::*;
use crate::prime::*;
use crate::private::*;
use crate::radix::*;
use crate::rat::*;

fn fix_set(a: &mut Int, value: &str) {
    assert_eq!(int_atoi(a, value, 10, None), Error::None);
    return;
}

fn fix_expect(got: &Int, expected: &str) {
    assert!(
        valid_int(got),
        "expected {}, got an invalid Int (used={} len={} sign={:?})",
        expected,
        got.used,
        got.digit.len(),
        got.sign
    );
    assert_eq!(to_dec(got), expected);
    return;
}

fn fix_expect_hex(got: &Int, expected: &str) {
    assert_eq!(to_hex(got), expected);
    return;
}

fn fix_ones(a: &mut Int, limbs: isize) {
    assert_eq!(power_of_two(a, limbs * _DIGIT_BITS as isize), Error::None);
    assert_eq!(
        sub_assign(a, &{
            let mut one = Int::new();
            let _ = int_set_from_integer(&mut one, 1i32, false);
            one
        }),
        Error::None
    );
    return;
}

#[test]
fn test_fix_add_digit_negative() {
    let mut a = Int::new();
    let mut x = Int::new();
    let cases: [(&str, DIGIT, &str); 5] = [
        ("-10", 3, "-7"),
        ("-3", 3, "0"),
        ("-2", 3, "1"),
        ("-9223372036854775808", 5, "-9223372036854775803"),
        (
            "-1361129467683753853853498429727072845824",
            1,
            "-1361129467683753853853498429727072845823",
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        assert_eq!(int_add_digit(&mut x, &a, cases[i].1), Error::None);
        fix_expect(&x, cases[i].2);
        fix_expect(&a, cases[i].0);
        let acopy = a.clone();
        assert_eq!(int_add_digit(&mut a, &acopy, cases[i].1), Error::None);
        fix_expect(&a, cases[i].2);
        i += 1;
    }
    fix_set(&mut a, "-1");
    assert_eq!(internal_incr(&mut a), Error::None);
    fix_expect(&a, "0");
    fix_set(&mut a, "-9223372036854775808");
    assert_eq!(internal_incr(&mut a), Error::None);
    fix_expect(&a, "-9223372036854775807");
    return;
}

#[test]
fn test_fix_sub_digit_negative() {
    let mut a = Int::new();
    let mut x = Int::new();
    fix_set(&mut a, "-10");
    assert_eq!(int_sub_digit(&mut x, &a, 3), Error::None);
    fix_expect(&x, "-13");
    fix_expect(&a, "-10");
    let acopy = a.clone();
    assert_eq!(int_sub_digit(&mut a, &acopy, 3), Error::None);
    fix_expect(&a, "-13");
    fix_set(&mut a, "-1");
    assert_eq!(internal_decr(&mut a), Error::None);
    fix_expect(&a, "-2");
    return;
}

#[test]
fn test_fix_digit_above_mask() {
    let mut a = Int::new();
    let mut x = Int::new();
    fix_set(&mut a, "0");
    assert_eq!(int_add_digit(&mut x, &a, u64::MAX), Error::None);
    fix_expect(&x, "18446744073709551615");

    fix_set(&mut a, "5");
    let acopy = a.clone();
    assert_eq!(int_add_digit(&mut a, &acopy, u64::MAX - 2), Error::None);
    fix_expect(&a, "18446744073709551618");

    fix_set(&mut a, "-1");
    assert_eq!(int_add_digit(&mut x, &a, u64::MAX), Error::None);
    fix_expect(&x, "18446744073709551614");

    fix_set(&mut a, "9223372036854775808");
    assert_eq!(int_sub_digit(&mut x, &a, u64::MAX), Error::None);
    fix_expect(&x, "-9223372036854775807");

    fix_set(&mut a, "1361129467683753853853498429727072845824");
    assert_eq!(int_sub_digit(&mut x, &a, u64::MAX), Error::None);
    fix_expect(&x, "1361129467683753853835051685653363294209");

    fix_set(&mut a, "-5");
    assert_eq!(int_sub_digit(&mut x, &a, u64::MAX), Error::None);
    fix_expect(&x, "-18446744073709551620");

    fix_set(&mut a, "9223372036854775807");
    assert_eq!(int_mul_digit(&mut x, &a, u64::MAX), Error::None);
    fix_expect(&x, "170141183460469231704017187605319778305");

    fix_set(&mut a, "-3");
    let acopy = a.clone();
    assert_eq!(int_mul_digit(&mut a, &acopy, 1u64 << 63), Error::None);
    fix_expect(&a, "-27670116110564327424");

    fix_set(&mut a, "18446744073709551615");
    assert_eq!(int_compare_digit(&a, u64::MAX), (0, Error::None));
    fix_set(&mut a, "18446744073709551616");
    assert_eq!(int_compare_digit(&a, u64::MAX), (1, Error::None));
    fix_set(&mut a, "9223372036854775808");
    assert_eq!(int_compare_digit(&a, 1u64 << 63), (0, Error::None));
    return;
}

#[test]
fn test_fix_shr1_grows_dest() {
    let mut a = Int::new();
    let mut x = Int::new();
    let mut e = Int::new();
    assert_eq!(power_of_two(&mut a, 63 * 40 - 1), Error::None);
    assert_eq!(power_of_two(&mut e, 63 * 40 - 2), Error::None);
    assert_eq!(grow(&mut x, 4, false), Error::None);
    assert_eq!(internal_int_shr1(&mut x, &a), Error::None);
    assert!(x.used <= x.digit.len());
    assert!(int_equals(&x, &e).0);

    assert_eq!(set_u64(&mut x, 1), Error::None);
    assert_eq!(int_halve(&mut x, &a), Error::None);
    assert!(int_equals(&x, &e).0);
    return;
}

#[test]
fn test_fix_mod_aliasing() {
    let mut a = Int::new();
    let mut b = Int::new();
    fix_set(&mut a, "-7");
    fix_set(&mut b, "3");
    let bcopy = b.clone();
    assert_eq!(int_mod(&mut b, &a, &bcopy), Error::None);
    fix_expect(&b, "2");

    fix_set(&mut a, "7");
    fix_set(&mut b, "-117224624314804210796494043584166625280");
    let bcopy = b.clone();
    assert_eq!(int_mod(&mut b, &a, &bcopy), Error::None);
    fix_expect(&b, "-117224624314804210796494043584166625273");
    return;
}

#[test]
fn test_fix_internal_mod_digit_floored() {
    let mut a = Int::new();
    let cases: [(&str, DIGIT, DIGIT); 7] = [
        ("-7", 3, 2),
        ("-6", 3, 0),
        ("7", 3, 1),
        ("0", 3, 0),
        ("-1180591620717411303424", 1000003, 556101),
        ("1180591620717411303424", 1000003, 443902),
        ("-1", u64::MAX, u64::MAX - 1),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        let r = internal_int_mod_digit(&a, cases[i].1);
        assert_eq!(r.1, Error::None);
        assert_eq!(
            r.0, cases[i].2,
            "internal_int_mod_digit({}, {})",
            cases[i].0, cases[i].1
        );
        fix_expect(&a, cases[i].0);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_modular_aliasing() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut m = Int::new();
    fix_set(&mut a, "4");
    fix_set(&mut b, "5");

    fix_set(&mut m, "7");
    let mcopy = m.clone();
    assert_eq!(int_addmod(&mut m, &a, &b, &mcopy), Error::None);
    fix_expect(&m, "2");

    fix_set(&mut m, "7");
    let mcopy = m.clone();
    assert_eq!(int_submod(&mut m, &a, &b, &mcopy), Error::None);
    fix_expect(&m, "6");

    fix_set(&mut m, "7");
    let mcopy = m.clone();
    assert_eq!(int_mulmod(&mut m, &a, &b, &mcopy), Error::None);
    fix_expect(&m, "6");

    fix_set(&mut m, "7");
    let mcopy = m.clone();
    assert_eq!(int_sqrmod(&mut m, &a, &mcopy), Error::None);
    fix_expect(&m, "2");

    fix_set(&mut a, "-3");
    fix_set(&mut b, "3");
    fix_set(&mut m, "85070591730234615865843651857942052863");
    let mcopy = m.clone();
    assert_eq!(int_addmod(&mut m, &a, &b, &mcopy), Error::None);
    fix_expect(&m, "0");
    return;
}

#[test]
fn test_fix_internal_is_power_of_two() {
    let mut a = Int::new();
    let cases: [(&str, bool); 7] = [
        ("0", false),
        ("1", true),
        ("9223372036854775808", true),
        ("85070591730234615865843651857942052864", true),
        ("85070591730234615875067023894796828672", false),
        ("1361129467683753853890391917874491949056", false),
        (
            "1606938044258990275541962092341162602522202993782792835301376",
            true,
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        assert_eq!(
            internal_is_power_of_two(&a),
            cases[i].1,
            "internal_is_power_of_two({})",
            cases[i].0
        );
        i += 1;
    }
    return;
}

#[test]
fn test_fix_digit_log() {
    assert_eq!(digit_log(0, 2).1, Error::Math_Domain_Error);
    assert_eq!(digit_log(5, 1).1, Error::Invalid_Argument);
    assert_eq!(digit_log(5, 0).1, Error::Invalid_Argument);
    assert_eq!(digit_log(1, 2), (0, Error::None));
    assert_eq!(digit_log(1u64 << 62, 2), (62, Error::None));
    assert_eq!(digit_log(u64::MAX, 3), (40, Error::None));
    return;
}

#[test]
fn test_fix_root_n() {
    let mut a = Int::new();
    let mut b = Int::new();
    let cases: [(&str, isize, &str); 21] = [
        ("27", 3, "3"),
        ("26", 3, "2"),
        ("28", 3, "3"),
        ("8", 3, "2"),
        ("125", 3, "5"),
        ("1024", 10, "2"),
        ("1000000", 3, "100"),
        ("0", 3, "0"),
        ("0", 4, "0"),
        ("1", 5, "1"),
        ("-1", 3, "-1"),
        ("-2", 3, "-1"),
        ("-27", 3, "-3"),
        ("-28", 3, "-3"),
        ("-30", 3, "-3"),
        ("-7", 1, "-7"),
        ("7", 1, "7"),
        ("2293498615990071631522058267935216351033252875934138343916536740976195317476058326482478869677696133629849", 5, "1180591620717411315769"),
        ("2293498615990071631522058267935216351033252875934138343916536740976195317476058326482478869677696133629848", 5, "1180591620717411315768"),
        ("6858417554272229231010592851597488237964919310333792092163740655365213223470332901755600663705508097042650915682315826416015625", 31, "12345"),
        ("6858417554272229231010592851597488237964919310333792092163740655365213223470332901755600663705508097042650915682315826416015624", 31, "12344"),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        assert_eq!(int_root_n(&mut b, &a, cases[i].1), Error::None);
        fix_expect(&b, cases[i].2);
        i += 1;
    }
    assert_eq!(power_of_two(&mut a, 1000), Error::None);
    assert_eq!(int_root_n(&mut b, &a, 600), Error::None);
    fix_expect(&b, "3");

    assert_eq!(set_i64(&mut a, -28), Error::None);
    let acopy = a.clone();
    assert_eq!(int_root_n(&mut a, &acopy, 3), Error::None);
    fix_expect(&a, "-3");

    assert_eq!(set_i64(&mut a, 5), Error::None);
    assert_eq!(int_root_n(&mut b, &a, 0), Error::Invalid_Argument);
    assert_eq!(int_root_n(&mut b, &a, -1), Error::Invalid_Argument);
    assert_eq!(set_i64(&mut a, -16), Error::None);
    assert_eq!(int_root_n(&mut b, &a, 4), Error::Invalid_Argument);
    return;
}

#[test]
fn test_fix_pow_negative_exponent() {
    let mut x = Int::new();
    let cases: [(isize, isize, &str); 7] = [
        (1, -1, "1"),
        (1, -4, "1"),
        (-1, -1, "-1"),
        (-1, -3, "-1"),
        (-1, -2, "1"),
        (2, -1, "0"),
        (-7, -1, "0"),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        assert_eq!(int_pow_int(&mut x, cases[i].0, cases[i].1), Error::None);
        fix_expect(&x, cases[i].2);
        i += 1;
    }
    assert_eq!(int_pow_int(&mut x, 0, -1), Error::Math_Domain_Error);
    return;
}

#[test]
fn test_fix_pow_error_path_no_leak() {
    let mut base = Int::new();
    let mut dest = Int::new();
    let _ = set_i64(&mut base, 3);
    let _ = set_i64(&mut dest, 7);
    dest.flags = Flags::IMMUTABLE;
    assert_eq!(
        internal_int_pow(&mut dest, &base, 5),
        Error::Assignment_To_Immutable
    );
    dest.flags = Flags::EMPTY;
    return;
}

#[test]
fn test_fix_is_square_zero() {
    let mut a = Int::new();
    let _ = set_i64(&mut a, 0);
    let r = int_is_square(&a);
    assert_eq!(r.1, Error::None);
    assert!(r.0);
    return;
}

#[test]
fn test_fix_shr_signed() {
    let mut a = Int::new();
    let mut b = Int::new();
    let _ = set_i64(&mut a, -8);
    assert_eq!(int_shr_signed(&mut b, &a, 1), Error::None);
    fix_expect(&b, "-4");
    fix_expect(&a, "-8");
    let _ = set_i64(&mut a, -5);
    assert_eq!(int_shr_signed(&mut b, &a, 1), Error::None);
    fix_expect(&b, "-3");
    fix_expect(&a, "-5");
    let _ = set_i64(&mut a, -1);
    assert_eq!(int_shr_signed(&mut b, &a, 100), Error::None);
    fix_expect(&b, "-1");
    let _ = set_i64(&mut a, -1);
    let acopy = a.clone();
    assert_eq!(int_shr_signed(&mut a, &acopy, 0), Error::None);
    fix_expect(&a, "-1");
    fix_set(&mut a, "-9223372036854775809");
    assert_eq!(int_shr_signed(&mut b, &a, 63), Error::None);
    fix_expect(&b, "-2");
    fix_set(&mut a, "-9223372036854775808");
    let acopy = a.clone();
    assert_eq!(int_shr_signed(&mut a, &acopy, 1), Error::None);
    fix_expect(&a, "-4611686018427387904");
    return;
}

#[test]
fn test_fix_complement() {
    let mut a = Int::new();
    let mut b = Int::new();
    let cases: [(&str, &str); 6] = [
        ("5", "-6"),
        ("-6", "5"),
        ("0", "-1"),
        ("-1", "0"),
        ("9223372036854775807", "-9223372036854775808"),
        ("-9223372036854775809", "9223372036854775808"),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        assert_eq!(int_bit_complement(&mut b, &a), Error::None);
        fix_expect(&b, cases[i].1);
        fix_expect(&a, cases[i].0);
        let acopy = a.clone();
        assert_eq!(int_bit_complement(&mut a, &acopy), Error::None);
        fix_expect(&a, cases[i].1);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_get_signed_range() {
    let mut a = Int::new();
    fix_set(&mut a, "-9223372036854775809");
    assert_eq!(get_i64(&a), (i64::MIN, Error::Integer_Underflow));
    fix_set(&mut a, "-18446744073709551615");
    assert_eq!(get_i64(&a), (i64::MIN, Error::Integer_Underflow));
    fix_set(&mut a, "-9223372036854775808");
    assert_eq!(get_i64(&a), (i64::MIN, Error::None));

    fix_set(&mut a, "-4294967295");
    assert_eq!(get_i32(&a), (i32::MIN, Error::Integer_Underflow));
    fix_set(&mut a, "-2147483649");
    assert_eq!(get_i32(&a), (i32::MIN, Error::Integer_Underflow));
    fix_set(&mut a, "-2147483648");
    assert_eq!(get_i32(&a), (i32::MIN, Error::None));

    fix_set(&mut a, "-340282366920938463463374607431768211455");
    assert_eq!(get_i128(&a), (i128::MIN, Error::Integer_Underflow));
    fix_set(&mut a, "-170141183460469231731687303715884105729");
    assert_eq!(get_i128(&a), (i128::MIN, Error::Integer_Underflow));
    fix_set(&mut a, "-170141183460469231731687303715884105728");
    assert_eq!(get_i128(&a), (i128::MIN, Error::None));

    let _ = set_i64(&mut a, -255);
    assert_eq!(get_i8(&a), (i8::MIN, Error::Integer_Underflow));
    let _ = set_i64(&mut a, -129);
    assert_eq!(get_i8(&a), (i8::MIN, Error::Integer_Underflow));
    let _ = set_i64(&mut a, -128);
    assert_eq!(get_i8(&a), (i8::MIN, Error::None));
    return;
}

#[test]
fn test_fix_get_low_u64() {
    let mut a = Int::new();
    fix_set(&mut a, "9223372036854775813");
    assert_eq!(internal_get_low_u64(&a), 9223372036854775813u64);
    fix_set(&mut a, "340282366920938463463374607431768211455");
    assert_eq!(internal_get_low_u64(&a), u64::MAX);
    return;
}

#[test]
fn test_fix_get_float() {
    let mut a = Int::new();
    assert_eq!(power_of_two(&mut a, 1200), Error::None);
    let r = int_get_float(&a);
    assert_eq!(r.1, Error::None);
    assert_eq!(r.0, f64::INFINITY);
    let acopy = a.clone();
    assert_eq!(int_neg(&mut a, &acopy), Error::None);
    assert_eq!(int_get_float(&a).0, f64::NEG_INFINITY);
    assert_eq!(power_of_two(&mut a, 1100), Error::None);
    assert_eq!(int_get_float(&a).0, f64::INFINITY);
    assert_eq!(power_of_two(&mut a, 1023), Error::None);
    assert_eq!(int_get_float(&a).0, 2.0f64.powi(1023));
    assert_eq!(power_of_two(&mut a, 1000), Error::None);
    assert_eq!(int_get_float(&a).0, 2.0f64.powi(1000));
    fix_set(&mut a, "13835058055282164737");
    assert_eq!(int_get_float(&a).0, 13835058055282165760.0);
    assert_eq!(power_of_two(&mut a, 1024), Error::None);
    let acopy = a.clone();
    assert_eq!(
        sub_assign(&mut a, &{
            let mut one = Int::new();
            let _ = int_set_from_integer(&mut one, 1i32, false);
            one
        }),
        Error::None
    );
    let _ = acopy;
    assert_eq!(int_get_float(&a).0, f64::INFINITY);
    fix_set(&mut a, "179769313486231580793728971405303415079934132710037826936173778980444968292764750946649017977587207096330286416692887910946555547851940402630657488671505820681908902000708383676273854845817711531764475730270069855571366959622842914819860834936475292719074168444365510704342711559699508093042880177904174497792");
    assert_eq!(int_get_float(&a).0, f64::INFINITY);
    fix_set(&mut a, "179769313486231580793728971405303415079934132710037826936173778980444968292764750946649017977587207096330286416692887910946555547851940402630657488671505820681908902000708383676273854845817711531764475730270069855571366959622842914819860834936475292719074168444365510704342711559699508093042880177904174497791");
    assert_eq!(int_get_float(&a).0, f64::MAX);
    assert_eq!(set_u128(&mut a, u128::MAX), Error::None);
    assert_eq!(shrink(&mut a), Error::None);
    assert_eq!(int_get_float(&a).0, 2.0f64.powi(128));
    return;
}

#[test]
fn test_fix_reads_stay_below_used() {
    let mut src = Int::new();
    assert_eq!(power_of_two(&mut src, 189), Error::None);
    assert_eq!(
        sub_assign(&mut src, &{
            let mut one = Int::new();
            let _ = int_set_from_integer(&mut one, 1i32, false);
            one
        }),
        Error::None
    );
    let mut b = Int::new();
    assert_eq!(int_copy(&mut b, &src, true), Error::None);
    assert_eq!(b.used, 3);
    assert_eq!(b.digit.len(), 3);
    assert_eq!(int_get_float(&b).0, 2.0f64.powi(189));
    let r = int_bitfield_extract(&b, 184, 8);
    assert_eq!(r, (31, Error::None));
    assert_eq!(int_bitfield_extract(&b, 630, 8).1, Error::Invalid_Argument);
    let mut d = Int::new();
    assert_eq!(set_i64(&mut d, 0), Error::None);
    assert_eq!(copy_digits(&mut d, &b, 3, 2), Error::None);
    assert_eq!(d.digit[0], _MASK);
    assert_eq!(d.digit[1], 0);
    assert_eq!(d.digit[2], 0);
    return;
}

#[test]
fn test_fix_bitfield_offsets() {
    let mut a = Int::new();
    assert_eq!(set_i64(&mut a, 5), Error::None);
    assert_eq!(
        internal_int_bitfield_extract_single(&a, -1).1,
        Error::Invalid_Argument
    );
    assert_eq!(
        internal_int_bitfield_extract_bool(&a, -1).1,
        Error::Invalid_Argument
    );
    assert_eq!(
        internal_int_bitfield_set_single(&mut a, -1),
        Error::Invalid_Argument
    );
    assert_eq!(
        internal_int_bitfield_unset_single(&mut a, -2),
        Error::Invalid_Argument
    );
    assert_eq!(
        internal_int_bitfield_toggle_single(&mut a, -3),
        Error::Invalid_Argument
    );
    fix_expect(&a, "5");
    assert_eq!(
        int_bitfield_extract(&a, 63 * 1000, 8).1,
        Error::Invalid_Argument
    );
    assert_eq!(int_bitfield_extract(&a, -126, 8).1, Error::Invalid_Argument);
    assert_eq!(int_bitfield_extract(&a, -1, 1).1, Error::Invalid_Argument);

    fix_set(&mut a, "123456789012345678901234567890123456789");
    assert_eq!(int_bitfield_extract(&a, 120, 126), (92, Error::None));
    assert_eq!(
        int_bitfield_extract(&a, 40, 100),
        (112283295504626656930881443, Error::None)
    );
    assert_eq!(
        int_bitfield_extract(&a, 62, 64),
        (8323679697344396054, Error::None)
    );
    return;
}

#[test]
fn test_fix_bitfield_clamps() {
    let mut a = Int::new();
    assert_eq!(set_i64(&mut a, 1), Error::None);
    assert_eq!(internal_int_bitfield_unset_single(&mut a, 0), Error::None);
    fix_expect(&a, "0");
    assert_eq!(set_i64(&mut a, 1), Error::None);
    assert_eq!(internal_int_bitfield_toggle_single(&mut a, 0), Error::None);
    fix_expect(&a, "0");
    fix_set(&mut a, "9223372036854775808");
    assert_eq!(internal_int_bitfield_toggle_single(&mut a, 63), Error::None);
    fix_expect(&a, "0");
    return;
}

#[test]
fn test_fix_random_resets_flags() {
    let mut a = Int::new();
    assert_eq!(nan(&mut a), Error::None);
    assert_eq!(int_random(&mut a, 64), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    assert_eq!(inf(&mut a), Error::None);
    assert_eq!(int_random(&mut a, 200), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    return;
}

#[test]
fn test_fix_power_of_two_resets_state() {
    let mut a = Int::new();
    assert_eq!(set_i64(&mut a, -7), Error::None);
    assert_eq!(power_of_two(&mut a, 5), Error::None);
    fix_expect(&a, "32");
    assert_eq!(set_i64(&mut a, -7), Error::None);
    assert_eq!(power_of_two(&mut a, 126), Error::None);
    fix_expect(&a, "85070591730234615865843651857942052864");
    assert_eq!(inf(&mut a), Error::None);
    assert_eq!(power_of_two(&mut a, 200), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(
        &a,
        "1606938044258990275541962092341162602522202993782792835301376",
    );
    return;
}

#[test]
fn test_fix_internal_minus_inf() {
    let mut a = Int::new();
    assert_eq!(internal_minus_inf(&mut a), Error::None);
    assert_eq!(a.sign, Sign::Negative);
    assert_eq!(a.flags, Flags::INF);
    return;
}

#[test]
fn test_fix_swap_flags() {
    let mut a = Int::new();
    let mut b = Int::new();
    let _ = set_i64(&mut a, 5);
    let _ = nan(&mut b);
    swap(&mut a, &mut b);
    assert_eq!(a.flags, Flags::NAN);
    assert_eq!(b.flags, Flags::EMPTY);
    fix_expect(&b, "5");
    return;
}

#[test]
fn test_fix_shrink() {
    let mut a = Int::new();
    assert_eq!(power_of_two(&mut a, 700), Error::None);
    assert_eq!(set_u128(&mut a, u128::MAX), Error::None);
    assert_eq!(shrink(&mut a), Error::None);
    assert_eq!(a.digit.capacity(), a.used);
    fix_expect(&a, "340282366920938463463374607431768211455");
    return;
}

#[test]
fn test_fix_grow_limit() {
    let mut a = Int::new();
    assert_eq!(
        grow(&mut a, (_MAX_DIGIT_COUNT + 1) as isize, false),
        Error::Integer_Overflow
    );
    assert_eq!(grow(&mut a, isize::MAX, false), Error::Integer_Overflow);
    return;
}

#[test]
fn test_fix_copy_digits_bounds() {
    let mut a = Int::new();
    let mut b = Int::new();
    assert_eq!(set_u128(&mut a, u128::MAX), Error::None);
    assert_eq!(shrink(&mut a), Error::None);
    assert_eq!(zero(&mut b), Error::None);
    assert_eq!(copy_digits(&mut b, &a, 3, 2), Error::None);
    assert_eq!(b.digit[0], a.digit[2]);
    assert_eq!(b.digit[1], 0);
    assert_eq!(b.digit[2], 0);
    assert_eq!(copy_digits(&mut b, &a, 1, -1), Error::Invalid_Argument);
    assert_eq!(copy_digits(&mut b, &a, 1, 4), Error::Invalid_Argument);
    return;
}

#[test]
fn test_fix_mul_high_small_digits() {
    let mut a = Int::new();
    let mut c = Int::new();
    fix_ones(&mut a, 5);
    assert_eq!(_private_int_mul_high(&mut c, &a, &a, 1), Error::None);
    fix_expect_hex(&c, "3FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFC0000000000000010000000000000000");
    return;
}

#[test]
fn test_fix_comba_result_is_non_negative() {
    let mut a = Int::new();
    let mut b = Int::new();
    let _ = set_i64(&mut a, -3);
    let _ = set_i64(&mut b, 5);
    let acopy = a.clone();
    assert_eq!(_private_int_mul(&mut a, &acopy, &b, 4), Error::None);
    fix_expect(&a, "15");
    let _ = set_i64(&mut a, -3);
    let acopy = a.clone();
    assert_eq!(_private_int_sqr_comba(&mut a, &acopy), Error::None);
    fix_expect(&a, "9");
    let _ = set_i64(&mut a, -3);
    let acopy = a.clone();
    assert_eq!(_private_int_mul_high(&mut a, &acopy, &b, 0), Error::None);
    fix_expect(&a, "15");
    return;
}

#[test]
fn test_fix_private_division_numerator_smaller() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut q = Int::new();
    let mut r = Int::new();
    let _ = set_i64(&mut a, -5);
    let _ = set_i64(&mut b, 7);
    assert_eq!(_private_int_div_school(&mut q, &mut r, &a, &b), Error::None);
    fix_expect(&q, "0");
    fix_expect(&r, "-5");
    assert_eq!(power_of_two(&mut a, 130), Error::None);
    let acopy = a.clone();
    assert_eq!(add_digit_assign(&mut a, 5), Error::None);
    let _ = acopy;
    assert_eq!(neg_assign(&mut a), Error::None);
    assert_eq!(power_of_two(&mut b, 130), Error::None);
    assert_eq!(add_digit_assign(&mut b, 7), Error::None);
    assert_eq!(
        _private_int_div_recursive(&mut q, &mut r, &a, &b),
        Error::None
    );
    fix_expect(&q, "0");
    fix_expect(&r, "-1361129467683753853853498429727072845829");
    let _ = set_i64(&mut a, 5);
    assert_eq!(
        _private_int_div_recursive(&mut q, &mut r, &a, &b),
        Error::None
    );
    fix_expect(&q, "0");
    fix_expect(&r, "5");
    return;
}

#[test]
fn test_fix_invmod_negative() {
    let mut a = Int::new();
    let mut m = Int::new();
    let mut r = Int::new();
    let cases: [(&str, &str, &str); 8] = [
        ("-1", "3", "2"),
        ("-2", "3", "1"),
        ("-3", "7", "2"),
        ("-3", "8", "5"),
        ("-2", "1073741821", "536870910"),
        (
            "-50400527088052790036",
            "1706537743302510733",
            "602917333812113116",
        ),
        (
            "-10",
            "170141183460469231731687303715884105727",
            "51042355038140769519506191114765231718",
        ),
        ("3", "7", "5"),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        fix_set(&mut m, cases[i].1);
        assert_eq!(internal_int_inverse_modulo(&mut r, &a, &m), Error::None);
        fix_expect(&r, cases[i].2);
        i += 1;
    }
    let gm: [(isize, isize, isize, isize); 3] = [(-3, -1, 7, 2), (-2, -1, 5, 2), (-7, -3, 97, 69)];
    let mut gi = 0usize;
    while gi < gm.len() {
        let mut g = Int::new();
        let mut x = Int::new();
        let mut p = Int::new();
        let _ = int_set_from_integer(&mut g, gm[gi].0, false);
        let _ = int_set_from_integer(&mut x, gm[gi].1, false);
        let _ = int_set_from_integer(&mut p, gm[gi].2, false);
        assert_eq!(internal_int_power_modulo(&mut r, &g, &x, &p), Error::None);
        assert_eq!(to_dec(&r), gm[gi].3.to_string());
        gi += 1;
    }
    return;
}

#[test]
fn test_fix_powmod_2k_modulus_with_zero_low_digit() {
    let mut g = Int::new();
    let mut x = Int::new();
    let mut p = Int::new();
    let mut r = Int::new();
    let cases: [(&str, &str, &str, &str); 2] = [
        ("2", "46", "18000000000000000", "10000000000000000"),
        (
            "123456789ABCDEF0123456789",
            "10001",
            "1FFFFFFFFFFFFFFF8000000000000000",
            "4BDF16062556D4D32256B2357ED6789",
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let _ = int_atoi(&mut g, cases[i].0, 16, None);
        let _ = int_atoi(&mut x, cases[i].1, 16, None);
        let _ = int_atoi(&mut p, cases[i].2, 16, None);
        assert!(!_private_int_reduce_is_2k(&p).0);
        assert_eq!(internal_int_power_modulo(&mut r, &g, &x, &p), Error::None);
        fix_expect_hex(&r, cases[i].3);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_powmod_aliasing() {
    let cases: [(&str, &str); 5] = [
        ("8FC686F9FD800FF", "8F688E472CB1AFC"),
        ("10000000000000001", "9B016010E3B29A07"),
        (
            "95506A7A4B402C9E740B6578A96AB462BFD9A7F2C5882369CFCDD00F7A3D667",
            "4053233023EB85D46542AEC472FF5B3A696B3D1A7A853F4A8D9FA028ECAE348",
        ),
        ("1FFFFFFFFFFFFFFFFFFFFFFD", "13E79A13BADC724D57973CBB"),
        (
            "B01B03F9BC6ACEC627A855ADB434B24",
            "AF3C05700C011C289BD1B705F387F07",
        ),
    ];
    let mut g = Int::new();
    let mut x = Int::new();
    let mut p = Int::new();
    let mut r = Int::new();
    let mut i = 0usize;
    while i < cases.len() {
        let _ = int_atoi(&mut g, "1234567890ABCDEF1234567", 16, None);
        let _ = int_atoi(&mut x, "10001", 16, None);
        let _ = int_atoi(&mut p, cases[i].0, 16, None);
        assert_eq!(internal_int_power_modulo(&mut r, &g, &x, &p), Error::None);
        fix_expect_hex(&r, cases[i].1);
        let _ = int_copy(&mut r, &g, false);
        let rcopy = r.clone();
        assert_eq!(
            internal_int_power_modulo(&mut r, &rcopy, &x, &p),
            Error::None
        );
        fix_expect_hex(&r, cases[i].1);
        let _ = int_copy(&mut r, &x, false);
        let rcopy2 = r.clone();
        assert_eq!(
            internal_int_power_modulo(&mut r, &g, &rcopy2, &p),
            Error::None
        );
        fix_expect_hex(&r, cases[i].1);
        let _ = int_copy(&mut r, &p, false);
        let rcopy3 = r.clone();
        assert_eq!(
            internal_int_power_modulo(&mut r, &g, &x, &rcopy3),
            Error::None
        );
        fix_expect_hex(&r, cases[i].1);
        i += 1;
    }
    let _ = set_i64(&mut g, 3);
    let _ = set_i64(&mut x, 5);
    let _ = set_i64(&mut p, 97);
    let xcopy = x.clone();
    assert_eq!(
        internal_int_power_modulo(&mut x, &g, &xcopy, &p),
        Error::None
    );
    fix_expect(&x, "49");
    let _ = set_i64(&mut x, 5);
    let pcopy = p.clone();
    assert_eq!(
        internal_int_power_modulo(&mut p, &g, &x, &pcopy),
        Error::None
    );
    fix_expect(&p, "49");
    fix_set(&mut p, "18446744073709551557");
    let gcopy = g.clone();
    assert_eq!(
        internal_int_power_modulo(&mut g, &gcopy, &x, &p),
        Error::None
    );
    fix_expect(&g, "243");
    return;
}

#[test]
fn test_fix_powmod_diminished_radix_moduli() {
    let mut g = Int::new();
    let mut x = Int::new();
    let mut p = Int::new();
    let mut r = Int::new();
    let _ = set_i64(&mut g, 3);
    assert_eq!(power_of_two(&mut x, 100), Error::None);
    assert_eq!(add_digit_assign(&mut x, 1), Error::None);
    assert_eq!(power_of_two(&mut p, 126), Error::None);
    assert_eq!(sub_digit_assign(&mut p, 5), Error::None);
    assert_eq!(internal_int_power_modulo(&mut r, &g, &x, &p), Error::None);
    fix_expect(&r, "76175742892888567509066520953182919715");
    let _ = int_atoi(&mut g, "1234567890ABCDEF1234567", 16, None);
    let _ = int_atoi(&mut x, "10001", 16, None);
    assert_eq!(power_of_two(&mut p, 189), Error::None);
    assert_eq!(sub_digit_assign(&mut p, 1257), Error::None);
    assert_eq!(internal_int_power_modulo(&mut r, &g, &x, &p), Error::None);
    fix_expect(
        &r,
        "458875556025950998708974390212727194273531641410459905588",
    );
    return;
}

#[test]
fn test_fix_private_copy_digits_bounds() {
    let mut src = Int::new();
    let mut dest = Int::new();
    assert_eq!(internal_grow(&mut src, 4, true), Error::None);
    let mut i = 0usize;
    while i < 4 {
        src.digit[i] = (i + 1) as DIGIT;
        i += 1;
    }
    src.used = 4;
    assert_eq!(internal_grow(&mut dest, 8, true), Error::None);
    assert_eq!(_private_copy_digits(&mut dest, &src, 4, 2), Error::None);
    assert_eq!(dest.digit[0], 3);
    assert_eq!(dest.digit[1], 4);
    assert_eq!(dest.digit[2], 0);
    assert_eq!(dest.digit[3], 0);
    assert_eq!(
        _private_copy_digits(&mut dest, &src, 1, -1),
        Error::Invalid_Argument
    );
    assert_eq!(
        _private_copy_digits(&mut dest, &src, -1, 0),
        Error::Invalid_Argument
    );
    return;
}

#[test]
fn test_fix_powmod_modulus_one() {
    let mut g = Int::new();
    let mut x = Int::new();
    let mut p = Int::new();
    let mut r = Int::new();
    let cases: [(isize, isize); 6] = [(10, 0), (0, 0), (3, 5), (-5, 0), (-5, -1), (7, -3)];
    let _ = set_i64(&mut p, 1);
    let mut i = 0usize;
    while i < cases.len() {
        let _ = int_set_from_integer(&mut g, cases[i].0, false);
        let _ = int_set_from_integer(&mut x, cases[i].1, false);
        let _ = set_i64(&mut r, 42);
        assert_eq!(internal_int_power_modulo(&mut r, &g, &x, &p), Error::None);
        fix_expect(&r, "0");
        i += 1;
    }
    return;
}

#[test]
fn test_fix_miller_rabin_base_at_most_one() {
    let mut a = Int::new();
    let mut b = Int::new();
    let _ = set_i64(&mut a, 7);
    let bases: [isize; 4] = [1, 0, -1, -5];
    let mut i = 0usize;
    while i < bases.len() {
        let _ = int_set_from_integer(&mut b, bases[i], false);
        let r = internal_int_prime_miller_rabin(&a, &b);
        assert!(!r.0 && r.1 == Error::Invalid_Argument);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_is_prime_negative() {
    let mut a = Int::new();
    let values: [&str; 9] = [
        "-1",
        "-2",
        "-3",
        "-7",
        "-1619",
        "-1621",
        "-1000003",
        "-2305843009213693951",
        "-170141183460469231731687303715884105727",
    ];
    let mut i = 0usize;
    while i < values.len() {
        fix_set(&mut a, values[i]);
        let r = internal_int_is_prime(&a, -1, USE_MILLER_RABIN_ONLY);
        assert!(!r.0 && r.1 == Error::None, "is_prime({})", values[i]);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_is_prime_random_bases() {
    let mut a = Int::new();
    let cases: [(&str, isize, bool, bool); 8] = [
        ("1000003", 1, false, true),
        ("1000001", 1, false, false),
        ("2305843009213693951", 0, false, true),
        ("9223372036854775783", 3, true, true),
        ("18446744073709551557", 5, false, true),
        ("3825123056546413051", 20, true, false),
        ("318665857834031151167461", 20, true, false),
        ("3317044064679887385961981", 20, true, false),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        let r = internal_int_is_prime(&a, cases[i].1, cases[i].2);
        assert!(
            r.0 == cases[i].3 && r.1 == Error::None,
            "is_prime({}, {}, {})",
            cases[i].0,
            cases[i].1,
            cases[i].2
        );
        i += 1;
    }
    return;
}

#[test]
fn test_fix_strong_lucas_selfridge() {
    let mut a = Int::new();
    let cases: [(&str, bool); 9] = [
        ("3", true),
        ("7", true),
        ("19", true),
        ("1000003", true),
        ("170141183460469231731687303715884105727", true),
        ("5459", true),
        ("5777", true),
        ("187", false),
        ("10403", false),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        let r = internal_int_prime_strong_lucas_selfridge(&a);
        assert!(
            r.0 == cases[i].1 && r.1 == Error::None,
            "strong_lucas_selfridge({})",
            cases[i].0
        );
        i += 1;
    }
    return;
}

#[test]
fn test_fix_strong_lucas_selfridge_square() {
    let mut a = Int::new();
    let squares: [&str; 9] = [
        "0",
        "1",
        "4",
        "9",
        "25",
        "2627641",
        "1000072001494007128009801",
        "5316911983139663487003542222693990401",
        "28948022309329048855892746252171976962977213799489202546401021394546514198529",
    ];
    let mut i = 0usize;
    while i < squares.len() {
        fix_set(&mut a, squares[i]);
        let r = internal_int_prime_strong_lucas_selfridge(&a);
        assert!(
            !r.0 && r.1 == Error::None,
            "strong_lucas_selfridge({})",
            squares[i]
        );
        i += 1;
    }
    return;
}

#[test]
fn test_fix_prime_allocator_argument() {
    let mut a = Int::new();
    let mut b = Int::new();
    let _ = set_i64(&mut a, 1000003);
    let _ = set_i64(&mut b, 2);
    assert_eq!(internal_prime_fermat(&a, &b), (true, Error::None));
    assert_eq!(
        internal_int_prime_strong_lucas_selfridge(&a),
        (true, Error::None)
    );
    return;
}

#[test]
fn test_fix_sqrtmod_prime_one_mod_four() {
    let mut n = Int::new();
    let mut p = Int::new();
    let mut r = Int::new();
    let cases: [(&str, &str, &str); 9] = [
        ("4", "5", "3"),
        ("1", "5", "1"),
        ("10", "13", "7"),
        ("2", "17", "6"),
        ("3", "1000000009", "742473516"),
        ("2", "998244353", "882049182"),
        ("6", "18446744073709551557", "14656824951921807778"),
        (
            "2",
            "340282366920938463463374607431768211297",
            "173542385485469432711201807038307517008",
        ),
        ("2", "7", "4"),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut n, cases[i].0);
        fix_set(&mut p, cases[i].1);
        let mut root = Int::new();
        let mut other = Int::new();
        fix_set(&mut root, cases[i].2);
        assert_eq!(int_sub(&mut other, &p, &root), Error::None);
        assert_eq!(zero(&mut r), Error::None);
        let err = internal_int_sqrtmod_prime(&mut r, &n, &p);
        let is_root = int_equals(&r, &root).0;
        let is_other = int_equals(&r, &other).0;
        assert!(
            err == Error::None && (is_root || is_other),
            "sqrtmod_prime({}, {}) = {:?}",
            cases[i].0,
            cases[i].1,
            err
        );
        i += 1;
    }
    let _ = set_i64(&mut n, 5);
    let _ = set_i64(&mut p, 13);
    assert_eq!(
        internal_int_sqrtmod_prime(&mut r, &n, &p),
        Error::Invalid_Argument
    );
    return;
}

#[test]
fn test_fix_next_prime_sieve() {
    let mut a = Int::new();
    let cases: [(&str, bool, &str); 7] = [
        ("1618", false, "1619"),
        ("1619", false, "1621"),
        ("1637", false, "1657"),
        ("1627", true, "1663"),
        ("2600000", false, "2600011"),
        ("36275199311", true, "36275199431"),
        (
            "1000000000000000000000000",
            false,
            "1000000000000000000000007",
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        assert_eq!(
            internal_int_prime_next_prime(&mut a, -1, cases[i].1),
            Error::None
        );
        fix_expect(&a, cases[i].2);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_random_prime_size_and_flags() {
    let mut a = Int::new();
    let mut h = Int::new();
    struct C {
        bits: isize,
        flags: Primality_Flags,
        rounds: usize,
    }
    let cases: [C; 11] = [
        C {
            bits: 2,
            flags: Primality_Flags::EMPTY,
            rounds: 64,
        },
        C {
            bits: 2,
            flags: Primality_Flags::BLUM_BLUM_SHUB,
            rounds: 64,
        },
        C {
            bits: 2,
            flags: Primality_Flags::SECOND_MSB_ON,
            rounds: 64,
        },
        C {
            bits: 3,
            flags: Primality_Flags::SECOND_MSB_ON,
            rounds: 64,
        },
        C {
            bits: 10,
            flags: Primality_Flags::SECOND_MSB_ON,
            rounds: 64,
        },
        C {
            bits: 16,
            flags: Primality_Flags::EMPTY,
            rounds: 64,
        },
        C {
            bits: 32,
            flags: Primality_Flags::EMPTY,
            rounds: 16,
        },
        C {
            bits: 63,
            flags: Primality_Flags::EMPTY,
            rounds: 16,
        },
        C {
            bits: 64,
            flags: Primality_Flags::BLUM_BLUM_SHUB,
            rounds: 16,
        },
        C {
            bits: 65,
            flags: Primality_Flags::SECOND_MSB_ON,
            rounds: 16,
        },
        C {
            bits: 64,
            flags: Primality_Flags::SAFE,
            rounds: 4,
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut rounds = c.rounds;
        if c.bits > 16 && c.bits != 64 && c.bits != 65 && c.bits != 32 {
            rounds = c.rounds / 4;
        }
        let mut rep = 0usize;
        while rep < rounds {
            assert_eq!(set_i64(&mut a, -5), Error::None);
            let trials: isize = if c.bits == 32 { 0 } else { -1 };
            assert_eq!(
                internal_random_prime(&mut a, c.bits, trials, c.flags),
                Error::None
            );
            assert_eq!(internal_count_bits(&a), c.bits as usize);
            assert!(!internal_int_is_negative(&a));
            if c.flags.contains(Primality_Flags::BLUM_BLUM_SHUB)
                || c.flags.contains(Primality_Flags::SAFE)
            {
                assert_eq!(a.digit[0] & 3, 3);
            }
            if c.flags.contains(Primality_Flags::SECOND_MSB_ON) {
                assert!(internal_int_bitfield_extract_bool(&a, c.bits - 2).0);
            }
            let r = internal_int_is_prime(&a, -1, USE_MILLER_RABIN_ONLY);
            assert!(r.0 && r.1 == Error::None);
            if c.flags.contains(Primality_Flags::SAFE) {
                let acopy = a.clone();
                let _ = int_sub(&mut h, &acopy, &{
                    let mut one = Int::new();
                    let _ = int_set_from_integer(&mut one, 1i32, false);
                    one
                });
                let hcopy = h.clone();
                let _ = int_shr(&mut h, &hcopy, 1);
                let r2 = internal_int_is_prime(&h, -1, USE_MILLER_RABIN_ONLY);
                assert!(r2.0 && r2.1 == Error::None);
            }
            rep += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn test_fix_choose_k_out_of_range() {
    let mut x = Int::new();
    assert_eq!(choose(&mut x, 5, -1), Error::None);
    fix_expect(&x, "0");
    assert_eq!(choose(&mut x, 5, isize::MIN), Error::None);
    fix_expect(&x, "0");
    assert_eq!(choose(&mut x, 5, 6), Error::None);
    fix_expect(&x, "0");
    assert_eq!(choose(&mut x, 100, 30), Error::None);
    fix_expect(&x, "29372339821610944823963760");
    return;
}

#[test]
fn test_fix_is_power_of_two() {
    let mut a = Int::new();
    let cases: [(&str, bool); 8] = [
        ("0", false),
        ("1", true),
        ("-1", false),
        ("-4", false),
        ("-9223372036854775808", false),
        ("212676479325586539664609129644855132160", false),
        ("9223372036854775808", true),
        (
            "1606938044258990275541962092341162602522202993782792835301376",
            true,
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        let r = is_power_of_two(&a);
        assert!(
            r.0 == cases[i].1 && r.1 == Error::None,
            "is_power_of_two({})",
            cases[i].0
        );
        i += 1;
    }
    assert!(!platform_int_is_power_of_two(isize::MIN));
    assert!(!platform_int_is_power_of_two(0));
    assert!(!platform_int_is_power_of_two(-2));
    assert!(platform_int_is_power_of_two(1));
    assert!(platform_int_is_power_of_two(1 << 20));
    return;
}

#[test]
fn test_fix_mod_digit_floored() {
    let mut a = Int::new();
    let cases: [(&str, DIGIT, DIGIT); 6] = [
        ("7", 3, 1),
        ("-7", 3, 2),
        ("-6", 3, 0),
        ("-1", u64::MAX, u64::MAX - 1),
        ("-18446744073709551616", 7, 5),
        (
            "-36893488147419103232",
            9223372036854775807,
            9223372036854775803,
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        let r = int_mod_digit(&a, cases[i].1);
        assert!(
            r.0 == cases[i].2 && r.1 == Error::None,
            "mod({}, {}) = {}, {:?}",
            cases[i].0,
            cases[i].1,
            r.0,
            r.1
        );
        i += 1;
    }
    let z = Int::new();
    assert_eq!(int_mod_digit(&z, 3), (0, Error::None));
    return;
}

#[test]
fn test_fix_public_immutable_dest() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut m = Int::new();
    let mut x = Int::new();
    fix_set(&mut a, "12345");
    fix_set(&mut b, "678");
    fix_set(&mut m, "1009");
    fix_set(&mut x, "1");
    x.flags = Flags::IMMUTABLE;
    const IMM: Error = Error::Assignment_To_Immutable;
    assert_eq!(int_add(&mut x, &a, &b), IMM);
    assert_eq!(int_add_digit(&mut x, &a, 5), IMM);
    assert_eq!(int_sub(&mut x, &a, &b), IMM);
    assert_eq!(int_sub_digit(&mut x, &a, 5), IMM);
    assert_eq!(int_halve(&mut x, &a), IMM);
    let xc = x.clone();
    assert_eq!(int_halve(&mut x, &xc), IMM);
    assert_eq!(int_double(&mut x, &a), IMM);
    let xc = x.clone();
    assert_eq!(int_double(&mut x, &xc), IMM);
    assert_eq!(int_mul_digit(&mut x, &a, 7), IMM);
    assert_eq!(int_mul(&mut x, &a, &b), IMM);
    assert_eq!(int_sqr(&mut x, &a), IMM);
    assert_eq!(int_divmod(Some(&mut x), None, &a, &b), IMM);
    assert_eq!(int_divmod(None, Some(&mut x), &a, &b), IMM);
    assert_eq!(int_divmod_digit(&mut x, &a, 7).1, IMM);
    assert_eq!(int_div(&mut x, &a, &b), IMM);
    assert_eq!(int_div_digit(&mut x, &a, 7), IMM);
    assert_eq!(int_mod(&mut x, &a, &b), IMM);
    assert_eq!(int_addmod(&mut x, &a, &b, &m), IMM);
    assert_eq!(int_submod(&mut x, &a, &b, &m), IMM);
    assert_eq!(int_mulmod(&mut x, &a, &b, &m), IMM);
    assert_eq!(int_sqrmod(&mut x, &a, &m), IMM);
    assert_eq!(factorial(&mut x, 5), IMM);
    assert_eq!(choose(&mut x, 5, 2), IMM);
    assert_eq!(choose(&mut x, 5, 6), IMM);
    assert_eq!(int_gcd_lcm(Some(&mut x), None, &a, &b), IMM);
    assert_eq!(int_gcd_lcm(None, Some(&mut x), &a, &b), IMM);
    assert_eq!(int_gcd(&mut x, &a, &b), IMM);
    assert_eq!(int_lcm(&mut x, &a, &b), IMM);
    assert_eq!(int_mod_bits(&mut x, &a, 3), IMM);
    assert_eq!(int_pow(&mut x, &a, 2), IMM);
    assert_eq!(int_pow_int(&mut x, 3, 2), IMM);
    assert_eq!(int_sqrt(&mut x, &a), IMM);
    assert_eq!(int_root_n(&mut x, &a, 3), IMM);
    x.flags = Flags::EMPTY;
    fix_expect(&x, "1");
    return;
}

#[test]
fn test_fix_logical_immutable_dest() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut q = Int::new();
    let mut x = Int::new();
    fix_set(&mut a, "12345");
    fix_set(&mut b, "-678");
    fix_set(&mut x, "1");
    x.flags = Flags::IMMUTABLE;
    const IMM: Error = Error::Assignment_To_Immutable;
    assert_eq!(int_bit_and(&mut x, &a, &b), IMM);
    let xc = x.clone();
    assert_eq!(int_bit_and(&mut x, &xc, &a), IMM);
    assert_eq!(int_bit_or(&mut x, &a, &b), IMM);
    let xc = x.clone();
    assert_eq!(int_bit_or(&mut x, &xc, &a), IMM);
    assert_eq!(int_bit_xor(&mut x, &a, &b), IMM);
    let xc = x.clone();
    assert_eq!(int_bit_xor(&mut x, &xc, &a), IMM);
    assert_eq!(int_bit_complement(&mut x, &a), IMM);
    let xc = x.clone();
    assert_eq!(int_bit_complement(&mut x, &xc), IMM);
    assert_eq!(int_shrmod(&mut x, None, &a, 3), IMM);
    assert_eq!(int_shrmod(&mut q, Some(&mut x), &a, 3), IMM);
    assert_eq!(int_shr(&mut x, &a, 1), IMM);
    let xc = x.clone();
    assert_eq!(int_shr(&mut x, &xc, 1), IMM);
    assert_eq!(int_shr_signed(&mut x, &b, 1), IMM);
    let xc = x.clone();
    assert_eq!(int_shr_signed(&mut x, &xc, 1), IMM);
    assert_eq!(int_shl(&mut x, &a, 1), IMM);
    let xc = x.clone();
    assert_eq!(int_shl(&mut x, &xc, 1), IMM);
    x.flags = Flags::EMPTY;
    fix_expect(&x, "1");
    return;
}

#[test]
fn test_fix_to_bytes_and_copy_digits_stay_below_used() {
    let mut src = Int::new();
    assert_eq!(power_of_two(&mut src, 189), Error::None);
    assert_eq!(sub_digit_assign(&mut src, 1), Error::None);
    let mut b = Int::new();
    assert_eq!(int_copy(&mut b, &src, true), Error::None);
    assert_eq!(b.used, 3);
    assert_eq!(b.digit.len(), 3);
    let mut buf: [u8; 24] = [0; 24];
    assert_eq!(int_to_bytes_big(&b, &mut buf, false), Error::None);
    assert_eq!(buf[0], 31);
    assert_eq!(buf[23], 255);
    assert_eq!(int_to_bytes_little(&b, &mut buf, false), Error::None);
    assert_eq!(buf[0], 255);
    assert_eq!(buf[23], 31);
    let mut e = Int::new();
    assert_eq!(copy_digits(&mut e, &src, 1, 0), Error::None);
    assert_eq!(e.digit[0], _MASK);
    return;
}

#[test]
fn test_fix_minus_inf() {
    let mut a = Int::new();
    assert_eq!(minus_inf(&mut a), Error::None);
    assert_eq!(a.sign, Sign::Negative);
    assert_eq!(a.flags, Flags::INF);
    let _ = set_i64(&mut a, 5);
    assert_eq!(minus_inf(&mut a), Error::None);
    assert_eq!(a.sign, Sign::Negative);
    assert_eq!(a.flags, Flags::INF);
    return;
}

#[test]
#[should_panic(expected = "Assignment to immutable")]
fn test_fix_swap_immutable_asserts() {
    let mut c = Int::new();
    let mut x = Int::new();
    let _ = set_i64(&mut c, 1);
    c.flags = Flags::IMMUTABLE;
    let _ = set_i64(&mut x, 6);
    swap(&mut x, &mut c);
    return;
}

#[test]
fn test_fix_to_bytes_fills_buffer() {
    let mut a = Int::new();
    struct C {
        value: &'static str,
        little: bool,
        bytes: &'static [u8],
    }
    let cases: [C; 10] = [
        C {
            value: "-1",
            little: true,
            bytes: &[255, 255],
        },
        C {
            value: "-1",
            little: false,
            bytes: &[255, 255, 255, 255],
        },
        C {
            value: "-128",
            little: true,
            bytes: &[128, 255, 255, 255],
        },
        C {
            value: "-256",
            little: true,
            bytes: &[0, 255, 255],
        },
        C {
            value: "-256",
            little: false,
            bytes: &[255, 255, 0],
        },
        C {
            value: "-257",
            little: false,
            bytes: &[255, 255, 255, 254, 255],
        },
        C {
            value: "-18446744073709551616",
            little: false,
            bytes: &[255, 255, 0, 0, 0, 0, 0, 0, 0, 0],
        },
        C {
            value: "-123456789012345678901234567890",
            little: false,
            bytes: &[
                255, 255, 255, 254, 113, 22, 240, 9, 60, 140, 31, 17, 177, 192, 245, 46,
            ],
        },
        C {
            value: "5",
            little: true,
            bytes: &[5, 0, 0, 0],
        },
        C {
            value: "5",
            little: false,
            bytes: &[0, 0, 0, 5],
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].value);
        let mut buf = vec![170u8; cases[i].bytes.len()];
        let err = if cases[i].little {
            int_to_bytes_little_python(&a, &mut buf, true)
        } else {
            int_to_bytes_big_python(&a, &mut buf, true)
        };
        assert_eq!(err, Error::None);
        assert_eq!(
            buf.as_slice(),
            cases[i].bytes,
            "to_bytes_python({}, little = {})",
            cases[i].value,
            cases[i].little
        );
        i += 1;
    }
    let _ = set_i64(&mut a, 5);
    let mut buf = [170u8; 4];
    assert_eq!(int_to_bytes_little(&a, &mut buf, false), Error::None);
    assert_eq!(buf, [5, 0, 0, 0]);
    buf = [170; 4];
    assert_eq!(int_to_bytes_big(&a, &mut buf, false), Error::None);
    assert_eq!(buf, [0, 0, 0, 5]);
    let _ = set_i64(&mut a, -5);
    buf = [170; 4];
    assert_eq!(int_to_bytes_big(&a, &mut buf, true), Error::None);
    assert_eq!(buf, [1, 0, 0, 5]);
    return;
}

#[test]
fn test_fix_from_bytes_python_signed() {
    let mut a = Int::new();
    struct C {
        bytes: &'static [u8],
        little: bool,
        value: &'static str,
    }
    let cases: [C; 12] = [
        C {
            bytes: &[128],
            little: false,
            value: "-128",
        },
        C {
            bytes: &[127],
            little: false,
            value: "127",
        },
        C {
            bytes: &[1],
            little: true,
            value: "1",
        },
        C {
            bytes: &[255],
            little: false,
            value: "-1",
        },
        C {
            bytes: &[1, 0],
            little: false,
            value: "256",
        },
        C {
            bytes: &[255, 0],
            little: false,
            value: "-256",
        },
        C {
            bytes: &[128, 0],
            little: false,
            value: "-32768",
        },
        C {
            bytes: &[128, 0, 0],
            little: false,
            value: "-8388608",
        },
        C {
            bytes: &[255, 255, 254],
            little: true,
            value: "-65537",
        },
        C {
            bytes: &[0, 0, 128],
            little: true,
            value: "-8388608",
        },
        C {
            bytes: &[
                128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
            little: false,
            value: "-3138550867693340381917894711603833208051177722232017256448",
        },
        C {
            bytes: &[
                127, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
                255, 255, 255, 255, 255, 255, 255, 255,
            ],
            little: false,
            value: "3138550867693340381917894711603833208051177722232017256447",
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let err = if cases[i].little {
            int_from_bytes_little_python(&mut a, cases[i].bytes, true)
        } else {
            int_from_bytes_big_python(&mut a, cases[i].bytes, true)
        };
        assert_eq!(err, Error::None);
        fix_expect(&a, cases[i].value);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_from_bytes_empty() {
    let mut a = Int::new();
    let mut signed_i = 0usize;
    while signed_i < 2 {
        let signed = signed_i == 1;
        let empty: &[u8] = &[];
        let _ = set_i64(&mut a, -7);
        assert_eq!(int_from_bytes_big(&mut a, empty, signed), Error::None);
        fix_expect(&a, "0");
        let _ = set_i64(&mut a, -7);
        assert_eq!(int_from_bytes_little(&mut a, empty, signed), Error::None);
        fix_expect(&a, "0");
        let _ = set_i64(&mut a, -7);
        assert_eq!(
            int_from_bytes_big_python(&mut a, empty, signed),
            Error::None
        );
        fix_expect(&a, "0");
        let _ = set_i64(&mut a, -7);
        assert_eq!(
            int_from_bytes_little_python(&mut a, empty, signed),
            Error::None
        );
        fix_expect(&a, "0");
        signed_i += 1;
    }
    return;
}

#[test]
fn test_fix_from_bytes_overflow() {
    return;
}

#[test]
fn test_fix_bytes_round_trip() {
    let mut a = Int::new();
    let mut b = Int::new();
    let sizes: [isize; 21] = [
        1, 7, 8, 9, 55, 56, 57, 62, 63, 64, 65, 118, 119, 120, 126, 127, 128, 189, 190, 500, 1000,
    ];
    let mut si = 0usize;
    while si < sizes.len() {
        let bits = sizes[si];
        let mut delta = -1isize;
        while delta <= 1 {
            let mut negi = 0usize;
            while negi < 2 {
                let negative = negi == 1;
                assert_eq!(power_of_two(&mut a, bits), Error::None);
                if delta < 0 {
                    assert_eq!(sub_digit_assign(&mut a, 1), Error::None);
                } else if delta > 0 {
                    assert_eq!(add_digit_assign(&mut a, 1), Error::None);
                }
                if negative {
                    assert_eq!(neg_assign(&mut a), Error::None);
                }
                let mut signi = 0usize;
                while signi < 2 {
                    let signed = signi == 1;
                    if negative && !signed {
                        signi += 1;
                        continue;
                    }
                    let size = int_to_bytes_size(&a, signed);
                    assert_eq!(size.1, Error::None);
                    let mut buf = vec![0u8; size.0 as usize];
                    let mut format = 0usize;
                    while format < 4 {
                        let err: Error;
                        match format {
                            0 => {
                                assert_eq!(int_to_bytes_big(&a, &mut buf, signed), Error::None);
                                err = int_from_bytes_big(&mut b, &buf, signed);
                            }
                            1 => {
                                assert_eq!(int_to_bytes_little(&a, &mut buf, signed), Error::None);
                                err = int_from_bytes_little(&mut b, &buf, signed);
                            }
                            2 => {
                                assert_eq!(
                                    int_to_bytes_big_python(&a, &mut buf, signed),
                                    Error::None
                                );
                                err = int_from_bytes_big_python(&mut b, &buf, signed);
                            }
                            _ => {
                                assert_eq!(
                                    int_to_bytes_little_python(&a, &mut buf, signed),
                                    Error::None
                                );
                                err = int_from_bytes_little_python(&mut b, &buf, signed);
                            }
                        }
                        let same = int_equals(&a, &b);
                        assert!(
                            err == Error::None && same.0,
                            "2^{}{} negative={} signed={} format={}: {:?}",
                            bits,
                            delta,
                            negative,
                            signed,
                            format,
                            err
                        );
                        format += 1;
                    }
                    signi += 1;
                }
                negi += 1;
            }
            delta += 1;
        }
        si += 1;
    }
    return;
}

#[test]
fn test_fix_helpers_immutable_dest() {
    let mut x = Int::new();
    fix_set(&mut x, "1");
    x.flags = Flags::IMMUTABLE;
    let bytes: [u8; 2] = [18, 52];
    const IMM: Error = Error::Assignment_To_Immutable;
    assert_eq!(clear(&mut x, false), IMM);
    assert_eq!(zero(&mut x), IMM);
    assert_eq!(power_of_two(&mut x, 5), IMM);
    assert_eq!(int_random(&mut x, 30), IMM);
    assert_eq!(init_multi(&mut x), IMM);
    assert_eq!(int_from_bytes_big(&mut x, &bytes, false), IMM);
    assert_eq!(int_from_bytes_little(&mut x, &bytes, false), IMM);
    assert_eq!(int_from_bytes_big_python(&mut x, &bytes, true), IMM);
    assert_eq!(int_from_bytes_little_python(&mut x, &bytes, true), IMM);
    assert_eq!(int_from_bytes_big(&mut x, &[], false), IMM);
    assert_eq!(x.flags, Flags::IMMUTABLE);
    x.flags = Flags::EMPTY;
    fix_expect(&x, "1");
    return;
}

#[test]
fn test_fix_combinatorics_edges() {
    #[derive(Clone, Copy)]
    enum Proc {
        Perm,
        Comb,
        Comb_Rep,
        Perm_Rep,
    }
    struct C {
        p: Proc,
        n: isize,
        r: isize,
        err: Error,
        expected: &'static str,
    }
    let cases: [C; 33] = [
        C {
            p: Proc::Perm,
            n: 5,
            r: 2,
            err: Error::None,
            expected: "20",
        },
        C {
            p: Proc::Perm,
            n: 5,
            r: 0,
            err: Error::None,
            expected: "1",
        },
        C {
            p: Proc::Perm,
            n: 5,
            r: 5,
            err: Error::None,
            expected: "120",
        },
        C {
            p: Proc::Perm,
            n: 0,
            r: 0,
            err: Error::None,
            expected: "1",
        },
        C {
            p: Proc::Perm,
            n: 20,
            r: 10,
            err: Error::None,
            expected: "670442572800",
        },
        C {
            p: Proc::Perm,
            n: 3,
            r: 5,
            err: Error::None,
            expected: "0",
        },
        C {
            p: Proc::Perm,
            n: 0,
            r: 3,
            err: Error::None,
            expected: "0",
        },
        C {
            p: Proc::Perm,
            n: 5,
            r: 2_000_000,
            err: Error::None,
            expected: "0",
        },
        C {
            p: Proc::Perm,
            n: 5,
            r: -1,
            err: Error::Invalid_Argument,
            expected: "123",
        },
        C {
            p: Proc::Perm,
            n: -1,
            r: 0,
            err: Error::Invalid_Argument,
            expected: "123",
        },
        C {
            p: Proc::Perm,
            n: isize::MIN,
            r: isize::MIN,
            err: Error::Invalid_Argument,
            expected: "123",
        },
        C {
            p: Proc::Comb,
            n: 5,
            r: 2,
            err: Error::None,
            expected: "10",
        },
        C {
            p: Proc::Comb,
            n: 0,
            r: 0,
            err: Error::None,
            expected: "1",
        },
        C {
            p: Proc::Comb,
            n: 20,
            r: 10,
            err: Error::None,
            expected: "184756",
        },
        C {
            p: Proc::Comb,
            n: 3,
            r: 5,
            err: Error::None,
            expected: "0",
        },
        C {
            p: Proc::Comb,
            n: 2_000_000,
            r: 2_000_001,
            err: Error::None,
            expected: "0",
        },
        C {
            p: Proc::Comb,
            n: 5,
            r: -1,
            err: Error::Invalid_Argument,
            expected: "123",
        },
        C {
            p: Proc::Comb,
            n: -1,
            r: 0,
            err: Error::Invalid_Argument,
            expected: "123",
        },
        C {
            p: Proc::Comb_Rep,
            n: 3,
            r: 2,
            err: Error::None,
            expected: "6",
        },
        C {
            p: Proc::Comb_Rep,
            n: 3,
            r: 0,
            err: Error::None,
            expected: "1",
        },
        C {
            p: Proc::Comb_Rep,
            n: 0,
            r: 0,
            err: Error::None,
            expected: "1",
        },
        C {
            p: Proc::Comb_Rep,
            n: 0,
            r: 3,
            err: Error::None,
            expected: "0",
        },
        C {
            p: Proc::Comb_Rep,
            n: 1,
            r: 5,
            err: Error::None,
            expected: "1",
        },
        C {
            p: Proc::Comb_Rep,
            n: 20,
            r: 10,
            err: Error::None,
            expected: "20030010",
        },
        C {
            p: Proc::Comb_Rep,
            n: 5,
            r: -1,
            err: Error::Invalid_Argument,
            expected: "123",
        },
        C {
            p: Proc::Comb_Rep,
            n: -1,
            r: 2,
            err: Error::Invalid_Argument,
            expected: "123",
        },
        C {
            p: Proc::Comb_Rep,
            n: -1,
            r: 0,
            err: Error::Invalid_Argument,
            expected: "123",
        },
        C {
            p: Proc::Perm_Rep,
            n: 2,
            r: 10,
            err: Error::None,
            expected: "1024",
        },
        C {
            p: Proc::Perm_Rep,
            n: 0,
            r: 0,
            err: Error::None,
            expected: "1",
        },
        C {
            p: Proc::Perm_Rep,
            n: 0,
            r: 3,
            err: Error::None,
            expected: "0",
        },
        C {
            p: Proc::Perm_Rep,
            n: 20,
            r: 10,
            err: Error::None,
            expected: "10240000000000",
        },
        C {
            p: Proc::Perm_Rep,
            n: 5,
            r: -1,
            err: Error::Invalid_Argument,
            expected: "123",
        },
        C {
            p: Proc::Perm_Rep,
            n: -3,
            r: 2,
            err: Error::Invalid_Argument,
            expected: "123",
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let c = &cases[i];
        let mut x = Int::new();
        fix_set(&mut x, "123");
        let err = match c.p {
            Proc::Perm => permutations_without_repetition(&mut x, c.n, c.r),
            Proc::Comb => combinations_without_repetition(&mut x, c.n, c.r),
            Proc::Comb_Rep => combinations_with_repetition(&mut x, c.n, c.r),
            Proc::Perm_Rep => permutations_with_repetition(&mut x, c.n, c.r),
        };
        assert_eq!(err, c.err, "({}, {})", c.n, c.r);
        fix_expect(&x, c.expected);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_combinatorics_immutable_dest() {
    let mut x = Int::new();
    fix_set(&mut x, "7");
    x.flags = Flags::IMMUTABLE;
    const IMM: Error = Error::Assignment_To_Immutable;
    let args: [[isize; 2]; 5] = [[5, 2], [5, 5], [3, 5], [0, 0], [0, 3]];
    let mut i = 0usize;
    while i < args.len() {
        assert_eq!(
            permutations_without_repetition(&mut x, args[i][0], args[i][1]),
            IMM
        );
        assert_eq!(
            combinations_without_repetition(&mut x, args[i][0], args[i][1]),
            IMM
        );
        assert_eq!(
            combinations_with_repetition(&mut x, args[i][0], args[i][1]),
            IMM
        );
        assert_eq!(
            permutations_with_repetition(&mut x, args[i][0], args[i][1]),
            IMM
        );
        i += 1;
    }
    assert_eq!(x.flags, Flags::IMMUTABLE);
    x.flags = Flags::EMPTY;
    fix_expect(&x, "7");
    return;
}

#[test]
fn test_fix_itoa_negative_no_leading_zero() {
    let mut a = Int::new();
    let cases: [(&str, i8, &str); 3] = [
        (
            "-40000000000000000000000000000001",
            10,
            "-85070591730234615865843651857942052865",
        ),
        (
            "-40000000000000000000000000000001",
            3,
            "-12011212011000120022000012112210022201211110120101000022212110022021120100011002",
        ),
        (
            "-43B55E9784AC7DA10895EBA000000000",
            10,
            "-90000000000000000000000000000000000000",
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let _ = int_atoi(&mut a, cases[i].0, 16, None);
        let s = itoa(&a, cases[i].1);
        assert_eq!(s.1, Error::None);
        assert_eq!(s.0, cases[i].2);
        let cs = int_itoa_cstring(&a, cases[i].1);
        assert_eq!(cs.1, Error::None);
        assert_eq!(cs.0, cases[i].2);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_itoa_raw_larger_buffer() {
    let mut a = Int::new();
    let cases: [(&str, i8, &str); 9] = [
        ("0", 10, "0"),
        ("5", 10, "5"),
        ("-123", 16, "-7B"),
        ("18446744073709551616", 16, "10000000000000000"),
        ("18446744073709551616", 7, "45012021522523134134602"),
        (
            "1361129467683753853853498429727072845825",
            10,
            "1361129467683753853853498429727072845825",
        ),
        (
            "-1361129467683753853853498429727072845825",
            16,
            "-400000000000000000000000000000001",
        ),
        (
            "-1361129467683753853853498429727072845825",
            7,
            "-15501652041535445035004034651000412123144600523",
        ),
        (
            "-9999999999999999999999999999999999999999",
            10,
            "-9999999999999999999999999999999999999999",
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        let mut buf: [u8; 80] = [0; 80];
        let written = int_itoa_raw(&a, cases[i].1, &mut buf, -1, false);
        assert_eq!(written.1, Error::None);
        let s = match String::from_utf8(buf[0..written.0].to_vec()) {
            Ok(v) => v,
            Err(_) => panic!("invalid UTF-8"),
        };
        assert_eq!(s, cases[i].2);
        let mut zbuf: [u8; 80] = [0; 80];
        let written2 = int_itoa_raw(&a, cases[i].1, &mut zbuf, -1, true);
        assert_eq!(written2.1, Error::None);
        assert_eq!(written2.0, cases[i].2.len() + 1);
        let s2 = match String::from_utf8(zbuf[0..cases[i].2.len()].to_vec()) {
            Ok(v) => v,
            Err(_) => panic!("invalid UTF-8"),
        };
        assert_eq!(s2, cases[i].2);
        assert_eq!(zbuf[cases[i].2.len()], 0);
        i += 1;
    }
    return;
}

#[test]
fn test_fix_itoa_negative_zero() {
    let mut a = Int::new();
    fix_set(&mut a, "0");
    a.sign = Sign::Negative;
    let size = radix_size(&a, 10, false);
    assert_eq!(size.1, Error::None);
    let s = itoa(&a, 10);
    assert_eq!(s.1, Error::None);
    assert_eq!(s.0, "0");
    assert_eq!(s.0.len(), size.0 as usize);
    return;
}

#[test]
fn test_fix_radix_size_allocator() {
    let a = Int::new();
    let size = radix_size(&a, 10, false);
    assert_eq!(size, (1, Error::None));
    let mut b = Int::new();
    assert_eq!(int_set_from_integer(&mut b, 1234567i32, false), Error::None);
    let size2 = radix_size(&b, 10, false);
    assert_eq!(size2, (7, Error::None));
    return;
}

#[test]
fn test_fix_atoi_immutable_and_flags() {
    let mut a = Int::new();
    fix_set(&mut a, "7");
    a.flags = Flags::IMMUTABLE;
    assert_eq!(
        int_atoi(&mut a, "12345", 10, None),
        Error::Assignment_To_Immutable
    );
    let mut imm_one = INT_ONE.clone();
    assert_eq!(
        int_atoi(&mut imm_one, "5", 10, None),
        Error::Assignment_To_Immutable
    );
    a.flags = Flags::EMPTY;
    fix_expect(&a, "7");
    fix_expect(&imm_one, "1");
    assert_eq!(nan(&mut a), Error::None);
    assert_eq!(int_atoi(&mut a, "5", 10, None), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "5");
    return;
}

#[test]
fn test_fix_itoa_allocators() {
    let expected = "-9999999999999999999999999999999999999999";
    let mut a = Int::new();
    assert_eq!(int_atoi(&mut a, expected, 10, None), Error::None);
    let s = int_itoa_string(&a, 10, false);
    assert_eq!(s.1, Error::None);
    assert_eq!(s.0, expected);
    let z = Int::new();
    let zs = int_itoa_string(&z, 10, false);
    assert_eq!(zs, ("0".to_string(), Error::None));
    let cs = int_itoa_cstring(&z, 10);
    assert_eq!(cs, ("0".to_string(), Error::None));
    return;
}

#[test]
fn test_fix_unpack_overwrites_destination() {
    let mut x = Int::new();
    let buf: [u8; 2] = [1, 2];
    fix_set(&mut x, "-5");
    assert_eq!(
        internal_int_unpack(&mut x, &buf, 0, Order::LSB_First),
        Error::None
    );
    fix_expect(&x, "513");
    fix_set(&mut x, "5");
    assert_eq!(
        internal_int_unpack(&mut x, &buf, 0, Order::MSB_First),
        Error::None
    );
    fix_expect(&x, "258");
    assert_eq!(nan(&mut x), Error::None);
    assert_eq!(
        internal_int_unpack(&mut x, &buf, 0, Order::LSB_First),
        Error::None
    );
    assert_eq!(x.flags, Flags::EMPTY);
    fix_expect(&x, "513");
    return;
}

#[test]
fn test_fix_pack_u128() {
    let mut x = Int::new();
    let mut y = Int::new();
    assert_eq!(
        int_atoi(
            &mut x,
            "123456789ABCDEF0123456789ABCDEF0123456789ABCDEF",
            16,
            None
        ),
        Error::None
    );
    let mut words: [u128; 2] = [0; 2];
    assert_eq!(internal_int_pack_count::<u128>(&x, 0), 2);
    let r = internal_int_pack(&x, &mut words, 0, Order::LSB_First);
    assert_eq!(r, (2, Error::None));
    assert_eq!(words[0], 0x0123456789abcdef0123456789abcdefu128);
    assert_eq!(words[1], 0x123456789abcdefu128);
    assert_eq!(
        internal_int_unpack(&mut y, &words, 0, Order::LSB_First),
        Error::None
    );
    assert!(int_equals(&x, &y).0);
    let r2 = internal_int_pack(&x, &mut words, 1, Order::MSB_First);
    assert_eq!(r2, (2, Error::None));
    assert_eq!(words[0], 0x2468acf13579bdeu128);
    assert_eq!(words[1], 0x123456789abcdef0123456789abcdefu128);
    assert_eq!(
        internal_int_unpack(&mut y, &words, 1, Order::MSB_First),
        Error::None
    );
    assert!(int_equals(&x, &y).0);
    return;
}

#[test]
fn test_fix_clear_drops_nan_inf() {
    let mut a = Int::new();
    let bytes: [u8; 2] = [1, 2];
    assert_eq!(nan(&mut a), Error::None);
    assert_eq!(zero(&mut a), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "0");
    assert_eq!(inf(&mut a), Error::None);
    assert_eq!(int_from_bytes_big(&mut a, &bytes, false), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "258");
    assert_eq!(minus_inf(&mut a), Error::None);
    assert_eq!(
        int_from_bytes_little_python(&mut a, &bytes, true),
        Error::None
    );
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "513");
    assert_eq!(nan(&mut a), Error::None);
    assert_eq!(int_from_bytes_big(&mut a, &[], false), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "0");
    assert_eq!(nan(&mut a), Error::None);
    assert_eq!(combinations_without_repetition(&mut a, 3, 5), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "0");
    assert_eq!(inf(&mut a), Error::None);
    assert_eq!(choose(&mut a, 5, 6), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "0");
    fix_set(&mut a, "7");
    a.flags = Flags::IMMUTABLE | Flags::NAN | Flags::INF;
    assert_eq!(internal_int_clear(&mut a, false), Error::None);
    assert_eq!(a.flags, Flags::IMMUTABLE);
    a.flags = Flags::EMPTY;
    fix_expect(&a, "0");
    return;
}

#[test]
fn test_fix_pack_unpack_zero() {
    let mut x = Int::new();
    fix_set(&mut x, "0");
    assert_eq!(internal_int_pack_count::<u128>(&x, 0), 0);
    let mut words: [u128; 1] = [0; 1];
    let r = internal_int_pack(&x, &mut words, 0, Order::LSB_First);
    assert_eq!(r, (0, Error::None));
    fix_set(&mut x, "-5");
    assert_eq!(
        internal_int_unpack(&mut x, &words[0..0], 0, Order::LSB_First),
        Error::None
    );
    fix_expect(&x, "0");
    let bytes: [u8; 0] = [];
    assert_eq!(nan(&mut x), Error::None);
    assert_eq!(
        internal_int_unpack(&mut x, &bytes, 0, Order::MSB_First),
        Error::None
    );
    assert_eq!(x.flags, Flags::EMPTY);
    fix_expect(&x, "0");
    return;
}

#[test]
fn test_fix_itoa_raw_small_buffer() {
    let mut a = Int::new();
    let cases: [(&str, i8, &str); 11] = [
        ("0", 10, "0"),
        ("-0", 10, "0"),
        ("7", 10, "7"),
        ("-7", 10, "-7"),
        ("-123", 10, "-123"),
        ("18446744073709551616", 10, "18446744073709551616"),
        ("-18446744073709551616", 7, "-45012021522523134134602"),
        (
            "-1361129467683753853853498429727072845825",
            16,
            "-400000000000000000000000000000001",
        ),
        (
            "1361129467683753853853498429727072845825",
            32,
            "100000000000000000000000001",
        ),
        (
            "1361129467683753853853498429727072845825",
            10,
            "1361129467683753853853498429727072845825",
        ),
        (
            "-1361129467683753853853498429727072845825",
            7,
            "-15501652041535445035004034651000412123144600523",
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        fix_set(&mut a, cases[i].0);
        if cases[i].0 == "-0" {
            a.sign = Sign::Negative;
        }
        let mut zt = 0usize;
        while zt < 2 {
            let zero_terminate = zt == 1;
            let exact = cases[i].2.len() + if zero_terminate { 1 } else { 0 };
            let storage: [u8; 64] = [0; 64];
            let mut l = 0usize;
            while l < exact {
                let mut buf = storage;
                let w = int_itoa_raw(&a, cases[i].1, &mut buf[0..l], l as isize, zero_terminate);
                assert!(w.1 == Error::Buffer_Overflow && w.0 == 0);
                let mut buf2 = storage;
                let w2 = int_itoa_raw(&a, cases[i].1, &mut buf2[0..l], -1, zero_terminate);
                assert!(w2.1 == Error::Buffer_Overflow && w2.0 == 0);
                l += 1;
            }
            let mut buf = storage;
            let w3 = int_itoa_raw(
                &a,
                cases[i].1,
                &mut buf[0..exact],
                exact as isize,
                zero_terminate,
            );
            assert_eq!(w3, (exact, Error::None));
            let s = match String::from_utf8(buf[0..cases[i].2.len()].to_vec()) {
                Ok(v) => v,
                Err(_) => panic!("invalid UTF-8"),
            };
            assert_eq!(s, cases[i].2);
            if zero_terminate {
                assert_eq!(buf[cases[i].2.len()], 0);
            }
            zt += 1;
        }
        i += 1;
    }
    return;
}

fn fix_rat_expect(r: &Rat, num: &str, den: &str, radix: i8) {
    let a = itoa(&r.a, radix).0;
    let b = itoa(&r.b, radix).0;
    assert!(
        a == num && b == den,
        "expected {}/{}, got {}/{}",
        num,
        den,
        a,
        b
    );
    return;
}

fn fix_rat_set_hex(r: &mut Rat, num: &str, den: &str) {
    *r = Rat::default();
    let _ = int_atoi(&mut r.a, num, 16, None);
    let _ = int_atoi(&mut r.b, den, 16, None);
    return;
}

#[test]
fn test_fix_rat_set_frac_int_aliasing() {
    let mut x = Rat::default();
    let mut n = Int::new();
    fix_set(&mut n, "5");

    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let bcopy = x.b.clone();
    let acopy = x.a.clone();
    assert_eq!(rat_set_frac_int(&mut x, &bcopy, &acopy), Error::None);
    fix_rat_expect(&x, "3", "2", 10);

    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let acopy = x.a.clone();
    assert_eq!(rat_set_frac_int(&mut x, &n, &acopy), Error::None);
    fix_rat_expect(&x, "5", "2", 10);

    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let acopy = x.a.clone();
    assert_eq!(rat_set_frac_int(&mut x, &acopy, &acopy), Error::None);
    fix_rat_expect(&x, "1", "1", 10);

    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let bcopy = x.b.clone();
    assert_eq!(rat_set_frac_int(&mut x, &bcopy, &n), Error::None);
    fix_rat_expect(&x, "3", "5", 10);

    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let bcopy = x.b.clone();
    assert_eq!(rat_set_frac_int(&mut x, &bcopy, &bcopy), Error::None);
    fix_rat_expect(&x, "1", "1", 10);

    fix_set(&mut x.a, "-340282366920938463463374607431768211457");
    fix_set(&mut x.b, "18446744073709551617");
    let bcopy = x.b.clone();
    let acopy = x.a.clone();
    assert_eq!(rat_set_frac_int(&mut x, &bcopy, &acopy), Error::None);
    fix_rat_expect(
        &x,
        "-18446744073709551617",
        "340282366920938463463374607431768211457",
        10,
    );

    fix_set(&mut x.a, "6");
    fix_set(&mut x.b, "35");
    let acopy = x.a.clone();
    assert_eq!(rat_set_frac_int(&mut x, &n, &acopy), Error::None);
    fix_rat_expect(&x, "5", "6", 10);
    return;
}

fn fix_rat_set_one_over_power_of_two(r: &mut Rat, negative: bool, k: isize) {
    *r = Rat::default();
    let _ = int_set_from_integer(&mut r.a, if negative { -1i32 } else { 1i32 }, false);
    assert_eq!(power_of_two(&mut r.b, k), Error::None);
    return;
}

#[test]
fn test_fix_rat_to_float_underflow_is_inexact() {
    let mut r = Rat::default();
    struct C {
        negative: bool,
        k: isize,
        bits: u64,
        exact: bool,
    }
    let f16_cases: [C; 4] = [
        C {
            negative: false,
            k: 24,
            bits: 0x0001,
            exact: true,
        },
        C {
            negative: false,
            k: 25,
            bits: 0x0000,
            exact: false,
        },
        C {
            negative: false,
            k: 30,
            bits: 0x0000,
            exact: false,
        },
        C {
            negative: true,
            k: 30,
            bits: 0x8000,
            exact: false,
        },
    ];
    let mut i = 0usize;
    while i < f16_cases.len() {
        let c = &f16_cases[i];
        fix_rat_set_one_over_power_of_two(&mut r, c.negative, c.k);
        let res = rat_to_f16(&r);
        assert_eq!(res.2, Error::None);
        assert!(
            res.0.to_bits() as u64 == c.bits && res.1 == c.exact,
            "f16 1/2^{}: got {:x} {}",
            c.k,
            res.0.to_bits(),
            res.1
        );
        i += 1;
    }
    let f32_cases: [C; 4] = [
        C {
            negative: false,
            k: 149,
            bits: 0x00000001,
            exact: true,
        },
        C {
            negative: false,
            k: 150,
            bits: 0x00000000,
            exact: false,
        },
        C {
            negative: false,
            k: 200,
            bits: 0x00000000,
            exact: false,
        },
        C {
            negative: true,
            k: 200,
            bits: 0x80000000,
            exact: false,
        },
    ];
    i = 0;
    while i < f32_cases.len() {
        let c = &f32_cases[i];
        fix_rat_set_one_over_power_of_two(&mut r, c.negative, c.k);
        let res = rat_to_f32(&r);
        assert_eq!(res.2, Error::None);
        assert!(res.0.to_bits() as u64 == c.bits && res.1 == c.exact);
        i += 1;
    }
    let f64_cases: [C; 4] = [
        C {
            negative: false,
            k: 1074,
            bits: 0x0000000000000001,
            exact: true,
        },
        C {
            negative: false,
            k: 1075,
            bits: 0x0000000000000000,
            exact: false,
        },
        C {
            negative: false,
            k: 1200,
            bits: 0x0000000000000000,
            exact: false,
        },
        C {
            negative: true,
            k: 1200,
            bits: 0x8000000000000000,
            exact: false,
        },
    ];
    i = 0;
    while i < f64_cases.len() {
        let c = &f64_cases[i];
        fix_rat_set_one_over_power_of_two(&mut r, c.negative, c.k);
        let res = rat_to_f64(&r);
        assert_eq!(res.2, Error::None);
        assert!(res.0.to_bits() == c.bits && res.1 == c.exact);
        i += 1;
    }
    return;
}

const FIX_RAT_X_N: &str = "1556BC09CB91215785D99773382DD301C8A91AFA5C7623C4DD";
const FIX_RAT_X_D: &str = "8FFA5FC6A29D1C6231C6A83B6087BE1D408D4D4BF75093B433";
const FIX_RAT_Y_N: &str = "748F79FFB25306DDF2B2AEADD8B86A08";
const FIX_RAT_Y_D: &str = "65545AFEFEC7612E319A2FBAF253374D802EF90D40B086AD6A0D";

#[test]
fn test_fix_rat_immutable_dst() {
    let mut x = Rat::default();
    let mut y = Rat::default();
    let mut d = Rat::default();
    let mut n = Int::new();
    let mut m = Int::new();
    fix_rat_set_hex(&mut x, FIX_RAT_X_N, FIX_RAT_X_D);
    fix_rat_set_hex(&mut y, FIX_RAT_Y_N, FIX_RAT_Y_D);
    fix_set(&mut n, "7");
    fix_set(&mut m, "340282366920938463463374607431768211457");
    #[derive(Clone, Copy)]
    enum Op {
        Set_F64,
        Set_F32,
        Set_F16,
        Set_Frac_Digit,
        Set_Frac_Int,
        Set_Int,
        Set_Digit,
        Set_Rat,
        Set_U64,
        Set_I64,
        Copy,
        Abs,
        Neg,
        Add,
        Sub,
        Mul_Self,
        Div,
        Div_Dst_Y,
        Rat_Add_Int,
        Rat_Sub_Int,
        Rat_Mul_Int,
        Rat_Div_Int,
        Int_Add_Rat,
        Int_Sub_Rat,
        Int_Mul_Rat,
        Int_Div_Rat,
        Int_Div_Rat_Dst_Y,
    }
    let ops: [Op; 27] = [
        Op::Set_F64,
        Op::Set_F32,
        Op::Set_F16,
        Op::Set_Frac_Digit,
        Op::Set_Frac_Int,
        Op::Set_Int,
        Op::Set_Digit,
        Op::Set_Rat,
        Op::Set_U64,
        Op::Set_I64,
        Op::Copy,
        Op::Abs,
        Op::Neg,
        Op::Add,
        Op::Sub,
        Op::Mul_Self,
        Op::Div,
        Op::Div_Dst_Y,
        Op::Rat_Add_Int,
        Op::Rat_Sub_Int,
        Op::Rat_Mul_Int,
        Op::Rat_Div_Int,
        Op::Int_Add_Rat,
        Op::Int_Sub_Rat,
        Op::Int_Mul_Rat,
        Op::Int_Div_Rat,
        Op::Int_Div_Rat_Dst_Y,
    ];
    let mut bi = 0usize;
    while bi < 2 {
        let b_only = bi == 1;
        let mut oi = 0usize;
        while oi < ops.len() {
            fix_rat_set_hex(&mut d, FIX_RAT_Y_N, FIX_RAT_Y_D);
            d.a.flags = if b_only {
                Flags::EMPTY
            } else {
                Flags::IMMUTABLE
            };
            d.b.flags = Flags::IMMUTABLE;
            let err = match ops[oi] {
                Op::Set_F64 => rat_set_f64(&mut d, 0.5),
                Op::Set_F32 => rat_set_f32(&mut d, 0.25),
                Op::Set_F16 => rat_set_f16(&mut d, f16::from_f64(0.75)),
                Op::Set_Frac_Digit => rat_set_frac_digit(&mut d, 5, 11),
                Op::Set_Frac_Int => rat_set_frac_int(&mut d, &m, &n),
                Op::Set_Int => rat_set_int(&mut d, &m),
                Op::Set_Digit => rat_set_digit(&mut d, 9),
                Op::Set_Rat => rat_set_rat(&mut d, &x),
                Op::Set_U64 => rat_set_u64(&mut d, 12345),
                Op::Set_I64 => rat_set_i64(&mut d, -12345),
                Op::Copy => rat_copy(&mut d, &x, false),
                Op::Abs => rat_abs(&mut d, &x),
                Op::Neg => rat_neg(&mut d, &x),
                Op::Add => rat_add_rat(&mut d, &x, &y),
                Op::Sub => rat_sub_rat(&mut d, &x, &y),
                Op::Mul_Self => {
                    let dc = d.clone();
                    rat_mul_rat(&mut d, &dc, &dc)
                }
                Op::Div => rat_div_rat(&mut d, &x, &y),
                Op::Div_Dst_Y => {
                    let dc = d.clone();
                    rat_div_rat(&mut d, &x, &dc)
                }
                Op::Rat_Add_Int => rat_add_int(&mut d, &x, &m),
                Op::Rat_Sub_Int => rat_sub_int(&mut d, &x, &m),
                Op::Rat_Mul_Int => rat_mul_int(&mut d, &x, &m),
                Op::Rat_Div_Int => rat_div_int(&mut d, &x, &m),
                Op::Int_Add_Rat => int_add_rat(&mut d, &m, &x),
                Op::Int_Sub_Rat => int_sub_rat(&mut d, &m, &x),
                Op::Int_Mul_Rat => int_mul_rat(&mut d, &m, &x),
                Op::Int_Div_Rat => int_div_rat(&mut d, &m, &x),
                Op::Int_Div_Rat_Dst_Y => {
                    let dc = d.clone();
                    int_div_rat(&mut d, &n, &dc)
                }
            };
            assert_eq!(
                err,
                Error::Assignment_To_Immutable,
                "op {} b_only {}",
                oi,
                b_only
            );
            assert_eq!(d.b.flags, Flags::IMMUTABLE, "op {} b_only {}", oi, b_only);
            d.a.flags = Flags::EMPTY;
            d.b.flags = Flags::EMPTY;
            fix_rat_expect(&d, FIX_RAT_Y_N, FIX_RAT_Y_D, 16);
            oi += 1;
        }
        bi += 1;
    }
    return;
}

#[test]
#[should_panic(expected = "Assignment to immutable")]
fn test_fix_rat_swap_immutable_asserts() {
    let mut c = Rat::default();
    let mut x = Rat::default();
    let _ = rat_set_frac_digit(&mut c, 1, 2);
    c.b.flags = Flags::IMMUTABLE;
    let _ = rat_set_frac_digit(&mut x, 3, 4);
    rat_swap(&mut x, &mut c);
    return;
}

#[test]
fn test_fix_rat_non_finite() {
    let mut pinf = Rat::default();
    let mut ninf = Rat::default();
    let mut nan = Rat::default();
    let mut x = Rat::default();
    let mut y = Rat::default();
    let mut d = Rat::default();
    let mut e: Rat;
    let mut n = Int::new();
    assert_eq!(rat_set_f64(&mut pinf, f64::INFINITY), Error::None);
    assert_eq!(rat_set_f64(&mut ninf, f64::NEG_INFINITY), Error::None);
    assert_eq!(rat_set_f64(&mut nan, f64::NAN), Error::None);
    fix_set(&mut n, "7");

    {
        let r = rat_to_f64(&pinf);
        assert!(r.0 == f64::INFINITY && !r.1 && r.2 == Error::None);
    }
    {
        let r = rat_to_f16(&ninf);
        assert!(r.0.is_inf() && r.0.to_f64() == f64::NEG_INFINITY && !r.1 && r.2 == Error::None);
    }
    {
        let r = rat_to_f32(&nan);
        assert!(r.0.is_nan() && !r.1 && r.2 == Error::None);
    }
    assert!(!rat_is_int(&pinf));
    assert!(!rat_is_int(&nan));

    #[derive(Clone, Copy)]
    enum Op {
        Add_X,
        Add_Y,
        Sub_X,
        Sub_Y,
        Mul_X,
        Mul_Y,
        Div_X,
        Div_Y,
        Rat_Add_Int,
        Rat_Sub_Int,
        Rat_Mul_Int,
        Rat_Div_Int,
        Int_Add_Rat,
        Int_Sub_Rat,
        Int_Mul_Rat,
        Int_Div_Rat,
        Compare_X,
        Compare_Y,
        Is_Positive,
        Is_Negative,
        Is_Even,
        Is_Odd,
    }
    let ops: [Op; 22] = [
        Op::Add_X,
        Op::Add_Y,
        Op::Sub_X,
        Op::Sub_Y,
        Op::Mul_X,
        Op::Mul_Y,
        Op::Div_X,
        Op::Div_Y,
        Op::Rat_Add_Int,
        Op::Rat_Sub_Int,
        Op::Rat_Mul_Int,
        Op::Rat_Div_Int,
        Op::Int_Add_Rat,
        Op::Int_Sub_Rat,
        Op::Int_Mul_Rat,
        Op::Int_Div_Rat,
        Op::Compare_X,
        Op::Compare_Y,
        Op::Is_Positive,
        Op::Is_Negative,
        Op::Is_Even,
        Op::Is_Odd,
    ];
    let vals: [&Rat; 3] = [&pinf, &ninf, &nan];
    let mut vi = 0usize;
    while vi < vals.len() {
        let v = vals[vi];
        assert_eq!(rat_set_frac_digit(&mut x, 5, 2), Error::None);
        let mut oi = 0usize;
        while oi < ops.len() {
            assert_eq!(rat_set_frac_digit(&mut d, 3, 4), Error::None);
            let err = match ops[oi] {
                Op::Add_X => rat_add_rat(&mut d, v, &x),
                Op::Add_Y => rat_add_rat(&mut d, &x, v),
                Op::Sub_X => rat_sub_rat(&mut d, v, &x),
                Op::Sub_Y => rat_sub_rat(&mut d, &x, v),
                Op::Mul_X => rat_mul_rat(&mut d, v, &x),
                Op::Mul_Y => rat_mul_rat(&mut d, &x, v),
                Op::Div_X => rat_div_rat(&mut d, v, &x),
                Op::Div_Y => rat_div_rat(&mut d, &x, v),
                Op::Rat_Add_Int => rat_add_int(&mut d, v, &n),
                Op::Rat_Sub_Int => rat_sub_int(&mut d, v, &n),
                Op::Rat_Mul_Int => rat_mul_int(&mut d, v, &n),
                Op::Rat_Div_Int => rat_div_int(&mut d, v, &n),
                Op::Int_Add_Rat => int_add_rat(&mut d, &n, v),
                Op::Int_Sub_Rat => int_sub_rat(&mut d, &n, v),
                Op::Int_Mul_Rat => int_mul_rat(&mut d, &n, v),
                Op::Int_Div_Rat => int_div_rat(&mut d, &n, v),
                Op::Compare_X => rat_compare(v, &x).1,
                Op::Compare_Y => rat_compare(&x, v).1,
                Op::Is_Positive => rat_is_positive(v).1,
                Op::Is_Negative => rat_is_negative(v).1,
                Op::Is_Even => rat_is_even(v).1,
                Op::Is_Odd => rat_is_odd(v).1,
            };
            assert_eq!(
                err,
                Error::Invalid_Argument,
                "op {} flags {:?}",
                oi,
                v.a.flags
            );
            fix_rat_expect(&d, "3", "4", 10);
            oi += 1;
        }
        vi += 1;
    }

    #[derive(Clone, Copy)]
    enum Copy_Op {
        Copy,
        Set_Rat,
        Abs,
        Neg,
    }
    let copy_cases: [(Copy_Op, &Rat, i32); 8] = [
        (Copy_Op::Copy, &ninf, -1),
        (Copy_Op::Set_Rat, &pinf, 1),
        (Copy_Op::Abs, &ninf, 1),
        (Copy_Op::Neg, &pinf, -1),
        (Copy_Op::Copy, &nan, 0),
        (Copy_Op::Set_Rat, &nan, 0),
        (Copy_Op::Abs, &nan, 0),
        (Copy_Op::Neg, &nan, 0),
    ];
    let mut ci = 0usize;
    while ci < copy_cases.len() {
        let op = copy_cases[ci].0;
        let src = copy_cases[ci].1;
        let infv = copy_cases[ci].2;
        assert_eq!(rat_set_frac_digit(&mut d, 3, 4), Error::None);
        let err = match op {
            Copy_Op::Copy => rat_copy(&mut d, src, false),
            Copy_Op::Set_Rat => rat_set_rat(&mut d, src),
            Copy_Op::Abs => rat_abs(&mut d, src),
            Copy_Op::Neg => rat_neg(&mut d, src),
        };
        assert_eq!(err, Error::None);
        let f = rat_to_f64(&d).0;
        let ok = if infv == 0 {
            f.is_nan()
        } else if infv > 0 {
            f == f64::INFINITY
        } else {
            f == f64::NEG_INFINITY
        };
        assert!(ok, "copy op {} src flags {:?}: {}", ci, src.a.flags, f);
        ci += 1;
    }

    fix_rat_set_hex(&mut x, FIX_RAT_X_N, FIX_RAT_X_D);
    fix_rat_set_hex(&mut y, FIX_RAT_Y_N, FIX_RAT_Y_D);
    #[derive(Clone, Copy)]
    enum Write_Op {
        Set_F64,
        Set_Frac_Digit,
        Set_Frac_Int,
        Set_Int,
        Set_Digit,
        Set_Rat,
        Set_U64,
        Set_I64,
        Copy,
        Abs,
        Neg,
        Add_Small,
        Add,
        Sub,
        Mul,
        Div,
        Rat_Add_Int,
        Rat_Sub_Int,
        Rat_Mul_Int,
        Rat_Div_Int,
        Int_Add_Rat,
        Int_Sub_Rat,
        Int_Mul_Rat,
        Int_Div_Rat,
    }
    let wops: [Write_Op; 24] = [
        Write_Op::Set_F64,
        Write_Op::Set_Frac_Digit,
        Write_Op::Set_Frac_Int,
        Write_Op::Set_Int,
        Write_Op::Set_Digit,
        Write_Op::Set_Rat,
        Write_Op::Set_U64,
        Write_Op::Set_I64,
        Write_Op::Copy,
        Write_Op::Abs,
        Write_Op::Neg,
        Write_Op::Add_Small,
        Write_Op::Add,
        Write_Op::Sub,
        Write_Op::Mul,
        Write_Op::Div,
        Write_Op::Rat_Add_Int,
        Write_Op::Rat_Sub_Int,
        Write_Op::Rat_Mul_Int,
        Write_Op::Rat_Div_Int,
        Write_Op::Int_Add_Rat,
        Write_Op::Int_Sub_Rat,
        Write_Op::Int_Mul_Rat,
        Write_Op::Int_Div_Rat,
    ];
    let mut small = Rat::default();
    assert_eq!(rat_set_frac_digit(&mut small, 5, 2), Error::None);
    let stales: [f64; 2] = [f64::NAN, f64::NEG_INFINITY];
    let mut si = 0usize;
    while si < stales.len() {
        let stale = stales[si];
        let mut oi = 0usize;
        while oi < wops.len() {
            e = Rat::default();
            let mut ri = 0usize;
            while ri < 2 {
                let use_d = ri == 1;
                if use_d {
                    assert_eq!(rat_set_f64(&mut d, stale), Error::None);
                }
                let r = if use_d { &mut d } else { &mut e };
                let err = match wops[oi] {
                    Write_Op::Set_F64 => rat_set_f64(r, -0.375),
                    Write_Op::Set_Frac_Digit => rat_set_frac_digit(r, 6, 4),
                    Write_Op::Set_Frac_Int => rat_set_frac_int(r, &n, &y.b),
                    Write_Op::Set_Int => rat_set_int(r, &y.b),
                    Write_Op::Set_Digit => rat_set_digit(r, 9),
                    Write_Op::Set_Rat => rat_set_rat(r, &x),
                    Write_Op::Set_U64 => rat_set_u64(r, 12345),
                    Write_Op::Set_I64 => rat_set_i64(r, -12345),
                    Write_Op::Copy => rat_copy(r, &x, false),
                    Write_Op::Abs => rat_abs(r, &x),
                    Write_Op::Neg => rat_neg(r, &x),
                    Write_Op::Add_Small => rat_add_rat(r, &small, &small),
                    Write_Op::Add => rat_add_rat(r, &x, &y),
                    Write_Op::Sub => rat_sub_rat(r, &x, &y),
                    Write_Op::Mul => rat_mul_rat(r, &x, &y),
                    Write_Op::Div => rat_div_rat(r, &x, &y),
                    Write_Op::Rat_Add_Int => rat_add_int(r, &x, &n),
                    Write_Op::Rat_Sub_Int => rat_sub_int(r, &x, &n),
                    Write_Op::Rat_Mul_Int => rat_mul_int(r, &x, &n),
                    Write_Op::Rat_Div_Int => rat_div_int(r, &x, &n),
                    Write_Op::Int_Add_Rat => int_add_rat(r, &n, &x),
                    Write_Op::Int_Sub_Rat => int_sub_rat(r, &n, &x),
                    Write_Op::Int_Mul_Rat => int_mul_rat(r, &n, &x),
                    Write_Op::Int_Div_Rat => int_div_rat(r, &n, &x),
                };
                assert_eq!(
                    err,
                    Error::None,
                    "write op {} stale {} dst {}",
                    oi,
                    si,
                    use_d
                );
                ri += 1;
            }
            assert_eq!(d.a.flags, Flags::EMPTY, "write op {} stale {}", oi, si);
            assert_eq!(d.b.flags, Flags::EMPTY, "write op {} stale {}", oi, si);
            let c = rat_compare(&d, &e);
            assert!(
                c.0 == 0 && c.1 == Error::None,
                "write op {} stale {}: {:?}",
                oi,
                si,
                c
            );
            oi += 1;
        }
        si += 1;
    }
    return;
}

fn fix_non_finite(a: &mut Int, kind: usize) {
    let _ = match kind {
        0 => nan(a),
        1 => inf(a),
        _ => minus_inf(a),
    };
    return;
}

fn fix_same(got: &Int, want: &Int) {
    assert_eq!(got.flags, Flags::EMPTY);
    assert_eq!(to_dec(got), to_dec(want));
    return;
}

#[test]
fn test_fix_non_finite_operands_rejected() {
    let mut d = Int::new();
    let mut r = Int::new();
    let mut x = Int::new();
    let mut y = Int::new();
    let mut m = Int::new();
    let mut q = Rat::default();
    let mut p = Rat::default();
    let mut buf: [u8; 64] = [0; 64];
    const INV: Error = Error::Invalid_Argument;
    let mut kind = 0usize;
    while kind < 3 {
        fix_non_finite(&mut x, kind);
        fix_set(&mut y, "12345678901234567890123");
        fix_set(&mut m, "1000003");
        fix_set(&mut d, "7");
        fix_set(&mut r, "9");
        assert_eq!(rat_set_i64(&mut q, 5), Error::None);
        assert_eq!(rat_set_i64(&mut p, 3), Error::None);

        assert_eq!(int_add(&mut d, &x, &y), INV);
        assert_eq!(int_add(&mut d, &y, &x), INV);
        assert_eq!(int_add_digit(&mut d, &x, 5), INV);
        assert_eq!(int_sub(&mut d, &x, &y), INV);
        assert_eq!(int_sub(&mut d, &y, &x), INV);
        assert_eq!(int_sub_digit(&mut d, &x, 5), INV);
        assert_eq!(int_halve(&mut d, &x), INV);
        assert_eq!(int_double(&mut d, &x), INV);
        assert_eq!(int_mul_digit(&mut d, &x, 3), INV);
        assert_eq!(int_mul(&mut d, &x, &y), INV);
        assert_eq!(int_mul(&mut d, &y, &x), INV);
        assert_eq!(int_divmod(Some(&mut d), Some(&mut r), &x, &y), INV);
        assert_eq!(int_divmod(Some(&mut d), Some(&mut r), &y, &x), INV);
        assert_eq!(int_divmod_digit(&mut d, &x, 3).1, INV);
        assert_eq!(int_div(&mut d, &x, &y), INV);
        assert_eq!(int_div(&mut d, &y, &x), INV);
        assert_eq!(int_div_digit(&mut d, &x, 3), INV);
        assert_eq!(int_mod(&mut d, &x, &m), INV);
        assert_eq!(int_mod(&mut d, &y, &x), INV);
        assert_eq!(int_mod_digit(&x, 3).1, INV);
        assert_eq!(int_addmod(&mut d, &x, &y, &m), INV);
        assert_eq!(int_addmod(&mut d, &y, &x, &m), INV);
        assert_eq!(int_addmod(&mut d, &y, &y, &x), INV);
        assert_eq!(int_submod(&mut d, &x, &y, &m), INV);
        assert_eq!(int_submod(&mut d, &y, &x, &m), INV);
        assert_eq!(int_submod(&mut d, &y, &y, &x), INV);
        assert_eq!(int_mulmod(&mut d, &x, &y, &m), INV);
        assert_eq!(int_mulmod(&mut d, &y, &x, &m), INV);
        assert_eq!(int_mulmod(&mut d, &y, &y, &x), INV);
        assert_eq!(int_sqrmod(&mut d, &x, &m), INV);
        assert_eq!(int_sqrmod(&mut d, &y, &x), INV);
        assert_eq!(int_gcd_lcm(Some(&mut d), Some(&mut r), &x, &y), INV);
        assert_eq!(int_gcd_lcm(Some(&mut d), Some(&mut r), &y, &x), INV);
        assert_eq!(int_gcd(&mut d, &x, &y), INV);
        assert_eq!(int_lcm(&mut d, &y, &x), INV);
        assert_eq!(int_mod_bits(&mut d, &x, 5), INV);
        assert_eq!(int_pow(&mut d, &x, 3), INV);
        assert_eq!(int_sqrt(&mut d, &x), INV);
        assert_eq!(int_root_n(&mut d, &x, 3), INV);
        assert_eq!(int_bit_and(&mut d, &x, &y), INV);
        assert_eq!(int_bit_and(&mut d, &y, &x), INV);
        assert_eq!(int_bit_or(&mut d, &x, &y), INV);
        assert_eq!(int_bit_xor(&mut d, &y, &x), INV);
        assert_eq!(int_bit_complement(&mut d, &x), INV);
        assert_eq!(int_shrmod(&mut d, Some(&mut r), &x, 3), INV);
        assert_eq!(int_shr(&mut d, &x, 3), INV);
        assert_eq!(int_shr_signed(&mut d, &x, 3), INV);
        assert_eq!(int_shl(&mut d, &x, 3), INV);
        assert_eq!(copy_digits(&mut d, &x, 1, 0), INV);
        fix_expect(&d, "7");
        fix_expect(&r, "9");

        assert_eq!(int_log(&x, 10).1, INV);
        assert_eq!(int_is_zero(&x).1, INV);
        assert_eq!(int_is_positive(&x).1, INV);
        assert_eq!(int_is_negative(&x).1, INV);
        assert_eq!(int_is_even(&x).1, INV);
        assert_eq!(int_is_odd(&x).1, INV);
        assert_eq!(int_is_power_of_two(&x).1, INV);
        assert_eq!(int_is_square(&x).1, INV);
        assert_eq!(int_compare(&x, &y).1, INV);
        assert_eq!(int_compare(&y, &x).1, INV);
        assert_eq!(int_compare(&x, &x).1, INV);
        assert_eq!(int_compare_digit(&x, 1).1, INV);
        assert_eq!(int_compare_magnitude(&y, &x).1, INV);
        assert_eq!(int_less_than(&x, &y).1, INV);
        assert_eq!(int_equals(&y, &x).1, INV);
        assert_eq!(int_greater_than_digit(&x, 0).1, INV);
        assert_eq!(get_i64(&x).1, INV);
        assert_eq!(int_get_u128(&x).1, INV);
        assert_eq!(count_bits(&x).1, INV);
        assert_eq!(int_count_lsb(&x).1, INV);
        assert_eq!(int_bitfield_extract(&x, 0, 1).1, INV);
        assert_eq!(int_to_bytes_size(&x, false).1, INV);
        assert_eq!(int_to_bytes_big(&x, &mut buf, false), INV);
        assert_eq!(int_to_bytes_little_python(&x, &mut buf, true), INV);

        assert_eq!(rat_set_frac_int(&mut q, &x, &y), INV);
        assert_eq!(rat_set_frac_int(&mut q, &y, &x), INV);
        assert_eq!(rat_add_int(&mut q, &p, &x), INV);
        assert_eq!(rat_sub_int(&mut q, &p, &x), INV);
        assert_eq!(rat_mul_int(&mut q, &p, &x), INV);
        assert_eq!(rat_div_int(&mut q, &p, &x), INV);
        assert_eq!(int_add_rat(&mut q, &x, &p), INV);
        assert_eq!(int_sub_rat(&mut q, &x, &p), INV);
        assert_eq!(int_mul_rat(&mut q, &x, &p), INV);
        assert_eq!(int_div_rat(&mut q, &x, &p), INV);
        assert_eq!(rat_to_f64(&q).0, 5.0);
        kind += 1;
    }
    return;
}

#[test]
fn test_fix_non_finite_destination_cleared() {
    let mut d = Int::new();
    let mut r = Int::new();
    let mut e = Int::new();
    let mut g = Int::new();
    let mut x = Int::new();
    let mut y = Int::new();
    let mut m = Int::new();
    fix_set(&mut x, "-12345678901234567890123456789");
    fix_set(&mut y, "98765432109876543210");
    fix_set(&mut m, "999983");
    let mut kind = 0usize;
    while kind < 3 {
        fix_non_finite(&mut d, kind);
        assert_eq!(zero(&mut e), Error::None);
        assert_eq!(int_add(&mut d, &x, &y), Error::None);
        assert_eq!(int_add(&mut e, &x, &y), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_add_digit(&mut d, &x, 5), Error::None);
        assert_eq!(int_add_digit(&mut e, &x, 5), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_sub(&mut d, &x, &y), Error::None);
        assert_eq!(int_sub(&mut e, &x, &y), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_sub_digit(&mut d, &x, 5), Error::None);
        assert_eq!(int_sub_digit(&mut e, &x, 5), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_halve(&mut d, &x), Error::None);
        assert_eq!(int_halve(&mut e, &x), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_double(&mut d, &x), Error::None);
        assert_eq!(int_double(&mut e, &x), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_mul_digit(&mut d, &x, 3), Error::None);
        assert_eq!(int_mul_digit(&mut e, &x, 3), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_mul(&mut d, &x, &y), Error::None);
        assert_eq!(int_mul(&mut e, &x, &y), Error::None);
        fix_same(&d, &e);

        fix_non_finite(&mut d, kind);
        fix_non_finite(&mut r, kind);
        assert_eq!(int_divmod(Some(&mut d), Some(&mut r), &x, &y), Error::None);
        assert_eq!(int_divmod(Some(&mut e), Some(&mut g), &x, &y), Error::None);
        fix_same(&d, &e);
        fix_same(&r, &g);

        fix_non_finite(&mut d, kind);
        assert_eq!(int_divmod_digit(&mut d, &x, 7).1, Error::None);
        assert_eq!(int_divmod_digit(&mut e, &x, 7).1, Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_div(&mut d, &x, &y), Error::None);
        assert_eq!(int_div(&mut e, &x, &y), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_div_digit(&mut d, &x, 7), Error::None);
        assert_eq!(int_div_digit(&mut e, &x, 7), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_mod(&mut d, &x, &m), Error::None);
        assert_eq!(int_mod(&mut e, &x, &m), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_addmod(&mut d, &x, &y, &m), Error::None);
        assert_eq!(int_addmod(&mut e, &x, &y, &m), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_submod(&mut d, &x, &y, &m), Error::None);
        assert_eq!(int_submod(&mut e, &x, &y, &m), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_mulmod(&mut d, &x, &y, &m), Error::None);
        assert_eq!(int_mulmod(&mut e, &x, &y, &m), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_sqrmod(&mut d, &x, &m), Error::None);
        assert_eq!(int_sqrmod(&mut e, &x, &m), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_factorial(&mut d, 25), Error::None);
        assert_eq!(int_factorial(&mut e, 25), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_choose_digit(&mut d, 30, 7), Error::None);
        assert_eq!(int_choose_digit(&mut e, 30, 7), Error::None);
        fix_same(&d, &e);

        fix_non_finite(&mut d, kind);
        fix_non_finite(&mut r, kind);
        assert_eq!(int_gcd_lcm(Some(&mut d), Some(&mut r), &x, &y), Error::None);
        assert_eq!(int_gcd_lcm(Some(&mut e), Some(&mut g), &x, &y), Error::None);
        fix_same(&d, &e);
        fix_same(&r, &g);

        fix_non_finite(&mut d, kind);
        assert_eq!(int_gcd(&mut d, &x, &y), Error::None);
        assert_eq!(int_gcd(&mut e, &x, &y), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_lcm(&mut d, &x, &y), Error::None);
        assert_eq!(int_lcm(&mut e, &x, &y), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_mod_bits(&mut d, &x, 70), Error::None);
        assert_eq!(int_mod_bits(&mut e, &x, 70), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_pow(&mut d, &x, 3), Error::None);
        assert_eq!(int_pow(&mut e, &x, 3), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_pow_int(&mut d, 7, 30), Error::None);
        assert_eq!(int_pow_int(&mut e, 7, 30), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_sqrt(&mut d, &y), Error::None);
        assert_eq!(int_sqrt(&mut e, &y), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_root_n(&mut d, &y, 3), Error::None);
        assert_eq!(int_root_n(&mut e, &y, 3), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_bit_and(&mut d, &x, &y), Error::None);
        assert_eq!(int_bit_and(&mut e, &x, &y), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_bit_or(&mut d, &x, &y), Error::None);
        assert_eq!(int_bit_or(&mut e, &x, &y), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_bit_xor(&mut d, &x, &y), Error::None);
        assert_eq!(int_bit_xor(&mut e, &x, &y), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_bit_complement(&mut d, &x), Error::None);
        assert_eq!(int_bit_complement(&mut e, &x), Error::None);
        fix_same(&d, &e);

        fix_non_finite(&mut d, kind);
        fix_non_finite(&mut r, kind);
        assert_eq!(int_shrmod(&mut d, Some(&mut r), &x, 70), Error::None);
        assert_eq!(int_shrmod(&mut e, Some(&mut g), &x, 70), Error::None);
        fix_same(&d, &e);
        fix_same(&r, &g);

        fix_non_finite(&mut d, kind);
        assert_eq!(int_shr(&mut d, &x, 70), Error::None);
        assert_eq!(int_shr(&mut e, &x, 70), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_shr_signed(&mut d, &x, 70), Error::None);
        assert_eq!(int_shr_signed(&mut e, &x, 70), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(int_shl(&mut d, &x, 70), Error::None);
        assert_eq!(int_shl(&mut e, &x, 70), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(permutations_with_repetition(&mut d, 5, 30), Error::None);
        assert_eq!(permutations_with_repetition(&mut e, 5, 30), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(permutations_without_repetition(&mut d, 30, 7), Error::None);
        assert_eq!(permutations_without_repetition(&mut e, 30, 7), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(combinations_with_repetition(&mut d, 30, 7), Error::None);
        assert_eq!(combinations_with_repetition(&mut e, 30, 7), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(combinations_without_repetition(&mut d, 30, 7), Error::None);
        assert_eq!(combinations_without_repetition(&mut e, 30, 7), Error::None);
        fix_same(&d, &e);
        fix_non_finite(&mut d, kind);
        assert_eq!(copy_digits(&mut d, &x, 1, 0), Error::None);
        assert_eq!(d.flags, Flags::EMPTY);
        assert_eq!(d.digit[0], x.digit[0]);

        fix_non_finite(&mut d, kind);
        d.flags.insert(Flags::IMMUTABLE);
        let flags = d.flags;
        assert_eq!(int_add(&mut d, &x, &y), Error::Assignment_To_Immutable);
        assert_eq!(
            copy_digits(&mut d, &x, 1, 0),
            Error::Assignment_To_Immutable
        );
        assert_eq!(int_random(&mut d, 64), Error::Assignment_To_Immutable);
        assert_eq!(
            int_shrmod(&mut d, Some(&mut r), &x, 3),
            Error::Assignment_To_Immutable
        );
        assert_eq!(
            combinations_without_repetition(&mut d, 30, 7),
            Error::Assignment_To_Immutable
        );
        assert_eq!(d.flags, flags);
        d.flags.remove(Flags::IMMUTABLE);
        kind += 1;
    }
    return;
}

#[test]
fn test_fix_non_finite_propagates() {
    let mut a = Int::new();
    let mut b = Int::new();
    let _ = nan(&mut a);
    assert_eq!(int_copy(&mut b, &a, false), Error::None);
    assert_eq!(b.flags, Flags::NAN);
    let _ = minus_inf(&mut a);
    assert_eq!(int_abs(&mut b, &a), Error::None);
    assert_eq!(b.flags, Flags::INF);
    assert_eq!(b.sign, Sign::Zero_or_Positive);
    let bcopy = b.clone();
    assert_eq!(int_neg(&mut b, &bcopy), Error::None);
    assert_eq!(b.flags, Flags::INF);
    assert_eq!(b.sign, Sign::Negative);
    let _ = set_i64(&mut b, 5);
    assert_eq!(b.flags, Flags::EMPTY);
    fix_expect(&b, "5");
    return;
}

#[test]
fn test_fix_get_float_non_finite() {
    let mut a = Int::new();
    let _ = nan(&mut a);
    let r = int_get_float(&a);
    assert_eq!(r.1, Error::None);
    assert!(r.0.is_nan());
    let _ = inf(&mut a);
    let r2 = int_get_float(&a);
    assert_eq!(r2.1, Error::None);
    assert_eq!(r2.0, f64::INFINITY);
    let _ = minus_inf(&mut a);
    let r3 = int_get_float(&a);
    assert_eq!(r3.1, Error::None);
    assert_eq!(r3.0, f64::NEG_INFINITY);
    return;
}

#[test]
fn test_fix_itoa_non_finite() {
    let mut a = Int::new();
    let mut buf: [u8; 8] = [0; 8];
    let mut radix = 2i8;
    while radix <= 23 {
        let _ = nan(&mut a);
        let s = int_itoa_string(&a, radix, false);
        assert_eq!(s.1, Error::None);
        assert_eq!(s.0, "NaN");
        let _ = inf(&mut a);
        let s = int_itoa_string(&a, radix, false);
        assert_eq!(s.1, Error::None);
        assert_eq!(s.0, "+Inf");
        let _ = minus_inf(&mut a);
        let s = int_itoa_string(&a, radix, false);
        assert_eq!(s.1, Error::None);
        assert_eq!(s.0, "-Inf");
        radix += 1;
    }
    radix = 24;
    while radix <= 64 {
        let mut kind = 0usize;
        while kind < 3 {
            fix_non_finite(&mut a, kind);
            assert_eq!(int_itoa_string(&a, radix, false).1, Error::Invalid_Argument);
            assert_eq!(radix_size(&a, radix, false).1, Error::Invalid_Argument);
            assert_eq!(
                int_itoa_raw(&a, radix, &mut buf, 8, false).1,
                Error::Invalid_Argument
            );
            kind += 1;
        }
        radix += 1;
    }
    let _ = minus_inf(&mut a);
    let size = radix_size(&a, 10, true);
    assert_eq!(size, (5, Error::None));
    let written = int_itoa_raw(&a, 10, &mut buf, -1, true);
    assert_eq!(written, (5, Error::None));
    assert_eq!(&buf[0..4], b"-Inf");
    assert_eq!(buf[4], 0);
    assert_eq!(
        int_itoa_raw(&a, 10, &mut buf[0..4], 4, true).1,
        Error::Buffer_Overflow
    );
    assert_eq!(
        int_itoa_raw(&a, 10, &mut buf[0..4], -1, true).1,
        Error::Buffer_Overflow
    );
    let cs = int_itoa_cstring(&a, 10);
    assert_eq!(cs, ("-Inf".to_string(), Error::None));
    let _ = nan(&mut a);
    assert_eq!(radix_size(&a, 16, false), (3, Error::None));
    let w = int_itoa_raw(&a, 0, &mut buf, -1, false);
    assert_eq!(w.1, Error::None);
    let text = match String::from_utf8(buf[0..w.0].to_vec()) {
        Ok(v) => v,
        Err(_) => panic!("invalid UTF-8"),
    };
    assert_eq!(text, "NaN");
    return;
}

#[test]
fn test_fix_atoi_non_finite() {
    let mut a = Int::new();
    let mut n = 0isize;
    let mut radix = 2i8;
    while radix <= 23 {
        assert_eq!(int_atoi(&mut a, "NaN", radix, Some(&mut n)), Error::None);
        assert_eq!(a.flags, Flags::NAN);
        assert_eq!(n, 3);
        assert_eq!(int_atoi(&mut a, "+Inf", radix, Some(&mut n)), Error::None);
        assert_eq!(a.flags, Flags::INF);
        assert_eq!(a.sign, Sign::Zero_or_Positive);
        assert_eq!(n, 4);
        assert_eq!(int_atoi(&mut a, "-Inf", radix, Some(&mut n)), Error::None);
        assert_eq!(a.flags, Flags::INF);
        assert_eq!(a.sign, Sign::Negative);
        assert_eq!(n, 4);
        let mut kind = 0usize;
        while kind < 3 {
            fix_non_finite(&mut a, kind);
            let s = int_itoa_string(&a, radix, false).0;
            let flags = a.flags;
            let sign = a.sign;
            assert_eq!(int_atoi(&mut a, &s, radix, None), Error::None);
            assert_eq!(a.flags, flags);
            assert_eq!(a.sign, sign);
            kind += 1;
        }
        radix += 1;
    }
    assert_eq!(
        int_atoi(&mut a, "NaN \n", 10, Some(&mut n)),
        Error::Trailing_Whitespace
    );
    assert_eq!(a.flags, Flags::NAN);
    assert_eq!(n, 3);
    assert_eq!(
        int_atoi(&mut a, "+Infinity", 10, Some(&mut n)),
        Error::Invalid_Character
    );
    assert_eq!(a.flags, Flags::INF);
    assert_eq!(n, 4);
    assert_eq!(
        int_atoi(&mut a, "nan", 10, Some(&mut n)),
        Error::Invalid_Character
    );
    assert_eq!(a.flags, Flags::EMPTY);
    assert_eq!(n, 0);
    assert_eq!(
        int_atoi(&mut a, "Inf", 10, Some(&mut n)),
        Error::Invalid_Character
    );
    assert_eq!(a.flags, Flags::EMPTY);
    assert_eq!(n, 0);
    assert_eq!(
        int_atoi(&mut a, "-inf", 10, Some(&mut n)),
        Error::Invalid_Character
    );
    assert_eq!(a.flags, Flags::EMPTY);
    assert_eq!(n, 0);
    assert_eq!(int_atoi(&mut a, "-Inf", 19, Some(&mut n)), Error::None);
    assert_eq!(a.flags, Flags::INF);
    assert_eq!(a.sign, Sign::Negative);
    assert_eq!(int_atoi(&mut a, "NaN", 24, Some(&mut n)), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "13511");
    assert_eq!(int_atoi(&mut a, "NaN", 36, Some(&mut n)), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "30191");
    assert_eq!(int_atoi(&mut a, "-Inf", 36, Some(&mut n)), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    fix_expect(&a, "-24171");
    assert_eq!(int_atoi(&mut a, "+Inf", 64, Some(&mut n)), Error::None);
    assert_eq!(a.flags, Flags::EMPTY);
    assert_eq!(n, 4);
    fix_expect(&a, "16329833");
    return;
}

#[test]
fn test_fix_bit_length() {
    assert_eq!(bit_length(0i32), 0);
    assert_eq!(bit_length(1i32), 1);
    assert_eq!(bit_length(255i32), 8);
    assert_eq!(bit_length(256i32), 9);
    assert_eq!(
        bit_length(isize::MAX),
        (8 * std::mem::size_of::<isize>() - 1) as isize
    );
    assert_eq!(bit_length(u64::MAX), 64);
    assert_eq!(bit_length(0x80u8), 8);
    return;
}

fn fix_expect_equal(got: &Int, expected: &Int) {
    let r = int_equals(got, expected);
    assert_eq!(r.1, Error::None);
    assert!(r.0);
    return;
}

#[test]
fn test_fix_allocator_argument_used() {
    const DECIMAL: &str = "123456789012345678901234567890123456789012345678901234567890123456789";
    let mut a = Int::new();
    assert_eq!(int_atoi(&mut a, DECIMAL, 10, None), Error::None);
    let mut r = Rat::default();
    assert_eq!(rat_set_frac_digit(&mut r, 7, 3), Error::None);
    let mut mod_ = Int::new();
    let mut incr = Int::new();
    let mut decr = Int::new();
    let mut sqr = Int::new();
    let mut perm = Int::new();
    let mut comb_with = Int::new();
    let mut comb_without = Int::new();
    let mut py_big = Int::new();
    let mut py_little = Int::new();
    let mut r_sqr = Rat::default();
    let py_bytes: [u8; 10] = [0xff, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0, 0x11];
    let mut buf: [u8; 128] = [0; 128];
    assert_eq!(internal_int_mod_bits(&mut mod_, &a, 100), Error::None);
    assert_eq!(internal_int_incr(&mut incr), Error::None);
    assert_eq!(internal_int_decr(&mut decr), Error::None);
    let lg = internal_int_log(&a, 7);
    let plog = _private_int_log(&a, 7);
    assert_eq!(int_sqr(&mut sqr, &a), Error::None);
    assert_eq!(rat_sqr(&mut r_sqr, &r), Error::None);
    assert_eq!(
        permutations_without_repetition(&mut perm, 30, 10),
        Error::None
    );
    assert_eq!(
        combinations_with_repetition(&mut comb_with, 30, 10),
        Error::None
    );
    assert_eq!(
        combinations_without_repetition(&mut comb_without, 60, 30),
        Error::None
    );
    assert_eq!(
        int_from_bytes_big_python(&mut py_big, &py_bytes, true),
        Error::None
    );
    assert_eq!(
        int_from_bytes_little_python(&mut py_little, &py_bytes, true),
        Error::None
    );
    let written = int_itoa_raw(&a, 10, &mut buf, -1, false);

    let mut ref_ = Int::new();
    assert_eq!(int_mod_bits(&mut ref_, &a, 100), Error::None);
    fix_expect_equal(&mod_, &ref_);
    fix_expect(&incr, "1");
    fix_expect(&decr, "-1");
    let ref_log = int_log(&a, 7);
    assert_eq!(ref_log.1, Error::None);
    assert_eq!(lg.1, Error::None);
    assert_eq!(lg.0, ref_log.0);
    assert_eq!(plog.1, Error::None);
    assert_eq!(plog.0, ref_log.0);
    assert_eq!(int_mul(&mut ref_, &a, &a), Error::None);
    fix_expect_equal(&sqr, &ref_);
    fix_expect(&r_sqr.a, "49");
    fix_expect(&r_sqr.b, "9");
    fix_expect(&perm, "109027350432000");
    fix_expect(&comb_with, "635745396");
    fix_expect(&comb_without, "118264581564861424");
    assert_eq!(
        int_atoi(&mut ref_, "-EDCBA9876543210FEF", 16, None),
        Error::None
    );
    fix_expect_equal(&py_big, &ref_);
    assert_eq!(
        int_atoi(&mut ref_, "11F0DEBC9A78563412FF", 16, None),
        Error::None
    );
    fix_expect_equal(&py_little, &ref_);
    assert_eq!(written.1, Error::None);
    let text = match String::from_utf8(buf[0..written.0].to_vec()) {
        Ok(v) => v,
        Err(_) => panic!("invalid UTF-8"),
    };
    assert_eq!(text, DECIMAL);
    return;
}
