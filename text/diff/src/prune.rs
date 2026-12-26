//! The `.Prune` pre-pass.
//! It sets aside the common prefix and suffix, the tokens with no match on the other side, and some of the frequent tokens among those. The algorithm then diffs only the tokens kept, and its result is mapped back.
//! A token is frequent when its ID occurs on the other side about `sqrt(n)` times or more, for this side's length `n`. No token is frequent with `.Minimal`. A frequent token is set aside only from inside a run of tokens that are not kept, with tokens that have no match on both sides of it, and only when few of that run are frequent.

use crate::diff::{
    _bit_run, _inserted_offset, _mark_deleted, _mark_inserted, _set_bit_range, changes_from_buffer,
    changes_size, run_algorithm, unpruned_scratch_size, Algorithm, Changes, Options,
};
use crate::myers::rough_sqrt;
use crate::scratch::Scratch;

/// The limit for a frequent token is never higher than this.
const PRUNE_MAX_MATCHES: isize = 1024;

/// How far to look back and ahead from a frequent token.
const PRUNE_WINDOW: isize = 100;

/// A frequent token is set aside when fewer than one in this many of the run around it are frequent.
const PRUNE_RUN_FACTOR: isize = 4;

/// What the other side says about a token of a middle.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Prune_Class {
    /// No match: set aside.
    Discard = 0,
    /// A few matches: kept.
    Keep = 1,
    /// Many matches: decided by the tokens around it.
    Frequent = 2,
}

/// The kept tokens and their `Changes` come first. The counts and classes come next. The algorithm reuses their space once they are done.
pub(crate) fn prune_scratch_size(n: isize, m: isize, id_count: isize, opts: Options) -> isize {
    let kept = Scratch::bytes::<i32>(n) + Scratch::bytes::<i32>(m);
    let classes = 2 * Scratch::bytes::<i32>(id_count)
        + Scratch::bytes::<Prune_Class>(n)
        + Scratch::bytes::<Prune_Class>(m);
    let algorithm =
        Scratch::bytes::<u64>(changes_size(n, m)) + unpruned_scratch_size(n, m, id_count, opts);
    return kept + std::cmp::max(classes, algorithm);
}

/// Gives each token of `ids` its class, by the occurrences of its ID in the whole of the other side.
fn classify(class: &mut [Prune_Class], ids: &[i32], other_count: &[i32], limit: isize) {
    let mut i: usize = 0;
    while i < ids.len() {
        let count = other_count[ids[i] as usize] as isize;
        if count == 0 {
            class[i] = Prune_Class::Discard;
        } else if count < limit {
            class[i] = Prune_Class::Keep;
        } else {
            class[i] = Prune_Class::Frequent;
        }
        i += 1;
    }
    return;
}

/// Counts the tokens that are not kept, from `class[from]` on by `step`, for `PRUNE_WINDOW` tokens at most. Stops at the first kept token or at the end of the middle.
fn count_run(class: &[Prune_Class], from: isize, step: isize) -> (isize, isize) {
    let mut discards: isize = 0;
    let mut frequent: isize = 1;
    let mut r = from;
    let mut steps: isize = 0;
    while 0 <= r && r < class.len() as isize && steps < PRUNE_WINDOW {
        match class[r as usize] {
            Prune_Class::Keep => return (discards, frequent),
            Prune_Class::Discard => discards += 1,
            Prune_Class::Frequent => frequent += 1,
        }
        r += step;
        steps += 1;
    }
    return (discards, frequent);
}

/// Whether the frequent token at `class[i]` is set aside: discards on both sides, and few frequent tokens.
fn set_aside(class: &[Prune_Class], i: isize) -> bool {
    let (back_discards, back_frequent) = count_run(class, i - 1, -1);
    if back_discards == 0 {
        return false;
    }
    let (ahead_discards, ahead_frequent) = count_run(class, i + 1, 1);
    if ahead_discards == 0 {
        return false;
    }

    let frequent = back_frequent + ahead_frequent;
    let discards = back_discards + ahead_discards;
    return frequent * PRUNE_RUN_FACTOR < frequent + discards;
}

/// Copies the kept tokens of a middle to `kept`, and sets the bits of the others from `offset` in `bits`. Each frequent token is decided from the classes alone.
fn keep(
    kept: &mut [i32],
    ids: &[i32],
    class: &[Prune_Class],
    bits: &mut [u64],
    offset: isize,
) -> isize {
    let mut count: isize = 0;
    let mut i: usize = 0;
    while i < ids.len() {
        let c = class[i];
        if c == Prune_Class::Keep || (c == Prune_Class::Frequent && !set_aside(class, i as isize)) {
            kept[count as usize] = ids[i];
            count += 1;
        } else {
            _set_bit_range(bits, offset + i as isize, offset + i as isize + 1);
        }
        i += 1;
    }
    return count;
}

