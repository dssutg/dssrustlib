//! The `.Compact` post-pass.
//! It slides each group of changes along equal tokens to where git puts it: beside a change on the other side if it can, otherwise as far down as it goes. With `.Indent_Heuristic` it picks a position by the indentation and blank lines around it instead. With `.Histogram` each group that moved or grew is diffed again against its partner.
//! A group is a maximal run of changed tokens on one side, and may be empty. A side with `u` unchanged tokens has `u + 1` groups: one before each unchanged token, and one after the last. The `k`-th group of one side is the partner of the `k`-th group of the other. Both sit between the same pair of unchanged tokens.

use crate::diff::{
    _bit_run, _inserted_offset, bit_get, changes_from_buffer, changes_size, Algorithm, Changes,
    Option_Flags, Options,
};
use crate::prune::{prune, prune_scratch_size};
use crate::scratch::Scratch;

/// The indent of a line of only whitespace.
pub(crate) const LINE_INDENT_BLANK: u8 = 255;

/// An indent is never measured past this.
const LINE_INDENT_MAX: isize = 200;

/// A tab moves to the next multiple of this.
const LINE_INDENT_TAB: isize = 8;

/// The indent heuristic tries a group at most this many positions above the bottom.
const COMPACT_MAX_SLIDING: isize = 100;

/// The indent heuristic looks past at most this many blank lines.
const COMPACT_MAX_BLANKS: isize = 20;

/// Weight for a split at the start of the file.
const INDENT_START_OF_FILE: isize = 1;
/// Weight for a split at the end of the file.
const INDENT_END_OF_FILE: isize = 21;
/// Penalty for each blank line around the split.
const INDENT_BLANKS: isize = -30;
/// Penalty for each blank line after the split.
const INDENT_BLANKS_AFTER: isize = 6;
/// Penalty for indented more than above.
const INDENT_DEEPER: isize = -4;
/// Penalty for indented more than above with blank lines.
const INDENT_DEEPER_BLANKS: isize = 10;
/// Penalty for a block start.
const INDENT_BLOCK_START: isize = 24;
/// Penalty for a block start with blank lines.
const INDENT_BLOCK_START_BLANKS: isize = 17;
/// Penalty for a block end.
const INDENT_BLOCK_END: isize = 23;
/// Penalty for a block end with blank lines.
const INDENT_BLOCK_END_BLANKS: isize = 17;
/// Weight for the sign of a difference in effective indent.
const INDENT_EFFECTIVE_WEIGHT: isize = 60;

/// The options `rediff` diffs with, apart from `max_cost`.
const REDIFF_OPTIONS: Options = Options {
    algorithm: Algorithm::Myers,
    flags: Option_Flags::Prune,
    max_cost: 0,
};

/// One side of a diff, for `.Compact`.
#[derive(Clone, Copy)]
pub(crate) struct Compact_Side<'a> {
    pub(crate) ids: &'a [i32],
    /// Where this side's bits start in `Changes.bits`.
    pub(crate) offset: isize,
    /// One per token, for `.Indent_Heuristic`; `None` otherwise.
    pub(crate) indents: Option<&'a [u8]>,
}

/// The changed tokens `[start, end)` of one side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Group {
    pub(crate) start: isize,
    pub(crate) end: isize,
}

/// A group of one side and its partner, walked through both sides in step.
struct Compact_Walk<'c, 'a, 'b> {
    c: &'c mut Changes,
    this: Compact_Side<'a>,
    other: Compact_Side<'b>,
    g: Group,
    go: Group,
}

/// How good a place to split the indent heuristic finds. Lower is better.
#[derive(Clone, Copy, Debug, Default)]
struct Indent_Score {
    effective_indent: isize,
    penalty: isize,
}

/// Measures the indent of `line`, its final `"\n"` included.
/// A space adds 1, a tab moves to the next multiple of `LINE_INDENT_TAB`, and the other whitespace adds nothing. Returns at most `LINE_INDENT_MAX`, or `LINE_INDENT_BLANK` for a line of only whitespace.
pub(crate) fn line_indent(line: &[u8]) -> u8 {
    let mut indent: isize = 0;
    let mut i: usize = 0;
    while i < line.len() {
        let b = line[i];
        if b == b' ' {
            indent += 1;
        } else if b == b'\t' {
            indent += LINE_INDENT_TAB - indent % LINE_INDENT_TAB;
        } else if b == b'\n' || b == 0x0b || b == 0x0c || b == b'\r' {
            // Adds nothing.
        } else {
            return indent as u8;
        }
        if indent >= LINE_INDENT_MAX {
            return LINE_INDENT_MAX as u8;
        }
        i += 1;
    }
    return LINE_INDENT_BLANK;
}

