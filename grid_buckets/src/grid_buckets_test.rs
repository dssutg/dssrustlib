// Rust port of the original test suite — every test, same
// names, inputs, and expectations.
//
// (Port note: the original implementation's live-allocation checks —
// test_reinit_frees_the_previous_grid, test_clear_keeps_the_allocations,
// test_no_leaks and the allocator-respect half of test_allocator_respected —
// are dropped: Rust memory is owned by the Grid's `Vec`s and freed by Drop,
// and with no allocator plumbing there is no second allocator to catch
// reaching for. Every behavioral assertion of those tests is kept.)
//
// (The rand subset below mirrors the original tests' pseudo-random library
// exactly — same splitmix64
// seeding, xoshiro256** step, and rejection-arithmetic integer-range draw
// the tests run through int_range — so the seeded randomized oracle walks
// the same draw sequence it walks in the original.)

use crate::*;

// ---------------------------------------------------------------------------
// Helpers.
// ---------------------------------------------------------------------------

// rect builds a closed Cell_Rect from two corners, the way every test
// below wants to spell one.
fn rect(x0: i32, y0: i32, x1: i32, y1: i32) -> Cell_Rect<i32> {
    Cell_Rect {
        min: Cell { x: x0, y: y0 },
        max: Cell { x: x1, y: y1 },
    }
}

// cell spells a Cell(i32) so the polymorphic geometry helpers can infer C
// from a bare literal's absence.
fn cell(x: i32, y: i32) -> Cell<i32> {
    Cell { x, y }
}

// collect_ids gathers a query's results through for_each, so the tests
// exercise the workhorse rather than the wrappers.
//
// (The return value is a view into `out`; the tests always read it out of
// `out` instead, so most callers drop it.)
fn collect_ids<'a>(g: &mut Grid<i32, i64>, r: Cell_Rect<i32>, out: &'a mut Vec<i64>) -> &'a [i64] {
    for_each(g, r, out, |out, data, _handle| {
        out.push(*data);
        true
    });
    out
}

// expect_same_ids asserts got and want hold the same set of ids. Results
// are unordered by contract, so both sides are sorted before comparing.
fn expect_same_ids(got: &mut Vec<i64>, want: &mut Vec<i64>, what: &str) {
    got.sort();
    want.sort();
    assert!(
        got.len() == want.len(),
        "{}: got {} ids {:?}, want {} ids {:?}",
        what,
        got.len(),
        got,
        want.len(),
        want
    );
    for i in 0..usize::min(got.len(), want.len()) {
        assert!(
            got[i] == want[i],
            "{}: id mismatch at {}: got {}, want {}",
            what,
            i,
            got[i],
            want[i]
        );
    }
}

// id_range builds 0..<n as a freshly allocated Vec the caller frees by
// dropping it.
fn id_range(n: i64) -> Vec<i64> {
    let mut out = Vec::with_capacity(n as usize);
    for i in 0..n {
        out.push(i);
    }
    out
}

// seed_context builds an explicitly seeded xoshiro256** PRNG living in
// `state` (xoshiro256_random_generator + reset_u64).
fn seed_context(state: &mut Xoshiro256_Random_State, seed: u64) -> Generator<'_> {
    let mut gen = xoshiro256_random_generator(state);
    reset_u64(seed, &mut gen);
    gen
}

// ---------------------------------------------------------------------------
// Rust port of the pseudo-random-library subset the original tests use: the
// xoshiro256**
// backend (xoshiro256_random_generator / reset_u64, one xoshiro256** step per
// uint64 draw) and the int_range draw chain, mirroring the original library
// exactly.
// ---------------------------------------------------------------------------

// The state for a xoshiro256** pseudorandom generator.
#[derive(Default)]
struct Xoshiro256_Random_State {
    s: [u64; 4],
}

// Generator stands in for the original's generator type: it wraps the shared state
// and draws from the xoshiro256** backend, so successive calls that pass the
// same generator continue the random stream.
struct Generator<'a> {
    data: &'a mut Xoshiro256_Random_State,
}

fn xoshiro256_random_generator(state: &mut Xoshiro256_Random_State) -> Generator<'_> {
    Generator { data: state }
}

// The read path of the xoshiro256** generator for an 8-byte
// destination: one xoshiro256** output function and state transition, with
// the lazy all-zero-state init of the original backend (every test here resets
// the seed first, so it is unreachable).
fn read_u64(r: &mut Xoshiro256_Random_State) -> u64 {
    if (r.s[0] | r.s[1] | r.s[2] | r.s[3]) == 0 {
        // The original lazily initializes an all-zero state from the cycle counter;
        // std has no cycle counter, so the system stand-in is the timestamp.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        xoshiro_init(r, nanos);
    }

    // xoshiro256** output function and state transition
    let result = r.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
    let t = r.s[1] << 17;

    r.s[2] ^= r.s[0];
    r.s[3] ^= r.s[1];
    r.s[1] ^= r.s[2];
    r.s[0] ^= r.s[3];
    r.s[2] ^= t;
    r.s[3] = r.s[3].rotate_left(45);

    result
}

