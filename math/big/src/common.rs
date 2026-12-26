//! Common types, constants and flags for the big integer package.

use std::sync::OnceLock;

/// A single limb, stored in the low 63 bits of a `u64`.
pub type DIGIT = u64;
/// A double-width intermediate word.
pub type _WORD = u128;

/// Number of bits in a limb.
pub const _DIGIT_BITS: u32 = 63;
/// Number of bits in the backing `u64` type.
pub const _DIGIT_TYPE_BITS: u32 = 64;
/// Number of bits in a double-width word.
pub const _WORD_BITS: u32 = 126;
/// Number of bits in the backing `u128` type.
pub const _WORD_TYPE_BITS: u32 = 128;
/// Number of unused top bits in a limb.
pub const _DIGIT_NAILS: u32 = 1;
/// Mask of a valid limb value.
pub const _MASK: DIGIT = (1u64 << 63) - 1;
/// Maximum limb value.
pub const _DIGIT_MAX: DIGIT = _MASK;
/// Maximum number of comba digits.
pub const _MAX_COMBA: usize = 1 << (_WORD_TYPE_BITS - 2 * _DIGIT_BITS);
/// Comba work-array size.
pub const _WARRAY: usize = 1 << ((_WORD_TYPE_BITS - 2 * _DIGIT_BITS) + 1);

/// Maximum bit count for an `Int`.
pub const _MAX_BIT_COUNT: usize = usize::MAX - 2;
/// Maximum digit count for an `Int`.
pub const _MAX_DIGIT_COUNT: usize = _MAX_BIT_COUNT / (_DIGIT_BITS as usize);
/// Minimum number of allocated digits.
pub const _MIN_DIGIT_COUNT: usize = 3;
/// Default number of allocated digits.
pub const _DEFAULT_DIGIT_COUNT: usize = 32;
/// Table size for modular exponentiation.
pub const _TAB_SIZE: usize = 256;
/// Maximum sliding window size (0 means no cap).
pub const _MAX_WIN_SIZE: usize = 0;

/// Multiplication Karatsuba cutoff.
pub const MUL_KARATSUBA_CUTOFF: usize = 80;
/// Squaring Karatsuba cutoff.
pub const SQR_KARATSUBA_CUTOFF: usize = 120;
/// Multiplication Toom-Cook cutoff.
pub const MUL_TOOM_CUTOFF: usize = 350;
/// Squaring Toom-Cook cutoff.
pub const SQR_TOOM_CUTOFF: usize = 400;
/// Maximum Newton iterations for `root_n`.
pub const MAX_ITERATIONS_ROOT_N: usize = 500;
/// Largest `N` for which `N!` is computed.
pub const FACTORIAL_MAX_N: usize = 1_000_000;
/// Cutoff for the binary-split factorial.
pub const FACTORIAL_BINARY_SPLIT_CUTOFF: usize = 6100;
/// Maximum recursion level for the binary-split factorial.
pub const FACTORIAL_BINARY_SPLIT_MAX_RECURSIONS: usize = 100;
/// Maximum iterations for random prime generation.
pub const MAX_ITERATIONS_RANDOM_PRIME: usize = 1_000_000;
/// Whether to use the Lucas-Selfridge test instead of Frobenius-Underwood.
pub const MATH_BIG_USE_LUCAS_SELFRIDGE_TEST: bool = false;
/// Whether to use the Frobenius-Underwood test.
pub const MATH_BIG_USE_FROBENIUS_TEST: bool = !MATH_BIG_USE_LUCAS_SELFRIDGE_TEST;
/// Whether to use Miller-Rabin only by default.
pub const USE_MILLER_RABIN_ONLY: bool = false;
/// Base-10 extraction divisor.
pub const ITOA_DIVISOR: DIGIT = 1_000_000_000_000_000_000;
/// Base-10 extraction digit count.
pub const ITOA_COUNT: i32 = 18;
/// Largest radix that accepts non-finite strings.
pub const _MAX_NON_FINITE_RADIX: i8 = 23;

