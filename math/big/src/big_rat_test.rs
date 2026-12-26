// All test vectors and assertions are preserved; allocator plumbing is Rust ownership.

use crate::big_test_util::*;
use crate::common::*;
use crate::int::*;
use crate::rat::*;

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

fn random_int(rng: &mut Test_Rng, x: &mut Int, bits: isize) {
    let _ = int_random(x, bits);
    if rng.next_below(2) == 0 {
        let c = x.clone();
        let _ = int_neg(x, &c);
    }
    return;
}

fn random_sign(rng: &mut Test_Rng, x: &mut Int) {
    if rng.next_below(2) == 0 {
        let c = x.clone();
        let _ = int_neg(x, &c);
    }
    return;
}

fn nonzero(x: &mut Int) {
    if internal_int_is_zero(x) {
        let _ = int_set_from_integer(x, 1i32, false);
    }
    return;
}

fn den_copy(r: &Rat) -> Int {
    let mut d = Int::new();
    if r.b.used == 0 {
        let _ = int_set_from_integer(&mut d, 1i32, false);
    } else {
        let _ = int_copy(&mut d, &r.b, false);
    }
    return d;
}

fn den_is_one(r: &Rat) -> bool {
    return r.b.used == 0 || (r.b.used == 1 && r.b.digit[0] == 1);
}

fn set_rat(r: &mut Rat, n: &Int, d: &Int) {
    let mut g = Int::new();
    let mut nn = Int::new();
    let mut dd = Int::new();
    let _ = int_gcd(&mut g, n, d);
    let _ = int_div(&mut nn, n, &g);
    let _ = int_div(&mut dd, d, &g);
    if dd.sign == Sign::Negative {
        let _ = neg_assign(&mut nn);
        let _ = neg_assign(&mut dd);
    }
    let _ = int_copy(&mut r.a, &nn, false);
    let _ = int_copy(&mut r.b, &dd, false);
    return;
}

fn copy_rat(dst: &mut Rat, src: &Rat) {
    let _ = int_copy(&mut dst.a, &src.a, false);
    let _ = int_copy(&mut dst.b, &src.b, false);
    return;
}

fn rat_str(r: &Rat) -> String {
    if r.b.used == 0 {
        return format!("{}/<unset>", to_dec(&r.a));
    }
    return format!("{}/{}", to_dec(&r.a), to_dec(&r.b));
}

fn rat_problem(r: &Rat, n: &Int, d: &Int) -> &'static str {
    if r.b.used == 0 {
        return "denominator not set";
    }
    let den = den_copy(r);
    let mut l = Int::new();
    let mut rr = Int::new();
    let mut g = Int::new();
    let _ = int_mul(&mut l, &r.a, d);
    let _ = int_mul(&mut rr, n, &den);
    let equal = int_equals(&l, &rr);
    if !equal.0 {
        return "wrong value";
    }
    if den.sign == Sign::Negative || den.used == 0 || r.b.sign == Sign::Negative {
        return "denominator not positive";
    }
    if r.a.used == 0 {
        let one = int_equals_digit(&den, 1);
        if !one.0 {
            return "zero with a denominator other than 1";
        }
        if r.a.sign == Sign::Negative {
            return "negative zero";
        }
        return "";
    }
    let _ = int_gcd(&mut g, &r.a, &den);
    let one = int_equals_digit(&g, 1);
    if !one.0 {
        return "not reduced";
    }
    return "";
}

