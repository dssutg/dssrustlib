//! Ratcliff/Obershelp ("gestalt pattern matching").
//! Split each region around its longest common block, then diff both sides the same way. Ties go to the block ending earliest in `a`, then earliest in `b`. Not minimal, but the matches are long and contiguous.
//! Dynamic programming over two rows finds the longest block. `row[j+1]` is the length of the run of matches ending at the current token of `a` and at `b[j]`. A row holds only the runs reaching it, listed by position. The rows stay sparse and are cleared through the same lists.
//! A token occurring in `b` more than `RO_FREQUENT` times (often `}` or a blank line in code) can carry a run on but never start one. Its row only continues the runs that reached the token before it. That costs no more than there are runs, however often the token occurs. Any other token's row starts a run at each of its occurrences, found through a chain. A block's length counts the frequent tokens inside it. The chosen block grows back through any equal tokens just before it. A region with only frequent tokens in common goes to Myers.
//! The search can still be quadratic when tokens repeat a lot. The whole diff has a budget of `RO_STEPS_PER_TOKEN * (n+m)` steps, or `max_cost * (n+m)` when that is set. Myers diffs the regions left when it runs out, and any region whose search would overrun it.

use crate::diff::{_mark_deleted, _mark_inserted, Changes};
use crate::myers::{
    box_size, myers_box, myers_cost, myers_make, myers_scratch_size, Box as Diff_Box, Myers,
    MYERS_MAX_DEPTH,
};
use crate::scratch::Scratch;

/// The default budget for the whole diff, in search steps per token.
const RO_STEPS_PER_TOKEN: isize = 64;

/// A token occurring in `b` more often than this cannot start a block. Histogram's anchors have the same limit.
const RO_FREQUENT: isize = 64;

/// The end of a chain of occurrences.
const RO_NONE: isize = -1;

/// Scratch and working state for the Ratcliff/Obershelp algorithm.
struct Ratcliff_Obershelp<'i, 's> {
    a: &'i [i32],
    b: &'i [i32],
    /// The first occurrence of each ID in the region of `b` being searched, or `RO_NONE`.
    first: &'s mut [i32],
    /// The next occurrence of `b[j]` in that region, or `RO_NONE`.
    next: &'s mut [i32],
    /// Occurrences of each ID in the whole of `b`.
    b_count: &'s mut [i32],
    /// Rows: the length of the run ending at `b[j]` is at index `j+1`.
    prev: &'s mut [i32],
    /// The current row.
    cur: &'s mut [i32],
    /// Where in `b` the runs of `prev` end, the first `prev_len` of them.
    prev_at: &'s mut [i32],
    /// Where in `b` the runs of `cur` end.
    cur_at: &'s mut [i32],
    /// Number of runs in `prev`.
    prev_len: isize,
    /// Myers state used for fallback regions.
    myers: Myers<'i, 's>,
    /// Cost cap passed to Myers and used for the budget when positive.
    max_cost: isize,
    /// Remaining search steps.
    work_left: isize,
}

/// Scratch bytes needed by the Ratcliff/Obershelp algorithm.
pub(crate) fn ratcliff_obershelp_scratch_size(n: isize, m: isize, id_count: isize) -> isize {
    let chains = Scratch::bytes::<i32>(id_count) + Scratch::bytes::<i32>(m);
    let counts = Scratch::bytes::<i32>(id_count);
    let rows = 2 * Scratch::bytes::<i32>(m + 1) + 2 * Scratch::bytes::<i32>(m);
    return chains + counts + rows + myers_scratch_size(n, m);
}

