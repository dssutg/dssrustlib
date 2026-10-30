use crate::octree::*;

#[allow(unused_imports)]
use std;

// Test world: a 256^3 cube centered on the origin.
const TEST_WORLD: Box = Box {
    min: Point {
        x: -128.0,
        y: -128.0,
        z: -128.0,
    },
    max: Point {
        x: 128.0,
        y: 128.0,
        z: 128.0,
    },
};

// ---------------------------------------------------------------------------
// Rust port of the core:math/rand subset the Odin tests use: the xoshiro256**
// backend (xoshiro256_random_generator / reset_u64, one xoshiro256** step per
// uint64 draw) and the uint32 / int31 / int31_max / float32 / float32_range
// draw chain of rand.odin, mirroring core:math/rand exactly.
// ---------------------------------------------------------------------------

// The state for a xoshiro256** pseudorandom generator.
#[derive(Default)]
struct Xoshiro256_Random_State {
    s: [u64; 4],
}

// Generator stands in for Odin's `rand.Generator`: it wraps the shared state
// and draws from the xoshiro256** backend, so successive calls that pass the
// same generator continue the random stream.
struct Generator<'a> {
    data: &'a mut Xoshiro256_Random_State,
}

fn xoshiro256_random_generator(state: &mut Xoshiro256_Random_State) -> Generator<'_> {
    Generator { data: state }
}

// The .Read path of xoshiro256_random_generator_proc for an 8-byte
// destination: one xoshiro256** output function and state transition, with
// the lazy all-zero-state init of the Odin backend.
fn read_u64(r: &mut Xoshiro256_Random_State) -> u64 {
    if (r.s[0] | r.s[1] | r.s[2] | r.s[3]) == 0 {
        // Odin lazily initializes an all-zero state from the cycle counter;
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

// splitmix64 seeding of the xoshiro256** backend's state (Odin backend
// helper named `init` inside rand_xoshiro256.odin; renamed here because
// `init` is the octree's own lifecycle proc).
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

// Generates a random 32 bit value using the provided random number generator.
// Odin truncates the 64-bit draw: u32(uint64(gen)).
fn uint32(gen: &mut Generator) -> u32 {
    let v = uint64(gen);
    v as u32
}

// Generates a random 31 bit value using the provided random number generator.
fn int31(gen: &mut Generator) -> i32 {
    let v = uint32(gen);
    ((v << 1) >> 1) as i32
}

// Generates a random 31 bit value in the range `[0, n)` using the provided
// random number generator.
//
// WARNING: Panics if n is less than or equal to 0
fn int31_max(n: i32, gen: &mut Generator) -> i32 {
    if n <= 0 {
        panic!("Invalid argument to int31_max");
    }
    if n & (n - 1) == 0 {
        return int31(gen) & (n - 1);
    }
    let max: i32 = ((1u32 << 31) - 1 - ((1u32 << 31) % (n as u32))) as i32;
    let mut v = int31(gen);
    while v > max {
        v = int31(gen);
    }
    v % n
}

// Generates a random single floating point value in the range `[0, 1)` using
// the provided random number generator.
fn float32(gen: &mut Generator) -> f32 {
    (int31_max(1 << 24, gen) as f32) / (1 << 24) as f32
}

// Generates a random single floating point value in the range `[low, high)`
// using the provided random number generator.
fn float32_range(low: f32, high: f32, gen: &mut Generator) -> f32 {
    assert!(low <= high, "low must be lower than or equal to high");
    let mut val = (high - low) * float32(gen) + low;
    if val >= high {
        // math.F32_EPSILON: the smallest number such that `1.0 + eps != 1.0`.
        val = f32::max(low, high * (1.0 - f32::EPSILON));
    }
    val
}

// seed_context builds an explicitly seeded xoshiro256** PRNG living in state.
fn seed_context<'a>(state: &'a mut Xoshiro256_Random_State, seed: u64) -> Generator<'a> {
    let mut gen = xoshiro256_random_generator(state);
    reset_u64(seed, &mut gen);
    gen
}

// rand_box draws an AABB with each min corner in [min_lo, min_hi) and each
// extent in [size_lo, size_hi). Extents and corners deliberately wander
// outside the octree root in some tests to exercise loose storage.
fn rand_box(gen: &mut Generator, min_lo: f32, min_hi: f32, size_lo: f32, size_hi: f32) -> Box {
    let p = Point {
        x: float32_range(min_lo, min_hi, gen),
        y: float32_range(min_lo, min_hi, gen),
        z: float32_range(min_lo, min_hi, gen),
    };
    let s = Point {
        x: float32_range(size_lo, size_hi, gen),
        y: float32_range(size_lo, size_hi, gen),
        z: float32_range(size_lo, size_hi, gen),
    };
    Box {
        min: p,
        max: Point {
            x: p.x + s.x,
            y: p.y + s.y,
            z: p.z + s.z,
        },
    }
}

