use crate::big_test_util::*;
use crate::common::*;
use crate::int::*;
use crate::logical::*;
use crate::prime::*;
use crate::private::*;
use crate::radix::*;
use crate::rat::*;

fn reg_set(a: &mut Int, value: &str, radix: i8) {
    assert_eq!(int_atoi(a, value, radix, None), Error::None);
    return;
}

fn reg_pow2(a: &mut Int, power: isize, delta: i64) {
    assert_eq!(power_of_two(a, power), Error::None);
    let mut d = Int::new();
    assert_eq!(int_set_from_integer(&mut d, delta, false), Error::None);
    let acopy = a.clone();
    assert_eq!(int_add(a, &acopy, &d), Error::None);
    return;
}

fn reg_ones(a: &mut Int, limbs: isize) {
    reg_pow2(a, limbs * _DIGIT_BITS as isize, -1);
    return;
}

fn reg_valid(got: &Int) -> bool {
    return valid_int(got);
}

fn reg_expect(got: &Int, expected: &str, radix: i8) {
    if !reg_valid(got) {
        panic!(
            "invalid Int (used={} len={} sign={:?})",
            got.used,
            got.digit.len(),
            got.sign
        );
    }
    let s = int_itoa_string(got, radix, false);
    assert_eq!(s.1, Error::None);
    assert_eq!(s.0, expected);
    return;
}

fn reg_expect_i64(got: &Int, expected: i64) {
    if !reg_valid(got) {
        panic!(
            "invalid Int (used={} len={} sign={:?})",
            got.used,
            got.digit.len(),
            got.sign
        );
    }
    assert_eq!(get_i64(got), (expected, Error::None));
    return;
}

fn reg_rat_set(r: &mut Rat, num: &str, den: &str, radix: i8) {
    let mut n = Int::new();
    let mut d = Int::new();
    reg_set(&mut n, num, radix);
    reg_set(&mut d, den, radix);
    assert_eq!(rat_set_frac_int(r, &n, &d), Error::None);
    return;
}

fn reg_rat_expect(r: &Rat, num: &str, den: &str, radix: i8) {
    reg_expect(&r.a, num, radix);
    reg_expect(&r.b, den, radix);
    return;
}

#[test]
fn test_regression_halve_double() {
    let mut a = Int::new();
    let mut x = Int::new();
    let halve_cases: [(&str, &str); 3] = [
        ("-3", "-1"),
        ("-1", "0"),
        (
            "-1361129467683753853853498429727072845829",
            "-680564733841876926926749214863536422914",
        ),
    ];
    let mut i = 0usize;
    while i < halve_cases.len() {
        reg_set(&mut a, halve_cases[i].0, 10);
        assert_eq!(int_halve(&mut x, &a), Error::None);
        reg_expect(&x, halve_cases[i].1, 10);
        i += 1;
    }
    let double_cases: [(&str, &str); 3] = [
        ("9223372036854775807", "18446744073709551614"),
        (
            "-784637716923335095479473677900958302012794430558004314112",
            "-1569275433846670190958947355801916604025588861116008628224",
        ),
        ("0", "0"),
    ];
    i = 0;
    while i < double_cases.len() {
        reg_set(&mut a, double_cases[i].0, 10);
        assert_eq!(int_double(&mut x, &a), Error::None);
        reg_expect(&x, double_cases[i].1, 10);
        i += 1;
    }
    return;
}

#[test]
fn test_regression_divmod_signs() {
    let mut n = Int::new();
    let mut d = Int::new();
    let mut q = Int::new();
    let mut r = Int::new();
    let mut x = Int::new();
    let cases: [(i64, i64, i64, i64, i64); 7] = [
        (7, 2, 3, 1, 1),
        (-7, 2, -3, -1, 1),
        (7, -2, -3, 1, -1),
        (-7, -2, 3, -1, -1),
        (1, 7, 0, 1, 1),
        (-1, 7, 0, -1, 6),
        (-6, 3, -2, 0, 0),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let _ = int_set_from_integer(&mut n, cases[i].0, false);
        let _ = int_set_from_integer(&mut d, cases[i].1, false);
        assert_eq!(int_divmod(Some(&mut q), Some(&mut r), &n, &d), Error::None);
        reg_expect_i64(&q, cases[i].2);
        reg_expect_i64(&r, cases[i].3);
        assert_eq!(int_div(&mut x, &n, &d), Error::None);
        reg_expect_i64(&x, cases[i].2);
        assert_eq!(int_mod(&mut x, &n, &d), Error::None);
        reg_expect_i64(&x, cases[i].4);
        i += 1;
    }
    let _ = set_i64(&mut n, 5);
    let _ = set_i64(&mut d, 0);
    assert_eq!(int_div(&mut x, &n, &d), Error::Division_by_Zero);
    assert_eq!(
        int_divmod(Some(&mut q), Some(&mut r), &n, &d),
        Error::Division_by_Zero
    );
    assert_eq!(int_mod(&mut x, &n, &d), Error::Division_by_Zero);
    assert_eq!(int_divmod_digit(&mut q, &n, 0).1, Error::Division_by_Zero);
    assert_eq!(int_div_digit(&mut q, &n, 0), Error::Division_by_Zero);
    return;
}

#[test]
fn test_regression_divmod_digit() {
    let mut n = Int::new();
    let mut q = Int::new();
    reg_pow2(&mut n, 200, 12345);
    let cases: [(DIGIT, &str, DIGIT); 4] = [
        (
            18446744073709551615,
            "87112285931760246651346265985402307346688",
            12601,
        ),
        (
            3,
            "535646014752996758513987364113720867507400997927597611771240",
            1,
        ),
        (
            4611686018427387905,
            "348449143727040986510937734284216325128191",
            4611686018427383866,
        ),
        (
            9223372036854775809,
            "174224571863520493274358333073586743412736",
            10297,
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let r = int_divmod_digit(&mut q, &n, cases[i].0);
        assert_eq!(r.1, Error::None);
        assert_eq!(r.0, cases[i].2);
        reg_expect(&q, cases[i].1, 10);
        i += 1;
    }
    let r = int_mod_digit(&n, 999999999999999989);
    assert_eq!(r, (364873406942469900, Error::None));
    let _ = set_i64(&mut n, -7);
    let r2 = int_divmod_digit(&mut q, &n, 2);
    assert_eq!(r2, (1, Error::None));
    reg_expect_i64(&q, -3);
    let r3 = int_divmod_digit(&mut q, &n, 1);
    assert_eq!(r3, (0, Error::None));
    reg_expect_i64(&q, -7);
    return;
}

#[test]
fn test_regression_mod_bits() {
    let mut a = Int::new();
    let mut x = Int::new();
    reg_set(&mut a, "-1361129467683753853853498429727072845829", 10);
    assert_eq!(int_mod_bits(&mut x, &a, 64), Error::None);
    reg_expect_i64(&x, -5);
    assert_eq!(int_mod_bits(&mut x, &a, 0), Error::None);
    reg_expect_i64(&x, 0);
    assert_eq!(int_mod_bits(&mut x, &a, -1), Error::Invalid_Argument);
    reg_set(&mut a, "1361129467683753853853498429727072845829", 10);
    assert_eq!(int_mod_bits(&mut x, &a, 130), Error::None);
    reg_expect_i64(&x, 5);
    assert_eq!(int_mod_bits(&mut x, &a, 131), Error::None);
    reg_expect(&x, "1361129467683753853853498429727072845829", 10);
    assert_eq!(int_mod_bits(&mut x, &a, 1000), Error::None);
    reg_expect(&x, "1361129467683753853853498429727072845829", 10);
    let acopy = a.clone();
    assert_eq!(int_mod_bits(&mut a, &acopy, 126), Error::None);
    reg_expect_i64(&a, 5);
    return;
}

#[test]
fn test_regression_gcd_lcm() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut g = Int::new();
    let mut l = Int::new();
    let cases: [(&str, &str, &str, &str); 9] = [
        ("-12", "18", "6", "36"),
        ("0", "-5", "5", "0"),
        ("0", "0", "0", "0"),
        ("-4", "6", "2", "12"),
        ("-4", "-6", "2", "12"),
        ("1361129467683753853853498429727072845824", "3541774862152233910272", "1180591620717411303424", "4083388403051261561560495289181218537472"),
        ("359579325206583560961765665172189099052367214309267232255589801", "222232244629420445529739893461909967206666939096499764990979600", "1", "79910120562991407400855037269648455626959263786477851492702924332928417391045244352241316094168328827198660591058442759059600"),
        ("6633067786283024899705737090835023421818660167907645618803248257159274560655335829", "4099461341604932936193880503401671848181392391546236121189611031211377545485768400", "18446744073709551629", ""),
        ("1606938044258990275541962092341162602522202993782792835313721", "999999999999999989", "1", ""),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_set(&mut a, cases[i].0, 10);
        reg_set(&mut b, cases[i].1, 10);
        assert_eq!(int_gcd(&mut g, &a, &b), Error::None);
        reg_expect(&g, cases[i].2, 10);
        if cases[i].3 != "" {
            assert_eq!(int_lcm(&mut l, &a, &b), Error::None);
            reg_expect(&l, cases[i].3, 10);
            assert_eq!(int_gcd_lcm(Some(&mut g), Some(&mut l), &a, &b), Error::None);
            reg_expect(&g, cases[i].2, 10);
            reg_expect(&l, cases[i].3, 10);
        }
        i += 1;
    }
    reg_pow2(&mut a, 189, -1);
    reg_pow2(&mut b, 126, -1);
    assert_eq!(int_gcd_lcm(Some(&mut g), Some(&mut l), &a, &b), Error::None);
    reg_expect(&g, "9223372036854775807", 10);
    reg_expect(
        &l,
        "7237005577332262214757824279966329336308847719503493554469670059015720140799",
        10,
    );
    let _ = set_i64(&mut a, -12);
    let _ = set_i64(&mut b, 18);
    let acopy = a.clone();
    assert_eq!(int_gcd(&mut a, &acopy, &b), Error::None);
    reg_expect_i64(&a, 6);
    let _ = set_i64(&mut a, -4);
    let _ = set_i64(&mut b, 6);
    let acopy = a.clone();
    let bcopy = b.clone();
    assert_eq!(
        int_gcd_lcm(Some(&mut a), Some(&mut b), &acopy, &bcopy),
        Error::None
    );
    reg_expect_i64(&a, 2);
    reg_expect_i64(&b, 12);
    let _ = set_i64(&mut a, 6);
    let _ = set_i64(&mut b, -4);
    let acopy = a.clone();
    let bcopy = b.clone();
    assert_eq!(
        int_gcd_lcm(Some(&mut b), Some(&mut a), &acopy, &bcopy),
        Error::None
    );
    reg_expect_i64(&b, 2);
    reg_expect_i64(&a, 12);
    let _ = set_i64(&mut a, 4);
    let _ = set_i64(&mut b, 6);
    let acopy = a.clone();
    let bcopy = b.clone();
    assert_eq!(int_lcm(&mut b, &acopy, &bcopy), Error::None);
    reg_expect_i64(&b, 12);
    let _ = set_i64(&mut a, -7);
    let acopy = a.clone();
    assert_eq!(
        int_gcd_lcm(Some(&mut g), Some(&mut l), &acopy, &acopy),
        Error::None
    );
    reg_expect_i64(&g, 7);
    reg_expect_i64(&l, 7);
    assert_eq!(int_lcm(&mut a, &acopy, &acopy), Error::None);
    reg_expect_i64(&a, 7);
    let u64_cases: [(u64, u64, u64); 4] = [
        (u64::MAX, 1u64 << 63, 1),
        (u64::MAX - 1, (1u64 << 63) + 2, 2),
        (0xFFFFFFFF00000000, u64::MAX - (1u64 << 33) + 1, 4294967296),
        (0, 0, 0),
    ];
    let mut ui = 0usize;
    while ui < u64_cases.len() {
        assert_eq!(
            _private_gcd_u64(u64_cases[ui].0, u64_cases[ui].1),
            u64_cases[ui].2
        );
        ui += 1;
    }
    return;
}

