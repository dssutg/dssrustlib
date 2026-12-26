//!

use std::collections::HashMap;
use std::io::Write;

use crate::*;

// ---------------------------------------------------------------------------

struct Rng {
    state: u64,
}

fn rng_new(seed: u64) -> Rng {
    let mut s = seed;
    if s == 0 {
        s = 0x9e3779b97f4a7c15;
    }
    return Rng { state: s };
}

fn rng_next(r: &mut Rng) -> u64 {
    // xorshift64*
    let mut x = r.state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    r.state = x;
    return x.wrapping_mul(0x2545f4914f6cdd1d);
}

fn rng_int_max(r: &mut Rng, max: isize) -> isize {
    if max <= 0 {
        return 0;
    }
    let v = rng_next(r) % (max as u64);
    return v as isize;
}

fn rng_shuffle_i32(r: &mut Rng, a: &mut [i32]) {
    if a.len() <= 1 {
        return;
    }
    let mut i = a.len() as isize - 1;
    while i > 0 {
        let j = rng_int_max(r, i + 1);
        a.swap(i as usize, j as usize);
        i -= 1;
    }
    return;
}

// --------------------------------------------------------------------------- Shared harness ---------------------------------------------------------------------------

fn slice_contains_i32(a: &[i32], x: i32) -> bool {
    let mut i: usize = 0;
    while i < a.len() {
        if a[i] == x {
            return true;
        }
        i += 1;
    }
    return false;
}

fn slice_count_i32(a: &[i32], x: i32) -> isize {
    let mut count: isize = 0;
    let mut i: usize = 0;
    while i < a.len() {
        if a[i] == x {
            count += 1;
        }
        i += 1;
    }
    return count;
}

fn split_lines<'a>(s: &'a [u8]) -> Vec<&'a [u8]> {
    let mut lines: Vec<&'a [u8]> = Vec::new();
    let mut start: usize = 0;
    let mut i: usize = 0;
    while i < s.len() {
        if s[i] == b'\n' {
            lines.push(&s[start..i + 1]);
            start = i + 1;
        }
        i += 1;
    }
    if start < s.len() {
        lines.push(&s[start..]);
    }
    return lines;
}

fn lcs_length_rows(a: &[i32], b: &[i32], rows: &mut [isize]) -> isize {
    let w = b.len() + 1;
    let mut j: usize = 0;
    while j < w {
        rows[j] = 0;
        rows[w + j] = 0;
        j += 1;
    }
    let mut i: usize = 0;
    while i < a.len() {
        let mut j: usize = 0;
        while j < b.len() {
            if a[i] == b[j] {
                rows[w + j + 1] = rows[j] + 1;
            } else {
                let mut v = rows[j + 1];
                if rows[w + j] > v {
                    v = rows[w + j];
                }
                rows[w + j + 1] = v;
            }
            j += 1;
        }
        // Swap the two rows in place by rotating pointers via a temporary buffer is unnecessary here: copy row 2 back to row 1 and reuse row 2.
        j = 0;
        while j < w {
            rows[j] = rows[w + j];
            j += 1;
        }
        i += 1;
    }
    return rows[b.len()];
}

fn lcs_length(a: &[i32], b: &[i32]) -> isize {
    let mut rows: Vec<isize> = vec![0; 2 * (b.len() + 1)];
    return lcs_length_rows(a, b, &mut rows);
}

fn minimal_cost(a: &[i32], b: &[i32]) -> isize {
    return a.len() as isize + b.len() as isize - 2 * lcs_length(a, b);
}

fn cost(c: &Changes) -> isize {
    let s = stats(c);
    return s.deleted + s.inserted;
}

fn check_valid(a: &[i32], b: &[i32], c: &Changes) {
    assert!(
        c.n == a.len() as isize && c.m == b.len() as isize,
        "changes sized for different inputs"
    );
    assert_eq!(
        c.bits.len() as isize,
        changes_size(c.n, c.m),
        "changes have the wrong number of words"
    );

    let mut i: isize = 0;
    let mut j: isize = 0;
    loop {
        while i < a.len() as isize && is_deleted(c, i) {
            i += 1;
        }
        while j < b.len() as isize && is_inserted(c, j) {
            j += 1;
        }
        if i == a.len() as isize || j == b.len() as isize {
            break;
        }
        assert!(
            a[i as usize] == b[j as usize],
            "kept a[{}] = {} does not match kept b[{}] = {}",
            i,
            a[i as usize],
            j,
            b[j as usize]
        );
        i += 1;
        j += 1;
    }
    assert!(
        i == a.len() as isize && j == b.len() as isize,
        "kept tokens left over: a[{}:], b[{}:]",
        i,
        j
    );

    let a_words = (c.n + 63) / 64;
    let b_words = (c.m + 63) / 64;
    let mut k = c.n;
    while k < a_words * 64 {
        assert!(
            c.bits[(k >> 6) as usize] & (1u64 << ((k & 63) as u32)) == 0,
            "padding bit {} set on the a side",
            k
        );
        k += 1;
    }
    k = c.m;
    while k < b_words * 64 {
        let bit = a_words * 64 + k;
        assert!(
            c.bits[(bit >> 6) as usize] & (1u64 << ((bit & 63) as u32)) == 0,
            "padding bit {} set on the b side",
            k
        );
        k += 1;
    }
    return;
}

fn id_count_of(a: &[i32], b: &[i32]) -> isize {
    let mut count: isize = 0;
    let mut i: usize = 0;
    while i < a.len() {
        let v = a[i] as isize + 1;
        if v > count {
            count = v;
        }
        i += 1;
    }
    let mut i: usize = 0;
    while i < b.len() {
        let v = b[i] as isize + 1;
        if v > count {
            count = v;
        }
        i += 1;
    }
    return count;
}

fn opts_alg(algorithm: Algorithm) -> Options {
    return Options {
        algorithm,
        flags: Option_Flags::EMPTY,
        max_cost: 0,
    };
}

fn opts_flags(algorithm: Algorithm, flags: Option_Flags) -> Options {
    return Options {
        algorithm,
        flags,
        max_cost: 0,
    };
}

fn opts_full(algorithm: Algorithm, flags: Option_Flags, max_cost: isize) -> Options {
    return Options {
        algorithm,
        flags,
        max_cost,
    };
}

fn diff_exact(a: &[i32], b: &[i32], opts: Options) -> Changes {
    let id_count = id_count_of(a, b);
    let mut c = changes_make(a.len() as isize, b.len() as isize);
    let mut scratch = vec![
        0u8;
        scratch_size_interned(a.len() as isize, b.len() as isize, id_count, opts)
            as usize
    ];
    diff_interned_buffer(a, b, id_count, &mut c, &mut scratch, opts);
    return c;
}

fn pair_options() -> Vec<Options> {
    let mut v: Vec<Options> = Vec::new();
    v.push(opts_alg(Algorithm::Minimal));
    v.push(opts_full(Algorithm::Minimal, Option_Flags::EMPTY, 1));
    v.push(opts_alg(Algorithm::Myers));
    v.push(opts_full(Algorithm::Myers, Option_Flags::EMPTY, 1));
    v.push(opts_full(Algorithm::Myers, Option_Flags::EMPTY, 3));
    v.push(opts_alg(Algorithm::Histogram));
    v.push(opts_full(Algorithm::Histogram, Option_Flags::EMPTY, 1));
    v.push(opts_alg(Algorithm::Ratcliff_Obershelp));
    v.push(opts_full(
        Algorithm::Ratcliff_Obershelp,
        Option_Flags::EMPTY,
        1,
    ));
    v.push(opts_flags(Algorithm::Myers, Option_Flags::Prune));
    v.push(opts_flags(Algorithm::Minimal, Option_Flags::Prune));
    v.push(opts_flags(Algorithm::Histogram, Option_Flags::Prune));
    v.push(opts_flags(
        Algorithm::Ratcliff_Obershelp,
        Option_Flags::Prune,
    ));
    v.push(opts_flags(Algorithm::Myers, Option_Flags::Compact));
    v.push(opts_flags(Algorithm::Minimal, Option_Flags::Compact));
    v.push(opts_flags(Algorithm::Histogram, Option_Flags::Compact));
    v.push(opts_flags(
        Algorithm::Myers,
        Option_Flags::Prune.union(Option_Flags::Compact),
    ));
    v.push(opts_full(Algorithm::Histogram, Option_Flags::Compact, 1));
    v.push(opts_flags(
        Algorithm::Histogram,
        Option_Flags::Prune.union(Option_Flags::Compact),
    ));
    v.push(opts_flags(
        Algorithm::Ratcliff_Obershelp,
        Option_Flags::Compact,
    ));
    v.push(opts_flags(
        Algorithm::Ratcliff_Obershelp,
        Option_Flags::Prune.union(Option_Flags::Compact),
    ));
    return v;
}

fn must_be_minimal(opts: Options, expected: isize) -> bool {
    match opts.algorithm {
        Algorithm::Minimal => return true,
        Algorithm::Myers => {
            return opts.max_cost == 0
                && !opts.flags.contains(Option_Flag::Prune)
                && expected <= 2 * 256;
        }
        Algorithm::Histogram | Algorithm::Ratcliff_Obershelp => return false,
    }
}

fn check_cost(a: &[i32], b: &[i32], c: &Changes, opts: Options, expected: isize) {
    if must_be_minimal(opts, expected) {
        assert_eq!(
            cost(c),
            expected,
            "{:?}: cost {}, expected {} (a = {:?}, b = {:?})",
            opts,
            cost(c),
            expected,
            a,
            b
        );
    } else {
        assert!(
            cost(c) >= expected,
            "{:?}: cost {} below minimal {} (a = {:?}, b = {:?})",
            opts,
            cost(c),
            expected,
            a,
            b
        );
    }
    return;
}

fn check_pair(a: &[i32], b: &[i32]) {
    let expected = minimal_cost(a, b);
    let options = pair_options();
    let mut i: usize = 0;
    while i < options.len() {
        let opts = options[i];
        let c = diff_exact(a, b, opts);
        check_valid(a, b, &c);
        check_cost(a, b, &c, opts, expected);
        i += 1;
    }
    return;
}

fn decode_sequence(mut code: isize, base: isize, out: &mut [i32]) {
    let mut i: usize = 0;
    while i < out.len() {
        out[i] = (code % base) as i32;
        code /= base;
        i += 1;
    }
    return;
}

fn count_of(alphabet: isize, length: isize) -> isize {
    let mut n: isize = 1;
    let mut i: isize = 0;
    while i < length {
        n *= alphabet;
        i += 1;
    }
    return n;
}

fn check_exhaustive(alphabet: isize, max_len: isize, opts: Options) {
    let mut a_buf = vec![0i32; max_len as usize];
    let mut b_buf = vec![0i32; max_len as usize];
    let mut rows: Vec<isize> = vec![0; 2 * (max_len as usize + 1)];
    let scratch_len = scratch_size_interned(max_len, max_len, alphabet, opts);
    let mut scratch = vec![0u8; scratch_len as usize];

    let mut len_a: isize = 0;
    while len_a <= max_len {
        let mut code_a: isize = 0;
        let count_a = count_of(alphabet, len_a);
        while code_a < count_a {
            decode_sequence(code_a, alphabet, &mut a_buf[..len_a as usize]);
            let mut len_b: isize = 0;
            while len_b <= max_len {
                let mut code_b: isize = 0;
                let count_b = count_of(alphabet, len_b);
                while code_b < count_b {
                    decode_sequence(code_b, alphabet, &mut b_buf[..len_b as usize]);
                    let a = &a_buf[..len_a as usize];
                    let b = &b_buf[..len_b as usize];
                    let mut c = changes_make(len_a, len_b);
                    diff_interned_buffer(a, b, alphabet, &mut c, &mut scratch, opts);
                    check_valid(a, b, &c);
                    let expected = (len_a + len_b) - 2 * lcs_length_rows(a, b, &mut rows);
                    check_cost(a, b, &c, opts, expected);
                    code_b += 1;
                }
                len_b += 1;
            }
            code_a += 1;
        }
        len_a += 1;
    }
    return;
}

fn random_sequence(rng: &mut Rng, length: isize, alphabet: isize) -> Vec<i32> {
    let mut s = vec![0i32; length as usize];
    let mut i: usize = 0;
    while i < s.len() {
        s[i] = rng_int_max(rng, alphabet) as i32;
        i += 1;
    }
    return s;
}

fn mutate(rng: &mut Rng, base: &[i32], edits: isize, alphabet: isize) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::with_capacity(base.len() + edits as usize);
    out.extend_from_slice(base);
    let mut e: isize = 0;
    while e < edits {
        let op = rng_int_max(rng, 3);
        if op == 0 {
            let pos = rng_int_max(rng, out.len() as isize + 1) as usize;
            let val = rng_int_max(rng, alphabet) as i32;
            out.insert(pos, val);
        } else if op == 1 {
            if !out.is_empty() {
                let pos = rng_int_max(rng, out.len() as isize) as usize;
                out.remove(pos);
            }
        } else if op == 2 {
            if !out.is_empty() {
                let pos = rng_int_max(rng, out.len() as isize) as usize;
                out[pos] = rng_int_max(rng, alphabet) as i32;
            }
        }
        e += 1;
    }
    return out;
}

#[test]
fn test_empty_and_identical() {
    let x = [1i32, 2, 3, 4];
    let y = [5i32, 6, 7];
    check_pair(&[], &[]);
    check_pair(&[], &x);
    check_pair(&x, &[]);
    check_pair(&x, &x);
    check_pair(&x, &y);

    let c = diff_exact(&x, &x, Options::default());
    assert_eq!(
        stats(&c),
        Stats {
            equal: 4,
            deleted: 0,
            inserted: 0
        }
    );
    let c_disjoint = diff_exact(&x, &y, Options::default());
    assert_eq!(
        stats(&c_disjoint),
        Stats {
            equal: 0,
            deleted: 4,
            inserted: 3
        }
    );
    return;
}

#[test]
fn test_myers_paper_example() {
    let a = [0i32, 1, 2, 0, 1, 1, 0];
    let b = [2i32, 1, 0, 1, 0, 2];
    check_pair(&a, &b);
    check_pair(&b, &a);
    let c = diff_exact(&a, &b, opts_alg(Algorithm::Minimal));
    assert_eq!(cost(&c), 5);
    return;
}

#[test]
fn test_minimal_exhaustive_binary() {
    check_exhaustive(2, 8, opts_alg(Algorithm::Minimal));
    return;
}

#[test]
fn test_minimal_exhaustive_ternary() {
    check_exhaustive(3, 5, opts_alg(Algorithm::Minimal));
    return;
}

#[test]
fn test_myers_exhaustive_binary() {
    check_exhaustive(2, 7, opts_alg(Algorithm::Myers));
    return;
}

#[test]
fn test_cost_cap_exhaustive() {
    check_exhaustive(2, 7, opts_full(Algorithm::Myers, Option_Flags::EMPTY, 1));
    check_exhaustive(3, 4, opts_full(Algorithm::Myers, Option_Flags::EMPTY, 2));
    return;
}

#[test]
fn test_cost_cap_heuristics() {
    let mut rng = rng_new(0x51a7e5eed);
    let edits_list = [800isize, 1600];
    let mut ei: usize = 0;
    while ei < edits_list.len() {
        let edits = edits_list[ei];
        let a = random_sequence(&mut rng, 40_000, 100_000);
        let b = mutate(&mut rng, &a, edits, 100_000);

        let minimal = diff_exact(&a, &b, opts_alg(Algorithm::Minimal));
        check_valid(&a, &b, &minimal);
        let expected = cost(&minimal);

        let options = [
            opts_alg(Algorithm::Myers),
            opts_full(Algorithm::Myers, Option_Flags::EMPTY, 64),
        ];
        let mut oi: usize = 0;
        while oi < options.len() {
            let opts = options[oi];
            let c = diff_exact(&a, &b, opts);
            check_valid(&a, &b, &c);
            check_cost(&a, &b, &c, opts, expected);
            oi += 1;
        }
        ei += 1;
    }
    return;
}

#[test]
fn test_cost_cap_disjoint() {
    let mut a = vec![0i32; 20_000];
    let mut b = vec![1i32; 20_000];
    let mut i: usize = 0;
    while i < a.len() {
        a[i] = 0;
        b[i] = 1;
        i += 1;
    }
    let c = diff_exact(&a, &b, opts_alg(Algorithm::Myers));
    check_valid(&a, &b, &c);
    assert_eq!(cost(&c), 40_000);
    return;
}

#[test]
fn test_random() {
    let mut rng = rng_new(0xd1ff5eed);
    let mut t: isize = 0;
    while t < 300 {
        let alphabet = 2 + rng_int_max(&mut rng, 7);
        let len_a = rng_int_max(&mut rng, 121);
        let a = random_sequence(&mut rng, len_a, alphabet);
        let len_b = rng_int_max(&mut rng, 121);
        let b = random_sequence(&mut rng, len_b, alphabet);
        check_pair(&a, &b);
        t += 1;
    }
    return;
}

#[test]
fn test_random_mutations() {
    let mut rng = rng_new(0xd1ff5eed2);
    let mut t: isize = 0;
    while t < 300 {
        let alphabet = 1 + rng_int_max(&mut rng, 20);
        let edits = rng_int_max(&mut rng, 30);
        let len_a = rng_int_max(&mut rng, 201);
        let a = random_sequence(&mut rng, len_a, alphabet);
        let b = mutate(&mut rng, &a, edits, alphabet);
        check_pair(&a, &b);
        let c = diff_exact(&a, &b, opts_alg(Algorithm::Minimal));
        assert!(
            cost(&c) <= 2 * edits,
            "cost {} above the {} edits made",
            cost(&c),
            2 * edits
        );
        t += 1;
    }
    return;
}

