//! Core random generator interface, integer/range draws, floating-point draws, permutations, shuffles and choices.

///
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Generator_Query_Info {
    /// Raw flag bits.
    pub bits: u32,
}

impl Generator_Query_Info {
    /// Cryptographic generator flag.
    pub const CRYPTOGRAPHIC: u32 = 1 << 0;
    /// Uniform distribution flag.
    pub const UNIFORM: u32 = 1 << 1;
    /// External entropy flag.
    pub const EXTERNAL_ENTROPY: u32 = 1 << 2;
    /// Resettable flag.
    pub const RESETTABLE: u32 = 1 << 3;

    /// Return whether the given flag bit is set.
    pub fn has(self, flag: u32) -> bool {
        return (self.bits & flag) != 0;
    }
}

///
pub trait Random_Generator {
    /// Fill `p` with random bytes. Returns `false` when the generator is not initialized.
    fn read_bytes(&mut self, p: &mut [u8]) -> bool;
    /// Reset the generator from a seed byte slice.
    fn reset_bytes(&mut self, p: &[u8]);
    /// Return the generator's query flags.
    fn query_info(&self) -> Generator_Query_Info;
}

///
pub type Generator<'a> = &'a mut dyn Random_Generator;

/// Reset the generator from a `u64` seed.
pub fn reset_u64(seed: u64, gen: &mut dyn Random_Generator) {
    gen.reset_bytes(&seed.to_le_bytes());
    return;
}

/// Reset the generator from a seed byte slice.
pub fn reset_bytes(bytes: &[u8], gen: &mut dyn Random_Generator) {
    gen.reset_bytes(bytes);
    return;
}

/// Query the generator's capabilities.
pub fn query_info(gen: &mut dyn Random_Generator) -> Generator_Query_Info {
    return gen.query_info();
}

/// Generate a random 32-bit value.
pub fn uint32(gen: &mut dyn Random_Generator) -> u32 {
    return uint64(gen) as u32;
}

/// Generate a random 64-bit value.
pub fn uint64(gen: &mut dyn Random_Generator) -> u64 {
    let mut buf = [0u8; 8];
    let ok = gen.read_bytes(&mut buf);
    if !ok {
        panic!("uninitialized gen/context.random_generator");
    }
    return u64::from_le_bytes(buf);
}

/// Generate a random 128-bit value.
pub fn uint128(gen: &mut dyn Random_Generator) -> u128 {
    let a = uint64(gen) as u128;
    let b = uint64(gen) as u128;
    return (a << 64) | b;
}

/// Generate a random 31-bit non-negative value.
pub fn int31(gen: &mut dyn Random_Generator) -> i32 {
    let v = uint32(gen);
    return ((v << 1) >> 1) as i32;
}

/// Generate a random 63-bit non-negative value.
pub fn int63(gen: &mut dyn Random_Generator) -> i64 {
    let v = uint64(gen);
    return ((v << 1) >> 1) as i64;
}

/// Generate a random 127-bit non-negative value.
pub fn int127(gen: &mut dyn Random_Generator) -> i128 {
    let v = uint128(gen);
    return ((v << 1) >> 1) as i128;
}

/// Generate a random value in `[0, n)`.
pub fn int31_max(n: i32, gen: &mut dyn Random_Generator) -> i32 {
    if n <= 0 {
        panic!("Invalid argument to int31_max");
    }
    if (n & (n - 1)) == 0 {
        return int31(gen) & (n - 1);
    }
    let max = ((1u64 << 31) - 1 - ((1u64 << 31) % (n as u32 as u64))) as i32;
    let mut v = int31(gen);
    while v > max {
        v = int31(gen);
    }
    return v % n;
}

/// Generate a random value in `[0, n)`.
pub fn int63_max(n: i64, gen: &mut dyn Random_Generator) -> i64 {
    if n <= 0 {
        panic!("Invalid argument to int63_max");
    }
    if (n & (n - 1)) == 0 {
        return int63(gen) & (n - 1);
    }
    let max = ((1u64 << 63) - 1 - ((1u64 << 63) % (n as u64))) as i64;
    let mut v = int63(gen);
    while v > max {
        v = int63(gen);
    }
    return v % n;
}