#[test]
fn test_regression_factorial_choose() {
    let mut x = Int::new();
    let cases: [(isize, &str); 5] = [
        (0, "1"),
        (1, "1"),
        (20, "2432902008176640000"),
        (25, "15511210043330985984000000"),
        (35, "10333147966386144929666651337523200000000"),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        assert_eq!(factorial(&mut x, cases[i].0), Error::None);
        reg_expect(&x, cases[i].1, 10);
        assert_eq!(
            _private_int_factorial_binary_split(&mut x, cases[i].0),
            Error::None
        );
        reg_expect(&x, cases[i].1, 10);
        i += 1;
    }
    assert_eq!(factorial(&mut x, -1), Error::Invalid_Argument);
    assert_eq!(
        factorial(&mut x, (FACTORIAL_MAX_N + 1) as isize),
        Error::Invalid_Argument
    );
    let choose_cases: [(isize, isize, &str); 3] = [
        (100, 30, "29372339821610944823963760"),
        (5, 0, "1"),
        (5, 5, "1"),
    ];
    i = 0;
    while i < choose_cases.len() {
        assert_eq!(
            choose(&mut x, choose_cases[i].0, choose_cases[i].1),
            Error::None
        );
        reg_expect(&x, choose_cases[i].2, 10);
        i += 1;
    }
    assert_eq!(choose(&mut x, -1, 0), Error::Invalid_Argument);
    return;
}

#[test]
fn test_regression_modular() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut m = Int::new();
    let mut x = Int::new();
    let _ = set_i64(&mut a, -4);
    let _ = set_i64(&mut b, -5);
    let _ = set_i64(&mut m, 7);
    assert_eq!(int_addmod(&mut x, &a, &b, &m), Error::None);
    reg_expect_i64(&x, 5);
    let _ = set_i64(&mut a, 4);
    let _ = set_i64(&mut b, 5);
    let _ = set_i64(&mut m, -7);
    assert_eq!(int_submod(&mut x, &a, &b, &m), Error::None);
    reg_expect_i64(&x, -1);
    let _ = set_i64(&mut a, -5);
    let _ = set_i64(&mut b, 7);
    let _ = set_i64(&mut m, 3);
    assert_eq!(int_mulmod(&mut x, &a, &b, &m), Error::None);
    reg_expect_i64(&x, 1);
    let _ = set_i64(&mut a, -3);
    let _ = set_i64(&mut m, 5);
    assert_eq!(int_sqrmod(&mut x, &a, &m), Error::None);
    reg_expect_i64(&x, 4);
    let _ = set_i64(&mut a, -3);
    let _ = set_i64(&mut b, 5);
    let _ = set_i64(&mut m, 7);
    let acopy = a.clone();
    assert_eq!(int_addmod(&mut a, &acopy, &b, &m), Error::None);
    reg_expect_i64(&a, 2);
    let _ = set_i64(&mut a, -3);
    let _ = set_i64(&mut m, 0);
    assert_eq!(int_addmod(&mut x, &a, &b, &m), Error::Division_by_Zero);
    return;
}

#[test]
fn test_regression_add_sub() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut x = Int::new();
    let sub_cases: [(&str, DIGIT, &str); 4] = [
        ("0", 5, "-5"),
        ("3", 5, "-2"),
        ("5", 5, "0"),
        ("9223372036854775808", 1, "9223372036854775807"),
    ];
    let mut i = 0usize;
    while i < sub_cases.len() {
        reg_set(&mut a, sub_cases[i].0, 10);
        assert_eq!(int_sub_digit(&mut x, &a, sub_cases[i].1), Error::None);
        reg_expect(&x, sub_cases[i].2, 10);
        i += 1;
    }
    let add_cases: [(&str, DIGIT, &str); 3] = [
        ("9223372036854775807", 1, "9223372036854775808"),
        ("-3", 5, "2"),
        ("0", 0, "0"),
    ];
    i = 0;
    while i < add_cases.len() {
        reg_set(&mut a, add_cases[i].0, 10);
        assert_eq!(int_add_digit(&mut x, &a, add_cases[i].1), Error::None);
        reg_expect(&x, add_cases[i].2, 10);
        i += 1;
    }
    let decr_cases: [(&str, &str); 3] = [
        ("0", "-1"),
        ("1", "0"),
        ("-9223372036854775807", "-9223372036854775808"),
    ];
    i = 0;
    while i < decr_cases.len() {
        reg_set(&mut a, decr_cases[i].0, 10);
        assert_eq!(internal_decr(&mut a), Error::None);
        reg_expect(&a, decr_cases[i].1, 10);
        i += 1;
    }
    reg_set(&mut a, "9223372036854775807", 10);
    assert_eq!(internal_incr(&mut a), Error::None);
    reg_expect(&a, "9223372036854775808", 10);
    let _ = set_i64(&mut a, 5);
    let _ = set_i64(&mut b, -5);
    assert_eq!(int_add(&mut x, &a, &b), Error::None);
    reg_expect_i64(&x, 0);
    let _ = set_i64(&mut a, -5);
    let acopy = a.clone();
    assert_eq!(int_sub(&mut x, &acopy, &acopy), Error::None);
    reg_expect_i64(&x, 0);
    let _ = set_i64(&mut a, 5);
    let acopy = a.clone();
    assert_eq!(int_add(&mut a, &acopy, &acopy), Error::None);
    reg_expect_i64(&a, 10);
    return;
}

#[test]
fn test_regression_mul_sqr() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut c = Int::new();
    let mut e = Int::new();
    reg_set(&mut a, "-85070591730234615865843651857942052871", 10);
    let _ = set_i64(&mut b, -3);
    assert_eq!(internal_int_mul(&mut c, &a, &b), Error::None);
    reg_expect(&c, "255211775190703847597530955573826158613", 10);
    reg_set(
        &mut a,
        "784637716923335095479473677900958302012794430558004314111",
        10,
    );
    assert_eq!(int_sqr(&mut c, &a), Error::None);
    reg_expect(&c, "615656346818663737691860001564743965704370926101022604185122809007492732488684968447545993628551218026487553720321", 10);
    let _ = set_i64(&mut a, -7);
    let _ = set_i64(&mut b, 0);
    assert_eq!(int_mul(&mut c, &a, &b), Error::None);
    reg_expect_i64(&c, 0);
    assert_eq!(int_mul_digit(&mut c, &a, 0), Error::None);
    reg_expect_i64(&c, 0);
    assert_eq!(int_mul_digit(&mut c, &a, 1u64 << 62), Error::None);
    reg_expect(&c, "-32281802128991715328", 10);
    reg_ones(&mut a, 4);
    assert_eq!(_private_int_mul_comba(&mut c, &a, &a, 8), Error::None);
    reg_expect(&c, "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFE000000000000000000000000000000000000000000000000000000000000001", 16);
    reg_ones(&mut a, 1);
    assert_eq!(_private_int_sqr_comba(&mut c, &a), Error::None);
    reg_expect(&c, "3FFFFFFFFFFFFFFF0000000000000001", 16);
    reg_ones(&mut a, 3);
    assert_eq!(clear(&mut c, false), Error::None);
    assert_eq!(_private_int_mul_high(&mut c, &a, &a, 3), Error::None);
    reg_expect(&c, "3FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFD000000000000000400000000000000000000000000000000000000000000000", 16);
    reg_ones(&mut a, 5);
    assert_eq!(clear(&mut c, false), Error::None);
    assert_eq!(_private_int_mul_high(&mut c, &a, &a, 4), Error::None);
    reg_expect(&c, "3FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFD0000000000000005000000000000000000000000000000000000000000000000000000000000000", 16);
    reg_ones(&mut a, 10);
    reg_ones(&mut b, 9);
    assert_eq!(_private_int_mul(&mut c, &a, &b, 12), Error::None);
    reg_expect(&c, "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFBFFFFFFFFFFFFFFF8000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001", 16);
    let shapes: [[isize; 2]; 3] = [[160, 400], [350, 351], [400, 400]];
    let mut si = 0usize;
    while si < shapes.len() {
        let s0 = shapes[si][0];
        let s1 = shapes[si][1];
        reg_ones(&mut a, s0);
        reg_ones(&mut b, s1);
        if s0 == s1 {
            assert_eq!(int_sqr(&mut c, &a), Error::None);
        } else {
            assert_eq!(int_mul(&mut c, &a, &b), Error::None);
        }
        reg_pow2(&mut e, (s0 + s1) * _DIGIT_BITS as isize, 1);
        reg_pow2(&mut b, s0 * _DIGIT_BITS as isize, 0);
        let ecopy = e.clone();
        assert_eq!(int_sub(&mut e, &ecopy, &b), Error::None);
        reg_pow2(&mut b, s1 * _DIGIT_BITS as isize, 0);
        let ecopy = e.clone();
        assert_eq!(int_sub(&mut e, &ecopy, &b), Error::None);
        let cmp = int_compare(&c, &e);
        assert_eq!(cmp.1, Error::None);
        assert_eq!(cmp.0, 0, "(2^(63*{}) - 1) * (2^(63*{}) - 1)", s0, s1);
        assert!(reg_valid(&c));
        si += 1;
    }
    return;
}

#[test]
fn test_regression_div_3() {
    let mut a = Int::new();
    let mut q = Int::new();
    let _ = set_i64(&mut a, -7);
    let r = _private_int_div_3(&mut q, &a);
    assert_eq!(r, (1, Error::None));
    reg_expect_i64(&q, -2);
    let _ = set_i64(&mut a, -2);
    let r2 = _private_int_div_3(&mut q, &a);
    assert_eq!(r2, (2, Error::None));
    reg_expect_i64(&q, 0);
    return;
}

#[test]
fn test_regression_compare() {
    let mut a = Int::new();
    let mut b = Int::new();
    let digit_cases: [(&str, DIGIT, isize); 5] = [
        ("-5", 5, -1),
        ("0", 0, 0),
        ("9223372036854775807", _MASK, 0),
        ("9223372036854775808", 5, 1),
        ("3", 5, -1),
    ];
    let mut i = 0usize;
    while i < digit_cases.len() {
        reg_set(&mut a, digit_cases[i].0, 10);
        let cmp = int_compare_digit(&a, digit_cases[i].1);
        assert_eq!(cmp.1, Error::None);
        assert_eq!(cmp.0, digit_cases[i].2);
        i += 1;
    }
    let _ = set_i64(&mut a, 5);
    assert_eq!(int_less_than_or_equal_digit(&a, 5), (true, Error::None));
    let _ = set_i64(&mut a, -5);
    assert_eq!(int_greater_than_or_equal_digit(&a, 0), (false, Error::None));
    let _ = set_i64(&mut a, 6);
    assert_eq!(int_greater_than_digit(&a, 5), (true, Error::None));
    let _ = set_i64(&mut a, -5);
    assert_eq!(int_equals_digit(&a, 5), (false, Error::None));
    reg_pow2(&mut a, 126, 0);
    let acopy = a.clone();
    assert_eq!(int_neg(&mut a, &acopy), Error::None);
    reg_pow2(&mut b, 126, 0);
    let cmp = int_compare(&a, &b);
    assert_eq!(cmp.0, -1);
    reg_pow2(&mut b, 126, 1);
    let bcopy = b.clone();
    assert_eq!(int_neg(&mut b, &bcopy), Error::None);
    assert_eq!(int_compare(&a, &b).0, 1);
    let _ = set_i64(&mut a, -5);
    let _ = set_i64(&mut b, 3);
    assert_eq!(int_compare_magnitude(&a, &b).0, 1);
    reg_pow2(&mut a, 63, 0);
    assert_eq!(int_compare_digit(&a, (1u64 << 63) - 1).0, 1);
    let _ = set_i64(&mut a, -1);
    let _ = set_i64(&mut b, 0);
    assert_eq!(int_less_than(&a, &b).0, true);
    let _ = set_i64(&mut a, -5);
    let _ = set_i64(&mut b, 5);
    assert_eq!(int_greater_than_or_equal_abs(&a, &b).0, true);
    assert_eq!(int_equals_abs(&a, &b).0, true);
    return;
}

