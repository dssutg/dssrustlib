use crate::big_test_util::*;
use crate::common::*;
use crate::int::*;
use crate::private::*;

fn ones(a: &mut Int, limbs: isize) {
    let _ = power_of_two(a, limbs * _DIGIT_BITS as isize);
    let _ = sub_digit_assign(a, 1);
    return;
}

fn ones_product(e: &mut Int, tmp: &mut Int, m: isize, n: isize) {
    let _ = power_of_two(e, (m + n) * _DIGIT_BITS as isize);
    let _ = add_digit_assign(e, 1);
    let _ = power_of_two(tmp, m * _DIGIT_BITS as isize);
    let ecopy = e.clone();
    let _ = int_sub(e, &ecopy, tmp);
    let _ = power_of_two(tmp, n * _DIGIT_BITS as isize);
    let ecopy = e.clone();
    let _ = int_sub(e, &ecopy, tmp);
    return;
}

fn random_limbs(a: &mut Int, tmp: &mut Int, limbs: isize) {
    let _ = int_random(a, limbs * _DIGIT_BITS as isize - 1);
    let _ = power_of_two(tmp, limbs * _DIGIT_BITS as isize - 1);
    let acopy = a.clone();
    let _ = int_add(a, &acopy, tmp);
    return;
}

#[test]
fn test_cutoffs_mul() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut c = Int::new();
    let mut e = Int::new();
    let mut tmp = Int::new();
    let mut m = 1isize;
    while m <= 24 {
        let mut n = 1isize;
        while n <= 24 {
            ones(&mut a, m);
            ones(&mut b, n);
            ones_product(&mut e, &mut tmp, m, n);
            assert_eq!(int_mul(&mut c, &a, &b), Error::None);
            assert!(
                int_equals(&c, &e).0,
                "mul of {} and {} limbs of ones is wrong",
                m,
                n
            );
            random_limbs(&mut a, &mut tmp, m);
            random_limbs(&mut b, &mut tmp, n);
            assert_eq!(int_mul(&mut c, &a, &b), Error::None);
            let digits = a.used as isize + b.used as isize + 1;
            assert_eq!(_private_int_mul(&mut e, &a, &b, digits), Error::None);
            let _ = clamp(&mut e);
            assert!(
                int_equals(&c, &e).0,
                "mul of random {} and {} limbs differs from schoolbook",
                m,
                n
            );
            n += 1;
        }
        m += 1;
    }
    return;
}

#[test]
fn test_cutoffs_sqr() {
    let mut a = Int::new();
    let mut c = Int::new();
    let mut e = Int::new();
    let mut tmp = Int::new();
    let mut m = 1isize;
    while m <= 60 {
        ones(&mut a, m);
        ones_product(&mut e, &mut tmp, m, m);
        assert_eq!(int_sqr(&mut c, &a), Error::None);
        assert!(int_equals(&c, &e).0, "sqr of {} limbs of ones is wrong", m);
        random_limbs(&mut a, &mut tmp, m);
        assert_eq!(int_sqr(&mut c, &a), Error::None);
        assert_eq!(_private_int_sqr(&mut e, &a), Error::None);
        let _ = clamp(&mut e);
        assert!(
            int_equals(&c, &e).0,
            "sqr of random {} limbs differs from schoolbook",
            m
        );
        m += 1;
    }
    return;
}

#[test]
fn test_cutoffs_divmod() {
    let mut a = Int::new();
    let mut b = Int::new();
    let mut q = Int::new();
    let mut r = Int::new();
    let mut q2 = Int::new();
    let mut r2 = Int::new();
    let mut c = Int::new();
    let mut tmp = Int::new();
    let mut m = 1isize;
    while m <= 48 {
        let mut n = 1isize;
        while n <= m {
            let mut pattern = 0usize;
            while pattern < 4 {
                if pattern == 0 {
                    ones(&mut a, m);
                    ones(&mut b, n);
                } else {
                    random_limbs(&mut a, &mut tmp, m);
                    random_limbs(&mut b, &mut tmp, n);
                    if pattern & 1 == 1 {
                        let _ = neg_assign(&mut a);
                    }
                    if pattern & 2 == 2 {
                        let _ = neg_assign(&mut b);
                    }
                }
                assert_eq!(int_divmod(Some(&mut q), Some(&mut r), &a, &b), Error::None);
                assert_eq!(
                    _private_int_div_school(&mut q2, &mut r2, &a, &b),
                    Error::None
                );
                assert!(
                    int_equals(&q, &q2).0 && int_equals(&r, &r2).0,
                    "divmod of {} by {} limbs (pattern {}) differs from schoolbook",
                    m,
                    n,
                    pattern
                );
                let _ = int_mul(&mut c, &q, &b);
                let ccopy = c.clone();
                let _ = int_add(&mut c, &ccopy, &r);
                assert!(
                    int_equals(&c, &a).0,
                    "divmod of {} by {} limbs (pattern {}) doesn't round-trip",
                    m,
                    n,
                    pattern
                );
                assert!(
                    int_less_than_abs(&r, &b).0,
                    "divmod of {} by {} limbs (pattern {}): remainder isn't below the divisor",
                    m,
                    n,
                    pattern
                );
                assert_eq!(
                    _private_int_div_recursive(&mut q2, &mut r2, &a, &b),
                    Error::None
                );
                assert!(
                    int_equals(&q, &q2).0 && int_equals(&r, &r2).0,
                    "recursive division of {} by {} limbs (pattern {}) differs from schoolbook",
                    m,
                    n,
                    pattern
                );
                pattern += 1;
            }
            n += 1;
        }
        m += 1;
    }
    return;
}

#[test]
fn test_cutoffs_factorial() {
    let mut res = Int::new();
    let mut e = Int::new();
    let _ = set_i64(&mut e, 1);
    let mut n = 0isize;
    while n <= 300 {
        if n > 1 {
            let ecopy = e.clone();
            let _ = int_mul_digit(&mut e, &ecopy, n as DIGIT);
        }
        assert_eq!(factorial(&mut res, n), Error::None);
        assert!(int_equals(&res, &e).0, "factorial({}) is wrong", n);
        n += 1;
    }
    return;
}