/// Diffs `a` against `b` into zeroed `changes`. Gives back its scratch.
pub(crate) fn ratcliff_obershelp<'i, 's>(
    a: &'i [i32],
    b: &'i [i32],
    id_count: isize,
    changes: &mut Changes,
    s: &mut Scratch<'s>,
    max_cost: isize,
) {
    let n = a.len() as isize;
    let m = b.len() as isize;
    let first = s.take::<i32>(id_count);
    let next = s.take::<i32>(m);
    let b_count = s.take::<i32>(id_count);
    let prev = s.take::<i32>(m + 1);
    let cur = s.take::<i32>(m + 1);
    let prev_at = s.take::<i32>(m);
    let cur_at = s.take::<i32>(m);
    let myers = myers_make(a, b, s);
    let mut work_left = RO_STEPS_PER_TOKEN * (n + m);
    if max_cost > 0 {
        let tokens = std::cmp::max(n + m, 1);
        work_left = if max_cost <= isize::MAX / tokens {
            max_cost * tokens
        } else {
            isize::MAX
        };
    }
    let mut ro = Ratcliff_Obershelp {
        a,
        b,
        first,
        next,
        b_count,
        prev,
        cur,
        prev_at,
        cur_at,
        prev_len: 0,
        myers,
        max_cost,
        work_left,
    };
    let mut x: usize = 0;
    while x < ro.first.len() {
        ro.first[x] = RO_NONE as i32;
        x += 1;
    }
    let mut x: usize = 0;
    while x < ro.prev.len() {
        ro.prev[x] = 0;
        ro.cur[x] = 0;
        x += 1;
    }
    let mut x: usize = 0;
    while x < ro.b_count.len() {
        ro.b_count[x] = 0;
        x += 1;
    }
    for id in b {
        ro.b_count[*id as usize] += 1;
    }

    let mut stack = [Diff_Box::default(); MYERS_MAX_DEPTH];
    let mut depth: usize = 0;
    let mut box_ = Diff_Box {
        a_lo: 0,
        a_hi: n,
        b_lo: 0,
        b_hi: m,
        minimal: false,
    };
    loop {
        if box_.a_lo == box_.a_hi {
            _mark_inserted(changes, box_.b_lo, box_.b_hi);
        } else if box_.b_lo == box_.b_hi {
            _mark_deleted(changes, box_.a_lo, box_.a_hi);
        } else {
            let (i, j, k, searched) = ratcliff_obershelp_longest_block(&mut ro, box_);
            if !searched {
                let region_n = box_.a_hi - box_.a_lo;
                let region_m = box_.b_hi - box_.b_lo;
                myers_box(
                    &mut ro.myers,
                    changes,
                    box_,
                    myers_cost(ro.max_cost, region_n, region_m),
                );
            } else if k == 0 {
                _mark_deleted(changes, box_.a_lo, box_.a_hi);
                _mark_inserted(changes, box_.b_lo, box_.b_hi);
            } else {
                let lo = Diff_Box {
                    a_lo: box_.a_lo,
                    a_hi: i,
                    b_lo: box_.b_lo,
                    b_hi: j,
                    minimal: false,
                };
                let hi = Diff_Box {
                    a_lo: i + k,
                    a_hi: box_.a_hi,
                    b_lo: j + k,
                    b_hi: box_.b_hi,
                    minimal: false,
                };

                // The smaller side first, keeping the stack within `MYERS_MAX_DEPTH`.
                if box_size(lo) <= box_size(hi) {
                    stack[depth] = hi;
                    box_ = lo;
                } else {
                    stack[depth] = lo;
                    box_ = hi;
                }
                depth += 1;
                continue;
            }
        }

        if depth == 0 {
            break;
        }
        depth -= 1;
        box_ = stack[depth];
    }
    return;
}