#[test]
fn test_regression_sqrt_is_square() {
    let mut a = Int::new();
    let mut x = Int::new();
    let cases: [(&str, &str); 4] = [
        (
            "6277101735386680763835789423207666416102355444464034512895",
            "79228162514264337593543950335",
        ),
        (
            "85070591730234615865843651857942052863",
            "9223372036854775807",
        ),
        (
            "85070591730234615884290395931651604480",
            "9223372036854775808",
        ),
        (
            "99999999999999999999999999999999999999",
            "9999999999999999999",
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_set(&mut a, cases[i].0, 10);
        assert_eq!(int_sqrt(&mut x, &a), Error::None);
        reg_expect(&x, cases[i].1, 10);
        i += 1;
    }
    let _ = set_i64(&mut a, -1);
    assert_eq!(int_sqrt(&mut x, &a), Error::Invalid_Argument);
    let sq_cases: [(&str, bool); 4] = [
        ("85070591730234615884290395931651604481", true),
        ("85070591730234615884290395931651604480", false),
        ("18446744082299486209", true),
        ("-4", false),
    ];
    i = 0;
    while i < sq_cases.len() {
        reg_set(&mut a, sq_cases[i].0, 10);
        let sq = int_is_square(&a);
        assert_eq!(sq.1, Error::None);
        assert_eq!(sq.0, sq_cases[i].1, "is_square({})", sq_cases[i].0);
        i += 1;
    }
    return;
}

#[test]
fn test_regression_pow_log() {
    let mut a = Int::new();
    let mut x = Int::new();
    let pow_cases: [(i64, isize, &str); 5] = [
        (2, 100, "1267650600228229401496703205376"),
        (0, 0, "1"),
        (-3, 41, "-36472996377170786403"),
        (-2, 63, "-9223372036854775808"),
        (3, 40, "12157665459056928801"),
    ];
    let mut i = 0usize;
    while i < pow_cases.len() {
        let _ = int_set_from_integer(&mut a, pow_cases[i].0, false);
        assert_eq!(int_pow(&mut x, &a, pow_cases[i].1), Error::None);
        reg_expect(&x, pow_cases[i].2, 10);
        assert_eq!(
            int_pow_int(&mut x, pow_cases[i].0 as isize, pow_cases[i].1),
            Error::None
        );
        reg_expect(&x, pow_cases[i].2, 10);
        i += 1;
    }
    let _ = set_i64(&mut a, 0);
    assert_eq!(int_pow(&mut x, &a, -1), Error::Math_Domain_Error);
    let log_cases: [(&str, DIGIT, isize); 11] = [
        ("1000", 10, 3),
        ("1000000000000000000", 10, 18),
        ("999999999999999999", 10, 17),
        ("12157665459056928801", 3, 40),
        ("12157665459056928800", 3, 39),
        ("85070591730234615865843651857942052864", 7, 44),
        ("15286700631942576193765185769276826401", 7, 44),
        ("15286700631942576193765185769276826400", 7, 43),
        ("85070591730234615865843651857942052864", 8, 42),
        ("85070591730234615865843651857942052863", 8, 41),
        ("9223372036854775808", 4611686018427387904, 1),
    ];
    i = 0;
    while i < log_cases.len() {
        reg_set(&mut a, log_cases[i].0, 10);
        let l = int_log(&a, log_cases[i].1);
        assert_eq!(l.1, Error::None);
        assert_eq!(
            l.0, log_cases[i].2,
            "log({}, {})",
            log_cases[i].0, log_cases[i].1
        );
        i += 1;
    }
    let _ = set_i64(&mut a, 0);
    let l = int_log(&a, 10);
    assert_eq!(l.1, Error::Math_Domain_Error);
    assert_eq!(l.0, -1);
    let _ = set_i64(&mut a, 5);
    assert_eq!(int_log(&a, 1).1, Error::Invalid_Argument);
    let digit_log_cases: [(DIGIT, DIGIT, isize); 5] = [
        (1000, 10, 3),
        (1u64 << 62, 2, 62),
        (1000000000000000000, 10, 18),
        (999999999999999999, 10, 17),
        (1, 7, 0),
    ];
    i = 0;
    while i < digit_log_cases.len() {
        let l = digit_log(digit_log_cases[i].0, digit_log_cases[i].1);
        assert_eq!(l.1, Error::None);
        assert_eq!(l.0, digit_log_cases[i].2);
        i += 1;
    }
    reg_set(&mut a, "265613988875874769338781322035779626829233452653394495974574961739092490901302182994384699044001", 10);
    let l = _private_int_log(&a, 3);
    assert_eq!(l, (200, Error::None));
    let acopy = a.clone();
    assert_eq!(
        int_sub(&mut a, &acopy, &{
            let mut one = Int::new();
            let _ = int_set_from_integer(&mut one, 1i32, false);
            one
        }),
        Error::None
    );
    assert_eq!(_private_int_log(&a, 3).0, 199);
    assert_eq!(add_digit_assign(&mut a, 2), Error::None);
    assert_eq!(_private_int_log(&a, 3).0, 200);
    reg_set(
        &mut a,
        "7FFFFFFFFFFFFFF6000000000000004FFFFFFFFFFFFFFEC0000000000000027FFFFFFFFFFFFFFE0",
        16,
    );
    let l = _private_int_log(&a, _MASK - 1);
    assert_eq!(l, (5, Error::None));
    let acopy = a.clone();
    assert_eq!(
        int_sub(&mut a, &acopy, &{
            let mut one = Int::new();
            let _ = int_set_from_integer(&mut one, 1i32, false);
            one
        }),
        Error::None
    );
    assert_eq!(_private_int_log(&a, _MASK - 1).0, 4);
    return;
}

#[test]
fn test_regression_predicates() {
    let mut a = Int::new();
    assert!(!int_is_initialized(&Int::new()));
    let _ = set_i64(&mut a, 0);
    assert_eq!(is_zero(&a), (true, Error::None));
    assert_eq!(is_positive(&a), (true, Error::None));
    assert_eq!(is_even(&a), (true, Error::None));
    let _ = set_i64(&mut a, -3);
    assert_eq!(is_negative(&a), (true, Error::None));
    assert_eq!(is_odd(&a), (true, Error::None));
    let _ = set_i64(&mut a, -4);
    assert_eq!(is_even(&a), (true, Error::None));
    reg_pow2(&mut a, 126, 0);
    assert_eq!(is_even(&a), (true, Error::None));
    reg_pow2(&mut a, 63, 1);
    assert_eq!(is_odd(&a), (true, Error::None));
    return;
}

#[test]
fn test_regression_logical() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut x = Int::new();
    let cases: [(&str, &str, &str, &str, &str); 12] = [
        ("5", "-5", "1", "-1", "-2"),
        (
            "-5",
            "-123456789012345678901234567890",
            "-123456789012345678901234567894",
            "-1",
            "123456789012345678901234567893",
        ),
        (
            "123456789012345678901234567890",
            "-9223372036854775808",
            "123456789007485203164252078080",
            "-4362896299872285998",
            "-123456789011848099464124364078",
        ),
        (
            "-123456789012345678901234567890",
            "-9223372036854775808",
            "-123456789016708575201106853888",
            "-4860475736982489810",
            "123456789011848099464124364078",
        ),
        (
            "-9223372036854775808",
            "9223372036854775808",
            "9223372036854775808",
            "-9223372036854775808",
            "-18446744073709551616",
        ),
        ("-5", "3", "3", "-5", "-8"),
        (
            "-9223372036854775808",
            "9223372036854775807",
            "0",
            "-1",
            "-1",
        ),
        (
            "-85070591730234615865843651857942052869",
            "170141183460469231731687303715884105727",
            "85070591730234615865843651857942052859",
            "-1",
            "-85070591730234615865843651857942052860",
        ),
        (
            "-85070591730234615865843651857942052864",
            "-9223372036854775808",
            "-85070591730234615865843651857942052864",
            "-9223372036854775808",
            "85070591730234615856620279821087277056",
        ),
        (
            "-9223372036854775809",
            "-9223372036854775808",
            "-18446744073709551616",
            "-1",
            "18446744073709551615",
        ),
        (
            "-1180591620717411303424",
            "1180591620717411303423",
            "0",
            "-1",
            "-1",
        ),
        (
            "-1",
            "170141183460469231731687303715884105727",
            "170141183460469231731687303715884105727",
            "-1",
            "-170141183460469231731687303715884105728",
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_set(&mut a, cases[i].0, 10);
        reg_set(&mut b, cases[i].1, 10);
        assert_eq!(int_bit_and(&mut x, &a, &b), Error::None);
        reg_expect(&x, cases[i].2, 10);
        assert_eq!(int_bit_or(&mut x, &a, &b), Error::None);
        reg_expect(&x, cases[i].3, 10);
        assert_eq!(int_bit_xor(&mut x, &a, &b), Error::None);
        reg_expect(&x, cases[i].4, 10);
        i += 1;
    }
    let _ = set_i64(&mut a, -7);
    let acopy = a.clone();
    assert_eq!(int_bit_and(&mut a, &acopy, &acopy), Error::None);
    reg_expect_i64(&a, -7);
    reg_pow2(&mut a, 126, 0);
    let acopy = a.clone();
    assert_eq!(int_neg(&mut a, &acopy), Error::None);
    let _ = set_i64(&mut b, 1);
    assert_eq!(int_bit_or(&mut x, &a, &b), Error::None);
    reg_expect(&x, "-85070591730234615865843651857942052863", 10);
    reg_pow2(&mut a, 63, 1);
    let acopy = a.clone();
    assert_eq!(int_neg(&mut a, &acopy), Error::None);
    reg_pow2(&mut b, 63, 0);
    assert_eq!(int_bit_or(&mut x, &a, &b), Error::None);
    reg_expect_i64(&x, -1);
    let complement_cases: [(i64, i64); 5] =
        [(0, -1), (5, -6), (-5, 4), (-1, 0), (i64::MAX, i64::MIN)];
    i = 0;
    while i < complement_cases.len() {
        let _ = int_set_from_integer(&mut a, complement_cases[i].0, false);
        assert_eq!(int_bit_complement(&mut x, &a), Error::None);
        reg_expect_i64(&x, complement_cases[i].1);
        i += 1;
    }
    assert_eq!(int_bit_complement(&mut x, &INT_ZERO), Error::None);
    reg_expect_i64(&x, -1);
    reg_expect_i64(&INT_ZERO, 0);
    assert_eq!(INT_ZERO.flags, Flags::IMMUTABLE);
    return;
}

#[test]
fn test_regression_shifts() {
    let mut a = Int::new();
    let mut q = Int::new();
    let mut r = Int::new();
    let shl_cases: [(&str, isize, &str); 4] = [
        ("-3", 125, "-127605887595351923798765477786913079296"),
        ("-3", 126, "-255211775190703847597530955573826158592"),
        ("-3", 0, "-3"),
        (
            "9223372036854775807",
            63,
            "85070591730234615856620279821087277056",
        ),
    ];
    let mut i = 0usize;
    while i < shl_cases.len() {
        reg_set(&mut a, shl_cases[i].0, 10);
        assert_eq!(int_shl(&mut q, &a, shl_cases[i].1), Error::None);
        reg_expect(&q, shl_cases[i].2, 10);
        i += 1;
    }
    assert_eq!(int_shl(&mut q, &a, -1), Error::Invalid_Argument);
    assert_eq!(int_shr(&mut q, &a, -1), Error::Invalid_Argument);
    assert_eq!(
        int_shrmod(&mut q, Some(&mut r), &a, -1),
        Error::Invalid_Argument
    );
    let shrmod_cases: [(&str, isize, &str, &str); 5] = [
        ("3", 1, "1", "1"),
        ("7", 3, "0", "7"),
        ("-5", 3, "0", "-5"),
        (
            "784637716923335095479473677900958302022017802594859089927",
            63,
            "85070591730234615865843651857942052865",
            "7",
        ),
        ("-1180591620717411303429", 3, "-147573952589676412928", "-5"),
    ];
    i = 0;
    while i < shrmod_cases.len() {
        reg_set(&mut a, shrmod_cases[i].0, 10);
        assert_eq!(
            int_shrmod(&mut q, Some(&mut r), &a, shrmod_cases[i].1),
            Error::None
        );
        reg_expect(&q, shrmod_cases[i].2, 10);
        reg_expect(&r, shrmod_cases[i].3, 10);
        i += 1;
    }
    let _ = set_i64(&mut a, -1);
    assert_eq!(int_shr(&mut q, &a, 1), Error::None);
    reg_expect_i64(&q, 0);
    reg_pow2(&mut a, 63, 0);
    assert_eq!(int_shr(&mut q, &a, 1), Error::None);
    assert_eq!(q.used, 1);
    reg_expect(&q, "4611686018427387904", 10);
    return;
}

#[test]
fn test_regression_set_get() {
    let mut a = Int::new();
    reg_ones(&mut a, 16);
    assert_eq!(set_i128(&mut a, i128::MIN), Error::None);
    reg_expect(&a, "-170141183460469231731687303715884105728", 10);
    assert_eq!(get_i128(&a), (i128::MIN, Error::None));
    reg_ones(&mut a, 16);
    assert_eq!(set_u128(&mut a, 0), Error::None);
    reg_expect_i64(&a, 0);
    assert_eq!(set_u128(&mut a, u128::MAX), Error::None);
    reg_expect(&a, "340282366920938463463374607431768211455", 10);
    assert_eq!(get_u128(&a), (u128::MAX, Error::None));
    assert_eq!(set_i64(&mut a, i64::MIN), Error::None);
    assert_eq!(get_i64(&a), (i64::MIN, Error::None));
    assert_eq!(int_set_from_integer(&mut a, u32::MAX, false), Error::None);
    assert_eq!(get_u32(&a), (u32::MAX, Error::None));
    reg_pow2(&mut a, 128, 0);
    assert_eq!(get_u128(&a), (u128::MAX, Error::Integer_Overflow));
    let _ = set_i64(&mut a, -1);
    assert_eq!(get_u64(&a).1, Error::Integer_Underflow);
    assert_eq!(int_set_from_integer(&mut a, u32::MAX, false), Error::None);
    assert_eq!(get_u32(&a), (u32::MAX, Error::None));
    let _ = int_set_from_integer(&mut a, 4294967296i64, false);
    assert_eq!(get_u32(&a).1, Error::Integer_Overflow);
    reg_pow2(&mut a, 127, -1);
    assert_eq!(get_i128(&a), (i128::MAX, Error::None));
    let _ = int_set_from_integer(&mut a, -2147483648i32, false);
    assert_eq!(get_i32(&a), (i32::MIN, Error::None));
    let zero_value = Int::new();
    assert_eq!(get_i64(&zero_value), (0, Error::None));
    assert!(!int_is_initialized(&zero_value));
    return;
}

#[test]
fn test_regression_count_bits() {
    let mut a = Int::new();
    let cases: [(isize, i64, bool, usize, usize); 8] = [
        (-1, 0, false, 0, 0),
        (0, 0, false, 1, 0),
        (0, 0, true, 1, 0),
        (63, 0, false, 64, 63),
        (63, 0, true, 64, 63),
        (126, 0, false, 127, 126),
        (128, 0, false, 129, 128),
        (70, 0, true, 71, 70),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let c = &cases[i];
        if c.0 < 0 {
            let _ = set_i64(&mut a, 0);
        } else {
            reg_pow2(&mut a, c.0, c.1);
        }
        if c.2 {
            let acopy = a.clone();
            assert_eq!(int_neg(&mut a, &acopy), Error::None);
        }
        let bits = count_bits(&a);
        assert_eq!(bits.1, Error::None);
        assert_eq!(
            bits.0,
            c.3,
            "count_bits({}2^{})",
            if c.2 { "-" } else { "" },
            c.0
        );
        let lsb = count_lsb(&a);
        assert_eq!(lsb.1, Error::None);
        assert_eq!(
            lsb.0,
            c.4,
            "count_lsb({}2^{})",
            if c.2 { "-" } else { "" },
            c.0
        );
        i += 1;
    }
    reg_pow2(&mut a, 126, 0);
    assert_eq!(add_digit_assign(&mut a, 1u64 << 63), Error::None);
    assert_eq!(count_lsb(&a), (63, Error::None));
    assert_eq!(platform_count_lsb(0u64), 0);
    assert_eq!(platform_count_lsb(1u64 << 40), 40);
    assert_eq!(platform_count_lsb(1u128 << 100), 100);
    assert_eq!(platform_count_lsb(128u8), 7);
    return;
}

#[test]
fn test_regression_abs_neg_constants() {
    let mut a = Int::new();
    let mut x = Int::new();
    reg_pow2(&mut a, 126, 0);
    let acopy = a.clone();
    assert_eq!(int_neg(&mut a, &acopy), Error::None);
    assert_eq!(int_abs(&mut x, &a), Error::None);
    reg_expect(&x, "85070591730234615865843651857942052864", 10);
    let _ = set_i64(&mut a, -5);
    let acopy = a.clone();
    assert_eq!(int_abs(&mut a, &acopy), Error::None);
    reg_expect_i64(&a, 5);
    let _ = set_i64(&mut a, 0);
    assert_eq!(int_abs(&mut x, &a), Error::None);
    reg_expect_i64(&x, 0);
    assert_eq!(int_neg(&mut x, &a), Error::None);
    reg_expect_i64(&x, 0);
    let _ = set_i64(&mut a, -3);
    let acopy = a.clone();
    assert_eq!(int_neg(&mut a, &acopy), Error::None);
    reg_expect_i64(&a, 3);
    assert_eq!(platform_abs(-5i32), 5);
    assert_eq!(
        platform_abs(-9223372036854775807i64),
        9223372036854775807i64
    );
    let _ = nan(&mut a);
    assert_eq!(one(&mut a), Error::None);
    reg_expect_i64(&a, 1);
    assert_eq!(a.flags, Flags::EMPTY);
    assert_eq!(minus_one(&mut a), Error::None);
    reg_expect_i64(&a, -1);
    assert_eq!(inf(&mut a), Error::None);
    assert_eq!(a.sign, Sign::Zero_or_Positive);
    assert_eq!(a.flags, Flags::INF);
    assert_eq!(nan(&mut a), Error::None);
    assert_eq!(a.flags, Flags::NAN);
    assert_eq!(int_add(&mut x, &INT_ONE, &INT_ONE), Error::None);
    reg_expect_i64(&x, 2);
    assert_eq!(int_mul(&mut x, &INT_MINUS_ONE, &INT_MINUS_ONE), Error::None);
    reg_expect_i64(&x, 1);
    assert_eq!(int_sub(&mut x, &INT_ZERO, &INT_ONE), Error::None);
    reg_expect_i64(&x, -1);
    reg_expect_i64(&INT_ONE, 1);
    reg_expect_i64(&INT_MINUS_ONE, -1);
    assert_eq!(INT_ONE.flags, Flags::IMMUTABLE);
    assert_eq!(INT_MINUS_ONE.flags, Flags::IMMUTABLE);
    assert_eq!(INT_NAN.flags, Flags::IMMUTABLE | Flags::NAN);
    assert_eq!(INT_INF.flags, Flags::IMMUTABLE | Flags::INF);
    assert_eq!(INT_MINUS_INF.flags, Flags::IMMUTABLE | Flags::INF);
    assert_eq!(INT_MINUS_INF.sign, Sign::Negative);
    return;
}

#[test]
fn test_regression_grow_clear() {
    let mut a = Int::new();
    let mut b = Int::new();
    reg_ones(&mut a, 5);
    assert_eq!(shrink(&mut a), Error::None);
    assert_eq!(a.digit.len(), 5);
    assert_eq!(grow(&mut a, 2, true), Error::None);
    assert_eq!(a.digit.len(), 5);
    assert_eq!(grow(&mut a, 100, false), Error::None);
    assert_eq!(a.digit.len(), 100);
    assert_eq!(grow(&mut a, -5, false), Error::None);
    assert_eq!(a.digit.len(), 100);
    assert_eq!(clear(&mut a, true), Error::None);
    assert_eq!(a.digit.len(), 3);
    reg_expect_i64(&a, 0);
    assert_eq!(clamp(&mut b), Error::None);
    let mut c = Int::new();
    let mut d = Int::new();
    assert_eq!(init_multi(&mut c), Error::None);
    assert_eq!(init_multi(&mut d), Error::None);
    assert!(int_is_initialized(&c));
    assert!(int_is_initialized(&d));
    reg_expect_i64(&c, 0);
    reg_expect_i64(&d, 0);
    return;
}

#[test]
fn test_regression_bytes() {
    let mut a = Int::new();
    let mut x = Int::new();
    assert_eq!(int_to_bytes_size(&a, false), (0, Error::None));
    assert_eq!(int_to_bytes_size(&a, true), (1, Error::None));
    reg_set(&mut a, "0102030405060708090A0B0C0D0E0F1011", 16);
    assert_eq!(int_to_bytes_size(&a, false), (17, Error::None));
    let mut buf: [u8; 17] = [0; 17];
    assert_eq!(int_to_bytes_big(&a, &mut buf, false), Error::None);
    let mut i = 0usize;
    while i < 17 {
        assert_eq!(buf[i] as usize, i + 1);
        i += 1;
    }
    assert_eq!(int_from_bytes_big(&mut x, &buf, false), Error::None);
    reg_expect(&x, "102030405060708090A0B0C0D0E0F1011", 16);
    assert_eq!(int_to_bytes_little(&a, &mut buf, false), Error::None);
    i = 0;
    while i < 17 {
        assert_eq!(buf[i] as usize, 17 - i);
        i += 1;
    }
    assert_eq!(int_from_bytes_little(&mut x, &buf, false), Error::None);
    reg_expect(&x, "102030405060708090A0B0C0D0E0F1011", 16);
    return;
}

#[test]
fn test_regression_bitfield_extract() {
    let mut a = Int::new();
    let mut r = Int::new();
    reg_set(
        &mut a,
        "F0E1D2C3B4A5968778695A4B3C2D1E0F0123456789ABCDEFFEDCBA9876543210",
        16,
    );
    let offsets: [isize; 11] = [0, 5, 58, 62, 63, 100, 125, 200, 250, 255, 300];
    let counts: [isize; 6] = [1, 7, 8, 63, 64, 126];
    let mut oi = 0usize;
    while oi < offsets.len() {
        let mut ci = 0usize;
        while ci < counts.len() {
            let got = int_bitfield_extract(&a, offsets[oi], counts[ci]);
            assert_eq!(got.1, Error::None);
            assert_eq!(int_shr(&mut r, &a, offsets[oi]), Error::None);
            let rcopy = r.clone();
            assert_eq!(int_mod_bits(&mut r, &rcopy, counts[ci]), Error::None);
            let expected = get_u128(&r);
            assert_eq!(expected.1, Error::None);
            assert_eq!(
                got.0, expected.0,
                "bitfield_extract(offset={}, count={})",
                offsets[oi], counts[ci]
            );
            ci += 1;
        }
        oi += 1;
    }
    assert_eq!(int_bitfield_extract(&a, 0, 127).1, Error::Invalid_Argument);
    assert_eq!(int_bitfield_extract(&a, 0, 0).1, Error::Invalid_Argument);
    return;
}

#[test]
fn test_regression_atoi() {
    let mut a = Int::new();
    let cases: [(&str, i8, &str, Error, isize); 11] = [
        ("+/", 64, "4031", Error::None, 2),
        ("+/", 63, "62", Error::Invalid_Character, 1),
        (
            "0000000000000000000000000000000000000000001F",
            16,
            "31",
            Error::None,
            44,
        ),
        (
            "-00000000000000000000000000000000000000000000000000000000000000000001",
            2,
            "-1",
            Error::None,
            69,
        ),
        ("12\x0034", 10, "12", Error::Invalid_Character, 2),
        ("0x1F", 16, "0", Error::Invalid_Character, 1),
        ("1\u{00e9}", 10, "1", Error::Invalid_Character, 1),
        ("zz", 36, "1295", Error::None, 2),
        ("ZZ", 36, "1295", Error::None, 2),
        ("a", 37, "36", Error::None, 1),
        ("A", 37, "10", Error::None, 1),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let mut n = -1isize;
        let err = int_atoi(&mut a, cases[i].0, cases[i].1, Some(&mut n));
        assert_eq!(
            err, cases[i].3,
            "atoi({:?}, {}) err",
            cases[i].0, cases[i].1
        );
        assert_eq!(n, cases[i].4, "atoi({:?}, {}) n", cases[i].0, cases[i].1);
        reg_expect(&a, cases[i].2, 10);
        i += 1;
    }
    let radixes: [i8; 4] = [0, 1, -5, 127];
    i = 0;
    while i < radixes.len() {
        let mut n = -1isize;
        assert_eq!(
            int_atoi(&mut a, "1", radixes[i], Some(&mut n)),
            Error::Invalid_Argument
        );
        assert_eq!(n, 0);
        i += 1;
    }
    return;
}

#[test]
fn test_regression_itoa() {
    let mut a = Int::new();
    let cases: [(isize, i64, bool, i8, &str); 6] = [
        (63, -1, false, 64, "7//////////"),
        (63, 0, true, 36, "-1Y2P0IJ32E8E8"),
        (
            126,
            -1,
            false,
            3,
            "12011212011000120022000012112210022201211110120101000022212110022021120100011000",
        ),
        (126, 0, true, 10, "-85070591730234615865843651857942052864"),
        (189, 1, false, 62, "LP90nCTXd7UcqSB282VBSBMF76XnL2mH"),
        (127, 0, true, 64, "-2000000000000000000000"),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_pow2(&mut a, cases[i].0, cases[i].1);
        if cases[i].2 {
            let acopy = a.clone();
            assert_eq!(int_neg(&mut a, &acopy), Error::None);
        }
        reg_expect(&a, cases[i].4, cases[i].3);
        i += 1;
    }
    reg_set(&mut a, "12345678901234567890", 10);
    reg_expect(
        &a,
        "1010101101010100101010011000110011101011000111110000101011010010",
        2,
    );
    reg_set(&mut a, "123456789012345678901234567890", 10);
    let cs = int_itoa_cstring(&a, 7);
    assert_eq!(cs.1, Error::None);
    assert_eq!(cs.0, "21653251153414601406403630240331250");
    let zero_value = Int::new();
    let radixes: [i8; 4] = [2, 10, 16, 64];
    i = 0;
    while i < radixes.len() {
        let s = int_itoa_string(&zero_value, radixes[i], false);
        assert_eq!(s.1, Error::None);
        assert_eq!(s.0, "0");
        i += 1;
    }
    return;
}

#[test]
fn test_regression_radix_size() {
    let mut a = Int::new();
    let size = radix_size(&a, 10, false);
    assert_eq!(size.1, Error::None);
    assert_eq!(size.0, 1);
    let size2 = radix_size(&a, 10, true);
    assert_eq!(size2.1, Error::None);
    assert_eq!(size2.0, 2);
    reg_pow2(&mut a, 64, 0);
    let acopy = a.clone();
    assert_eq!(int_neg(&mut a, &acopy), Error::None);
    let size3 = radix_size(&a, 16, false);
    assert_eq!(size3.1, Error::None);
    assert_eq!(size3.0, 18);
    let values: [&str; 3] = [
        "9999999999999999999999999999999999999999",
        "-9999999999999999999999999999999999999999",
        "-170141183460469231731687303715884105728",
    ];
    let radixes: [i8; 6] = [2, 3, 10, 16, 36, 64];
    let mut vi = 0usize;
    while vi < values.len() {
        reg_set(&mut a, values[vi], 10);
        let mut ri = 0usize;
        while ri < radixes.len() {
            let s = int_itoa_string(&a, radixes[ri], false);
            assert_eq!(s.1, Error::None);
            let sz = radix_size(&a, radixes[ri], false);
            assert_eq!(sz.1, Error::None);
            assert!(sz.0 as usize >= s.0.len() && sz.0 as usize <= s.0.len() + 1);
            let terminated = radix_size(&a, radixes[ri], true);
            assert_eq!(terminated.0, sz.0 + 1);
            ri += 1;
        }
        vi += 1;
    }
    let bad1 = radix_size(&a, 1, false);
    assert_eq!(bad1.1, Error::Invalid_Argument);
    assert_eq!(bad1.0, -1);
    let bad2 = radix_size(&a, 65, false);
    assert_eq!(bad2.1, Error::Invalid_Argument);
    assert_eq!(bad2.0, -1);
    return;
}

#[test]
fn test_regression_radix_file() {
    let mut root = std::env::temp_dir();
    let pid = std::process::id();
    root.push(format!("\x6fdin-math-big-{}", pid));
    let _ = std::fs::remove_dir_all(&root);
    assert!(std::fs::create_dir_all(&root).is_ok());
    let path = root.join("value.txt");
    let path_s = path.to_string_lossy().to_string();
    let mut a = Int::new();
    let mut b = Int::new();
    let values: [&str; 4] = [
        "0",
        "-1",
        "123456789012345678901234567890123456789",
        "-12345678901234567890123456789",
    ];
    let radixes: [i8; 4] = [2, 10, 16, 64];
    let mut vi = 0usize;
    while vi < values.len() {
        reg_set(&mut a, values[vi], 10);
        let mut ri = 0usize;
        while ri < radixes.len() {
            assert_eq!(
                internal_int_write_to_ascii_file(&a, &path_s, radixes[ri]),
                Error::None
            );
            assert_eq!(
                internal_int_read_from_ascii_file(&mut b, &path_s, radixes[ri]),
                Error::None
            );
            reg_expect(&b, values[vi], 10);
            ri += 1;
        }
        vi += 1;
    }
    assert!(std::fs::write(&path, "12345\r\n").is_ok());
    assert_eq!(
        internal_int_read_from_ascii_file(&mut b, &path_s, 10),
        Error::None
    );
    reg_expect_i64(&b, 12345);
    assert!(std::fs::write(&path, "").is_ok());
    assert_eq!(
        internal_int_read_from_ascii_file(&mut b, &path_s, 10),
        Error::Empty_Input
    );
    assert!(std::fs::write(&path, "12x").is_ok());
    assert_eq!(
        internal_int_read_from_ascii_file(&mut b, &path_s, 10),
        Error::Invalid_Character
    );
    let missing = root.join("missing.txt");
    let missing_s = missing.to_string_lossy().to_string();
    assert_eq!(
        internal_int_read_from_ascii_file(&mut b, &missing_s, 10),
        Error::Cannot_Read_File
    );
    let missing_dir = root.join("missing").join("value.txt");
    let missing_dir_s = missing_dir.to_string_lossy().to_string();
    assert_eq!(
        internal_int_write_to_ascii_file(&a, &missing_dir_s, 10),
        Error::Cannot_Write_File
    );
    assert_eq!(
        internal_int_write_to_ascii_file(&a, &path_s, 1),
        Error::Invalid_Argument
    );
    assert_eq!(
        internal_int_write_to_ascii_file(&a, &path_s, 65),
        Error::Invalid_Argument
    );
    let _ = std::fs::remove_dir_all(&root);
    return;
}

#[test]
fn test_regression_pack() {
    let mut a = Int::new();
    let mut b = Int::new();
    reg_pow2(&mut a, 64, 0);
    assert_eq!(internal_int_pack_count::<u8>(&a, 0), 9);
    let mut bytes: [u8; 9] = [0; 9];
    let r = internal_int_pack(&a, &mut bytes, 0, Order::LSB_First);
    assert_eq!(r, (9, Error::None));
    assert_eq!(bytes, [0, 0, 0, 0, 0, 0, 0, 0, 1]);
    reg_set(
        &mut a,
        "123456789ABCDEF0123456789ABCDEF0123456789ABCDEF",
        16,
    );
    assert_eq!(internal_int_pack_count::<u32>(&a, 0), 6);
    let mut words: [u32; 6] = [0; 6];
    let r2 = internal_int_pack(&a, &mut words, 0, Order::MSB_First);
    assert_eq!(r2, (6, Error::None));
    assert_eq!(
        words,
        [0x1234567, 0x89abcdef, 0x1234567, 0x89abcdef, 0x1234567, 0x89abcdef]
    );
    let _ = set_i64(&mut a, 0);
    assert_eq!(internal_int_pack_count::<u64>(&a, 0), 0);
    reg_set(
        &mut a,
        "F0E1D2C3B4A5968778695A4B3C2D1E0F0123456789ABCDEFFEDCBA98765432100F1E2D3C4B5A6978",
        16,
    );
    let nails: [usize; 2] = [0, 1];
    let orders: [Order; 2] = [Order::LSB_First, Order::MSB_First];
    let mut ni = 0usize;
    while ni < nails.len() {
        let mut oi = 0usize;
        while oi < orders.len() {
            let mut buf: [u64; 8] = [0; 8];
            let count = internal_int_pack_count::<u64>(&a, nails[ni]);
            assert!(count <= buf.len());
            let w = internal_int_pack(&a, &mut buf[0..count], nails[ni], orders[oi]);
            assert_eq!(w, (count, Error::None));
            assert_eq!(
                internal_int_unpack(&mut b, &buf[0..count], nails[ni], orders[oi]),
                Error::None
            );
            reg_expect(
                &b,
                "F0E1D2C3B4A5968778695A4B3C2D1E0F0123456789ABCDEFFEDCBA98765432100F1E2D3C4B5A6978",
                16,
            );
            oi += 1;
        }
        ni += 1;
    }
    return;
}

#[test]
fn test_regression_is_prime() {
    let mut a = Int::new();
    let cases: [(&str, bool); 88] = [
        ("0", false),
        ("1", false),
        ("4", false),
        ("9", false),
        ("15", false),
        ("25", false),
        ("1617", false),
        ("2627641", false),
        ("2", true),
        ("3", true),
        ("5", true),
        ("1613", true),
        ("1619", true),
        ("1621", true),
        ("2600011", true),
        ("561", false),
        ("1105", false),
        ("1729", false),
        ("2465", false),
        ("2821", false),
        ("6601", false),
        ("8911", false),
        ("10585", false),
        ("15841", false),
        ("29341", false),
        ("41041", false),
        ("46657", false),
        ("52633", false),
        ("62745", false),
        ("63973", false),
        ("75361", false),
        ("101101", false),
        ("115921", false),
        ("126217", false),
        ("162401", false),
        ("172081", false),
        ("188461", false),
        ("252601", false),
        ("278545", false),
        ("294409", false),
        ("314821", false),
        ("334153", false),
        ("340561", false),
        ("399001", false),
        ("410041", false),
        ("449065", false),
        ("488881", false),
        ("512461", false),
        ("9585921133193329", false),
        ("2047", false),
        ("3277", false),
        ("4033", false),
        ("4681", false),
        ("8321", false),
        ("1373653", false),
        ("25326001", false),
        ("3215031751", false),
        ("2152302898747", false),
        ("3474749660383", false),
        ("341550071728321", false),
        ("3825123056546413051", false),
        ("318665857834031151167461", false),
        ("5459", false),
        ("5777", false),
        ("10877", false),
        ("16109", false),
        ("18971", false),
        ("22499", false),
        ("24569", false),
        ("25199", false),
        ("40309", false),
        ("58519", false),
        ("75077", false),
        ("97439", false),
        ("100127", false),
        ("113573", false),
        ("115639", false),
        ("2147483647", true),
        ("4294967291", true),
        ("2305843009213693951", true),
        ("4611686018427387847", true),
        ("9223372036854775783", true),
        ("18446744073709551557", true),
        ("5316911983139663487003542222693990401", false),
        ("4259406061", false),
        ("36472996377170786403", false),
        ("318665857834031151167459", false),
        ("3317044064679887385961979", false),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_set(&mut a, cases[i].0, 10);
        let r = internal_int_is_prime(&a, -1, USE_MILLER_RABIN_ONLY);
        assert_eq!(r.1, Error::None);
        assert_eq!(r.0, cases[i].1, "is_prime({})", cases[i].0);
        i += 1;
    }
    let mersenne_composites: [isize; 13] = [11, 23, 29, 37, 41, 43, 47, 53, 59, 67, 71, 73, 79];
    let mut mi = 0usize;
    while mi < mersenne_composites.len() {
        reg_pow2(&mut a, mersenne_composites[mi], -1);
        let r = internal_int_is_prime(&a, -1, USE_MILLER_RABIN_ONLY);
        assert_eq!(r.1, Error::None);
        assert!(!r.0, "is_prime(2^{} - 1)", mersenne_composites[mi]);
        mi += 1;
    }
    let pow2_cases: [(isize, i64, bool); 8] = [
        (127, -1, true),
        (521, -1, true),
        (607, -1, true),
        (128, -159, true),
        (126, -137, true),
        (257, -1, false),
        (131, -1, false),
        (113, -1, false),
    ];
    i = 0;
    while i < pow2_cases.len() {
        reg_pow2(&mut a, pow2_cases[i].0, pow2_cases[i].1);
        let r = internal_int_is_prime(&a, 0, USE_MILLER_RABIN_ONLY);
        assert_eq!(r.1, Error::None);
        assert_eq!(
            r.0, pow2_cases[i].2,
            "is_prime(2^{}{:?}, 0)",
            pow2_cases[i].0, pow2_cases[i].1
        );
        i += 1;
    }
    return;
}

#[test]
fn test_regression_frobenius_underwood() {
    let mut a = Int::new();
    let cases: [(&str, bool); 7] = [
        ("1000003", true),
        ("2305843009213693951", true),
        ("170141183460469231731687303715884105727", true),
        ("2047", false),
        ("3215031751", false),
        ("3825123056546413051", false),
        ("318665857834031151167461", false),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_set(&mut a, cases[i].0, 10);
        let r = internal_int_prime_frobenius_underwood(&a);
        assert_eq!(r.1, Error::None);
        assert_eq!(r.0, cases[i].1, "frobenius_underwood({})", cases[i].0);
        i += 1;
    }
    return;
}

#[test]
fn test_regression_kronecker() {
    let mut a = Int::new();
    let mut p = Int::new();
    let cases: [(&str, &str, isize); 15] = [
        ("-1", "0", 1),
        ("1", "0", 1),
        ("2", "0", 0),
        ("0", "0", 0),
        ("0", "1", 1),
        ("0", "2", 0),
        ("0", "-1", 1),
        ("3", "-5", -1),
        ("-3", "-5", 1),
        ("2", "-6", 0),
        ("5", "-6", 1),
        ("-5", "-6", 1),
        ("-20", "-9", -1),
        ("9223372036854775808", "9223372036854775807", 1),
        (
            "-18446744073709551617",
            "170141183460469231731687303715884105727",
            -1,
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_set(&mut a, cases[i].0, 10);
        reg_set(&mut p, cases[i].1, 10);
        let k = internal_int_kronecker(&a, &p);
        assert_eq!(k.1, Error::None);
        assert_eq!(
            k.0, cases[i].2,
            "kronecker({} | {})",
            cases[i].0, cases[i].1
        );
        i += 1;
    }
    return;
}

#[test]
fn test_regression_extended_euclidean() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut u1 = Int::new();
    let mut u2 = Int::new();
    let mut u3 = Int::new();
    let cases: [(&str, &str, &str, &str, &str); 5] = [
        ("-12", "18", "1", "1", "6"),
        ("240", "46", "-9", "47", "2"),
        ("0", "0", "1", "0", "0"),
        ("0", "-5", "0", "-1", "5"),
        (
            "170141183460469231731687303715884105727",
            "18446744073709551616",
            "-1",
            "9223372036854775808",
            "1",
        ),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_set(&mut a, cases[i].0, 10);
        reg_set(&mut b, cases[i].1, 10);
        assert_eq!(
            internal_int_extended_euclidean(&a, &b, &mut u1, &mut u2, &mut u3),
            Error::None
        );
        reg_expect(&u1, cases[i].2, 10);
        reg_expect(&u2, cases[i].3, 10);
        reg_expect(&u3, cases[i].4, 10);
        i += 1;
    }
    return;
}

#[test]
fn test_regression_prime_helpers() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut r = Int::new();
    let mut p = Int::new();
    let mut x = Int::new();
    let divisible_cases: [(&str, bool); 12] = [
        ("0", true),
        ("1", false),
        ("2", true),
        ("1619", true),
        ("1621", false),
        ("2637367", false),
        ("3242", true),
        ("-3", true),
        ("-1621", false),
        ("170141183460469231731687303715884105727", false),
        ("29865278655335764066304", true),
        ("29865278655335764066305", true),
    ];
    let mut i = 0usize;
    while i < divisible_cases.len() {
        reg_set(&mut a, divisible_cases[i].0, 10);
        let d = internal_int_prime_is_divisible(&a);
        assert_eq!(d.1, Error::None);
        assert_eq!(
            d.0, divisible_cases[i].1,
            "is_divisible({})",
            divisible_cases[i].0
        );
        i += 1;
    }
    let next_cases: [(i64, bool, i64); 7] = [
        (0, false, 2),
        (2, false, 3),
        (1617, false, 1619),
        (-30, false, 31),
        (0, true, 3),
        (3, true, 7),
        (1609, true, 1619),
    ];
    i = 0;
    while i < next_cases.len() {
        let _ = int_set_from_integer(&mut a, next_cases[i].0, false);
        assert_eq!(
            internal_int_prime_next_prime(&mut a, -1, next_cases[i].1),
            Error::None
        );
        reg_expect_i64(&a, next_cases[i].2);
        i += 1;
    }
    let fermat_cases: [(i64, i64, bool, Error); 4] = [
        (561, 2, true, Error::None),
        (341, 2, true, Error::None),
        (341, 3, false, Error::None),
        (7, 1, false, Error::Invalid_Argument),
    ];
    i = 0;
    while i < fermat_cases.len() {
        let _ = int_set_from_integer(&mut a, fermat_cases[i].0, false);
        let _ = int_set_from_integer(&mut b, fermat_cases[i].1, false);
        let f = internal_prime_fermat(&a, &b);
        assert_eq!(f.1, fermat_cases[i].3);
        assert_eq!(f.0, fermat_cases[i].2);
        i += 1;
    }
    let _ = set_i64(&mut a, 2);
    let _ = set_i64(&mut p, 7);
    assert_eq!(internal_int_sqrtmod_prime(&mut r, &a, &p), Error::None);
    let root = get_i64(&r).0;
    assert!(root == 3 || root == 4, "sqrtmod(2, 7) = {}", root);
    let sqrt_cases: [(isize, i64, bool); 2] = [(61, -3, false), (127, 4, true)];
    i = 0;
    while i < sqrt_cases.len() {
        reg_pow2(&mut p, sqrt_cases[i].0, -1);
        let _ = int_set_from_integer(&mut a, sqrt_cases[i].1, false);
        if sqrt_cases[i].2 {
            let acopy = a.clone();
            assert_eq!(int_add(&mut a, &acopy, &p), Error::None);
        }
        assert_eq!(internal_int_sqrtmod_prime(&mut r, &a, &p), Error::None);
        assert_eq!(int_mulmod(&mut x, &r, &r, &p), Error::None);
        assert_eq!(int_mod(&mut b, &a, &p), Error::None);
        assert_eq!(
            int_compare(&x, &b).0,
            0,
            "sqrtmod({}, 2^{} - 1) root squared differs",
            sqrt_cases[i].1,
            sqrt_cases[i].0
        );
        assert!(!is_negative(&r).0);
        assert_eq!(int_compare(&r, &p).0, -1);
        i += 1;
    }
    let _ = set_i64(&mut a, 5);
    let _ = set_i64(&mut p, 7);
    assert_eq!(
        internal_int_sqrtmod_prime(&mut r, &a, &p),
        Error::Invalid_Argument
    );
    let _ = set_i64(&mut a, 1);
    let bad_primes: [i64; 3] = [4, 2, 1];
    i = 0;
    while i < bad_primes.len() {
        let _ = int_set_from_integer(&mut p, bad_primes[i], false);
        assert_eq!(
            internal_int_sqrtmod_prime(&mut r, &a, &p),
            Error::Invalid_Argument
        );
        i += 1;
    }
    let _ = set_i64(&mut a, 0);
    let _ = set_i64(&mut p, 7);
    assert_eq!(internal_int_sqrtmod_prime(&mut r, &a, &p), Error::None);
    reg_expect_i64(&r, 0);
    return;
}