fn expect_rat(r: &Rat, n: &Int, d: &Int, what: &str) -> bool {
    let problem = rat_problem(r, n, d);
    if problem != "" {
        panic!(
            "{}: got {}, want {}/{}: {}",
            what,
            rat_str(r),
            to_dec(n),
            to_dec(d),
            problem
        );
    }
    return true;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bin_Op {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Int_Op {
    Rat_Add_Int,
    Rat_Sub_Int,
    Rat_Mul_Int,
    Rat_Div_Int,
    Int_Add_Rat,
    Int_Sub_Rat,
    Int_Mul_Rat,
    Int_Div_Rat,
}

fn apply_bin_op(op: Bin_Op, dst: &mut Rat, x: &Rat, y: &Rat) -> Error {
    match op {
        Bin_Op::Add => return rat_add_rat(dst, x, y),
        Bin_Op::Sub => return rat_sub_rat(dst, x, y),
        Bin_Op::Mul => return rat_mul_rat(dst, x, y),
        Bin_Op::Div => return rat_div_rat(dst, x, y),
    }
}

fn apply_int_op(op: Int_Op, dst: &mut Rat, x: &Rat, n: &Int) -> Error {
    match op {
        Int_Op::Rat_Add_Int => return rat_add_int(dst, x, n),
        Int_Op::Rat_Sub_Int => return rat_sub_int(dst, x, n),
        Int_Op::Rat_Mul_Int => return rat_mul_int(dst, x, n),
        Int_Op::Rat_Div_Int => return rat_div_int(dst, x, n),
        Int_Op::Int_Add_Rat => return int_add_rat(dst, n, x),
        Int_Op::Int_Sub_Rat => return int_sub_rat(dst, n, x),
        Int_Op::Int_Mul_Rat => return int_mul_rat(dst, n, x),
        Int_Op::Int_Div_Rat => return int_div_rat(dst, n, x),
    }
}

fn reference_bin_op(op: Bin_Op, n: &mut Int, d: &mut Int, x: &Rat, y: &Rat) -> bool {
    let den_x = den_copy(x);
    let den_y = den_copy(y);
    let mut t = Int::new();
    match op {
        Bin_Op::Add => {
            let _ = int_mul(n, &x.a, &den_y);
            let _ = int_mul(&mut t, &y.a, &den_x);
            let _ = add_assign(n, &t);
            let _ = int_mul(d, &den_x, &den_y);
        }
        Bin_Op::Sub => {
            let _ = int_mul(n, &x.a, &den_y);
            let _ = int_mul(&mut t, &y.a, &den_x);
            let _ = sub_assign(n, &t);
            let _ = int_mul(d, &den_x, &den_y);
        }
        Bin_Op::Mul => {
            let _ = int_mul(n, &x.a, &y.a);
            let _ = int_mul(d, &den_x, &den_y);
        }
        Bin_Op::Div => {
            if y.a.used == 0 {
                return false;
            }
            let _ = int_mul(n, &x.a, &den_y);
            let _ = int_mul(d, &den_x, &y.a);
        }
    }
    return true;
}

fn expect_same(got: &Rat, want: &Rat, op_name: &str, x: &Rat, y: &Rat, alias: &str) -> bool {
    let a_equal = int_equals(&got.a, &want.a);
    let b_equal = int_equals(&got.b, &want.b);
    if !(a_equal.0 && b_equal.0) || got.a.sign != want.a.sign || got.b.used == 0 {
        panic!(
            "{}({}, {}) {} = {}, want {}",
            op_name,
            rat_str(x),
            rat_str(y),
            alias,
            rat_str(got),
            rat_str(want)
        );
    }
    return true;
}

fn op_name_bin(op: Bin_Op) -> &'static str {
    match op {
        Bin_Op::Add => return "Add",
        Bin_Op::Sub => return "Sub",
        Bin_Op::Mul => return "Mul",
        Bin_Op::Div => return "Div",
    }
}

fn op_name_int(op: Int_Op) -> &'static str {
    match op {
        Int_Op::Rat_Add_Int => return "Rat_Add_Int",
        Int_Op::Rat_Sub_Int => return "Rat_Sub_Int",
        Int_Op::Rat_Mul_Int => return "Rat_Mul_Int",
        Int_Op::Rat_Div_Int => return "Rat_Div_Int",
        Int_Op::Int_Add_Rat => return "Int_Add_Rat",
        Int_Op::Int_Sub_Rat => return "Int_Sub_Rat",
        Int_Op::Int_Mul_Rat => return "Int_Mul_Rat",
        Int_Op::Int_Div_Rat => return "Int_Div_Rat",
    }
}

fn check_bin_op(op: Bin_Op, x: &Rat, y: &Rat) -> bool {
    let mut n = Int::new();
    let mut d = Int::new();
    let valid = reference_bin_op(op, &mut n, &mut d, x, y);
    let mut z = Rat::default();
    let err = apply_bin_op(op, &mut z, x, y);
    let want = if valid {
        Error::None
    } else {
        Error::Division_by_Zero
    };
    assert_eq!(
        err,
        want,
        "{}({}, {}) err",
        op_name_bin(op),
        rat_str(x),
        rat_str(y)
    );
    if !valid {
        return true;
    }
    let problem = rat_problem(&z, &n, &d);
    if problem != "" {
        panic!(
            "{}({}, {}) = {}, want {}/{}: {}",
            op_name_bin(op),
            rat_str(x),
            rat_str(y),
            rat_str(&z),
            to_dec(&n),
            to_dec(&d),
            problem
        );
    }
    let mut w = Rat::default();
    copy_rat(&mut w, x);
    let err = {
        let wc = w.clone();
        apply_bin_op(op, &mut w, &wc, y)
    };
    assert_eq!(err, Error::None);
    expect_same(&w, &z, op_name_bin(op), x, y, "dst=x");
    copy_rat(&mut w, y);
    let err = {
        let wc = w.clone();
        apply_bin_op(op, &mut w, x, &wc)
    };
    assert_eq!(err, Error::None);
    return expect_same(&w, &z, op_name_bin(op), x, y, "dst=y");
}

fn check_bin_op_self(op: Bin_Op, x: &Rat) -> bool {
    let mut n = Int::new();
    let mut d = Int::new();
    let valid = reference_bin_op(op, &mut n, &mut d, x, x);
    let mut z = Rat::default();
    let err = apply_bin_op(op, &mut z, x, x);
    let want = if valid {
        Error::None
    } else {
        Error::Division_by_Zero
    };
    assert_eq!(
        err,
        want,
        "{}({}, {}) err",
        op_name_bin(op),
        rat_str(x),
        rat_str(x)
    );
    if !valid {
        return true;
    }
    let problem = rat_problem(&z, &n, &d);
    if problem != "" {
        panic!(
            "{}({}, {}) = {}, want {}/{}: {}",
            op_name_bin(op),
            rat_str(x),
            rat_str(x),
            rat_str(&z),
            to_dec(&n),
            to_dec(&d),
            problem
        );
    }
    let mut w = Rat::default();
    copy_rat(&mut w, x);
    let wcopy = w.clone();
    let err = apply_bin_op(op, &mut w, &wcopy, &wcopy);
    assert_eq!(err, Error::None);
    return expect_same(&w, &z, op_name_bin(op), x, x, "dst=x=y");
}

