/* Package diamond_square implements the diamond-square algorithm (also called
midpoint displacement or the "plasma fractal"): it refines a sparse grid of
random corner samples into a smooth w×h heightmap.

# How it works

The map is a w×h grid of samples, stored row-major: sample (x, y) lives at
slot y*w + x. All coordinates wrap with the floored-modulo operator (%%) so
the map is toroidal — the right edge meets the left edge, the bottom meets
the top.

1. Seed the corners. Every feature_size-th sample, in both directions, is
   set to a uniform draw from the ambient random generator, restricted to
   [-1, 1). These corner seeds are the only source of entropy; every other
   value is derived from them by averaging.

2. Refine in octaves. With step := feature_size, while step > 1 we bisect
   the step-sized cells, fill their midpoints, then halve step and repeat.
   Each octave consists of two passes:

   Diamond step — the center of every step-sized square becomes the mean of
   its four corners plus a random displacement:

       center = (a + b + c + d)/4 + rnd()*step*scale*roughness

   where a..d are the square's corners. This is "midpoint displacement" in
   its purest form.

   Square step — the midpoint of every cell edge becomes the mean of the
   four diamond neighbors that flank it (two corners plus the centers of
   the two adjacent diamonds, which the diamond step has just written) plus
   a random displacement:

       h = (a + b + d + e)/4 + rnd()*step*scale*square_amplitude*roughness
       v = (a + c + d + f)/4 + rnd()*step*scale*square_amplitude*roughness

   The edge midpoints are what naive midpoint displacement leaves out and
   every diamond-square variant fills in; the flanking neighbors e and f are
   precisely the two diamond centers adjacent to the edge being filled.

3. Fade the displacement. After each octave the displacement scale is
   multiplied by persistence + boost and boost is multiplied by boost_decay.
   The amplitude therefore shrinks as steps shrink: coarse octaves move
   more, fine octaves perturb less, which is what makes the surface look
   natural instead of noisy.

Randomness is drawn from the Generator passed as random — the same type as
context.random_generator — one uniform draw in [-1, 1) per random value
needed (rand.float64_range(-1, 1, random)). Point it at a seeded PRNG — for
example rand.xoshiro256_random_generator(&state) with rand.reset_u64 — to
make the output reproducible. Because the Generator's state lives behind the
shared data pointer, successive calls that pass the same variable continue
the random stream.
*/

use crate::rand::{float64_range, Generator};
use std::ops::{Add, Div, Mul, MulAssign, Sub};

// Element stands in for the original's `$T: typeid` type parameter: "T must be a
// floating-point type (f32, f64, ...)". The casts mirror the original's integer→float
// and f64→float conversions (round-to-nearest-even).
pub trait Element:
    Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + MulAssign
{
    fn from_f64(v: f64) -> Self;
    fn from_i64(v: i64) -> Self;
    fn one() -> Self;
}

impl Element for f64 {
    fn from_f64(v: f64) -> f64 {
        v
    }
    fn from_i64(v: i64) -> f64 {
        v as f64
    }
    fn one() -> f64 {
        1.0
    }
}

impl Element for f32 {
    fn from_f64(v: f64) -> f32 {
        v as f32
    }
    fn from_i64(v: i64) -> f32 {
        v as f32
    }
    fn one() -> f32 {
        1.0
    }
}

// `%%` is floored modulo; Rust's % is truncated, so negative operands
// ((y - half_step) and (x - half_step) at the wrap seam) need the floor
// normalization to land on the same toroidal sample.
fn floored_mod(v: i64, m: i64) -> i64 {
    let r = v % m;
    if r < 0 {
        r + m
    } else {
        r
    }
}

/// Config tunes the generated terrain. Fields are optional — pass a
/// default_config() and override only what you need. All defaults reproduce
/// the classic diamond-square behavior exactly.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// roughness scales every displacement applied on top of a midpoint's
    /// neighbor average. 1 is the classic amplitude; < 1 flattens hills, > 1
    /// exaggerates them, 0 turns the result into a pure average-based
    /// interpolation of the seeds.
    pub roughness: f64,
    /// persistence is the per-octave multiplier that the displacement scale
    /// converges to as steps shrink. The classic value is 0.8.
    pub persistence: f64,
    /// first_boost is extra scale gain applied on the first octave only: with
    /// the classic values the first octave multiplies the scale by
    /// persistence + first_boost = 1.8.
    pub first_boost: f64,
    /// boost_decay shrinks first_boost by this factor after every octave, so
    /// later octaves converge on persistence. The classic value is 0.3.
    pub boost_decay: f64,
    /// square_amplitude is the displacement amplitude of the square step
    /// relative to the diamond step. The classic value is 0.5; the half
    /// amplitude is what suppresses the checkerboard artifacts of naive
    /// midpoint displacement.
    pub square_amplitude: f64,
}

/// default_config returns the classic tuning, for which generate_with_config
/// produces exactly the same map as make_layer.
pub fn default_config() -> Config {
    Config {
        roughness: 1.0,
        persistence: 0.8,
        first_boost: 1.0,
        boost_decay: 0.3,
        square_amplitude: 0.5,
    }
}