// splitmix64 to expand a 64-bit seed into 256 bits of state
fn sm64_next(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

// The seeding helper of the original was named `init`; renamed here
// because `init` is the grid's own lifecycle function.
fn xoshiro_init(r: &mut Xoshiro256_Random_State, seed: u64) {
    let mut local_seed = seed;
    r.s[0] = sm64_next(&mut local_seed);
    r.s[1] = sm64_next(&mut local_seed);
    r.s[2] = sm64_next(&mut local_seed);
    r.s[3] = sm64_next(&mut local_seed);
    // Extremely unlikely all zero; ensure non-zero state
    if (r.s[0] | r.s[1] | r.s[2] | r.s[3]) == 0 {
        // force a minimal non-zero tweak
        r.s[0] = 1;
    }
}

// reset_u64 re-seeds the generator's state from a u64 seed (the xoshiro256**
// backend's .Reset mode: copy the 8 seed bytes, run the splitmix64 expansion).
fn reset_u64(seed: u64, gen: &mut Generator) {
    xoshiro_init(gen.data, seed);
}

// Generates a random 64 bit value using the provided random number generator.
// One call consumes exactly one xoshiro256** step.
fn uint64(gen: &mut Generator) -> u64 {
    read_u64(gen.data)
}

// int_range: a random integer in the half-open range `[lo, hi)`, matching
// the original library's 64-bit range draw.
fn int_range(lo: i64, hi: i64, gen: &mut Generator) -> i64 {
    assert!(
        lo < hi,
        "Invalid arguments to int_range: lo must be less than hi"
    );
    let range = (hi as u64).wrapping_sub(lo as u64);
    if (range & (range.wrapping_sub(1))) == 0 {
        return lo.wrapping_add((uint64(gen) & (range - 1)) as i64);
    }
    // threshold is (-range) % range: the wraparound Lemire rejection draw.
    let threshold = range.wrapping_neg() % range;
    let mut v = uint64(gen);
    while v < threshold {
        v = uint64(gen);
    }
    lo.wrapping_add((v % range) as i64)
}

// ---------------------------------------------------------------------------
// Geometry helpers and lifecycle.
// ---------------------------------------------------------------------------

#[test]
fn test_geometry_helpers() {
    assert!(
        cell_equal(cell(1, 2), cell(1, 2)) == true,
        "identical cells are equal"
    );
    assert!(
        !cell_equal(cell(1, 2), cell(2, 1)),
        "swapped cells are not equal"
    );

    assert!(
        cell_lt(cell(0, 5), cell(1, 5)) == true,
        "raster order: x decides within a row"
    );
    assert!(
        cell_lt(cell(9, 0), cell(0, 1)) == true,
        "raster order: y decides between rows"
    );
    assert!(
        !cell_lt(cell(1, 1), cell(1, 1)),
        "a cell is not before itself"
    );

    assert_eq!(cell_rect_area(rect(0, 0, 0, 0)), 1);
    assert_eq!(cell_rect_area(rect(2, 3, 5, 8)), 4 * 6);
    assert_eq!(cell_rect_area(rect(4, 4, 1, 1)), 0);
    assert_eq!(cell_rect_area(rect(4, 1, 1, 9)), 0);

    assert!(
        cell_rect_is_empty(rect(4, 1, 1, 9)) == true,
        "inverted x is empty"
    );
    assert!(
        cell_rect_is_empty(rect(1, 9, 9, 1)) == true,
        "inverted y is empty"
    );
    assert!(
        !cell_rect_is_empty(rect(1, 1, 1, 1)),
        "a single cell is not empty"
    );

    assert!(
        cell_rect_contains(rect(2, 2, 5, 5), cell(2, 2)) == true,
        "min corner is inclusive"
    );
    assert!(
        cell_rect_contains(rect(2, 2, 5, 5), cell(5, 5)) == true,
        "max corner is inclusive"
    );
    assert!(
        !cell_rect_contains(rect(2, 2, 5, 5), cell(1, 2)),
        "just outside min is not contained"
    );
    assert!(
        !cell_rect_contains(rect(2, 2, 5, 5), cell(6, 5)),
        "just outside max is not contained"
    );

    assert!(
        cell_rect_intersects(rect(0, 0, 2, 2), rect(2, 2, 4, 4)) == true,
        "touching corners intersect"
    );
    assert!(
        cell_rect_intersects(rect(0, 0, 5, 5), rect(1, 1, 2, 2)) == true,
        "containment intersects"
    );
    assert!(
        !cell_rect_intersects(rect(0, 0, 1, 1), rect(2, 0, 3, 1)),
        "adjacent rects do not"
    );
    assert!(
        !cell_rect_intersects(rect(0, 0, 1, 1), rect(0, 2, 1, 3)),
        "one row apart does not"
    );

    assert!(
        cell_rect_equal(rect(1, 2, 3, 4), rect(1, 2, 3, 4)) == true,
        "same rects are equal"
    );
    assert!(
        !cell_rect_equal(rect(1, 2, 3, 4), rect(1, 2, 3, 5)),
        "one cell apart is not equal"
    );
}

// The size-class helpers are closed-form bit tricks, so they get a test of
// their own. The table covers the boundaries where a rounding mistake would
// show up -- 1, an exact power of two, and one past it -- and the sweep
// cross-checks both against the obvious doubling loops over a range wide
// enough to cross every class boundary the pool can reach at its default
// max_span, plus a good deal beyond.
#[test]
fn test_size_class_helpers() {
    // n, ceil_log2, highest_pow2
    let cases: [(i64, i64, i64); 18] = [
        (1, 0, 1),
        (2, 1, 2),
        (3, 2, 2),
        (4, 2, 4),
        (5, 3, 4),
        (7, 3, 4),
        (8, 3, 8),
        (9, 4, 8),
        (15, 4, 8),
        (16, 4, 16),
        (17, 5, 16),
        (31, 5, 16),
        (32, 5, 32),
        (255, 8, 128),
        (256, 8, 256),
        (257, 9, 256),
        (1 << 20, 20, 1 << 20),
        ((1 << 20) + 1, 21, 1 << 20),
    ];
    for (n, up, down) in cases {
        assert!(
            ceil_log2(n) == up,
            "ceil_log2({}) = {}, want {}",
            n,
            ceil_log2(n),
            up
        );
        assert!(
            highest_pow2(n) == down,
            "highest_pow2({}) = {}, want {}",
            n,
            highest_pow2(n),
            down
        );
    }

    for n in 1..=4096 {
        let mut up: i64 = 0;
        let mut p: i64 = 1;
        while p < n {
            p <<= 1;
            up += 1;
        }
        let mut down: i64 = 1;
        let mut q: i64 = 1;
        while (q << 1) <= n {
            q <<= 1;
            down = q;
        }
        assert!(
            ceil_log2(n) == up,
            "ceil_log2({}) = {}, want {}",
            n,
            ceil_log2(n),
            up
        );
        assert!(
            highest_pow2(n) == down,
            "highest_pow2({}) = {}, want {}",
            n,
            highest_pow2(n),
            down
        );
    }
}

#[test]
fn test_init_defaults() {
    assert!(Default_Max_Span == 256, "Default_Max_Span should be 256");

    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 16, 24); // default max_span and default context allocator
                          // defer destroy(&g): explicit at scope end below
    let mut g2 = Grid::<i32, i64>::default();
    init_with(&mut g2, 8, 8, 5);
    // defer destroy(&g2)

    assert_eq!(g.width, 16);
    assert_eq!(g.height, 24);
    assert_eq!(g.max_span, Default_Max_Span);
    assert_eq!(cell_count(&g), 16 * 24);
    assert_eq!(count(&g), 0);
    assert_eq!(entry_count(&g), 0);

    // a custom max_span rounds its size classes up
    assert_eq!(g2.max_span, 5);
    assert_eq!(g2.classes, ceil_log2(5) + 1);
    assert_eq!(ceil_log2(5) + 1, 4);

    // in_bounds and occupancy agree on the edges
    assert!(in_bounds(&g, cell(0, 0)) == true, "origin is in bounds");
    assert!(
        in_bounds(&g, cell(15, 23)) == true,
        "far corner is in bounds"
    );
    assert!(!in_bounds(&g, cell(16, 23)), "one past the width is out");
    assert!(!in_bounds(&g, cell(15, 24)), "one past the height is out");
    assert!(!in_bounds(&g, cell(-1, 0)), "negative x is out");
    assert_eq!(occupancy(&g, cell(0, 0)), 0);
    assert_eq!(occupancy(&g, cell(16, 24)), 0);

    destroy(&mut g);
    destroy(&mut g2);
}

#[test]
fn test_uninitialized_is_a_noop() {
    let mut g: Grid<i32, i64> = Grid::default(); // never initialized

    let h = attach(&mut g, rect(0, 0, 1, 1), 7);
    assert!(
        h == nil_index::<i32>(),
        "attach on an uninitialized grid returns nil"
    );
    assert!(
        !detach(&mut g, 0),
        "detach on an uninitialized grid reports false"
    );
    assert!(
        !r#move(&mut g, 0, rect(0, 0, 0, 0)),
        "move on an uninitialized grid reports false"
    );
    assert!(
        !is_attached(&g, 0),
        "is_attached on an uninitialized grid is false"
    );
    let ok = handle_rect(&g, 0).1;
    assert!(
        !ok,
        "handle_rect on an uninitialized grid reports not found"
    );
    assert_eq!(count(&g), 0);

    let got = query(&mut g, rect(0, 0, 3, 3));
    assert_eq!(got.len(), 0); // defer delete(got): the Vec drops itself

    clear(&mut g); // no-op
    destroy(&mut g); // safe
}

#[test]
fn test_reinit_frees_the_previous_grid() {
    // (allocator-live-count check dropped in the Rust port: the old grid's
    // Vecs drop when init overwrites `g`, and Drop is the only allocator —
    // the behavioral re-init assertions below are kept.)
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 32, 32);
    for i in 0..20 {
        attach(&mut g, rect((i % 8) as i32, 0, (i % 8) as i32, 3), i);
    }
    let got = query(&mut g, rect(0, 0, 31, 31));
    drop(got);
    assert_eq!(count(&g), 20);

    // re-init for a different grid must free the old one, not leak it
    init_with(&mut g, 8, 8, 4);
    assert_eq!(count(&g), 0);
    assert_eq!(entry_count(&g), 0);
    assert_eq!(cell_count(&g), 64);
    assert_eq!(g.max_span, 4);

    attach(&mut g, rect(0, 0, 0, 0), 99);
    assert_eq!(count(&g), 1);
    destroy(&mut g);
}

// ---------------------------------------------------------------------------
// Attach / detach / move.
// ---------------------------------------------------------------------------