/// Sign of an `Int`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Sign {
    /// Zero or positive.
    #[default]
    Zero_or_Positive = 0,
    /// Negative.
    Negative = 1,
}

/// Individual `Int` flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    /// Not-a-number.
    NaN,
    /// Infinity.
    Inf,
    /// Immutable destination.
    Immutable,
}

/// A set of `Int` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    /// Raw flag bits.
    pub bits: u8,
}

impl Flags {
    /// Empty flag set.
    pub const EMPTY: Flags = Flags { bits: 0 };
    /// NaN flag.
    pub const NAN: Flags = Flags { bits: 1 << 0 };
    /// Infinity flag.
    pub const INF: Flags = Flags { bits: 1 << 1 };
    /// Immutable flag.
    pub const IMMUTABLE: Flags = Flags { bits: 1 << 2 };

    /// Return whether all bits in `other` are set.
    pub fn contains(self, other: Flags) -> bool {
        return (self.bits & other.bits) == other.bits;
    }

    /// Insert all bits from `other`.
    pub fn insert(&mut self, other: Flags) {
        self.bits |= other.bits;
        return;
    }

    /// Remove all bits in `other`.
    pub fn remove(&mut self, other: Flags) {
        self.bits &= !other.bits;
        return;
    }

    /// Return whether no flags are set.
    pub fn is_empty(self) -> bool {
        return self.bits == 0;
    }
}

impl std::ops::BitOr for Flags {
    type Output = Flags;
    fn bitor(self, rhs: Flags) -> Flags {
        return Flags {
            bits: self.bits | rhs.bits,
        };
    }
}

impl std::ops::BitAnd for Flags {
    type Output = Flags;
    fn bitand(self, rhs: Flags) -> Flags {
        return Flags {
            bits: self.bits & rhs.bits,
        };
    }
}

/// Errors returned by the big integer package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Error {
    /// No error.
    None = 0,
    /// Allocation failed.
    Out_Of_Memory = 1,
    /// Invalid pointer.
    Invalid_Pointer = 2,
    /// Invalid argument.
    Invalid_Argument = 3,
    /// Allocation mode not implemented.
    Mode_Not_Implemented = 4,
    /// Destination is immutable.
    Assignment_To_Immutable = 10,
    /// Maximum iterations reached.
    Max_Iterations_Reached = 11,
    /// Buffer overflow.
    Buffer_Overflow = 12,
    /// Integer overflow.
    Integer_Overflow = 13,
    /// Integer underflow.
    Integer_Underflow = 14,
    /// Empty input.
    Empty_Input = 20,
    /// Invalid character.
    Invalid_Character = 21,
    /// Trailing whitespace.
    Trailing_Whitespace = 22,
    /// Division by zero.
    Division_by_Zero = 30,
    /// Math domain error.
    Math_Domain_Error = 31,
    /// Cannot open file.
    Cannot_Open_File = 50,
    /// Cannot read file.
    Cannot_Read_File = 51,
    /// Cannot write file.
    Cannot_Write_File = 52,
    /// Unimplemented.
    Unimplemented = 127,
}

impl Error {
    /// Alias for [`Error::None`].
    pub const Okay: Error = Error::None;
}

/// Return the human-readable string for an error.
pub fn error_string(e: Error) -> &'static str {
    match e {
        Error::None => return "None",
        Error::Out_Of_Memory => return "Out of memory",
        Error::Invalid_Pointer => return "Invalid pointer",
        Error::Invalid_Argument => return "Invalid argument",
        Error::Mode_Not_Implemented => return "Allocation mode not implemented",
        Error::Assignment_To_Immutable => return "Assignment to immutable",
        Error::Max_Iterations_Reached => return "Max iterations reached",
        Error::Buffer_Overflow => return "Buffer overflow",
        Error::Integer_Overflow => return "Integer overflow",
        Error::Integer_Underflow => return "Integer underflow",
        Error::Empty_Input => return "Empty input",
        Error::Invalid_Character => return "Invalid character",
        Error::Trailing_Whitespace => return "Trailing whitespace",
        Error::Division_by_Zero => return "Division by zero",
        Error::Math_Domain_Error => return "Math domain error",
        Error::Cannot_Open_File => return "Cannot_Open_File",
        Error::Cannot_Read_File => return "Cannot_Read_File",
        Error::Cannot_Write_File => return "Cannot_Write_File",
        Error::Unimplemented => return "Unimplemented",
    }
}