/// Compacts `a`'s side against `b`, then `b`'s side against `a`.
pub(crate) fn compact(
    a: &[i32],
    b: &[i32],
    indents: Option<&[u8]>,
    id_count: isize,
    changes: &mut Changes,
    s: &mut Scratch<'_>,
    opts: Options,
) {
    let mut a_side = Compact_Side {
        ids: a,
        offset: 0,
        indents: None,
    };
    let mut b_side = Compact_Side {
        ids: b,
        offset: _inserted_offset(changes),
        indents: None,
    };
    match indents {
        Some(slice) => {
            assert_eq!(
                slice.len(),
                a.len() + b.len(),
                "an indent is needed for every line"
            );
            a_side.indents = Some(&slice[..a.len()]);
            b_side.indents = Some(&slice[a.len()..]);
        }
        None => {}
    }

    // Diffing merged groups again is git's for histogram only.
    let rediffing = opts.algorithm == Algorithm::Histogram;
    compact_side(
        changes,
        a_side,
        b_side,
        rediffing,
        id_count,
        opts.max_cost,
        s,
    );
    compact_side(
        changes,
        b_side,
        a_side,
        rediffing,
        id_count,
        opts.max_cost,
        s,
    );
    return;
}

/// The scratch `rediff` takes for any groups within `n` by `m` tokens.
pub(crate) fn rediff_scratch_size(n: isize, m: isize, id_count: isize) -> isize {
    return Scratch::bytes::<u64>(changes_size(n, m))
        + prune_scratch_size(n, m, id_count, REDIFF_OPTIONS);
}

/// Copies `count` bits from `src[src_lo:]` to `dst[dst_lo:]`.
fn copy_bits(dst: &mut [u64], dst_lo: isize, src: &[u64], src_lo: isize, count: isize) {
    let mut t: isize = 0;
    while t < count {
        compact_put_bit(dst, dst_lo + t, bit_get(src, src_lo + t));
        t += 1;
    }
    return;
}

/// Diffs `this.ids[g.start:g.end]` against `other.ids[go.start:go.end]` again, with Myers after `.Prune`'s preparation. Every bit of both groups is then set or cleared: `this` takes the deletions, and `other` the insertions. Gives back its scratch.
pub(crate) fn rediff(
    c: &mut Changes,
    this: Compact_Side<'_>,
    other: Compact_Side<'_>,
    g: Group,
    go: Group,
    id_count: isize,
    max_cost: isize,
    s: &mut Scratch<'_>,
) {
    let start = s.pos();
    let n = g.end - g.start;
    let m = go.end - go.start;
    let words = s.take::<u64>(changes_size(n, m));
    let mut sub = changes_from_buffer(n, m, words);

    let mut opts = REDIFF_OPTIONS;
    opts.max_cost = max_cost;
    prune(
        &this.ids[g.start as usize..g.end as usize],
        &other.ids[go.start as usize..go.end as usize],
        id_count,
        &mut sub,
        s,
        opts,
    );

    copy_bits(&mut c.bits, this.offset + g.start, &sub.bits, 0, n);
    copy_bits(
        &mut c.bits,
        other.offset + go.start,
        &sub.bits,
        _inserted_offset(&sub),
        m,
    );
    s.set_pos(start);
    return;
}

/// Walks the groups of `this` in order, with each partner on `other` in step. Each non-empty group is settled, placed, and with `rediffing` diffed again if it moved or grew.
fn compact_side<'c, 'a, 'b>(
    changes: &'c mut Changes,
    this: Compact_Side<'a>,
    other: Compact_Side<'b>,
    rediffing: bool,
    id_count: isize,
    max_cost: isize,
    s: &mut Scratch<'_>,
) {
    let g = compact_first_group(&*changes, this);
    let go = compact_first_group(&*changes, other);
    let mut w = Compact_Walk {
        c: changes,
        this,
        other,
        g,
        go,
    };
    loop {
        if w.g.start < w.g.end {
            let was = w.g;

            // Settle: slide up and down as far as it goes, again while that merges it with another group.
            let mut earliest_end: isize;
            let mut matching_end: isize;
            loop {
                let size = w.g.end - w.g.start;
                matching_end = -1;
                while compact_can_slide_up(&w) {
                    compact_slide_up(&mut w);
                }
                earliest_end = w.g.end;
                if w.go.start < w.go.end {
                    matching_end = w.g.end;
                }
                while compact_can_slide_down(&w) {
                    compact_slide_down(&mut w);
                    if w.go.start < w.go.end {
                        matching_end = w.g.end;
                    }
                }
                if w.g.end - w.g.start == size {
                    break;
                }
            }

            // Place: the group is at the bottom.
            if w.g.end == earliest_end {
                // It cannot slide at all.
            } else if matching_end >= 0 {
                // Keep a replacement together, rather than a deletion apart from an insertion.
                while w.go.start == w.go.end {
                    compact_slide_up(&mut w);
                }
            } else if w.this.indents.is_some() {
                let ind = match w.this.indents {
                    Some(x) => x,
                    None => &[],
                };
                let target = indent_best_end(ind, w.g, earliest_end);
                while w.g.end > target {
                    compact_slide_up(&mut w);
                }
            }

            if rediffing && w.go.start < w.go.end && w.g != was {
                let this = w.this;
                let other = w.other;
                let g = w.g;
                let go = w.go;
                rediff(w.c, this, other, g, go, id_count, max_cost, s);
            }
        }

        let this = w.this;
        let c_ref: &Changes = &*w.c;
        let moved = compact_next_group(c_ref, this, &mut w.g);
        if !moved {
            break;
        }
        let other = w.other;
        let c_ref2: &Changes = &*w.c;
        let partner_moved = compact_next_group(c_ref2, other, &mut w.go);
        assert!(
            partner_moved,
            "changes have more unchanged tokens on one side"
        );
    }
    assert_eq!(
        w.go.end,
        w.other.ids.len() as isize,
        "changes have more unchanged tokens on one side"
    );
    return;
}