/// Generate a random value in `[0, n)`.
pub fn int127_max(n: i128, gen: &mut dyn Random_Generator) -> i128 {
    if n <= 0 {
        panic!("Invalid argument to int127_max");
    }
    if (n & (n - 1)) == 0 {
        return int127(gen) & (n - 1);
    }
    let max = ((1u128 << 127) - 1 - ((1u128 << 127) % (n as u128))) as i128;
    let mut v = int127(gen);
    while v > max {
        v = int127(gen);
    }
    return v % n;
}

/// Generate a random value in `[0, n)`.
pub fn int_max(n: isize, gen: &mut dyn Random_Generator) -> isize {
    if n <= 0 {
        panic!("Invalid argument to int_max");
    }
    if std::mem::size_of::<isize>() == 4 {
        return int31_max(n as i32, gen) as isize;
    }
    return int63_max(n as i64, gen) as isize;
}

/// Generate a random value in `[0, n)`.
pub fn uint32_max(n: u32, gen: &mut dyn Random_Generator) -> u32 {
    if n == 0 {
        panic!("Invalid argument to uint32_max");
    }
    if (n & (n - 1)) == 0 {
        return uint32(gen) & (n - 1);
    }
    let min = n.wrapping_neg() % n;
    let mut v = uint32(gen);
    while v < min {
        v = uint32(gen);
    }
    return v % n;
}

/// Generate a random value in `[0, n)`.
pub fn uint64_max(n: u64, gen: &mut dyn Random_Generator) -> u64 {
    if n == 0 {
        panic!("Invalid argument to uint64_max");
    }
    if (n & (n - 1)) == 0 {
        return uint64(gen) & (n - 1);
    }
    let min = n.wrapping_neg() % n;
    let mut v = uint64(gen);
    while v < min {
        v = uint64(gen);
    }
    return v % n;
}

/// Generate a random value in `[0, n)`.
pub fn uint128_max(n: u128, gen: &mut dyn Random_Generator) -> u128 {
    if n == 0 {
        panic!("Invalid argument to uint128_max");
    }
    if (n & (n - 1)) == 0 {
        return uint128(gen) & (n - 1);
    }
    let min = n.wrapping_neg() % n;
    let mut v = uint128(gen);
    while v < min {
        v = uint128(gen);
    }
    return v % n;
}

/// Generate a random value in `[0, n)`.
pub fn uint_max(n: usize, gen: &mut dyn Random_Generator) -> usize {
    if n == 0 {
        panic!("Invalid argument to uint_max");
    }
    if std::mem::size_of::<usize>() == 4 {
        return uint32_max(n as u32, gen) as usize;
    }
    return uint64_max(n as u64, gen) as usize;
}

/// Generate a random value in `[lo, hi)`.
pub fn uint32_range(lo: u32, hi: u32, gen: &mut dyn Random_Generator) -> u32 {
    assert!(
        lo < hi,
        "Invalid arguments to uint32_range: lo must be less than hi"
    );
    let range = hi - lo;
    if (range & (range - 1)) == 0 {
        return lo + (uint32(gen) & (range - 1));
    }
    let threshold = range.wrapping_neg() % range;
    let mut v = uint32(gen);
    while v < threshold {
        v = uint32(gen);
    }
    return lo + (v % range);
}

/// Generate a random value in `[lo, hi)`.
pub fn uint64_range(lo: u64, hi: u64, gen: &mut dyn Random_Generator) -> u64 {
    assert!(
        lo < hi,
        "Invalid arguments to uint64_range: lo must be less than hi"
    );
    let range = hi - lo;
    if (range & (range - 1)) == 0 {
        return lo + (uint64(gen) & (range - 1));
    }
    let threshold = range.wrapping_neg() % range;
    let mut v = uint64(gen);
    while v < threshold {
        v = uint64(gen);
    }
    return lo + (v % range);
}