/// generate builds a w*h heightmap with the diamond-square algorithm, returned
/// as a slice of T samples in row-major order (sample at (x, y) is [y*w + x]).
/// The Vec owns its allocation and frees on drop. (Port note: the original
/// allocator parameter is gone; the returned Vec manages its own memory.)
///
/// random is the generator all random values are drawn from — pass the same
/// type as context.random_generator, e.g. rand.xoshiro256_random_generator(&s),
/// or just context.random_generator itself.
///
/// feature_size must be a power of two and is conventionally <= min(w, h): it
/// is the spacing of the initial random corner grid. w and h are otherwise
/// arbitrary — the map wraps toroidally, so a sample on one edge neighbors the
/// opposite edge. feature_size == 1 performs no octaves and returns the raw
/// seed grid (plain white noise).
///
/// T must be a floating-point type (f32, f64, ...).
pub fn generate<T: Element>(
    w: usize,
    h: usize,
    feature_size: usize,
    random: &mut Generator,
) -> Vec<T> {
    generate_with_config(w, h, feature_size, random, default_config())
}

/// generate_with_config is generate with an explicit Config instead of the
/// classic defaults.
pub fn generate_with_config<T: Element>(
    w: usize,
    h: usize,
    feature_size: usize,
    random: &mut Generator,
    config: Config,
) -> Vec<T> {
    let wi = w as i64;
    let hi = h as i64;
    let fi = feature_size as i64;

    // at(xi, yi) is the original's `vals[xi %% w + (yi %% h) * w]` slot.
    let at =
        |xi: i64, yi: i64| -> usize { (floored_mod(xi, wi) + floored_mod(yi, hi) * wi) as usize };

    let mut vals = vec![T::from_i64(0); w * h];

    // 1. Seed the corner grid.
    let mut y = 0;
    while y < hi {
        let mut x = 0;
        while x < wi {
            vals[at(x, y)] = T::from_f64(float64_range(-1.0, 1.0, random));
            x += fi;
        }
        y += fi;
    }

    // scale is the amplitude budget per octave; boost is the extra gain that
    // fades from octave to octave (see Config).
    let mut step_size = fi;
    let mut scale = T::one() / T::from_i64(wi);
    let mut boost = T::from_f64(config.first_boost);

    // 2. Refine: bisect the cells, fill their midpoints, halve the step.
    while step_size > 1 {
        let half_step = step_size / 2;
        let roughness = T::from_f64(config.roughness);

        // Diamond step: square centers from corner averages + displacement.
        let mut y = 0;
        while y < hi {
            let mut x = 0;
            while x < wi {
                // a..d: this cell's four corners.
                let a = vals[at(x, y)];
                let b = vals[at(x + step_size, y)];
                let c = vals[at(x, y + step_size)];
                let d = vals[at(x + step_size, y + step_size)];
                let e = (a + b + c + d) / T::from_i64(4)
                    + T::from_f64(float64_range(-1.0, 1.0, random))
                        * T::from_i64(step_size)
                        * scale
                        * roughness;
                vals[at(x + half_step, y + half_step)] = e;
                x += step_size;
            }
            y += step_size;
        }

        // Square step: cell-edge midpoints from flanking averages + a
        // half-amplitude displacement (square_amplitude below).
        let amp = scale * T::from_f64(config.square_amplitude) * roughness;
        let mut y = 0;
        while y < hi {
            let mut x = 0;
            while x < wi {
                // a, b, c: this cell's corners; d: this cell's center (written
                // by the diamond step above); e, f: the centers of the two
                // adjacent diamonds — the "trailed" neighbors above/below and
                // left/right of the cell edge being filled.
                let a = vals[at(x, y)];
                let b = vals[at(x + step_size, y)];
                let c = vals[at(x, y + step_size)];
                let d = vals[at(x + half_step, y + half_step)];
                let e = vals[at(x + half_step, y - half_step)];
                let f = vals[at(x - half_step, y + half_step)];
                let h = (a + b + d + e) / T::from_i64(4)
                    + T::from_f64(float64_range(-1.0, 1.0, random)) * T::from_i64(step_size) * amp;
                let g = (a + c + d + f) / T::from_i64(4)
                    + T::from_f64(float64_range(-1.0, 1.0, random)) * T::from_i64(step_size) * amp;
                // H fills the horizontal edge (x + half, y), G the vertical
                // edge (x, y + half).
                vals[at(x + half_step, y)] = h;
                vals[at(x, y + half_step)] = g;
                x += step_size;
            }
            y += step_size;
        }

        // 3. Halve the step and fade the amplitude for the next octave.
        step_size /= 2;
        scale *= T::from_f64(config.persistence) + boost;
        boost *= T::from_f64(config.boost_decay);
    }

    vals
}

/// make_layer is the original entry point to this package, kept by name. It is
/// generate with the classic defaults and the classic f64 element type:
///
///	generate::<f64>(w, h, feature_size, random)
///
/// random is the same Generator type as context.random_generator. Successive
/// calls that pass the same generator variable continue the random stream.
pub fn make_layer(w: usize, h: usize, feature_size: usize, random: &mut Generator) -> Vec<f64> {
    generate::<f64>(w, h, feature_size, random)
}
