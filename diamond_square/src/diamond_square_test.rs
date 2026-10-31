// Rust port of diamond_square_test.rs: 10 tests using the same names,
// inputs, and expected values as the originals. The golden-output lock
// is tied to BOTH the refinement math and the ported xoshiro256** stream.

use crate::diamond_square::{default_config, generate, generate_with_config, make_layer};
use crate::rand::{reset_u64, xoshiro256_random_generator, Generator, Xoshiro256RandomState};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};

// Thread-local, opt-in tracking wrapper around std's System allocator; it
// fills in for the original's tracked allocator in test_allocator_respected.
// libtest runs each test on its own thread, so only the enabling thread is
// recorded and the other tests are unaffected.
struct Tracking;

thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static LIVE: RefCell<Vec<(usize, usize)>> = RefCell::new(Vec::new());
}

fn tracking_begin() {
    // Reserve before enabling so the tracker never re-enters itself.
    LIVE.with(|l| {
        let mut l = l.borrow_mut();
        l.reserve(32);
    });
    ENABLED.with(|e| e.set(true));
}

fn tracking_live() -> usize {
    LIVE.with(|l| l.borrow().len())
}

fn tracking_end() {
    ENABLED.with(|e| e.set(false));
    LIVE.with(|l| {
        let mut l = l.borrow_mut();
        l.clear();
        l.shrink_to_fit();
    });
}

unsafe impl GlobalAlloc for Tracking {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let enabled = ENABLED.try_with(|e| e.get()).unwrap_or(false);
        if !enabled {
            return System.alloc(layout);
        }
        // Re-entrant (tracker-internal) allocations pass through untracked.
        if BUSY.try_with(|b| b.get()).unwrap_or(false) {
            return System.alloc(layout);
        }
        let p = System.alloc(layout);
        if p.is_null() {
            return p;
        }
        BUSY.with(|b| b.set(true));
        LIVE.with(|l| {
            l.borrow_mut().push((p as usize, layout.size()));
        });
        BUSY.with(|b| b.set(false));
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        let enabled = ENABLED.try_with(|e| e.get()).unwrap_or(false);
        if !enabled {
            System.dealloc(p, layout);
            return;
        }
        if BUSY.try_with(|b| b.get()).unwrap_or(false) {
            System.dealloc(p, layout);
            return;
        }
        BUSY.with(|b| b.set(true));
        // Frees of allocations made before tracking began are not live
        // members and do not disturb the count, like the original's allocation_map.
        LIVE.with(|l| {
            let mut l = l.borrow_mut();
            if let Some(i) = l.iter().position(|e| e.0 == p as usize) {
                l.remove(i);
            }
        });
        BUSY.with(|b| b.set(false));
        System.dealloc(p, layout);
    }
}

#[cfg(test)]
#[global_allocator]
static GLOBAL: Tracking = Tracking;

// seed_context builds an explicitly seeded xoshiro256** PRNG living in state
// and returns it to pass as the random argument. state must outlive the calls
// that use the returned generator.
fn seed_context<'a>(state: &'a mut Xoshiro256RandomState, seed: u64) -> Generator<'a> {
    let mut gen = xoshiro256_random_generator(state);
    reset_u64(seed, &mut gen);
    gen
}

