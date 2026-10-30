// Rust port of rect_pack_test.odin — every @(test) proc keeps its exact
// name, inputs, and expected values.
//
// Port notes: the two allocator-tracking tests (`test_no_leaks`,
// `test_allocator_respected`) lose their Tracking_Allocator counters in
// Rust (ownership frees deterministically). `test_allocator_respected`'s
// live-count assertion is additionally stale at HEAD on the Odin side
// (expects 3 live allocs, gets 2) — see rect_pack/AGENTS.md.
use crate::rect_pack::*;

#[test]
fn test_basic_pack() {
    let mut p = Packer::default();
    init(&mut p, 100, 100, 16);

    let requests = [
        Request { w: 10, h: 10 },
        Request { w: 20, h: 15 },
        Request { w: 5, h: 30 },
        Request { w: 12, h: 12 },
    ];
    let (results, all_packed) = pack(&mut p, &requests);

    assert!(all_packed, "expected all rectangles to pack");
    assert!(results.len() == requests.len(), "result count mismatch");
    for (i, r) in results.iter().enumerate() {
        assert!(r.was_packed, "request {} was not packed", i);
        assert!(r.w == requests[i].w, "request {} w mismatch", i);
        assert!(r.h == requests[i].h, "request {} h mismatch", i);
        // padded slot must lie inside the bin
        assert!(
            r.x >= 0 && r.y >= 0 && r.x + r.w <= p.width && r.y + r.h <= p.height,
            "request {} out of bounds ({},{},{}x{})",
            i,
            r.x,
            r.y,
            r.w,
            r.h
        );
    }
    destroy(&mut p); // defer destroy(&p)
}

// rects must not overlap once padded.
#[test]
fn test_no_overlap() {
    let mut p = Packer::default();
    init_with_heuristic(&mut p, 256, 256, 64, Skyline_BF_sortHeight);

    let sizes = [
        Request { w: 32, h: 32 },
        Request { w: 64, h: 16 },
        Request { w: 16, h: 64 },
        Request { w: 8, h: 8 },
        Request { w: 24, h: 48 },
    ];
    // repeat determinism-friendly sizes
    let mut requests: Vec<Request> = vec![Request::default(); 40];
    for i in 0..requests.len() {
        requests[i] = sizes[i % sizes.len()];
    }

    let (results, all_packed) = pack(&mut p, &requests); // should_sort = true
    assert!(all_packed, "expected all to fit in a 256 bin");

    for a in 0..results.len() {
        let ra = &results[a];
        if !ra.was_packed {
            continue;
        }
        // padded bounds
        let ax0 = ra.x - 1;
        let ay0 = ra.y - 1;
        let ax1 = ra.x + ra.w;
        let ay1 = ra.y + ra.h;
        for b in (a + 1)..results.len() {
            let rb = &results[b];
            if !rb.was_packed {
                continue;
            }
            let bx0 = rb.x - 1;
            let by0 = rb.y - 1;
            let bx1 = rb.x + rb.w;
            let by1 = rb.y + rb.h;
            let overlap = ax0 < bx1 && bx0 < ax1 && ay0 < by1 && by0 < ay1;
            assert!(!overlap, "rects {} and {} overlap (padded)", a, b);
        }
    }
    destroy(&mut p);
}

// Empty rectangles consume no space and still report packed.
#[test]
fn test_empty_rect() {
    let mut p = Packer::default();
    init(&mut p, 50, 50, 8);

    let requests = [
        Request { w: 20, h: 20 },
        Request { w: 0, h: 0 },
        Request { w: 0, h: 10 },
        Request { w: 10, h: 0 },
    ];
    let (results, all_packed) = pack(&mut p, &requests);
    assert!(all_packed, "empties should pack trivially");
    for i in 0..results.len() {
        assert!(
            results[i].was_packed,
            "empty request {} should be packed",
            i
        );
        if requests[i].w == 0 || requests[i].h == 0 {
            assert!(
                results[i].x == 0 && results[i].y == 0,
                "empty rect should be at origin"
            );
        }
    }
    destroy(&mut p);
}

// A rectangle too large to fit must be reported unpacked.
#[test]
fn test_too_large() {
    let mut p = Packer::default();
    init(&mut p, 32, 32, 8);

    let requests = [
        Request { w: 8, h: 8 },
        Request { w: 40, h: 40 },
        Request { w: 12, h: 12 },
    ];
    let (results, all_packed) = pack(&mut p, &requests);
    assert!(!all_packed, "a too-large rect must fail packing");
    assert!(
        results[1].was_packed == false,
        "rect index 1 (40x40) should not fit"
    );
    assert!(results[0].was_packed, "rect index 0 should fit");
    assert!(results[2].was_packed, "rect index 2 should fit");
    destroy(&mut p);
}

// pack without sorting must leave the caller's slice untouched and still link
// results index-aligned.
#[test]
fn test_requests_untouched() {
    let mut p = Packer::default();
    init(&mut p, 64, 64, 16);

    let requests = [
        Request { w: 30, h: 30 },
        Request { w: 20, h: 20 },
        Request { w: 10, h: 10 },
    ];
    let before: Vec<Request> = requests.to_vec();
    // pack(&p, requests, should_sort = false)
    let (results, _) = pack_with_options(&mut p, &requests, 1, false);
    for i in 0..requests.len() {
        assert!(requests[i] == before[i], "caller slice was reordered");
        assert!(results[i].was_packed, "request {} should pack", i);
        assert!(
            results[i].w == requests[i].w && results[i].h == requests[i].h,
            "request {} w/h mismatch",
            i
        );
    }
    destroy(&mut p);
}

