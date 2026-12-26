//! Unicode simple case folding.

use crate::letter::{rune, to_lower, to_upper, MAX_RUNE};

/// A pair of equivalent code points in a simple case-folding orbit.
struct Fold_Pair {
    from: u16,
    to: u16,
}

/// Iterates over the Unicode code points equivalent under Unicode simple case folding.
/// Returns the smallest rune greater than `r` in its case-folding orbit if one exists, otherwise the smallest rune >= 0 in the orbit. If no valid Unicode code point exists, `r` is returned.
/// Example: `simple_fold('A') == 'a'`, `simple_fold('a') == 'A'`, `simple_fold('7') == '7'`, `simple_fold('k') == '\u{212A}'`, `simple_fold('\u{212A}') == 'K'`, and `simple_fold(-3) == -3`.
pub fn simple_fold(r: rune) -> rune {
    #[rustfmt::skip]
    const ASCII_FOLD: [u16; 128] = [
        0x0000, 0x0001, 0x0002, 0x0003, 0x0004, 0x0005, 0x0006, 0x0007, 0x0008, 0x0009, 0x000A,
        0x000B, 0x000C, 0x000D, 0x000E, 0x000F, 0x0010, 0x0011, 0x0012, 0x0013, 0x0014, 0x0015,
        0x0016, 0x0017, 0x0018, 0x0019, 0x001A, 0x001B, 0x001C, 0x001D, 0x001E, 0x001F, 0x0020,
        0x0021, 0x0022, 0x0023, 0x0024, 0x0025, 0x0026, 0x0027, 0x0028, 0x0029, 0x002A, 0x002B,
        0x002C, 0x002D, 0x002E, 0x002F, 0x0030, 0x0031, 0x0032, 0x0033, 0x0034, 0x0035, 0x0036,
        0x0037, 0x0038, 0x0039, 0x003A, 0x003B, 0x003C, 0x003D, 0x003E, 0x003F, 0x0040, 0x0061,
        0x0062, 0x0063, 0x0064, 0x0065, 0x0066, 0x0067, 0x0068, 0x0069, 0x006A, 0x006B, 0x006C,
        0x006D, 0x006E, 0x006F, 0x0070, 0x0071, 0x0072, 0x0073, 0x0074, 0x0075, 0x0076, 0x0077,
        0x0078, 0x0079, 0x007A, 0x005B, 0x005C, 0x005D, 0x005E, 0x005F, 0x0060, 0x0041, 0x0042,
        0x0043, 0x0044, 0x0045, 0x0046, 0x0047, 0x0048, 0x0049, 0x004A, 0x212A, 0x004C, 0x004D,
        0x004E, 0x004F, 0x0050, 0x0051, 0x0052, 0x017F, 0x0054, 0x0055, 0x0056, 0x0057, 0x0058,
        0x0059, 0x005A, 0x007B, 0x007C, 0x007D, 0x007E, 0x007F,
    ];

    #[rustfmt::skip]
    const CASE_ORBIT: [Fold_Pair; 88] = [
        Fold_Pair { from: 0x004B, to: 0x006B },
        Fold_Pair { from: 0x0053, to: 0x0073 },
        Fold_Pair { from: 0x006B, to: 0x212A },
        Fold_Pair { from: 0x0073, to: 0x017F },
        Fold_Pair { from: 0x00B5, to: 0x039C },
        Fold_Pair { from: 0x00C5, to: 0x00E5 },
        Fold_Pair { from: 0x00DF, to: 0x1E9E },
        Fold_Pair { from: 0x00E5, to: 0x212B },
        Fold_Pair { from: 0x0130, to: 0x0130 },
        Fold_Pair { from: 0x0131, to: 0x0131 },
        Fold_Pair { from: 0x017F, to: 0x0053 },
        Fold_Pair { from: 0x01C4, to: 0x01C5 },
        Fold_Pair { from: 0x01C5, to: 0x01C6 },
        Fold_Pair { from: 0x01C6, to: 0x01C4 },
        Fold_Pair { from: 0x01C7, to: 0x01C8 },
        Fold_Pair { from: 0x01C8, to: 0x01C9 },
        Fold_Pair { from: 0x01C9, to: 0x01C7 },
        Fold_Pair { from: 0x01CA, to: 0x01CB },
        Fold_Pair { from: 0x01CB, to: 0x01CC },
        Fold_Pair { from: 0x01CC, to: 0x01CA },
        Fold_Pair { from: 0x01F1, to: 0x01F2 },
        Fold_Pair { from: 0x01F2, to: 0x01F3 },
        Fold_Pair { from: 0x01F3, to: 0x01F1 },
        Fold_Pair { from: 0x0345, to: 0x0399 },
        Fold_Pair { from: 0x0392, to: 0x03B2 },
        Fold_Pair { from: 0x0395, to: 0x03B5 },
        Fold_Pair { from: 0x0398, to: 0x03B8 },
        Fold_Pair { from: 0x0399, to: 0x03B9 },
        Fold_Pair { from: 0x039A, to: 0x03BA },
        Fold_Pair { from: 0x039C, to: 0x03BC },
        Fold_Pair { from: 0x03A0, to: 0x03C0 },
        Fold_Pair { from: 0x03A1, to: 0x03C1 },
        Fold_Pair { from: 0x03A3, to: 0x03C2 },
        Fold_Pair { from: 0x03A6, to: 0x03C6 },
        Fold_Pair { from: 0x03A9, to: 0x03C9 },
        Fold_Pair { from: 0x03B2, to: 0x03D0 },
        Fold_Pair { from: 0x03B5, to: 0x03F5 },
        Fold_Pair { from: 0x03B8, to: 0x03D1 },
        Fold_Pair { from: 0x03B9, to: 0x1FBE },
        Fold_Pair { from: 0x03BA, to: 0x03F0 },
        Fold_Pair { from: 0x03BC, to: 0x00B5 },
        Fold_Pair { from: 0x03C0, to: 0x03D6 },
        Fold_Pair { from: 0x03C1, to: 0x03F1 },
        Fold_Pair { from: 0x03C2, to: 0x03C3 },
        Fold_Pair { from: 0x03C3, to: 0x03A3 },
        Fold_Pair { from: 0x03C6, to: 0x03D5 },
        Fold_Pair { from: 0x03C9, to: 0x2126 },
        Fold_Pair { from: 0x03D0, to: 0x0392 },
        Fold_Pair { from: 0x03D1, to: 0x03F4 },
        Fold_Pair { from: 0x03D5, to: 0x03A6 },
        Fold_Pair { from: 0x03D6, to: 0x03A0 },
        Fold_Pair { from: 0x03F0, to: 0x039A },
        Fold_Pair { from: 0x03F1, to: 0x03A1 },
        Fold_Pair { from: 0x03F4, to: 0x0398 },
        Fold_Pair { from: 0x03F5, to: 0x0395 },
        Fold_Pair { from: 0x0412, to: 0x0432 },
        Fold_Pair { from: 0x0414, to: 0x0434 },
        Fold_Pair { from: 0x041E, to: 0x043E },
        Fold_Pair { from: 0x0421, to: 0x0441 },
        Fold_Pair { from: 0x0422, to: 0x0442 },
        Fold_Pair { from: 0x042A, to: 0x044A },
        Fold_Pair { from: 0x0432, to: 0x1C80 },
        Fold_Pair { from: 0x0434, to: 0x1C81 },
        Fold_Pair { from: 0x043E, to: 0x1C82 },
        Fold_Pair { from: 0x0441, to: 0x1C83 },
        Fold_Pair { from: 0x0442, to: 0x1C84 },
        Fold_Pair { from: 0x044A, to: 0x1C86 },
        Fold_Pair { from: 0x0462, to: 0x0463 },
        Fold_Pair { from: 0x0463, to: 0x1C87 },
        Fold_Pair { from: 0x1C80, to: 0x0412 },
        Fold_Pair { from: 0x1C81, to: 0x0414 },
        Fold_Pair { from: 0x1C82, to: 0x041E },
        Fold_Pair { from: 0x1C83, to: 0x0421 },
        Fold_Pair { from: 0x1C84, to: 0x1C85 },
        Fold_Pair { from: 0x1C85, to: 0x0422 },
        Fold_Pair { from: 0x1C86, to: 0x042A },
        Fold_Pair { from: 0x1C87, to: 0x0462 },
        Fold_Pair { from: 0x1C88, to: 0xA64A },
        Fold_Pair { from: 0x1E60, to: 0x1E61 },
        Fold_Pair { from: 0x1E61, to: 0x1E9B },
        Fold_Pair { from: 0x1E9B, to: 0x1E60 },
        Fold_Pair { from: 0x1E9E, to: 0x00DF },
        Fold_Pair { from: 0x1FBE, to: 0x0345 },
        Fold_Pair { from: 0x2126, to: 0x03A9 },
        Fold_Pair { from: 0x212A, to: 0x004B },
        Fold_Pair { from: 0x212B, to: 0x00C5 },
        Fold_Pair { from: 0xA64A, to: 0xA64B },
        Fold_Pair { from: 0xA64B, to: 0x1C88 },
    ];

    if !(0..=MAX_RUNE).contains(&r) {
        return r;
    }
    if r < ASCII_FOLD.len() as rune {
        return ASCII_FOLD[r as usize] as rune;
    }

    let mut lo: isize = 0;
    let mut hi: isize = CASE_ORBIT.len() as isize;
    while lo < hi {
        let m = ((lo + hi) as usize) >> 1;
        if (CASE_ORBIT[m].from as rune) < r {
            lo = m as isize + 1;
        } else {
            hi = m as isize;
        }
    }

    if lo < CASE_ORBIT.len() as isize && (CASE_ORBIT[lo as usize].from as rune) == r {
        return CASE_ORBIT[lo as usize].to as rune;
    }

    let l = to_lower(r);
    if l != r {
        return l;
    }
    return to_upper(r);
}