#[test]
fn test_attach_single_cell() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 16, 16);
    // defer destroy(&g)

    let h = attach(&mut g, rect(3, 4, 3, 4), 42);
    assert!(h != nil_index::<i32>(), "a live handle is not nil");
    assert!(is_attached(&g, h) == true, "the handle is attached");

    assert_eq!(count(&g), 1);
    assert_eq!(entry_count(&g), 1);
    assert_eq!(occupancy(&g, cell(3, 4)), 1);
    assert_eq!(occupancy(&g, cell(3, 5)), 0);
    assert_eq!(occupancy(&g, cell(4, 4)), 0);

    let (got_rect, ok) = handle_rect(&g, h);
    assert!(
        ok && cell_rect_equal(got_rect, rect(3, 4, 3, 4)),
        "handle_rect round-trips the rect"
    );

    assert!(detach(&mut g, h) == true, "detach reports success");
    assert_eq!(count(&g), 0);
    assert_eq!(entry_count(&g), 0);
    assert_eq!(occupancy(&g, cell(3, 4)), 0);
    assert!(!is_attached(&g, h), "a detached handle is not attached");
    assert!(!detach(&mut g, h), "detaching twice reports false");
    assert!(
        !detach(&mut g, nil_index::<i32>()),
        "detaching nil reports false"
    );

    destroy(&mut g);
}

#[test]
fn test_attach_multi_cell_occupies_every_cell() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 16, 16);
    // defer destroy(&g)

    let h = attach(&mut g, rect(2, 2, 3, 3), 1); // 2x2
    assert_eq!(entry_count(&g), 4);
    assert_eq!(count(&g), 1);
    for y in 2..=3 {
        for x in 2..=3 {
            assert!(
                occupancy(&g, cell(x as i32, y as i32)) == 1,
                "cell ({},{}) should hold the object",
                x,
                y
            );
        }
    }
    assert_eq!(occupancy(&g, cell(1, 1)), 0);
    assert_eq!(occupancy(&g, cell(4, 2)), 0);

    // a wide run
    let h2 = attach(&mut g, rect(6, 6, 10, 6), 2); // 5x1
    assert_eq!(entry_count(&g), 9);
    for x in 6..=10 {
        assert!(
            occupancy(&g, cell(x as i32, 6)) == 1,
            "cell ({},6) should hold the wide object",
            x
        );
    }

    assert!(detach(&mut g, h) == true, "detach the 2x2");
    assert_eq!(entry_count(&g), 5);
    assert!(detach(&mut g, h2) == true, "detach the wide one");
    assert_eq!(entry_count(&g), 0);

    destroy(&mut g);
}

#[test]
fn test_detach_clears_every_covered_cell() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 16, 16);
    // defer destroy(&g)

    // two overlapping objects so each cell holds a real chain
    let big = attach(&mut g, rect(1, 1, 4, 4), 1); // 4x4
    let small = attach(&mut g, rect(3, 3, 3, 3), 2); // inside the corner of the big one
    assert_eq!(count(&g), 2);

    assert!(detach(&mut g, big) == true, "detach the big object");
    assert_eq!(count(&g), 1);
    // the big object's cells are empty except the one the survivor sits in
    for y in 1..=4 {
        for x in 1..=4 {
            let want = if x == 3 && y == 3 { 1 } else { 0 };
            assert!(
                occupancy(&g, cell(x as i32, y as i32)) == want,
                "cell ({},{}): got occupancy {}, want {}",
                x,
                y,
                occupancy(&g, cell(x as i32, y as i32)),
                want
            );
        }
    }
    // the survivor is still reachable and still unique
    let got = query(&mut g, rect(3, 3, 3, 3));
    assert!(
        got.len() == 1 && got[0] == 2,
        "survivor should be alone in its cell, got {:?}",
        got
    );

    assert!(detach(&mut g, small) == true, "detach the survivor");
    assert_eq!(entry_count(&g), 0);

    destroy(&mut g);
}

#[test]
fn test_move_rebuckets() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 16, 16);
    // defer destroy(&g)

    let h = attach(&mut g, rect(1, 1, 2, 2), 5); // 2x2 at (1,1)
    assert_eq!(entry_count(&g), 4);

    assert!(
        r#move(&mut g, h, rect(8, 8, 9, 9)) == true,
        "move reports success"
    );
    assert_eq!(count(&g), 1);
    assert_eq!(entry_count(&g), 4);
    assert!(is_attached(&g, h) == true, "the handle survives the move");

    // the old cells are empty, the new ones hold it
    for y in 1..=2 {
        for x in 1..=2 {
            assert!(
                occupancy(&g, cell(x as i32, y as i32)) == 0,
                "old cell ({},{}) should be empty",
                x,
                y
            );
        }
    }
    for y in 8..=9 {
        for x in 8..=9 {
            assert!(
                occupancy(&g, cell(x as i32, y as i32)) == 1,
                "new cell ({},{}) should hold it",
                x,
                y
            );
        }
    }

    // the payload survives too
    let got = query(&mut g, rect(8, 8, 9, 9));
    assert!(
        got.len() == 1 && got[0] == 5,
        "moved object keeps its data, got {:?}",
        got
    );

    // a move that changes the span size
    assert!(
        r#move(&mut g, h, rect(8, 8, 12, 8)) == true,
        "widen the object"
    );
    assert_eq!(entry_count(&g), 5);
    assert_eq!(occupancy(&g, cell(12, 8)), 1);
    assert_eq!(occupancy(&g, cell(9, 8)), 1);

    // a move to a different rect that clamps to the same cells is a no-op
    // that still reports success and keeps the handle
    assert!(
        r#move(&mut g, h, rect(8, 8, 12, 8)) == true,
        "same-rect move succeeds"
    );
    assert!(
        is_attached(&g, h) == true,
        "same-rect move keeps the handle"
    );
    assert_eq!(entry_count(&g), 5);

    assert!(
        !r#move(&mut g, nil_index::<i32>(), rect(0, 0, 0, 0)),
        "moving a nil handle reports false"
    );
    assert_eq!(count(&g), 1);

    destroy(&mut g);
}

#[test]
fn test_move_to_the_same_rect_is_a_noop() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 8, 8);
    // defer destroy(&g)

    let h = attach(&mut g, rect(0, 0, 1, 1), 1);
    let pool = g.entries.len();
    assert!(
        r#move(&mut g, h, rect(0, 0, 1, 1)) == true,
        "same-rect move reports success"
    );
    assert_eq!(entry_count(&g), 4);
    assert_eq!(occupancy(&g, cell(0, 0)), 1);
    // a no-op move must not churn the pool
    assert_eq!(g.entries.len(), pool);

    // this one really moves
    assert!(r#move(&mut g, h, rect(4, 4, 4, 4)) == true, "real move");
    assert_eq!(occupancy(&g, cell(0, 0)), 0);
    assert_eq!(occupancy(&g, cell(4, 4)), 1);

    destroy(&mut g);
}

// Two different rects can cover exactly the same cells — one inside the
// field, one hanging off it. The cells are already right, but the stored
// rect is not, so move has to relink rather than take the no-op path, or
// handle_rect would keep reporting a rect the host has moved on from.
#[test]
fn test_move_updates_an_off_grid_rect_over_unchanged_cells() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 8, 8);
    // defer destroy(&g)

    let h = attach(&mut g, rect(0, 0, 1, 1), 1);
    assert!(
        r#move(&mut g, h, rect(-5, -5, 1, 1)) == true,
        "off-grid move reports success"
    );
    assert_eq!(entry_count(&g), 4);
    assert_eq!(occupancy(&g, cell(0, 0)), 1);
    assert_eq!(occupancy(&g, cell(1, 1)), 1);

    let (stored, ok) = handle_rect(&g, h);
    assert!(ok == true, "the handle survives the move");
    assert!(
        cell_rect_equal(stored, rect(-5, -5, 1, 1)),
        "the host's rect, unclamped, is what is stored"
    );

    // and it is still indexed exactly where it was
    let mut seen: Vec<i64> = Vec::new();
    collect_ids(&mut g, rect(0, 0, 1, 1), &mut seen);
    let mut want = vec![1];
    expect_same_ids(
        &mut seen,
        &mut want,
        "the moved object is still in the same four cells",
    );
    drop(seen);

    destroy(&mut g);
}

