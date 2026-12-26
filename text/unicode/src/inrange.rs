//! Range membership test for the compressed Unicode property tables.

use crate::generated::Range;
use crate::letter::{binary_search, rune};

/// Checks whether the rune `r` is contained in `range`.
/// Both the 16-bit tables (for code points `<= 0xFFFF`) and the 32-bit tables are searched.
pub fn in_range(r: rune, range: &Range) -> bool {
    if r <= 0xFFFF {
        let r16 = r as u16;

        let mut length = range.ranges_16.len() as isize;
        let mut index: isize = -1;
        if length > 0 {
            index = binary_search(r16, range.ranges_16, length / 2, 2);
        }
        if index >= 0
            && range.ranges_16[index as usize] <= r16
            && range.ranges_16[(index + 1) as usize] >= r16
        {
            return true;
        }

        length = range.single_16.len() as isize;
        index = -1;
        if length > 0 {
            index = binary_search(r16, range.single_16, length, 1);
        }
        if index >= 0 && range.single_16[index as usize] == r16 {
            return true;
        }
    }

    let r32 = r;

    let mut length = range.ranges_32.len() as isize;
    let mut index: isize = -1;
    if length > 0 {
        index = binary_search(r32, range.ranges_32, length / 2, 2);
    }
    if index >= 0
        && range.ranges_32[index as usize] <= r32
        && range.ranges_32[(index + 1) as usize] >= r32
    {
        return true;
    }

    length = range.single_32.len() as isize;
    index = -1;
    if length > 0 {
        index = binary_search(r32, range.single_32, length, 1);
    }
    if index >= 0 && range.single_32[index as usize] == r32 {
        return true;
    }

    return false;
}