/// Primality generation flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Primality_Flags {
    /// Raw flag bits.
    pub bits: u8,
}

impl Primality_Flags {
    /// Empty flag set.
    pub const EMPTY: Primality_Flags = Primality_Flags { bits: 0 };
    /// Make the prime congruent to 3 mod 4.
    pub const BLUM_BLUM_SHUB: Primality_Flags = Primality_Flags { bits: 1 << 0 };
    /// Make `(p - 1) / 2` prime as well.
    pub const SAFE: Primality_Flags = Primality_Flags { bits: 1 << 1 };
    /// Set the second-highest bit.
    pub const SECOND_MSB_ON: Primality_Flags = Primality_Flags { bits: 1 << 3 };

    /// Return whether all bits in `other` are set.
    pub fn contains(self, other: Primality_Flags) -> bool {
        return (self.bits & other.bits) == other.bits;
    }

    /// Insert all bits from `other`.
    pub fn insert(&mut self, other: Primality_Flags) {
        self.bits |= other.bits;
        return;
    }

    /// Return whether no flags are set.
    pub fn is_empty(self) -> bool {
        return self.bits == 0;
    }
}

impl std::ops::BitOr for Primality_Flags {
    type Output = Primality_Flags;
    fn bitor(self, rhs: Primality_Flags) -> Primality_Flags {
        return Primality_Flags {
            bits: self.bits | rhs.bits,
        };
    }
}

/// Byte order for pack/unpack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum Order {
    /// Least-significant word first.
    LSB_First = -1,
    /// Most-significant word first.
    MSB_First = 1,
}

/// An arbitrary-precision signed integer.
#[derive(Clone, Debug)]
pub struct Int {
    /// Number of used limbs.
    pub used: usize,
    /// Backing limb storage; `digit.len()` is the allocated digit count.
    pub digit: Vec<DIGIT>,
    /// Sign of the value.
    pub sign: Sign,
    /// Special-value and immutability flags.
    pub flags: Flags,
}

impl Default for Int {
    fn default() -> Self {
        return Int {
            used: 0,
            digit: Vec::new(),
            sign: Sign::Zero_or_Positive,
            flags: Flags::EMPTY,
        };
    }
}

impl Int {
    /// Construct a zero-valued, uninitialized `Int`.
    pub fn new() -> Int {
        return Int::default();
    }
}

/// A lazily-initialized, immutable global `Int` constant.
/// Rust's `Int` owns a `Vec`, so these constants are represented by a thread-safe lazy cell that dereferences to the immutable `Int`.
pub struct Immutable_Int {
    cell: OnceLock<Int>,
    init: fn() -> Int,
}

impl std::ops::Deref for Immutable_Int {
    type Target = Int;

    /// Return the initialized immutable value.
    fn deref(&self) -> &Int {
        return self.cell.get_or_init(self.init);
    }
}

fn make_int_zero() -> Int {
    let mut a = Int::new();
    let _ = crate::int::internal_int_set_from_integer(&mut a, 0i32, false);
    a.flags = Flags::IMMUTABLE;
    return a;
}

fn make_int_one() -> Int {
    let mut a = Int::new();
    let _ = crate::int::internal_int_set_from_integer(&mut a, 1i32, false);
    a.flags = Flags::IMMUTABLE;
    return a;
}

fn make_int_minus_one() -> Int {
    let mut a = Int::new();
    let _ = crate::int::internal_int_set_from_integer(&mut a, -1i32, false);
    a.flags = Flags::IMMUTABLE;
    return a;
}

