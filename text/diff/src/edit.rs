//! Edits and hunks: read-only views over a [`Changes`] result.

use crate::diff::{_bit_run, _inserted_offset, is_deleted, is_inserted, Changes};

/// Default number of equal tokens shown around a change in a hunk.
pub const DEFAULT_CONTEXT_LEN: isize = 3;

/// What happened to a run of tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// Tokens are equal on both sides.
    Equal,
    /// Tokens are deleted from `a`.
    Delete,
    /// Tokens are inserted into `b`.
    Insert,
}

/// A run of tokens with the same `Op`: the token ranges `a[a_lo:a_hi]` and `b[b_lo:b_hi]`. A `.Delete` has an empty `b` range. An `.Insert` has an empty `a` range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edit {
    /// The operation of this run.
    pub op: Op,
    /// First token index in `a`.
    pub a_lo: isize,
    /// One past the last token index in `a`.
    pub a_hi: isize,
    /// First token index in `b`.
    pub b_lo: isize,
    /// One past the last token index in `b`.
    pub b_hi: isize,
}

/// The token ranges of a group of changes and up to `context_len` equal tokens around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hunk {
    /// First token index in `a`.
    pub a_lo: isize,
    /// One past the last token index in `a`.
    pub a_hi: isize,
    /// First token index in `b`.
    pub b_lo: isize,
    /// One past the last token index in `b`.
    pub b_hi: isize,
}

/// Iterator over the edits of a [`Changes`].
#[derive(Clone, Copy)]
pub struct Edit_Iterator<'a> {
    /// The changes being iterated.
    pub changes: &'a Changes,
    /// The next token on the `a` side.
    pub i: isize,
    /// The next token on the `b` side.
    pub j: isize,
    /// Where iteration stops on the `a` side.
    pub a_hi: isize,
    /// Where iteration stops on the `b` side.
    pub b_hi: isize,
}

/// Iterator over the hunks of a [`Changes`].
#[derive(Clone, Copy)]
pub struct Hunk_Iterator<'a> {
    /// The changes being iterated.
    pub changes: &'a Changes,
    /// Number of equal tokens to show around each change.
    pub context_len: isize,
    /// The next token on the `a` side.
    pub i: isize,
    /// The next token on the `b` side.
    pub j: isize,
}

/// Makes an iterator over every edit in `c`.
pub fn edit_iterator_make(c: &Changes) -> Edit_Iterator<'_> {
    return Edit_Iterator {
        changes: c,
        i: 0,
        j: 0,
        a_hi: c.n,
        b_hi: c.m,
    };
}

/// Makes an iterator over the edits inside `h`, including its context.
pub fn edit_iterator_make_hunk(c: &Changes, h: Hunk) -> Edit_Iterator<'_> {
    return Edit_Iterator {
        changes: c,
        i: h.a_lo,
        j: h.b_lo,
        a_hi: h.a_hi,
        b_hi: h.b_hi,
    };
}

/// Returns an empty edit used when an iterator is exhausted.
fn empty_edit() -> Edit {
    return Edit {
        op: Op::Equal,
        a_lo: 0,
        a_hi: 0,
        b_lo: 0,
        b_hi: 0,
    };
}

/// Iterates over edits in order. Never allocates.
/// Returns `(edit, true)` for each edit, then `(empty, false)` once exhausted.
/// # Panics
/// Panics when the changes do not describe a valid diff.
pub fn edit_iterate(it: &mut Edit_Iterator<'_>) -> (Edit, bool) {
    let c = it.changes;
    let i = it.i;
    let j = it.j;
    let e: Edit;

    if i < it.a_hi && is_deleted(c, i) {
        e = Edit {
            op: Op::Delete,
            a_lo: i,
            a_hi: i + _deleted_run(c, i, it.a_hi),
            b_lo: j,
            b_hi: j,
        };
    } else if j < it.b_hi && is_inserted(c, j) {
        e = Edit {
            op: Op::Insert,
            a_lo: i,
            a_hi: i,
            b_lo: j,
            b_hi: j + _inserted_run(c, j, it.b_hi),
        };
    } else if i < it.a_hi && j < it.b_hi {
        let n = _equal_run(c, i, j, it.a_hi, it.b_hi);
        e = Edit {
            op: Op::Equal,
            a_lo: i,
            a_hi: i + n,
            b_lo: j,
            b_hi: j + n,
        };
    } else if i < it.a_hi || j < it.b_hi {
        panic!("changes do not describe a diff: kept tokens are left over on one side");
    } else {
        return (empty_edit(), false);
    }
    it.i = e.a_hi;
    it.j = e.b_hi;
    return (e, true);
}