#[test]
fn test_large() {
    let mut rng = rng_new(0x1a2b3c4d);
    {
        let a = random_sequence(&mut rng, 20_000, 50);
        let b = mutate(&mut rng, &a, 50, 50);
        let c = diff_exact(&a, &b, opts_alg(Algorithm::Minimal));
        check_valid(&a, &b, &c);
        assert!(
            cost(&c) <= 100,
            "cost {} above the 100 edits made",
            cost(&c)
        );
    }
    {
        let mut a = vec![0i32; 10_000];
        let mut b = vec![0i32; 10_000];
        let mut i: usize = 0;
        while i < a.len() {
            a[i] = (i & 1) as i32;
            b[i] = ((i + 1) & 1) as i32;
            i += 1;
        }
        let c = diff_exact(&a, &b, opts_alg(Algorithm::Minimal));
        check_valid(&a, &b, &c);
        assert_eq!(cost(&c), 2);
    }
    {
        let mut a = vec![0i32; 2_000];
        let mut b = vec![0i32; 2_000];
        let mut i: usize = 0;
        while i < a.len() {
            a[i] = 0;
            b[i] = 1;
            i += 1;
        }
        let c = diff_exact(&a, &b, opts_alg(Algorithm::Minimal));
        check_valid(&a, &b, &c);
        assert_eq!(cost(&c), 4_000);
    }
    return;
}

#[test]
fn test_scratch_alignment() {
    let mut rng = rng_new(0x5c2a7c40);
    let a = random_sequence(&mut rng, 300, 5);
    let b = mutate(&mut rng, &a, 40, 5);
    let opts = opts_alg(Algorithm::Minimal);
    let size = scratch_size_interned(a.len() as isize, b.len() as isize, 5, opts);
    let mut buf = vec![0u8; size as usize + 16];
    let expected = minimal_cost(&a, &b);
    let mut offset: usize = 0;
    while offset < 16 {
        let mut c = changes_make(a.len() as isize, b.len() as isize);
        diff_interned_buffer(
            &a,
            &b,
            5,
            &mut c,
            &mut buf[offset..offset + size as usize],
            opts,
        );
        check_valid(&a, &b, &c);
        assert_eq!(cost(&c), expected);
        offset += 1;
    }
    return;
}

#[test]
fn test_stats_and_similarity() {
    let mut rng = rng_new(0x57a75);
    let a = random_sequence(&mut rng, 500, 4);
    let b = mutate(&mut rng, &a, 60, 4);
    let c = diff_exact(&a, &b, Options::default());
    let s = stats(&c);
    assert_eq!(s.equal, a.len() as isize - s.deleted);
    assert_eq!(s.equal, b.len() as isize - s.inserted);
    assert!(0.0 <= similarity(&c) && similarity(&c) <= 1.0);
    let empty = diff_exact(&[], &[], Options::default());
    assert_eq!(similarity(&empty), 1.0);
    let same = diff_exact(&a, &a, Options::default());
    assert_eq!(similarity(&same), 1.0);
    let x = [1i32, 1, 1];
    let y = [2i32, 2];
    let disjoint = diff_exact(&x, &y, Options::default());
    assert_eq!(similarity(&disjoint), 0.0);
    return;
}