// ---------------------------------------------------------------------------
// The core contract: unique results.
// ---------------------------------------------------------------------------

#[test]
fn test_query_returns_each_object_once() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 16, 16);
    // defer destroy(&g)

    // One 2x2 object, queried by a 2x2 range that contains all four of its
    // cells. A naive per-cell scan yields it four times; this is the single
    // most important thing the package promises.
    attach(&mut g, rect(5, 5, 6, 6), 1);

    let mut seen: Vec<i64> = Vec::new();
    collect_ids(&mut g, rect(5, 5, 6, 6), &mut seen);
    assert!(
        seen.len() == 1,
        "a 2x2 object under a 2x2 query must appear once, got {}",
        seen.len()
    );
    if seen.len() == 1 {
        assert_eq!(seen[0], 1);
    }

    // Even a 4x4 query over a 2x2 object sees it once.
    seen.clear(); // resize(&seen, 0)
    collect_ids(&mut g, rect(4, 4, 7, 7), &mut seen);
    assert!(
        seen.len() == 1,
        "a 4x4 query over a 2x2 object must appear once, got {}",
        seen.len()
    );

    // A single-cell query on one of its cells also sees it once.
    seen.clear();
    collect_ids(&mut g, rect(5, 5, 5, 5), &mut seen);
    assert!(
        seen.len() == 1,
        "a corner cell of the object must find it once, got {}",
        seen.len()
    );

    // A query that misses the object entirely finds nothing.
    seen.clear();
    collect_ids(&mut g, rect(0, 0, 4, 4), &mut seen);
    assert!(
        seen.len() == 0,
        "a non-overlapping query must be empty, got {}",
        seen.len()
    );

    destroy(&mut g);
}

#[test]
fn test_query_unique_across_many_overlapping_objects() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 32, 32);
    // defer destroy(&g)

    // A 5x5 lattice of 3x3 objects on a 4-cell pitch: every object overlaps
    // four of its neighbours, so a window query hits the same object from up
    // to nine different cells.
    for i in 0..25 {
        let x = ((i % 5) as i32) * 4;
        let y = ((i / 5) as i32) * 4;
        attach(&mut g, rect(x, y, x + 2, y + 2), i);
    }
    assert_eq!(count(&g), 25);
    assert_eq!(entry_count(&g), 25 * 9);

    // The middle object (12,12) is covered by 9 entries and must still come
    // back exactly once.
    let mut seen: Vec<i64> = Vec::new();
    collect_ids(&mut g, rect(12, 12, 12, 12), &mut seen);
    assert!(
        seen.len() == 1,
        "the object under (12,12) must appear once, got {}",
        seen.len()
    );
    if seen.len() == 1 {
        // The lattice is 4-cell pitched and each object is 3x3, so the only
        // object covering (12,12) is the one whose corner is there: id 18.
        assert_eq!(seen[0], 18);
    }

    // A 6x6 window at (6,6)-(11,11) reaches the four objects whose corners
    // are at (4,4), (4,8), (8,4) and (8,8) — ids 6, 7, 11 and 12 — and each
    // appears once no matter how many of its cells are inside the window.
    seen.clear(); // resize(&seen, 0)
    collect_ids(&mut g, rect(6, 6, 11, 11), &mut seen);
    let mut want = vec![6, 7, 11, 12];
    expect_same_ids(&mut seen, &mut want, "overlapping window");

    // The whole grid: every object exactly once.
    seen.clear();
    collect_ids(&mut g, rect(0, 0, 31, 31), &mut seen);
    let mut want2 = id_range(25);
    expect_same_ids(&mut seen, &mut want2, "whole grid");

    destroy(&mut g);
}

#[test]
fn test_query_range_edges() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 8, 8);
    // defer destroy(&g)

    attach(&mut g, rect(0, 0, 0, 0), 1); // origin corner
    attach(&mut g, rect(7, 7, 7, 7), 2); // far corner
    attach(&mut g, rect(0, 7, 0, 7), 3); // top-left corner
    attach(&mut g, rect(7, 0, 7, 0), 4); // bottom-right corner
    attach(&mut g, rect(3, 3, 3, 3), 5); // middle
    attach(&mut g, rect(2, 2, 5, 5), 6); // contains the middle object

    let mut seen: Vec<i64> = Vec::new();

    // a single corner cell
    collect_ids(&mut g, rect(0, 0, 0, 0), &mut seen);
    let mut want = vec![1];
    expect_same_ids(&mut seen, &mut want, "origin cell");
    seen.clear(); // resize(&seen, 0)

    collect_ids(&mut g, rect(7, 7, 7, 7), &mut seen);
    let mut want = vec![2];
    expect_same_ids(&mut seen, &mut want, "far corner cell");
    seen.clear();

    // an inverted rect covers nothing
    collect_ids(&mut g, rect(5, 0, 2, 7), &mut seen);
    assert!(
        seen.len() == 0,
        "inverted rect must be empty, got {}",
        seen.len()
    );
    seen.clear();

    collect_ids(&mut g, rect(0, 5, 7, 2), &mut seen);
    assert!(
        seen.len() == 0,
        "inverted y rect must be empty, got {}",
        seen.len()
    );
    seen.clear();

    // a range entirely outside the grid
    collect_ids(&mut g, rect(100, 100, 200, 200), &mut seen);
    assert!(
        seen.len() == 0,
        "off-grid query must be empty, got {}",
        seen.len()
    );
    seen.clear();

    // a range straddling the grid edge still finds what is inside it
    collect_ids(&mut g, rect(-100, -100, 0, 0), &mut seen);
    let mut want = vec![1];
    expect_same_ids(&mut seen, &mut want, "query straddling the origin");
    seen.clear();

    // the whole grid finds all six, which were attached with ids 1..6
    collect_ids(&mut g, rect(0, 0, 7, 7), &mut seen);
    let mut want = vec![1, 2, 3, 4, 5, 6];
    expect_same_ids(&mut seen, &mut want, "whole grid");

    destroy(&mut g);
}

#[test]
fn test_query_after_detach_is_clean() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 16, 16);
    // defer destroy(&g)

    let h = attach(&mut g, rect(4, 4, 6, 6), 1);
    attach(&mut g, rect(5, 5, 5, 5), 2); // fully inside the first one

    let mut seen: Vec<i64> = Vec::new();
    collect_ids(&mut g, rect(0, 0, 15, 15), &mut seen);
    let mut want = vec![1, 2];
    expect_same_ids(&mut seen, &mut want, "two objects");
    seen.clear(); // resize(&seen, 0)

    detach(&mut g, h);
    collect_ids(&mut g, rect(0, 0, 15, 15), &mut seen);
    let mut want = vec![2];
    expect_same_ids(&mut seen, &mut want, "only the survivor");
    seen.clear();

    detach(&mut g, h); // already gone
    collect_ids(&mut g, rect(4, 4, 6, 6), &mut seen);
    assert!(
        seen.len() == 1 && seen[0] == 2,
        "the survivor is still there, got {:?}",
        seen
    );

    destroy(&mut g);
}

// ---------------------------------------------------------------------------
// Overflow: objects too large, or entirely outside the grid.
// ---------------------------------------------------------------------------