fn check_int_op(op: Int_Op, x: &Rat, n: &Int) -> bool {
    let mut nr = Rat::default();
    let _ = int_copy(&mut nr.a, n, false);
    let _ = int_set_from_integer(&mut nr.b, 1i32, false);
    let mut want_n = Int::new();
    let mut want_d = Int::new();
    let valid: bool;
    match op {
        Int_Op::Rat_Add_Int => {
            valid = reference_bin_op(Bin_Op::Add, &mut want_n, &mut want_d, x, &nr)
        }
        Int_Op::Rat_Sub_Int => {
            valid = reference_bin_op(Bin_Op::Sub, &mut want_n, &mut want_d, x, &nr)
        }
        Int_Op::Rat_Mul_Int => {
            valid = reference_bin_op(Bin_Op::Mul, &mut want_n, &mut want_d, x, &nr)
        }
        Int_Op::Rat_Div_Int => {
            valid = reference_bin_op(Bin_Op::Div, &mut want_n, &mut want_d, x, &nr)
        }
        Int_Op::Int_Add_Rat => {
            valid = reference_bin_op(Bin_Op::Add, &mut want_n, &mut want_d, &nr, x)
        }
        Int_Op::Int_Sub_Rat => {
            valid = reference_bin_op(Bin_Op::Sub, &mut want_n, &mut want_d, &nr, x)
        }
        Int_Op::Int_Mul_Rat => {
            valid = reference_bin_op(Bin_Op::Mul, &mut want_n, &mut want_d, &nr, x)
        }
        Int_Op::Int_Div_Rat => {
            valid = reference_bin_op(Bin_Op::Div, &mut want_n, &mut want_d, &nr, x)
        }
    }
    let mut z = Rat::default();
    let err = apply_int_op(op, &mut z, x, n);
    let want = if valid {
        Error::None
    } else {
        Error::Division_by_Zero
    };
    assert_eq!(
        err,
        want,
        "{}({}, {}) err",
        op_name_int(op),
        rat_str(x),
        rat_str(&nr)
    );
    if !valid {
        return true;
    }
    let problem = rat_problem(&z, &want_n, &want_d);
    if problem != "" {
        panic!(
            "{}({}, {}) = {}, want {}/{}: {}",
            op_name_int(op),
            rat_str(x),
            rat_str(&nr),
            rat_str(&z),
            to_dec(&want_n),
            to_dec(&want_d),
            problem
        );
    }
    let mut w = Rat::default();
    copy_rat(&mut w, x);
    let err = {
        let wc = w.clone();
        apply_int_op(op, &mut w, &wc, n)
    };
    assert_eq!(err, Error::None);
    return expect_same(&w, &z, op_name_int(op), x, &nr, "dst=x");
}

fn check_compare(x: &Rat, y: &Rat) -> bool {
    let den_x = den_copy(x);
    let den_y = den_copy(y);
    let mut l = Int::new();
    let mut r = Int::new();
    let _ = int_mul(&mut l, &x.a, &den_y);
    let _ = int_mul(&mut r, &y.a, &den_x);
    let want = int_compare(&l, &r);
    let got = rat_compare(x, y);
    if got.0 != want.0 || got.1 != Error::None {
        panic!(
            "compare({}, {}) = {}, {:?}; want {}",
            rat_str(x),
            rat_str(y),
            got.0,
            got.1,
            want.0
        );
    }
    return true;
}

struct Pool {
    rats: Vec<Rat>,
    ints: Vec<Int>,
}

fn pool_add(pool: &mut Pool, n: &Int, d: &Int) {
    let mut r = Rat::default();
    set_rat(&mut r, n, d);
    pool.rats.push(r);
    return;
}