#[test]
fn test_regression_rabin_miller_trials() {
    let cases: [(isize, isize); 27] = [
        (1, -1),
        (80, -1),
        (81, 37),
        (95, 37),
        (96, 32),
        (127, 32),
        (128, 40),
        (160, 35),
        (256, 27),
        (384, 16),
        (512, 18),
        (767, 18),
        (768, 11),
        (896, 10),
        (1023, 10),
        (1024, 12),
        (1536, 8),
        (2048, 6),
        (3072, 4),
        (4096, 5),
        (5120, 4),
        (6144, 4),
        (8192, 3),
        (9216, 3),
        (10239, 3),
        (10240, 2),
        (100000, 2),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        assert_eq!(
            number_of_rabin_miller_trials(cases[i].0),
            cases[i].1,
            "bits {}",
            cases[i].0
        );
        i += 1;
    }
    return;
}

#[test]
fn test_regression_prime_table() {
    let table = &_private_prime_table;
    assert_eq!(table.len(), 256);
    assert_eq!(table[0], 2);
    assert_eq!(table[12], 41);
    assert_eq!(table[255], 1619);
    let mut i = 1usize;
    while i < table.len() {
        let mut candidate = table[i - 1] + 1;
        while candidate <= table[i] {
            let mut composite = false;
            let mut d: DIGIT = 2;
            while d * d <= candidate {
                if candidate % d == 0 {
                    composite = true;
                    break;
                }
                d += 1;
            }
            assert_eq!(
                composite,
                candidate != table[i],
                "prime table entry {} = {}, {} is {}",
                i,
                table[i],
                candidate,
                if composite { "composite" } else { "prime" }
            );
            candidate += 1;
        }
        i += 1;
    }
    return;
}

