// Package diamond_square implements the diamond-square algorithm (also called
// midpoint displacement or the "plasma fractal"): it refines a sparse grid of
// random corner samples into a smooth w×h heightmap.
//
// # How it works
//
// The map is a w×h grid of samples, stored row-major: sample (x, y) lives at
// slot y*w + x. All coordinates wrap with the floored-modulo operator (%%) so
// the map is toroidal — the right edge meets the left edge, the bottom meets
// the top.
//
// 1. Seed the corners. Every feature_size-th sample, in both directions, is
//    set to a uniform draw from the ambient random generator, restricted to
//    [-1, 1). These corner seeds are the only source of entropy; every other
//    value is derived from them by averaging.
//
// 2. Refine in octaves. With step := feature_size, while step > 1 we bisect
//    the step-sized cells, fill their midpoints, then halve step and repeat.
//    Each octave consists of two passes:
//
//    Diamond step — the center of every step-sized square becomes the mean of
//    its four corners plus a random displacement:
//
//        center = (a + b + c + d)/4 + rnd()*step*scale*roughness
//
//    where a..d are the square's corners. This is "midpoint displacement" in
//    its purest form.
//
//    Square step — the midpoint of every cell edge becomes the mean of the
//    four diamond neighbors that flank it (two corners plus the centers of
//    the two adjacent diamonds, which the diamond step has just written) plus
//    a random displacement:
//
//        h = (a + b + d + e)/4 + rnd()*step*scale*square_amplitude*roughness
//        v = (a + c + d + f)/4 + rnd()*step*scale*square_amplitude*roughness
//
//    The edge midpoints are what naive midpoint displacement leaves out and
//    every diamond-square variant fills in; the flanking neighbors e and f are
//    precisely the two diamond centers adjacent to the edge being filled.
//
// 3. Fade the displacement. After each octave the displacement scale is
//    multiplied by persistence + boost and boost is multiplied by boost_decay.
//    The amplitude therefore shrinks as steps shrink: coarse octaves move
//    more, fine octaves perturb less, which is what makes the surface look
//    natural instead of noisy.
//
// Randomness is drawn from the Generator passed as random — the same type as
// context.random_generator — one uniform draw in [-1, 1) per random value
// needed (rand.float64_range(-1, 1, random)). Point it at a seeded PRNG — for
// example rand.xoshiro256_random_generator(&state) with rand.reset_u64 — to
// make the output reproducible. Because the Generator's state lives behind the
// shared data pointer, successive calls that pass the same variable continue
// the random stream.
package diamond_square

import "core:mem"
import "core:math/rand"

// Config tunes the generated terrain. Fields are optional — pass a
// default_config() and override only what you need. All defaults reproduce
// the classic diamond-square behavior exactly.
Config :: struct {
	// roughness scales every displacement applied on top of a midpoint's
	// neighbor average. 1 is the classic amplitude; < 1 flattens hills, > 1
	// exaggerates them, 0 turns the result into a pure average-based
	// interpolation of the seeds.
	roughness: f64,
	// persistence is the per-octave multiplier that the displacement scale
	// converges to as steps shrink. The classic value is 0.8.
	persistence: f64,
	// first_boost is extra scale gain applied on the first octave only: with
	// the classic values the first octave multiplies the scale by
	// persistence + first_boost = 1.8.
	first_boost: f64,
	// boost_decay shrinks first_boost by this factor after every octave, so
	// later octaves converge on persistence. The classic value is 0.3.
	boost_decay: f64,
	// square_amplitude is the displacement amplitude of the square step
	// relative to the diamond step. The classic value is 0.5; the half
	// amplitude is what suppresses the checkerboard artifacts of naive
	// midpoint displacement.
	square_amplitude: f64,
}

// default_config returns the classic tuning, for which generate_with_config
// produces exactly the same map as make_layer.
default_config :: proc() -> Config {
	return {
		roughness        = 1.0,
		persistence      = 0.8,
		first_boost      = 1.0,
		boost_decay      = 0.3,
		square_amplitude = 0.5,
	}
}

