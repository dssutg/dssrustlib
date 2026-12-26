//! Myers' O(ND) diff in linear space.
//! Eugene W. Myers, "An O(ND) Difference Algorithm and Its Variations" (Algorithmica, 1986), section 4b. Each box is trimmed of its equal ends, then split where a search forward from its top-left corner meets a search backward from its bottom-right corner. Both halves are diffed the same way. Positions are `(x, y)`, with `x` indexing `a` and `y` indexing `b`, on diagonal `k = x - y`.
//! A box that is not minimal can give up on an exact split in two ways: - the long-snake heuristic: past `MYERS_HEURISTIC_COST` edits, at a long run of equal pairs that has come far; - the cost cap: at `max_cost` edits, at the furthest either search has come.
//! The half the search has explored then becomes minimal, and the other half does not. An exact split makes both halves minimal.

use crate::diff::{_mark_deleted, _mark_inserted, Changes};
use crate::scratch::Scratch;

/// The depth of the work stacks. Taking the smaller half of each split first keeps them within it.
pub(crate) const MYERS_MAX_DEPTH: usize = 64;

/// The default cost cap is never lower than this.
const MYERS_MIN_COST: isize = 256;

/// The long-snake heuristic only starts past this many edits.
const MYERS_HEURISTIC_COST: isize = 256;

/// A snake is long past this many equal pairs. A split by the heuristic needs this many equal pairs beside it.
const MYERS_SNAKE_LEN: isize = 20;

/// A split by the heuristic must have come further than this many times the edits.
const MYERS_HEURISTIC_FACTOR: isize = 4;

/// What a forward search holds on a diagonal it has not reached yet.
const MYERS_FORWARD_UNREACHED: i32 = -1;

/// What a backward search holds on a diagonal it has not reached yet.
const MYERS_BACKWARD_UNREACHED: i32 = i32::MAX;

/// `a[a_lo:a_hi]` against `b[b_lo:b_hi]`. A minimal box is always diffed exactly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Box {
    pub(crate) a_lo: isize,
    pub(crate) a_hi: isize,
    pub(crate) b_lo: isize,
    pub(crate) b_hi: isize,
    pub(crate) minimal: bool,
}

/// Diffs any box within `a` and `b`. For each diagonal, `fwd` holds the largest `x` the forward search has reached, and `bwd` the smallest `x` the backward search has reached. Both are indexed by the diagonal itself, from `-len(b)-1` to `len(a)+1`, stored with a `zero` offset.
pub(crate) struct Myers<'i, 's> {
    pub(crate) a: &'i [i32],
    pub(crate) b: &'i [i32],
    pub(crate) fwd: &'s mut [i32],
    pub(crate) bwd: &'s mut [i32],
    pub(crate) zero: isize,
}

/// Returns the number of tokens in `box`.
pub(crate) fn box_size(box_: Box) -> isize {
    return (box_.a_hi - box_.a_lo) + (box_.b_hi - box_.b_lo);
}

/// The scratch `myers_make` takes for inputs of length `n` and `m`.
pub(crate) fn myers_scratch_size(n: isize, m: isize) -> isize {
    return 2 * Scratch::bytes::<i32>(n + m + 3);
}

/// The cost cap for `n` by `m` tokens: `max_cost` when it is set, otherwise about the square root of the tokens.
pub(crate) fn myers_cost(max_cost: isize, n: isize, m: isize) -> isize {
    if max_cost > 0 {
        return max_cost;
    }
    let r = rough_sqrt(n + m + 3);
    return if r > MYERS_MIN_COST {
        r
    } else {
        MYERS_MIN_COST
    };
}

/// A power of two near the square root of `n`: one bit for every two bits of `n`. 1 for 0.
pub(crate) fn rough_sqrt(n: isize) -> isize {
    let mut r: isize = 1;
    let mut rest = n;
    while rest > 0 {
        r <<= 1;
        rest >>= 2;
    }
    return r;
}

