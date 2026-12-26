//! Core diff result types, options, scratch sizing, and the entry points.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::compact::compact;
use crate::histogram::{histogram, histogram_scratch_size};
use crate::intern::{intern_slice, intern_table_len, Intern_Slot};
use crate::myers::{myers, myers_scratch_size};
use crate::prune::{prune, prune_scratch_size};
use crate::ratcliff_obershelp::{ratcliff_obershelp, ratcliff_obershelp_scratch_size};
use crate::scratch::{Scratch, SCRATCH_ALIGN};

/// The algorithm used to compute a diff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    /// Myers O(ND) with a cost cap; close to minimal (default).
    Myers,
    /// Myers with no cost cap; always minimal, but can be slow on very different inputs.
    Minimal,
    /// Anchors on rare tokens; falls back to Myers.
    Histogram,
    /// Longest common block first; not minimal; falls back to Myers at the cost cap.
    Ratcliff_Obershelp,
}

impl Default for Algorithm {
    /// Returns the default algorithm, [`Algorithm::Myers`].
    fn default() -> Algorithm {
        return Algorithm::Myers;
    }
}

/// A single option flag in [`Option_Flags`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Option_Flag {
    /// Pre-pass: set aside the common ends, tokens with no match, and runs of very frequent tokens.
    Prune,
    /// Post-pass: slide each group of changes to where git puts it.
    Compact,
    /// With `.Compact`, for line diffs of text: slide each group by the indentation around it.
    Indent_Heuristic,
}

/// The set of diff option flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Option_Flags(pub u8);

impl Option_Flags {
    /// The empty option set.
    pub const EMPTY: Option_Flags = Option_Flags(0);
    /// Set aside common ends, unmatched tokens, and runs of very frequent tokens.
    pub const Prune: Option_Flags = Option_Flags(1);
    /// Slide each group of changes to where git puts it.
    pub const Compact: Option_Flags = Option_Flags(2);
    /// Use the indentation heuristic with `.Compact` on line diffs.
    pub const Indent_Heuristic: Option_Flags = Option_Flags(4);

    /// Returns whether `flag` is set.
    pub fn contains(self, flag: Option_Flag) -> bool {
        match flag {
            Option_Flag::Prune => return self.0 & 1 != 0,
            Option_Flag::Compact => return self.0 & 2 != 0,
            Option_Flag::Indent_Heuristic => return self.0 & 4 != 0,
        }
    }

    /// Returns the union of two option sets.
    pub fn union(self, other: Option_Flags) -> Option_Flags {
        return Option_Flags(self.0 | other.0);
    }
}

/// Options controlling a diff.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The algorithm used to compute the diff.
    pub algorithm: Algorithm,
    /// Pre- and post-pass flags.
    pub flags: Option_Flags,
    /// Cost cap; 0 means the default heuristic and is ignored by `.Minimal`.
    pub max_cost: isize,
}

/// The result of a diff: one bit per token on each side.
/// A set bit `i` on the `a` side means `a[i]` was deleted. A set bit `j` on the `b` side means `b[j]` was inserted. The `a` side is the first `(n+63)/64` words of `bits`; the `b` side is the rest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// Packed deletion and insertion bits.
    pub bits: Vec<u64>,
    /// Length of the first input in tokens.
    pub n: isize,
    /// Length of the second input in tokens.
    pub m: isize,
}

/// Counts of tokens by what happened to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Number of tokens present on both sides.
    pub equal: isize,
    /// Number of tokens deleted from `a`.
    pub deleted: isize,
    /// Number of tokens inserted into `b`.
    pub inserted: isize,
}

/// Returns the number of words `Changes` needs for inputs of length `n` and `m`.
pub fn changes_size(n: isize, m: isize) -> isize {
    return bit_words(n) + bit_words(m);
}

/// Makes `Changes` from a caller-provided buffer of at least `changes_size(n, m)` words.
/// # Panics
/// Panics when `bits` is shorter than `changes_size(n, m)`.
pub fn changes_from_buffer(n: isize, m: isize, bits: &[u64]) -> Changes {
    let words = changes_size(n, m);
    assert!(
        bits.len() as isize >= words,
        "buffer too small for the changes"
    );
    let mut owned = Vec::with_capacity(words as usize);
    let mut i: isize = 0;
    while i < words {
        owned.push(bits[i as usize]);
        i += 1;
    }
    return Changes { bits: owned, n, m };
}