fn collect_edits(c: &Changes) -> Vec<Edit> {
    let mut edits: Vec<Edit> = Vec::new();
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

fn collect_hunks(c: &Changes, context_len: isize) -> Vec<Hunk> {
    let mut hunks: Vec<Hunk> = Vec::new();
    let mut it = hunk_iterator_make(c, context_len);
    loop {
        let (h, ok) = hunk_iterate(&mut it);
        if !ok {
            break;
        }
        hunks.push(h);
    }
    return hunks;
}

fn check_edits(a: &[i32], b: &[i32], c: &Changes) {
    let edits = collect_edits(c);
    let mut rebuilt: Vec<i32> = Vec::new();
    let mut i: isize = 0;
    let mut j: isize = 0;
    let mut n: usize = 0;
    while n < edits.len() {
        let e = edits[n];
        assert!(
            e.a_lo == i && e.b_lo == j,
            "edit {} {:?} does not start at a[{}], b[{}]",
            n,
            e,
            i,
            j
        );
        assert!(
            e.a_hi > e.a_lo || e.b_hi > e.b_lo,
            "edit {} {:?} is empty",
            n,
            e
        );
        match e.op {
            Op::Equal => {
                assert!(
                    e.a_hi - e.a_lo == e.b_hi - e.b_lo,
                    "edit {} {:?} has sides of different lengths",
                    n,
                    e
                );
                let mut k: isize = 0;
                while k < e.a_hi - e.a_lo {
                    assert!(
                        a[(e.a_lo + k) as usize] == b[(e.b_lo + k) as usize],
                        "edit {} {:?} holds unequal tokens",
                        n,
                        e
                    );
                    k += 1;
                }
                rebuilt.extend_from_slice(&a[e.a_lo as usize..e.a_hi as usize]);
            }
            Op::Delete => {
                assert!(e.b_lo == e.b_hi, "edit {} {:?} deletes from b", n, e);
                let mut k = e.a_lo;
                while k < e.a_hi {
                    assert!(
                        is_deleted(c, k),
                        "edit {} {:?} covers a kept a[{}]",
                        n,
                        e,
                        k
                    );
                    k += 1;
                }
            }
            Op::Insert => {
                assert!(e.a_lo == e.a_hi, "edit {} {:?} inserts into a", n, e);
                let mut k = e.b_lo;
                while k < e.b_hi {
                    assert!(
                        is_inserted(c, k),
                        "edit {} {:?} covers a kept b[{}]",
                        n,
                        e,
                        k
                    );
                    k += 1;
                }
                rebuilt.extend_from_slice(&b[e.b_lo as usize..e.b_hi as usize]);
            }
        }

        if n > 0 {
            let prev = edits[n - 1];
            assert!(
                prev.op != e.op,
                "edits {} and {} are both {:?}",
                n - 1,
                n,
                e.op
            );
            assert!(
                !(prev.op == Op::Insert && e.op == Op::Delete),
                "edit {} is a .Delete after an .Insert",
                n
            );
        }
        i = e.a_hi;
        j = e.b_hi;
        n += 1;
    }
    assert!(
        i == a.len() as isize && j == b.len() as isize,
        "edits end at a[{}], b[{}], not a[{}], b[{}]",
        i,
        j,
        a.len(),
        b.len()
    );
    assert!(
        rebuilt.as_slice() == b,
        "b could not be rebuilt from the edits"
    );
    assert_eq!(edit_count(c), edits.len() as isize);
    let mut buf = vec![
        Edit {
            op: Op::Equal,
            a_lo: 0,
            a_hi: 0,
            b_lo: 0,
            b_hi: 0,
        };
        edits.len()
    ];
    let filled = edits_fill(c, &mut buf);
    assert!(
        filled == edits.as_slice(),
        "edits_fill disagrees with the iterator"
    );
    let made = edits_make(c);
    assert!(
        made.as_slice() == edits.as_slice(),
        "edits_make disagrees with the iterator"
    );
    return;
}

fn reference_hunks(c: &Changes, context_len: isize) -> Vec<Hunk> {
    let edits = collect_edits(c);
    let mut changes_list: Vec<Hunk> = Vec::new();
    let mut idx: usize = 0;
    while idx < edits.len() {
        let e = edits[idx];
        if e.op == Op::Equal {
            idx += 1;
            continue;
        }
        if !changes_list.is_empty() {
            let last = changes_list[changes_list.len() - 1];
            if last.a_hi == e.a_lo && last.b_hi == e.b_lo {
                let l = changes_list.len() - 1;
                changes_list[l].a_hi = e.a_hi;
                changes_list[l].b_hi = e.b_hi;
                idx += 1;
                continue;
            }
        }
        changes_list.push(Hunk {
            a_lo: e.a_lo,
            a_hi: e.a_hi,
            b_lo: e.b_lo,
            b_hi: e.b_hi,
        });
        idx += 1;
    }

    let mut hunks: Vec<Hunk> = Vec::new();
    let mut k: usize = 0;
    while k < changes_list.len() {
        let ch = changes_list[k];
        let gap_before = if k == 0 {
            ch.a_lo
        } else {
            ch.a_lo - changes_list[k - 1].a_hi
        };
        let gap_after = if k == changes_list.len() - 1 {
            c.n - ch.a_hi
        } else {
            changes_list[k + 1].a_lo - ch.a_hi
        };
        if k == 0 || gap_before > 2 * context_len {
            let lead = if context_len < gap_before {
                context_len
            } else {
                gap_before
            };
            hunks.push(Hunk {
                a_lo: ch.a_lo - lead,
                a_hi: 0,
                b_lo: ch.b_lo - lead,
                b_hi: 0,
            });
        }
        let trail = if context_len < gap_after {
            context_len
        } else {
            gap_after
        };
        let h = hunks.len() - 1;
        hunks[h].a_hi = ch.a_hi + trail;
        hunks[h].b_hi = ch.b_hi + trail;
        k += 1;
    }
    return hunks;
}

fn check_hunks(c: &Changes, context_len: isize) {
    let hunks = collect_hunks(c, context_len);
    let expected = reference_hunks(c, context_len);
    assert!(
        hunks == expected,
        "context {}: hunks {:?}, expected {:?}",
        context_len,
        hunks,
        expected
    );

    let mut hi: usize = 0;
    while hi < hunks.len() {
        let h = hunks[hi];
        let mut edits: Vec<Edit> = Vec::new();
        let mut it = edit_iterator_make_hunk(c, h);
        loop {
            let (e, ok) = edit_iterate(&mut it);
            if !ok {
                break;
            }
            edits.push(e);
        }
        assert!(!edits.is_empty(), "hunk {:?} has no edits", h);
        let first = edits[0];
        let last = edits[edits.len() - 1];
        assert!(
            first.a_lo == h.a_lo && first.b_lo == h.b_lo,
            "hunk {:?} starts with {:?}",
            h,
            first
        );
        assert!(
            last.a_hi == h.a_hi && last.b_hi == h.b_hi,
            "hunk {:?} ends with {:?}",
            h,
            last
        );
        if first.op == Op::Equal {
            assert!(
                first.a_hi - first.a_lo <= context_len,
                "hunk {:?} leads with {:?}",
                h,
                first
            );
        }
        if last.op == Op::Equal {
            assert!(
                last.a_hi - last.a_lo <= context_len,
                "hunk {:?} trails with {:?}",
                h,
                last
            );
        }
        assert!(
            edits.len() > 1 || first.op != Op::Equal,
            "hunk {:?} holds no change",
            h
        );
        hi += 1;
    }
    return;
}

const HUNK_CONTEXTS: [isize; 5] = [0, 1, 2, 3, 5];

fn check_views(a: &[i32], b: &[i32], opts: Options) {
    let c = diff_exact(a, b, opts);
    check_valid(a, b, &c);
    check_edits(a, b, &c);
    let mut i: usize = 0;
    while i < HUNK_CONTEXTS.len() {
        check_hunks(&c, HUNK_CONTEXTS[i]);
        i += 1;
    }
    return;
}

fn replaced(n: isize, positions: &[isize]) -> (Vec<i32>, Vec<i32>) {
    let mut a = vec![0i32; n as usize];
    let mut b = vec![0i32; n as usize];
    let mut i: isize = 0;
    while i < n {
        a[i as usize] = i as i32;
        b[i as usize] = i as i32;
        i += 1;
    }
    let mut k: usize = 0;
    while k < positions.len() {
        b[positions[k] as usize] = (n + k as isize) as i32;
        k += 1;
    }
    return (a, b);
}

fn expect_hunks(a: &[i32], b: &[i32], context_len: isize, expected: &[Hunk]) {
    let c = diff_exact(a, b, Options::default());
    let hunks = collect_hunks(&c, context_len);
    assert!(
        hunks.as_slice() == expected,
        "context {}: hunks {:?}, expected {:?}",
        context_len,
        hunks,
        expected
    );
    return;
}

#[test]
fn test_edits_simple() {
    {
        let c = diff_exact(&[], &[], Options::default());
        assert_eq!(edit_count(&c), 0);
    }
    {
        let x = [1i32, 2, 3];
        let c = diff_exact(&x, &x, Options::default());
        let edits = collect_edits(&c);
        assert!(
            edits.as_slice()
                == [Edit {
                    op: Op::Equal,
                    a_lo: 0,
                    a_hi: 3,
                    b_lo: 0,
                    b_hi: 3
                }]
        );
    }
    {
        let c = diff_exact(&[1i32, 2], &[3i32, 4, 5], Options::default());
        let edits = collect_edits(&c);
        assert!(
            edits.as_slice()
                == [
                    Edit {
                        op: Op::Delete,
                        a_lo: 0,
                        a_hi: 2,
                        b_lo: 0,
                        b_hi: 0
                    },
                    Edit {
                        op: Op::Insert,
                        a_lo: 2,
                        a_hi: 2,
                        b_lo: 0,
                        b_hi: 3
                    },
                ]
        );
    }
    {
        let c = diff_exact(&[1i32, 2, 3], &[1i32, 4, 3], Options::default());
        let edits = collect_edits(&c);
        let expected = [
            Edit {
                op: Op::Equal,
                a_lo: 0,
                a_hi: 1,
                b_lo: 0,
                b_hi: 1,
            },
            Edit {
                op: Op::Delete,
                a_lo: 1,
                a_hi: 2,
                b_lo: 1,
                b_hi: 1,
            },
            Edit {
                op: Op::Insert,
                a_lo: 2,
                a_hi: 2,
                b_lo: 1,
                b_hi: 2,
            },
            Edit {
                op: Op::Equal,
                a_lo: 2,
                a_hi: 3,
                b_lo: 2,
                b_hi: 3,
            },
        ];
        assert!(
            edits.as_slice() == expected,
            "edits {:?}, expected {:?}",
            edits,
            expected
        );
    }
    return;
}

#[test]
fn test_edits_exhaustive() {
    let mut a_buf = [0i32; 6];
    let mut b_buf = [0i32; 6];
    let mut len_a: isize = 0;
    while len_a <= 6 {
        let mut code_a: isize = 0;
        let count_a = count_of(2, len_a);
        while code_a < count_a {
            decode_sequence(code_a, 2, &mut a_buf[..len_a as usize]);
            let mut len_b: isize = 0;
            while len_b <= 6 {
                let mut code_b: isize = 0;
                let count_b = count_of(2, len_b);
                while code_b < count_b {
                    decode_sequence(code_b, 2, &mut b_buf[..len_b as usize]);
                    check_views(
                        &a_buf[..len_a as usize],
                        &b_buf[..len_b as usize],
                        Options::default(),
                    );
                    code_b += 1;
                }
                len_b += 1;
            }
            code_a += 1;
        }
        len_a += 1;
    }
    return;
}

#[test]
fn test_edits_random() {
    let mut rng = rng_new(0xed175eed);
    let pair = pair_options();
    let mut t: isize = 0;
    while t < 200 {
        let alphabet = 1 + rng_int_max(&mut rng, 10);
        let len_a = rng_int_max(&mut rng, 300);
        let a = random_sequence(&mut rng, len_a, alphabet);
        let edits = rng_int_max(&mut rng, 40);
        let b = mutate(&mut rng, &a, edits, alphabet);
        let mut oi: usize = 0;
        while oi < pair.len() {
            check_views(&a, &b, pair[oi]);
            oi += 1;
        }
        t += 1;
    }
    return;
}

#[test]
fn test_edits_large() {
    let mut rng = rng_new(0x1a26e);
    {
        let a = random_sequence(&mut rng, 20_000, 50);
        let b = mutate(&mut rng, &a, 50, 50);
        check_views(&a, &b, Options::default());
    }
    {
        let a = vec![0i32; 1_000];
        let mut b = vec![1i32; 700];
        let mut i: usize = 0;
        while i < b.len() {
            b[i] = 1;
            i += 1;
        }
        check_views(&a, &b, Options::default());
    }
    return;
}

#[test]
fn test_hunks_merging() {
    {
        let (a, b) = replaced(20, &[3, 10]);
        expect_hunks(
            &a,
            &b,
            3,
            &[Hunk {
                a_lo: 0,
                a_hi: 14,
                b_lo: 0,
                b_hi: 14,
            }],
        );
        expect_hunks(
            &a,
            &b,
            2,
            &[
                Hunk {
                    a_lo: 1,
                    a_hi: 6,
                    b_lo: 1,
                    b_hi: 6,
                },
                Hunk {
                    a_lo: 8,
                    a_hi: 13,
                    b_lo: 8,
                    b_hi: 13,
                },
            ],
        );
        expect_hunks(
            &a,
            &b,
            0,
            &[
                Hunk {
                    a_lo: 3,
                    a_hi: 4,
                    b_lo: 3,
                    b_hi: 4,
                },
                Hunk {
                    a_lo: 10,
                    a_hi: 11,
                    b_lo: 10,
                    b_hi: 11,
                },
            ],
        );
    }
    {
        let (a, b) = replaced(20, &[3, 11]);
        expect_hunks(
            &a,
            &b,
            3,
            &[
                Hunk {
                    a_lo: 0,
                    a_hi: 7,
                    b_lo: 0,
                    b_hi: 7,
                },
                Hunk {
                    a_lo: 8,
                    a_hi: 15,
                    b_lo: 8,
                    b_hi: 15,
                },
            ],
        );
        expect_hunks(
            &a,
            &b,
            4,
            &[Hunk {
                a_lo: 0,
                a_hi: 16,
                b_lo: 0,
                b_hi: 16,
            }],
        );
    }
    return;
}

#[test]
fn test_hunks_edges() {
    {
        let c = diff_exact(&[], &[], Options::default());
        let hunks = collect_hunks(&c, 3);
        assert_eq!(hunks.len(), 0);
    }
    {
        let x = [1i32, 2, 3];
        let c = diff_exact(&x, &x, Options::default());
        let hunks = collect_hunks(&c, 3);
        assert_eq!(hunks.len(), 0);
    }
    {
        let (a, b) = replaced(20, &[0]);
        expect_hunks(
            &a,
            &b,
            3,
            &[Hunk {
                a_lo: 0,
                a_hi: 4,
                b_lo: 0,
                b_hi: 4,
            }],
        );
    }
    {
        let (a, b) = replaced(20, &[19]);
        expect_hunks(
            &a,
            &b,
            3,
            &[Hunk {
                a_lo: 16,
                a_hi: 20,
                b_lo: 16,
                b_hi: 20,
            }],
        );
    }
    expect_hunks(
        &[0i32, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        &[0i32, 1, 2, 3, 4, 5, 6, 7, 8, 9, 100],
        3,
        &[Hunk {
            a_lo: 7,
            a_hi: 10,
            b_lo: 7,
            b_hi: 11,
        }],
    );
    expect_hunks(
        &[1i32, 2, 3],
        &[],
        3,
        &[Hunk {
            a_lo: 0,
            a_hi: 3,
            b_lo: 0,
            b_hi: 0,
        }],
    );
    {
        let (a, b) = replaced(20, &[3, 10]);
        expect_hunks(
            &a,
            &b,
            -1,
            &[
                Hunk {
                    a_lo: 3,
                    a_hi: 4,
                    b_lo: 3,
                    b_hi: 4,
                },
                Hunk {
                    a_lo: 10,
                    a_hi: 11,
                    b_lo: 10,
                    b_hi: 11,
                },
            ],
        );
    }
    {
        let (a, b) = replaced(20, &[3, 10]);
        expect_hunks(
            &a,
            &b,
            isize::MAX,
            &[Hunk {
                a_lo: 0,
                a_hi: 20,
                b_lo: 0,
                b_hi: 20,
            }],
        );
        expect_hunks(
            &a,
            &b,
            isize::MAX / 2 + 1,
            &[Hunk {
                a_lo: 0,
                a_hi: 20,
                b_lo: 0,
                b_hi: 20,
            }],
        );
    }
    return;
}

fn check_settled(a: &[i32], b: &[i32], c: &Changes) {
    let mut i: isize = 0;
    let mut j: isize = 0;
    loop {
        let mut a_end = i;
        while a_end < a.len() as isize && is_deleted(c, a_end) {
            a_end += 1;
        }
        let mut b_end = j;
        while b_end < b.len() as isize && is_inserted(c, b_end) {
            b_end += 1;
        }
        let can_slide = j < b_end && b_end < b.len() as isize && b[j as usize] == b[b_end as usize];
        assert!(
            !can_slide || i < a_end,
            "b[{}:{}] could slide down, with no deletions beside it (a = {:?}, b = {:?})",
            j,
            b_end,
            a,
            b
        );
        if a_end == a.len() as isize || b_end == b.len() as isize {
            return;
        }
        i = a_end + 1;
        j = b_end + 1;
    }
}

#[test]
fn test_compact_exhaustive() {
    check_exhaustive(2, 7, opts_flags(Algorithm::Minimal, Option_Flags::Compact));
    check_exhaustive(
        2,
        7,
        opts_flags(Algorithm::Histogram, Option_Flags::Compact),
    );
    return;
}

#[test]
fn test_compact_settles_groups() {
    let mut rng = rng_new(0xc0ac7);
    let mut t: isize = 0;
    while t < 300 {
        let alphabet = 1 + rng_int_max(&mut rng, 5);
        let len_a = rng_int_max(&mut rng, 200);
        let a = random_sequence(&mut rng, len_a, alphabet);
        let edits = rng_int_max(&mut rng, 40);
        let b = mutate(&mut rng, &a, edits, alphabet);
        let algorithms = [
            Algorithm::Myers,
            Algorithm::Minimal,
            Algorithm::Ratcliff_Obershelp,
        ];
        let mut ai: usize = 0;
        while ai < algorithms.len() {
            let flag_sets = [
                Option_Flags::Compact,
                Option_Flags::Prune.union(Option_Flags::Compact),
            ];
            let mut fi: usize = 0;
            while fi < flag_sets.len() {
                let opts = opts_flags(algorithms[ai], flag_sets[fi]);
                let c = diff_exact(&a, &b, opts);
                check_valid(&a, &b, &c);
                check_settled(&a, &b, &c);
                fi += 1;
            }
            ai += 1;
        }
        t += 1;
    }
    return;
}

#[test]
fn test_compact_slides_down() {
    let algorithms = [
        Algorithm::Myers,
        Algorithm::Minimal,
        Algorithm::Histogram,
        Algorithm::Ratcliff_Obershelp,
    ];
    let mut ai: usize = 0;
    while ai < algorithms.len() {
        let algorithm = algorithms[ai];
        {
            let a = [1i32, 2, 3];
            let b = [1i32, 2, 3, 2, 3];
            let c = diff_exact(&a, &b, opts_flags(algorithm, Option_Flags::Compact));
            assert!(
                is_inserted(&c, 3) && is_inserted(&c, 4) && !is_inserted(&c, 1),
                "{:?}: the insertion did not slide down",
                algorithm
            );
        }
        {
            let a = [1i32, 2, 2, 3];
            let b = [1i32, 2, 3];
            let c = diff_exact(&a, &b, opts_flags(algorithm, Option_Flags::Compact));
            assert!(
                is_deleted(&c, 2) && !is_deleted(&c, 1),
                "{:?}: the deletion did not slide down",
                algorithm
            );
        }
        ai += 1;
    }
    return;
}

#[test]
fn test_compact_keeps_cost() {
    let mut rng = rng_new(0xc05c);
    let algorithms = [
        Algorithm::Myers,
        Algorithm::Minimal,
        Algorithm::Histogram,
        Algorithm::Ratcliff_Obershelp,
    ];
    let mut t: isize = 0;
    while t < 200 {
        let alphabet = 1 + rng_int_max(&mut rng, 6);
        let len_a = rng_int_max(&mut rng, 150);
        let a = random_sequence(&mut rng, len_a, alphabet);
        let edits = rng_int_max(&mut rng, 30);
        let b = mutate(&mut rng, &a, edits, alphabet);
        let mut ai: usize = 0;
        while ai < algorithms.len() {
            let algorithm = algorithms[ai];
            let plain = diff_exact(&a, &b, opts_alg(algorithm));
            let compacted = diff_exact(&a, &b, opts_flags(algorithm, Option_Flags::Compact));
            if algorithm == Algorithm::Histogram {
                assert!(
                    cost(&compacted) <= cost(&plain),
                    "Histogram: compacting grew the diff from {} to {}",
                    cost(&plain),
                    cost(&compacted)
                );
            } else {
                assert_eq!(
                    cost(&compacted),
                    cost(&plain),
                    "{:?}: compacting changed the cost from {} to {}",
                    algorithm,
                    cost(&plain),
                    cost(&compacted)
                );
            }
            ai += 1;
        }
        t += 1;
    }
    return;
}

const TOKEN_PIECES: [&[u8]; 23] = [
    b"a",
    b"Z",
    b"_",
    b"7",
    b"foo",
    b",",
    b"(",
    b" ",
    b"  ",
    b"\t",
    b"\r",
    b"\n",
    b"\xc3\xa9",         // é
    b"\xd0\xb6",         // ж
    b"\xe6\x97\xa5",     // 日
    b"\xe2\x82\xac",     // €
    b"\xf0\x9f\x98\x80", // 😀
    b"\xc2\xa0",         // U+00A0 no-break space
    b"\xe2\x80\x83",     // U+2003 em space
    b"\xc2\x85",         // U+0085 next line
    b"\xff",
    b"\x80",
    b"\xe2\x82",
];

fn random_pieces(rng: &mut Rng, count: isize) -> Vec<u8> {
    let mut b: Vec<u8> = Vec::new();
    let mut i: isize = 0;
    while i < count {
        let k = rng_int_max(rng, TOKEN_PIECES.len() as isize) as usize;
        b.extend_from_slice(TOKEN_PIECES[k]);
        i += 1;
    }
    return b;
}

const LINE_PIECES: [&[u8]; 10] = [
    b"a", b"A", b"b", b"bB", b"foo", b" ", b"  ", b"\t", b"\r", b"x y",
];

fn random_text(rng: &mut Rng, lines: isize) -> Vec<u8> {
    let mut b: Vec<u8> = Vec::new();
    let mut k: isize = 0;
    while k < lines {
        let n = rng_int_max(rng, 4);
        let mut j: isize = 0;
        while j < n {
            let p = rng_int_max(rng, LINE_PIECES.len() as isize) as usize;
            b.extend_from_slice(LINE_PIECES[p]);
            j += 1;
        }
        if k < lines - 1 || rng_int_max(rng, 2) == 0 {
            b.push(b'\n');
        }
        k += 1;
    }
    return b;
}

fn mutate_lines(rng: &mut Rng, s: &[u8], edits: isize) -> Vec<u8> {
    let mut lines: Vec<Vec<u8>> = Vec::new();
    let split = split_lines(s);
    let mut i: usize = 0;
    while i < split.len() {
        lines.push(split[i].to_vec());
        i += 1;
    }
    let mut e: isize = 0;
    while e < edits {
        let op = rng_int_max(rng, 3);
        if op == 0 {
            let pos = rng_int_max(rng, lines.len() as isize + 1) as usize;
            let line = random_text(rng, 1);
            lines.insert(pos, line);
        } else if op == 1 {
            if !lines.is_empty() {
                let pos = rng_int_max(rng, lines.len() as isize) as usize;
                lines.remove(pos);
            }
        } else if op == 2 {
            if !lines.is_empty() {
                let pos = rng_int_max(rng, lines.len() as isize) as usize;
                lines[pos] = random_text(rng, 1);
            }
        }
        e += 1;
    }
    let mut b: Vec<u8> = Vec::new();
    let mut k: usize = 0;
    while k < lines.len() {
        b.extend_from_slice(&lines[k]);
        if k + 1 < lines.len() {
            let len = lines[k].len();
            if len == 0 || lines[k][len - 1] != b'\n' {
                b.push(b'\n');
            }
        }
        k += 1;
    }
    return b;
}

fn normalize_line(line: &[u8], flags: Text_Flags) -> Vec<u8> {
    let mut body: &[u8] = line;
    let mut newline = false;
    if !body.is_empty() && body[body.len() - 1] == b'\n' {
        body = &body[..body.len() - 1];
        newline = true;
        if flags.contains(Text_Flag::Ignore_CR) && !body.is_empty() && body[body.len() - 1] == b'\r'
        {
            body = &body[..body.len() - 1];
        }
    }
    let mut owned: Vec<u8> = body.to_vec();
    if flags.contains(Text_Flag::Ignore_Trailing_Space)
        || flags.contains(Text_Flag::Ignore_All_Space)
    {
        let mut end = owned.len() as isize;
        while end > 0 {
            let (c, width) = crate::unicode::decode_last_rune_in_bytes(&owned[..end as usize]);
            if !crate::unicode::is_space(c) {
                break;
            }
            end -= width;
        }
        owned.truncate(end as usize);
    }
    if flags.contains(Text_Flag::Ignore_All_Space) {
        let src = owned.clone();
        owned.clear();
        let mut pos: isize = 0;
        let end = src.len() as isize;
        while pos < end {
            let (c, width) = crate::unicode::decode_rune_in_bytes(&src[pos as usize..end as usize]);
            if !crate::unicode::is_space(c) {
                owned.extend_from_slice(&src[pos as usize..(pos + width) as usize]);
            }
            pos += width;
        }
    }
    if flags.contains(Text_Flag::Ignore_Case) {
        let mut i: usize = 0;
        while i < owned.len() {
            if owned[i] >= b'A' && owned[i] <= b'Z' {
                owned[i] += b'a' - b'A';
            }
            i += 1;
        }
    }
    if newline {
        owned.push(b'\n');
    }
    return owned;
}

fn check_text_matches_lines(a: &[u8], b: &[u8], flags: Text_Flags, opts: Options) {
    let d = diff_text(a, b, Token::Line, flags, opts);

    let lines_a_raw = split_lines(a);
    let lines_b_raw = split_lines(b);
    let mut lines_a_owned: Vec<Vec<u8>> = Vec::new();
    let mut i: usize = 0;
    while i < lines_a_raw.len() {
        lines_a_owned.push(normalize_line(lines_a_raw[i], flags));
        i += 1;
    }
    let mut lines_b_owned: Vec<Vec<u8>> = Vec::new();
    let mut i: usize = 0;
    while i < lines_b_raw.len() {
        lines_b_owned.push(normalize_line(lines_b_raw[i], flags));
        i += 1;
    }
    let mut lines_a: Vec<&[u8]> = Vec::new();
    let mut i: usize = 0;
    while i < lines_a_owned.len() {
        lines_a.push(&lines_a_owned[i]);
        i += 1;
    }
    let mut lines_b: Vec<&[u8]> = Vec::new();
    let mut i: usize = 0;
    while i < lines_b_owned.len() {
        lines_b.push(&lines_b_owned[i]);
        i += 1;
    }

    let expected = diff(&lines_a, &lines_b, opts);
    assert!(
        d.changes.bits == expected.bits,
        "{:?}: diff_text differs from diffing the lines (a = {:?}, b = {:?})",
        flags,
        a,
        b
    );
    check_spans(&d, flags == Text_Flags::EMPTY);
    return;
}

fn check_spans(d: &Text_Diff<'_>, exact: bool) {
    let mut rebuilt_a: Vec<u8> = Vec::new();
    let mut rebuilt_b: Vec<u8> = Vec::new();
    let mut spans: isize = 0;
    let mut it = span_iterator_make(d);
    loop {
        let (s, ok) = span_iterate(&mut it);
        if !ok {
            break;
        }
        assert!(!s.text.is_empty(), "span {} is empty", spans);
        match s.op {
            Op::Equal => {
                rebuilt_a.extend_from_slice(s.text);
                rebuilt_b.extend_from_slice(s.text);
            }
            Op::Delete => {
                rebuilt_a.extend_from_slice(s.text);
            }
            Op::Insert => {
                rebuilt_b.extend_from_slice(s.text);
            }
        }
        spans += 1;
    }
    assert_eq!(spans, edit_count(&d.changes));
    assert!(
        rebuilt_a == d.a,
        "spans rebuild a as {:?}, not {:?}",
        rebuilt_a,
        d.a
    );
    if exact {
        assert!(
            rebuilt_b == d.b,
            "spans rebuild b as {:?}, not {:?}",
            rebuilt_b,
            d.b
        );
    }
    return;
}

fn collect_spans<'a>(d: &'a Text_Diff<'a>) -> Vec<Span<'a>> {
    let mut spans: Vec<Span<'a>> = Vec::new();
    let mut it = span_iterator_make(d);
    loop {
        let (s, ok) = span_iterate(&mut it);
        if !ok {
            break;
        }
        spans.push(s);
    }
    return spans;
}

fn expect_text_stats(a: &[u8], b: &[u8], token: Token, flags: Text_Flags, expected: Stats) {
    let d = diff_text(a, b, token, flags, Options::default());
    assert_eq!(
        stats(&d.changes),
        expected,
        "{:?} {:?}: {:?} against {:?} gave {:?}, expected {:?}",
        token,
        flags,
        a,
        b,
        stats(&d.changes),
        expected
    );
    return;
}

#[derive(PartialEq, Eq)]
enum Ref_Class {
    Other,
    Word,
    Space,
}

fn ref_class_of(r: i32) -> Ref_Class {
    if r == b'_' as i32 || crate::unicode::is_letter(r) || crate::unicode::is_digit(r) {
        return Ref_Class::Word;
    }
    if crate::unicode::is_space(r) {
        return Ref_Class::Space;
    }
    return Ref_Class::Other;
}

fn reference_tokens(s: &[u8], token: Token) -> Vec<&[u8]> {
    let mut tokens: Vec<&[u8]> = Vec::new();
    let mut start: isize = 0;
    let mut prev = Ref_Class::Other;
    let mut pos: isize = 0;
    let len = s.len() as isize;
    while pos < len {
        let (r, width) = crate::unicode::decode_rune_in_bytes(&s[pos as usize..]);
        let class = ref_class_of(r);
        if pos > start && (token == Token::Rune || class == Ref_Class::Other || class != prev) {
            tokens.push(&s[start as usize..pos as usize]);
            start = pos;
        }
        prev = class;
        pos += width;
    }
    if start < len {
        tokens.push(&s[start as usize..]);
    }
    return tokens;
}

fn intern_tokens(a: &[&[u8]], b: &[&[u8]]) -> (Vec<i32>, Vec<i32>) {
    let mut ids: HashMap<&[u8], i32> = HashMap::new();
    let mut x = vec![0i32; a.len()];
    let mut y = vec![0i32; b.len()];
    let mut k: usize = 0;
    while k < a.len() {
        let token = a[k];
        let id: i32;
        match ids.get(token) {
            Some(v) => id = *v,
            None => {
                id = ids.len() as i32;
                ids.insert(token, id);
            }
        }
        x[k] = id;
        k += 1;
    }
    let mut k: usize = 0;
    while k < b.len() {
        let token = b[k];
        let id: i32;
        match ids.get(token) {
            Some(v) => id = *v,
            None => {
                id = ids.len() as i32;
                ids.insert(token, id);
            }
        }
        y[k] = id;
        k += 1;
    }
    return (x, y);
}

fn all_flag_sets() -> Vec<Text_Flags> {
    let mut v: Vec<Text_Flags> = Vec::new();
    v.push(Text_Flags::EMPTY);
    v.push(Text_Flags::Ignore_CR);
    v.push(Text_Flags::Ignore_Trailing_Space);
    v.push(Text_Flags::Ignore_All_Space);
    v.push(Text_Flags::Ignore_Case);
    v.push(Text_Flags::Ignore_CR.union(Text_Flags::Ignore_Case));
    v.push(Text_Flags::Ignore_Trailing_Space.union(Text_Flags::Ignore_Case));
    v.push(
        Text_Flags::Ignore_CR
            .union(Text_Flags::Ignore_Trailing_Space)
            .union(Text_Flags::Ignore_All_Space)
            .union(Text_Flags::Ignore_Case),
    );
    return v;
}

#[test]
fn test_token_count() {
    let cases: [(&[u8], isize, isize, isize); 13] = [
        (b"", 0, 0, 0),
        (b"\n", 1, 1, 1),
        (b"a", 1, 1, 1),
        (b"a\n", 1, 2, 2),
        (b"a\r\n", 1, 2, 3),
        (b"a\n\n", 2, 2, 3),
        (b"a\nb", 2, 3, 3),
        (b"hello, world", 1, 4, 12),
        (b"foo_bar 123  baz", 1, 5, 16),
        ("héllo wörld".as_bytes(), 1, 3, 11),
        ("aé€😀".as_bytes(), 1, 3, 4),
        (b"x\xff\xfey", 1, 4, 4),
        (b"tab\tnew\r\nline\n", 2, 6, 14),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = cases[i];
        assert_eq!(token_count(c.0, Token::Line), c.1, "{:?}: lines", c.0);
        assert_eq!(token_count(c.0, Token::Word), c.2, "{:?}: words", c.0);
        assert_eq!(token_count(c.0, Token::Rune), c.3, "{:?}: runes", c.0);
        i += 1;
    }
    return;
}

#[test]
fn test_tokens_random() {
    let mut rng = rng_new(0x70ce75);
    let tokens = [Token::Word, Token::Rune];
    let mut t: isize = 0;
    while t < 300 {
        let len_a = rng_int_max(&mut rng, 40);
        let a = random_pieces(&mut rng, len_a);
        let len_b = rng_int_max(&mut rng, 40);
        let b = random_pieces(&mut rng, len_b);
        let mut ti: usize = 0;
        while ti < tokens.len() {
            let token = tokens[ti];
            let tokens_a = reference_tokens(&a, token);
            let tokens_b = reference_tokens(&b, token);
            assert_eq!(
                token_count(&a, token),
                tokens_a.len() as isize,
                "{:?}: {:?} counts",
                token,
                a
            );

            let d = diff_text(
                &a,
                &b,
                token,
                Text_Flags::EMPTY,
                opts_alg(Algorithm::Minimal),
            );
            let (x, y) = intern_tokens(&tokens_a, &tokens_b);
            let got = cost(&d.changes);
            let expected = x.len() as isize + y.len() as isize - 2 * lcs_length(&x, &y);
            assert_eq!(
                got, expected,
                "{:?}: {:?} against {:?} changes {} tokens",
                token, a, b, got
            );
            check_spans(&d, true);
            ti += 1;
        }
        t += 1;
    }
    return;
}

#[test]
fn test_text_lines() {
    let cases: [(&[u8], &[u8]); 8] = [
        (b"", b""),
        (b"", b"a\n"),
        (b"a\n", b""),
        (b"a\nb\nc\n", b"a\nb\nc\n"),
        (b"a\nb\nc\n", b"a\nB\nc\n"),
        (b"a\nb\nc", b"a\nb\nc\n"),
        (b"a\r\nb\r\n", b"a\nb\n"),
        (b"one\ntwo\nthree\n", b"zero\none\nthree\nfour"),
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        check_text_matches_lines(
            cases[i].0,
            cases[i].1,
            Text_Flags::EMPTY,
            Options::default(),
        );
        i += 1;
    }
    return;
}

#[test]
fn test_text_random() {
    let mut rng = rng_new(0x7e47);
    let flag_sets = all_flag_sets();
    let mut t: isize = 0;
    while t < 150 {
        let lines_a = rng_int_max(&mut rng, 60);
        let a = random_text(&mut rng, lines_a);
        let edits = rng_int_max(&mut rng, 15);
        let b = mutate_lines(&mut rng, &a, edits);
        let mut fi: usize = 0;
        while fi < flag_sets.len() {
            check_text_matches_lines(&a, &b, flag_sets[fi], Options::default());
            fi += 1;
        }
        t += 1;
    }
    return;
}

#[test]
fn test_text_flags() {
    expect_text_stats(
        b"a\n",
        b"a",
        Token::Line,
        Text_Flags::Ignore_All_Space,
        Stats {
            equal: 0,
            deleted: 1,
            inserted: 1,
        },
    );
    expect_text_stats(
        b"a  ",
        b"a\n",
        Token::Line,
        Text_Flags::Ignore_Trailing_Space,
        Stats {
            equal: 0,
            deleted: 1,
            inserted: 1,
        },
    );
    expect_text_stats(
        b"a  ",
        b"a",
        Token::Line,
        Text_Flags::Ignore_Trailing_Space,
        Stats {
            equal: 1,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        b"a\r\nb\r\n",
        b"a\nb\n",
        Token::Line,
        Text_Flags::Ignore_CR,
        Stats {
            equal: 2,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        b"a\r\nb\r\n",
        b"a\nb\n",
        Token::Line,
        Text_Flags::EMPTY,
        Stats {
            equal: 0,
            deleted: 2,
            inserted: 2,
        },
    );
    expect_text_stats(
        b"a\rb\n",
        b"ab\n",
        Token::Line,
        Text_Flags::Ignore_CR,
        Stats {
            equal: 0,
            deleted: 1,
            inserted: 1,
        },
    );
    expect_text_stats(
        b"a b \t\n",
        b"a b\n",
        Token::Line,
        Text_Flags::Ignore_Trailing_Space,
        Stats {
            equal: 1,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        b"a b\n",
        b"ab\n",
        Token::Line,
        Text_Flags::Ignore_Trailing_Space,
        Stats {
            equal: 0,
            deleted: 1,
            inserted: 1,
        },
    );
    expect_text_stats(
        b"a b\n",
        b"ab\n",
        Token::Line,
        Text_Flags::Ignore_All_Space,
        Stats {
            equal: 1,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        b"\t\n",
        b"\n",
        Token::Line,
        Text_Flags::Ignore_All_Space,
        Stats {
            equal: 1,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        b"Hello\n",
        b"hELLO\n",
        Token::Line,
        Text_Flags::Ignore_Case,
        Stats {
            equal: 1,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        "K\n".as_bytes(),
        b"k\n",
        Token::Line,
        Text_Flags::Ignore_Case,
        Stats {
            equal: 1,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        "ſ\n".as_bytes(),
        b"S\n",
        Token::Line,
        Text_Flags::Ignore_Case,
        Stats {
            equal: 1,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        "ΣΑΣ\n".as_bytes(),
        "σας\n".as_bytes(),
        Token::Line,
        Text_Flags::Ignore_Case,
        Stats {
            equal: 1,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        "ß\n".as_bytes(),
        b"ss\n",
        Token::Line,
        Text_Flags::Ignore_Case,
        Stats {
            equal: 0,
            deleted: 1,
            inserted: 1,
        },
    );
    expect_text_stats(
        b"The  quick",
        b"the quick",
        Token::Word,
        Text_Flags::Ignore_Case.union(Text_Flags::Ignore_All_Space),
        Stats {
            equal: 3,
            deleted: 0,
            inserted: 0,
        },
    );
    expect_text_stats(
        b"aBc",
        b"AbC",
        Token::Rune,
        Text_Flags::Ignore_Case,
        Stats {
            equal: 3,
            deleted: 0,
            inserted: 0,
        },
    );
    return;
}

#[test]
fn test_text_words() {
    let d = diff_text(
        b"the quick brown fox",
        b"the slow brown fox",
        Token::Word,
        Text_Flags::EMPTY,
        Options::default(),
    );
    let spans = collect_spans(&d);
    let expected = [
        Span {
            op: Op::Equal,
            text: b"the ",
        },
        Span {
            op: Op::Delete,
            text: b"quick",
        },
        Span {
            op: Op::Insert,
            text: b"slow",
        },
        Span {
            op: Op::Equal,
            text: b" brown fox",
        },
    ];
    assert_eq!(spans.as_slice(), &expected);
    check_spans(&d, true);
    return;
}

#[test]
fn test_text_runes() {
    let mut a = "naïve 😀 x".as_bytes().to_vec();
    a.push(0xff);
    let mut b = "naive 😀 y".as_bytes().to_vec();
    b.push(0xff);
    let d = diff_text(&a, &b, Token::Rune, Text_Flags::EMPTY, Options::default());
    let spans = collect_spans(&d);
    let expected = [
        Span {
            op: Op::Equal,
            text: b"na",
        },
        Span {
            op: Op::Delete,
            text: "ï".as_bytes(),
        },
        Span {
            op: Op::Insert,
            text: b"i",
        },
        Span {
            op: Op::Equal,
            text: "ve 😀 ".as_bytes(),
        },
        Span {
            op: Op::Delete,
            text: b"x",
        },
        Span {
            op: Op::Insert,
            text: b"y",
        },
        Span {
            op: Op::Equal,
            text: b"\xff",
        },
    ];
    assert_eq!(spans.as_slice(), &expected);
    check_spans(&d, true);
    return;
}

#[test]
fn test_text_large() {
    let mut rng = rng_new(0x7e47_1a26e);
    let a = random_text(&mut rng, 5_000);
    let b = mutate_lines(&mut rng, &a, 200);
    check_text_matches_lines(&a, &b, Text_Flags::EMPTY, Options::default());
    check_text_matches_lines(
        &a,
        &b,
        Text_Flags::Ignore_All_Space.union(Text_Flags::Ignore_Case),
        Options::default(),
    );
    check_text_matches_lines(&a, &b, Text_Flags::EMPTY, opts_alg(Algorithm::Minimal));
    return;
}

#[test]
fn test_text_scratch_alignment() {
    let mut rng = rng_new(0x5c2a7c47);
    let a = random_text(&mut rng, 200);
    let b = mutate_lines(&mut rng, &a, 30);
    let tokens = [Token::Line, Token::Word, Token::Rune];
    let mut ti: usize = 0;
    while ti < tokens.len() {
        let token = tokens[ti];
        let n = token_count(&a, token);
        let m = token_count(&b, token);
        let size = scratch_size_text(n, m, Options::default());
        let mut buf = vec![0u8; size as usize + 16];
        let expected = diff_text(&a, &b, token, Text_Flags::EMPTY, Options::default());
        let mut offset: usize = 0;
        while offset < 16 {
            let c = changes_make(n, m);
            let d = diff_text_buffer(
                &a,
                &b,
                c,
                &mut buf[offset..offset + size as usize],
                token,
                Text_Flags::EMPTY,
                Options::default(),
            );
            assert_eq!(
                d.changes.bits, expected.changes.bits,
                "{:?} at offset {} differs",
                token, offset
            );
            offset += 1;
        }
        ti += 1;
    }
    return;
}

#[test]
fn test_text_allocations() {
    let d = diff_text(
        b"a\nb\nc\n",
        b"a\nc\nd\n",
        Token::Line,
        Text_Flags::EMPTY,
        Options::default(),
    );
    assert_eq!(
        stats(&d.changes),
        Stats {
            equal: 2,
            deleted: 1,
            inserted: 1
        }
    );
    return;
}

#[test]
fn test_compact_text() {
    let mut rng = rng_new(0xc0ac77e47);
    let mut t: isize = 0;
    while t < 100 {
        let lines_a = rng_int_max(&mut rng, 80);
        let a = random_text(&mut rng, lines_a);
        let edits = rng_int_max(&mut rng, 20);
        let b = mutate_lines(&mut rng, &a, edits);
        check_text_matches_lines(
            &a,
            &b,
            Text_Flags::EMPTY,
            opts_flags(
                Algorithm::Myers,
                Option_Flags::Prune.union(Option_Flags::Compact),
            ),
        );
        check_unified(&a, &b, 3, Text_Flags::EMPTY);
        t += 1;
    }
    return;
}

const MARKERS: Style<'static> = Style {
    file_header: b"",
    hunk_header: b"",
    equal: b"",
    delete: b"",
    insert: b"",
    delete_emphasis: b"[",
    insert_emphasis: b"[",
    reset: b"]",
};

fn concat_bytes(parts: &[&[u8]]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < parts.len() {
        out.extend_from_slice(parts[i]);
        i += 1;
    }
    return out;
}

fn remove_all_bytes(src: &[u8], needle: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < src.len() {
        if i + needle.len() <= src.len() && &src[i..i + needle.len()] == needle {
            i += needle.len();
            continue;
        }
        out.push(src[i]);
        i += 1;
    }
    return out;
}

fn emphasised(
    a: &[u8],
    b: &[u8],
    emphasis: Emphasis,
    style: Style<'static>,
    context_len: isize,
) -> Vec<u8> {
    let d = diff_text(a, b, Token::Line, Text_Flags::EMPTY, Options::default());
    let size = emphasis_scratch_size(&d, emphasis);
    let mut scratch = vec![0u8; size as usize];
    return unified(
        &d,
        b"a",
        b"b",
        context_len,
        style,
        emphasis,
        &mut scratch,
        Sizing::Exact,
    );
}

fn expect_emphasis(a: &[u8], b: &[u8], emphasis: Emphasis, expected: &[u8], style: Style<'static>) {
    let s = emphasised(a, b, emphasis, style, DEFAULT_CONTEXT_LEN);
    assert_eq!(
        s,
        expected,
        "{:?}: got:\n{}\nexpected:\n{}",
        emphasis,
        String::from_utf8_lossy(&s),
        String::from_utf8_lossy(expected)
    );
    return;
}

fn check_emphasis(a: &[u8], b: &[u8], emphasis: Emphasis, context_len: isize) {
    let d = diff_text(a, b, Token::Line, Text_Flags::EMPTY, Options::default());
    let size = emphasis_scratch_size(&d, emphasis);
    let mut scratch = vec![0u8; size as usize];
    let marked = unified(
        &d,
        b"a",
        b"b",
        context_len,
        MARKERS,
        emphasis,
        &mut scratch,
        Sizing::Exact,
    );
    let mut plain_scratch: Vec<u8> = Vec::new();
    let plain = unified(
        &d,
        b"a",
        b"b",
        context_len,
        STYLE_NONE,
        Emphasis::None,
        &mut plain_scratch,
        Sizing::Exact,
    );

    let size_check = unified_size(&d, b"a", b"b", context_len, MARKERS, emphasis, &mut scratch);
    assert_eq!(size_check, marked.len() as isize);

    let grown = unified(
        &d,
        b"a",
        b"b",
        context_len,
        MARKERS,
        emphasis,
        &mut scratch,
        Sizing::Grow,
    );
    assert_eq!(grown, marked);

    let mut stripped = remove_all_bytes(&marked, b"[");
    stripped = remove_all_bytes(&stripped, b"]");
    assert_eq!(
        stripped,
        plain,
        "{:?}: without its markers:\n{}\nis not:\n{}",
        emphasis,
        String::from_utf8_lossy(&stripped),
        String::from_utf8_lossy(&plain)
    );
    return;
}

#[test]
fn test_emphasis_prefix_suffix() {
    expect_emphasis(
        b"x\nhello world\ny\n",
        b"x\nhello there\ny\n",
        Emphasis::Prefix_Suffix,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1,3 +1,3 @@\n",
            b" x\n",
            b"-hello [world]\n",
            b"+hello [there]\n",
            b" y\n",
        ]),
        MARKERS,
    );
    expect_emphasis(
        b"abc\n",
        b"abXc\n",
        Emphasis::Prefix_Suffix,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1 +1 @@\n",
            b"-abc\n",
            b"+ab[X]c\n",
        ]),
        MARKERS,
    );
    expect_emphasis(
        b"ab\ncd\n",
        b"aX\n",
        Emphasis::Prefix_Suffix,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1,2 +1 @@\n",
            b"-ab\n",
            b"-cd\n",
            b"+aX\n",
        ]),
        MARKERS,
    );
    expect_emphasis(
        b"abc\n",
        b"xyz\n",
        Emphasis::Prefix_Suffix,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1 +1 @@\n",
            b"-abc\n",
            b"+xyz\n",
        ]),
        MARKERS,
    );
    return;
}

#[test]
fn test_emphasis_runes() {
    expect_emphasis(
        "naïve\n".as_bytes(),
        b"naive\n",
        Emphasis::Prefix_Suffix,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1 +1 @@\n",
            "-na[ï]ve\n".as_bytes(),
            b"+na[i]ve\n",
        ]),
        MARKERS,
    );
    expect_emphasis(
        "aé\n".as_bytes(),
        "aè\n".as_bytes(),
        Emphasis::Prefix_Suffix,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1 +1 @@\n",
            "-a[é]\n".as_bytes(),
            "+a[è]\n".as_bytes(),
        ]),
        MARKERS,
    );
    return;
}

