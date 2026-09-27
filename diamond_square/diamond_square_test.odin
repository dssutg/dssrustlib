package diamond_square

import "core:mem"
import "core:testing"
import "core:math/rand"

// Golden output of the package (classic tuning) for a 9x9 map, feature_size
// 4, drawn from a xoshiro256** generator seeded with 0xC0FFEE passed as the
// random argument. The values are printed at 17 significant digits
// so parsing them back is bit-exact. They lock the algorithm + PRNG contract:
// if either the refinement math or the seeded xoshiro256** stream changes,
// this test fails to signal the move.
GOLDEN_9x9_FS4 := []f64{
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
}

// seed_context builds an explicitly seeded xoshiro256** PRNG living in state
// and returns it to pass as the random argument. state must outlive the calls
// that use the returned generator.
seed_context :: proc(state: ^rand.Xoshiro256_Random_State, seed: u64) -> (gen: rand.Generator) {
	gen = rand.xoshiro256_random_generator(state)
	rand.reset_u64(seed, gen)
	return
}

// Classic make_layer output is locked exactly for one seed (golden values).
@(test)
test_make_layer_golden :: proc(t: ^testing.T) {
	state: rand.Xoshiro256_Random_State

	vals := make_layer(9, 9, 4, seed_context(&state, 0xC0FFEE), context.allocator)
	defer delete(vals)

	testing.expect(t, len(vals) == 81, "9x9 map has 81 samples")
	for v, i in vals {
		testing.expectf(t, v == GOLDEN_9x9_FS4[i], "sample %d: got %v, want %v", i, v, GOLDEN_9x9_FS4[i])
	}
}

// make_layer is exactly generate(..., f64) with the classic config: for the
// same seeded generator the two spellings must agree bit-for-bit.
@(test)
test_generate_matches_make_layer :: proc(t: ^testing.T) {
	state_a: rand.Xoshiro256_Random_State
	classic := make_layer(33, 17, 4, seed_context(&state_a, 0xDEAD_BEEF), context.allocator)
	defer delete(classic)

	state_b: rand.Xoshiro256_Random_State
	generic := generate(33, 17, 4, seed_context(&state_b, 0xDEAD_BEEF), context.allocator, f64)
	defer delete(generic)

	testing.expect(t, len(generic) == len(classic), "same length")
	for v, i in generic {
		testing.expectf(t, v == classic[i], "sample %d: generate=%v make_layer=%v", i, v, classic[i])
	}
}

// Same seed, two independent generators: identical output.
@(test)
test_deterministic :: proc(t: ^testing.T) {
	state_a: rand.Xoshiro256_Random_State
	a := generate(17, 9, 4, seed_context(&state_a, 0xC0FFEE), context.allocator, f64)
	defer delete(a)

	state_b: rand.Xoshiro256_Random_State
	b := generate(17, 9, 4, seed_context(&state_b, 0xC0FFEE), context.allocator, f64)
	defer delete(b)

	for v, i in a {
		testing.expectf(t, v == b[i], "sample %d differs between runs", i)
	}
}

// Two different seeds must produce two different maps.
@(test)
test_seed_changes_output :: proc(t: ^testing.T) {
	state_a: rand.Xoshiro256_Random_State
	a := generate(17, 17, 4, seed_context(&state_a, 1), context.allocator, f64)
	defer delete(a)

	state_b: rand.Xoshiro256_Random_State
	b := generate(17, 17, 4, seed_context(&state_b, 2), context.allocator, f64)
	defer delete(b)

	different := false
	for v, i in a {
		if v != b[i] {
			different = true
			break
		}
	}
	testing.expect(t, different, "different seeds should give different maps")
}

// Repeated calls that pass the same generator variable continue the random
// stream: the second map must differ from the first.
@(test)
test_generator_stream_advances :: proc(t: ^testing.T) {
	state: rand.Xoshiro256_Random_State
	gen := seed_context(&state, 42)

	a := make_layer(17, 17, 4, gen, context.allocator)
	defer delete(a)
	b := make_layer(17, 17, 4, gen, context.allocator)
	defer delete(b)

	different := false
	for v, i in a {
		if v != b[i] {
			different = true
			break
		}
	}
	testing.expect(t, different, "second map should differ from the first")
}

// The generic entry point works for f32 as well as f64; with the same seed
// the maps agree within f32 precision.
@(test)
test_f32_generic :: proc(t: ^testing.T) {
	state_a: rand.Xoshiro256_Random_State
	f64s := generate(21, 13, 4, seed_context(&state_a, 7), context.allocator, f64)
	defer delete(f64s)

	state_b: rand.Xoshiro256_Random_State
	f32s := generate(21, 13, 4, seed_context(&state_b, 7), context.allocator, f32)
	defer delete(f32s)

	testing.expect(t, len(f32s) == 21 * 13, "f32 map has the right length")
	for v, i in f32s {
		opt := f64(v)
		err := opt - f64s[i]
		if err < 0 {
			err = -err
		}
		testing.expectf(t, err < 1e-5, "f64/f32 diverged at %d: %v vs %v", i, opt, f64s[i])
	}
}