#[test]
fn test_regression_montgomery() {
    let mut n = Int::new();
    let mut x = Int::new();
    let mut r = Int::new();
    reg_set(&mut n, "8FC686F9FD800FF", 16);
    let rho = _private_int_montgomery_setup(&n);
    assert_eq!(rho.1, Error::None);
    assert_eq!(rho.0, 0x30854E7850D90101);
    let _ = set_i64(&mut n, 16);
    assert_eq!(_private_int_montgomery_setup(&n).1, Error::Invalid_Argument);
    reg_set(&mut n, "10000000000000001", 16);
    assert_eq!(
        _private_int_montgomery_calc_normalization(&mut r, &n),
        Error::None
    );
    reg_expect(&r, "C000000000000001", 16);
    let rho = _private_int_montgomery_setup(&n);
    assert_eq!(rho.1, Error::None);
    reg_set(
        &mut x,
        "40000000000000003FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        16,
    );
    assert_eq!(
        _private_montgomery_reduce_comba(&mut x, &n, rho.0),
        Error::None
    );
    reg_expect(&x, "FFFFFFFFFFFFFFFD", 16);
    reg_set(
        &mut n,
        "95506A7A4B402C9E740B6578A96AB462BFD9A7F2C5882369CFCDD00F7A3D667",
        16,
    );
    assert_eq!(
        _private_int_montgomery_calc_normalization(&mut r, &n),
        Error::None
    );
    reg_expect(
        &r,
        "6AAF9585B4BFD3618BF49A8756954B9D4026580D3A77DC9630322FF085C2999",
        16,
    );
    let rho2 = _private_int_montgomery_setup(&n);
    assert_eq!(rho2.1, Error::None);
    reg_set(&mut x, "95506A7A4B402C9E740B6578A96AB462BFD9A7F2C5882369CFCDD00F7A3D666FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF", 16);
    assert_eq!(
        _private_int_montgomery_reduce(&mut x, &n, rho2.0),
        Error::None
    );
    reg_expect(
        &x,
        "20D2F8791AC260C9F7DF9A39003AB4E265B1B4F825A50332456C2BC1721FC27",
        16,
    );
    return;
}