/// Allocates zeroed `Changes` for inputs of length `n` and `m`.
pub fn changes_make(n: isize, m: isize) -> Changes {
    let words = changes_size(n, m);
    let mut bits = Vec::with_capacity(words as usize);
    let mut i: isize = 0;
    while i < words {
        bits.push(0);
        i += 1;
    }
    return Changes { bits, n, m };
}

/// Frees `c`.
pub fn changes_destroy(_c: Changes) {
    return;
}

/// Returns whether `a[i]` was deleted.
pub fn is_deleted(c: &Changes, i: isize) -> bool {
    return bit_get(&c.bits, i);
}

/// Returns whether `b[j]` was inserted.
pub fn is_inserted(c: &Changes, j: isize) -> bool {
    return bit_get(&c.bits, _inserted_offset(c) + j);
}

/// Returns counts of equal, deleted, and inserted tokens.
pub fn stats(c: &Changes) -> Stats {
    let mut s = Stats::default();
    let a_words = bit_words(c.n) as usize;
    let mut i: usize = 0;
    while i < a_words {
        s.deleted += c.bits[i].count_ones() as isize;
        i += 1;
    }
    while i < c.bits.len() {
        s.inserted += c.bits[i].count_ones() as isize;
        i += 1;
    }
    s.equal = c.n - s.deleted;
    return s;
}

/// Returns `2*equal / (n+m)`, from 0 (nothing in common) to 1 (identical); 1 when both inputs are empty.
pub fn similarity(c: &Changes) -> f64 {
    if c.n + c.m == 0 {
        return 1.0;
    }
    let s = stats(c);
    return 2.0 * (s.equal as f64) / ((c.n + c.m) as f64);
}

/// Returns the scratch bytes `diff_buffer` and `diff_by_buffer` need for inputs of length `n` and `m`.
/// The token IDs last the whole diff. The interning table and the algorithm share the rest, one after the other.
pub fn scratch_size(n: isize, m: isize, opts: Options) -> isize {
    let tokens = n + m;
    let intern = crate::intern::intern_scratch_size(tokens);
    let algorithm = algorithm_scratch_size(n, m, tokens, opts);
    return SCRATCH_ALIGN
        + Scratch::bytes::<i32>(tokens)
        + if intern > algorithm {
            intern
        } else {
            algorithm
        };
}

/// Returns the scratch bytes `diff_interned_buffer` needs for already-interned inputs.
pub fn scratch_size_interned(n: isize, m: isize, id_count: isize, opts: Options) -> isize {
    return SCRATCH_ALIGN + algorithm_scratch_size(n, m, id_count, opts);
}

/// Diffs already-interned inputs: equal tokens share an ID, and every ID is in `[0, id_count)`.
/// # Panics
/// Panics when the inputs are too large, or `changes` or `scratch` is sized for different inputs.
pub fn diff_interned_buffer(
    a: &[i32],
    b: &[i32],
    id_count: isize,
    changes: &mut Changes,
    scratch: &mut [u8],
    opts: Options,
) {
    assert!(
        (a.len() + b.len()) < i32::MAX as usize,
        "too many tokens to diff"
    );
    let mut s = Scratch::new(scratch);
    diff_interned_scratch(a, b, None, id_count, changes, &mut s, opts);
    return;
}

/// Diffs slices of any comparable type.
/// # Panics
/// Panics when the inputs are too large, or `changes` or `scratch` is sized for different inputs.
pub fn diff_buffer<T: Eq + Hash>(
    a: &[T],
    b: &[T],
    changes: &mut Changes,
    scratch: &mut [u8],
    opts: Options,
) {
    let mut unit: () = ();
    diff_by_buffer(
        a,
        b,
        token_equal::<T>,
        token_hash::<T>,
        &mut unit,
        changes,
        scratch,
        opts,
    );
    return;
}

/// Built-in equality callback for [`diff_buffer`].
fn token_equal<T: Eq>(x: &T, y: &T, _user_data: &mut ()) -> bool {
    return x == y;
}

/// Built-in hash callback for [`diff_buffer`].
fn token_hash<T: Hash>(x: &T, _user_data: &mut ()) -> u64 {
    let mut h = DefaultHasher::new();
    x.hash(&mut h);
    return h.finish();
}