/// Sets or clears bit `i` in `bits`.
pub(crate) fn compact_put_bit(bits: &mut [u64], i: isize, set: bool) {
    let mask = 1u64 << ((i & 63) as u32);
    if set {
        bits[(i >> 6) as usize] |= mask;
    } else {
        bits[(i >> 6) as usize] &= !mask;
    }
    return;
}

/// The group before the first unchanged token of `side`.
fn compact_first_group(c: &Changes, side: Compact_Side<'_>) -> Group {
    return Group {
        start: 0,
        end: _bit_run(
            &c.bits,
            side.offset,
            side.offset + side.ids.len() as isize,
            true,
        ),
    };
}

/// Moves `g` to the next group of `side`, just past the unchanged token that ends it. False at the last group.
fn compact_next_group(c: &Changes, side: Compact_Side<'_>, g: &mut Group) -> bool {
    let n = side.ids.len() as isize;
    if g.end >= n {
        return false;
    }
    g.start = g.end + 1;
    g.end = g.start + _bit_run(&c.bits, side.offset + g.start, side.offset + n, true);
    return true;
}

/// Moves `g` to the previous group of `side`, just before the unchanged token that starts it. False at the first.
fn compact_prev_group(c: &Changes, side: Compact_Side<'_>, g: &mut Group) -> bool {
    if g.start <= 0 {
        return false;
    }
    g.end = g.start - 1;
    g.start = compact_run_start(c, side, g.end);
    return true;
}

/// Where the run of changed tokens ending just before `end` starts.
fn compact_run_start(c: &Changes, side: Compact_Side<'_>, end: isize) -> isize {
    let mut start = end;
    while start > 0 && bit_get(&c.bits, side.offset + start - 1) {
        start -= 1;
    }
    return start;
}

/// Returns whether the group can slide down.
fn compact_can_slide_down(w: &Compact_Walk<'_, '_, '_>) -> bool {
    let ids = w.this.ids;
    return w.g.start < w.g.end
        && w.g.end < ids.len() as isize
        && ids[w.g.end as usize] == ids[w.g.start as usize];
}

/// Returns whether the group can slide up.
fn compact_can_slide_up(w: &Compact_Walk<'_, '_, '_>) -> bool {
    let ids = w.this.ids;
    return w.g.start < w.g.end
        && w.g.start > 0
        && ids[(w.g.start - 1) as usize] == ids[(w.g.end - 1) as usize];
}

/// Slides the group down one token, taking in any group it then touches. The partner moves to the next group.
fn compact_slide_down(w: &mut Compact_Walk<'_, '_, '_>) {
    let offset = w.this.offset;
    let n = w.this.ids.len() as isize;
    compact_put_bit(&mut w.c.bits, offset + w.g.start, false);
    compact_put_bit(&mut w.c.bits, offset + w.g.end, true);
    w.g.start += 1;
    w.g.end += 1;
    w.g.end += _bit_run(&w.c.bits, offset + w.g.end, offset + n, true);

    let other = w.other;
    let c_ref: &Changes = &*w.c;
    let moved = compact_next_group(c_ref, other, &mut w.go);
    assert!(moved, "changes have more unchanged tokens on one side");
    return;
}