// Golden output of the package (classic tuning) for a 9x9 map, feature_size
// 4, drawn from a xoshiro256** generator seeded with 0xC0FFEE passed as the
// random argument. The values are printed at 17 significant digits
// so parsing them back is bit-exact. They lock the algorithm + PRNG contract:
// if either the refinement math or the seeded xoshiro256** stream changes,
// this test fails to signal the move.
#[allow(non_upper_case_globals)]
const GOLDEN_9x9_FS4: [f64; 81] = [
    // row 0
    -0.26468215816797536,
    0.13339561686984205,
    0.16354002323273939,
    0.20121260824665857,
    0.090898031522571185,
    0.011706755461956431,
    -0.073888546790180962,
    -0.33887039996793783,
    -0.07001547542205766,
    // row 1
    0.015715229376489559,
    0.20786776401998736,
    0.30933908143450839,
    0.25464152327872547,
    0.22834038717679989,
    0.002645617166063788,
    -0.20590584684708138,
    -0.65971747903655742,
    -0.51171266994514486,
    // row 2
    -0.047293470175259644,
    -0.11725732251151091,
    0.11873556737864221,
    0.11644827017859527,
    -0.25349314546296436,
    -0.14043485769297909,
    -0.031592538904821998,
    -0.37663392501350323,
    -0.24650772201237209,
    // row 3
    -0.54445534823848329,
    -0.55501263449255633,
    -0.23666183871016039,
    -0.39713531882985148,
    -0.24165128716177525,
    0.011381853516069573,
    -0.21694156948434498,
    0.12864228982856618,
    -0.35498114043848683,
    // row 4
    -0.38492259173762078,
    -0.44816928720624311,
    -0.31760818939409297,
    -0.50063110115148368,
    -0.75506771823992236,
    -0.44465879799257196,
    -0.34271941744239193,
    -0.35188374842731962,
    -0.34207137955516931,
    // row 5
    -0.16311782885863554,
    -0.33132878861838155,
    -0.19734464368265184,
    -0.33825955759678533,
    -0.5776056562013534,
    -0.655862165043678,
    -0.4911110190325047,
    -0.70230435925944346,
    -0.38456401785813427,
    // row 6
    -0.16403586531714087,
    -0.44485815928974731,
    -0.28728756648534265,
    -0.41679829775123245,
    -0.32015774235819805,
    -0.26379814570244675,
    -0.57386351523709767,
    -0.27896851357653624,
    -0.39172304328313678,
    // row 7
    -0.41037352914201097,
    -0.63190642886512127,
    -0.56270676003232178,
    -0.66405058173455678,
    -0.50732676291069412,
    -0.07598306138266292,
    -0.38822086732407646,
    -0.22565067969853425,
    -0.076021913552822923,
    // row 8
    -0.26622345492010457,
    -0.22440960974280011,
    -0.43386488081684904,
    -0.37435803735776352,
    -0.24396965873039944,
    -0.16006276391846053,
    0.0049442348961582921,
    0.043290580973876711,
    0.3095602426199815,
];

// Classic make_layer output is locked exactly for one seed (golden values).
#[test]
fn test_make_layer_golden() {
    let mut state = Xoshiro256RandomState::default();
    let mut gen = seed_context(&mut state, 0xC0FFEE);
    let vals = make_layer(9, 9, 4, &mut gen);

    assert_eq!(vals.len(), 81, "9x9 map has 81 samples");
    for (i, &v) in vals.iter().enumerate() {
        assert!(
            v == GOLDEN_9x9_FS4[i],
            "sample {}: got {:?}, want {:?}",
            i,
            v,
            GOLDEN_9x9_FS4[i]
        );
    }
}

// make_layer is exactly generate(..., f64) with the classic config: for the
// same seeded generator the two spellings must agree bit-for-bit.
#[test]
fn test_generate_matches_make_layer() {
    let mut state_a = Xoshiro256RandomState::default();
    let mut gen_a = seed_context(&mut state_a, 0xDEAD_BEEF);
    let classic = make_layer(33, 17, 4, &mut gen_a);

    let mut state_b = Xoshiro256RandomState::default();
    let mut gen_b = seed_context(&mut state_b, 0xDEAD_BEEF);
    let generic = generate::<f64>(33, 17, 4, &mut gen_b);

    assert_eq!(generic.len(), classic.len(), "same length");
    for (i, &v) in generic.iter().enumerate() {
        assert!(
            v == classic[i],
            "sample {}: generate={:?} make_layer={:?}",
            i,
            v,
            classic[i]
        );
    }
}

// Same seed, two independent generators: identical output.
#[test]
fn test_deterministic() {
    let mut state_a = Xoshiro256RandomState::default();
    let mut gen_a = seed_context(&mut state_a, 0xC0FFEE);
    let a = generate::<f64>(17, 9, 4, &mut gen_a);

    let mut state_b = Xoshiro256RandomState::default();
    let mut gen_b = seed_context(&mut state_b, 0xC0FFEE);
    let b = generate::<f64>(17, 9, 4, &mut gen_b);

    for (i, &v) in a.iter().enumerate() {
        assert!(v == b[i], "sample {} differs between runs", i);
    }
}