fn make_pool(rng: &mut Test_Rng) -> Pool {
    let mut pool = Pool {
        rats: Vec::with_capacity(56),
        ints: Vec::with_capacity(16),
    };
    let mut n = Int::new();
    let mut d = Int::new();
    let mut smooth = Int::new();
    let mut shared = Int::new();
    let _ = int_set_from_integer(&mut smooth, 720720i32, false);
    random_int(rng, &mut shared, 140);
    let _ = abs_assign(&mut shared);
    let _ = add_digit_assign(&mut shared, 1);

    let _ = int_set_from_integer(&mut n, 0i32, false);
    let _ = int_set_from_integer(&mut d, 1i32, false);
    pool_add(&mut pool, &n, &d);
    pool.rats.push(Rat::default());

    let boundary: [u64; 8] = [
        1,
        2,
        3,
        (1u64 << 62) + 1,
        (1u64 << 63) - 2,
        (1u64 << 63) - 1,
        1u64 << 63,
        u64::MAX,
    ];
    let mut k = 0usize;
    while k < boundary.len() {
        let _ = int_set_from_integer(&mut n, boundary[k], false);
        let _ = int_set_from_integer(&mut d, boundary[(k * 3 + 2) % boundary.len()], false);
        random_sign(rng, &mut n);
        pool_add(&mut pool, &n, &d);
        k += 1;
    }
    let mut rep = 0usize;
    while rep < 10 {
        let bits_1: isize = 1 + rng.next_below(62) as isize;
        random_int(rng, &mut n, bits_1);
        let bits_2: isize = 1 + rng.next_below(62) as isize;
        random_int(rng, &mut d, bits_2);
        nonzero(&mut d);
        pool_add(&mut pool, &n, &d);
        rep += 1;
    }
    rep = 0;
    while rep < 6 {
        let bits_3: isize = 64 + rng.next_below(63) as isize;
        random_int(rng, &mut n, bits_3);
        let bits_4: isize = 64 + rng.next_below(63) as isize;
        random_int(rng, &mut d, bits_4);
        nonzero(&mut d);
        pool_add(&mut pool, &n, &d);
        rep += 1;
    }
    rep = 0;
    while rep < 5 {
        let bits_5: isize = 130 + rng.next_below(300) as isize;
        random_int(rng, &mut n, bits_5);
        let bits_6: isize = 130 + rng.next_below(300) as isize;
        random_int(rng, &mut d, bits_6);
        nonzero(&mut d);
        pool_add(&mut pool, &n, &d);
        rep += 1;
    }
    let integer_bits: [isize; 5] = [20, 62, 63, 100, 300];
    let mut ii = 0usize;
    while ii < integer_bits.len() {
        random_int(rng, &mut n, integer_bits[ii]);
        let _ = int_set_from_integer(&mut d, 1i32, false);
        pool_add(&mut pool, &n, &d);
        ii += 1;
    }
    let mut kk = 0usize;
    while kk < 8 {
        let bits_7: isize = 1 + rng.next_below(60) as isize;
        random_int(rng, &mut n, bits_7);
        let bits_8: isize = 1 + rng.next_below(40) as isize;
        random_int(rng, &mut d, bits_8);
        nonzero(&mut d);
        if kk < 5 {
            let _ = mul_assign(&mut d, &smooth);
        } else {
            let _ = mul_assign(&mut d, &shared);
        }
        if kk % 2 == 1 {
            let _ = mul_assign(&mut n, &smooth);
        }
        pool_add(&mut pool, &n, &d);
        kk += 1;
    }
    let mut k6 = 0usize;
    while k6 < 6 {
        let bits_9: isize = 1 + rng.next_below(150) as isize;
        random_int(rng, &mut n, bits_9);
        if k6 < 3 {
            let _ = mul_assign(&mut n, &shared);
        } else {
            let _ = mul_assign(&mut n, &smooth);
        }
        let bits_10: isize = 1 + rng.next_below(150) as isize;
        random_int(rng, &mut d, bits_10);
        nonzero(&mut d);
        pool_add(&mut pool, &n, &d);
        k6 += 1;
    }
    while pool.rats.len() < 56 {
        let bits_11: isize = 1 + rng.next_below(126) as isize;
        random_int(rng, &mut n, bits_11);
        let bits_12: isize = 1 + rng.next_below(126) as isize;
        random_int(rng, &mut d, bits_12);
        nonzero(&mut d);
        pool_add(&mut pool, &n, &d);
    }

    let ints: [i64; 7] = [0, 1, -1, 7, -720720, i64::MAX, i64::MIN];
    let mut iv = 0usize;
    while iv < ints.len() {
        let mut x = Int::new();
        let _ = int_set_from_integer(&mut x, ints[iv], false);
        pool.ints.push(x);
        iv += 1;
    }
    let mut k2 = ints.len();
    while k2 < 16 {
        let mut x = Int::new();
        match k2 % 4 {
            0 => random_int(rng, &mut x, 62),
            1 => random_int(rng, &mut x, 126),
            2 => random_int(rng, &mut x, 300),
            _ => {
                random_int(rng, &mut x, 60);
                let _ = mul_assign(&mut x, &shared);
            }
        }
        pool.ints.push(x);
        k2 += 1;
    }
    return pool;
}

#[test]
fn test_rat_binary_ops() {
    let mut rng = Test_Rng { state: 0x1111 };
    let pool = make_pool(&mut rng);
    let mut xi = 0usize;
    while xi < pool.rats.len() {
        let x = &pool.rats[xi];
        let mut yi = 0usize;
        while yi < pool.rats.len() {
            let y = &pool.rats[yi];
            let ops = [Bin_Op::Add, Bin_Op::Sub, Bin_Op::Mul, Bin_Op::Div];
            let mut oi = 0usize;
            while oi < ops.len() {
                assert!(check_bin_op(ops[oi], x, y));
                oi += 1;
            }
            yi += 1;
        }
        let ops = [Bin_Op::Add, Bin_Op::Sub, Bin_Op::Mul, Bin_Op::Div];
        let mut oi = 0usize;
        while oi < ops.len() {
            assert!(check_bin_op_self(ops[oi], x));
            oi += 1;
        }
        xi += 1;
    }
    return;
}

#[test]
fn test_rat_int_ops() {
    let mut rng = Test_Rng { state: 0x2222 };
    let pool = make_pool(&mut rng);
    let ops = [
        Int_Op::Rat_Add_Int,
        Int_Op::Rat_Sub_Int,
        Int_Op::Rat_Mul_Int,
        Int_Op::Rat_Div_Int,
        Int_Op::Int_Add_Rat,
        Int_Op::Int_Sub_Rat,
        Int_Op::Int_Mul_Rat,
        Int_Op::Int_Div_Rat,
    ];
    let mut xi = 0usize;
    while xi < pool.rats.len() {
        let x = &pool.rats[xi];
        let mut ni = 0usize;
        while ni < pool.ints.len() {
            let n = &pool.ints[ni];
            let mut oi = 0usize;
            while oi < ops.len() {
                assert!(check_int_op(ops[oi], x, n));
                oi += 1;
            }
            ni += 1;
        }
        xi += 1;
    }
    return;
}

#[test]
fn test_rat_compare() {
    let mut rng = Test_Rng { state: 0x3333 };
    let pool = make_pool(&mut rng);
    let mut xi = 0usize;
    while xi < pool.rats.len() {
        let mut yi = 0usize;
        while yi < pool.rats.len() {
            assert!(check_compare(&pool.rats[xi], &pool.rats[yi]));
            yi += 1;
        }
        xi += 1;
    }
    let mut x = Rat::default();
    let mut y = Rat::default();
    let mut n = Int::new();
    let mut d = Int::new();
    let sizes: [[isize; 3]; 4] = [[100, 90, 80], [70, 65, 3], [200, 64, 63], [130, 127, 126]];
    let mut si = 0usize;
    while si < sizes.len() {
        let p = sizes[si][0];
        let s = sizes[si][1];
        let q = sizes[si][2];
        let r = p + q + 1 - s;
        let _ = int_set_from_integer(&mut n, 1i32, false);
        let _ = shl_assign(&mut n, p);
        let _ = int_set_from_integer(&mut d, 1i32, false);
        let _ = shl_assign(&mut d, s);
        let _ = sub_digit_assign(&mut d, 1);
        set_rat(&mut x, &n, &d);
        let _ = int_set_from_integer(&mut n, 1i32, false);
        let _ = shl_assign(&mut n, r);
        let _ = sub_digit_assign(&mut n, 1);
        let _ = int_set_from_integer(&mut d, 1i32, false);
        let _ = shl_assign(&mut d, q);
        set_rat(&mut y, &n, &d);
        let mut rep = 0usize;
        while rep < 2 {
            assert!(check_compare(&x, &y));
            assert!(check_compare(&y, &x));
            let _ = neg_assign(&mut x.a);
            let _ = neg_assign(&mut y.a);
            rep += 1;
        }
        si += 1;
    }
    return;
}