#[test]
fn test_emphasis_words() {
    expect_emphasis(
        b"the quick brown fox\n",
        b"the slow brown fox\n",
        Emphasis::Words,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1 +1 @@\n",
            b"-the [quick] brown fox\n",
            b"+the [slow] brown fox\n",
        ]),
        MARKERS,
    );
    expect_emphasis(
        b"foo bar\nbaz qux\n",
        b"foo BAR\nbaz qux quux\n",
        Emphasis::Words,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1,2 +1,2 @@\n",
            b"-foo [bar]\n",
            b"-baz qux\n",
            b"+foo [BAR]\n",
            b"+baz qux[ quux]\n",
        ]),
        MARKERS,
    );
    expect_emphasis(
        b"one two\n",
        b"one\ntwo\n",
        Emphasis::Words,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1 +1,2 @@\n",
            b"-one[ ]two\n",
            b"+one\n",
            b"+two\n",
        ]),
        MARKERS,
    );
    expect_emphasis(
        b"abc\n",
        b"xyz\n",
        Emphasis::Words,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1 +1 @@\n",
            b"-abc\n",
            b"+xyz\n",
        ]),
        MARKERS,
    );
    return;
}

#[test]
fn test_emphasis_ansi() {
    expect_emphasis(
        b"hello world!\n",
        b"hello there!\n",
        Emphasis::Prefix_Suffix,
        &concat_bytes(&[
            b"\x1b[1m--- a\x1b[0m\n",
            b"\x1b[1m+++ b\x1b[0m\n",
            b"\x1b[36m@@ -1 +1 @@\x1b[0m\n",
            b"\x1b[31m-hello \x1b[31;7mworld\x1b[0m\x1b[31m!\x1b[0m\n",
            b"\x1b[32m+hello \x1b[32;7mthere\x1b[0m\x1b[32m!\x1b[0m\n",
        ]),
        STYLE_ANSI,
    );
    return;
}