/// Diffs slices with caller-provided equality and hash callbacks.
/// `equal` and `hash` must agree: equal tokens must hash the same.
/// # Panics
/// Panics when the inputs are too large, or `changes` or `scratch` is sized for different inputs.
pub fn diff_by_buffer<T, U>(
    a: &[T],
    b: &[T],
    equal: fn(&T, &T, &mut U) -> bool,
    hash: fn(&T, &mut U) -> u64,
    user_data: &mut U,
    changes: &mut Changes,
    scratch: &mut [u8],
    opts: Options,
) {
    let n = a.len() as isize;
    let m = b.len() as isize;
    assert!(
        changes.n == n && changes.m == m,
        "changes sized for different inputs"
    );
    assert!(n + m < i32::MAX as isize, "too many tokens to intern");

    let mut s = Scratch::new(scratch);
    let ids = s.take::<i32>(n + m);
    let table_start = s.pos();
    let table = s.take::<Intern_Slot>(intern_table_len(n + m));
    let id_count = intern_slice(a, b, equal, hash, user_data, ids, table);
    s.set_pos(table_start);

    let split = n as usize;
    let (ids_a, ids_b) = ids.split_at_mut(split);
    diff_interned_scratch(ids_a, ids_b, None, id_count, changes, &mut s, opts);
    return;
}

/// Diffs slices of a comparable type, allocating the result.
pub fn diff<T: Eq + Hash>(a: &[T], b: &[T], opts: Options) -> Changes {
    let n = a.len() as isize;
    let m = b.len() as isize;
    let mut changes = changes_make(n, m);
    let scratch_len = scratch_size(n, m, opts);
    let mut scratch = vec![0u8; scratch_len as usize];
    diff_buffer(a, b, &mut changes, &mut scratch, opts);
    return changes;
}

/// Diffs slices with custom equality and hash, allocating the result.
pub fn diff_by<T, U>(
    a: &[T],
    b: &[T],
    equal: fn(&T, &T, &mut U) -> bool,
    hash: fn(&T, &mut U) -> u64,
    user_data: &mut U,
    opts: Options,
) -> Changes {
    let n = a.len() as isize;
    let m = b.len() as isize;
    let mut changes = changes_make(n, m);
    let scratch_len = scratch_size(n, m, opts);
    let mut scratch = vec![0u8; scratch_len as usize];
    diff_by_buffer(
        a,
        b,
        equal,
        hash,
        user_data,
        &mut changes,
        &mut scratch,
        opts,
    );
    return changes;
}

/// Diffs already-interned token IDs, allocating the result.
pub fn diff_interned(a: &[i32], b: &[i32], id_count: isize, opts: Options) -> Changes {
    let n = a.len() as isize;
    let m = b.len() as isize;
    let mut changes = changes_make(n, m);
    let scratch_len = scratch_size_interned(n, m, id_count, opts);
    let mut scratch = vec![0u8; scratch_len as usize];
    diff_interned_buffer(a, b, id_count, &mut changes, &mut scratch, opts);
    return changes;
}

/// Scratch for diffing interned tokens: the `.Prune` pre-pass, if asked for, and the algorithm. `.Compact` runs once they are done. Its scratch for `.Histogram` reuses theirs.
pub(crate) fn algorithm_scratch_size(n: isize, m: isize, id_count: isize, opts: Options) -> isize {
    let mut size = unpruned_scratch_size(n, m, id_count, opts);
    if opts.flags.contains(Option_Flag::Prune) {
        size = prune_scratch_size(n, m, id_count, opts);
    }
    if opts.flags.contains(Option_Flag::Compact) && opts.algorithm == Algorithm::Histogram {
        let rediff = crate::compact::rediff_scratch_size(n, m, id_count);
        if rediff > size {
            size = rediff;
        }
    }
    return size;
}

/// Scratch for the algorithm alone.
pub(crate) fn unpruned_scratch_size(n: isize, m: isize, id_count: isize, opts: Options) -> isize {
    match opts.algorithm {
        Algorithm::Myers | Algorithm::Minimal => return myers_scratch_size(n, m),
        Algorithm::Histogram => return histogram_scratch_size(n, m, id_count),
        Algorithm::Ratcliff_Obershelp => return ratcliff_obershelp_scratch_size(n, m, id_count),
    }
}