#[test]
fn test_rat_set_frac() {
    let mut rng = Test_Rng { state: 0x4444 };
    let mut rep = 0usize;
    while rep < 500 {
        let mut n = Int::new();
        let mut d = Int::new();
        let bits_13: isize = (rng.next_below(200) + 1) as isize;
        random_int(&mut rng, &mut n, bits_13);
        let bits_14: isize = (rng.next_below(200) + 1) as isize;
        random_int(&mut rng, &mut d, bits_14);
        if rng.next_below(4) == 0 {
            let _ = mul_assign(&mut n, &d);
        }
        let mut r = Rat::default();
        let err = rat_set_frac_int(&mut r, &n, &d);
        if internal_int_is_zero(&d) {
            assert_eq!(err, Error::Division_by_Zero);
            rep += 1;
            continue;
        }
        assert_eq!(err, Error::None);
        assert!(expect_rat(&r, &n, &d, "rat_set_frac_int"));
        let mut c = Rat::default();
        let _ = int_copy(&mut c.a, &n, false);
        let _ = int_copy(&mut c.b, &d, false);
        assert_eq!(rat_copy(&mut r, &c, false), Error::None);
        assert!(expect_rat(&r, &n, &d, "rat_copy"));
        rep += 1;
    }
    rep = 0;
    while rep < 500 {
        let mut n = rng.next_u64();
        let mut d = rng.next_u64();
        if rng.next_below(2) == 0 {
            n >>= rng.next_below(64) as u32;
            d >>= rng.next_below(64) as u32;
        }
        let mut r = Rat::default();
        let err = rat_set_frac_digit(&mut r, n, d);
        if d == 0 {
            assert_eq!(err, Error::Division_by_Zero);
            rep += 1;
            continue;
        }
        assert_eq!(err, Error::None);
        let mut nn = Int::new();
        let mut dd = Int::new();
        let _ = int_set_from_integer(&mut nn, n, false);
        let _ = int_set_from_integer(&mut dd, d, false);
        assert!(expect_rat(&r, &nn, &dd, "rat_set_frac_digit"));
        rep += 1;
    }
    let mut r = Rat::default();
    let mut one = Int::new();
    let mut minus_two = Int::new();
    let _ = int_set_from_integer(&mut one, 1i32, false);
    let _ = int_set_from_integer(&mut minus_two, -2i32, false);
    assert_eq!(rat_set_frac_int(&mut r, &one, &minus_two), Error::None);
    assert!(expect_rat(&r, &one, &minus_two, "1/-2"));
    assert_eq!(
        rat_set_frac_int(&mut r, &minus_two, &minus_two),
        Error::None
    );
    assert!(expect_rat(&r, &one, &one, "-2/-2"));
    return;
}

#[test]
fn test_rat_set_integers() {
    let mut r = Rat::default();
    let mut one = Int::new();
    let mut n = Int::new();
    let _ = int_set_from_integer(&mut one, 1i32, false);
    let values: [i64; 5] = [0, 1, -1, i64::MAX, i64::MIN];
    let mut i = 0usize;
    while i < values.len() {
        let v = values[i];
        let _ = int_set_from_integer(&mut n, v, false);
        assert_eq!(rat_set_i64(&mut r, v), Error::None);
        assert!(expect_rat(&r, &n, &one, "rat_set_i64"));
        assert!(rat_is_int(&r));
        i += 1;
    }
    let _ = int_set_from_integer(&mut n, u64::MAX, false);
    assert_eq!(rat_set_u64(&mut r, u64::MAX), Error::None);
    assert!(expect_rat(&r, &n, &one, "rat_set_u64"));
    let _ = int_set_from_integer(&mut n, 12345i32, false);
    assert_eq!(rat_set_digit(&mut r, 12345), Error::None);
    assert!(expect_rat(&r, &n, &one, "rat_set_digit"));
    let _ = int_set_from_integer(&mut n, -6i32, false);
    assert_eq!(rat_set_int(&mut r, &n), Error::None);
    assert!(expect_rat(&r, &n, &one, "rat_set_int"));
    return;
}

#[test]
fn test_rat_abs_neg_is_int() {
    let mut rng = Test_Rng { state: 0x5555 };
    let pool = make_pool(&mut rng);
    let mut i = 0usize;
    while i < pool.rats.len() {
        let x = &pool.rats[i];
        let den = den_copy(x);
        let want_int = den_is_one(x) || x.a.used == 0;
        assert_eq!(rat_is_int(x), want_int, "rat_is_int({})", rat_str(x));
        let mut n = Int::new();
        let mut r = Rat::default();
        let _ = int_abs(&mut n, &x.a);
        assert_eq!(rat_abs(&mut r, x), Error::None);
        assert!(expect_rat(&r, &n, &den, "rat_abs"));
        let _ = int_neg(&mut n, &x.a);
        assert_eq!(rat_neg(&mut r, x), Error::None);
        assert!(expect_rat(&r, &n, &den, "rat_neg"));
        assert_eq!(rat_set_rat(&mut r, x), Error::None);
        assert!(expect_rat(&r, &x.a, &den, "rat_set_rat"));
        i += 1;
    }
    return;
}