#[test]
fn test_span_cap_sends_huge_objects_to_the_overflow_list() {
    let mut g = Grid::<i32, i64>::default();
    init_with(&mut g, 32, 32, 4);
    // defer destroy(&g)

    // exactly max_span cells stays inline
    let small_fit = attach(&mut g, rect(1, 1, 2, 2), 1); // 4 cells
    assert_eq!(entry_count(&g), 4);
    assert_eq!(occupancy(&g, cell(1, 1)), 1);

    // one cell more goes to the overflow list and costs a single entry
    let huge = attach(&mut g, rect(10, 10, 12, 12), 2); // 9 cells > 4
    assert_eq!(count(&g), 2);
    assert_eq!(entry_count(&g), 5);
    // it is in no cell at all
    for y in 10..=12 {
        for x in 10..=12 {
            assert!(
                occupancy(&g, cell(x as i32, y as i32)) == 0,
                "cell ({},{}) must stay empty for an overflow object",
                x,
                y
            );
        }
    }

    // but it is still found, exactly once, by any query it intersects
    let mut seen: Vec<i64> = Vec::new();
    collect_ids(&mut g, rect(11, 11, 11, 11), &mut seen);
    let mut want = vec![2];
    expect_same_ids(
        &mut seen,
        &mut want,
        "overflow object under a query of its centre",
    );
    seen.clear(); // resize(&seen, 0)

    collect_ids(&mut g, rect(0, 0, 31, 31), &mut seen);
    let mut want = vec![1, 2];
    expect_same_ids(
        &mut seen,
        &mut want,
        "overflow object in a whole-grid query",
    );
    seen.clear();

    // and a query it does not intersect finds nothing
    // A window that intersects neither object finds nothing. Note that
    // (0,0)-(3,3) would not do: it overlaps the 2x2 object at (1,1).
    collect_ids(&mut g, rect(20, 20, 25, 25), &mut seen);
    assert!(
        seen.len() == 0,
        "a distant window must find nothing, got {}",
        seen.len()
    );
    seen.clear();

    // the overflow object's handle rect is still reported, and it can move
    // back down into the cells
    let (got_rect, ok) = handle_rect(&g, huge);
    assert!(
        ok && cell_rect_equal(got_rect, rect(10, 10, 12, 12)),
        "overflow handle_rect"
    );

    assert!(
        r#move(&mut g, huge, rect(20, 20, 20, 20)) == true,
        "shrink the overflow object"
    );
    assert_eq!(entry_count(&g), 5);
    assert_eq!(occupancy(&g, cell(20, 20)), 1);
    collect_ids(&mut g, rect(20, 20, 20, 20), &mut seen);
    let mut want = vec![2];
    expect_same_ids(
        &mut seen,
        &mut want,
        "the shrunken object is now an ordinary one",
    );
    seen.clear();

    // and back out again
    assert!(
        r#move(&mut g, huge, rect(5, 5, 9, 9)) == true,
        "grow it past the cap again"
    );
    assert_eq!(entry_count(&g), 5);
    collect_ids(&mut g, rect(7, 7, 7, 7), &mut seen);
    let mut want = vec![2];
    expect_same_ids(
        &mut seen,
        &mut want,
        "re-grown overflow object is still found",
    );
    seen.clear();

    assert!(detach(&mut g, huge) == true, "detach the overflow object");
    assert_eq!(entry_count(&g), 4);
    collect_ids(&mut g, rect(0, 0, 31, 31), &mut seen);
    let mut want = vec![1];
    expect_same_ids(&mut seen, &mut want, "only the inline object is left");
    seen.clear();

    assert!(
        detach(&mut g, small_fit) == true,
        "detach the inline object"
    );
    assert_eq!(entry_count(&g), 0);

    destroy(&mut g);
}

#[test]
fn test_object_outside_the_grid_is_tracked_but_never_returned() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 16, 16);
    // defer destroy(&g)

    // partly inside: clamps to a single in-grid cell
    let partial = attach(&mut g, rect(15, 15, 40, 40), 1);
    assert_eq!(count(&g), 1);
    assert_eq!(entry_count(&g), 1);
    assert_eq!(occupancy(&g, cell(15, 15)), 1);

    // handle_rect round-trips the rect as given, not the in-grid part: the
    // host put the object there, and that is what a query off the grid has
    // to be tested against.
    let (got_rect, ok) = handle_rect(&g, partial);
    assert!(
        ok && cell_rect_equal(got_rect, rect(15, 15, 40, 40)),
        "handle_rect round-trips the unclamped rect"
    );

    // entirely outside: no cell, so the overflow path
    let outside = attach(&mut g, rect(100, 100, 200, 200), 2);
    assert_eq!(count(&g), 2);
    assert_eq!(entry_count(&g), 2);
    assert_eq!(occupancy(&g, cell(0, 0)), 0);

    // a negative rect that misses the grid entirely
    let negative = attach(&mut g, rect(-50, -50, -10, -10), 3);
    assert_eq!(count(&g), 3);

    let mut seen: Vec<i64> = Vec::new();
    collect_ids(&mut g, rect(0, 0, 15, 15), &mut seen);
    let mut want = vec![1];
    expect_same_ids(
        &mut seen,
        &mut want,
        "only the partially-overlapping object is in a grid query",
    );
    seen.clear(); // resize(&seen, 0)

    // An off-grid query matches nothing: it is pulled back to the field's
    // edge, and no object outside the field is indexed.
    collect_ids(&mut g, rect(150, 150, 160, 160), &mut seen);
    assert!(
        seen.len() == 0,
        "an off-grid query must find nothing, got {:?}",
        seen
    );
    seen.clear();

    collect_ids(&mut g, rect(-100, -100, -20, -20), &mut seen);
    assert!(
        seen.len() == 0,
        "a negative query must find nothing, got {:?}",
        seen
    );
    seen.clear();

    // A query that straddles the edge is pulled back to it, so it finds the
    // objects indexed along the last row and column -- the partly-inside
    // object, which is indexed at (15,15) -- but not the two that lie
    // entirely outside.
    collect_ids(&mut g, rect(10, 10, 110, 110), &mut seen);
    let mut want = vec![1];
    expect_same_ids(
        &mut seen,
        &mut want,
        "a straddling query finds the in-grid object",
    );
    seen.clear();

    // Pulled back the other way, to the origin: a query reaching off the
    // top-left corner still finds what is indexed at (0,0).
    collect_ids(&mut g, rect(-100, -100, 0, 0), &mut seen);
    assert!(
        seen.len() == 0,
        "nothing is indexed at the origin, got {:?}",
        seen
    );
    seen.clear();

    // moving one onto the grid brings it in
    assert!(
        r#move(&mut g, outside, rect(2, 2, 3, 3)) == true,
        "move the outside object in"
    );
    assert_eq!(entry_count(&g), 1 + 4 + 1);
    assert_eq!(occupancy(&g, cell(2, 2)), 1);

    assert!(detach(&mut g, partial) == true, "detach partial");
    assert!(detach(&mut g, outside) == true, "detach outside");
    assert!(detach(&mut g, negative) == true, "detach negative");
    assert_eq!(count(&g), 0);
    assert_eq!(entry_count(&g), 0);

    destroy(&mut g);
}

// ---------------------------------------------------------------------------
// Free lists, clear, and reuse.
// ---------------------------------------------------------------------------

#[test]
fn test_free_lists_recycle_entries_and_runs() {
    let mut g = Grid::<i32, i64>::default();
    init_with(&mut g, 16, 16, 4);
    // defer destroy(&g)

    let mut handles: Vec<i32> = Vec::new();

    // Five rounds of: attach 200 objects across a 16x16 sub-block, then
    // detach every one of them. The pool and the run table must stop
    // growing after the first round, because both free their slots.
    let mut entries_after_first: isize = -1;
    let mut runs_after_first: isize = -1;
    for round in 0..5 {
        handles.clear(); // resize(&handles, 0)
        for i in 0..200i64 {
            let x = (i % 16) as i32;
            let y = (i / 16) as i32;
            handles.push(attach(&mut g, rect(x, y, x, y), i));
        }
        assert!(
            count(&g) == 200,
            "round {}: expected 200 objects, got {}",
            round,
            count(&g)
        );
        assert!(
            entry_count(&g) == 200,
            "round {}: expected 200 entries, got {}",
            round,
            entry_count(&g)
        );

        if round == 0 {
            entries_after_first = g.entries.len() as isize;
            runs_after_first = g.runs.len() as isize;
            assert!(
                entries_after_first >= 200,
                "first round should have filled the pool, got {}",
                entries_after_first
            );
        } else {
            assert!(
                g.entries.len() as isize == entries_after_first,
                "round {}: pool grew from {} to {}; the entry free list is not recycling",
                round,
                entries_after_first,
                g.entries.len()
            );
            assert!(
                g.runs.len() as isize == runs_after_first,
                "round {}: run table grew from {} to {}; the run free list is not recycling",
                round,
                runs_after_first,
                g.runs.len()
            );
        }

        for h in &handles {
            assert!(
                detach(&mut g, *h) == true,
                "round {}: detach should succeed",
                round
            );
        }
        assert!(
            count(&g) == 0,
            "round {}: expected 0 objects after detaching all, got {}",
            round,
            count(&g)
        );
        assert!(
            entry_count(&g) == 0,
            "round {}: expected 0 entries after detaching all, got {}",
            round,
            entry_count(&g)
        );
    }

    destroy(&mut g);
}

