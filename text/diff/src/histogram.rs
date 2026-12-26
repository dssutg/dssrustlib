//! Histogram diff.
//! Each region is split around a run of equal tokens anchored on its rarest tokens. The regions before and after the run are then diffed the same way. How rare a token is counts only the region of `a`.
//! A token occurring more than `HISTOGRAM_MAX_OCCURRENCES` times in the region cannot anchor a run. A region whose tokens in common are all that frequent is diffed again by `rediff`: Myers after `.Prune`'s preparation.

use crate::compact::{rediff, rediff_scratch_size, Compact_Side, Group};
use crate::diff::{_inserted_offset, _mark_deleted, _mark_inserted, Changes};
use crate::myers::{Box as Diff_Box, MYERS_MAX_DEPTH};
use crate::scratch::Scratch;

/// A token occurring more often than this in the region of `a` is too frequent to anchor on.
const HISTOGRAM_MAX_OCCURRENCES: isize = 64;

/// The end of a chain of occurrences.
const HISTOGRAM_NONE: isize = -1;

/// Scratch state for histogram diffing.
struct Histogram<'a> {
    a: &'a [i32],
    b: &'a [i32],
    /// The occurrences of each ID in the region of `a`, zero outside a search.
    count: &'a mut [i32],
    /// The first occurrence of each ID in the region of `a`, wherever `count` is not 0.
    first: &'a mut [i32],
    /// The next occurrence of `a[i]` in the region, or `HISTOGRAM_NONE`.
    next: &'a mut [i32],
}

/// What the search of a region found.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Histogram_Found {
    /// No tokens in common.
    Nothing,
    /// A run to split around.
    Run,
    /// Only tokens too frequent to anchor on.
    Fall_Back,
}

/// Scratch bytes needed by the histogram algorithm.
pub(crate) fn histogram_scratch_size(n: isize, m: isize, id_count: isize) -> isize {
    return 2 * Scratch::bytes::<i32>(id_count)
        + Scratch::bytes::<i32>(n)
        + rediff_scratch_size(n, m, id_count);
}