/// Slides the group up one token, taking in any group it then touches. The partner moves to the previous group.
fn compact_slide_up(w: &mut Compact_Walk<'_, '_, '_>) {
    let offset = w.this.offset;
    compact_put_bit(&mut w.c.bits, offset + w.g.start - 1, true);
    compact_put_bit(&mut w.c.bits, offset + w.g.end - 1, false);
    w.g.end -= 1;
    let this = w.this;
    let c_ref: &Changes = &*w.c;
    w.g.start = compact_run_start(c_ref, this, w.g.start);

    let other = w.other;
    let c_ref2: &Changes = &*w.c;
    let moved = compact_prev_group(c_ref2, other, &mut w.go);
    assert!(moved, "changes have more unchanged tokens on one side");
    return;
}

/// The indent heuristic. Tries the group `g`, at the bottom, at each end from up to `COMPACT_MAX_SLIDING` above down to where it is, and returns the end that scores best. Ties go to the later, lower end.
fn indent_best_end(indents: &[u8], g: Group, earliest_end: isize) -> isize {
    let size = g.end - g.start;
    let mut best = Indent_Score::default();
    let mut best_end: isize = -1;
    let mut end = std::cmp::max(
        earliest_end,
        std::cmp::max(g.end - size - 1, g.end - COMPACT_MAX_SLIDING),
    );
    while end <= g.end {
        let mut score = Indent_Score::default();
        indent_score_split(indents, end, &mut score);
        indent_score_split(indents, end - size, &mut score);
        if best_end < 0 || indent_compare(score, best) <= 0 {
            best = score;
            best_end = end;
        }
        end += 1;
    }
    return best_end;
}

/// Negative when `x` is better than `y`, and zero when they are as good.
fn indent_compare(x: Indent_Score, y: Indent_Score) -> isize {
    let mut sign: isize = 0;
    if x.effective_indent > y.effective_indent {
        sign = 1;
    } else if x.effective_indent < y.effective_indent {
        sign = -1;
    }
    return INDENT_EFFECTIVE_WEIGHT * sign + (x.penalty - y.penalty);
}

/// Converts an indent byte to the heuristic's value, where a blank line has indent -1.
fn indent_of(x: u8) -> isize {
    if x == LINE_INDENT_BLANK {
        return -1;
    }
    return x as isize;
}

/// Adds to `score` for a split just above line `s`, from the indents of the lines around it. A blank line has indent -1, and so does the line past the end.
fn indent_score_split(indents: &[u8], s: isize, score: &mut Indent_Score) {
    let n = indents.len() as isize;

    // The line itself.
    let end_of_file = s >= n;
    let mut indent: isize = -1;
    if !end_of_file {
        indent = indent_of(indents[s as usize]);
    }

    // The first line above that is not blank, looking past `COMPACT_MAX_BLANKS` blank lines at most.
    let mut pre_blank: isize = 0;
    let mut pre_indent: isize = -1;
    let mut i = s - 1;
    while i >= 0 {
        if indents[i as usize] != LINE_INDENT_BLANK {
            pre_indent = indents[i as usize] as isize;
            break;
        }
        pre_blank += 1;
        if pre_blank == COMPACT_MAX_BLANKS {
            pre_indent = 0;
            break;
        }
        i -= 1;
    }

    // The same below, from the line after it.
    let mut post_blank: isize = 0;
    let mut post_indent: isize = -1;
    let mut i = s + 1;
    while i < n {
        if indents[i as usize] != LINE_INDENT_BLANK {
            post_indent = indents[i as usize] as isize;
            break;
        }
        post_blank += 1;
        if post_blank == COMPACT_MAX_BLANKS {
            post_indent = 0;
            break;
        }
        i += 1;
    }

    if pre_indent == -1 && pre_blank == 0 {
        score.penalty += INDENT_START_OF_FILE;
    }
    if end_of_file {
        score.penalty += INDENT_END_OF_FILE;
    }

    // The blank lines after the split, counting the line itself.
    let mut post: isize = 0;
    if indent == -1 {
        post = 1 + post_blank;
    }
    let total = pre_blank + post;
    score.penalty += INDENT_BLANKS * total + INDENT_BLANKS_AFTER * post;

    let mut ind = indent;
    if indent == -1 {
        ind = post_indent;
    }
    score.effective_indent += ind;

    let blanks = total != 0;
    if ind == -1 || pre_indent == -1 || ind == pre_indent {
        // Nothing to say.
    } else if ind > pre_indent {
        score.penalty += if blanks {
            INDENT_DEEPER_BLANKS
        } else {
            INDENT_DEEPER
        };
    } else if post_indent != -1 && post_indent > ind {
        score.penalty += if blanks {
            INDENT_BLOCK_START_BLANKS
        } else {
            INDENT_BLOCK_START
        };
    } else {
        score.penalty += if blanks {
            INDENT_BLOCK_END_BLANKS
        } else {
            INDENT_BLOCK_END
        };
    }
    return;
}