// Varying widths, heights, and feature sizes must never crash, must always
// produce w*h samples, and classic maps stay within a sane range.
@(test)
test_length_bounds_and_variants :: proc(t: ^testing.T) {
	// (w, h, feature_size): non-square, feature_size larger than min dimension
	// (toroidal wrap still works), and feature_size 1 (raw noise octaves).
	variants := [6][3]int{{9, 9, 4}, {33, 17, 4}, {17, 33, 4}, {16, 16, 8}, {17, 9, 1}, {65, 33, 4}}
	for v in variants {
		state: rand.Xoshiro256_Random_State
		vals := generate(v[0], v[1], v[2], seed_context(&state, u64(v[0]) * 131 + u64(v[1])), context.allocator, f64)
		testing.expectf(t, len(vals) == v[0] * v[1], "size %dx%d fs %d: got %d samples", v[0], v[1], v[2], len(vals))
		for val, i in vals {
			testing.expectf(t, val > -4 && val < 4, "sample %d out of range: %v", i, val)
		}
		delete(vals)
	}
}

// With roughness 0 every midpoint is exactly the average of its neighbors.
// For a 4x4 map with feature_size 2 (one refinement octave, fully covered by
// seeded corners and computed midpoints, no wrap gaps), the stored values
// must equal the recomputed averages exactly.
@(test)
test_zero_roughness_averages :: proc(t: ^testing.T) {
	state: rand.Xoshiro256_Random_State
	cfg := default_config()
	cfg.roughness = 0
	vals := generate_with_config(4, 4, 2, seed_context(&state, 99), context.allocator, cfg, f64)
	defer delete(vals)

	at :: proc(vals: []f64, w, x, y: int) -> f64 {
		return vals[y * w + x]
	}

	avg4 :: proc(a, b, c, d: f64) -> f64 {
		return (a + b + c + d) / 4
	}

	// Diamond centers: average of the four corners of each cell.
	testing.expect(t, at(vals, 4, 1, 1) == avg4(at(vals, 4, 0, 0), at(vals, 4, 2, 0), at(vals, 4, 0, 2), at(vals, 4, 2, 2)), "diamond (1,1)")
	testing.expect(t, at(vals, 4, 1, 3) == avg4(at(vals, 4, 0, 2), at(vals, 4, 2, 2), at(vals, 4, 0, 0), at(vals, 4, 2, 0)), "diamond (1,3)")
	testing.expect(t, at(vals, 4, 3, 1) == avg4(at(vals, 4, 2, 0), at(vals, 4, 0, 0), at(vals, 4, 2, 2), at(vals, 4, 0, 2)), "diamond (3,1)")
	testing.expect(t, at(vals, 4, 3, 3) == avg4(at(vals, 4, 2, 2), at(vals, 4, 0, 2), at(vals, 4, 2, 0), at(vals, 4, 0, 0)), "diamond (3,3)")

	// Square midpoints: average of the two corners plus two diamond centers
	// that flank the cell edge.
	testing.expect(t, at(vals, 4, 1, 0) == avg4(at(vals, 4, 0, 0), at(vals, 4, 2, 0), at(vals, 4, 1, 1), at(vals, 4, 1, 3)), "square (1,0)")
	testing.expect(t, at(vals, 4, 0, 1) == avg4(at(vals, 4, 0, 0), at(vals, 4, 0, 2), at(vals, 4, 1, 1), at(vals, 4, 3, 1)), "square (0,1)")
	testing.expect(t, at(vals, 4, 3, 2) == avg4(at(vals, 4, 2, 2), at(vals, 4, 0, 2), at(vals, 4, 3, 1), at(vals, 4, 3, 3)), "square (3,2)")
	testing.expect(t, at(vals, 4, 2, 3) == avg4(at(vals, 4, 2, 2), at(vals, 4, 2, 0), at(vals, 4, 1, 3), at(vals, 4, 3, 3)), "square (2,3)")
}

// Config knobs must actually change the output; default_config must hold the
// documented classic values.
@(test)
test_config_overrides_output :: proc(t: ^testing.T) {
	cfg := default_config()
	testing.expect(t, cfg.roughness == 1.0, "classic roughness")
	testing.expect(t, cfg.persistence == 0.8, "classic persistence")
	testing.expect(t, cfg.first_boost == 1.0, "classic first_boost")
	testing.expect(t, cfg.boost_decay == 0.3, "classic boost_decay")
	testing.expect(t, cfg.square_amplitude == 0.5, "classic square_amplitude")

	state_a: rand.Xoshiro256_Random_State
	flat_cfg := default_config()
	flat_cfg.roughness = 0.01
	a := generate_with_config(17, 17, 4, seed_context(&state_a, 5), context.allocator, flat_cfg, f64)
	defer delete(a)

	state_b: rand.Xoshiro256_Random_State
	rough_cfg := default_config()
	rough_cfg.roughness = 8
	b := generate_with_config(17, 17, 4, seed_context(&state_b, 5), context.allocator, rough_cfg, f64)
	defer delete(b)

	different := false
	for v, i in a {
		if v != b[i] {
			different = true
			break
		}
	}
	testing.expect(t, different, "roughness change must alter the map")
}

// All allocation flows through the provided allocator and nothing leaks.
@(test)
test_allocator_respected :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	user_alloc := mem.tracking_allocator(&track)

	state: rand.Xoshiro256_Random_State
	vals := generate(33, 25, 8, seed_context(&state, 1234), user_alloc, f64)

	live := 0
	for _, _ in track.allocation_map {
		live += 1
	}
	testing.expectf(t, live == 1, "exactly the sample slice must be live under the user allocator, got %d", live)

	delete(vals, user_alloc)
	leaked := 0
	for _, _ in track.allocation_map {
		leaked += 1
	}
	testing.expectf(t, leaked == 0, "%d allocations leaked", leaked)
}