/// Diffs `a` against `b` into zeroed `changes`. Gives back its scratch.
pub(crate) fn histogram(
    a: &[i32],
    b: &[i32],
    id_count: isize,
    changes: &mut Changes,
    s: &mut Scratch<'_>,
    max_cost: isize,
) {
    let start = s.pos();
    let count = s.take::<i32>(id_count);
    let first = s.take::<i32>(id_count);
    let next = s.take::<i32>(a.len() as isize);
    let mut h = Histogram {
        a,
        b,
        count,
        first,
        next,
    };
    let mut idx: usize = 0;
    while idx < h.count.len() {
        h.count[idx] = 0;
        idx += 1;
    }

    let mut stack = [Diff_Box::default(); MYERS_MAX_DEPTH];
    let mut depth: usize = 0;
    let mut box_ = Diff_Box {
        a_lo: 0,
        a_hi: a.len() as isize,
        b_lo: 0,
        b_hi: b.len() as isize,
        minimal: false,
    };
    loop {
        if box_.a_lo == box_.a_hi {
            _mark_inserted(changes, box_.b_lo, box_.b_hi);
        } else if box_.b_lo == box_.b_hi {
            _mark_deleted(changes, box_.a_lo, box_.a_hi);
        } else {
            let (run, found) = histogram_best_run(&mut h, box_);
            match found {
                Histogram_Found::Fall_Back => {
                    let this = Compact_Side {
                        ids: a,
                        offset: 0,
                        indents: None,
                    };
                    let other = Compact_Side {
                        ids: b,
                        offset: _inserted_offset(changes),
                        indents: None,
                    };
                    rediff(
                        changes,
                        this,
                        other,
                        Group {
                            start: box_.a_lo,
                            end: box_.a_hi,
                        },
                        Group {
                            start: box_.b_lo,
                            end: box_.b_hi,
                        },
                        id_count,
                        max_cost,
                        s,
                    );
                }
                Histogram_Found::Nothing => {
                    _mark_deleted(changes, box_.a_lo, box_.a_hi);
                    _mark_inserted(changes, box_.b_lo, box_.b_hi);
                }
                Histogram_Found::Run => {
                    let lo = Diff_Box {
                        a_lo: box_.a_lo,
                        a_hi: run.a_lo,
                        b_lo: box_.b_lo,
                        b_hi: run.b_lo,
                        minimal: false,
                    };
                    let hi = Diff_Box {
                        a_lo: run.a_hi,
                        a_hi: box_.a_hi,
                        b_lo: run.b_hi,
                        b_hi: box_.b_hi,
                        minimal: false,
                    };

                    // The smaller side first, keeping the stack within `MYERS_MAX_DEPTH`.
                    if crate::myers::box_size(lo) <= crate::myers::box_size(hi) {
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
        }

        if depth == 0 {
            break;
        }
        depth -= 1;
        box_ = stack[depth];
    }
    s.set_pos(start);
    return;
}

/// Finds the run of equal tokens to split `box_` around. Both sides are non-empty.
/// Each token of `b`, in order, anchors a run at every occurrence of its ID in `a` when it is rare enough. The run grows both ways. It is the best if it is longer than the best so far, or if its rarest token is rarer. Tokens of `b` inside a run are not tried on their own.
fn histogram_best_run(h: &mut Histogram<'_>, box_: Diff_Box) -> (Diff_Box, Histogram_Found) {
    let a = h.a;
    let b = h.b;
    let count = &mut *h.count;
    let first = &mut *h.first;
    let next = &mut *h.next;

    // Chain the occurrences of each ID in the region of `a`, from the lowest index.
    let mut i = box_.a_hi - 1;
    while i >= box_.a_lo {
        let id = a[i as usize] as usize;
        next[i as usize] = HISTOGRAM_NONE as i32;
        if count[id] > 0 {
            next[i as usize] = first[id];
        }
        first[id] = i as i32;
        count[id] += 1;
        i -= 1;
    }

    let mut best_count: isize = HISTOGRAM_MAX_OCCURRENCES + 1;
    let mut best_span: isize = 0; // the best run's length in `a` minus one
    let mut has_common = false;
    let mut has_run = false;
    let mut run = Diff_Box::default();

    let mut j = box_.b_lo;
    while j < box_.b_hi {
        let mut next_j = j + 1;
        let c = count[b[j as usize] as usize] as isize;
        if c == 0 {
            // Not in the region of `a`.
        } else if c > best_count {
            has_common = true;
        } else {
            has_common = true;
            let mut i = first[b[j as usize] as usize] as isize;
            while i != HISTOGRAM_NONE {
                // Grow the run around `a[i] == b[j]`, noting its rarest token.
                let mut rarest = c;
                let mut a_lo = i;
                let mut b_lo = j;
                while a_lo > box_.a_lo
                    && b_lo > box_.b_lo
                    && a[(a_lo - 1) as usize] == b[(b_lo - 1) as usize]
                {
                    a_lo -= 1;
                    b_lo -= 1;
                    if rarest > 1 {
                        let ca = count[a[a_lo as usize] as usize] as isize;
                        if ca < rarest {
                            rarest = ca;
                        }
                    }
                }
                let mut a_last = i;
                let mut b_last = j;
                while a_last < box_.a_hi - 1
                    && b_last < box_.b_hi - 1
                    && a[(a_last + 1) as usize] == b[(b_last + 1) as usize]
                {
                    a_last += 1;
                    b_last += 1;
                    if rarest > 1 {
                        let ca = count[a[a_last as usize] as usize] as isize;
                        if ca < rarest {
                            rarest = ca;
                        }
                    }
                }

                if b_last + 1 > next_j {
                    next_j = b_last + 1;
                }
                if a_last - a_lo > best_span || rarest < best_count {
                    run = Diff_Box {
                        a_lo,
                        a_hi: a_last + 1,
                        b_lo,
                        b_hi: b_last + 1,
                        minimal: false,
                    };
                    best_span = a_last - a_lo;
                    best_count = rarest;
                    has_run = true;
                }

                // The next occurrence past the run.
                i = next[i as usize] as isize;
                while i != HISTOGRAM_NONE && i <= a_last {
                    i = next[i as usize] as isize;
                }
            }
        }
        j = next_j;
    }

    // Leave the counts zeroed for the next region.
    let mut i = box_.a_lo;
    while i < box_.a_hi {
        count[a[i as usize] as usize] = 0;
        i += 1;
    }

    let mut found = Histogram_Found::Nothing;
    if has_common && best_count > HISTOGRAM_MAX_OCCURRENCES {
        found = Histogram_Found::Fall_Back;
    } else if has_run {
        found = Histogram_Found::Run;
    }
    return (run, found);
}