#[test]
fn test_emphasis_without_colours() {
    let d = diff_text(
        b"the quick fox\n",
        b"the slow fox\n",
        Token::Line,
        Text_Flags::EMPTY,
        Options::default(),
    );
    let mut scratch: Vec<u8> = Vec::new();
    let plain = unified(
        &d,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Exact,
    );
    let emphasis_list = [Emphasis::None, Emphasis::Prefix_Suffix, Emphasis::Words];
    let mut i: usize = 0;
    while i < emphasis_list.len() {
        let mut sc: Vec<u8> = Vec::new();
        let s = unified(
            &d,
            b"a",
            b"b",
            DEFAULT_CONTEXT_LEN,
            STYLE_NONE,
            emphasis_list[i],
            &mut sc,
            Sizing::Exact,
        );
        assert_eq!(
            s, plain,
            "{:?} without colours changed the output",
            emphasis_list[i]
        );
        i += 1;
    }
    return;
}

#[test]
fn test_emphasis_scratch_size() {
    let d = diff_text(
        b"same\nthe quick fox\nsame\nab\n",
        b"same\nthe slow fox\nsame\nxy\nzz\n",
        Token::Line,
        Text_Flags::EMPTY,
        Options::default(),
    );
    assert_eq!(emphasis_scratch_size(&d, Emphasis::None), 0);
    assert_eq!(emphasis_scratch_size(&d, Emphasis::Prefix_Suffix), 0);

    let size = emphasis_scratch_size(&d, Emphasis::Words);
    assert!(size > 0, "a diff with changes asked for no scratch");
    let mut buf = vec![0u8; size as usize + 16];
    let expected = emphasised(d.a, d.b, Emphasis::Words, MARKERS, DEFAULT_CONTEXT_LEN);
    let mut offset: usize = 0;
    while offset < 16 {
        let s = unified(
            &d,
            b"a",
            b"b",
            DEFAULT_CONTEXT_LEN,
            MARKERS,
            Emphasis::Words,
            &mut buf[offset..offset + size as usize],
            Sizing::Exact,
        );
        assert_eq!(
            s,
            expected,
            "offset {} gave:\n{}",
            offset,
            String::from_utf8_lossy(&s)
        );
        offset += 1;
    }

    let only_inserts = diff_text(
        b"a\n",
        b"a\nb\n",
        Token::Line,
        Text_Flags::EMPTY,
        Options::default(),
    );
    assert_eq!(emphasis_scratch_size(&only_inserts, Emphasis::Words), 0);
    return;
}

#[test]
fn test_emphasis_random() {
    let mut rng = rng_new(0xe11fa5);
    let emphases = [Emphasis::Prefix_Suffix, Emphasis::Words];
    let contexts = [0isize, 3];
    let mut t: isize = 0;
    while t < 150 {
        let lines_a = rng_int_max(&mut rng, 60);
        let a = random_text(&mut rng, lines_a);
        let edits = rng_int_max(&mut rng, 15);
        let b = mutate_lines(&mut rng, &a, edits);
        let mut ei: usize = 0;
        while ei < emphases.len() {
            let mut ci: usize = 0;
            while ci < contexts.len() {
                check_emphasis(&a, &b, emphases[ei], contexts[ci]);
                ci += 1;
            }
            ei += 1;
        }
        t += 1;
    }
    return;
}

fn parse_uint(s: &[u8]) -> (isize, bool) {
    if s.is_empty() {
        return (0, false);
    }
    let mut v: isize = 0;
    let mut i: usize = 0;
    while i < s.len() {
        if s[i] < b'0' || s[i] > b'9' {
            return (0, false);
        }
        v = v * 10 + (s[i] - b'0') as isize;
        i += 1;
    }
    return (v, true);
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> (usize, bool) {
    if needle.is_empty() {
        return (0, true);
    }
    if haystack.len() < needle.len() {
        return (0, false);
    }
    let mut i: usize = 0;
    while i + needle.len() <= haystack.len() {
        if &haystack[i..i + needle.len()] == needle {
            return (i, true);
        }
        i += 1;
    }
    return (0, false);
}

fn starts_with_bytes(haystack: &[u8], prefix: &[u8]) -> bool {
    if haystack.len() < prefix.len() {
        return false;
    }
    return &haystack[..prefix.len()] == prefix;
}

fn trim_suffix_newline(s: &[u8]) -> &[u8] {
    if !s.is_empty() && s[s.len() - 1] == b'\n' {
        return &s[..s.len() - 1];
    }
    return s;
}

fn parse_range(s: &[u8]) -> (isize, isize, bool) {
    let mut comma: usize = s.len();
    let mut i: usize = 0;
    while i < s.len() {
        if s[i] == b',' {
            comma = i;
            break;
        }
        i += 1;
    }
    let start_text = &s[..comma];
    let count_text = if comma < s.len() {
        &s[comma + 1..]
    } else {
        b""
    };
    let (start, ok) = parse_uint(start_text);
    if !ok {
        return (0, 0, false);
    }
    let mut count: isize = 1;
    if !count_text.is_empty() {
        let (c, ok2) = parse_uint(count_text);
        if !ok2 {
            return (0, 0, false);
        }
        count = c;
    }
    let lo = if count == 0 { start } else { start - 1 };
    return (lo, count, true);
}

fn apply_unified(a: &[u8], patch: &[u8]) -> (Vec<u8>, bool) {
    if patch.is_empty() {
        return (a.to_vec(), true);
    }
    let lines_a = split_lines(a);
    let p = split_lines(patch);
    if p.len() < 2 || !starts_with_bytes(p[0], b"--- ") || !starts_with_bytes(p[1], b"+++ ") {
        return (Vec::new(), false);
    }

    let mut out: Vec<u8> = Vec::new();
    let mut out_lines: isize = 0;
    let mut ai: usize = 0;
    let mut k: usize = 2;
    while k < p.len() {
        let header = trim_suffix_newline(p[k]);
        if !starts_with_bytes(header, b"@@ -")
            || !(header.len() >= 3 && &header[header.len() - 3..] == b" @@")
        {
            return (Vec::new(), false);
        }
        let ranges = &header[4..header.len() - 3];
        let (plus, found_plus) = find_subslice(ranges, b" +");
        if !found_plus {
            return (Vec::new(), false);
        }
        let (a_lo, a_count, a_ok) = parse_range(&ranges[..plus]);
        let (b_lo, b_count, b_ok) = parse_range(&ranges[plus + 2..]);
        if !a_ok || !b_ok {
            return (Vec::new(), false);
        }
        if (a_lo as usize) < ai {
            return (Vec::new(), false);
        }
        while (ai as isize) < a_lo {
            out.extend_from_slice(lines_a[ai]);
            ai += 1;
            out_lines += 1;
        }
        if out_lines != b_lo {
            return (Vec::new(), false);
        }

        k += 1;
        let mut seen_a: isize = 0;
        let mut seen_b: isize = 0;
        while k < p.len() && !starts_with_bytes(p[k], b"@@") {
            let line = p[k];
            let mut body: &[u8] = &line[1..];
            if k + 1 < p.len() && starts_with_bytes(p[k + 1], b"\\ No newline at end of file") {
                body = trim_suffix_newline(body);
                k += 1;
            }
            if line[0] == b' ' || line[0] == b'-' {
                if ai >= lines_a.len() || lines_a[ai] != body {
                    return (Vec::new(), false);
                }
                if line[0] == b' ' {
                    out.extend_from_slice(body);
                    out_lines += 1;
                    seen_b += 1;
                }
                ai += 1;
                seen_a += 1;
            } else if line[0] == b'+' {
                out.extend_from_slice(body);
                out_lines += 1;
                seen_b += 1;
            } else {
                return (Vec::new(), false);
            }
            k += 1;
        }
        if seen_a != a_count || seen_b != b_count {
            return (Vec::new(), false);
        }
    }
    while ai < lines_a.len() {
        out.extend_from_slice(lines_a[ai]);
        ai += 1;
    }
    return (out, true);
}

fn check_unified_lines(d: &Text_Diff<'_>, context_len: isize) {
    let lines_a = split_lines(d.a);
    let lines_b = split_lines(d.b);
    let mut it = unified_iterator_make(d, context_len);
    loop {
        let (line, ok) = unified_iterate(&mut it);
        if !ok {
            break;
        }
        if line.a_line > 0 {
            let idx = (line.a_line - 1) as usize;
            assert_eq!(
                trim_suffix_newline(lines_a[idx]),
                line.text,
                "{:?} is not a line {}",
                line,
                line.a_line
            );
        }
        if line.b_line > 0 && line.kind == Unified_Kind::Insert {
            let idx = (line.b_line - 1) as usize;
            assert_eq!(
                trim_suffix_newline(lines_b[idx]),
                line.text,
                "{:?} is not b line {}",
                line,
                line.b_line
            );
        }
        match line.kind {
            Unified_Kind::Equal => {
                assert!(
                    line.a_line > 0 && line.b_line > 0,
                    "{:?} lacks a line number",
                    line
                );
            }
            Unified_Kind::Delete => {
                assert!(
                    line.a_line > 0 && line.b_line == 0,
                    "{:?} has the wrong line numbers",
                    line
                );
            }
            Unified_Kind::Insert => {
                assert!(
                    line.a_line == 0 && line.b_line > 0,
                    "{:?} has the wrong line numbers",
                    line
                );
            }
            Unified_Kind::Hunk_Header | Unified_Kind::No_Newline => {
                assert!(
                    line.a_line == 0 && line.b_line == 0 && line.text.is_empty(),
                    "{:?} should carry no line",
                    line
                );
            }
        }
    }
    return;
}

fn check_unified(a: &[u8], b: &[u8], context_len: isize, flags: Text_Flags) {
    let d = diff_text(a, b, Token::Line, flags, Options::default());
    let mut scratch: Vec<u8> = Vec::new();
    let s = unified(
        &d,
        b"a",
        b"b",
        context_len,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Exact,
    );
    assert_eq!(
        unified_size(
            &d,
            b"a",
            b"b",
            context_len,
            STYLE_NONE,
            Emphasis::None,
            &mut scratch
        ),
        s.len() as isize
    );

    let mut sb: Vec<u8> = Vec::new();
    let r = write_unified_to_builder(
        &mut sb,
        &d,
        b"a",
        b"b",
        context_len,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Exact,
    );
    assert!(r.is_ok());
    assert_eq!(sb, s);

    let grown = unified(
        &d,
        b"a",
        b"b",
        context_len,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Grow,
    );
    assert_eq!(grown, s);

    let mut grown_sb: Vec<u8> = Vec::new();
    let gr = write_unified_to_builder(
        &mut grown_sb,
        &d,
        b"a",
        b"b",
        context_len,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Grow,
    );
    assert!(gr.is_ok());
    assert_eq!(grown_sb, s);

    check_unified_lines(&d, context_len);

    let (rebuilt, ok) = apply_unified(a, &s);
    assert!(ok, "apply_unified failed");
    if flags == Text_Flags::EMPTY {
        assert_eq!(
            rebuilt,
            b,
            "patch rebuilt wrong text from:\n{}",
            String::from_utf8_lossy(&s)
        );
    } else {
        assert_eq!(
            split_lines(&rebuilt).len(),
            split_lines(b).len(),
            "patch rebuilt text which does not line up with b"
        );
    }
    return;
}

fn expect_unified(
    a: &[u8],
    b: &[u8],
    expected: &[u8],
    context_len: isize,
    a_name: &[u8],
    b_name: &[u8],
    style: Style<'static>,
) {
    let d = diff_text(a, b, Token::Line, Text_Flags::EMPTY, Options::default());
    let mut scratch: Vec<u8> = Vec::new();
    let s = unified(
        &d,
        a_name,
        b_name,
        context_len,
        style,
        Emphasis::None,
        &mut scratch,
        Sizing::Exact,
    );
    assert_eq!(
        s,
        expected,
        "got:\n{}\nexpected:\n{}",
        String::from_utf8_lossy(&s),
        String::from_utf8_lossy(expected)
    );
    return;
}

#[test]
fn test_unified_basic() {
    expect_unified(
        b"a\nb\nc\n",
        b"a\nB\nc\n",
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1,3 +1,3 @@\n",
            b" a\n",
            b"-b\n",
            b"+B\n",
            b" c\n",
        ]),
        DEFAULT_CONTEXT_LEN,
        b"a",
        b"b",
        STYLE_NONE,
    );
    expect_unified(
        b"a\nb\nc\n",
        b"a\nB\nc\n",
        &concat_bytes(&[
            b"--- old.txt\n",
            b"+++ new.txt\n",
            b"@@ -1,3 +1,3 @@\n",
            b" a\n",
            b"-b\n",
            b"+B\n",
            b" c\n",
        ]),
        3,
        b"old.txt",
        b"new.txt",
        STYLE_NONE,
    );
    expect_unified(
        b"a\nb\n",
        b"a\nb\n",
        b"",
        DEFAULT_CONTEXT_LEN,
        b"a",
        b"b",
        STYLE_NONE,
    );
    expect_unified(b"", b"", b"", DEFAULT_CONTEXT_LEN, b"a", b"b", STYLE_NONE);
    return;
}

#[test]
fn test_unified_ranges() {
    expect_unified(
        b"",
        b"x\ny\n",
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -0,0 +1,2 @@\n",
            b"+x\n",
            b"+y\n",
        ]),
        DEFAULT_CONTEXT_LEN,
        b"a",
        b"b",
        STYLE_NONE,
    );
    expect_unified(
        b"x\n",
        b"",
        &concat_bytes(&[b"--- a\n", b"+++ b\n", b"@@ -1 +0,0 @@\n", b"-x\n"]),
        DEFAULT_CONTEXT_LEN,
        b"a",
        b"b",
        STYLE_NONE,
    );
    expect_unified(
        b"a\nb\n",
        b"a\nx\nb\n",
        &concat_bytes(&[b"--- a\n", b"+++ b\n", b"@@ -1,0 +2 @@\n", b"+x\n"]),
        0,
        b"a",
        b"b",
        STYLE_NONE,
    );
    expect_unified(
        b"a\nx\nb\n",
        b"a\nb\n",
        &concat_bytes(&[b"--- a\n", b"+++ b\n", b"@@ -2 +1,0 @@\n", b"-x\n"]),
        0,
        b"a",
        b"b",
        STYLE_NONE,
    );
    return;
}

#[test]
fn test_unified_no_newline() {
    expect_unified(
        b"a\nb",
        b"a\nc",
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1,2 +1,2 @@\n",
            b" a\n",
            b"-b\n",
            b"\\ No newline at end of file\n",
            b"+c\n",
            b"\\ No newline at end of file\n",
        ]),
        DEFAULT_CONTEXT_LEN,
        b"a",
        b"b",
        STYLE_NONE,
    );
    expect_unified(
        b"a",
        b"a\n",
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1 +1 @@\n",
            b"-a\n",
            b"\\ No newline at end of file\n",
            b"+a\n",
        ]),
        DEFAULT_CONTEXT_LEN,
        b"a",
        b"b",
        STYLE_NONE,
    );
    expect_unified(
        b"x\ny",
        b"z\ny",
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1,2 +1,2 @@\n",
            b"-x\n",
            b"+z\n",
            b" y\n",
            b"\\ No newline at end of file\n",
        ]),
        DEFAULT_CONTEXT_LEN,
        b"a",
        b"b",
        STYLE_NONE,
    );
    return;
}

#[test]
fn test_unified_hunks() {
    let a = b"1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n";
    let b = b"1\ntwo\n3\n4\n5\n6\n7\n8\nnine\n10\n";
    expect_unified(
        a,
        b,
        &concat_bytes(&[
            b"--- a\n",
            b"+++ b\n",
            b"@@ -1,3 +1,3 @@\n",
            b" 1\n",
            b"-2\n",
            b"+two\n",
            b" 3\n",
            b"@@ -8,3 +8,3 @@\n",
            b" 8\n",
            b"-9\n",
            b"+nine\n",
            b" 10\n",
        ]),
        1,
        b"a",
        b"b",
        STYLE_NONE,
    );
    let one_hunk = concat_bytes(&[
        b"--- a\n",
        b"+++ b\n",
        b"@@ -1,10 +1,10 @@\n",
        b" 1\n",
        b"-2\n",
        b"+two\n",
        b" 3\n",
        b" 4\n",
        b" 5\n",
        b" 6\n",
        b" 7\n",
        b" 8\n",
        b"-9\n",
        b"+nine\n",
        b" 10\n",
    ]);
    expect_unified(a, b, &one_hunk, 3, b"a", b"b", STYLE_NONE);
    expect_unified(a, b, &one_hunk, isize::MAX, b"a", b"b", STYLE_NONE);
    return;
}

#[test]
fn test_unified_style() {
    expect_unified(
        b"a\nb\nc\n",
        b"a\nB\nc\n",
        &concat_bytes(&[
            b"\x1b[1m--- a\x1b[0m\n",
            b"\x1b[1m+++ b\x1b[0m\n",
            b"\x1b[36m@@ -1,3 +1,3 @@\x1b[0m\n",
            b" a\n",
            b"\x1b[31m-b\x1b[0m\n",
            b"\x1b[32m+B\x1b[0m\n",
            b" c\n",
        ]),
        DEFAULT_CONTEXT_LEN,
        b"a",
        b"b",
        STYLE_ANSI,
    );
    return;
}

#[test]
fn test_unified_builder_appends() {
    let d = diff_text(
        b"a\n",
        b"b\n",
        Token::Line,
        Text_Flags::EMPTY,
        Options::default(),
    );
    let mut sb: Vec<u8> = b"header\n".to_vec();
    let mut scratch: Vec<u8> = Vec::new();
    let r = write_unified_to_builder(
        &mut sb,
        &d,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Exact,
    );
    assert!(r.is_ok());
    assert_eq!(sb, b"header\n--- a\n+++ b\n@@ -1 +1 @@\n-a\n+b\n".to_vec());

    let mut grown: Vec<u8> = b"header\n".to_vec();
    let gr = write_unified_to_builder(
        &mut grown,
        &d,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Grow,
    );
    assert!(gr.is_ok());
    assert_eq!(
        grown,
        b"header\n--- a\n+++ b\n@@ -1 +1 @@\n-a\n+b\n".to_vec()
    );
    return;
}