fn ids_of(items: &[Item<isize>]) -> Vec<isize> {
    // make([]int, len(items)): a zero-filled slice of the same length.
    let mut out: Vec<isize> = vec![0; items.len()];
    for (i, it) in items.iter().enumerate() {
        out[i] = it.data;
    }
    out
}

fn ray_ids_of(hits: &[Ray_Hit<isize>]) -> Vec<isize> {
    let mut out: Vec<isize> = vec![0; hits.len()];
    for (i, h) in hits.iter().enumerate() {
        out[i] = h.data;
    }
    out
}

fn sort_ids(s: &mut Vec<isize>) {
    s.sort();
}

// expect_same_ids asserts got and want hold the same set of ids. Neither
// order nor duplicates are expected, so both are sorted then compared.
fn expect_same_ids(got: &mut Vec<isize>, want: &mut Vec<isize>, what: &str) {
    sort_ids(got);
    sort_ids(want);
    assert!(
        got.len() == want.len(),
        "{}: got {} ids, want {}",
        what,
        got.len(),
        want.len()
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

#[test]
fn test_defaults() {
    assert!(
        Default_Item_Capacity == 8,
        "Default_Item_Capacity should be 8"
    );
    assert!(Default_Max_Depth == 8, "Default_Max_Depth should be 8");

    let mut o: Octree<isize> = Octree::default();
    init(&mut o, TEST_WORLD); // default capacity/depth and default context allocator
    assert!(
        o.item_capacity == Default_Item_Capacity,
        "init should honour Default_Item_Capacity"
    );
    assert!(
        o.max_depth == Default_Max_Depth,
        "init should honour Default_Max_Depth"
    );

    assert!(
        box_contains_point(
            TEST_WORLD,
            Point {
                x: 0.0,
                y: 0.0,
                z: 0.0
            }
        ),
        "origin inside world"
    );
    assert!(
        box_contains_point(
            TEST_WORLD,
            Point {
                x: 128.0,
                y: 128.0,
                z: 128.0
            }
        ),
        "max corner is inclusive"
    );
    assert!(
        box_contains_point(
            TEST_WORLD,
            Point {
                x: -128.0,
                y: -128.0,
                z: -128.0
            }
        ),
        "min corner is inclusive"
    );
    assert!(
        box_contains_point(
            TEST_WORLD,
            Point {
                x: 128.5,
                y: 0.0,
                z: 0.0
            }
        ) == false,
        "just past max corner is outside"
    );
    assert!(
        box_contains_box(
            TEST_WORLD,
            Box {
                min: Point {
                    x: 1.0,
                    y: 1.0,
                    z: 1.0
                },
                max: Point {
                    x: 2.0,
                    y: 2.0,
                    z: 2.0
                }
            }
        ),
        "small box inside world"
    );
    assert!(
        box_intersects(
            Box {
                min: Point {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0
                },
                max: Point {
                    x: 10.0,
                    y: 10.0,
                    z: 10.0
                }
            },
            Box {
                min: Point {
                    x: 10.0,
                    y: 10.0,
                    z: 10.0
                },
                max: Point {
                    x: 20.0,
                    y: 20.0,
                    z: 20.0
                }
            }
        ),
        "touching boxes intersect"
    );
}

#[test]
fn test_insert_basic_and_query_box() {
    let mut o: Octree<isize> = Octree::default();
    init(&mut o, TEST_WORLD);

    insert(
        &mut o,
        Box {
            min: Point {
                x: 10.0,
                y: 10.0,
                z: 10.0,
            },
            max: Point {
                x: 20.0,
                y: 20.0,
                z: 20.0,
            },
        },
        100,
    );
    insert(
        &mut o,
        Box {
            min: Point {
                x: 40.0,
                y: 40.0,
                z: 40.0,
            },
            max: Point {
                x: 50.0,
                y: 50.0,
                z: 50.0,
            },
        },
        200,
    );
    insert(
        &mut o,
        Box {
            min: Point {
                x: 90.0,
                y: 90.0,
                z: 90.0,
            },
            max: Point {
                x: 95.0,
                y: 95.0,
                z: 95.0,
            },
        },
        300,
    );

    assert!(count(&o) == 3, "expected 3 items, got {}", count(&o));

    // a query covering only the first item's region finds exactly it
    let got = query_box(
        &o,
        Box {
            min: Point {
                x: 5.0,
                y: 5.0,
                z: 5.0,
            },
            max: Point {
                x: 25.0,
                y: 25.0,
                z: 25.0,
            },
        },
    );
    assert!(got.len() == 1, "expected 1 hit, got {}", got.len());
    if got.len() == 1 {
        assert!(got[0].data == 100, "expected item 100, got {}", got[0].data);
    }
    drop(got);

    // overlapping the 100/200 seam pulls both in
    let got2 = query_box(
        &o,
        Box {
            min: Point {
                x: 15.0,
                y: 15.0,
                z: 15.0,
            },
            max: Point {
                x: 45.0,
                y: 45.0,
                z: 45.0,
            },
        },
    );
    let mut got2_ids = ids_of(&got2);
    drop(got2);
    let mut want2: Vec<isize> = vec![100, 200];
    expect_same_ids(&mut got2_ids, &mut want2, "seam query");

    // a box entirely outside the world finds nothing
    let got3 = query_box(
        &o,
        Box {
            min: Point {
                x: 1000.0,
                y: 1000.0,
                z: 1000.0,
            },
            max: Point {
                x: 2000.0,
                y: 2000.0,
                z: 2000.0,
            },
        },
    );
    assert!(
        got3.len() == 0,
        "off-world query should be empty, got {}",
        got3.len()
    );
    drop(got3);
}

#[test]
fn test_subdivision_cluster() {
    // Small bucket forces deep subdivision of a dense cluster. Items sit on a
    // 3x3x3 lattice whose 2-unit boxes are separated by 2-unit gaps, so a
    // tight corner query sees only a subset.
    let mut o: Octree<isize> = Octree::default();
    init_with(&mut o, TEST_WORLD, 2, 5);

    for i in 0..27isize {
        let x = (i % 3) as f32 * 4.0;
        let y = ((i / 3) % 3) as f32 * 4.0;
        let z = (i / 9) as f32 * 4.0;
        insert(
            &mut o,
            Box {
                min: Point { x, y, z },
                max: Point {
                    x: x + 2.0,
                    y: y + 2.0,
                    z: z + 2.0,
                },
            },
            i,
        );
    }
    assert!(count(&o) == 27, "expected 27 items, got {}", count(&o));
    assert!(
        node_count(&o) > 1,
        "dense cluster should subdivide, node_count={}",
        node_count(&o)
    );

    // every item in the cluster is still reachable
    let got = query_box(
        &o,
        Box {
            min: Point {
                x: -1.0,
                y: -1.0,
                z: -1.0,
            },
            max: Point {
                x: 11.0,
                y: 11.0,
                z: 11.0,
            },
        },
    );
    let mut got_ids = ids_of(&got);
    drop(got);
    let mut want: Vec<isize> = vec![0; 27];
    for i in 0..27isize {
        want[i as usize] = i;
    }
    expect_same_ids(&mut got_ids, &mut want, "full cluster retrieval");

    // a tight query in one corner sees only the corner lattice box
    let got2 = query_box(
        &o,
        Box {
            min: Point {
                x: -1.0,
                y: -1.0,
                z: -1.0,
            },
            max: Point {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
        },
    );
    assert!(
        got2.len() == 1 && got2[0].data == 0,
        "corner query should see only item 0, got {}",
        got2.len()
    );
    drop(got2);
}

#[test]
fn test_loose_storage() {
    let mut o: Octree<isize> = Octree::default();
    init_with(&mut o, TEST_WORLD, 4, Default_Max_Depth);

    // out-of-bounds item: stored loosely on the root, still queryable
    insert(
        &mut o,
        Box {
            min: Point {
                x: 295.0,
                y: 295.0,
                z: 295.0,
            },
            max: Point {
                x: 305.0,
                y: 305.0,
                z: 305.0,
            },
        },
        7,
    );
    // world-spanning item: fits no octant either
    insert(
        &mut o,
        Box {
            min: Point {
                x: -200.0,
                y: -200.0,
                z: -200.0,
            },
            max: Point {
                x: 200.0,
                y: 200.0,
                z: 200.0,
            },
        },
        8,
    );

    assert!(count(&o) == 2, "expected 2 loose items, got {}", count(&o));

    let got = query_box(
        &o,
        Box {
            min: Point {
                x: 290.0,
                y: 290.0,
                z: 290.0,
            },
            max: Point {
                x: 310.0,
                y: 310.0,
                z: 310.0,
            },
        },
    );
    assert!(
        got.len() == 1 && got[0].data == 7,
        "off-world query should find loose item, got {:?}",
        got
    );
    drop(got);

    // queries outside the world still reach root-bound items
    let (val, ok) = at_point(
        &o,
        Point {
            x: 300.0,
            y: 300.0,
            z: 300.0,
        },
    );
    assert!(
        ok && val == 7,
        "point lookup should find the loose item, got {:?} ok={:?}",
        val,
        ok
    );

    let sgot = query_sphere(
        &o,
        Point {
            x: 300.0,
            y: 300.0,
            z: 300.0,
        },
        2.0,
    );
    assert!(
        sgot.len() == 1 && sgot[0].data == 7,
        "sphere predicate should reach loose item, got {}",
        sgot.len()
    );
    drop(sgot);

    // a query covering both the stray item and the world-spanning one
    let all = query_box(
        &o,
        Box {
            min: Point {
                x: -250.0,
                y: -250.0,
                z: -250.0,
            },
            max: Point {
                x: 310.0,
                y: 310.0,
                z: 310.0,
            },
        },
    );
    let mut all_ids = ids_of(&all);
    drop(all);
    let mut want: Vec<isize> = vec![7, 8];
    expect_same_ids(
        &mut all_ids,
        &mut want,
        "covering query finds all loose items",
    );
}

#[test]
fn test_query_sphere() {
    let mut o: Octree<isize> = Octree::default();
    init(&mut o, TEST_WORLD);

    insert(
        &mut o,
        Box {
            min: Point {
                x: 10.0,
                y: 10.0,
                z: 10.0,
            },
            max: Point {
                x: 20.0,
                y: 20.0,
                z: 20.0,
            },
        },
        1,
    );
    insert(
        &mut o,
        Box {
            min: Point {
                x: 50.0,
                y: 50.0,
                z: 50.0,
            },
            max: Point {
                x: 60.0,
                y: 60.0,
                z: 60.0,
            },
        },
        2,
    );

    // sphere fully inside item 1
    let got = query_sphere(
        &o,
        Point {
            x: 15.0,
            y: 15.0,
            z: 15.0,
        },
        2.0,
    );
    let mut got_ids = ids_of(&got);
    drop(got);
    let mut want: Vec<isize> = vec![1];
    expect_same_ids(&mut got_ids, &mut want, "sphere inside box");

    // touching the box face (radius 0 at the face) is inclusive
    let got2 = query_sphere(
        &o,
        Point {
            x: 10.0,
            y: 15.0,
            z: 15.0,
        },
        0.0,
    );
    assert!(
        got2.len() == 1,
        "radius-0 face touch should hit, got {}",
        got2.len()
    );
    drop(got2);

    let got3 = query_sphere(
        &o,
        Point {
            x: 9.0,
            y: 15.0,
            z: 15.0,
        },
        0.0,
    );
    assert!(
        got3.len() == 0,
        "radius-0 just off the face should miss, got {}",
        got3.len()
    );
    drop(got3);

    // sphere at the origin, too far from both boxes
    let got4 = query_sphere(
        &o,
        Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        5.0,
    );
    assert!(
        got4.len() == 0,
        "distant sphere should miss, got {}",
        got4.len()
    );
    drop(got4);

    // wraparound sphere covering both
    let got5 = query_sphere(
        &o,
        Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        100.0,
    );
    let mut got5_ids = ids_of(&got5);
    drop(got5);
    let mut want5: Vec<isize> = vec![1, 2];
    expect_same_ids(&mut got5_ids, &mut want5, "wraparound sphere");
}

#[test]
fn test_query_point_and_at_point() {
    let mut o: Octree<isize> = Octree::default();
    init(&mut o, TEST_WORLD);

    insert(
        &mut o,
        Box {
            min: Point {
                x: 10.0,
                y: 10.0,
                z: 10.0,
            },
            max: Point {
                x: 20.0,
                y: 20.0,
                z: 20.0,
            },
        },
        1,
    );
    insert(
        &mut o,
        Box {
            min: Point {
                x: 20.0,
                y: 20.0,
                z: 20.0,
            },
            max: Point {
                x: 30.0,
                y: 30.0,
                z: 30.0,
            },
        },
        2,
    ); // shares the 20-plane with item 1

    // inclusive on both corners: interior points hit exactly one item each
    let points = [
        Point {
            x: 10.0,
            y: 10.0,
            z: 10.0,
        },
        Point {
            x: 15.0,
            y: 15.0,
            z: 15.0,
        },
        Point {
            x: 25.0,
            y: 25.0,
            z: 25.0,
        },
    ];
    for p in points {
        let got = query_point(&o, p);
        assert!(
            got.len() == 1,
            "point {:?} should hit exactly one item, got {}",
            p,
            got.len()
        );
        drop(got);
    }
    // the shared 20,20,20 corner is inside both
    let got = query_point(
        &o,
        Point {
            x: 20.0,
            y: 20.0,
            z: 20.0,
        },
    );
    let mut got_ids = ids_of(&got);
    drop(got);
    let mut want: Vec<isize> = vec![1, 2];
    expect_same_ids(&mut got_ids, &mut want, "shared corner");

    // just past the bounds misses
    let got2 = query_point(
        &o,
        Point {
            x: 9.999,
            y: 15.0,
            z: 15.0,
        },
    );
    let got3 = query_point(
        &o,
        Point {
            x: 30.001,
            y: 25.0,
            z: 25.0,
        },
    );
    assert!(
        got2.len() == 0,
        "just-under point should miss, got {}",
        got2.len()
    );
    assert!(
        got3.len() == 0,
        "just-over point should miss, got {}",
        got3.len()
    );
    drop(got2);
    drop(got3);

    let (v, ok) = at_point(
        &o,
        Point {
            x: 15.0,
            y: 15.0,
            z: 15.0,
        },
    );
    assert!(
        ok && v == 1,
        "at_point should find id 1, got {:?} ok={:?}",
        v,
        ok
    );
    let (_, ok2) = at_point(
        &o,
        Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    assert!(!ok2, "at_point at empty space reports not found");
}

#[test]
fn test_query_ray() {
    let mut o: Octree<isize> = Octree::default();
    init(&mut o, TEST_WORLD);

    insert(
        &mut o,
        Box {
            min: Point {
                x: 10.0,
                y: 10.0,
                z: 10.0,
            },
            max: Point {
                x: 20.0,
                y: 20.0,
                z: 20.0,
            },
        },
        1,
    );
    insert(
        &mut o,
        Box {
            min: Point {
                x: 10.0,
                y: 10.0,
                z: 30.0,
            },
            max: Point {
                x: 20.0,
                y: 20.0,
                z: 40.0,
            },
        },
        2,
    );

    // straight up the +z axis from below the first box; both boxes straddle
    // the x=15,y=15 line the ray travels along
    let got = query_ray(
        &o,
        Point {
            x: 15.0,
            y: 15.0,
            z: -100.0,
        },
        Point {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        1000.0,
    );
    assert!(
        got.len() == 2,
        "ray should hit both boxes, got {}",
        got.len()
    );
    if got.len() == 2 {
        assert!(
            (got[0].t - 110.0).abs() < 1e-3,
            "box 1 entry t should be 110, got {:?}",
            got[0].t
        );
        assert!(
            (got[1].t - 130.0).abs() < 1e-3,
            "box 2 entry t should be 130, got {:?}",
            got[1].t
        );
    }
    drop(got);

    // raised start: the ray misses the z-bands of all boxes
    let got2 = query_ray(
        &o,
        Point {
            x: 15.0,
            y: 15.0,
            z: 60.0,
        },
        Point {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        1000.0,
    );
    assert!(
        got2.len() == 0,
        "z-detached ray should miss, got {}",
        got2.len()
    );
    drop(got2);

    // clipped max_t cuts the far box
    let got3 = query_ray(
        &o,
        Point {
            x: 15.0,
            y: 15.0,
            z: -100.0,
        },
        Point {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        120.0,
    );
    let mut got3_ids = ray_ids_of(&got3);
    drop(got3);
    let mut want3: Vec<isize> = vec![1];
    expect_same_ids(&mut got3_ids, &mut want3, "clipped ray");

    // x-directed ray passes between the boxes (x=25, z=25 misses both)
    let got4 = query_ray(
        &o,
        Point {
            x: -100.0,
            y: 25.0,
            z: 25.0,
        },
        Point {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        1000.0,
    );
    assert!(
        got4.len() == 0,
        "x-ray through the gap should miss, got {}",
        got4.len()
    );
    drop(got4);

    // exactly along a box face: parallel, origin outside slab x range -> miss
    let got5 = query_ray(
        &o,
        Point {
            x: 5.0,
            y: 15.0,
            z: -100.0,
        },
        Point {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        1000.0,
    );
    assert!(
        got5.len() == 0,
        "parallel ray outside the x-face should miss, got {}",
        got5.len()
    );
    drop(got5);
}

#[test]
fn test_remove_predicate() {
    let mut o: Octree<isize> = Octree::default();
    init_with(&mut o, TEST_WORLD, 2, 4);
    for i in 0..10isize {
        insert(
            &mut o,
            Box {
                min: Point {
                    x: i as f32 * 10.0,
                    y: 0.0,
                    z: 0.0,
                },
                max: Point {
                    x: i as f32 * 10.0 + 5.0,
                    y: 5.0,
                    z: 5.0,
                },
            },
            i,
        );
    }
    let removed = remove(&mut o, |data: &isize| data % 2 == 0);
    assert!(removed == 5, "expected 5 removals, got {}", removed);
    assert!(count(&o) == 5, "expected 5 remaining, got {}", count(&o));

    let got = query_box(&o, TEST_WORLD);
    let mut got_ids = ids_of(&got);
    drop(got);
    let mut want: Vec<isize> = vec![1, 3, 5, 7, 9];
    expect_same_ids(&mut got_ids, &mut want, "remaining after remove");

    let removed2 = remove(&mut o, |_data: &isize| true);
    assert!(
        removed2 == 5 && count(&o) == 0,
        "removing all should yield 5 then 0, got {} count={}",
        removed2,
        count(&o)
    );
}

#[test]
fn test_remove_prunes_nodes() {
    let mut o: Octree<isize> = Octree::default();
    init_with(&mut o, TEST_WORLD, 2, 4);

    // three items clustered in the +x+y+z octant, one in the -x-y-z octant
    for i in 0..3isize {
        insert(
            &mut o,
            Box {
                min: Point {
                    x: 70.0,
                    y: 70.0,
                    z: 70.0,
                },
                max: Point {
                    x: 80.0,
                    y: 80.0,
                    z: 80.0,
                },
            },
            i,
        );
    }
    insert(
        &mut o,
        Box {
            min: Point {
                x: -70.0,
                y: -70.0,
                z: -70.0,
            },
            max: Point {
                x: -60.0,
                y: -60.0,
                z: -60.0,
            },
        },
        3,
    );

    let before = node_count(&o);
    assert!(
        before > 2,
        "expected a partitioned tree, node_count={}",
        before
    );

    // dying: remove the cluster of ids 0..2; its whole subtree must be freed
    remove(&mut o, |data: &isize| *data < 3);

    assert!(
        node_count(&o) == 2,
        "pruned tree should be root + surviving child, got {}",
        node_count(&o)
    );
    assert!(count(&o) == 1, "one item should survive, got {}", count(&o));
    let got = query_box(&o, TEST_WORLD);
    let mut got_ids = ids_of(&got);
    drop(got);
    let mut want: Vec<isize> = vec![3];
    expect_same_ids(&mut got_ids, &mut want, "survivor after prune");
}

#[test]
fn test_clear_and_reinsert() {
    let mut o: Octree<isize> = Octree::default();
    init_with(&mut o, TEST_WORLD, 2, 4);
    for i in 0..20isize {
        insert(
            &mut o,
            Box {
                min: Point {
                    x: i as f32,
                    y: 0.0,
                    z: 0.0,
                },
                max: Point {
                    x: i as f32 + 1.0,
                    y: 1.0,
                    z: 1.0,
                },
            },
            i,
        );
    }
    assert!(
        node_count(&o) > 1,
        "tree should be partitioned before clear"
    );

    clear(&mut o);
    assert!(
        count(&o) == 0,
        "clear should empty the tree, got {}",
        count(&o)
    );
    assert!(
        node_count(&o) == 1,
        "clear should free all children, got {} nodes",
        node_count(&o)
    );

    for i in 0..20isize {
        insert(
            &mut o,
            Box {
                min: Point {
                    x: i as f32,
                    y: 0.0,
                    z: 0.0,
                },
                max: Point {
                    x: i as f32 + 1.0,
                    y: 1.0,
                    z: 1.0,
                },
            },
            i,
        );
    }
    assert!(
        count(&o) == 20,
        "reinsert should repopulate, got {}",
        count(&o)
    );
    let got = query_box(&o, TEST_WORLD);
    assert!(
        got.len() == 20,
        "reinserted items all found, got {}",
        got.len()
    );
    drop(got);
}

#[test]
fn test_init_reused() {
    let mut o: Octree<isize> = Octree::default();
    init_with(&mut o, TEST_WORLD, 4, Default_Max_Depth);
    insert(
        &mut o,
        Box {
            min: Point {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            max: Point {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
        },
        42,
    );
    // re-init for a different world must free the old structure, not leak
    init(
        &mut o,
        Box {
            min: Point {
                x: -10.0,
                y: -10.0,
                z: -10.0,
            },
            max: Point {
                x: 10.0,
                y: 10.0,
                z: 10.0,
            },
        },
    );
    assert!(
        count(&o) == 0,
        "re-init should start empty, got {}",
        count(&o)
    );
    insert(
        &mut o,
        Box {
            min: Point {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            max: Point {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
        },
        99,
    );
    let got = query_box(&o, TEST_WORLD);
    let mut got_ids = ids_of(&got);
    drop(got);
    let mut want: Vec<isize> = vec![99];
    expect_same_ids(&mut got_ids, &mut want, "re-init insert");
    destroy(&mut o);
}

#[test]
fn test_uninitialized_noop() {
    let mut o: Octree<isize> = Octree::default(); // never initialized
    insert(
        &mut o,
        Box {
            min: Point {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            max: Point {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
        },
        1,
    );
    assert!(count(&o) == 0, "uninitialized count should be 0");
    assert!(
        remove(&mut o, |_data: &isize| true) == 0,
        "uninitialized remove should remove 0"
    );
    let got = query_box(&o, TEST_WORLD);
    assert!(
        got.len() == 0,
        "uninitialized query should be empty, got {}",
        got.len()
    );
    drop(got);
    destroy(&mut o); // safe no-op
}

// user_data contexts stand in for Odin's inline anonymous `struct{...}`
// literals on the early-exit test.
struct Count_Ctx {
    count: isize,
}

struct Ray_Ctx {
    seen: isize,
    last_t: f32,
}

#[test]
fn test_early_exit() {
    let mut o: Octree<isize> = Octree::default();
    init_with(&mut o, TEST_WORLD, 2, Default_Max_Depth);
    for i in 0..10isize {
        insert(
            &mut o,
            Box {
                min: Point {
                    x: i as f32 * 10.0,
                    y: 0.0,
                    z: 0.0,
                },
                max: Point {
                    x: i as f32 * 10.0 + 5.0,
                    y: 5.0,
                    z: 5.0,
                },
            },
            i,
        );
    }

    let mut ctx = Count_Ctx { count: 0 };
    for_each_box(
        &o,
        TEST_WORLD,
        &mut ctx,
        |ctx: &mut Count_Ctx, _data: &isize, _b: Box| -> bool {
            ctx.count += 1;
            ctx.count < 3
        },
    );
    assert!(
        ctx.count == 3,
        "visit returning false should stop after 3, was {}",
        ctx.count
    );

    let mut ray_ctx = Ray_Ctx {
        seen: 0,
        last_t: 0.0,
    };
    for_each_ray(
        &o,
        Point {
            x: 0.0,
            y: -100.0,
            z: 0.0,
        },
        Point {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        1000.0,
        &mut ray_ctx,
        |ctx: &mut Ray_Ctx, _data: &isize, _b: Box, t: f32| -> bool {
            ctx.seen += 1;
            ctx.last_t = t;
            false // stop at the first hit
        },
    );
    assert!(
        ray_ctx.seen == 1,
        "ray visit should stop after one hit, was {}",
        ray_ctx.seen
    );
}

// The randomized oracle test: build a tree, then for every random probe query
// compare the octree's answer against a brute-force scan of the item list.
// The reference list includes out-of-bounds and oversized items, so this also
// locks the loose-storage contract.
#[test]
fn test_oracle_randomized() {
    let mut state: Xoshiro256_Random_State = Xoshiro256_Random_State::default();
    let mut gen = seed_context(&mut state, 0xC4F00D);

    const N: isize = 300;
    let mut r#box = rand_box(&mut gen, -130.0, 110.0, 1.0, 45.0);
    let mut ref_boxes: Vec<Box> = vec![Box::default(); N as usize];
    for i in 0..N {
        ref_boxes[i as usize] = r#box;
        if i + 1 < N {
            r#box = rand_box(&mut gen, -130.0, 110.0, 1.0, 45.0);
        }
    }

    let mut o: Octree<isize> = Octree::default();
    init_with(&mut o, TEST_WORLD, 4, 6);
    for i in 0..N {
        insert(&mut o, ref_boxes[i as usize], i);
    }
    assert!(
        count(&o) == N,
        "oracle tree should hold {} items, got {}",
        N,
        count(&o)
    );

    // box queries
    for _ in 0..100isize {
        let qbox = rand_box(&mut gen, -140.0, 100.0, 1.0, 100.0);
        let got = query_box(&o, qbox);
        let mut want: Vec<isize> = Vec::new();
        for i in 0..N {
            if box_intersects(qbox, ref_boxes[i as usize]) {
                want.push(i);
            }
        }
        let mut got_ids = ids_of(&got);
        expect_same_ids(&mut got_ids, &mut want, "oracle box");
        drop(got);
        drop(got_ids);
        drop(want);
    }

    // sphere queries
    for _ in 0..100isize {
        let center = Point {
            x: float32_range(-150.0, 150.0, &mut gen),
            y: float32_range(-150.0, 150.0, &mut gen),
            z: float32_range(-150.0, 150.0, &mut gen),
        };
        let radius = float32_range(1.0, 100.0, &mut gen);
        let got = query_sphere(&o, center, radius);
        let mut want: Vec<isize> = Vec::new();
        for i in 0..N {
            if sphere_box_intersects(center, radius, ref_boxes[i as usize]) {
                want.push(i);
            }
        }
        let mut got_ids = ids_of(&got);
        expect_same_ids(&mut got_ids, &mut want, "oracle sphere");
        drop(got);
        drop(got_ids);
        drop(want);
    }

    // point queries
    for _ in 0..80isize {
        let p = Point {
            x: float32_range(-150.0, 150.0, &mut gen),
            y: float32_range(-150.0, 150.0, &mut gen),
            z: float32_range(-150.0, 150.0, &mut gen),
        };
        let got = query_point(&o, p);
        let mut want: Vec<isize> = Vec::new();
        for i in 0..N {
            if box_contains_point(ref_boxes[i as usize], p) {
                want.push(i);
            }
        }
        let mut got_ids = ids_of(&got);
        expect_same_ids(&mut got_ids, &mut want, "oracle point");
        drop(got);
        drop(got_ids);
        drop(want);
    }

    // ray queries
    for _ in 0..80isize {
        let origin = Point {
            x: float32_range(-120.0, 120.0, &mut gen),
            y: float32_range(-120.0, 120.0, &mut gen),
            z: float32_range(-120.0, 120.0, &mut gen),
        };
        let dir = Point {
            x: float32_range(-1.0, 1.0, &mut gen),
            y: float32_range(-1.0, 1.0, &mut gen),
            z: float32_range(-1.0, 1.0, &mut gen),
        };
        let max_t = float32_range(10.0, 600.0, &mut gen);
        let got = query_ray(&o, origin, dir, max_t);
        let mut want: Vec<isize> = Vec::new();
        for i in 0..N {
            let (_, ok) = ray_hits_box(origin, dir, ref_boxes[i as usize], max_t);
            if ok {
                want.push(i);
            }
        }
        let mut got_ids = ray_ids_of(&got);
        expect_same_ids(&mut got_ids, &mut want, "oracle ray");
        drop(got);
        drop(got_ids);
        drop(want);
    }
}

// No storage may leak across init (incl. re-init)/insert/query/remove/destroy.
// (Odin runs the sequence under a mem.Tracking_Allocator and asserts the live
// allocation count is 0 at the end; that tracking is omitted here and the
// allocation-live-count assertion is dropped.)
#[test]
fn test_no_leaks() {
    for _ in 0..5isize {
        let mut o: Octree<isize> = Octree::default();
        init_with(&mut o, TEST_WORLD, 2, 5);
        for j in 0..40isize {
            insert(
                &mut o,
                Box {
                    min: Point {
                        x: (j % 10) as f32,
                        y: (j % 7) as f32,
                        z: 0.0,
                    },
                    max: Point {
                        x: (j % 10) as f32 + 3.0,
                        y: (j % 7) as f32 + 3.0,
                        z: 3.0,
                    },
                },
                j,
            );
        }
        let got = query_box(&o, TEST_WORLD);
        drop(got);
        let got = query_sphere(
            &o,
            Point {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            50.0,
        );
        drop(got);
        remove(&mut o, |data: &isize| data % 3 == 0);
        let ray = query_ray(
            &o,
            Point {
                x: 0.0,
                y: 0.0,
                z: -100.0,
            },
            Point {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            200.0,
        );
        drop(ray);
        destroy(&mut o);
    }

    // re-init path must also free the previous structure
    let mut o2: Octree<isize> = Octree::default();
    init_with(&mut o2, TEST_WORLD, 4, Default_Max_Depth);
    insert(
        &mut o2,
        Box {
            min: Point {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            max: Point {
                x: 5.0,
                y: 5.0,
                z: 5.0,
            },
        },
        1,
    );
    init(&mut o2, TEST_WORLD);
    destroy(&mut o2);

    // the leaked == 0 live-count assertion over track.allocation_map stood
    // here and is dropped (no tracking allocator in the Rust port).
}

// Every octree allocation must come from the user-provided allocator, never
// the ambient context allocator, and everything must be freed on destroy.
// (Odin nests a user mem.Tracking_Allocator inside an ambient one and asserts
// both live counts are 0 after destroy — the allocator-source split does not
// exist in the Rust port, so both allocation-live-count assertions are
// dropped and the exercised call sequence is unchanged.)
#[test]
fn test_allocator_respected() {
    let mut o: Octree<isize> = Octree::default();
    init_with(&mut o, TEST_WORLD, 2, 5);
    for i in 0..60isize {
        insert(
            &mut o,
            Box {
                min: Point {
                    x: i as f32,
                    y: 0.0,
                    z: 0.0,
                },
                max: Point {
                    x: i as f32 + 1.0,
                    y: 1.0,
                    z: 1.0,
                },
            },
            i,
        );
    }
    assert!(
        node_count(&o) > 1,
        "user-allocated tree should subdivide, node_count={}",
        node_count(&o)
    );
    let got = query_box(&o, TEST_WORLD);
    assert!(got.len() == 60, "expected 60 results, got {}", got.len());
    drop(got);
    destroy(&mut o);

    // the user_left == 0 and ambient_left == 0 allocation-live-count
    // assertions stood here and are dropped.
}