// generate builds a w*h heightmap with the diamond-square algorithm, returned
// as a slice of T samples in row-major order (sample at (x, y) is [y*w + x]).
// The slice is allocated through allocator; delete it when done.
//
// random is the generator all random values are drawn from — pass the same
// type as context.random_generator, e.g. rand.xoshiro256_random_generator(&s),
// or just context.random_generator itself.
//
// feature_size must be a power of two and is conventionally <= min(w, h): it
// is the spacing of the initial random corner grid. w and h are otherwise
// arbitrary — the map wraps toroidally, so a sample on one edge neighbors the
// opposite edge. feature_size == 1 performs no octaves and returns the raw
// seed grid (plain white noise).
//
// T must be a floating-point type (f32, f64, ...).
generate :: proc(w, h, feature_size: int, random: rand.Generator, allocator: mem.Allocator, $T: typeid) -> []T {
	return generate_with_config(w, h, feature_size, random, allocator, default_config(), T)
}

// generate_with_config is generate with an explicit Config instead of the
// classic defaults.
generate_with_config :: proc(
	w, h, feature_size: int,
	random: rand.Generator,
	allocator: mem.Allocator,
	config: Config,
	$T: typeid,
) -> []T {
	vals := make([]T, w * h, allocator = allocator)

	// 1. Seed the corner grid.
	for y := 0; y < h; y += feature_size {
		for x := 0; x < w; x += feature_size {
			vals[x %% w + (y %% h) * w] = T(rand.float64_range(-1, 1, random))
		}
	}

	// scale is the amplitude budget per octave; boost is the extra gain that
	// fades from octave to octave (see Config).
	step_size := feature_size
	scale := T(1) / T(w)
	boost := T(config.first_boost)

	// 2. Refine: bisect the cells, fill their midpoints, halve the step.
	for step_size > 1 {
		half_step := step_size / 2
		roughness := T(config.roughness)

		// Diamond step: square centers from corner averages + displacement.
		for y := 0; y < h; y += step_size {
			for x := 0; x < w; x += step_size {
				// a..d: this cell's four corners.
				a := vals[x %% w + (y %% h) * w]
				b := vals[(x + step_size) %% w + (y %% h) * w]
				c := vals[x %% w + ((y + step_size) %% h) * w]
				d := vals[(x + step_size) %% w + ((y + step_size) %% h) * w]
				e := (a + b + c + d) / 4 + T(rand.float64_range(-1, 1, random)) * T(step_size) * scale * roughness
				vals[(x + half_step) %% w + ((y + half_step) %% h) * w] = e
			}
		}

		// Square step: cell-edge midpoints from flanking averages + a
		// half-amplitude displacement (square_amplitude below).
		amp := scale * T(config.square_amplitude) * roughness
		for y := 0; y < h; y += step_size {
			for x := 0; x < w; x += step_size {
				// a, b, c: this cell's corners; d: this cell's center (written
				// by the diamond step above); e, f: the centers of the two
				// adjacent diamonds — the "trailed" neighbors above/below and
				// left/right of the cell edge being filled.
				a := vals[x %% w + y %% h * w]
				b := vals[(x + step_size) %% w + y %% h * w]
				c := vals[x %% w + (y + step_size) %% h * w]
				d := vals[(x + half_step) %% w + (y + half_step) %% h * w]
				e := vals[(x + half_step) %% w + (y - half_step) %% h * w]
				f := vals[(x - half_step) %% w + (y + half_step) %% h * w]
				H := (a + b + d + e) / 4 + T(rand.float64_range(-1, 1, random)) * T(step_size) * amp
				G := (a + c + d + f) / 4 + T(rand.float64_range(-1, 1, random)) * T(step_size) * amp
				// H fills the horizontal edge (x + half, y), G the vertical
				// edge (x, y + half).
				vals[(x + half_step) %% w + y %% h * w] = H
				vals[x %% w + (y + half_step) %% h * w] = G
			}
		}

		// 3. Halve the step and fade the amplitude for the next octave.
		step_size /= 2
		scale *= T(config.persistence) + boost
		boost *= T(config.boost_decay)
	}

	return vals
}

// make_layer is the original entry point to this package, kept by name. It is
// generate with the classic defaults and the classic []f64 element type:
//
//	generate(w, h, feature_size, random, allocator, f64)
//
// random is the same Generator type as context.random_generator. Successive
// calls that pass the same generator variable continue the random stream.
make_layer :: proc(w, h, feature_size: int, random: rand.Generator, allocator: mem.Allocator) -> []f64 {
	return generate(w, h, feature_size, random, allocator, f64)
}