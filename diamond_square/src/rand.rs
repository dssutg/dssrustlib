// Rust port of the subset of the original's core:math/rand used by diamond_square:
// the xoshiro256** backend (rand_xoshiro256.rs) and the u64 / float64 draw
// routines of rand.rs it feeds. The generator contract is preserved: the
// state lives behind a shared mutable borrow, so successive calls that pass
// the same variable continue the random stream.

// The state for a xoshiro256** pseudorandom generator.
#[derive(Default)]
pub struct Xoshiro256RandomState {
    pub s: [u64; 4],
}

// Generator stands in for the original's `rand.Generator` — the same type as
// context.random_generator, as far as this package is concerned: it wraps the
// shared state and draws from the xoshiro256** backend. The original's
// procedure/data vtable pair and the other backends are elided; all draws are
// one xoshiro256** step per 64-bit read.
pub struct Generator<'a> {
    data: &'a mut Xoshiro256RandomState,
}

// Returns an instance of the xoshiro256** pseudorandom generator.  If no
// initial state is provided, the PRNG will be lazily initialized with the
// system timestamp counter on first-use. (Port note: the state argument is
// mandatory here and must outlive the returned generator.)
//
// WARNING: This random number generator is NOT cryptographically secure.
//
// Inputs:
// - state: The PRNG state to live behind the generator.
//
// Returns:
// - A `Generator` instance.
pub fn xoshiro256_random_generator(state: &mut Xoshiro256RandomState) -> Generator<'_> {
    Generator { data: state }
}

// The .Read path of xoshiro256_random_generator_proc for an 8-byte
// destination: one xoshiro256** output function and state transition.
fn read_u64(r: &mut Xoshiro256RandomState) -> u64 {
    if (r.s[0] | r.s[1] | r.s[2] | r.s[3]) == 0 {
        // The original lazily initializes an all-zero state from the cycle counter;
        // std has no cycle counter, so the system stand-in is the timestamp.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        init(r, nanos);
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

fn init(r: &mut Xoshiro256RandomState, seed: u64) {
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

// reset_u64 re-seeds the generator's state from a u64 seed. The original runs this
// through runtime.random_generator_reset_u64 → the backend's .Reset mode,
// which copies the 8 seed bytes and runs the splitmix64 expansion above.
pub fn reset_u64(seed: u64, gen: &mut Generator) {
    init(gen.data, seed);
}

// Generates a random 64 bit value using the provided random number generator.
// One call consumes exactly one xoshiro256** step.
pub fn uint64(gen: &mut Generator) -> u64 {
    read_u64(gen.data)
}

// Generates a random 63 bit value using the provided random number generator.
pub fn int63(gen: &mut Generator) -> i64 {
    (uint64(gen) << 1 >> 1) as i64
}

// Generates a random 63 bit value in the range `[0, n)` using the provided
// random number generator.
//
// WARNING: Panics if n is less than or equal to 0
pub fn int63_max(n: i64, gen: &mut Generator) -> i64 {
    if n <= 0 {
        panic!("Invalid argument to int63_max");
    }
    if (n & (n - 1)) == 0 {
        return int63(gen) & (n - 1);
    }
    let max = (((1u64 << 63) - 1) - ((1u64 << 63) % (n as u64))) as i64;
    let mut v = int63(gen);
    while v > max {
        v = int63(gen);
    }
    v % n
}

// Generates a random double floating point value in the range `[0, 1)` using
// the provided random number generator.
pub fn float64(gen: &mut Generator) -> f64 {
    int63_max(1 << 53, gen) as f64 / (1u64 << 53) as f64
}

// Generates a random double floating point value in the range `[low, high)`
// using the provided random number generator.
//
// WARNING: Panics if `high < low`
pub fn float64_range(low: f64, high: f64, gen: &mut Generator) -> f64 {
    assert!(low <= high, "low must be lower than or equal to high");
    let mut val = (high - low) * float64(gen) + low;
    if val >= high {
        // math.F64_EPSILON: the smallest number such that `1.0 + eps != 1.0`.
        val = f64::max(low, high * (1.0 - f64::EPSILON));
    }
    val
}