/// Diffs `a` against `b` into zeroed `changes`. Gives back its scratch.
pub(crate) fn myers(
    a: &[i32],
    b: &[i32],
    changes: &mut Changes,
    s: &mut Scratch<'_>,
    minimal: bool,
    max_cost: isize,
) {
    let start = s.pos();
    let mut md = myers_make(a, b, s);
    myers_box(
        &mut md,
        changes,
        Box {
            a_lo: 0,
            a_hi: a.len() as isize,
            b_lo: 0,
            b_hi: b.len() as isize,
            minimal,
        },
        myers_cost(max_cost, a.len() as isize, b.len() as isize),
    );
    s.set_pos(start);
    return;
}

/// Takes `myers_scratch_size(len(a), len(b))` bytes from `s`.
pub(crate) fn myers_make<'i, 's>(a: &'i [i32], b: &'i [i32], s: &mut Scratch<'s>) -> Myers<'i, 's> {
    let diagonals = a.len() as isize + b.len() as isize + 3;
    let fwd = s.take::<i32>(diagonals);
    let bwd = s.take::<i32>(diagonals);

    // Diagonal 0 sits after the `len(b) + 1` diagonals below it.
    let zero = b.len() as isize + 1;
    return Myers {
        a,
        b,
        fwd,
        bwd,
        zero,
    };
}

/// Diffs `box_` into `changes`, marking bits only inside it. Boxes that are not minimal give up at `max_cost` edits.
pub(crate) fn myers_box<'i, 's>(
    md: &mut Myers<'i, 's>,
    changes: &mut Changes,
    box_: Box,
    max_cost: isize,
) {
    let a_len = md.a.len() as isize;
    let b_len = md.b.len() as isize;
    assert!(
        0 <= box_.a_lo && box_.a_lo <= box_.a_hi && box_.a_hi <= a_len,
        "box outside the inputs"
    );
    assert!(
        0 <= box_.b_lo && box_.b_lo <= box_.b_hi && box_.b_hi <= b_len,
        "box outside the inputs"
    );

    let mut stack = [Box::default(); MYERS_MAX_DEPTH];
    let mut depth: usize = 0;
    let mut cur = box_;
    loop {
        // Equal ends need nothing marked.
        while cur.a_lo < cur.a_hi
            && cur.b_lo < cur.b_hi
            && md.a[cur.a_lo as usize] == md.b[cur.b_lo as usize]
        {
            cur.a_lo += 1;
            cur.b_lo += 1;
        }
        while cur.a_lo < cur.a_hi
            && cur.b_lo < cur.b_hi
            && md.a[(cur.a_hi - 1) as usize] == md.b[(cur.b_hi - 1) as usize]
        {
            cur.a_hi -= 1;
            cur.b_hi -= 1;
        }

        if cur.a_lo == cur.a_hi {
            _mark_inserted(changes, cur.b_lo, cur.b_hi);
        } else if cur.b_lo == cur.b_hi {
            _mark_deleted(changes, cur.a_lo, cur.a_hi);
        } else {
            let (lo, hi) = myers_split(md, cur, max_cost);
            assert!(
                cur.a_lo <= lo.a_hi && lo.a_hi <= cur.a_hi,
                "Myers split outside its box"
            );
            assert!(
                cur.b_lo <= lo.b_hi && lo.b_hi <= cur.b_hi,
                "Myers split outside its box"
            );

            // A half is only the whole box when it is handed on as minimal.
            assert!(
                box_size(lo) < box_size(cur) || (lo.minimal && !cur.minimal),
                "Myers split made no progress"
            );
            assert!(
                box_size(hi) < box_size(cur) || (hi.minimal && !cur.minimal),
                "Myers split made no progress"
            );

            // The smaller half first, keeping the stack within `MYERS_MAX_DEPTH`.
            if box_size(lo) <= box_size(hi) {
                stack[depth] = hi;
                cur = lo;
            } else {
                stack[depth] = lo;
                cur = hi;
            }
            depth += 1;
            continue;
        }

        if depth == 0 {
            break;
        }
        depth -= 1;
        cur = stack[depth];
    }
    return;
}

/// Makes the two boxes either side of split point `(x, y)`.
fn split_at(box_: Box, x: isize, y: isize, lo_minimal: bool, hi_minimal: bool) -> (Box, Box) {
    let lo = Box {
        a_lo: box_.a_lo,
        a_hi: x,
        b_lo: box_.b_lo,
        b_hi: y,
        minimal: lo_minimal,
    };
    let hi = Box {
        a_lo: x,
        a_hi: box_.a_hi,
        b_lo: y,
        b_hi: box_.b_hi,
        minimal: hi_minimal,
    };
    return (lo, hi);
}