#[test]
fn test_free_lists_handle_mixed_spans() {
    let mut g = Grid::<i32, i64>::default();
    init_with(&mut g, 64, 64, 64);
    // defer destroy(&g)

    // Spans of 1, 2, 3, 4, 5, 9, 16, 25, 36, 49 and 64 cells all round to
    // size classes; attach and detach them repeatedly so blocks get split and
    // recombined, and check the grid stays exact.
    for round in 0..4 {
        let mut handles: Vec<i32> = Vec::new();
        let mut total: i64 = 0;
        for span in 1..=8 {
            let w = (span % 8 + 1) as i32;
            let h_ = span as i32;
            let n = 12;
            for i in 0..n {
                let x = ((i * 3) % (64 - w as i64)) as i32;
                let y = ((i * 5) % (64 - h_ as i64)) as i32;
                handles.push(attach(&mut g, rect(x, y, x + w - 1, y + h_ - 1), i));
                total += (w * h_) as i64;
            }
        }
        assert!(
            count(&g) == 96,
            "round {}: expected 96 objects, got {}",
            round,
            count(&g)
        );
        assert!(
            entry_count(&g) == total,
            "round {}: expected {} entries, got {}",
            round,
            total,
            entry_count(&g)
        );
        for h in &handles {
            detach(&mut g, *h);
        }
        assert!(
            entry_count(&g) == 0,
            "round {}: expected 0 entries, got {}",
            round,
            entry_count(&g)
        );

        let got = query(&mut g, rect(0, 0, 63, 63));
        assert!(
            got.len() == 0,
            "round {}: expected an empty grid, got {}",
            round,
            got.len()
        );
    }

    destroy(&mut g);
}

#[test]
fn test_clear_keeps_the_allocations() {
    // (allocator-live-count check dropped in the Rust port; the length
    // no-growth assertions below are kept, which is what the original version
    // really tracks.)
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 32, 32);
    for i in 0..50 {
        let x = (i % 8) as i32;
        let y = (i / 8) as i32;
        attach(&mut g, rect(x, y, x + 1, y + 1), i); // 2x2
    }
    // 32x32 = 1024 cells, past Default_Max_Span, so this one is an overflow
    // object and costs a single entry.
    attach(&mut g, rect(0, 0, 31, 31), 999);
    assert_eq!(count(&g), 51);
    assert_eq!(entry_count(&g), 50 * 4 + 1);

    let entries_len = g.entries.len();
    let runs_len = g.runs.len();
    let cells_len = g.cells.len();

    clear(&mut g);
    assert_eq!(count(&g), 0);
    assert_eq!(entry_count(&g), 0);
    assert_eq!(g.entries.len(), entries_len);
    assert_eq!(g.runs.len(), runs_len);
    assert_eq!(g.cells.len(), cells_len);
    assert_eq!(g.overflow.len(), 0);

    let got = query(&mut g, rect(0, 0, 31, 31));
    assert!(
        got.len() == 0,
        "clear must empty every query, got {}",
        got.len()
    );
    assert_eq!(occupancy(&g, cell(0, 0)), 0);

    // refilling works and does not grow anything
    for i in 0..50 {
        let x = (i % 8) as i32;
        let y = (i / 8) as i32;
        attach(&mut g, rect(x, y, x + 1, y + 1), i);
    }
    assert_eq!(count(&g), 50);
    assert_eq!(entry_count(&g), 200);
    assert_eq!(g.entries.len(), entries_len);
    assert_eq!(g.runs.len(), runs_len);

    let got2 = query(&mut g, rect(0, 0, 7, 7));
    assert!(
        got2.len() == 50,
        "the refilled 8x8 block should be wholly inside the window, got {}",
        got2.len()
    );

    // Both buffers are freed by dropping them (the original test deleted them
    // explicitly before destroy so the count below read zero).
    drop(got);
    drop(got2);
    destroy(&mut g);
}

// ---------------------------------------------------------------------------
// Query plumbing.
// ---------------------------------------------------------------------------

#[test]
fn test_visit_can_stop_the_scan() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 16, 16);
    // defer destroy(&g)

    for i in 0..10 {
        let x = (i % 4) as i32;
        let y = (i / 4) as i32;
        attach(&mut g, rect(x, y, x, y), i);
    }

    // Note: the original's function literals capture nothing, so a visit can
    // only reach the outside world through its user_data parameter -- which is
    // exactly what for_each's signature is built around.
    let mut counter = Counter { seen: 0, limit: 3 };
    for_each(
        &mut g,
        rect(0, 0, 15, 15),
        &mut counter,
        |ctx, _data, _handle| {
            ctx.seen += 1;
            ctx.seen < ctx.limit
        },
    );
    assert!(
        counter.seen == 3,
        "a visit returning false should stop after 3, saw {}",
        counter.seen
    );

    // a visit that never stops sees everything, once each
    counter.limit = 100;
    counter.seen = 0;
    for_each(
        &mut g,
        rect(0, 0, 15, 15),
        &mut counter,
        |ctx, _data, _handle| {
            ctx.seen += 1;
            true
        },
    );
    assert!(
        counter.seen == 10,
        "a full scan should visit 10 objects, saw {}",
        counter.seen
    );

    // the handle handed to visit is the one attach returned
    let h = attach(&mut g, rect(9, 9, 9, 9), 777);
    let mut handle_ctx = Handle_Probe {
        handle: 0,
        data: 0,
        found: false,
    };
    for_each(
        &mut g,
        rect(9, 9, 9, 9),
        &mut handle_ctx,
        |ctx, data, handle| {
            ctx.handle = handle;
            ctx.data = *data;
            ctx.found = true;
            false
        },
    );
    assert!(handle_ctx.found, "the visit should have run");
    assert_eq!(handle_ctx.handle, h);
    assert_eq!(handle_ctx.data, 777);
    detach(&mut g, h);

    destroy(&mut g);
}

// Counter / Handle_Probe stand in for the original's anonymous context structs.
struct Counter {
    seen: i64,
    limit: i64,
}

struct Handle_Probe {
    handle: i32,
    data: i64,
    found: bool,
}