/// Counts the edits in `c`.
pub fn edit_count(c: &Changes) -> isize {
    let mut count: isize = 0;
    let mut it = edit_iterator_make(c);
    loop {
        let (_e, ok) = edit_iterate(&mut it);
        if !ok {
            break;
        }
        count += 1;
    }
    return count;
}

/// Fills `buf` with every edit in `c` and returns the filled part. `buf` must hold at least `edit_count(c)` edits.
/// # Panics
/// Panics when `buf` is too small.
pub fn edits_fill<'a>(c: &Changes, buf: &'a mut [Edit]) -> &'a [Edit] {
    let mut n: usize = 0;
    let mut it = edit_iterator_make(c);
    loop {
        let (e, ok) = edit_iterate(&mut it);
        if !ok {
            break;
        }
        assert!(n < buf.len(), "buffer too small for the edits");
        buf[n] = e;
        n += 1;
    }
    return &buf[..n];
}

/// Allocates exactly `edit_count(c)` edits and fills them.
pub fn edits_make(c: &Changes) -> Vec<Edit> {
    let count = edit_count(c) as usize;
    let mut edits: Vec<Edit> = Vec::with_capacity(count);
    let mut it = edit_iterator_make(c);
    loop {
        let (e, ok) = edit_iterate(&mut it);
        if !ok {
            break;
        }
        edits.push(e);
    }
    return edits;
}

/// A negative `context_len` is treated as 0.
pub fn hunk_iterator_make(c: &Changes, context_len: isize) -> Hunk_Iterator<'_> {
    return Hunk_Iterator {
        changes: c,
        context_len: if context_len > 0 { context_len } else { 0 },
        i: 0,
        j: 0,
    };
}

/// Iterates over hunks in order. Hunks whose context would overlap or touch are merged. Never allocates.
/// Returns `(hunk, true)` for each hunk, then `(empty, false)` once exhausted.
/// # Panics
/// Panics when the changes do not describe a valid diff.
pub fn hunk_iterate(it: &mut Hunk_Iterator<'_>) -> (Hunk, bool) {
    let c = it.changes;
    let ctx = it.context_len;

    // Skip to the next change.
    let mut gap = _equal_run(c, it.i, it.j, c.n, c.m);
    let mut i = it.i + gap;
    let mut j = it.j + gap;
    if i == c.n && j == c.m {
        return (Hunk::default(), false);
    }
    let lead = if ctx < gap { ctx } else { gap };
    let mut h = Hunk {
        a_lo: i - lead,
        a_hi: 0,
        b_lo: j - lead,
        b_hi: 0,
    };

    loop {
        // Take the change: its deletions, then its insertions.
        let deleted = _deleted_run(c, i, c.n);
        let inserted = _inserted_run(c, j, c.m);
        if deleted == 0 && inserted == 0 {
            panic!("changes do not describe a diff: kept tokens are left over on one side");
        }
        i += deleted;
        j += inserted;

        gap = _equal_run(c, i, j, c.n, c.m);
        if gap - ctx > ctx || (i + gap == c.n && j + gap == c.m) {
            let trail = if ctx < gap { ctx } else { gap };
            h.a_hi = i + trail;
            h.b_hi = j + trail;
            it.i = i;
            it.j = j;
            return (h, true);
        }

        // Close enough to the next change for their context to touch. They share a hunk.
        i += gap;
        j += gap;
    }
}

/// Returns how many equal pairs there are from `a[i]` and `b[j]`, up to `a_hi` and `b_hi`.
pub(crate) fn _equal_run(c: &Changes, i: isize, j: isize, a_hi: isize, b_hi: isize) -> isize {
    let offset = _inserted_offset(c);
    let a = _bit_run(&c.bits, i, a_hi, false);
    let b = _bit_run(&c.bits, offset + j, offset + b_hi, false);
    return if a < b { a } else { b };
}

/// Returns how many tokens from `a[i]`, up to `a_hi`, are deleted.
pub(crate) fn _deleted_run(c: &Changes, i: isize, a_hi: isize) -> isize {
    return _bit_run(&c.bits, i, a_hi, true);
}

/// Returns how many tokens from `b[j]`, up to `b_hi`, are inserted.
pub(crate) fn _inserted_run(c: &Changes, j: isize, b_hi: isize) -> isize {
    let offset = _inserted_offset(c);
    return _bit_run(&c.bits, offset + j, offset + b_hi, true);
}