/// `indents` holds the indent of each line of `a` then `b`, for `.Indent_Heuristic`; only text has them.
pub(crate) fn diff_interned_scratch<'a>(
    a: &[i32],
    b: &[i32],
    indents: Option<&[u8]>,
    id_count: isize,
    changes: &mut Changes,
    s: &mut Scratch<'a>,
    opts: Options,
) {
    assert_eq!(
        changes.n,
        a.len() as isize,
        "changes sized for different inputs"
    );
    assert_eq!(
        changes.m,
        b.len() as isize,
        "changes sized for different inputs"
    );
    assert!(
        changes.bits.len() as isize >= changes_size(changes.n, changes.m),
        "buffer too small for the changes"
    );
    assert!(id_count >= 0, "negative id_count");

    if opts.flags.contains(Option_Flag::Indent_Heuristic) {
        assert!(
            opts.flags.contains(Option_Flag::Compact),
            ".Indent_Heuristic only applies with .Compact"
        );
        assert!(
            indents.is_some(),
            ".Indent_Heuristic needs a line diff of text"
        );
    }

    let mut i: usize = 0;
    while i < changes.bits.len() {
        changes.bits[i] = 0;
        i += 1;
    }

    let start = s.pos();
    if opts.flags.contains(Option_Flag::Prune) {
        prune(a, b, id_count, changes, s, opts);
    } else {
        run_algorithm(a, b, id_count, changes, s, opts);
    }

    // The scratch of what ran before is free again.
    if opts.flags.contains(Option_Flag::Compact) {
        s.set_pos(start);
        compact(a, b, indents, id_count, changes, s, opts);
    }
    return;
}

/// Runs the chosen algorithm into `changes`. `changes` must already be zeroed.
pub(crate) fn run_algorithm(
    a: &[i32],
    b: &[i32],
    id_count: isize,
    changes: &mut Changes,
    s: &mut Scratch<'_>,
    opts: Options,
) {
    match opts.algorithm {
        Algorithm::Myers | Algorithm::Minimal => {
            myers(
                a,
                b,
                changes,
                s,
                opts.algorithm == Algorithm::Minimal,
                opts.max_cost,
            );
            return;
        }
        Algorithm::Histogram => {
            histogram(a, b, id_count, changes, s, opts.max_cost);
            return;
        }
        Algorithm::Ratcliff_Obershelp => {
            ratcliff_obershelp(a, b, id_count, changes, s, opts.max_cost);
            return;
        }
    }
}

/// Number of 64-bit words needed for `n` bits.
pub(crate) fn bit_words(n: isize) -> isize {
    return (n + 63) >> 6;
}

/// Where the bits of `b` start in `c.bits`: after those of `a`, rounded up to a whole word.
pub(crate) fn _inserted_offset(c: &Changes) -> isize {
    return bit_words(c.n) * 64;
}

/// Reads bit `i` from `bits`.
pub(crate) fn bit_get(bits: &[u64], i: isize) -> bool {
    return bits[(i >> 6) as usize] & (1u64 << ((i & 63) as u32)) != 0;
}

/// Marks `a[lo:hi]` as deleted.
pub(crate) fn _mark_deleted(c: &mut Changes, lo: isize, hi: isize) {
    _set_bit_range(&mut c.bits, lo, hi);
    return;
}

/// Marks `b[lo:hi]` as inserted.
pub(crate) fn _mark_inserted(c: &mut Changes, lo: isize, hi: isize) {
    let offset = _inserted_offset(c);
    _set_bit_range(&mut c.bits, offset + lo, offset + hi);
    return;
}

/// Sets bits `[lo, hi)` in `bits`.
pub(crate) fn _set_bit_range(bits: &mut [u64], lo: isize, hi: isize) {
    let mut i = lo;
    while i < hi {
        let mask = 1u64 << ((i & 63) as u32);
        bits[(i >> 6) as usize] |= mask;
        i += 1;
    }
    return;
}

/// Returns how many bits from `lo` up to `hi` are all set, or all clear when `set` is false.
pub(crate) fn _bit_run(bits: &[u64], lo: isize, hi: isize, set: bool) -> isize {
    let mut i = lo;
    while i < hi {
        let mut w = bits[(i >> 6) as usize];
        if !set {
            w = !w;
        }

        let shift = (i & 63) as u32;
        let left = 64 - shift as isize;

        // A 1 for each bit that differs including the bits shifted in at the top.
        let miss = !(w >> shift);

        let mut run: isize = 64;
        if miss != 0 {
            run = miss.trailing_zeros() as isize;
        }

        if run < left {
            let end = i + run;
            return (if end < hi { end } else { hi }) - lo;
        }
        i += left;
    }
    return hi - lo;
}
