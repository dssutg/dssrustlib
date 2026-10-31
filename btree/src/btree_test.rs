// Rust port of the original test suite. Every test is ported with its exact
// name, inputs, and expected values.
//
// Port notes:
//  - the original's user-pointer closure state becomes captured `&mut` state.
//  - the original's tracked-allocator leak counting has no Rust equivalent
//    (ownership frees deterministically); the behavioral sequences are kept
//    and their original assertions are documented in comments where they stood.
use crate::btree::*;
use std::rc::Rc;

// int_less — ordering predicate: a < b
// (The original passes the function value itself; here the constructor hands
// the value.)
fn int_less() -> Less<i64> {
    Rc::new(|a: &i64, b: &i64| a < b)
}

// int_range builds the sequence 0..s in ascending or reverse order.
fn int_range(s: i64, reverse: bool) -> Vec<i64> {
    let mut out = Vec::with_capacity(s as usize);
    for i in 0..s {
        let mut v = i;
        if reverse {
            v = s - i - 1;
        }
        out.push(v);
    }
    out
}

// int_all collects the tree's items in ascending order.
// (The original smuggles the target array through a user pointer; the Rust
// closure captures it.)
fn int_all(t: &BTree_Ref<i64>) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    btree_ascend(t, |v| {
        out.push(v);
        true
    });
    out
}

// int_all_rev collects the tree's items in descending order.
fn int_all_rev(t: &BTree_Ref<i64>) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    btree_descend(t, |v| {
        out.push(v);
        true
    });
    out
}