#[test]
fn test_all_three_query_forms_agree() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 32, 32);
    // defer destroy(&g)

    for i in 0..40 {
        let x = ((i % 8) as i32) * 3;
        let y = ((i / 8) as i32) * 5;
        attach(&mut g, rect(x, y, x + 1, y + 1), i); // 2x2
    }
    attach(&mut g, rect(10, 10, 25, 25), 1000); // overflow (256 cells == max_span, so inline)
    attach(&mut g, rect(0, 0, 20, 20), 1001); // 441 cells > max_span, so overflow

    let queries = [
        rect(0, 0, 0, 0),
        rect(5, 5, 12, 9),
        rect(0, 0, 31, 31),
        rect(30, 30, 31, 31),
        rect(100, 100, 200, 200),
        rect(15, 0, 15, 31),
    ];

    for r in queries {
        let via_query = query(&mut g, r);

        let mut via_into: Vec<i64> = Vec::new();
        let via_into_result = query_into(&mut g, r, &mut via_into);

        let mut via_for_each: Vec<i64> = Vec::new();
        collect_ids(&mut g, r, &mut via_for_each);

        assert!(
            via_query.len() == via_into_result.len(),
            "query {:?}: query gave {}, query_into gave {}",
            r,
            via_query.len(),
            via_into_result.len()
        );
        assert!(
            via_query.len() == via_for_each.len(),
            "query {:?}: query gave {}, for_each gave {}",
            r,
            via_query.len(),
            via_for_each.len()
        );

        let mut a = id_range(via_query.len() as i64);
        let mut b = id_range(via_into_result.len() as i64);
        let mut c = id_range(via_for_each.len() as i64);
        for i in 0..via_query.len() {
            a[i] = via_query[i];
        }
        for i in 0..via_into_result.len() {
            b[i] = via_into_result[i];
        }
        for i in 0..via_for_each.len() {
            c[i] = via_for_each[i];
        }
        expect_same_ids(&mut a, &mut b, "query vs query_into");
        expect_same_ids(&mut a, &mut c, "query vs for_each");
    }

    // query_into appends: a second call without a reset doubles the buffer.
    // Both return values are views into `buffer`, which owns the memory, so
    // deleting either of them would be a double free -- only the buffer goes.
    let mut buffer: Vec<i64> = Vec::new();
    {
        let first = query_into(&mut g, rect(0, 0, 0, 0), &mut buffer);
        // Two objects cover the origin cell: the lattice's own 2x2 at (0,0) and
        // the 21x21 overflow object that starts there.
        assert!(
            first.len() == 2,
            "the origin cell holds two objects, got {}",
            first.len()
        );
    }
    {
        let second = query_into(&mut g, rect(0, 0, 0, 0), &mut buffer);
        assert!(
            second.len() == 4,
            "query_into must append, got {}",
            second.len()
        );
        assert!(
            std::ptr::eq(&second[0], &buffer[0]),
            "the result is a view into the caller's buffer"
        );
    }

    destroy(&mut g);
}

#[test]
fn test_query_stamp_wraps_without_duplicating() {
    let mut g = Grid::<i32, i64>::default();
    init(&mut g, 8, 8);
    // defer destroy(&g)

    attach(&mut g, rect(2, 2, 3, 3), 1);

    // Pretend the counter is about to wrap and that some run is already
    // stamped with the id the post-wrap query will use. Without the flush
    // the object would be mistaken for a duplicate and silently dropped.
    g.query_id = 0xFFFFFFFF;
    for run in g.runs.iter_mut() {
        run.mark = 1;
    }

    let mut seen: Vec<i64> = Vec::new();
    collect_ids(&mut g, rect(0, 0, 7, 7), &mut seen);
    assert!(
        seen.len() == 1,
        "the wrapping query must still find the object, got {}",
        seen.len()
    );
    assert_eq!(g.query_id, 1);

    // and the next query is not confused either
    seen.clear(); // resize(&seen, 0)
    collect_ids(&mut g, rect(0, 0, 7, 7), &mut seen);
    assert!(
        seen.len() == 1,
        "the query after the wrap must find it once, got {}",
        seen.len()
    );
    assert_eq!(g.query_id, 2);

    destroy(&mut g);
}

// ---------------------------------------------------------------------------
// The generic index type.
// ---------------------------------------------------------------------------

#[test]
fn test_small_index_type() {
    // A 32x32 grid and a few hundred entries both fit comfortably under
    // i16's maximum, so the whole package instantiates at half the size.
    let mut g = Grid::<i16, i64>::default();
    init_with(&mut g, 32, 32, 16);
    // defer destroy(&g)

    assert_eq!(cell_count(&g), 32 * 32);
    assert!(
        g.cells[0] == nil_index::<i16>(),
        "i16 nil is i16's max value"
    );

    let mut handles: Vec<i16> = Vec::new();
    for i in 0..100i64 {
        let x = (i % 10) as i16;
        let y = (i / 10) as i16;
        handles.push(attach(
            &mut g,
            Cell_Rect {
                min: Cell { x, y },
                max: Cell { x: x + 1, y: y + 1 },
            },
            i,
        ));
    }
    assert_eq!(count(&g), 100);
    assert_eq!(entry_count(&g), 400);

    for (i, h) in handles.iter().enumerate() {
        assert!(is_attached(&g, *h) == true, "handle {} should be live", i);
        assert!(detach(&mut g, *h) == true, "handle {} should detach", i);
    }
    assert_eq!(count(&g), 0);
    assert_eq!(entry_count(&g), 0);
    assert!(!is_attached(&g, nil_index::<i16>()), "nil is not attached");

    destroy(&mut g);
}

#[test]
fn test_value_type_is_stored_by_value() {
    let mut g = Grid::<i32, String>::default();
    init(&mut g, 8, 8);
    // defer destroy(&g)

    attach(&mut g, rect(1, 1, 1, 1), "hello".to_string());
    attach(&mut g, rect(1, 1, 2, 2), "world".to_string());

    let mut seen: Vec<String> = Vec::new();
    query_into(&mut g, rect(1, 1, 2, 2), &mut seen);
    assert!(seen.len() == 2, "expected 2 strings, got {}", seen.len());
    if seen.len() == 2 {
        let (mut found_hello, mut found_world): (bool, bool) = (false, false);
        for s in &seen {
            found_hello = found_hello || s == "hello";
            found_world = found_world || s == "world";
        }
        assert!(found_hello, "should have seen hello");
        assert!(found_world, "should have seen world");
    }

    destroy(&mut g);
}

// ---------------------------------------------------------------------------
// The randomized oracle: the primary correctness net.
// ---------------------------------------------------------------------------

// Entity is the oracle's reference record: id for reporting, rect for the
// brute force, handle for probing, live for the scripted mix.
struct Entity {
    id: i64,
    rect: Cell_Rect<i32>,
    handle: i32,
    live: bool,
}

// rand_rect draws a small closed rect, deliberately allowed to hang off
// every edge of the grid so clamping and the overflow path are exercised.
fn rand_rect(gen: &mut Generator, size: i64) -> Cell_Rect<i32> {
    // lo and hi straddle the 32x32 grid on every side, so clamping, the
    // overflow path, and queries that reach outside the grid all get hit.
    let x = int_range(-4, 36, gen) as i32;
    let y = int_range(-4, 36, gen) as i32;
    let w = int_range(0, size, gen) as i32;
    let h = int_range(0, size, gen) as i32;
    Cell_Rect {
        min: Cell { x, y },
        max: Cell { x: x + w, y: y + h },
    }
}