fn make_int_nan() -> Int {
    let mut a = Int::new();
    let _ = crate::int::internal_int_set_from_integer(&mut a, 1i32, false);
    a.flags = Flags::IMMUTABLE | Flags::NAN;
    return a;
}

fn make_int_inf() -> Int {
    let mut a = Int::new();
    let _ = crate::int::internal_int_set_from_integer(&mut a, 1i32, false);
    a.flags = Flags::IMMUTABLE | Flags::INF;
    return a;
}

fn make_int_minus_inf() -> Int {
    let mut a = Int::new();
    let _ = crate::int::internal_int_set_from_integer(&mut a, -1i32, false);
    a.flags = Flags::IMMUTABLE | Flags::INF;
    return a;
}

/// Immutable constant zero.
pub static INT_ZERO: Immutable_Int = Immutable_Int {
    cell: OnceLock::new(),
    init: make_int_zero,
};

/// Immutable constant one.
pub static INT_ONE: Immutable_Int = Immutable_Int {
    cell: OnceLock::new(),
    init: make_int_one,
};

/// Immutable constant minus one.
pub static INT_MINUS_ONE: Immutable_Int = Immutable_Int {
    cell: OnceLock::new(),
    init: make_int_minus_one,
};

/// Immutable constant NaN.
pub static INT_NAN: Immutable_Int = Immutable_Int {
    cell: OnceLock::new(),
    init: make_int_nan,
};

/// Immutable constant positive infinity.
pub static INT_INF: Immutable_Int = Immutable_Int {
    cell: OnceLock::new(),
    init: make_int_inf,
};

/// Immutable constant negative infinity.
pub static INT_MINUS_INF: Immutable_Int = Immutable_Int {
    cell: OnceLock::new(),
    init: make_int_minus_inf,
};

/// A rational number `a / b`.
#[derive(Clone, Debug, Default)]
pub struct Rat {
    /// Numerator.
    pub a: Int,
    /// Denominator.
    pub b: Int,
}

/// Return whether a flag set contains the immutable flag.
pub(crate) fn is_immutable(a: &Int) -> bool {
    return a.flags.contains(Flags::IMMUTABLE);
}

/// Return whether an `Int` has NaN or Inf set.
pub(crate) fn is_non_finite(a: &Int) -> bool {
    return a.flags.contains(Flags::NAN) || a.flags.contains(Flags::INF);
}

/// Return `Assignment_To_Immutable` if `a` is immutable.
pub(crate) fn error_if_immutable(a: &Int) -> Error {
    if is_immutable(a) {
        return Error::Assignment_To_Immutable;
    }
    return Error::None;
}

/// Return `Invalid_Argument` if `a` is non-finite.
pub(crate) fn error_if_non_finite(a: &Int) -> Error {
    if is_non_finite(a) {
        return Error::Invalid_Argument;
    }
    return Error::None;
}

/// Clear NaN and Inf flags.
pub(crate) fn clear_non_finite(a: &mut Int) {
    a.flags.remove(Flags::NAN | Flags::INF);
    return;
}

/// An IEEE-754 binary16 half-precision floating-point value.
#[derive(Clone, Copy, Default)]
pub struct f16 {
    /// Raw IEEE-754 binary16 bits.
    pub bits: u16,
}

impl f16 {
    /// Positive zero.
    pub const ZERO: f16 = f16 { bits: 0x0000 };
    /// One.
    pub const ONE: f16 = f16 { bits: 0x3c00 };
    /// Positive infinity.
    pub const INF: f16 = f16 { bits: 0x7c00 };
    /// Canonical quiet NaN.
    pub const NAN: f16 = f16 { bits: 0x7e00 };

    /// Construct from raw bits.
    pub fn from_bits(bits: u16) -> f16 {
        return f16 { bits };
    }

    /// Return the raw bits.
    pub fn to_bits(self) -> u16 {
        return self.bits;
    }