// Two different seeds must produce two different maps.
#[test]
fn test_seed_changes_output() {
    let mut state_a = Xoshiro256RandomState::default();
    let mut gen_a = seed_context(&mut state_a, 1);
    let a = generate::<f64>(17, 17, 4, &mut gen_a);

    let mut state_b = Xoshiro256RandomState::default();
    let mut gen_b = seed_context(&mut state_b, 2);
    let b = generate::<f64>(17, 17, 4, &mut gen_b);

    let mut different = false;
    for (i, &v) in a.iter().enumerate() {
        if v != b[i] {
            different = true;
            break;
        }
    }
    assert!(different, "different seeds should give different maps");
}

// Repeated calls that pass the same generator variable continue the random
// stream: the second map must differ from the first.
#[test]
fn test_generator_stream_advances() {
    let mut state = Xoshiro256RandomState::default();
    let mut gen = seed_context(&mut state, 42);

    let a = make_layer(17, 17, 4, &mut gen);
    let b = make_layer(17, 17, 4, &mut gen);

    let mut different = false;
    for (i, &v) in a.iter().enumerate() {
        if v != b[i] {
            different = true;
            break;
        }
    }
    assert!(different, "second map should differ from the first");
}

// The generic entry point works for f32 as well as f64; with the same seed
// the maps agree within f32 precision.
#[test]
fn test_f32_generic() {
    let mut state_a = Xoshiro256RandomState::default();
    let mut gen_a = seed_context(&mut state_a, 7);
    let f64s = generate::<f64>(21, 13, 4, &mut gen_a);

    let mut state_b = Xoshiro256RandomState::default();
    let mut gen_b = seed_context(&mut state_b, 7);
    let f32s = generate::<f32>(21, 13, 4, &mut gen_b);

    assert_eq!(f32s.len(), 21 * 13, "f32 map has the right length");
    for (i, &v) in f32s.iter().enumerate() {
        let opt = v as f64;
        let mut err = opt - f64s[i];
        if err < 0.0 {
            err = -err;
        }
        assert!(
            err < 1e-5,
            "f64/f32 diverged at {}: {:?} vs {:?}",
            i,
            opt,
            f64s[i]
        );
    }
}

// Varying widths, heights, and feature sizes must never crash, must always
// produce w*h samples, and classic maps stay within a sane range.
#[test]
fn test_length_bounds_and_variants() {
    // (w, h, feature_size): non-square, feature_size larger than min dimension
    // (toroidal wrap still works), and feature_size 1 (raw noise octaves).
    let variants: [[i64; 3]; 6] = [
        [9, 9, 4],
        [33, 17, 4],
        [17, 33, 4],
        [16, 16, 8],
        [17, 9, 1],
        [65, 33, 4],
    ];
    for v in variants {
        let mut state = Xoshiro256RandomState::default();
        let mut gen = seed_context(&mut state, (v[0] as u64) * 131 + (v[1] as u64));
        let vals = generate::<f64>(v[0] as usize, v[1] as usize, v[2] as usize, &mut gen);
        assert_eq!(
            vals.len(),
            (v[0] * v[1]) as usize,
            "size {}x{} fs {}: got {} samples",
            v[0],
            v[1],
            v[2],
            vals.len()
        );
        for (i, &val) in vals.iter().enumerate() {
            assert!(
                val > -4.0 && val < 4.0,
                "sample {} out of range: {:?}",
                i,
                val
            );
        }
    }
}

