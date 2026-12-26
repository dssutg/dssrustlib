//! Permutations and combinations.

use crate::common::*;
use crate::int::*;

/// Number of ways to order `r` of `n` items with repetition.
pub fn permutations_with_repetition(dest: &mut Int, n: isize, r: isize) -> Error {
    if n < 0 || r < 0 {
        return Error::Invalid_Argument;
    }
    return int_pow_int(dest, n, r);
}

/// Number of ways to order `r` of `n` items without repetition.
pub fn permutations_without_repetition(dest: &mut Int, n: isize, r: isize) -> Error {
    if n < 0 || r < 0 {
        return Error::Invalid_Argument;
    }
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    if r > n {
        return internal_int_clear(dest, false);
    }
    if n == r {
        return factorial(dest, n);
    }
    let mut tmp = Int::new();
    let err = factorial(dest, n);
    if err != Error::None {
        return err;
    }
    let err = factorial(&mut tmp, n - r);
    if err != Error::None {
        return err;
    }
    let dcopy = dest.clone();
    return int_div(dest, &dcopy, &tmp);
}

/// Number of ways to choose `r` of `n` items with repetition.
pub fn combinations_with_repetition(dest: &mut Int, n: isize, r: isize) -> Error {
    if n < 0 || r < 0 {
        return Error::Invalid_Argument;
    }
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    if r == 0 {
        return internal_one(dest);
    }
    if n == 0 {
        return internal_int_clear(dest, false);
    }
    return combinations_without_repetition(dest, n + r - 1, r);
}

/// Number of ways to choose `r` of `n` items without repetition.
pub fn combinations_without_repetition(dest: &mut Int, n: isize, r: isize) -> Error {
    if n < 0 || r < 0 {
        return Error::Invalid_Argument;
    }
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    if r > n {
        return internal_int_clear(dest, false);
    }
    let mut tmp_a = Int::new();
    let mut tmp_b = Int::new();
    let err = factorial(dest, n);
    if err != Error::None {
        return err;
    }
    let err = factorial(&mut tmp_a, r);
    if err != Error::None {
        return err;
    }
    let err = factorial(&mut tmp_b, n - r);
    if err != Error::None {
        return err;
    }
    let acopy = tmp_a.clone();
    let err = int_mul(&mut tmp_a, &acopy, &tmp_b);
    if err != Error::None {
        return err;
    }
    let dcopy = dest.clone();
    return int_div(dest, &dcopy, &tmp_a);
}