#[test]
fn test_regression_reduce() {
    let mut m = Int::new();
    let mut mu = Int::new();
    let mut x = Int::new();
    reg_set(&mut m, "B01B03F9BC6ACEC627A855ADB434B24", 16);
    assert_eq!(_private_int_reduce_setup(&mut mu, &m), Error::None);
    reg_set(
        &mut x,
        "38D27C8C27EF5F59FB03CD36D093AAFE36866C63455A133F587EEACE04CDAF",
        16,
    );
    assert_eq!(_private_int_reduce(&mut x, &m, &mu), Error::None);
    reg_expect(&x, "16C5ACF070B1B4A414C13C50F7DCCA3", 16);
    reg_set(&mut m, "1FFFFFFFFFFFFFFFFFFFFFFD", 16);
    let d = _private_int_reduce_2k_setup(&m);
    assert_eq!(d, (3, Error::None));
    reg_set(&mut x, "1FEDCBA9876543210FEDCBA9876543210FEDCBA98765", 16);
    assert_eq!(_private_int_reduce_2k(&mut x, &m, d.0), Error::None);
    reg_expect(&x, "BAC85B05B05C16C16C305AF", 16);
    reg_set(
        &mut m,
        "1FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFCFC7",
        16,
    );
    assert_eq!(_private_int_reduce_2k_setup_l(&mut mu, &m), Error::None);
    reg_expect(&mu, "3039", 16);
    reg_set(&mut x, "3FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF3F180000000000000000000000000000000000000000915CA1B", 16);
    assert_eq!(_private_int_reduce_2k_l(&mut x, &m, &mu), Error::None);
    reg_expect(&x, "1FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFCCBF", 16);
    let cases: [(&str, bool, bool); 4] = [
        ("1FFFFFFFFFFFFFFFFFFFFFFD", true, false),
        ("10000000000000001", false, false),
        ("3FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF", true, true),
        ("0", false, false),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_set(&mut m, cases[i].0, 16);
        let r = _private_int_reduce_is_2k(&m);
        assert_eq!(r.1, Error::None);
        assert_eq!(r.0, cases[i].1);
        let r2 = _private_int_reduce_is_2k_l(&m);
        assert_eq!(r2.1, Error::None);
        assert_eq!(r2.0, cases[i].2);
        i += 1;
    }
    return;
}

#[test]
fn test_regression_invmod_powmod() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut m = Int::new();
    let mut x = Int::new();
    let cases: [(i64, i64, i64, Error); 7] = [
        (-3, 8, 5, Error::None),
        (3, 8, 3, Error::None),
        (5, 1, 0, Error::None),
        (2, 4, 0, Error::Invalid_Argument),
        (0, 7, 0, Error::Invalid_Argument),
        (3, 0, 0, Error::Invalid_Argument),
        (3, -7, 0, Error::Invalid_Argument),
    ];
    let mut i = 0usize;
    while i < cases.len() {
        let _ = int_set_from_integer(&mut a, cases[i].0, false);
        let _ = int_set_from_integer(&mut b, cases[i].1, false);
        let err = internal_int_invmod(&mut x, &a, &b);
        assert_eq!(err, cases[i].3, "invmod({}, {})", cases[i].0, cases[i].1);
        if cases[i].3 == Error::None {
            reg_expect_i64(&x, cases[i].2);
        }
        i += 1;
    }
    let _ = set_i64(&mut a, 3);
    reg_pow2(&mut m, 200, 0);
    assert_eq!(internal_int_invmod(&mut x, &a, &m), Error::None);
    reg_expect(&x, "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB", 16);
    reg_set(&mut m, "B01B03F9BC6ACEC627A855ADB434B24", 16);
    let _ = set_i64(&mut a, 3);
    let _ = set_i64(&mut b, -1);
    assert_eq!(internal_int_powmod(&mut x, &a, &b, &m), Error::None);
    reg_expect(&x, "756757FBD2F1DF2EC51AE3C922CDCC3", 16);
    reg_set(&mut a, "1234567890ABCDEF1234567", 16);
    let _ = int_set_from_integer(&mut b, -0x10001i64, false);
    assert_eq!(internal_int_powmod(&mut x, &a, &b, &m), Error::None);
    reg_expect(&x, "6C24899B925A2548C02B079D0F7851F", 16);
    return;
}