#[test]
fn test_oracle_randomized() {
    let mut state = Xoshiro256_Random_State::default();
    let mut gen = seed_context(&mut state, 0x6B1D_B5EC);

    const N: i64 = 250;
    const GRID: i32 = 32;
    const MAX_SPAN: i64 = 12;

    let mut g = Grid::<i32, i64>::default();
    init_with(&mut g, GRID, GRID, MAX_SPAN);
    // defer destroy(&g)

    // The reference: a list of objects and the cells each one covers. The
    // oracle never consults the grid, it only knows the rects.
    let mut r#ref: Vec<Entity> = Vec::new();
    let mut next_id: i64 = 0;
    let mut handles: Vec<i32> = Vec::new();

    // A scripted mix of attach, move, and detach.
    for _step in 0..N {
        match int_range(0, 9, &mut gen) {
            0..=4 => {
                // attach
                let r = rand_rect(&mut gen, 5);
                let e = Entity {
                    id: next_id,
                    rect: r,
                    handle: attach(&mut g, r, next_id),
                    live: true,
                };
                next_id += 1;
                r#ref.push(e);
                handles.push(r#ref.last().unwrap().handle);
            }
            5..=7 => {
                // move an existing object
                if !r#ref.is_empty() {
                    let i = int_range(0, r#ref.len() as i64, &mut gen);
                    if r#ref[i as usize].live {
                        let r = rand_rect(&mut gen, 5);
                        assert!(
                            r#move(&mut g, r#ref[i as usize].handle, r) == true,
                            "oracle move should succeed"
                        );
                        r#ref[i as usize].rect = r;
                    }
                }
            }
            _ => {
                // detach an existing object
                if !r#ref.is_empty() {
                    let i = int_range(0, r#ref.len() as i64, &mut gen);
                    if r#ref[i as usize].live {
                        assert!(
                            detach(&mut g, r#ref[i as usize].handle) == true,
                            "oracle detach should succeed"
                        );
                        r#ref[i as usize].live = false;
                    }
                }
            }
        }
    }

    let mut live: i64 = 0;
    for e in &r#ref {
        if e.live {
            live += 1;
        }
    }
    assert!(
        count(&g) == live,
        "grid holds {} objects, reference has {}",
        count(&g),
        live
    );

    // Every live object must have recorded exactly the rect the oracle gave
    // it. That identity is what makes the brute-force intersection below a
    // valid reference: the grid is not asked to agree with a clamped copy of
    // the rect, it is asked to agree with the rect itself.
    for e in &r#ref {
        if !e.live {
            continue;
        }
        let (got, ok) = handle_rect(&g, e.handle);
        assert!(ok, "oracle: handle {} should be live", e.id);
        assert!(
            cell_rect_equal(got, e.rect) == true,
            "oracle: object {} recorded as {:?}, reference says {:?}",
            e.id,
            got,
            e.rect
        );
    }

    // Now the queries. Brute force, straight from the documented rule: an
    // object is reported iff the part of it inside the field intersects the
    // part of the query inside the field. Both clamps are recomputed here
    // from GRID so the oracle never asks the implementation to agree with
    // itself.
    for q in 0..200 {
        let r = rand_rect(&mut gen, 24);
        let window = Cell_Rect {
            min: Cell {
                x: i32::max(r.min.x, 0),
                y: i32::max(r.min.y, 0),
            },
            max: Cell {
                x: i32::min(r.max.x, GRID - 1),
                y: i32::min(r.max.y, GRID - 1),
            },
        };

        let got = query(&mut g, r);
        let mut want: Vec<i64> = Vec::new();
        for e in &r#ref {
            if !e.live {
                continue;
            }
            let covered = Cell_Rect {
                min: Cell {
                    x: i32::max(e.rect.min.x, 0),
                    y: i32::max(e.rect.min.y, 0),
                },
                max: Cell {
                    x: i32::min(e.rect.max.x, GRID - 1),
                    y: i32::min(e.rect.max.y, GRID - 1),
                },
            };
            if cell_rect_intersects(covered, window) {
                want.push(e.id);
            }
        }
        let mut got_ids = id_range(got.len() as i64);
        for i in 0..got.len() {
            got_ids[i] = got[i];
        }
        // ids are unique by construction, so a length mismatch means a
        // duplicate slipped through or an object was missed. Report the
        // grid's own view of every object the oracle wanted, so a failure
        // says whether the object is on the overflow list, what rect the
        // grid holds for it, and whether its cells are linked.
        if got.len() != want.len() {
            for e in &r#ref {
                if !e.live {
                    continue;
                }
                let covered = Cell_Rect {
                    min: Cell {
                        x: i32::max(e.rect.min.x, 0),
                        y: i32::max(e.rect.min.y, 0),
                    },
                    max: Cell {
                        x: i32::min(e.rect.max.x, GRID - 1),
                        y: i32::min(e.rect.max.y, GRID - 1),
                    },
                };
                if !cell_rect_intersects(covered, window) {
                    continue;
                }
                let (gr, live) = handle_rect(&g, e.handle);
                let mut on_overflow = false;
                for id in &g.overflow {
                    on_overflow = on_overflow || *id == e.handle;
                }
                assert!(
                    false,
                    "oracle query {} {:?}: object {} should be reported; live={} overflow={} stored={:?} ref={:?} cells={}",
                    q,
                    r,
                    e.id,
                    live,
                    on_overflow,
                    gr,
                    e.rect,
                    entry_count(&g)
                );
            }
        }
        assert!(
            got.len() == want.len(),
            "oracle query {} {:?}: got {} ids {:?}, want {}",
            q,
            r,
            got.len(),
            got_ids,
            want.len()
        );
        expect_same_ids(&mut got_ids, &mut want, "oracle query");
        drop(got);
        drop(got_ids);
        drop(want);
    }

    destroy(&mut g);
}

// ---------------------------------------------------------------------------
// Memory.
// ---------------------------------------------------------------------------

// Nothing may leak across init (incl. re-init), attach, move, detach, every
// query form, clear, and destroy.
//
// (Rust port: the original's live-allocation tracker and assertion are
// dropped — Drop owns the freeing — but the whole exercise below is kept as
// the behavioral pass.)
#[test]
fn test_no_leaks() {
    for round in 0..5 {
        let mut g = Grid::<i32, i64>::default();
        init_with(&mut g, 32, 32, 8);

        let mut handles: Vec<i32> = Vec::new();
        for i in 0..60i64 {
            let x = (i % 16) as i32;
            let y = (i / 16) as i32;
            handles.push(attach(&mut g, rect(x, y, x + 1, y + 1), i));
        }
        // an overflow object and a fully out-of-bounds one
        handles.push(attach(&mut g, rect(4, 4, 20, 20), 900));
        handles.push(attach(&mut g, rect(-40, -40, -5, -5), 901));

        for _step in 0..4 {
            // every query form, each freed with the right allocator
            let a = query(&mut g, rect(0, 0, 31, 31));
            let a_len = a.len();
            drop(a);
            let b = query(&mut g, rect(0, 0, 31, 31)); // the original drew from the ambient default here
            drop(b);
            let mut c: Vec<i64> = Vec::new();
            let cc = query_into(&mut g, rect(0, 0, 31, 31), &mut c);
            assert!(cc.len() == a_len, "query_into should match query");
            drop(c);

            // moves that grow, shrink, and cross the cap
            for (i, h) in handles.iter().enumerate() {
                r#move(
                    &mut g,
                    *h,
                    rect(
                        (i as i32) % 20,
                        (i as i32) % 20,
                        (i as i32) % 20 + 2,
                        (i as i32) % 20 + 2,
                    ),
                );
            }
            for h in &handles {
                detach(&mut g, *h);
            }
            handles.clear(); // the original reset it to length 0
            for i in 0..30i64 {
                let x = (i % 8) as i32;
                let y = (i / 8) as i32;
                handles.push(attach(&mut g, rect(x, y, x + 2, y + 2), i));
            }
        }

        clear(&mut g);
        destroy(&mut g);
        let _ = round;
    }
}

// Every grid allocation must come from the caller-supplied allocator and
// never the ambient one, and everything must be freed on destroy.
//
// (Rust port: the original's two live-count assertions are dropped —
// with no allocator plumbing the grid cannot touch any ambient allocator by
// construction, and Drop frees everything; the behavioral body is kept.)
#[test]
fn test_allocator_respected() {
    let mut g = Grid::<i32, i64>::default();
    init_with(&mut g, 32, 32, 4);
    // `handles` was deliberately allocated outside the grid's own storage in
    // the original: the point of the test is that grid_buckets itself never
    // reaches for the ambient allocator.
    let mut handles: Vec<i32> = Vec::new();
    for i in 0..100i64 {
        let x = (i % 10) as i32;
        let y = (i / 10) as i32;
        handles.push(attach(&mut g, rect(x, y, x + 1, y + 1), i));
    }
    // an overflow object, so the overflow list is exercised too
    handles.push(attach(&mut g, rect(0, 0, 30, 30), 999));
    assert!(count(&g) == 101, "expected 101 objects, got {}", count(&g));

    let got = query(&mut g, rect(0, 0, 31, 31)); // allocator = user_alloc
    assert!(got.len() == 101, "expected 101 results, got {}", got.len());
    drop(got);

    // A caller-owned result buffer managed its own memory in the original, so
    // it needed no special-sized free.
    let mut buffer: Vec<i64> = Vec::new();
    let res = query_into(&mut g, rect(0, 0, 31, 31), &mut buffer);
    assert!(
        res.len() == 101,
        "expected 101 results from query_into, got {}",
        res.len()
    );
    drop(buffer);

    for h in &handles {
        detach(&mut g, *h);
    }
    clear(&mut g);
    destroy(&mut g);

    // user_left/ambient_left live-count checks dropped in the Rust port.
}