// With roughness 0 every midpoint is exactly the average of its neighbors.
// For a 4x4 map with feature_size 2 (one refinement octave, fully covered by
// seeded corners and computed midpoints, no wrap gaps), the stored values
// must equal the recomputed averages exactly.
#[test]
fn test_zero_roughness_averages() {
    let mut state = Xoshiro256RandomState::default();
    let mut cfg = default_config();
    cfg.roughness = 0.0;
    let mut gen = seed_context(&mut state, 99);
    let vals = generate_with_config::<f64>(4, 4, 2, &mut gen, cfg);

    let at = |vals: &[f64], w: usize, x: usize, y: usize| -> f64 { vals[y * w + x] };

    let avg4 = |a: f64, b: f64, c: f64, d: f64| -> f64 { (a + b + c + d) / 4.0 };

    // Diamond centers: average of the four corners of each cell.
    assert!(
        at(&vals, 4, 1, 1)
            == avg4(
                at(&vals, 4, 0, 0),
                at(&vals, 4, 2, 0),
                at(&vals, 4, 0, 2),
                at(&vals, 4, 2, 2)
            ),
        "diamond (1,1)"
    );
    assert!(
        at(&vals, 4, 1, 3)
            == avg4(
                at(&vals, 4, 0, 2),
                at(&vals, 4, 2, 2),
                at(&vals, 4, 0, 0),
                at(&vals, 4, 2, 0)
            ),
        "diamond (1,3)"
    );
    assert!(
        at(&vals, 4, 3, 1)
            == avg4(
                at(&vals, 4, 2, 0),
                at(&vals, 4, 0, 0),
                at(&vals, 4, 2, 2),
                at(&vals, 4, 0, 2)
            ),
        "diamond (3,1)"
    );
    assert!(
        at(&vals, 4, 3, 3)
            == avg4(
                at(&vals, 4, 2, 2),
                at(&vals, 4, 0, 2),
                at(&vals, 4, 2, 0),
                at(&vals, 4, 0, 0)
            ),
        "diamond (3,3)"
    );

    // Square midpoints: average of the two corners plus two diamond centers
    // that flank the cell edge.
    assert!(
        at(&vals, 4, 1, 0)
            == avg4(
                at(&vals, 4, 0, 0),
                at(&vals, 4, 2, 0),
                at(&vals, 4, 1, 1),
                at(&vals, 4, 1, 3)
            ),
        "square (1,0)"
    );
    assert!(
        at(&vals, 4, 0, 1)
            == avg4(
                at(&vals, 4, 0, 0),
                at(&vals, 4, 0, 2),
                at(&vals, 4, 1, 1),
                at(&vals, 4, 3, 1)
            ),
        "square (0,1)"
    );
    assert!(
        at(&vals, 4, 3, 2)
            == avg4(
                at(&vals, 4, 2, 2),
                at(&vals, 4, 0, 2),
                at(&vals, 4, 3, 1),
                at(&vals, 4, 3, 3)
            ),
        "square (3,2)"
    );
    assert!(
        at(&vals, 4, 2, 3)
            == avg4(
                at(&vals, 4, 2, 2),
                at(&vals, 4, 2, 0),
                at(&vals, 4, 1, 3),
                at(&vals, 4, 3, 3)
            ),
        "square (2,3)"
    );
}

// Config knobs must actually change the output; default_config must hold the
// documented classic values.
#[test]
fn test_config_overrides_output() {
    let cfg = default_config();
    assert!(cfg.roughness == 1.0, "classic roughness");
    assert!(cfg.persistence == 0.8, "classic persistence");
    assert!(cfg.first_boost == 1.0, "classic first_boost");
    assert!(cfg.boost_decay == 0.3, "classic boost_decay");
    assert!(cfg.square_amplitude == 0.5, "classic square_amplitude");

    let mut state_a = Xoshiro256RandomState::default();
    let mut flat_cfg = default_config();
    flat_cfg.roughness = 0.01;
    let mut gen_a = seed_context(&mut state_a, 5);
    let a = generate_with_config::<f64>(17, 17, 4, &mut gen_a, flat_cfg);

    let mut state_b = Xoshiro256RandomState::default();
    let mut rough_cfg = default_config();
    rough_cfg.roughness = 8.0;
    let mut gen_b = seed_context(&mut state_b, 5);
    let b = generate_with_config::<f64>(17, 17, 4, &mut gen_b, rough_cfg);

    let mut different = false;
    for (i, &v) in a.iter().enumerate() {
        if v != b[i] {
            different = true;
            break;
        }
    }
    assert!(different, "roughness change must alter the map");
}

// All allocation flows through the provided allocator and nothing leaks.
// The original test drives a tracked allocator; the port enables the
// thread-local Tracking allocator for this test's thread and checks that
// exactly the sample slice is live while it is held and none after.
#[test]
fn test_allocator_respected() {
    tracking_begin();

    let mut state = Xoshiro256RandomState::default();
    let mut gen = seed_context(&mut state, 1234);
    let vals = generate::<f64>(33, 25, 8, &mut gen);

    let live = tracking_live();
    assert_eq!(
        live, 1,
        "exactly the sample slice must be live under the user allocator, got {}",
        live
    );

    drop(vals);
    let leaked = tracking_live();
    assert_eq!(leaked, 0, "{} allocations leaked", leaked);

    tracking_end();
}
