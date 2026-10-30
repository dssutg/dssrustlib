// Natural string comparison.
//
// Port of `utils/natural_cmp.odin`. Odin `for byte := a[ai]; byte >= '0'` byte
// indexing maps onto `&[u8]` indexing; both strings are compared byte-wise,
// exactly as the Odin version does (only ASCII digits are special-cased).

// natural_cmp compares two strings using natural ordering.
// For example, "file2" < "file10", unlike lexicographical ordering
// that seems weird in this particular case and should not be used.
// This routine is very useful for sorting lists with numeric suffixes.
// Returns -1 if a < b, 1 if a > b, 0 if equal.
// This function is optimized for speed and does not allocate anything.
// Only ASCII digits are considered as digits.
// The comparison is done in linear time.
pub fn natural_cmp(a: &str, b: &str) -> i64 {
    let a = a.as_bytes();
    let b = b.as_bytes();
    let mut ai: usize = 0;
    let mut bi: usize = 0;
    let (an, bn) = (a.len(), b.len());

    while ai < an || bi < bn {
        // while either of the strings can be iterated
        if ai >= an || bi >= bn {
            // if one of the strings exhausted
            if ai >= an {
                return -1; // a ended earlier, b has remaining, so a < b
            }
            if bi >= bn {
                return 1; // b ended earlier, a has remaining, so a > b
            }
        }

        // Get next segment type: digit run or non-digit run.
        let a_is_digit = a[ai] >= b'0' && a[ai] <= b'9';
        let b_is_digit = b[bi] >= b'0' && b[bi] <= b'9';

        if a_is_digit && b_is_digit {
            // Compare numeric segments.
            let (ai_start, bi_start) = (ai, bi);

            // Skip leading zeros but count them.
            while ai < an && a[ai] == b'0' {
                ai += 1;
            }
            while bi < bn && b[bi] == b'0' {
                bi += 1;
            }

            // Find end of number (remaining digits after leading zeros).
            let ai_digits_start = ai;
            while ai < an && a[ai] >= b'0' && a[ai] <= b'9' {
                ai += 1;
            }
            let bi_digits_start = bi;
            while bi < bn && b[bi] >= b'0' && b[bi] <= b'9' {
                bi += 1;
            }

            let a_digits_len = ai - ai_digits_start;
            let b_digits_len = bi - bi_digits_start;

            // If both numbers are all zeros (e.g., "000"), digits_len == 0 => treat as zero.
            if a_digits_len == 0 && b_digits_len == 0 {
                // Tie on numeric value; break tie by shorter leading-zero sequence first.
                let a_leading = ai_digits_start - ai_start;
                let b_leading = bi_digits_start - bi_start;
                if a_leading != b_leading {
                    return if a_leading < b_leading { -1 } else { 1 };
                }
                continue;
            }

            // Compare by length of significant digits.
            if a_digits_len != b_digits_len {
                return if a_digits_len < b_digits_len { -1 } else { 1 };
            }

            // Same length -> lexicographic compare of digit runs.
            for i in 0..a_digits_len {
                let ac = a[ai_digits_start + i];
                let bc = b[bi_digits_start + i];
                if ac != bc {
                    return if ac < bc { -1 } else { 1 };
                }
            }

            // Numeric values equal; tie-breaker: fewer leading zeros sorts first.
            let a_leading = ai_digits_start - ai_start;
            let b_leading = bi_digits_start - bi_start;
            if a_leading != b_leading {
                return if a_leading < b_leading { -1 } else { 1 };
            }

            // Continue from current ai, bi (they already point after digit runs).
            continue;
        }

        if a_is_digit != b_is_digit {
            // One digit-run vs non-digit-run: decide by comparing the first character types.
            // We consider digit < non-digit (matches common natural sort).
            return if a_is_digit { -1 } else { 1 };
        }

        // Both non-digits: compare run of non-digits.

        // Find the end of both non-digit runs.
        let (ai_start, bi_start) = (ai, bi);
        while ai < an && (a[ai] < b'0' || a[ai] > b'9') {
            ai += 1;
        }
        while bi < bn && (b[bi] < b'0' || b[bi] > b'9') {
            bi += 1;
        }

        // Compare lexicographically the bytes that are in both runs.
        let a_len = ai - ai_start;
        let b_len = bi - bi_start;
        for i in 0..a_len.min(b_len) {
            let ac = a[ai_start + i];
            let bc = b[bi_start + i];
            if ac != bc {
                return if ac < bc { -1 } else { 1 };
            }
        }

        // If one run shorter, shorter run sorts first.
        if a_len != b_len {
            return if a_len < b_len { -1 } else { 1 };
        }
    }

    // All inequality checks are done, both strings exhausted,
    // so they are equal.
    0
}