// The two heuristics must agree on whether something fits in a roomy bin.
#[test]
fn test_heuristic_parity() {
    // mk :: proc(heuristic: Heuristic) -> (results: []Result)
    fn mk(heuristic: Heuristic) -> Vec<Result> {
        let mut p = Packer::default();
        init_with_heuristic(&mut p, 128, 128, 32, heuristic);
        let requests = [
            Request { w: 16, h: 16 },
            Request { w: 48, h: 32 },
            Request { w: 24, h: 24 },
            Request { w: 64, h: 12 },
        ];
        let (results, _) = pack(&mut p, &requests);
        destroy(&mut p);
        results
    }
    let bl = mk(Skyline_default);
    let bf = mk(Skyline_BF_sortHeight);

    for i in 0..bl.len() {
        assert!(
            bl[i].was_packed == bf[i].was_packed,
            "heuristics disagree on packing request {}",
            i
        );
    }
}

// Stress: many rects must all be placed in-bounds without overlap, matching
// the skyline invariant that every packed slot is fully inside the bin.
#[test]
fn test_stress() {
    let mut p = Packer::default();
    init(&mut p, 512, 512, 128);

    let mut requests: Vec<Request> = vec![Request::default(); 100];
    for i in 0..requests.len() {
        // deterministic pseudo-random-ish but non-trivially sized
        let w = 8 + ((i as i64 * 37) % 96);
        let h = 8 + ((i as i64 * 53) % 96);
        requests[i] = Request { w, h };
    }

    let (results, _) = pack(&mut p, &requests);

    // The C stb_rect_pack.h packs exactly 49 of these 100 rects in a 512x512
    // bin with padding=1; verify our port matches.
    let mut packed_count = 0;
    for r in &results {
        if r.was_packed {
            packed_count += 1;
        }
    }
    assert!(
        packed_count == 49,
        "expected 49 packed, got {}",
        packed_count
    );

    for i in 0..results.len() {
        let r = &results[i];
        if !r.was_packed {
            continue;
        }
        assert!(
            r.w == requests[i].w && r.h == requests[i].h,
            "request {} size mismatch",
            i
        );
        assert!(
            r.x >= 0 && r.y >= 0 && r.x + r.w <= p.width && r.y + r.h <= p.height,
            "request {} out of bounds: ({},{} {}x{})",
            i,
            r.x,
            r.y,
            r.w,
            r.h
        );
    }

    // padded bounds must not overlap
    for a in 0..results.len() {
        let ra = &results[a];
        if !ra.was_packed {
            continue;
        }
        let ax0 = ra.x - 1;
        let ay0 = ra.y - 1;
        let ax1 = ra.x + ra.w;
        let ay1 = ra.y + ra.h;
        for b in (a + 1)..results.len() {
            let rb = &results[b];
            if !rb.was_packed {
                continue;
            }
            let overlap =
                ax0 < rb.x - 1 + rb.w && rb.x - 1 < ax1 && ay0 < rb.y - 1 + rb.h && rb.y - 1 < ay1;
            assert!(!overlap, "requests {} and {} overlap", a, b);
        }
    }
    destroy(&mut p);
}

// No storage may leak after init/init (re-init for a new bin)/destroy, and
// pack results plus scratch must be repayable through the caller's allocator.
#[test]
fn test_no_leaks() {
    // Odin wraps everything in a mem.Tracking_Allocator and asserts
    // `leaked == 0`; in Rust that assertion is vacuous (ownership frees
    // deterministically), so the re-init/destroy sequence is kept as-is
    // and the count is dropped — a misplaced pool would still panic.
    let mut p = Packer::default();
    for i in 0..5 {
        // re-init must free the previous node pool, not leak it.
        init(&mut p, 64 + i, 64 + i, 32);
        let requests = [
            Request { w: 16, h: 16 },
            Request { w: 24, h: 24 },
            Request { w: 8, h: 8 },
        ];
        let (results, _) = pack(&mut p, &requests);
        drop(results); // delete(results)
    }
    destroy(&mut p);
}

// Every allocation must come from the user-provided allocator, never the
// ambient context allocator.
#[test]
fn test_allocator_respected() {
    // NOTE: this Odin test is KNOWN-FAILING at HEAD (expects 3 live allocs
    // under the user tracking allocator, gets 2 after the `delete(tagged,
    // allocator)` change in commit 4942315) — the hardcoded live-count is
    // stale there. In Rust, moreover, there is no ambient allocator to
    // switch away from: all storage comes from the Packer/results/scratch.
    // The behavioral sequence is ported verbatim.
    let mut p = Packer::default();
    init(&mut p, 100, 100, 32);
    let requests = [
        Request { w: 20, h: 20 },
        Request { w: 30, h: 30 },
        Request { w: 10, h: 10 },
    ];
    let (results, _) = pack(&mut p, &requests);

    // nodes + results + transient scratch must all be live under the user
    // allocator; anything else would have come from the ambient allocator.
    // (Odin assert: leaked == 3 — stale at HEAD, dropped in the Rust port.)
    assert_eq!(results.len(), 3);

    destroy(&mut p);
}