/// Whether `MYERS_SNAKE_LEN` pairs from `a[x]` and `b[y]` on are equal.
fn equal_run(a: &[i32], b: &[i32], x: isize, y: isize) -> bool {
    let mut t: isize = 0;
    while t < MYERS_SNAKE_LEN {
        if a[(x + t) as usize] != b[(y + t) as usize] {
            return false;
        }
        t += 1;
    }
    return true;
}

/// Splits `box_` in two where the forward and backward searches meet, or where a box that is not minimal gives up. Both sides are non-empty, and the first and last tokens differ.
fn myers_split<'i, 's>(md: &mut Myers<'i, 's>, box_: Box, max_cost: isize) -> (Box, Box) {
    let a = md.a;
    let b = md.b;
    let zero = md.zero;
    let fwd = &mut *md.fwd;
    let bwd = &mut *md.bwd;
    let a_lo = box_.a_lo;
    let a_hi = box_.a_hi;
    let b_lo = box_.b_lo;
    let b_hi = box_.b_hi;

    // The diagonals through the box, those of the two corners the searches start from, and which step checks whether the searches meet.
    let diag_lo = a_lo - b_hi;
    let diag_hi = a_hi - b_lo;
    let fwd_start = a_lo - b_lo;
    let bwd_start = a_hi - b_hi;
    let meet_forward = (fwd_start - bwd_start) & 1 != 0;

    let mut fwd_lo = fwd_start;
    let mut fwd_hi = fwd_start;
    let mut bwd_lo = bwd_start;
    let mut bwd_hi = bwd_start;
    fwd[(fwd_start + zero) as usize] = a_lo as i32;
    bwd[(bwd_start + zero) as usize] = a_hi as i32;

    let mut d: isize = 1;
    loop {
        let mut long_snake = false;

        // Forward: widen the range by a diagonal on each side, or narrow it at the box's sides.
        if fwd_lo > diag_lo {
            fwd_lo -= 1;
            fwd[(fwd_lo - 1 + zero) as usize] = MYERS_FORWARD_UNREACHED;
        } else {
            fwd_lo += 1;
        }
        if fwd_hi < diag_hi {
            fwd_hi += 1;
            fwd[(fwd_hi + 1 + zero) as usize] = MYERS_FORWARD_UNREACHED;
        } else {
            fwd_hi -= 1;
        }

        let mut k = fwd_hi;
        while k >= fwd_lo {
            // From the diagonal below by a deletion, ties included, or from the one above by an insertion.
            let mut x: isize = if fwd[(k - 1 + zero) as usize] >= fwd[(k + 1 + zero) as usize] {
                fwd[(k - 1 + zero) as usize] as isize + 1
            } else {
                fwd[(k + 1 + zero) as usize] as isize
            };
            let mut y = x - k;

            let start = x;
            while x < a_hi && y < b_hi && a[x as usize] == b[y as usize] {
                x += 1;
                y += 1;
            }
            if x - start > MYERS_SNAKE_LEN {
                long_snake = true;
            }

            fwd[(k + zero) as usize] = x as i32;
            if meet_forward
                && bwd_lo <= k
                && k <= bwd_hi
                && (bwd[(k + zero) as usize] as isize) <= x
            {
                return split_at(box_, x, y, true, true);
            }
            k -= 2;
        }

        // Backward: the same from the other corner.
        if bwd_lo > diag_lo {
            bwd_lo -= 1;
            bwd[(bwd_lo - 1 + zero) as usize] = MYERS_BACKWARD_UNREACHED;
        } else {
            bwd_lo += 1;
        }
        if bwd_hi < diag_hi {
            bwd_hi += 1;
            bwd[(bwd_hi + 1 + zero) as usize] = MYERS_BACKWARD_UNREACHED;
        } else {
            bwd_hi -= 1;
        }

        let mut k = bwd_hi;
        while k >= bwd_lo {
            // From the diagonal below by an insertion, or from the one above by a deletion, ties included.
            let mut x: isize = if bwd[(k - 1 + zero) as usize] < bwd[(k + 1 + zero) as usize] {
                bwd[(k - 1 + zero) as usize] as isize
            } else {
                bwd[(k + 1 + zero) as usize] as isize - 1
            };
            let mut y = x - k;

            let end = x;
            while x > a_lo && y > b_lo && a[(x - 1) as usize] == b[(y - 1) as usize] {
                x -= 1;
                y -= 1;
            }
            if end - x > MYERS_SNAKE_LEN {
                long_snake = true;
            }

            bwd[(k + zero) as usize] = x as i32;
            if !meet_forward && fwd_lo <= k && k <= fwd_hi && x <= fwd[(k + zero) as usize] as isize
            {
                return split_at(box_, x, y, true, true);
            }
            k -= 2;
        }

        if box_.minimal {
            d += 1;
            continue;
        }

        // The long-snake heuristic: split after a long snake that has come far, forward first.
        if long_snake && d > MYERS_HEURISTIC_COST {
            let mut best: isize = 0;
            let mut best_x: isize = 0;
            let mut best_y: isize = 0;
            let mut k = fwd_hi;
            while k >= fwd_lo {
                let x = fwd[(k + zero) as usize] as isize;
                let y = x - k;
                let v = (x - a_lo) + (y - b_lo) - (k - fwd_start).abs();
                if v > MYERS_HEURISTIC_FACTOR * d
                    && v > best
                    && a_lo + MYERS_SNAKE_LEN <= x
                    && x < a_hi
                    && b_lo + MYERS_SNAKE_LEN <= y
                    && y < b_hi
                    && equal_run(a, b, x - MYERS_SNAKE_LEN, y - MYERS_SNAKE_LEN)
                {
                    best = v;
                    best_x = x;
                    best_y = y;
                }
                k -= 2;
            }
            if best > 0 {
                return split_at(box_, best_x, best_y, true, false);
            }

            let mut k = bwd_hi;
            while k >= bwd_lo {
                let x = bwd[(k + zero) as usize] as isize;
                let y = x - k;
                let v = (a_hi - x) + (b_hi - y) - (k - bwd_start).abs();
                if v > MYERS_HEURISTIC_FACTOR * d
                    && v > best
                    && a_lo < x
                    && x <= a_hi - MYERS_SNAKE_LEN
                    && b_lo < y
                    && y <= b_hi - MYERS_SNAKE_LEN
                    && equal_run(a, b, x, y)
                {
                    best = v;
                    best_x = x;
                    best_y = y;
                }
                k -= 2;
            }
            if best > 0 {
                return split_at(box_, best_x, best_y, false, true);
            }
        }

        // The cost cap: split where the search that has come further got to.
        if d >= max_cost {
            let mut fwd_sum: isize = -1;
            let mut fwd_x: isize = 0;
            let mut fwd_y: isize = 0;
            let mut k = fwd_hi;
            while k >= fwd_lo {
                let mut x = fwd[(k + zero) as usize] as isize;
                if x > a_hi {
                    x = a_hi;
                }
                let mut y = x - k;
                if y > b_hi {
                    x = b_hi + k;
                    y = b_hi;
                }
                if x + y > fwd_sum {
                    fwd_sum = x + y;
                    fwd_x = x;
                    fwd_y = y;
                }
                k -= 2;
            }

            let mut bwd_sum = isize::MAX;
            let mut bwd_x: isize = 0;
            let mut bwd_y: isize = 0;
            let mut k = bwd_hi;
            while k >= bwd_lo {
                let mut x = bwd[(k + zero) as usize] as isize;
                if x < a_lo {
                    x = a_lo;
                }
                let mut y = x - k;
                if y < b_lo {
                    x = b_lo + k;
                    y = b_lo;
                }
                if x + y < bwd_sum {
                    bwd_sum = x + y;
                    bwd_x = x;
                    bwd_y = y;
                }
                k -= 2;
            }

            if (a_hi + b_hi) - bwd_sum < fwd_sum - (a_lo + b_lo) {
                return split_at(box_, fwd_x, fwd_y, true, false);
            }
            return split_at(box_, bwd_x, bwd_y, false, true);
        }
        d += 1;
    }
}
