// Boolean ("ctl") arguments and results are always 0 or 1.

/// not_u32 negates a 0/1 control bit.
pub(crate) fn not_u32(ctrl: u32) -> u32 {
    return ctrl ^ 1;
}

/// not_u64 negates a 0/1 control bit.
pub(crate) fn not_u64(ctrl: u64) -> u64 {
    return ctrl ^ 1;
}

/// eq_byte returns 1 if and only if a == b, 0 otherwise.
pub(crate) fn eq_byte(a: u8, b: u8) -> u8 {
    let v = a ^ b;
    return (((v as u32).wrapping_sub(1)) >> 31) as u8;
}

/// neq_byte returns 1 if and only if a != b, 0 otherwise.
pub(crate) fn neq_byte(a: u8, b: u8) -> u8 {
    return eq_byte(a, b) ^ 1;
}

/// eq_u32 returns 1 if and only if a == b, 0 otherwise.
pub(crate) fn eq_u32(a: u32, b: u32) -> u32 {
    let q = a ^ b;
    return ((q | 0u32.wrapping_sub(q)) >> 31) ^ 1;
}

/// eq_u64 returns 1 if and only if a == b, 0 otherwise.
pub(crate) fn eq_u64(a: u64, b: u64) -> u64 {
    let q = a ^ b;
    return ((q | 0u64.wrapping_sub(q)) >> 63) ^ 1;
}

/// neq_u32 returns 1 if and only if a != b, 0 otherwise.
pub(crate) fn neq_u32(a: u32, b: u32) -> u32 {
    let q = a ^ b;
    return (q | 0u32.wrapping_sub(q)) >> 31;
}

/// neq_u64 returns 1 if and only if a != b, 0 otherwise.
pub(crate) fn neq_u64(a: u64, b: u64) -> u64 {
    let q = a ^ b;
    return (q | 0u64.wrapping_sub(q)) >> 63;
}

/// gt_u32 returns 1 if and only if x > y, 0 otherwise.
pub(crate) fn gt_u32(x: u32, y: u32) -> u32 {
    let z = y.wrapping_sub(x);
    return (z ^ ((x ^ y) & (x ^ z))) >> 31;
}

/// gt_u64 returns 1 if and only if x > y, 0 otherwise.
pub(crate) fn gt_u64(x: u64, y: u64) -> u64 {
    let z = y.wrapping_sub(x);
    return (z ^ ((x ^ y) & (x ^ z))) >> 63;
}

/// ge_u32 returns 1 if and only if x >= y, 0 otherwise.
pub(crate) fn ge_u32(x: u32, y: u32) -> u32 {
    return gt_u32(y, x) ^ 1;
}

/// ge_u64 returns 1 if and only if x >= y, 0 otherwise.
pub(crate) fn ge_u64(x: u64, y: u64) -> u64 {
    return gt_u64(y, x) ^ 1;
}

/// lt_u32 returns 1 if and only if x < y, 0 otherwise.
pub(crate) fn lt_u32(x: u32, y: u32) -> u32 {
    return gt_u32(y, x);
}

/// lt_u64 returns 1 if and only if x < y, 0 otherwise.
pub(crate) fn lt_u64(x: u64, y: u64) -> u64 {
    return gt_u64(y, x);
}

/// le_u32 returns 1 if and only if x <= y, 0 otherwise.
pub(crate) fn le_u32(x: u32, y: u32) -> u32 {
    return gt_u32(x, y) ^ 1;
}

/// le_u64 returns 1 if and only if x <= y, 0 otherwise.
pub(crate) fn le_u64(x: u64, y: u64) -> u64 {
    return gt_u64(x, y) ^ 1;
}

/// cmp_u32 returns -1, 0 or 1 as x is less than, equal to or greater than y.
pub(crate) fn cmp_u32(x: u32, y: u32) -> i32 {
    return (gt_u32(x, y) as i32) | (0i32.wrapping_sub(gt_u32(y, x) as i32));
}

/// eq0_u32 returns 1 if and only if a == 0, 0 otherwise.
pub(crate) fn eq0_u32(a: u32) -> u32 {
    return eq_u32(a, 0);
}

/// eq0_u64 returns 1 if and only if a == 0, 0 otherwise.
pub(crate) fn eq0_u64(a: u64) -> u64 {
    return eq_u64(a, 0);
}

/// neq0_u32 returns 1 if and only if a != 0, 0 otherwise.
pub(crate) fn neq0_u32(a: u32) -> u32 {
    return eq_u32(a, 0) ^ 1;
}

/// neq0_u64 returns 1 if and only if a != 0, 0 otherwise.
pub(crate) fn neq0_u64(a: u64) -> u64 {
    return eq_u64(a, 0) ^ 1;
}

/// csel_u32 returns a if ctrl == 0, b if ctrl == 1.
pub(crate) fn csel_u32(a: u32, b: u32, ctrl: u32) -> u32 {
    let c = 0u32.wrapping_sub(ctrl);
    return a ^ (c & (a ^ b));
}

/// csel_u64 returns a if ctrl == 0, b if ctrl == 1.
pub(crate) fn csel_u64(a: u64, b: u64, ctrl: u64) -> u64 {
    let c = 0u64.wrapping_sub(ctrl);
    return a ^ (c & (a ^ b));
}

/// cmovznz_u64 returns arg3 if ctrl == 1, arg2 if ctrl == 0.
pub(crate) fn cmovznz_u64(ctrl: u8, arg2: u64, arg3: u64) -> u64 {
    let x1 = (ctrl as u64).wrapping_mul(u64::MAX);
    return (x1 & arg3) | ((!x1) & arg2);
}