/// Returns the longest block `a[i:i+k] == b[j:j+k]` within `box_` that starts with a token that is not frequent. The block is grown back through any equal tokens before it. `k == 0` means there is none. `searched` is false when the region needs diffing another way: the work budget ran out first, or only frequent tokens match.
fn ratcliff_obershelp_longest_block(
    ro: &mut Ratcliff_Obershelp<'_, '_>,
    box_: Diff_Box,
) -> (isize, isize, isize, bool) {
    let a = ro.a;
    let b = ro.b;
    let mut i: isize = 0;
    let mut j: isize = 0;
    let mut k: isize = 0;
    if ro.work_left < 0 {
        return (i, j, k, false);
    }

    // Chain the occurrences of each token in this region of `b`, in order.
    let mut y = box_.b_hi - 1;
    while y >= box_.b_lo {
        let id = b[y as usize] as usize;
        let first_for_id = ro.first[id];
        ro.next[y as usize] = first_for_id;
        ro.first[id] = y as i32;
        y -= 1;
    }

    let mut searched = true;
    let mut frequent_in_common = false;
    ro.prev_len = 0;
    let mut x = box_.a_lo;
    while x < box_.a_hi {
        let mut cur_len: isize = 0;
        let ax = a[x as usize];
        if (ro.b_count[ax as usize] as isize) > RO_FREQUENT {
            if ro.first[ax as usize] as isize != RO_NONE {
                frequent_in_common = true;
            }

            // Carry on the runs that reached the token before, where `a[x]` matches next.
            let mut p_idx: usize = 0;
            while p_idx < ro.prev_len as usize {
                let p = ro.prev_at[p_idx];
                let y = p as isize + 1;
                if y < box_.b_hi && b[y as usize] == ax {
                    cur_len = ratcliff_obershelp_extend(ro, cur_len, x, y, &mut i, &mut j, &mut k);
                }
                ro.work_left -= 1;
                p_idx += 1;
            }
        } else {
            // Every occurrence starts a run, or carries on the one ending just before it.
            let mut y = ro.first[ax as usize] as isize;
            while y != RO_NONE {
                cur_len = ratcliff_obershelp_extend(ro, cur_len, x, y, &mut i, &mut j, &mut k);
                ro.work_left -= 1;
                y = ro.next[y as usize] as isize;
            }
        }

        // Clear the previous row through its list, then swap the rows.
        let mut p_idx: usize = 0;
        while p_idx < ro.prev_len as usize {
            let p = ro.prev_at[p_idx];
            ro.prev[(p + 1) as usize] = 0;
            p_idx += 1;
        }
        std::mem::swap(&mut ro.prev, &mut ro.cur);
        std::mem::swap(&mut ro.prev_at, &mut ro.cur_at);
        ro.prev_len = cur_len;

        if ro.work_left < 0 {
            searched = false;
            break;
        }
        x += 1;
    }

    // Leave the rows and chains empty for the next region.
    let mut p_idx: usize = 0;
    while p_idx < ro.prev_len as usize {
        let p = ro.prev_at[p_idx];
        ro.prev[(p + 1) as usize] = 0;
        p_idx += 1;
    }
    ro.prev_len = 0;
    let mut y = box_.b_lo;
    while y < box_.b_hi {
        let id = b[y as usize] as usize;
        ro.first[id] = RO_NONE as i32;
        y += 1;
    }

    if searched {
        if k > 0 {
            // Take in the equal tokens just before it, frequent ones included.
            while i > box_.a_lo && j > box_.b_lo && a[(i - 1) as usize] == b[(j - 1) as usize] {
                i -= 1;
                j -= 1;
                k += 1;
            }
        } else if frequent_in_common {
            // Only frequent tokens match. Myers diffs that better than calling it all changes.
            searched = false;
        }
    }
    return (i, j, k, searched);
}

/// Records the run through `a[x]` and `b[y]` in the current row, and keeps it if it is the longest so far.
fn ratcliff_obershelp_extend(
    ro: &mut Ratcliff_Obershelp<'_, '_>,
    cur_len: isize,
    x: isize,
    y: isize,
    i: &mut isize,
    j: &mut isize,
    k: &mut isize,
) -> isize {
    let length = ro.prev[y as usize] as isize + 1;
    ro.cur[(y + 1) as usize] = length as i32;
    ro.cur_at[cur_len as usize] = y as i32;
    if length > *k {
        *i = x - length + 1;
        *j = y - length + 1;
        *k = length;
    }
    return cur_len + 1;
}