/// Generate a random value in `[lo, hi)`.
pub fn uint128_range(lo: u128, hi: u128, gen: &mut dyn Random_Generator) -> u128 {
    assert!(
        lo < hi,
        "Invalid arguments to uint128_range: lo must be less than hi"
    );
    let range = hi - lo;
    if (range & (range - 1)) == 0 {
        return lo + (uint128(gen) & (range - 1));
    }
    let threshold = range.wrapping_neg() % range;
    let mut v = uint128(gen);
    while v < threshold {
        v = uint128(gen);
    }
    return lo + (v % range);
}

/// Generate a random value in `[lo, hi)`.
pub fn uint_range(lo: usize, hi: usize, gen: &mut dyn Random_Generator) -> usize {
    assert!(
        lo < hi,
        "Invalid arguments to uint_range: lo must be less than hi"
    );
    if std::mem::size_of::<usize>() == 4 {
        return uint32_range(lo as u32, hi as u32, gen) as usize;
    }
    return uint64_range(lo as u64, hi as u64, gen) as usize;
}

/// Generate a random value in `[lo, hi)`.
pub fn int32_range(lo: i32, hi: i32, gen: &mut dyn Random_Generator) -> i32 {
    assert!(
        lo < hi,
        "Invalid arguments to int32_range: lo must be less than hi"
    );
    let range = (hi as u32).wrapping_sub(lo as u32);
    if (range & (range - 1)) == 0 {
        return lo.wrapping_add((uint32(gen) & (range - 1)) as i32);
    }
    let threshold = range.wrapping_neg() % range;
    let mut v = uint32(gen);
    while v < threshold {
        v = uint32(gen);
    }
    return lo.wrapping_add((v % range) as i32);
}

/// Generate a random value in `[lo, hi)`.
pub fn int64_range(lo: i64, hi: i64, gen: &mut dyn Random_Generator) -> i64 {
    assert!(
        lo < hi,
        "Invalid arguments to int64_range: lo must be less than hi"
    );
    let range = (hi as u64).wrapping_sub(lo as u64);
    if (range & (range - 1)) == 0 {
        return lo.wrapping_add((uint64(gen) & (range - 1)) as i64);
    }
    let threshold = range.wrapping_neg() % range;
    let mut v = uint64(gen);
    while v < threshold {
        v = uint64(gen);
    }
    return lo.wrapping_add((v % range) as i64);
}

/// Generate a random value in `[lo, hi)`.
pub fn int128_range(lo: i128, hi: i128, gen: &mut dyn Random_Generator) -> i128 {
    assert!(
        lo < hi,
        "Invalid arguments to int128_range: lo must be less than hi"
    );
    let range = (hi as u128).wrapping_sub(lo as u128);
    if (range & (range - 1)) == 0 {
        return lo.wrapping_add((uint128(gen) & (range - 1)) as i128);
    }
    let threshold = range.wrapping_neg() % range;
    let mut v = uint128(gen);
    while v < threshold {
        v = uint128(gen);
    }
    return lo.wrapping_add((v % range) as i128);
}

/// Generate a random value in `[lo, hi)`.
pub fn int_range(lo: isize, hi: isize, gen: &mut dyn Random_Generator) -> isize {
    assert!(
        lo < hi,
        "Invalid arguments to int_range: lo must be less than hi"
    );
    if std::mem::size_of::<isize>() == 4 {
        return int32_range(lo as i32, hi as i32, gen) as isize;
    }
    return int64_range(lo as i64, hi as i64, gen) as isize;
}

/// Generate a random `f64` in `[0, 1)`.
pub fn float64(gen: &mut dyn Random_Generator) -> f64 {
    let n = int63_max(1i64 << 53, gen) as f64;
    return n / ((1u64 << 53) as f64);
}

/// Generate a random `f32` in `[0, 1)`.
pub fn float32(gen: &mut dyn Random_Generator) -> f32 {
    let n = int31_max(1i32 << 24, gen) as f32;
    return n / ((1u32 << 24) as f32);
}

fn nextafter_f64(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f64::from_bits(1).copysign(y);
    }
    if (y > x) == (x > 0.0) {
        return f64::from_bits(x.to_bits() + 1);
    }
    return f64::from_bits(x.to_bits() - 1);
}