#[test]
fn test_unified_grow() {
    let d = diff_text(
        b"a\nb\nc\n",
        b"a\nB\nc\n",
        Token::Line,
        Text_Flags::EMPTY,
        Options::default(),
    );
    let mut scratch: Vec<u8> = Vec::new();
    let exact = unified(
        &d,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Exact,
    );
    let grown = unified(
        &d,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Grow,
    );
    assert_eq!(grown, exact);

    let same = diff_text(
        b"a\n",
        b"a\n",
        Token::Line,
        Text_Flags::EMPTY,
        Options::default(),
    );
    let empty = unified(
        &same,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Grow,
    );
    assert!(empty.is_empty());
    return;
}

#[test]
fn test_unified_grow_in_place() {
    let mut rng = rng_new(0x6201);
    let a = random_text(&mut rng, 2_000);
    let b = mutate_lines(&mut rng, &a, 200);
    let d = diff_text(&a, &b, Token::Line, Text_Flags::EMPTY, Options::default());
    let mut scratch: Vec<u8> = Vec::new();
    let exact = unified(
        &d,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Exact,
    );
    let grown = unified(
        &d,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Grow,
    );
    assert_eq!(grown, exact);
    return;
}

struct Failing_Writer {
    limit: usize,
    written: usize,
    failed: bool,
    writes_after: usize,
}

impl Write for Failing_Writer {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.failed {
            self.writes_after += 1;
        }
        if self.written + buf.len() > self.limit {
            self.failed = true;
            return Err(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "short write",
            ));
        }
        self.written += buf.len();
        return Ok(buf.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

#[test]
fn test_unified_writer_error() {
    let d = diff_text(
        b"a\nthe quick fox\nc\nd",
        b"a\nthe slow fox\nc\ne",
        Token::Line,
        Text_Flags::EMPTY,
        Options::default(),
    );
    let emphases = [Emphasis::None, Emphasis::Prefix_Suffix, Emphasis::Words];
    let mut ei: usize = 0;
    while ei < emphases.len() {
        let emphasis = emphases[ei];
        let size_scratch = emphasis_scratch_size(&d, emphasis);
        let mut scratch = vec![0u8; size_scratch as usize];
        let size = unified_size(
            &d,
            b"a",
            b"b",
            DEFAULT_CONTEXT_LEN,
            STYLE_ANSI,
            emphasis,
            &mut scratch,
        );
        let mut limit: isize = 0;
        while limit <= size {
            let mut fw = Failing_Writer {
                limit: limit as usize,
                written: 0,
                failed: false,
                writes_after: 0,
            };
            let r = write_unified(
                &mut fw,
                &d,
                b"a",
                b"b",
                DEFAULT_CONTEXT_LEN,
                STYLE_ANSI,
                emphasis,
                &mut scratch,
            );
            if limit == size {
                assert!(
                    r.is_ok() && !fw.failed,
                    "{:?}: the full size failed",
                    emphasis
                );
            } else {
                match r {
                    Ok(()) => panic!(
                        "{:?}: failing after {} of {} bytes succeeded",
                        emphasis, limit, size
                    ),
                    Err(e) => {
                        assert_eq!(
                            e.kind(),
                            std::io::ErrorKind::WriteZero,
                            "{:?}: failing after {} of {} bytes returned wrong error",
                            emphasis,
                            limit,
                            size
                        );
                    }
                }
                assert_eq!(
                    fw.writes_after, 0,
                    "{:?}: failing after {} bytes, {} more writes were tried",
                    emphasis, limit, fw.writes_after
                );
            }
            limit += 1;
        }
        ei += 1;
    }
    return;
}

#[test]
fn test_unified_random() {
    let mut rng = rng_new(0x0a17ed);
    let mut t: isize = 0;
    while t < 150 {
        let lines_a = rng_int_max(&mut rng, 60);
        let a = random_text(&mut rng, lines_a);
        let edits = rng_int_max(&mut rng, 15);
        let b = mutate_lines(&mut rng, &a, edits);
        let mut ci: usize = 0;
        while ci < HUNK_CONTEXTS.len() {
            check_unified(&a, &b, HUNK_CONTEXTS[ci], Text_Flags::EMPTY);
            ci += 1;
        }
        check_unified(
            &a,
            &b,
            3,
            Text_Flags::Ignore_All_Space.union(Text_Flags::Ignore_Case),
        );
        t += 1;
    }
    return;
}

#[test]
fn test_unified_large() {
    let mut rng = rng_new(0x0a17ed1a26e);
    let a = random_text(&mut rng, 5_000);
    let b = mutate_lines(&mut rng, &a, 300);
    check_unified(&a, &b, 3, Text_Flags::EMPTY);
    check_unified(&a, &b, 0, Text_Flags::EMPTY);
    return;
}

fn frequent_and_unique(
    rng: &mut Rng,
    length: isize,
    frequent: isize,
    unique_from: i32,
    unique_chance: isize,
) -> Vec<i32> {
    let mut s = vec![0i32; length as usize];
    let mut next_unique = unique_from;
    let mut i: usize = 0;
    while i < s.len() {
        if rng_int_max(rng, unique_chance) == 0 {
            s[i] = next_unique;
            next_unique += 1;
        } else {
            s[i] = rng_int_max(rng, frequent) as i32;
        }
        i += 1;
    }
    return s;
}

fn check_histogram_falls_back(a: &[i32], b: &[i32]) {
    let costs = [0isize, 1, 3];
    let mut ci: usize = 0;
    while ci < costs.len() {
        let max_cost = costs[ci];
        let histogram = diff_exact(
            a,
            b,
            opts_full(Algorithm::Histogram, Option_Flags::EMPTY, max_cost),
        );
        let myers = diff_exact(
            a,
            b,
            opts_full(Algorithm::Myers, Option_Flags::Prune, max_cost),
        );
        check_valid(a, b, &histogram);
        assert!(
            histogram.bits == myers.bits,
            "max_cost {}: the fallback differs from Myers with .Prune (a = {:?}, b = {:?})",
            max_cost,
            a,
            b
        );
        ci += 1;
    }
    return;
}

#[test]
fn test_histogram_exhaustive() {
    check_exhaustive(2, 7, opts_alg(Algorithm::Histogram));
    check_exhaustive(3, 5, opts_alg(Algorithm::Histogram));
    check_exhaustive(4, 4, opts_alg(Algorithm::Histogram));
    return;
}

#[test]
fn test_histogram_fallback() {
    {
        let mut a: Vec<i32> = Vec::new();
        let mut b: Vec<i32> = Vec::new();
        a.push(7);
        b.push(8);
        let mut i: isize = 0;
        while i < 70 {
            a.push(0);
            a.push(1);
            b.push((1 - (i & 1)) as i32);
            b.push((i & 1) as i32);
            i += 1;
        }
        a.push(9);
        check_histogram_falls_back(&a, &b);
    }
    let mut rng = rng_new(0x1a570a3);
    let mut t: isize = 0;
    while t < 20 {
        let extra_a = rng_int_max(&mut rng, 300);
        let a = frequent_and_unique(&mut rng, 300 + extra_a, 2, 1_000, 3);
        let extra_b = rng_int_max(&mut rng, 300);
        let b = frequent_and_unique(&mut rng, 300 + extra_b, 2, 100_000, 3);
        if !(slice_count_i32(&a, 0) > 64 && slice_count_i32(&a, 1) > 64) {
            t += 1;
            continue;
        }
        check_histogram_falls_back(&a, &b);
        t += 1;
    }
    return;
}

#[test]
fn test_histogram_one_anchor() {
    const RARE: i32 = 1_000_000;
    let mut rng = rng_new(0x0a3c4);
    let mut t: isize = 0;
    while t < 50 {
        let frequent = 1 + rng_int_max(&mut rng, 3);
        let extra = rng_int_max(&mut rng, 200);
        let chance_x = 3 + rng_int_max(&mut rng, 4);
        let x = frequent_and_unique(&mut rng, 150 * frequent + extra, frequent, 1_000, chance_x);
        let len_y = rng_int_max(&mut rng, 300);
        let chance_y = 2 + rng_int_max(&mut rng, 4);
        let y = frequent_and_unique(&mut rng, len_y, frequent, 100_000, chance_y);

        let mut too_rare = false;
        let mut f: i32 = 0;
        while f < frequent as i32 {
            if slice_count_i32(&x, f) <= 65 {
                too_rare = true;
            }
            f += 1;
        }
        if too_rare {
            t += 1;
            continue;
        }

        let i = rng_int_max(&mut rng, x.len() as isize + 1);
        let j = rng_int_max(&mut rng, y.len() as isize + 1);
        let mut a: Vec<i32> = Vec::new();
        a.extend_from_slice(&x[..i as usize]);
        a.push(RARE);
        a.extend_from_slice(&x[i as usize..]);
        let mut b: Vec<i32> = Vec::new();
        b.extend_from_slice(&y[..j as usize]);
        b.push(RARE);
        b.extend_from_slice(&y[j as usize..]);

        let flags_list = [Option_Flags::EMPTY, Option_Flags::Compact];
        let mut fi: usize = 0;
        while fi < flags_list.len() {
            let c = diff_exact(&a, &b, opts_flags(Algorithm::Histogram, flags_list[fi]));
            assert!(
                !is_deleted(&c, i) && !is_inserted(&c, j),
                "{:?}: the only anchor is not kept (a = {:?}, b = {:?})",
                flags_list[fi],
                a,
                b
            );
            fi += 1;
        }
        t += 1;
    }
    return;
}

fn join_lines(lines: &[&str]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < lines.len() {
        if i > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(lines[i].as_bytes());
        i += 1;
    }
    return out;
}

#[test]
fn test_histogram_anchors() {
    let a = join_lines(&[
        "int frobnitz(int foo)",
        "{",
        "    return foo;",
        "}",
        "",
        "int fact(int n)",
        "{",
        "    return n;",
        "}",
        "",
    ]);
    let b = join_lines(&[
        "int fib(int n)",
        "{",
        "    return n;",
        "}",
        "",
        "int frobnitz(int foo)",
        "{",
        "    return foo;",
        "}",
        "",
    ]);
    let d = diff_text(
        &a,
        &b,
        Token::Line,
        Text_Flags::EMPTY,
        opts_alg(Algorithm::Histogram),
    );
    let mut scratch: Vec<u8> = Vec::new();
    let s = unified(
        &d,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Exact,
    );
    let expected = concat_bytes(&[
        b"--- a\n",
        b"+++ b\n",
        b"@@ -1,9 +1,9 @@\n",
        b"+int fib(int n)\n",
        b"+{\n",
        b"+    return n;\n",
        b"+}\n",
        b"+\n",
        b" int frobnitz(int foo)\n",
        b" {\n",
        b"     return foo;\n",
        b" }\n",
        b"-\n",
        b"-int fact(int n)\n",
        b"-{\n",
        b"-    return n;\n",
        b"-}\n",
    ]);
    assert_eq!(s, expected, "got:\n{}", String::from_utf8_lossy(&s));

    let myers = diff_text(&a, &b, Token::Line, Text_Flags::EMPTY, Options::default());
    assert!(
        !is_deleted(&d.changes, 0),
        "Histogram did not keep the moved function"
    );
    assert!(
        is_deleted(&myers.changes, 0),
        "Myers kept the moved function, meaning this test no longer shows anything"
    );
    return;
}

fn check_prune_steps(a: &[i32], b: &[i32], algorithm: Algorithm) {
    let n = a.len() as isize;
    let m = b.len() as isize;

    let mut prefix: isize = 0;
    let mn = if n < m { n } else { m };
    while prefix < mn && a[prefix as usize] == b[prefix as usize] {
        prefix += 1;
    }
    let mut suffix: isize = 0;
    while suffix < mn - prefix && a[(n - 1 - suffix) as usize] == b[(m - 1 - suffix) as usize] {
        suffix += 1;
    }

    let mut deleted = vec![false; n as usize];
    let mut inserted = vec![false; m as usize];
    let mut kept_a: Vec<i32> = Vec::new();
    let mut kept_b: Vec<i32> = Vec::new();
    let mut index_a: Vec<isize> = Vec::new();
    let mut index_b: Vec<isize> = Vec::new();
    let mut i = prefix;
    while i < n - suffix {
        if slice_contains_i32(b, a[i as usize]) {
            kept_a.push(a[i as usize]);
            index_a.push(i);
        } else {
            deleted[i as usize] = true;
        }
        i += 1;
    }
    let mut j = prefix;
    while j < m - suffix {
        if slice_contains_i32(a, b[j as usize]) {
            kept_b.push(b[j as usize]);
            index_b.push(j);
        } else {
            inserted[j as usize] = true;
        }
        j += 1;
    }

    let kept = diff_exact(&kept_a, &kept_b, opts_alg(algorithm));
    let mut k: usize = 0;
    while k < index_a.len() {
        deleted[index_a[k] as usize] = is_deleted(&kept, k as isize);
        k += 1;
    }
    let mut k: usize = 0;
    while k < index_b.len() {
        inserted[index_b[k] as usize] = is_inserted(&kept, k as isize);
        k += 1;
    }

    let c = diff_exact(a, b, opts_flags(algorithm, Option_Flags::Prune));
    let mut i: usize = 0;
    while i < deleted.len() {
        assert_eq!(
            is_deleted(&c, i as isize),
            deleted[i],
            "{:?}: a[{}] deleted differs (a = {:?}, b = {:?})",
            algorithm,
            i,
            a,
            b
        );
        i += 1;
    }
    let mut j: usize = 0;
    while j < inserted.len() {
        assert_eq!(
            is_inserted(&c, j as isize),
            inserted[j],
            "{:?}: b[{}] inserted differs (a = {:?}, b = {:?})",
            algorithm,
            j,
            a,
            b
        );
        j += 1;
    }
    return;
}

#[test]
fn test_prune_without_frequent() {
    let mut rng = rng_new(0x9a7e);
    let algorithms = [
        Algorithm::Myers,
        Algorithm::Minimal,
        Algorithm::Histogram,
        Algorithm::Ratcliff_Obershelp,
    ];
    let mut t: isize = 0;
    while t < 200 {
        let length = 24 + rng_int_max(&mut rng, 200);
        let mut pool = vec![0i32; (3 * (length / 2)) as usize];
        let mut k: usize = 0;
        while k < pool.len() {
            pool[k] = (k / 3) as i32;
            k += 1;
        }
        rng_shuffle_i32(&mut rng, &mut pool);
        let a = pool[..length as usize].to_vec();

        let mut b: Vec<i32> = a.clone();
        let mut next: i32 = 10_000;
        let edits = rng_int_max(&mut rng, length / 4);
        let mut e: isize = 0;
        while e < edits {
            let kk = rng_int_max(&mut rng, b.len() as isize) as usize;
            let op = rng_int_max(&mut rng, 4);
            if op == 0 {
                b.remove(kk);
            } else if op == 1 {
                let x = b[kk];
                b.remove(kk);
                let pos = rng_int_max(&mut rng, b.len() as isize + 1) as usize;
                b.insert(pos, x);
            } else if op == 2 {
                b[kk] = next;
                next += 1;
            } else if op == 3 {
                b.insert(kk, next);
                next += 1;
            }
            e += 1;
        }

        let mut ai: usize = 0;
        while ai < algorithms.len() {
            check_prune_steps(&a, &b, algorithms[ai]);
            ai += 1;
        }
        t += 1;
    }
    return;
}

#[test]
fn test_prune_all_matched() {
    let mut rng = rng_new(0xa11a7c);
    let algorithms = [
        Algorithm::Myers,
        Algorithm::Minimal,
        Algorithm::Histogram,
        Algorithm::Ratcliff_Obershelp,
    ];
    let mut t: isize = 0;
    while t < 200 {
        let alphabet = 1 + rng_int_max(&mut rng, 4);
        let extra = rng_int_max(&mut rng, 400);
        let a = random_sequence(&mut rng, 50 + extra, alphabet);
        let edits = rng_int_max(&mut rng, 60);
        let b = mutate(&mut rng, &a, edits, alphabet);
        let mut all_matched = true;
        let mut x: i32 = 0;
        while x < alphabet as i32 {
            if slice_contains_i32(&a, x) != slice_contains_i32(&b, x) {
                all_matched = false;
            }
            x += 1;
        }
        if all_matched {
            let mut ai: usize = 0;
            while ai < algorithms.len() {
                check_prune_steps(&a, &b, algorithms[ai]);
                ai += 1;
            }
        }
        t += 1;
    }
    return;
}

#[test]
fn test_prune_minimal_exhaustive() {
    check_exhaustive(2, 7, opts_flags(Algorithm::Minimal, Option_Flags::Prune));
    check_exhaustive(3, 5, opts_flags(Algorithm::Minimal, Option_Flags::Prune));
    check_exhaustive(2, 7, opts_flags(Algorithm::Myers, Option_Flags::Prune));
    return;
}

#[test]
fn test_prune_edges() {
    let x = [1i32, 2, 3];
    let y = [4i32, 5];
    check_pair(&[], &[]);
    check_pair(&x, &x);
    check_pair(&x, &y);
    let c = diff_exact(&x, &y, opts_flags(Algorithm::Myers, Option_Flags::Prune));
    assert_eq!(
        stats(&c),
        Stats {
            equal: 0,
            deleted: 3,
            inserted: 2
        }
    );
    return;
}

#[test]
fn test_prune_text() {
    let mut rng = rng_new(0x9a47e47);
    let mut t: isize = 0;
    while t < 100 {
        let lines_a = rng_int_max(&mut rng, 80);
        let a = random_text(&mut rng, lines_a);
        let edits = rng_int_max(&mut rng, 20);
        let b = mutate_lines(&mut rng, &a, edits);
        check_text_matches_lines(
            &a,
            &b,
            Text_Flags::EMPTY,
            opts_flags(Algorithm::Myers, Option_Flags::Prune),
        );
        check_text_matches_lines(
            &a,
            &b,
            Text_Flags::Ignore_All_Space,
            opts_flags(Algorithm::Histogram, Option_Flags::Prune),
        );
        t += 1;
    }
    return;
}

fn code_block(rng: &mut Rng, sb: &mut String, depth: isize) {
    let n = 1 + rng_int_max(rng, 4);
    let mut i: isize = 0;
    while i < n {
        let kind = rng_int_max(rng, 6);
        if kind == 0 {
            sb.push('\n');
        } else if kind == 1 || kind == 2 {
            let mut d: isize = 0;
            while d < depth {
                sb.push('\t');
                d += 1;
            }
            let line = format!("x{}();\n", rng_int_max(rng, 4));
            sb.push_str(&line);
        } else if kind == 3 {
            if depth < 3 {
                let mut d: isize = 0;
                while d < depth {
                    sb.push('\t');
                    d += 1;
                }
                let line = format!("if (c{}) {{\n", rng_int_max(rng, 3));
                sb.push_str(&line);
                code_block(rng, sb, depth + 1);
                let mut d: isize = 0;
                while d < depth {
                    sb.push('\t');
                    d += 1;
                }
                sb.push_str("}\n");
            }
        } else if kind == 4 {
            sb.push_str("  return;\n");
        } else if kind == 5 {
            sb.push_str("    \n");
        }
        i += 1;
    }
    return;
}

fn code_function(rng: &mut Rng) -> String {
    let mut sb = String::new();
    sb.push_str("func() {\n");
    code_block(rng, &mut sb, 1);
    sb.push_str("}\n\n");
    return sb;
}

fn code_pair(rng: &mut Rng) -> (Vec<u8>, Vec<u8>) {
    let mut functions: Vec<String> = Vec::new();
    let count = 3 + rng_int_max(rng, 8);
    let mut i: isize = 0;
    while i < count {
        functions.push(code_function(rng));
        i += 1;
    }
    let mut a = String::new();
    let mut i: usize = 0;
    while i < functions.len() {
        a.push_str(&functions[i]);
        i += 1;
    }

    let edits = 1 + rng_int_max(rng, 3);
    let mut e: isize = 0;
    while e < edits {
        let op = rng_int_max(rng, 3);
        if op == 0 {
            let pos = rng_int_max(rng, functions.len() as isize + 1) as usize;
            let f = code_function(rng);
            functions.insert(pos, f);
        } else if op == 1 {
            if functions.len() > 1 {
                let pos = rng_int_max(rng, functions.len() as isize) as usize;
                functions.remove(pos);
            }
        } else if op == 2 {
            let pos = rng_int_max(rng, functions.len() as isize) as usize;
            let f = functions[pos].clone();
            functions.insert(pos, f);
        }
        e += 1;
    }
    let mut b = String::new();
    let mut i: usize = 0;
    while i < functions.len() {
        b.push_str(&functions[i]);
        i += 1;
    }
    return (a.into_bytes(), b.into_bytes());
}

fn check_indent_keeps_cost(a: &[u8], b: &[u8], algorithm: Algorithm) {
    let plain = diff_text(a, b, Token::Line, Text_Flags::EMPTY, opts_alg(algorithm));
    let d = diff_text(
        a,
        b,
        Token::Line,
        Text_Flags::EMPTY,
        opts_flags(
            algorithm,
            Option_Flags::Compact.union(Option_Flags::Indent_Heuristic),
        ),
    );
    check_spans(&d, true);
    if algorithm == Algorithm::Histogram {
        assert!(
            cost(&d.changes) <= cost(&plain.changes),
            "Histogram: the heuristic grew the diff from {} to {}",
            cost(&plain.changes),
            cost(&d.changes)
        );
    } else {
        assert_eq!(
            cost(&d.changes),
            cost(&plain.changes),
            "{:?}: the heuristic changed the cost from {} to {}",
            algorithm,
            cost(&plain.changes),
            cost(&d.changes)
        );
    }
    return;
}

fn check_indent_changes_nothing(a: &[u8], b: &[u8], opts: Options) {
    let plain = diff_text(a, b, Token::Line, Text_Flags::EMPTY, opts);
    let with_heuristic = diff_text(
        a,
        b,
        Token::Line,
        Text_Flags::EMPTY,
        Options {
            algorithm: opts.algorithm,
            flags: opts.flags.union(Option_Flags::Indent_Heuristic),
            max_cost: opts.max_cost,
        },
    );
    assert!(
        with_heuristic.changes.bits == plain.changes.bits,
        "{:?}: the heuristic moved a group (a = {:?}, b = {:?})",
        opts,
        a,
        b
    );
    return;
}

#[test]
fn test_indent_keeps_cost() {
    let mut rng = rng_new(0x1d3e);
    let algorithms = [
        Algorithm::Myers,
        Algorithm::Minimal,
        Algorithm::Histogram,
        Algorithm::Ratcliff_Obershelp,
    ];
    let mut t: isize = 0;
    while t < 100 {
        let (a, b) = code_pair(&mut rng);
        let mut ai: usize = 0;
        while ai < algorithms.len() {
            check_indent_keeps_cost(&a, &b, algorithms[ai]);
            ai += 1;
        }
        t += 1;
    }
    return;
}

fn uniform_text(tokens: &[i32], indent: &str) -> Vec<u8> {
    let mut sb = String::new();
    sb.push_str(indent);
    sb.push_str("first\n");
    let mut i: usize = 0;
    while i < tokens.len() {
        sb.push_str(indent);
        let ch = (b'a' as i32 + tokens[i]) as u8 as char;
        sb.push(ch);
        sb.push('\n');
        i += 1;
    }
    sb.push_str(indent);
    sb.push_str("last\n");
    return sb.into_bytes();
}

#[test]
fn test_indent_uniform() {
    let mut rng = rng_new(0x01d3_e0a1);
    let indents = ["", "\t", "    "];
    let algorithms = [
        Algorithm::Myers,
        Algorithm::Minimal,
        Algorithm::Histogram,
        Algorithm::Ratcliff_Obershelp,
    ];
    let mut t: isize = 0;
    while t < 200 {
        let ii = rng_int_max(&mut rng, indents.len() as isize) as usize;
        let indent = indents[ii];
        let alphabet = 1 + rng_int_max(&mut rng, 4);
        let len_x = rng_int_max(&mut rng, 60);
        let x = random_sequence(&mut rng, len_x, alphabet);
        let edits = rng_int_max(&mut rng, 15);
        let y = mutate(&mut rng, &x, edits, alphabet);
        let a = uniform_text(&x, indent);
        let b = uniform_text(&y, indent);
        let mut ai: usize = 0;
        while ai < algorithms.len() {
            let flag_sets = [
                Option_Flags::Compact,
                Option_Flags::Prune.union(Option_Flags::Compact),
            ];
            let mut fi: usize = 0;
            while fi < flag_sets.len() {
                check_indent_changes_nothing(&a, &b, opts_flags(algorithms[ai], flag_sets[fi]));
                fi += 1;
            }
            ai += 1;
        }
        t += 1;
    }
    return;
}

#[test]
fn test_indent_matches_git() {
    let a = b"func() {\n\treturn;\n\n\tx1();\n}\n\nfunc() {\n\treturn;\n\n\tx2();\n}\n\nfunc() {\n\n    \n    \n    \n}\n\nfunc() {\n\tx3();\n\tx1();\n}\n\nfunc() {\n\treturn;\n\n}\n\n";
    let b = b"func() {\n\treturn;\n\n\tx2();\n}\n\nfunc() {\n\tx3();\n\tx1();\n}\n\nfunc() {\n\treturn;\n\n}\n\n";
    let d = diff_text(
        a,
        b,
        Token::Line,
        Text_Flags::EMPTY,
        opts_flags(
            Algorithm::Myers,
            Option_Flags::Prune
                .union(Option_Flags::Compact)
                .union(Option_Flags::Indent_Heuristic),
        ),
    );
    let mut scratch: Vec<u8> = Vec::new();
    let s = unified(
        &d,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch,
        Sizing::Exact,
    );
    let expected = concat_bytes(&[
        b"--- a\n",
        b"+++ b\n",
        b"@@ -1,20 +1,7 @@\n",
        b"-func() {\n",
        b"-\treturn;\n",
        b"-\n",
        b"-\tx1();\n",
        b"-}\n",
        b"-\n",
        b" func() {\n",
        b" \treturn;\n",
        b" \n",
        b" \tx2();\n",
        b"-}\n",
        b"-\n",
        b"-func() {\n",
        b"-\n",
        b"-    \n",
        b"-    \n",
        b"-    \n",
        b" }\n",
        b" \n",
        b" func() {\n",
    ]);
    assert_eq!(
        s,
        expected,
        "got:\n{}\nexpected:\n{}",
        String::from_utf8_lossy(&s),
        String::from_utf8_lossy(&expected)
    );

    let plain = diff_text(
        a,
        b,
        Token::Line,
        Text_Flags::EMPTY,
        opts_flags(
            Algorithm::Myers,
            Option_Flags::Prune.union(Option_Flags::Compact),
        ),
    );
    let mut scratch2: Vec<u8> = Vec::new();
    let plain_s = unified(
        &plain,
        b"a",
        b"b",
        DEFAULT_CONTEXT_LEN,
        STYLE_NONE,
        Emphasis::None,
        &mut scratch2,
        Sizing::Exact,
    );
    assert!(
        plain_s != expected,
        "the heuristic made no difference, meaning this test shows nothing"
    );
    return;
}

#[test]
fn test_indent_scratch_alignment() {
    let mut rng = rng_new(0x1d3e_5c2a);
    let (a, b) = code_pair(&mut rng);
    let opts = opts_flags(
        Algorithm::Myers,
        Option_Flags::Prune
            .union(Option_Flags::Compact)
            .union(Option_Flags::Indent_Heuristic),
    );
    let n = token_count(&a, Token::Line);
    let m = token_count(&b, Token::Line);
    let size = scratch_size_text(n, m, opts);
    let mut buf = vec![0u8; size as usize + 16];
    let expected = diff_text(&a, &b, Token::Line, Text_Flags::EMPTY, opts);
    let mut offset: usize = 0;
    while offset < 16 {
        let c = changes_make(n, m);
        let d = diff_text_buffer(
            &a,
            &b,
            c,
            &mut buf[offset..offset + size as usize],
            Token::Line,
            Text_Flags::EMPTY,
            opts,
        );
        assert_eq!(
            d.changes.bits, expected.changes.bits,
            "offset {} differs",
            offset
        );
        offset += 1;
    }
    return;
}

fn ids_of<T: Eq + std::hash::Hash>(a: &[T], b: &[T]) -> (Vec<i32>, Vec<i32>, isize) {
    let mut seen: HashMap<&T, i32> = HashMap::new();
    let mut ia = vec![0i32; a.len()];
    let mut ib = vec![0i32; b.len()];
    let mut k: usize = 0;
    while k < a.len() {
        let x = &a[k];
        let id: i32;
        match seen.get(x) {
            Some(v) => id = *v,
            None => {
                id = seen.len() as i32;
                seen.insert(x, id);
            }
        }
        ia[k] = id;
        k += 1;
    }
    let mut k: usize = 0;
    while k < b.len() {
        let x = &b[k];
        let id: i32;
        match seen.get(x) {
            Some(v) => id = *v,
            None => {
                id = seen.len() as i32;
                seen.insert(x, id);
            }
        }
        ib[k] = id;
        k += 1;
    }
    let count = seen.len() as isize;
    return (ia, ib, count);
}

fn check_matches_interned<T: Eq + std::hash::Hash>(a: &[T], b: &[T], c: &Changes, opts: Options) {
    let (ia, ib, id_count) = ids_of(a, b);
    check_valid(&ia, &ib, c);
    let expected = diff_interned(&ia, &ib, id_count, opts);
    assert!(
        c.bits == expected.bits,
        "{:?}: result differs from diffing the interned IDs",
        opts
    );
    return;
}

const WORDS: [&str; 10] = [
    "the", "quick", "brown", "fox", "jumps", "over", "lazy", "dog", "", "fox\0",
];

fn random_words(rng: &mut Rng, length: isize, vocabulary: isize) -> Vec<&'static str> {
    let mut s: Vec<&'static str> = Vec::new();
    let v = if vocabulary < WORDS.len() as isize {
        vocabulary
    } else {
        WORDS.len() as isize
    };
    let mut i: isize = 0;
    while i < length {
        let k = rng_int_max(rng, v) as usize;
        s.push(WORDS[k]);
        i += 1;
    }
    return s;
}