/// Copies the shorter diff's bits, from `kept[kept_lo]` on, to the kept tokens of `bits[lo:hi]`: those still clear.
fn map_back(bits: &mut [u64], lo: isize, hi: isize, kept: &[u64], kept_lo: isize) {
    let mut i = lo;
    let mut k = kept_lo;
    while i < hi {
        i += _bit_run(bits, i, hi, true);

        let run = _bit_run(bits, i, hi, false);
        let mut t: isize = 0;
        while t < run {
            t += _bit_run(kept, k + t, k + run, false);

            let changed = _bit_run(kept, k + t, k + run, true);
            _set_bit_range(bits, i + t, i + t + changed);

            t += changed;
        }

        i += run;
        k += run;
    }
    return;
}

/// Diffs `a` against `b` into zeroed `changes`, with the tokens that cannot usefully match set aside.
pub(crate) fn prune(
    a: &[i32],
    b: &[i32],
    id_count: isize,
    changes: &mut Changes,
    s: &mut Scratch<'_>,
    opts: Options,
) {
    let n = a.len() as isize;
    let m = b.len() as isize;

    // The common ends are equal: nothing to mark.
    let mut prefix: isize = 0;
    while prefix < n && prefix < m && a[prefix as usize] == b[prefix as usize] {
        prefix += 1;
    }
    let mut suffix: isize = 0;
    while suffix < n - prefix
        && suffix < m - prefix
        && a[(n - 1 - suffix) as usize] == b[(m - 1 - suffix) as usize]
    {
        suffix += 1;
    }
    let a_mid = &a[prefix as usize..(n - suffix) as usize];
    let b_mid = &b[prefix as usize..(m - suffix) as usize];

    // With one middle empty, every token of the other is a change whatever it is classed as.
    if a_mid.is_empty() {
        _mark_inserted(changes, prefix, m - suffix);
        return;
    }
    if b_mid.is_empty() {
        _mark_deleted(changes, prefix, n - suffix);
        return;
    }

    let start = s.pos();
    let kept_a = s.take::<i32>(a_mid.len() as isize);
    let kept_b = s.take::<i32>(b_mid.len() as isize);

    // The counts and classes are done once the kept tokens are known.
    let counted = s.pos();
    let a_count = s.take::<i32>(id_count);
    let b_count = s.take::<i32>(id_count);
    let mut i: usize = 0;
    while i < a_count.len() {
        a_count[i] = 0;
        b_count[i] = 0;
        i += 1;
    }
    for id in a {
        a_count[*id as usize] += 1;
    }
    for id in b {
        b_count[*id as usize] += 1;
    }

    // Each side's limit comes from its own whole length.
    let mut a_limit = isize::MAX;
    let mut b_limit = isize::MAX;
    if opts.algorithm != Algorithm::Minimal {
        a_limit = std::cmp::min(rough_sqrt(n), PRUNE_MAX_MATCHES);
        b_limit = std::cmp::min(rough_sqrt(m), PRUNE_MAX_MATCHES);
    }

    let a_class = s.take::<Prune_Class>(a_mid.len() as isize);
    let b_class = s.take::<Prune_Class>(b_mid.len() as isize);
    classify(a_class, a_mid, b_count, a_limit);
    classify(b_class, b_mid, a_count, b_limit);

    let a_offset = prefix;
    let b_offset = _inserted_offset(changes) + prefix;
    let kept_n = keep(kept_a, a_mid, a_class, &mut changes.bits, a_offset);
    let kept_m = keep(kept_b, b_mid, b_class, &mut changes.bits, b_offset);
    s.set_pos(counted);

    // Diff what is kept, then map it back.
    let words = s.take::<u64>(changes_size(kept_n, kept_m));
    let mut kept = changes_from_buffer(kept_n, kept_m, words);
    run_algorithm(
        &kept_a[..kept_n as usize],
        &kept_b[..kept_m as usize],
        id_count,
        &mut kept,
        s,
        opts,
    );

    map_back(
        &mut changes.bits,
        a_offset,
        a_offset + a_mid.len() as isize,
        &kept.bits,
        0,
    );
    map_back(
        &mut changes.bits,
        b_offset,
        b_offset + b_mid.len() as isize,
        &kept.bits,
        _inserted_offset(&kept),
    );
    s.set_pos(start);
    return;
}