fn check_set_f64(v: f64) -> bool {
    let mut r = Rat::default();
    assert_eq!(rat_set_f64(&mut r, v), Error::None);
    let mut n = Int::new();
    let mut d = Int::new();
    float_exact(&mut n, &mut d, v);
    return expect_rat(&r, &n, &d, "rat_set_f64");
}

#[test]
fn test_rat_set_f64() {
    let values: [f64; 18] = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        0.1,
        -0.75,
        3.0,
        1e300,
        -1e-300,
        f64::MAX,
        -f64::MAX,
        2.2250738585072014e-308,
        5e-324,
        -5e-324,
        (1u64 << 53) as f64,
        ((1u64 << 53) + 2) as f64,
        123456789.125,
    ];
    let mut i = 0usize;
    while i < values.len() {
        assert!(check_set_f64(values[i]));
        i += 1;
    }
    let mut rng = Test_Rng { state: 0x6666 };
    let mut k = 0usize;
    while k < 2000 {
        let v = f64::from_bits(rng.next_u64());
        if !v.is_nan() && !v.is_infinite() {
            assert!(check_set_f64(v));
        }
        k += 1;
    }
    let mut r = Rat::default();
    assert_eq!(rat_set_f64(&mut r, f64::NAN), Error::None);
    assert!(r.a.flags.contains(Flags::NAN));
    assert_eq!(rat_set_f64(&mut r, f64::INFINITY), Error::None);
    assert!(r.a.flags.contains(Flags::INF));
    assert_eq!(r.a.sign, Sign::Zero_or_Positive);
    assert_eq!(rat_set_f64(&mut r, f64::NEG_INFINITY), Error::None);
    assert!(r.a.flags.contains(Flags::INF));
    assert_eq!(r.a.sign, Sign::Negative);
    assert_eq!(rat_set_f64(&mut r, 0.25), Error::None);
    assert!(r.a.flags.is_empty());
    return;
}

fn nextafter_f64(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f64::from_bits(1).copysign(y);
    }
    if (y > x) == (x > 0.0) {
        return f64::from_bits(x.to_bits() + 1);
    }
    return f64::from_bits(x.to_bits() - 1);
}

fn nextafter_f32(x: f32, y: f32) -> f32 {
    if x.is_nan() || y.is_nan() {
        return f32::NAN;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f32::from_bits(1).copysign(y);
    }
    if (y > x) == (x > 0.0) {
        return f32::from_bits(x.to_bits() + 1);
    }
    return f32::from_bits(x.to_bits() - 1);
}

fn nextafter_f16(x: f16, y: f16) -> f16 {
    if x.is_nan() || y.is_nan() {
        return f16::NAN;
    }
    if x == y {
        return y;
    }
    let xb = x.to_bits();
    let yb = y.to_bits();
    if xb == 0 || xb == 0x8000 {
        let sign = if yb & 0x8000 != 0 { 0x8000 } else { 0 };
        return f16::from_bits(sign | 1);
    }
    let x_neg = (xb & 0x8000) != 0;
    let x_mag = xb & 0x7fff;
    let toward_larger = y.to_f64() > x.to_f64();
    if x_neg {
        if toward_larger {
            if x_mag == 0 {
                return f16::from_bits(0x8000);
            }
            return f16::from_bits(0x8000 | (x_mag - 1));
        }
        if x_mag == 0x7c00 {
            return f16::from_bits(0x8000 | 0x7bff);
        }
        return f16::from_bits(0x8000 | (x_mag + 1));
    }
    if toward_larger {
        if x_mag == 0x7c00 {
            return f16::from_bits(0x7c00);
        }
        return f16::from_bits(x_mag + 1);
    }
    if x_mag == 0 {
        return f16::from_bits(0x8001);
    }
    return f16::from_bits(x_mag - 1);
}

fn float_exact(n: &mut Int, d: &mut Int, v: f64) {
    let bits = v.to_bits();
    let mut exponent = ((bits >> 52) & 0x7ff) as i32;
    let mut mantissa = bits & ((1u64 << 52) - 1);
    if exponent == 0 {
        exponent = 1;
    } else {
        mantissa |= 1u64 << 52;
    }
    let e = exponent - 1075;
    let _ = int_set_from_integer(n, mantissa, false);
    let _ = int_set_from_integer(d, 1i32, false);
    if e >= 0 {
        let _ = shl_assign(n, e as isize);
    } else {
        let _ = shl_assign(d, (-e) as isize);
    }
    if (bits >> 63) != 0 {
        let _ = neg_assign(n);
    }
    return;
}

fn distance_is_zero(x: &Rat, fn_: &Int, fd: &Int) -> bool {
    let den = den_copy(x);
    let mut l = Int::new();
    let mut r = Int::new();
    let _ = int_mul(&mut l, &x.a, fd);
    let _ = int_mul(&mut r, fn_, &den);
    return int_equals(&l, &r).0;
}

fn distance_compare(x: &Rat, fn_: &Int, fd: &Int, gn: &Int, gd: &Int) -> isize {
    let den = den_copy(x);
    let mut df = Int::new();
    let mut dg = Int::new();
    let mut t = Int::new();
    let _ = int_mul(&mut df, &x.a, fd);
    let _ = int_mul(&mut t, fn_, &den);
    let _ = sub_assign(&mut df, &t);
    let _ = abs_assign(&mut df);
    let _ = int_mul(&mut dg, &x.a, gd);
    let _ = int_mul(&mut t, gn, &den);
    let _ = sub_assign(&mut dg, &t);
    let _ = abs_assign(&mut dg);
    let _ = mul_assign(&mut df, gd);
    let _ = mul_assign(&mut dg, fd);
    return int_compare(&df, &dg).0;
}

