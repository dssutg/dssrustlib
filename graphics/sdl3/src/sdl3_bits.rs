use crate::*;

/// Returns the index of the most significant set bit in `x`, or -1 if zero.
pub fn MostSignificantBitIndex32(x: u32) -> c_int {
    if x == 0 {
        return -1;
    }
    return 31 - x.leading_zeros() as c_int;
}
/// Returns true when `x` has exactly one bit set.
pub fn HasExactlyOneBitSet32(x: u32) -> bool {
    return x != 0 && (x & (x - 1)) == 0;
}