struct Folded {
    equals: isize,
    hashes: isize,
}

fn folded_equal(x: &&str, y: &&str, user_data: &mut Folded) -> bool {
    user_data.equals += 1;
    return x.eq_ignore_ascii_case(y);
}

fn folded_hash(x: &&str, user_data: &mut Folded) -> u64 {
    user_data.hashes += 1;
    let mut h: u64 = 14695981039346656037;
    let bytes = x.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        h = (h ^ ((bytes[i] | 0x20) as u64)).wrapping_mul(1099511628211);
        i += 1;
    }
    return h;
}

fn constant_hash(_x: &&str, _user_data: &mut ()) -> u64 {
    return 7;
}

fn string_equal(x: &&str, y: &&str, _user_data: &mut ()) -> bool {
    return *x == *y;
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Gen_Token {
    kind: u8,
    text: &'static str,
    line: i32,
}

#[test]
fn test_generic_ints() {
    let mut rng = rng_new(0x6e1c_1475);
    let pair = pair_options();
    let mut t: isize = 0;
    while t < 100 {
        let alphabet = 1 + rng_int_max(&mut rng, 12);
        let len_a = rng_int_max(&mut rng, 200);
        let a32 = random_sequence(&mut rng, len_a, alphabet);
        let edits = rng_int_max(&mut rng, 40);
        let b32 = mutate(&mut rng, &a32, edits, alphabet);
        let mut a = vec![0i64; a32.len()];
        let mut b = vec![0i64; b32.len()];
        let mut k: usize = 0;
        while k < a32.len() {
            a[k] = (a32[k] as i64) * 1_000_003 - 500;
            k += 1;
        }
        let mut k: usize = 0;
        while k < b32.len() {
            b[k] = (b32[k] as i64) * 1_000_003 - 500;
            k += 1;
        }
        let mut oi: usize = 0;
        while oi < pair.len() {
            let opts = pair[oi];
            let c = diff(&a, &b, opts);
            check_matches_interned(&a, &b, &c, opts);
            oi += 1;
        }
        t += 1;
    }
    return;
}

#[test]
fn test_generic_strings() {
    let mut rng = rng_new(0x06e1_c57a);
    let mut t: isize = 0;
    while t < 100 {
        let vocabulary = 1 + rng_int_max(&mut rng, WORDS.len() as isize);
        let len_a = rng_int_max(&mut rng, 150);
        let a = random_words(&mut rng, len_a, vocabulary);
        let len_b = rng_int_max(&mut rng, 150);
        let b = random_words(&mut rng, len_b, vocabulary);
        let c = diff(&a, &b, Options::default());
        check_matches_interned(&a, &b, &c, Options::default());
        t += 1;
    }
    return;
}

#[test]
fn test_generic_structs() {
    let a = [
        Gen_Token {
            kind: 1,
            text: "x",
            line: 1,
        },
        Gen_Token {
            kind: 2,
            text: "y",
            line: 1,
        },
        Gen_Token {
            kind: 1,
            text: "x",
            line: 2,
        },
        Gen_Token {
            kind: 3,
            text: "",
            line: 0,
        },
        Gen_Token {
            kind: 2,
            text: "y",
            line: 1,
        },
    ];
    let b = [
        Gen_Token {
            kind: 2,
            text: "y",
            line: 1,
        },
        Gen_Token {
            kind: 1,
            text: "x",
            line: 1,
        },
        Gen_Token {
            kind: 3,
            text: "",
            line: 0,
        },
        Gen_Token {
            kind: 1,
            text: "z",
            line: 1,
        },
        Gen_Token {
            kind: 2,
            text: "y",
            line: 1,
        },
    ];
    let c = diff(&a, &b, Options::default());
    check_matches_interned(&a, &b, &c, Options::default());
    return;
}

#[test]
fn test_generic_empty() {
    let x = ["a", "b"];
    let empty: [&str; 0] = [];
    let c = diff(&empty, &empty, Options::default());
    assert_eq!(stats(&c), Stats::default());
    let c_insert = diff(&empty, &x, Options::default());
    assert_eq!(
        stats(&c_insert),
        Stats {
            equal: 0,
            deleted: 0,
            inserted: 2
        }
    );
    let c_delete = diff(&x, &empty, Options::default());
    assert_eq!(
        stats(&c_delete),
        Stats {
            equal: 0,
            deleted: 2,
            inserted: 0
        }
    );
    return;
}

#[test]
fn test_diff_by_custom_equality() {
    let a = ["Hello", "World", "foo", "BAR", "baz"];
    let b = ["hello", "world", "FOO", "qux", "bar", "Baz"];
    let mut folded = Folded {
        equals: 0,
        hashes: 0,
    };
    let c = diff_by(
        &a,
        &b,
        folded_equal,
        folded_hash,
        &mut folded,
        Options::default(),
    );
    assert_eq!(folded.hashes, a.len() as isize + b.len() as isize);
    assert!(
        folded.equals > 0,
        "equal was never called through user_data"
    );

    let mut lower_a: Vec<String> = Vec::new();
    let mut k: usize = 0;
    while k < a.len() {
        lower_a.push(a[k].to_ascii_lowercase());
        k += 1;
    }
    let mut lower_b: Vec<String> = Vec::new();
    let mut k: usize = 0;
    while k < b.len() {
        lower_b.push(b[k].to_ascii_lowercase());
        k += 1;
    }
    let expected = diff(&lower_a, &lower_b, Options::default());
    assert!(
        c.bits == expected.bits,
        "case-insensitive diff differs from diffing the lowered strings"
    );
    assert_eq!(
        stats(&c),
        Stats {
            equal: 5,
            deleted: 0,
            inserted: 1
        }
    );
    return;
}

#[test]
fn test_diff_by_hash_collisions() {
    let mut rng = rng_new(0x6e1c_c011);
    let mut t: isize = 0;
    while t < 50 {
        let len_a = rng_int_max(&mut rng, 80);
        let a = random_words(&mut rng, len_a, WORDS.len() as isize);
        let len_b = rng_int_max(&mut rng, 80);
        let b = random_words(&mut rng, len_b, WORDS.len() as isize);
        let mut unit = ();
        let c = diff_by(
            &a,
            &b,
            string_equal,
            constant_hash,
            &mut unit,
            Options::default(),
        );
        check_matches_interned(&a, &b, &c, Options::default());
        t += 1;
    }
    return;
}

#[test]
fn test_allocations() {
    // Rust ownership drops scratch and keeps only the owned bits.
    let a = ["a", "b", "c", "d"];
    let b = ["a", "c", "d", "e"];
    let c = diff(&a, &b, Options::default());
    assert_eq!(c.bits.len() as isize, changes_size(4, 4));
    assert_eq!(
        stats(&c),
        Stats {
            equal: 3,
            deleted: 1,
            inserted: 1
        }
    );
    return;
}

#[test]
fn test_allocation_failure() {
    let a = ["a", "b"];
    let b = ["b", "c"];
    let c = diff(&a, &b, Options::default());
    assert_eq!(c.bits.len() as isize, changes_size(2, 2));
    assert_eq!(
        stats(&c),
        Stats {
            equal: 1,
            deleted: 1,
            inserted: 1
        }
    );
    return;
}

#[test]
fn test_single_arena() {
    let mut rng = rng_new(0x5a1e4a);
    let a = random_words(&mut rng, 500, WORDS.len() as isize);
    let b = random_words(&mut rng, 450, WORDS.len() as isize);
    let opts = Options::default();
    let n = a.len() as isize;
    let m = b.len() as isize;
    let mut c = changes_make(n, m);
    let mut scratch = vec![0u8; scratch_size(n, m, opts) as usize];
    diff_buffer(&a, &b, &mut c, &mut scratch, opts);
    check_matches_interned(&a, &b, &c, opts);
    return;
}

#[test]
fn test_generic_scratch_alignment() {
    let mut rng = rng_new(0x5c2a_6e1c);
    let a = random_words(&mut rng, 300, WORDS.len() as isize);
    let b = random_words(&mut rng, 320, WORDS.len() as isize);
    let opts = Options::default();
    let size = scratch_size(a.len() as isize, b.len() as isize, opts);
    let mut buf = vec![0u8; size as usize + 16];
    let mut offset: usize = 0;
    while offset < 16 {
        let mut c = changes_make(a.len() as isize, b.len() as isize);
        diff_buffer(
            &a,
            &b,
            &mut c,
            &mut buf[offset..offset + size as usize],
            opts,
        );
        check_matches_interned(&a, &b, &c, opts);
        offset += 1;
    }
    return;
}

fn reference_longest_block(
    a: &[i32],
    b: &[i32],
    a_lo: isize,
    a_hi: isize,
    b_lo: isize,
    b_hi: isize,
) -> (isize, isize, isize) {
    let mut i: isize = 0;
    let mut j: isize = 0;
    let mut k: isize = 0;
    let mut x = a_lo;
    while x < a_hi {
        let mut y = b_lo;
        while y < b_hi {
            let mut length: isize = 0;
            while x + length < a_hi
                && y + length < b_hi
                && a[(x + length) as usize] == b[(y + length) as usize]
            {
                length += 1;
            }
            if length > k {
                i = x;
                j = y;
                k = length;
            }
            y += 1;
        }
        x += 1;
    }
    return (i, j, k);
}

fn reference_ratcliff_obershelp(
    a: &[i32],
    b: &[i32],
    deleted: &mut [bool],
    inserted: &mut [bool],
    a_lo: isize,
    a_hi: isize,
    b_lo: isize,
    b_hi: isize,
) {
    let (i, j, k) = reference_longest_block(a, b, a_lo, a_hi, b_lo, b_hi);
    if k == 0 {
        let mut x = a_lo;
        while x < a_hi {
            deleted[x as usize] = true;
            x += 1;
        }
        let mut y = b_lo;
        while y < b_hi {
            inserted[y as usize] = true;
            y += 1;
        }
        return;
    }
    reference_ratcliff_obershelp(a, b, deleted, inserted, a_lo, i, b_lo, j);
    reference_ratcliff_obershelp(a, b, deleted, inserted, i + k, a_hi, j + k, b_hi);
    return;
}

fn check_ro_matches_reference(a: &[i32], b: &[i32]) {
    let mut deleted = vec![false; a.len()];
    let mut inserted = vec![false; b.len()];
    reference_ratcliff_obershelp(
        a,
        b,
        &mut deleted,
        &mut inserted,
        0,
        a.len() as isize,
        0,
        b.len() as isize,
    );
    let c = diff_exact(
        a,
        b,
        opts_full(
            Algorithm::Ratcliff_Obershelp,
            Option_Flags::EMPTY,
            1isize << 30,
        ),
    );
    let mut x: usize = 0;
    while x < a.len() {
        assert_eq!(
            is_deleted(&c, x as isize),
            deleted[x],
            "a[{}]: deleted differs (a = {:?}, b = {:?})",
            x,
            a,
            b
        );
        x += 1;
    }
    let mut y: usize = 0;
    while y < b.len() {
        assert_eq!(
            is_inserted(&c, y as isize),
            inserted[y],
            "b[{}]: inserted differs (a = {:?}, b = {:?})",
            y,
            a,
            b
        );
        y += 1;
    }
    return;
}

fn check_longest_run(a: &[i32], b: &[i32]) {
    let (_li, _lj, longest) =
        reference_longest_block(a, b, 0, a.len() as isize, 0, b.len() as isize);
    let c = diff_exact(
        a,
        b,
        opts_full(
            Algorithm::Ratcliff_Obershelp,
            Option_Flags::EMPTY,
            1isize << 30,
        ),
    );
    let mut run: isize = 0;
    let mut it = edit_iterator_make(&c);
    loop {
        let (e, ok) = edit_iterate(&mut it);
        if !ok {
            break;
        }
        if e.op == Op::Equal {
            let len = e.a_hi - e.a_lo;
            if len > run {
                run = len;
            }
        }
    }
    assert_eq!(
        run, longest,
        "longest equal run {}, longest common block {} (a = {:?}, b = {:?})",
        run, longest, a, b
    );
    return;
}

#[test]
fn test_ratcliff_obershelp_matches_reference() {
    let mut rng = rng_new(0x20_5eed);
    let mut t: isize = 0;
    while t < 300 {
        let alphabet = 1 + rng_int_max(&mut rng, 8);
        let len_a = rng_int_max(&mut rng, 60);
        let a = random_sequence(&mut rng, len_a, alphabet);
        let edits = rng_int_max(&mut rng, 20);
        let b = mutate(&mut rng, &a, edits, alphabet);
        check_ro_matches_reference(&a, &b);
        check_longest_run(&a, &b);
        t += 1;
    }
    let mut t: isize = 0;
    while t < 100 {
        let alphabet = 1 + rng_int_max(&mut rng, 4);
        let len_a = rng_int_max(&mut rng, 40);
        let a = random_sequence(&mut rng, len_a, alphabet);
        let len_b = rng_int_max(&mut rng, 40);
        let b = random_sequence(&mut rng, len_b, alphabet);
        check_ro_matches_reference(&a, &b);
        check_longest_run(&a, &b);
        t += 1;
    }
    return;
}

#[test]
fn test_ratcliff_obershelp_exhaustive() {
    check_exhaustive(2, 7, opts_alg(Algorithm::Ratcliff_Obershelp));
    check_exhaustive(3, 5, opts_alg(Algorithm::Ratcliff_Obershelp));
    return;
}

#[test]
fn test_ratcliff_obershelp_prefers_blocks() {
    let a = [1i32, 2, 3, 4, 5, 6, 24, 25, 26];
    let b = [24i32, 25, 26, 1, 11, 2, 12, 3, 13, 4, 14, 5, 15, 6, 16];
    let ro = diff_exact(&a, &b, opts_alg(Algorithm::Ratcliff_Obershelp));
    let myers = diff_exact(&a, &b, opts_alg(Algorithm::Myers));
    assert_eq!(stats(&ro).equal, 3);
    assert_eq!(stats(&myers).equal, 6);
    return;
}

#[test]
fn test_ratcliff_obershelp_budget() {
    const REPEATED: i32 = 99;
    let mut rng = rng_new(0x20_b0d6);
    let mut differs = false;
    let mut t: isize = 0;
    while t < 50 {
        let base = random_sequence(&mut rng, 30, 6);
        let changed = mutate(&mut rng, &base, 8, 6);
        let mut a: Vec<i32> = base.clone();
        let mut b: Vec<i32> = changed.clone();
        let mut r: usize = 0;
        while r < 20 {
            a.push(REPEATED);
            b.push(REPEATED);
            r += 1;
        }
        let budgeted = diff_exact(
            &a,
            &b,
            opts_full(Algorithm::Ratcliff_Obershelp, Option_Flags::EMPTY, 1),
        );
        let unlimited = diff_exact(
            &a,
            &b,
            opts_full(
                Algorithm::Ratcliff_Obershelp,
                Option_Flags::EMPTY,
                1isize << 30,
            ),
        );
        let myers = diff_exact(&a, &b, opts_full(Algorithm::Myers, Option_Flags::EMPTY, 1));
        let maxed = diff_exact(
            &a,
            &b,
            opts_full(
                Algorithm::Ratcliff_Obershelp,
                Option_Flags::EMPTY,
                isize::MAX,
            ),
        );
        check_valid(&a, &b, &budgeted);
        assert!(
            budgeted.bits == myers.bits,
            "running out of budget did not hand the diff to Myers"
        );
        assert!(
            maxed.bits == unlimited.bits,
            "a cost of max(int) did not mean no limit"
        );
        if unlimited.bits != myers.bits {
            differs = true;
        }
        t += 1;
    }
    assert!(
        differs,
        "without a budget every result was the same, meaning this test shows nothing"
    );
    return;
}

#[test]
fn test_ratcliff_obershelp_budget_after_split() {
    let a = [1i32, 2, 1, 2, 100, 101, 102, 103, 3, 4, 3, 4];
    let b = [2i32, 1, 2, 1, 100, 101, 102, 103, 4, 3, 4, 3];
    let budgeted = diff_exact(
        &a,
        &b,
        opts_full(Algorithm::Ratcliff_Obershelp, Option_Flags::EMPTY, 1),
    );
    check_valid(&a, &b, &budgeted);
    return;
}

fn reference_frequent(b: &[i32]) -> HashMap<i32, bool> {
    let mut count: HashMap<i32, isize> = HashMap::new();
    let mut y: usize = 0;
    while y < b.len() {
        let key = b[y];
        let prev = match count.get(&key) {
            Some(v) => *v,
            None => 0,
        };
        count.insert(key, prev + 1);
        y += 1;
    }
    let mut frequent: HashMap<i32, bool> = HashMap::new();
    let mut it: usize = 0;
    let keys: Vec<i32> = Vec::new();
    let _ = keys;
    // Collect by scanning b's distinct values without iterator adapters.
    let mut seen: Vec<i32> = Vec::new();
    let mut i: usize = 0;
    while i < b.len() {
        let key = b[i];
        if !slice_contains_i32(&seen, key) {
            seen.push(key);
        }
        i += 1;
    }
    while it < seen.len() {
        let key = seen[it];
        let c = match count.get(&key) {
            Some(v) => *v,
            None => 0,
        };
        if c > 64 {
            frequent.insert(key, true);
        }
        it += 1;
    }
    return frequent;
}

fn map_is_frequent(map: &HashMap<i32, bool>, key: i32) -> bool {
    match map.get(&key) {
        Some(v) => return *v,
        None => return false,
    }
}

fn ro_run_at(x: isize, y: isize, a_lo: isize, b_lo: isize, w: isize) -> usize {
    return ((x - a_lo + 1) * w + (y - b_lo + 1)) as usize;
}

fn reference_ratcliff_obershelp_frequent(
    a: &[i32],
    b: &[i32],
    deleted: &mut [bool],
    inserted: &mut [bool],
    a_lo: isize,
    a_hi: isize,
    b_lo: isize,
    b_hi: isize,
    frequent: &HashMap<i32, bool>,
    id_count: isize,
) {
    if a_lo == a_hi || b_lo == b_hi {
        let mut x = a_lo;
        while x < a_hi {
            deleted[x as usize] = true;
            x += 1;
        }
        let mut y = b_lo;
        while y < b_hi {
            inserted[y as usize] = true;
            y += 1;
        }
        return;
    }

    // `run[x][y]`: the length of the run ending at `a[x]` and `b[y]` that started on a token that is not frequent.
    let w = b_hi - b_lo + 1;
    let mut run = vec![0isize; ((a_hi - a_lo + 1) * w) as usize];
    let mut frequent_in_common = false;
    let mut i: isize = 0;
    let mut j: isize = 0;
    let mut k: isize = 0;
    let mut x = a_lo;
    while x < a_hi {
        let mut y = b_lo;
        while y < b_hi {
            if a[x as usize] != b[y as usize] {
                y += 1;
                continue;
            }
            let before = run[ro_run_at(x - 1, y - 1, a_lo, b_lo, w)];
            if map_is_frequent(frequent, a[x as usize]) {
                frequent_in_common = true;
                if before == 0 {
                    y += 1;
                    continue;
                }
            }
            let r = before + 1;
            run[ro_run_at(x, y, a_lo, b_lo, w)] = r;
            if r > k {
                i = x - r + 1;
                j = y - r + 1;
                k = r;
            }
            y += 1;
        }
        x += 1;
    }

    if k == 0 {
        if frequent_in_common {
            let c = diff_interned(
                &a[a_lo as usize..a_hi as usize],
                &b[b_lo as usize..b_hi as usize],
                id_count,
                opts_full(Algorithm::Myers, Option_Flags::EMPTY, 1isize << 30),
            );
            let mut x = a_lo;
            while x < a_hi {
                deleted[x as usize] = is_deleted(&c, x - a_lo);
                x += 1;
            }
            let mut y = b_lo;
            while y < b_hi {
                inserted[y as usize] = is_inserted(&c, y - b_lo);
                y += 1;
            }
            return;
        }
        let mut x = a_lo;
        while x < a_hi {
            deleted[x as usize] = true;
            x += 1;
        }
        let mut y = b_lo;
        while y < b_hi {
            inserted[y as usize] = true;
            y += 1;
        }
        return;
    }

    while i > a_lo && j > b_lo && a[(i - 1) as usize] == b[(j - 1) as usize] {
        i -= 1;
        j -= 1;
        k += 1;
    }
    reference_ratcliff_obershelp_frequent(
        a, b, deleted, inserted, a_lo, i, b_lo, j, frequent, id_count,
    );
    reference_ratcliff_obershelp_frequent(
        a,
        b,
        deleted,
        inserted,
        i + k,
        a_hi,
        j + k,
        b_hi,
        frequent,
        id_count,
    );
    return;
}

fn frequent_and_rare(rng: &mut Rng, length: isize) -> Vec<i32> {
    let mut s = vec![0i32; length as usize];
    let mut i: usize = 0;
    while i < s.len() {
        if rng_int_max(rng, 4) < 3 {
            s[i] = rng_int_max(rng, 3) as i32;
        } else {
            s[i] = (100 + rng_int_max(rng, 300)) as i32;
        }
        i += 1;
    }
    return s;
}

#[test]
fn test_ratcliff_obershelp_frequent_matches_reference() {
    let mut rng = rng_new(0x20_f4e0);
    let mut checked: isize = 0;
    let mut t: isize = 0;
    while t < 40 {
        let extra = rng_int_max(&mut rng, 100);
        let a = frequent_and_rare(&mut rng, 260 + extra);
        let edits = rng_int_max(&mut rng, 40);
        let b = mutate(&mut rng, &a, edits, 3);
        let frequent = reference_frequent(&b);
        let mut deleted = vec![false; a.len()];
        let mut inserted = vec![false; b.len()];
        reference_ratcliff_obershelp_frequent(
            &a,
            &b,
            &mut deleted,
            &mut inserted,
            0,
            a.len() as isize,
            0,
            b.len() as isize,
            &frequent,
            id_count_of(&a, &b),
        );

        let c = diff_exact(
            &a,
            &b,
            opts_full(
                Algorithm::Ratcliff_Obershelp,
                Option_Flags::EMPTY,
                1isize << 30,
            ),
        );
        check_valid(&a, &b, &c);
        let mut x: usize = 0;
        while x < a.len() {
            assert_eq!(
                is_deleted(&c, x as isize),
                deleted[x],
                "a[{}]: deleted differs",
                x
            );
            x += 1;
        }
        let mut y: usize = 0;
        while y < b.len() {
            assert_eq!(
                is_inserted(&c, y as isize),
                inserted[y],
                "b[{}]: inserted differs",
                y
            );
            y += 1;
        }
        if !frequent.is_empty() {
            checked += 1;
        }
        t += 1;
    }
    assert!(
        checked > 0,
        "no input had frequent tokens, meaning this test shows nothing"
    );
    return;
}

#[test]
fn test_ratcliff_obershelp_only_frequent() {
    let mut a = vec![0i32; 300];
    let mut b = vec![0i32; 300];
    let mut i: usize = 0;
    while i < 300 {
        a[i] = (1000 + i) as i32;
        b[i] = (2000 + i) as i32;
        i += 1;
    }
    let mut i: usize = 0;
    while i < 300 {
        a[i] = 7;
        b[i] = 7;
        i += 3;
    }
    let c = diff_exact(&a, &b, opts_alg(Algorithm::Ratcliff_Obershelp));
    check_valid(&a, &b, &c);
    assert_eq!(stats(&c).equal, 100);
    return;
}

#[test]
fn test_ratcliff_obershelp_frequent_runs_count() {
    const RARE: i32 = 500;
    let mut a: Vec<i32> = Vec::new();
    let mut b: Vec<i32> = Vec::new();
    a.push(RARE);
    a.push(RARE + 1);
    b.push(RARE + 1);
    let mut k: isize = 0;
    while k < 300 {
        a.push((k % 3) as i32);
        b.push((k % 3) as i32);
        k += 1;
    }
    b.push(RARE);
    let c = diff_exact(&a, &b, opts_alg(Algorithm::Ratcliff_Obershelp));
    check_valid(&a, &b, &c);
    assert_eq!(stats(&c).equal, 301);
    return;
}