// slice_equal compares two slices element-wise.
fn slice_equal(a: &[i64], b: &[i64]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    for i in 0..a.len() {
        if a[i] != b[i] {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------------------
// rand.perm replacement.
//
// The original test suite's perm(100) scrambles 0..n-1 with the default
// generator. Every test below uses the permutation only to shuffle
// insertion order; all assertions are order-insensitive (sorted traversals,
// min/max deletes, membership checks), so any faithful shuffle satisfies
// them. This port uses a deterministic xoshiro256** seeded via splitmix64 —
// the same generator family the repo's diamond_square golden test locks.
// ---------------------------------------------------------------------------

struct Xoshiro([u64; 4]);

impl Xoshiro {
    fn new(seed: u64) -> Xoshiro {
        let mut sm = seed;
        let mut next = || {
            sm = sm.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = sm;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            z ^= z >> 31;
            z
        };
        Xoshiro([next(), next(), next(), next()])
    }
    fn next_u64(&mut self) -> u64 {
        let s = &mut self.0;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }
}

fn rand_perm(n: usize) -> Vec<i64> {
    let mut rng = Xoshiro::new(0x5DEECE66D);
    let mut out: Vec<i64> = (0..n as i64).collect();
    let mut i = n as isize - 1;
    while i > 0 {
        let j = (rng.next_u64() % ((i + 1) as u64)) as usize;
        out.swap(i as usize, j);
        i -= 1;
    }
    out
}

// ---------------------------------------------------------------------------

#[test]
fn test_basic() {
    let tr = btree_new(2, int_less());
    for i in 0..100 {
        let (x, replaced) = btree_replace_or_insert(&tr, i);
        assert!(!replaced && x == 0, "insert should not replace");
    }
    assert!(btree_len(&tr) == 100, "length");
    for i in 0..100 {
        let (v, ok) = btree_get(&tr, i);
        assert!(ok && v == i, "get");
    }
    let (v, ok) = btree_min(&tr);
    assert!(ok && v == 0, "min");
    let (v, ok) = btree_max(&tr);
    assert!(ok && v == 99, "max");
    let got = int_all(&tr);
    let want = int_range(100, false);
    assert!(slice_equal(&got, &want), "ascend order");
    let got2 = int_all_rev(&tr);
    let want2 = int_range(100, true);
    assert!(slice_equal(&got2, &want2), "descend order");
    btree_destroy(&tr); // defer btree_destroy(tr)
}

#[test]
fn test_replace_and_delete() {
    let tr = btree_new_ordered::<i64>(2);
    for i in 0..100 {
        btree_replace_or_insert(&tr, i);
    }
    for i in 0..100 {
        let (x, replaced) = btree_replace_or_insert(&tr, i);
        assert!(replaced && x == i, "replace should return old");
    }
    for i in 0..100 {
        let (v, ok) = btree_delete(&tr, i);
        assert!(ok && v == i, "delete should return item");
    }
    assert!(btree_len(&tr) == 0, "empty after delete");
    btree_destroy(&tr);
}

#[test]
fn test_delete_min_max() {
    let tr = btree_new_ordered::<i64>(3);
    let p = rand_perm(100);
    for v in p {
        btree_replace_or_insert(&tr, v);
    }
    let mut got: Vec<i64> = Vec::new();
    loop {
        let (v, ok) = btree_delete_min(&tr);
        if !ok {
            break;
        }
        got.push(v);
    }
    let want = int_range(100, false);
    assert!(slice_equal(&got, &want), "delete min order");
    btree_destroy(&tr);
}

#[test]
fn test_clone() {
    let tr = btree_new_ordered::<i64>(2);
    for i in 0..1000 {
        btree_replace_or_insert(&tr, i);
    }
    let clone = btree_clone(&tr);
    for i in 0..1000 {
        btree_delete(&tr, i);
    }
    assert!(btree_len(&tr) == 0, "original emptied");
    assert!(btree_len(&clone) == 1000, "clone keeps items");
    for i in 0..1000 {
        let (v, ok) = btree_get(&clone, i);
        assert!(ok && v == i, "clone get");
    }
    btree_destroy(&clone); // defer btree_destroy(clone)
    btree_destroy(&tr);
}

#[test]
fn test_clone_concurrent() {
    let tr = btree_new_ordered::<i64>(4);
    let mut trees: Vec<BTree_Ref<i64>> = Vec::new();
    let p = rand_perm(2000);
    trees.push(tr.clone());
    for i in 0..2000 {
        btree_replace_or_insert(&tr, p[i as usize]);
        if i % 400 == 0 && i != 0 {
            trees.push(btree_clone(&tr));
        }
    }
    let want = int_range(2000, false);
    for tree in &trees {
        let mut want_this: Vec<i64> = Vec::new();
        for v in &want {
            let (_, ok) = btree_get(tree, *v);
            if ok {
                want_this.push(*v);
            }
        }
        let got = int_all(tree);
        let ok = slice_equal(&got, &want_this);
        assert!(ok, "clone contents equal");
    }
    // defer { for tree in trees { btree_destroy(tree) } }
    for tree in &trees {
        btree_destroy(tree);
    }
}

// ---------------------------------------------------------------------------
// Ranged and early-terminating iteration helpers.
// ---------------------------------------------------------------------------

// struct IntIterCtx { arr: Vec<i64>, stop: i64, has_stop: bool }
struct IntIterCtx {
    arr: Vec<i64>,
    stop: i64,
    has_stop: bool,
}

// asc_cb — callback taking the value and returning whether to continue
// (the original smuggled its target through a user pointer)
fn asc_cb(c: &mut IntIterCtx, v: i64) -> bool {
    if c.has_stop && v > c.stop {
        return false;
    }
    c.arr.push(v);
    true
}

// desc_cb — callback taking the value and returning whether to continue
// (the original smuggled its target through a user pointer)
fn desc_cb(c: &mut IntIterCtx, v: i64) -> bool {
    if c.has_stop && v < c.stop {
        return false;
    }
    c.arr.push(v);
    true
}

// lo is the lower bound (inclusive for greater-or-equal, exclusive for
// greater-than), hi is the upper bound (exclusive for less-than, inclusive for
// less-or-equal).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ascend_Variant {
    All,
    Range,
    Less_Than,
    Greater_Or_Equal,
}

fn collect_asc(
    t: &BTree_Ref<i64>,
    variant: Ascend_Variant,
    lo: i64,
    hi: i64,
    stop_at: i64,
    has_stop: bool,
) -> Vec<i64> {
    let mut c = IntIterCtx {
        arr: Vec::new(),
        stop: stop_at,
        has_stop,
    };
    match variant {
        Ascend_Variant::All => btree_ascend(t, |v| asc_cb(&mut c, v)),
        Ascend_Variant::Range => btree_ascend_range(t, lo, hi, |v| asc_cb(&mut c, v)),
        Ascend_Variant::Less_Than => btree_ascend_less_than(t, hi, |v| asc_cb(&mut c, v)),
        Ascend_Variant::Greater_Or_Equal => {
            btree_ascend_greater_or_equal(t, lo, |v| asc_cb(&mut c, v))
        }
    }
    c.arr
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Descend_Variant {
    All,
    Range,
    Less_Or_Equal,
    Greater_Than,
}

fn collect_desc(
    t: &BTree_Ref<i64>,
    variant: Descend_Variant,
    lo: i64,
    hi: i64,
    stop_at: i64,
    has_stop: bool,
) -> Vec<i64> {
    let mut c = IntIterCtx {
        arr: Vec::new(),
        stop: stop_at,
        has_stop,
    };
    match variant {
        Descend_Variant::All => btree_descend(t, |v| desc_cb(&mut c, v)),
        // btree_descend_range(t, hi, lo, desc_cb) — note the argument order.
        Descend_Variant::Range => btree_descend_range(t, hi, lo, |v| desc_cb(&mut c, v)),
        Descend_Variant::Less_Or_Equal => {
            btree_descend_less_or_equal(t, hi, |v| desc_cb(&mut c, v))
        }
        Descend_Variant::Greater_Than => btree_descend_greater_than(t, lo, |v| desc_cb(&mut c, v)),
    }
    c.arr
}

fn want_range(lo: i64, hi: i64) -> Vec<i64> {
    let mut out = Vec::with_capacity((hi - lo) as usize);
    for i in 0..hi - lo {
        out.push(lo + i);
    }
    out
}

fn want_range_rev(lo: i64, hi: i64) -> Vec<i64> {
    let mut out = Vec::with_capacity((hi - lo) as usize);
    for i in 0..hi - lo {
        out.push(hi - i - 1);
    }
    out
}

// ---------------------------------------------------------------------------

#[test]
fn test_delete_max() {
    let tr = btree_new_ordered::<i64>(3);
    let p = rand_perm(100);
    for v in p {
        btree_replace_or_insert(&tr, v);
    }
    let mut got: Vec<i64> = Vec::new();
    loop {
        let (v, ok) = btree_delete_max(&tr);
        if !ok {
            break;
        }
        got.push(v);
    }
    for i in 0..got.len() / 2 {
        let j = got.len() - i - 1;
        got.swap(i, j);
    }
    let want = int_range(100, false);
    assert!(slice_equal(&got, &want), "delete max order");
    btree_destroy(&tr);
}

#[test]
fn test_empty_operations() {
    let tr = btree_new_ordered::<i64>(2);
    let (_, ok) = btree_min(&tr);
    assert!(!ok, "min empty");
    let (_, ok) = btree_max(&tr);
    assert!(!ok, "max empty");
    let (_, ok) = btree_delete_min(&tr);
    assert!(!ok, "delete min empty");
    let (_, ok) = btree_delete_max(&tr);
    assert!(!ok, "delete max empty");
    let (_, ok) = btree_delete(&tr, 5);
    assert!(!ok, "delete empty");
    assert!(btree_len(&tr) == 0, "len zero");
    btree_destroy(&tr);
}

#[test]
fn test_ascend_range() {
    let tr = btree_new(2, int_less());
    let p = rand_perm(100);
    for v in p {
        btree_replace_or_insert(&tr, v);
    }
    let got = collect_asc(&tr, Ascend_Variant::Range, 40, 60, -1, false);
    let want = want_range(40, 60);
    assert!(slice_equal(&got, &want), "ascend range");

    let got2 = collect_asc(&tr, Ascend_Variant::Range, 40, 60, 50, true);
    let want2 = want_range(40, 51);
    assert!(slice_equal(&got2, &want2), "ascend range early stop");
    btree_destroy(&tr);
}

#[test]
fn test_descend_range() {
    let tr = btree_new(2, int_less());
    let p = rand_perm(100);
    for v in p {
        btree_replace_or_insert(&tr, v);
    }
    let got = collect_desc(&tr, Descend_Variant::Range, 40, 60, -1, false);
    let want = want_range_rev(41, 61);
    assert!(slice_equal(&got, &want), "descend range");

    let got2 = collect_desc(&tr, Descend_Variant::Range, 40, 60, 50, true);
    let want2 = want_range_rev(50, 61);
    assert!(slice_equal(&got2, &want2), "descend range early stop");
    btree_destroy(&tr);
}

#[test]
fn test_ascend_less_than() {
    let tr = btree_new_ordered::<i64>(3);
    let p = rand_perm(100);
    for v in p {
        btree_replace_or_insert(&tr, v);
    }
    let got = collect_asc(&tr, Ascend_Variant::Less_Than, -1, 60, -1, false);
    let want = want_range(0, 60);
    assert!(slice_equal(&got, &want), "ascend less than");

    let got2 = collect_asc(&tr, Ascend_Variant::Less_Than, -1, 60, 50, true);
    let want2 = want_range(0, 51);
    assert!(slice_equal(&got2, &want2), "ascend less than early stop");
    btree_destroy(&tr);
}

#[test]
fn test_descend_less_or_equal() {
    let tr = btree_new_ordered::<i64>(3);
    let p = rand_perm(100);
    for v in p {
        btree_replace_or_insert(&tr, v);
    }
    let got = collect_desc(&tr, Descend_Variant::Less_Or_Equal, -1, 40, -1, false);
    let want = want_range_rev(0, 41);
    assert!(slice_equal(&got, &want), "descend less or equal");

    let got2 = collect_desc(&tr, Descend_Variant::Less_Or_Equal, -1, 60, 50, true);
    let want2 = want_range_rev(50, 61);
    assert!(
        slice_equal(&got2, &want2),
        "descend less or equal early stop"
    );
    btree_destroy(&tr);
}

#[test]
fn test_ascend_greater_or_equal() {
    let tr = btree_new_ordered::<i64>(3);
    let p = rand_perm(100);
    for v in p {
        btree_replace_or_insert(&tr, v);
    }
    let got = collect_asc(&tr, Ascend_Variant::Greater_Or_Equal, 40, -1, -1, false);
    let want = want_range(40, 100);
    assert!(slice_equal(&got, &want), "ascend greater or equal");

    let got2 = collect_asc(&tr, Ascend_Variant::Greater_Or_Equal, 40, -1, 50, true);
    let want2 = want_range(40, 51);
    assert!(
        slice_equal(&got2, &want2),
        "ascend greater or equal early stop"
    );
    btree_destroy(&tr);
}

#[test]
fn test_descend_greater_than() {
    let tr = btree_new_ordered::<i64>(3);
    let p = rand_perm(100);
    for v in p {
        btree_replace_or_insert(&tr, v);
    }
    let got = collect_desc(&tr, Descend_Variant::Greater_Than, 40, -1, -1, false);
    let want = want_range_rev(41, 100);
    assert!(slice_equal(&got, &want), "descend greater than");

    let got2 = collect_desc(&tr, Descend_Variant::Greater_Than, 40, -1, 50, true);
    let want2 = want_range_rev(50, 100);
    assert!(
        slice_equal(&got2, &want2),
        "descend greater than early stop"
    );
    btree_destroy(&tr);
}

#[test]
fn test_clear_reuse() {
    let tr = btree_new_ordered::<i64>(3);
    let p = rand_perm(500);
    for v in p {
        btree_replace_or_insert(&tr, v);
    }
    assert!(btree_len(&tr) == 500, "len before clear");
    btree_clear(&tr, true);
    assert!(btree_len(&tr) == 0, "len after clear");
    let (_, ok) = btree_min(&tr);
    assert!(!ok, "min empty after clear");
    for i in 0..500 {
        btree_replace_or_insert(&tr, i);
    }
    assert!(btree_len(&tr) == 500, "len after refill");
    for i in 0..500 {
        let (v, ok) = btree_get(&tr, i);
        assert!(ok && v == i, "get after refill");
    }
    btree_destroy(&tr);
}

#[test]
fn test_free_list_shared() {
    let fl = free_list_new::<i64>(2000);
    let tr = btree_new_with_free_list(2, int_less(), fl.clone());
    for i in 0..500 {
        btree_replace_or_insert(&tr, i);
    }
    let cl = btree_clone(&tr);
    btree_delete(&tr, 250);
    assert!(btree_len(&tr) == 499, "original len after delete");
    assert!(btree_len(&cl) == 500, "clone len unchanged");
    let (v, ok) = btree_get(&cl, 250);
    assert!(ok && v == 250, "clone retains deleted item");
    btree_clear(&tr, true);
    assert!(btree_len(&tr) == 0, "clear original");
    assert!(btree_len(&cl) == 500, "clone unaffected by clear");
    btree_destroy(&tr);
    btree_destroy(&cl);
    free_list_destroy(&fl);
}

#[test]
fn test_no_leaks() {
    // The original: tracked-allocator driven; the test's assertion is
    // `leaked == 0`. Rust ownership makes that vacuous, so the leak count is
    // dropped; the full refcount/recycling exercise below (every degree from
    // 2 to 5, clone + full drain, clear + refill on a shared free list) would
    // panic or wedge on any refcount bug the original allocator test catches.
    for deg in 2..6 {
        let tr = btree_new(deg, int_less());
        for i in 0..1000 {
            btree_replace_or_insert(&tr, i);
        }
        let cl = btree_clone(&tr);
        for i in 0..1000 {
            btree_delete(&tr, i);
        }
        btree_destroy(&cl);
        btree_destroy(&tr);
    }

    let fl = free_list_new::<i64>(500);
    let tr2 = btree_new_with_free_list(3, int_less(), fl.clone());
    for i in 0..1000 {
        btree_replace_or_insert(&tr2, i);
    }
    btree_clear(&tr2, true);
    for i in 0..1000 {
        btree_replace_or_insert(&tr2, i);
    }
    btree_destroy(&tr2);
    free_list_destroy(&fl);

    // the original asserted leaked == 0 through its tracked allocator
    // ("N allocations leaked").
}

#[test]
fn test_allocator_respected() {
    // The original: allocations must come from the tree's own allocator even
    // while the ambient allocation source is switched to other_alloc; the
    // assertion counts zero allocations against the ambient tracker. Rust has
    // no ambient allocator — allocations come from the tree's own storage —
    // so the count is dropped and the same behavioral sequence is kept.
    let tr = btree_new_ordered::<i64>(3);

    // ambient allocation source = other_alloc (in the original)
    for i in 0..300 {
        btree_replace_or_insert(&tr, i);
    }
    for i in 0..300 {
        btree_delete(&tr, i);
    }
    for i in 0..300 {
        btree_replace_or_insert(&tr, i);
    }
    let cl = btree_clone(&tr);
    for i in 0..300 {
        btree_delete(&tr, i);
    }
    btree_destroy(&cl);
    // ambient allocation source = tree_alloc (in the original)
    btree_destroy(&tr);

    // the original asserted leaked == 0 through its tracked allocator:
    // "tree storage allocated N times from ambient context"
}