fn check_rounding_f64(x: &Rat, f: f64, exact: bool) {
    if f.is_infinite() {
        assert!(!exact);
        return;
    }
    let mut fn_ = Int::new();
    let mut fd = Int::new();
    float_exact(&mut fn_, &mut fd, f);
    let equal = distance_is_zero(x, &fn_, &fd);
    assert_eq!(exact, equal);
    let neighbors = [
        nextafter_f64(f, f64::NEG_INFINITY),
        nextafter_f64(f, f64::INFINITY),
    ];
    let mut i = 0usize;
    while i < 2 {
        let g = neighbors[i];
        if !g.is_infinite() {
            let mut gn = Int::new();
            let mut gd = Int::new();
            float_exact(&mut gn, &mut gd, g);
            let c = distance_compare(x, &fn_, &fd, &gn, &gd);
            assert!(c <= 0, "{} is nearer than {}", g, f);
            if c == 0 {
                assert!((f.to_bits() & 1) == 0, "a tie rounded to odd");
            }
        }
        i += 1;
    }
    return;
}

fn check_rounding_f32(x: &Rat, f: f32, exact: bool) {
    if f.is_infinite() {
        assert!(!exact);
        return;
    }
    let mut fn_ = Int::new();
    let mut fd = Int::new();
    float_exact(&mut fn_, &mut fd, f as f64);
    let equal = distance_is_zero(x, &fn_, &fd);
    assert_eq!(exact, equal);
    let neighbors = [
        nextafter_f32(f, f32::NEG_INFINITY),
        nextafter_f32(f, f32::INFINITY),
    ];
    let mut i = 0usize;
    while i < 2 {
        let g = neighbors[i];
        if !g.is_infinite() {
            let mut gn = Int::new();
            let mut gd = Int::new();
            float_exact(&mut gn, &mut gd, g as f64);
            let c = distance_compare(x, &fn_, &fd, &gn, &gd);
            assert!(c <= 0);
            if c == 0 {
                assert!((f.to_bits() & 1) == 0);
            }
        }
        i += 1;
    }
    return;
}

fn check_rounding_f16(x: &Rat, f: f16, exact: bool) {
    if f.is_inf() {
        assert!(!exact);
        return;
    }
    let mut fn_ = Int::new();
    let mut fd = Int::new();
    float_exact(&mut fn_, &mut fd, f.to_f64());
    let equal = distance_is_zero(x, &fn_, &fd);
    assert_eq!(exact, equal);
    let neighbors = [
        nextafter_f16(f, f16::from_f64(f64::NEG_INFINITY)),
        nextafter_f16(f, f16::INF),
    ];
    let mut i = 0usize;
    while i < 2 {
        let g = neighbors[i];
        if !g.is_inf() {
            let mut gn = Int::new();
            let mut gd = Int::new();
            float_exact(&mut gn, &mut gd, g.to_f64());
            let c = distance_compare(x, &fn_, &fd, &gn, &gd);
            assert!(c <= 0);
            if c == 0 {
                assert!((f.to_bits() & 1) == 0);
            }
        }
        i += 1;
    }
    return;
}

fn check_to_float(x: &Rat) -> bool {
    let f64r = rat_to_f64(x);
    assert_eq!(f64r.2, Error::None);
    check_rounding_f64(x, f64r.0, f64r.1);
    let f32r = rat_to_f32(x);
    assert_eq!(f32r.2, Error::None);
    check_rounding_f32(x, f32r.0, f32r.1);
    let f16r = rat_to_f16(x);
    assert_eq!(f16r.2, Error::None);
    check_rounding_f16(x, f16r.0, f16r.1);
    return true;
}

#[test]
fn test_rat_to_float() {
    let mut rng = Test_Rng { state: 0x7777 };
    let mut x = Rat::default();
    let mut n = Int::new();
    let mut d = Int::new();
    let precisions: [isize; 3] = [11, 24, 53];
    let offsets: [isize; 5] = [-1, 0, 1, 2, 3];
    let mut pi = 0usize;
    while pi < precisions.len() {
        let p = precisions[pi];
        let den_bits: [isize; 6] = [0, 1, 2, p - 1, p, p + 1];
        let mut oi = 0usize;
        while oi < offsets.len() {
            let offset = offsets[oi];
            let mut bi = 0usize;
            while bi < den_bits.len() {
                let bits = den_bits[bi];
                let _ = int_set_from_integer(&mut n, 1i32, false);
                let _ = shl_assign(&mut n, p);
                if offset < 0 {
                    let _ = sub_digit_assign(&mut n, 1);
                } else {
                    let _ = add_digit_assign(&mut n, offset as DIGIT);
                }
                let _ = int_set_from_integer(&mut d, 1i32, false);
                let _ = shl_assign(&mut d, bits);
                if bits > 2 {
                    let _ = add_digit_assign(&mut d, 1);
                }
                set_rat(&mut x, &n, &d);
                assert!(check_to_float(&x));
                let _ = neg_assign(&mut x.a);
                assert!(check_to_float(&x));
                bi += 1;
            }
            oi += 1;
        }
        pi += 1;
    }
    let ranges: [[isize; 2]; 5] = [[1, 12], [1, 25], [1, 54], [50, 70], [1, 200]];
    let mut rep = 0usize;
    while rep < 1500 {
        let mut ri = 0usize;
        while ri < ranges.len() {
            let r = ranges[ri];
            let bits_15: isize = r[0] + rng.next_below((r[1] - r[0] + 1) as u64) as isize;
            random_int(&mut rng, &mut n, bits_15);
            let bits_16: isize = r[0] + rng.next_below((r[1] - r[0] + 1) as u64) as isize;
            random_int(&mut rng, &mut d, bits_16);
            nonzero(&mut d);
            set_rat(&mut x, &n, &d);
            assert!(check_to_float(&x));
            ri += 1;
        }
        rep += 1;
    }
    let exponents: [isize; 13] = [
        -1080, -1074, -1060, -160, -150, -140, -30, -25, -20, 20, 120, 130, 1030,
    ];
    let mut ei = 0usize;
    while ei < exponents.len() {
        let e = exponents[ei];
        random_int(&mut rng, &mut n, 60);
        nonzero(&mut n);
        let _ = int_set_from_integer(&mut d, 1i32, false);
        if e < 0 {
            let _ = shl_assign(&mut d, -e);
        } else {
            let _ = shl_assign(&mut n, e);
        }
        set_rat(&mut x, &n, &d);
        assert!(check_to_float(&x));
        ei += 1;
    }
    return;
}