fn nextafter_f32(x: f32, y: f32) -> f32 {
    if x.is_nan() || y.is_nan() {
        return f32::NAN;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f32::from_bits(1).copysign(y);
    }
    if (y > x) == (x > 0.0) {
        return f32::from_bits(x.to_bits() + 1);
    }
    return f32::from_bits(x.to_bits() - 1);
}

/// Generate a random `f64` in `[low, high)`.
pub fn float64_range(low: f64, high: f64, gen: &mut dyn Random_Generator) -> f64 {
    assert!(low <= high, "low must be lower than or equal to high");
    let f = float64(gen);
    let range = high - low;
    let mut val: f64;
    if range.is_infinite() {
        val = 2.0 * ((high * 0.5 - low * 0.5) * f + low * 0.5);
    } else {
        val = range * f + low;
    }
    if val >= high {
        val = nextafter_f64(high, low);
    }
    return val;
}

/// Generate a random `f32` in `[low, high)`.
pub fn float32_range(low: f32, high: f32, gen: &mut dyn Random_Generator) -> f32 {
    assert!(low <= high, "low must be lower than or equal to high");
    let f = float32(gen);
    let range = high - low;
    let mut val: f32;
    if range.is_infinite() {
        val = 2.0 * ((high * 0.5 - low * 0.5) * f + low * 0.5);
    } else {
        val = range * f + low;
    }
    if val >= high {
        val = nextafter_f32(high, low);
    }
    return val;
}

/// Fill a byte slice with random values. Returns the number of bytes written.
pub fn read(p: &mut [u8], gen: &mut dyn Random_Generator) -> usize {
    if !gen.read_bytes(p) {
        return 0;
    }
    return p.len();
}

/// Create a random permutation of `0..n`.
pub fn perm(n: isize, gen: &mut dyn Random_Generator) -> Vec<isize> {
    let mut m: Vec<isize> = Vec::with_capacity(n as usize);
    let mut i = 0isize;
    while i < n {
        m.push(0);
        i += 1;
    }
    i = 0;
    while i < n {
        let j = int_max(i + 1, gen);
        m[i as usize] = m[j as usize];
        m[j as usize] = i;
        i += 1;
    }
    return m;
}

/// Randomly shuffle a slice.
pub fn shuffle<T>(array: &mut [T], gen: &mut dyn Random_Generator) {
    let n = array.len() as i64;
    if n < 2 {
        return;
    }
    let mut i = n - 1;
    while i > ((1i64 << 31) - 2) {
        let j = int63_max(i + 1, gen);
        array.swap(i as usize, j as usize);
        i -= 1;
    }
    while i > 0 {
        let j = int31_max((i + 1) as i32, gen);
        array.swap(i as usize, j as usize);
        i -= 1;
    }
    return;
}

/// Return a random element from a slice, or the element's default when empty.
pub fn choice<T: Copy + Default>(array: &[T], gen: &mut dyn Random_Generator) -> T {
    let n = array.len() as i64;
    if n < 1 {
        return T::default();
    }
    let idx = int63_max(n, gen);
    return array[idx as usize];
}

///
pub trait Enum_Choice: Copy + Default + PartialEq + 'static {
    /// The enum's values in declaration order (aliases included).
    const VALUES: &'static [Self];
}

/// Return a random enum value.
pub fn choice_enum<T: Enum_Choice>(gen: &mut dyn Random_Generator) -> T {
    return choice(T::VALUES, gen);
}

/// Return a random value from a bit set represented by its set values in ascending order. Returns `(default, false)` when the set is empty.
pub fn choice_bit_set<T: Copy + Default>(
    values: &[T],
    gen: &mut dyn Random_Generator,
) -> (T, bool) {
    let total = values.len();
    if total == 0 {
        return (T::default(), false);
    }
    let mut target = int_max(total as isize, gen);
    let mut i = 0usize;
    while i < total {
        if target == 0 {
            return (values[i], true);
        }
        target -= 1;
        i += 1;
    }
    return (T::default(), false);
}