#[test]
fn test_regression_int_out_of_memory_does_not_leak() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut c = Int::new();
    let mut d = Int::new();
    reg_ones(&mut a, 40);
    reg_ones(&mut b, 23);
    let bcopy = b.clone();
    assert_eq!(int_sub_digit(&mut b, &bcopy, 2), Error::None);
    assert_eq!(int_mul(&mut c, &a, &b), Error::None);
    assert_eq!(int_sqr(&mut c, &a), Error::None);
    assert_eq!(int_divmod(Some(&mut c), Some(&mut d), &a, &b), Error::None);
    assert_eq!(int_sqrt(&mut c, &a), Error::None);
    assert_eq!(int_root_n(&mut c, &a, 5), Error::None);
    assert_eq!(int_pow(&mut c, &b, 7), Error::None);
    assert_eq!(int_gcd_lcm(Some(&mut c), Some(&mut d), &a, &b), Error::None);
    assert_eq!(int_log(&a, 7).1, Error::None);
    assert_eq!(factorial(&mut c, 300), Error::None);
    assert_eq!(choose(&mut c, 300, 150), Error::None);
    assert_eq!(internal_int_invmod(&mut c, &b, &a), Error::None);
    assert_eq!(internal_int_powmod(&mut c, &b, &a, &a), Error::None);
    assert_eq!(
        internal_int_is_prime(&b, 2, USE_MILLER_RABIN_ONLY).1,
        Error::None
    );
    assert_eq!(int_itoa_string(&a, 10, false).1, Error::None);
    assert_eq!(int_atoi(&mut c, "123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890", 10, None), Error::None);
    return;
}

#[test]
fn test_leak_big_grow_passes_allocator_error() {
    let mut a = Int::new();
    assert_eq!(int_set_from_integer(&mut a, 12345i32, false), Error::None);
    assert_eq!(internal_int_grow(&mut a, 200, false), Error::None);
    assert_eq!(a.digit.len(), 200);
    assert_eq!(to_dec(&a), "12345");
    assert_eq!(internal_int_shrink(&mut a), Error::None);
    assert!(a.digit.len() < 200);
    assert_eq!(to_dec(&a), "12345");
    return;
}

#[test]
fn test_leak_big_divmod_uninitialized_quotient_oom() {
    let mut n = Int::new();
    let mut d = Int::new();
    assert_eq!(int_atoi(&mut n, "5", 10, None), Error::None);
    assert_eq!(power_of_two(&mut d, 200), Error::None);
    let mut q = Int::new();
    assert_eq!(internal_int_divmod(Some(&mut q), None, &n, &d), Error::None);
    assert_eq!(to_dec(&q), "0");
    return;
}

#[test]
fn test_leak_big_frobenius_underwood_oom() {
    let mut n = Int::new();
    assert_eq!(
        int_atoi(&mut n, "618970019642690137449562111", 10, None),
        Error::None
    );
    let r = internal_int_prime_frobenius_underwood(&n);
    assert_eq!(r.1, Error::None);
    assert!(r.0);
    return;
}

#[test]
fn test_leak_big_int_log_oom_returns_minus_one() {
    let mut a = Int::new();
    assert_eq!(
        int_atoi(&mut a, "123456789012345678901234567890", 10, None),
        Error::None
    );
    let r = internal_int_log(&a, 10);
    assert_eq!(r, (29, Error::None));
    return;
}