    /// Convert an `f64` to `f16`, rounding to nearest with ties to even.
    pub fn from_f64(v: f64) -> f16 {
        let bits = v.to_bits();
        let sign = ((bits >> 63) & 1) as u16;
        let exp = ((bits >> 52) & 0x7ff) as i32;
        let mant = bits & ((1u64 << 52) - 1);
        if exp == 0x7ff {
            if mant != 0 {
                return f16 {
                    bits: (sign << 15) | 0x7e00,
                };
            }
            return f16 {
                bits: (sign << 15) | 0x7c00,
            };
        }
        if exp == 0 && mant == 0 {
            return f16 { bits: sign << 15 };
        }
        let mut e: i32;
        let sig: u64;
        if exp == 0 {
            let mut m = mant;
            let mut shift = 0i32;
            while (m & (1u64 << 52)) == 0 {
                m <<= 1;
                shift += 1;
            }
            sig = m;
            e = 1 - 1023 - shift;
        } else {
            sig = mant | (1u64 << 52);
            e = exp - 1023;
        }
        if e > 15 {
            return f16 {
                bits: (sign << 15) | 0x7c00,
            };
        }
        let shift: i32;
        if e >= -14 {
            shift = 42;
        } else {
            shift = 28 - e;
        }
        if shift > 63 {
            return f16 { bits: sign << 15 };
        }
        let mut q = crate::int::round_shift_right(sig, shift as u32);
        if e >= -14 {
            if q >= 2048 {
                q >>= 1;
                e += 1;
                if e > 15 {
                    return f16 {
                        bits: (sign << 15) | 0x7c00,
                    };
                }
            }
            let exp_bits = (e + 15) as u16;
            if exp_bits >= 31 {
                return f16 {
                    bits: (sign << 15) | 0x7c00,
                };
            }
            return f16 {
                bits: (sign << 15) | (exp_bits << 10) | ((q as u16) & 0x3ff),
            };
        }
        if q >= 1024 {
            return f16 {
                bits: (sign << 15) | (1 << 10),
            };
        }
        return f16 {
            bits: (sign << 15) | (q as u16),
        };
    }

    /// Convert an `f32` to `f16`.
    pub fn from_f32(v: f32) -> f16 {
        return f16::from_f64(v as f64);
    }

    /// Convert to `f64`.
    pub fn to_f64(self) -> f64 {
        let sign = ((self.bits >> 15) & 1) as u64;
        let exp = ((self.bits >> 10) & 0x1f) as i32;
        let mant = (self.bits & 0x3ff) as u64;
        if exp == 0x1f {
            if mant != 0 {
                return f64::from_bits((sign << 63) | 0x7ff8_0000_0000_0000 | (mant << 42));
            }
            return f64::from_bits((sign << 63) | 0x7ff0_0000_0000_0000);
        }
        if exp == 0 {
            if mant == 0 {
                return f64::from_bits(sign << 63);
            }
            let v = (mant as f64) * 2.0f64.powi(-24);
            if sign != 0 {
                return -v;
            }
            return v;
        }
        let f64_exp = (exp + 1008) as u64;
        let f64_mant = mant << 42;
        return f64::from_bits((sign << 63) | (f64_exp << 52) | f64_mant);
    }

    /// Convert to `f32`.
    pub fn to_f32(self) -> f32 {
        return self.to_f64() as f32;
    }

    /// Return whether this value is NaN.
    pub fn is_nan(self) -> bool {
        let exp = (self.bits >> 10) & 0x1f;
        let mant = self.bits & 0x3ff;
        return exp == 0x1f && mant != 0;
    }

    /// Return whether this value is infinite.
    pub fn is_inf(self) -> bool {
        let exp = (self.bits >> 10) & 0x1f;
        let mant = self.bits & 0x3ff;
        return exp == 0x1f && mant == 0;
    }
}

impl PartialEq for f16 {
    fn eq(&self, other: &f16) -> bool {
        return self.to_f64() == other.to_f64();
    }
}

impl PartialOrd for f16 {
    fn partial_cmp(&self, other: &f16) -> Option<std::cmp::Ordering> {
        return self.to_f64().partial_cmp(&other.to_f64());
    }
}

impl std::fmt::Debug for f16 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(f, "f16({})", self.to_f64());
    }
}