#[test]
fn test_rat_zero_value() {
    let zero_value = Rat::default();
    let mut half = Rat::default();
    let mut z = Rat::default();
    assert_eq!(rat_set_frac_digit(&mut half, 1, 2), Error::None);
    assert!(rat_is_zero(&zero_value));
    assert!(rat_is_int(&zero_value));
    let f = rat_to_f64(&zero_value);
    assert_eq!(f.0, 0.0);
    assert!(f.1);
    assert_eq!(f.2, Error::None);
    let c = rat_compare(&zero_value, &half);
    assert_eq!(c.0, -1);
    assert_eq!(c.1, Error::None);
    let mut n = Int::new();
    let mut d = Int::new();
    let _ = int_set_from_integer(&mut n, 0i32, false);
    let _ = int_set_from_integer(&mut d, 1i32, false);
    assert_eq!(rat_set_rat(&mut z, &zero_value), Error::None);
    assert!(expect_rat(&z, &n, &d, "rat_set_rat(Rat{})"));
    assert_eq!(rat_mul_rat(&mut z, &zero_value, &half), Error::None);
    assert!(expect_rat(&z, &n, &d, "Rat{} * 1/2"));
    assert_eq!(
        rat_div_rat(&mut z, &half, &zero_value),
        Error::Division_by_Zero
    );
    assert_eq!(zero_value.a.digit.capacity(), 0);
    assert_eq!(zero_value.b.digit.capacity(), 0);
    let mut sum = Rat::default();
    let mut rep = 0usize;
    while rep < 3 {
        assert_eq!(rat_add_assign(&mut sum, &half), Error::None);
        rep += 1;
    }
    let _ = int_set_from_integer(&mut n, 3i32, false);
    let _ = int_set_from_integer(&mut d, 2i32, false);
    assert!(expect_rat(&sum, &n, &d, "Rat{} + 1/2 + 1/2 + 1/2"));
    return;
}

#[test]
fn test_rat_zero_denominator() {
    let mut bi = 0usize;
    while bi < 2 {
        let b_set = bi == 1;
        let mut x = Rat::default();
        let mut half = Rat::default();
        let mut z = Rat::default();
        let _ = int_set_from_integer(&mut x.a, 3i32, false);
        if b_set {
            let _ = int_set_from_integer(&mut x.b, 0i32, false);
        }
        let _ = rat_set_frac_digit(&mut half, 1, 2);
        let mut n = Int::new();
        let _ = int_set_from_integer(&mut n, 5i32, false);
        let errors: [Error; 19] = [
            rat_add_rat(&mut z, &x, &half),
            rat_sub_rat(&mut z, &half, &x),
            rat_mul_rat(&mut z, &x, &half),
            rat_mul_rat(&mut z, &x, &x),
            rat_div_rat(&mut z, &x, &half),
            rat_div_rat(&mut z, &half, &x),
            rat_add_int(&mut z, &x, &n),
            rat_sub_int(&mut z, &x, &n),
            rat_mul_int(&mut z, &x, &n),
            rat_div_int(&mut z, &x, &n),
            int_add_rat(&mut z, &n, &x),
            int_sub_rat(&mut z, &n, &x),
            int_mul_rat(&mut z, &n, &x),
            int_div_rat(&mut z, &n, &x),
            rat_set_rat(&mut z, &x),
            rat_copy(&mut z, &x, false),
            rat_abs(&mut z, &x),
            rat_neg(&mut z, &x),
            internal_rat_norm(&mut x),
        ];
        let mut i = 0usize;
        while i < errors.len() {
            assert_eq!(
                errors[i],
                Error::Division_by_Zero,
                "b_set={}, case {}",
                b_set,
                i
            );
            i += 1;
        }
        assert_eq!(rat_compare(&half, &x).1, Error::Division_by_Zero);
        assert_eq!(rat_is_positive(&x).1, Error::Division_by_Zero);
        assert_eq!(rat_is_even(&x).1, Error::Division_by_Zero);
        let f = rat_to_f64(&x);
        assert!(f.0.is_nan());
        assert!(!f.1);
        assert_eq!(f.2, Error::Division_by_Zero);
        assert!(!rat_is_int(&x));
        assert_eq!(x.a.used, 1);
        assert_eq!(x.a.sign, Sign::Zero_or_Positive);
        assert_eq!(x.b.used, 0);
        bi += 1;
    }
    return;
}