#[test]
fn test_leak_big_read_from_ascii_file_oom() {
    let root = std::env::temp_dir().join(format!("\x6fdin-math-big-leak-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    assert!(std::fs::create_dir_all(&root).is_ok());
    const VALUE: &str = "-123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890";
    let path = root.join("value.txt");
    assert!(std::fs::write(&path, format!("{}\n", VALUE)).is_ok());
    let path_s = path.to_string_lossy().to_string();
    let mut b = Int::new();
    assert_eq!(
        internal_int_read_from_ascii_file(&mut b, &path_s, 10),
        Error::None
    );
    assert_eq!(to_dec(&b), VALUE);
    let missing = root.join("missing.txt");
    let missing_s = missing.to_string_lossy().to_string();
    assert_eq!(
        internal_int_read_from_ascii_file(&mut b, &missing_s, 10),
        Error::Cannot_Read_File
    );
    let _ = std::fs::remove_dir_all(&root);
    return;
}

const REG_X_N: &str = "1556BC09CB91215785D99773382DD301C8A91AFA5C7623C4DD";
const REG_X_D: &str = "8FFA5FC6A29D1C6231C6A83B6087BE1D408D4D4BF75093B433";
const REG_Y_N: &str = "748F79FFB25306DDF2B2AEADD8B86A08";
const REG_Y_D: &str = "65545AFEFEC7612E319A2FBAF253374D802EF90D40B086AD6A0D";

#[test]
fn test_regression_rat_multi_digit_gcd() {
    let mut x = Rat::default();
    let mut y = Rat::default();
    let mut z = Rat::default();
    reg_rat_set(&mut x, REG_X_N, REG_X_D, 16);
    reg_rat_set(&mut y, REG_Y_N, REG_Y_D, 16);
    reg_rat_expect(&x, REG_X_N, REG_X_D, 16);
    reg_rat_expect(&y, REG_Y_N, REG_Y_D, 16);
    assert_eq!(rat_add_rat(&mut z, &x, &y), Error::None);
    reg_rat_expect(
        &z,
        "13FFF661A222BC0AFA29BDED29C85533BF3C1",
        "86F19BE3C5BD17EE73DF66C32BCB958E63B27",
        16,
    );
    assert_eq!(rat_sub_rat(&mut z, &x, &y), Error::None);
    reg_rat_expect(
        &z,
        "33FD07D25A52A70CBDF4B56EB1A0FCE67E4B850DD0F9EB4CDFD2F1FA0CD05E31BC579",
        "15EC734F24CAC3C4AE79A8E1470ED97C42268E2A1228456186878BE061E95928F85FFF",
        16,
    );
    let yc = y.clone();
    assert_eq!(rat_div_rat(&mut y, &x, &yc), Error::None);
    reg_rat_expect(
        &y,
        "33FD07D25A52A70CBDF648EFB5DE5EE988309684ECB30275C2D9BA30B1E68F1098D51",
        "19381043D620309E511771BB91728E306C836A51630DEDC7D8",
        16,
    );
    return;
}

#[test]
fn test_regression_rat_one_word_boundary() {
    let mut x = Rat::default();
    let mut y = Rat::default();
    let mut z = Rat::default();
    #[derive(Clone, Copy)]
    enum Op {
        Add,
        Sub,
        Mul,
    }
    struct C {
        op: Op,
        x_num: &'static str,
        x_den: &'static str,
        y_num: &'static str,
        y_den: &'static str,
        num: &'static str,
        den: &'static str,
    }
    let cases: [C; 5] = [
        C {
            op: Op::Add,
            x_num: "9223372036854775807",
            x_den: "3",
            y_num: "9223372036854775807",
            y_den: "6",
            num: "9223372036854775807",
            den: "2",
        },
        C {
            op: Op::Sub,
            x_num: "1",
            x_den: "9223372036854775807",
            y_num: "1",
            y_den: "9223372036854775806",
            num: "-1",
            den: "85070591730234615838173535747377725442",
        },
        C {
            op: Op::Add,
            x_num: "9223372036854775807",
            x_den: "9223372036854775806",
            y_num: "9223372036854775807",
            y_den: "9223372036854775805",
            num: "170141183460469231667123699457900675077",
            den: "85070591730234615819726791673668173830",
        },
        C {
            op: Op::Add,
            x_num: "9223372036854775807",
            x_den: "9223372036854775808",
            y_num: "1",
            y_den: "9223372036854775808",
            num: "1",
            den: "1",
        },
        C {
            op: Op::Mul,
            x_num: "9223372036854775807",
            x_den: "9223372036854775806",
            y_num: "9223372036854775806",
            y_den: "9223372036854775807",
            num: "1",
            den: "1",
        },
    ];
    let mut i = 0usize;
    while i < cases.len() {
        reg_rat_set(&mut x, cases[i].x_num, cases[i].x_den, 10);
        reg_rat_set(&mut y, cases[i].y_num, cases[i].y_den, 10);
        let err = match cases[i].op {
            Op::Add => rat_add_rat(&mut z, &x, &y),
            Op::Sub => rat_sub_rat(&mut z, &x, &y),
            Op::Mul => rat_mul_rat(&mut z, &x, &y),
        };
        assert_eq!(err, Error::None);
        reg_rat_expect(&z, cases[i].num, cases[i].den, 10);
        i += 1;
    }
    return;
}

#[test]
fn test_regression_rat_int_operand_aliasing() {
    let mut x = Rat::default();
    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let xc = x.clone();
    assert_eq!(rat_add_int(&mut x, &xc, &xc.b), Error::None);
    reg_rat_expect(&x, "11", "3", 10);
    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let xc = x.clone();
    assert_eq!(rat_div_int(&mut x, &xc, &xc.a), Error::None);
    reg_rat_expect(&x, "1", "3", 10);
    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let xc = x.clone();
    assert_eq!(int_div_rat(&mut x, &xc.a, &xc), Error::None);
    reg_rat_expect(&x, "3", "1", 10);
    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let xc = x.clone();
    assert_eq!(int_div_rat(&mut x, &xc.b, &xc), Error::None);
    reg_rat_expect(&x, "9", "2", 10);
    assert_eq!(rat_set_frac_digit(&mut x, 2, 3), Error::None);
    let xc = x.clone();
    assert_eq!(int_sub_rat(&mut x, &xc.b, &xc), Error::None);
    reg_rat_expect(&x, "7", "3", 10);
    assert_eq!(rat_set_frac_digit(&mut x, 1, 2), Error::None);
    let xc = x.clone();
    assert_eq!(rat_add_int(&mut x, &xc, &xc.a), Error::None);
    reg_rat_expect(&x, "3", "2", 10);
    reg_rat_set(&mut x, REG_X_N, REG_X_D, 16);
    let xc = x.clone();
    assert_eq!(int_div_rat(&mut x, &xc.b, &xc), Error::None);
    reg_rat_expect(&x, "50F9ABDF1D762761B0C92921748E982529E75FBDC5103E5688ED0390F6CB4C1631E7FCB84C7C3E75ACFDB6A642425169C229", REG_X_N, 16);
    reg_rat_set(&mut x, REG_X_N, REG_X_D, 16);
    let xc = x.clone();
    assert_eq!(int_div_rat(&mut x, &xc.a, &xc), Error::None);
    reg_rat_expect(&x, REG_X_D, "1", 16);
    reg_rat_set(&mut x, REG_X_N, REG_X_D, 16);
    let xc = x.clone();
    assert_eq!(rat_mul_int(&mut x, &xc, &xc.b), Error::None);
    reg_rat_expect(&x, REG_X_N, "1", 16);
    reg_rat_set(&mut x, REG_X_N, REG_X_D, 16);
    let xc = x.clone();
    assert_eq!(int_sub_rat(&mut x, &xc.a, &xc), Error::None);
    reg_rat_expect(&x, "C0051B8D8B1EB05F19B6CAC58F44D96B08F69AFA67399F9679A330B36F91A3BB17E5D9FDACE940F1B150DF99D6A544ED72A", REG_X_D, 16);
    return;
}

#[test]
fn test_regression_rat_set_float() {
    let mut r = Rat::default();
    assert_eq!(rat_set_f32(&mut r, 0.1f32), Error::None);
    reg_rat_expect(&r, "13421773", "134217728", 10);
    assert_eq!(rat_set_f16(&mut r, f16::from_f64(0.1)), Error::None);
    reg_rat_expect(&r, "819", "8192", 10);
    let mut g = Int::new();
    let mut bits = 0u32;
    while bits < 0x10000 {
        if (bits & 0x7c00) == 0x7c00 {
            bits += 1;
            continue;
        }
        let f = f16::from_bits(bits as u16);
        assert_eq!(rat_set_f16(&mut r, f), Error::None);
        assert_eq!(int_gcd(&mut g, &r.a, &r.b), Error::None);
        let one = int_equals_digit(&g, 1).0;
        let positive = is_positive(&r.b).0;
        let back = rat_to_f16(&r);
        assert_eq!(back.2, Error::None);
        assert!(
            one && positive && back.1 && back.0 == f,
            "f16 bits {:4x}: reduced={} exact={} back={:?}",
            bits,
            one && positive,
            back.1,
            back.0
        );
        bits += 1;
    }
    return;
}

#[test]
fn test_regression_rat_to_float() {
    let mut r = Rat::default();
    let f16_cases: [(&str, &str, u16, bool); 10] = [
        ("65519", "1", 0x7bff, false),
        ("65520", "1", 0x7c00, false),
        ("1", "10", 0x2e66, false),
        ("3", "67108864", 0x0001, false),
        ("3", "33554432", 0x0002, false),
        ("2047", "1024", 0x3fff, true),
        ("1", "3", 0x3555, false),
        ("2047", "3", 0x6155, false),
        ("-2", "2047", 0x9401, false),
        ("1", "2047", 0x1001, false),
    ];
    let mut i = 0usize;
    while i < f16_cases.len() {
        reg_rat_set(&mut r, f16_cases[i].0, f16_cases[i].1, 10);
        let res = rat_to_f16(&r);
        assert_eq!(res.2, Error::None);
        assert!(
            res.0.to_bits() == f16_cases[i].2 && res.1 == f16_cases[i].3,
            "{}/{}: f16 bits {:4x} exact {}",
            f16_cases[i].0,
            f16_cases[i].1,
            res.0.to_bits(),
            res.1
        );
        i += 1;
    }
    let f32_cases: [(&str, &str, u32, bool); 6] = [
        ("16777217", "1", 0x4b800000, false),
        ("16777219", "1", 0x4b800002, false),
        ("-2", "3", 0xbf2aaaab, false),
        (
            "1",
            "713623846352979940529142984724747568191373312",
            0x00000001,
            true,
        ),
        (
            "3",
            "2854495385411919762116571938898990272765493248",
            0x00000001,
            false,
        ),
        ("1", "16777215", 0x33800001, false),
    ];
    i = 0;
    while i < f32_cases.len() {
        reg_rat_set(&mut r, f32_cases[i].0, f32_cases[i].1, 10);
        let res = rat_to_f32(&r);
        assert_eq!(res.2, Error::None);
        assert!(
            res.0.to_bits() == f32_cases[i].2 && res.1 == f32_cases[i].3,
            "{}/{}: f32 bits {:8x} exact {}",
            f32_cases[i].0,
            f32_cases[i].1,
            res.0.to_bits(),
            res.1
        );
        i += 1;
    }
    let f64_cases: [(&str, &str, u64, bool); 8] = [
        ("9007199254740993", "1", 0x4340000000000000, false),
        ("9007199254740995", "1", 0x4340000000000002, false),
        ("1", "3", 0x3fd5555555555555, false),
        (
            "18014398509481983",
            "18014398509481984",
            0x3ff0000000000000,
            false,
        ),
        (
            "9007199254740991",
            "4503599627370496",
            0x3fffffffffffffff,
            true,
        ),
        ("9007199254740991", "3", 0x4325555555555555, false),
        (
            "9007199254740991",
            "9007199254740990",
            0x3ff0000000000001,
            false,
        ),
        (
            "7405100827744127",
            "4544324125120101",
            0x3ffa128b5ba025f3,
            false,
        ),
    ];
    i = 0;
    while i < f64_cases.len() {
        reg_rat_set(&mut r, f64_cases[i].0, f64_cases[i].1, 10);
        let res = rat_to_f64(&r);
        assert_eq!(res.2, Error::None);
        assert!(
            res.0.to_bits() == f64_cases[i].2 && res.1 == f64_cases[i].3,
            "{}/{}: f64 bits {:16x} exact {}",
            f64_cases[i].0,
            f64_cases[i].1,
            res.0.to_bits(),
            res.1
        );
        i += 1;
    }
    let mut n = Int::new();
    let mut d = Int::new();
    let big_cases: [(i64, u64); 2] = [(0, 0x7ff0000000000000), (-1, 0x7fefffffffffffff)];
    i = 0;
    while i < big_cases.len() {
        reg_pow2(&mut n, 54, -1);
        let ncopy = n.clone();
        assert_eq!(int_shl(&mut n, &ncopy, 970), Error::None);
        let _ = int_set_from_integer(&mut d, big_cases[i].0, false);
        let ncopy2 = n.clone();
        assert_eq!(int_add(&mut n, &ncopy2, &d), Error::None);
        let _ = set_i64(&mut d, 1);
        assert_eq!(rat_set_frac_int(&mut r, &n, &d), Error::None);
        let res = rat_to_f64(&r);
        assert_eq!(res.2, Error::None);
        assert!(
            res.0.to_bits() == big_cases[i].1 && !res.1,
            "2^1024 - 2^970 {:+}: f64 bits {:16x} exact {}",
            big_cases[i].0,
            res.0.to_bits(),
            res.1
        );
        i += 1;
    }
    reg_pow2(&mut n, 1075, 1);
    reg_pow2(&mut d, 2150, 0);
    assert_eq!(rat_set_frac_int(&mut r, &n, &d), Error::None);
    let res = rat_to_f64(&r);
    assert_eq!(res.2, Error::None);
    assert!(
        res.0.to_bits() == 1 && !res.1,
        "(2^1075 + 1)/2^2150: f64 bits {:16x} exact {}",
        res.0.to_bits(),
        res.1
    );
    return;
}

#[test]
fn test_regression_rat_predicates() {
    let mut r = Rat::default();
    let mut s = Rat::default();
    let zero_value = Rat::default();
    assert_eq!(rat_sign(&zero_value), Sign::Zero_or_Positive);
    assert_eq!(rat_is_even(&zero_value), (true, Error::None));
    assert_eq!(rat_set_frac_digit(&mut r, 0, 1), Error::None);
    assert_eq!(rat_sign(&r), Sign::Zero_or_Positive);
    assert_eq!(rat_is_positive(&r), (true, Error::None));
    assert_eq!(rat_is_negative(&r), (false, Error::None));
    assert_eq!(rat_is_even(&r), (true, Error::None));
    assert_eq!(rat_is_odd(&r), (false, Error::None));
    assert!(rat_is_int(&r));
    reg_rat_set(&mut r, "-1", "2", 10);
    assert_eq!(rat_sign(&r), Sign::Negative);
    assert_eq!(rat_is_negative(&r), (true, Error::None));
    assert_eq!(rat_is_even(&r), (false, Error::None));
    assert_eq!(rat_is_odd(&r), (false, Error::None));
    assert!(!rat_is_int(&r));
    reg_rat_set(&mut r, "-4", "1", 10);
    assert_eq!(rat_is_even(&r), (true, Error::None));
    assert_eq!(rat_is_odd(&r), (false, Error::None));
    reg_rat_set(&mut r, "5", "1", 10);
    assert_eq!(rat_is_odd(&r), (true, Error::None));
    assert_eq!(rat_set_frac_digit(&mut r, 10, 4), Error::None);
    reg_rat_expect(&r, "5", "2", 10);
    assert_eq!(rat_set_frac_digit(&mut r, 10, 0), Error::Division_by_Zero);
    assert_eq!(rat_set_frac_digit(&mut r, 1, 2), Error::None);
    assert_eq!(rat_set_frac_digit(&mut s, 3, 4), Error::None);
    rat_swap(&mut r, &mut s);
    reg_rat_expect(&r, "3", "4", 10);
    reg_rat_expect(&s, "1", "2", 10);
    return;
}

#[test]
fn test_regression_rat_norm() {
    let mut r = Rat::default();
    reg_pow2(&mut r.a, 200, 0);
    let acopy = r.a.clone();
    assert_eq!(int_mul_digit(&mut r.a, &acopy, 6), Error::None);
    let acopy = r.a.clone();
    assert_eq!(int_neg(&mut r.a, &acopy), Error::None);
    reg_pow2(&mut r.b, 200, 0);
    let bcopy = r.b.clone();
    assert_eq!(int_mul_digit(&mut r.b, &bcopy, 4), Error::None);
    let bcopy = r.b.clone();
    assert_eq!(int_neg(&mut r.b, &bcopy), Error::None);
    assert_eq!(internal_rat_norm(&mut r), Error::None);
    reg_rat_expect(&r, "3", "2", 10);
    let _ = set_i64(&mut r.a, 6);
    let _ = set_i64(&mut r.b, -4);
    assert_eq!(internal_rat_norm(&mut r), Error::None);
    reg_rat_expect(&r, "-3", "2", 10);
    let _ = set_i64(&mut r.a, 0);
    let _ = set_i64(&mut r.b, -5);
    assert_eq!(internal_rat_norm(&mut r), Error::None);
    reg_rat_expect(&r, "0", "1", 10);
    return;
}

#[test]
fn test_regression_rat_out_of_memory_does_not_leak() {
    let mut x = Rat::default();
    let mut y = Rat::default();
    let mut d = Rat::default();
    let mut n = Int::new();
    reg_rat_set(&mut x, REG_X_N, REG_X_D, 16);
    reg_rat_set(&mut y, REG_Y_N, REG_Y_D, 16);
    reg_set(&mut n, REG_X_D, 16);
    assert_eq!(rat_add_rat(&mut d, &x, &y), Error::None);
    assert_eq!(rat_sub_rat(&mut d, &x, &y), Error::None);
    let ycopy = y.clone();
    assert_eq!(rat_div_rat(&mut y, &x, &ycopy), Error::None);
    reg_rat_set(&mut y, REG_Y_N, REG_Y_D, 16);
    assert_eq!(rat_compare(&x, &y).1, Error::None);
    assert_eq!(rat_to_f64(&x).2, Error::None);
    assert_eq!(rat_set_frac_int(&mut d, &n, &x.a), Error::None);
    assert_eq!(rat_add_int(&mut d, &x, &n), Error::None);
    assert_eq!(rat_mul_int(&mut d, &x, &n), Error::None);
    assert_eq!(rat_div_int(&mut d, &x, &n), Error::None);
    assert_eq!(int_sub_rat(&mut d, &n, &x), Error::None);
    assert_eq!(int_div_rat(&mut d, &n, &x), Error::None);
    return;
}

#[test]
fn test_regression_rat_allocator_argument() {
    let mut x = Rat::default();
    let mut y = Rat::default();
    let mut d = Rat::default();
    let mut n = Int::new();
    let mut num = Int::new();
    let mut den = Int::new();
    assert_eq!(int_atoi(&mut num, REG_X_N, 16, None), Error::None);
    assert_eq!(int_atoi(&mut den, REG_X_D, 16, None), Error::None);
    assert_eq!(rat_set_frac_int(&mut x, &num, &den), Error::None);
    assert_eq!(int_atoi(&mut num, REG_Y_N, 16, None), Error::None);
    assert_eq!(int_atoi(&mut den, REG_Y_D, 16, None), Error::None);
    assert_eq!(rat_set_frac_int(&mut y, &num, &den), Error::None);
    assert_eq!(int_atoi(&mut n, REG_X_D, 16, None), Error::None);
    assert_eq!(rat_add_rat(&mut d, &x, &y), Error::None);
    assert_eq!(rat_sub_rat(&mut d, &x, &y), Error::None);
    assert_eq!(rat_mul_rat(&mut d, &x, &y), Error::None);
    assert_eq!(rat_div_rat(&mut d, &x, &y), Error::None);
    let ycopy = y.clone();
    assert_eq!(rat_div_rat(&mut y, &x, &ycopy), Error::None);
    assert_eq!(rat_compare(&x, &y).1, Error::None);
    assert_eq!(rat_add_int(&mut d, &x, &n), Error::None);
    assert_eq!(rat_div_int(&mut d, &x, &n), Error::None);
    assert_eq!(int_sub_rat(&mut d, &n, &x), Error::None);
    assert_eq!(rat_set_rat(&mut d, &x), Error::None);
    let dc = d.clone();
    assert_eq!(int_div_rat(&mut d, &dc.a, &dc), Error::None);
    assert_eq!(rat_to_f64(&x).2, Error::None);
    assert_eq!(rat_to_f16(&x).2, Error::None);
    assert_eq!(rat_set_f64(&mut d, 1e300), Error::None);
    assert_eq!(rat_set_f64(&mut d, 1e-300), Error::None);
    let _ = set_i64(&mut d.a, 6);
    let _ = set_i64(&mut d.b, -4);
    assert_eq!(internal_rat_norm(&mut d), Error::None);
    return;
}
