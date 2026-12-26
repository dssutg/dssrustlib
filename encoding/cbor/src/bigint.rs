//! Minimal arbitrary-precision signed integer used by CBOR tags 2 and 3.

/// Error returned by [`Big_Int`] operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Big_Int_Error {
    /// The input text or operation argument was invalid.
    Invalid_Argument,
}

/// An arbitrary-precision signed integer.
/// The representation is a sign plus little-endian base-2^32 limbs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Big_Int {
    sign: i8,
    limbs: Vec<u32>,
    nan: bool,
    inf: i8,
}

impl Big_Int {
    /// Creates a zero integer.
    pub fn new() -> Self {
        return Big_Int {
            sign: 0,
            limbs: Vec::new(),
            nan: false,
            inf: 0,
        };
    }

    fn clear_special(&mut self) {
        self.nan = false;
        self.inf = 0;
        return;
    }

    fn normalize(&mut self) {
        while self.limbs.len() > 0 {
            let last = self.limbs[self.limbs.len() - 1];
            if last != 0 {
                break;
            }
            self.limbs.pop();
        }
        if self.limbs.len() == 0 {
            self.sign = 0;
        }
        return;
    }

    /// Sets this integer to zero.
    pub fn set_zero(&mut self) {
        self.sign = 0;
        self.limbs.clear();
        self.clear_special();
        return;
    }

    /// Sets this integer to the `NaN` special state.
    pub fn set_nan(&mut self) {
        self.sign = 0;
        self.limbs.clear();
        self.nan = true;
        self.inf = 0;
        return;
    }

    /// Sets this integer to positive infinity.
    pub fn set_inf(&mut self) {
        self.sign = 0;
        self.limbs.clear();
        self.nan = false;
        self.inf = 1;
        return;
    }

    /// Sets this integer to negative infinity.
    pub fn set_minus_inf(&mut self) {
        self.sign = 0;
        self.limbs.clear();
        self.nan = false;
        self.inf = -1;
        return;
    }

    /// Returns true when this integer is the `NaN` special state.
    pub fn is_nan(&self) -> bool {
        return self.nan;
    }

    /// Returns true when this integer is positive or negative infinity.
    pub fn is_inf(&self) -> bool {
        return self.inf != 0 && !self.nan;
    }

    /// Sets this integer from a signed 128-bit value.
    pub fn set_from_integer(&mut self, value: i128) {
        self.clear_special();
        if value == 0 {
            self.sign = 0;
            self.limbs.clear();
            return;
        }
        let magnitude: u128;
        if value < 0 {
            self.sign = -1;
            magnitude = value.unsigned_abs();
        } else {
            self.sign = 1;
            magnitude = value as u128;
        }
        self.limbs.clear();
        if magnitude == 0 {
            self.sign = 0;
            return;
        }
        self.limbs.push((magnitude & 0xffff_ffff) as u32);
        let second = (magnitude >> 32) & 0xffff_ffff;
        if second != 0 || (magnitude >> 64) != 0 {
            self.limbs.push(second as u32);
        }
        let third = (magnitude >> 64) & 0xffff_ffff;
        if third != 0 || (magnitude >> 96) != 0 {
            self.limbs.push(third as u32);
        }
        let fourth = (magnitude >> 96) & 0xffff_ffff;
        if fourth != 0 {
            self.limbs.push(fourth as u32);
        }
        self.normalize();
        return;
    }

    /// Parses a decimal integer (with optional leading `-` or `+`) into this integer. Empty or non-digit input returns [`Big_Int_Error::Invalid_Argument`].
    pub fn atoi(&mut self, text: &str) -> Result<(), Big_Int_Error> {
        let bytes = text.as_bytes();
        if bytes.len() == 0 {
            return Err(Big_Int_Error::Invalid_Argument);
        }
        let mut idx: usize = 0;
        let mut negative = false;
        if bytes[0] == b'-' {
            negative = true;
            idx = 1;
        } else if bytes[0] == b'+' {
            idx = 1;
        }
        if idx >= bytes.len() {
            return Err(Big_Int_Error::Invalid_Argument);
        }
        self.clear_special();
        self.sign = 0;
        self.limbs.clear();
        while idx < bytes.len() {
            let ch = bytes[idx];
            if ch < b'0' || ch > b'9' {
                return Err(Big_Int_Error::Invalid_Argument);
            }
            let digit = (ch - b'0') as u32;
            self.mul_add_small(10, digit);
            idx += 1;
        }
        self.normalize();
        if self.sign != 0 {
            self.sign = if negative { -1 } else { 1 };
        }
        return Ok(());
    }

    /// Returns the decimal representation of this integer.
    pub fn itoa(&self) -> String {
        if self.nan {
            return "NaN".to_string();
        }
        if self.inf > 0 {
            return "+Inf".to_string();
        }
        if self.inf < 0 {
            return "-Inf".to_string();
        }
        if self.sign == 0 || self.limbs.len() == 0 {
            return "0".to_string();
        }
        let mut copy = self.clone();
        let mut digits: Vec<u8> = Vec::new();
        while copy.sign != 0 && copy.limbs.len() > 0 {
            let rem = copy.div_rem_small(10);
            digits.push(b'0' + rem as u8);
        }
        if self.sign < 0 {
            digits.push(b'-');
        }
        let mut out: Vec<u8> = Vec::with_capacity(digits.len());
        let mut idx = digits.len();
        while idx > 0 {
            idx -= 1;
            out.push(digits[idx]);
        }
        match String::from_utf8(out) {
            Ok(text) => return text,
            Err(_) => return String::new(),
        }
    }

    /// Returns true when this integer is strictly negative.
    pub fn is_negative(&self) -> bool {
        return self.sign < 0;
    }

    /// Returns true when this integer equals `other`.
    pub fn equals(&self, other: &Big_Int) -> bool {
        if self.nan || other.nan {
            return false;
        }
        if self.inf != other.inf {
            return false;
        }
        if self.sign != other.sign {
            return false;
        }
        if self.limbs.len() != other.limbs.len() {
            return false;
        }
        let mut i: usize = 0;
        while i < self.limbs.len() {
            if self.limbs[i] != other.limbs[i] {
                return false;
            }
            i += 1;
        }
        return true;
    }

    pub(crate) fn is_special(&self) -> bool {
        return self.nan || self.inf != 0;
    }

    fn mul_add_small(&mut self, mul: u32, add: u32) {
        let mut carry: u64 = add as u64;
        let mut i: usize = 0;
        while i < self.limbs.len() {
            let cur = self.limbs[i] as u64 * mul as u64 + carry;
            self.limbs[i] = (cur & 0xffff_ffff) as u32;
            carry = cur >> 32;
            i += 1;
        }
        while carry != 0 {
            self.limbs.push((carry & 0xffff_ffff) as u32);
            carry >>= 32;
        }
        if self.sign == 0 && self.limbs.len() > 0 {
            self.sign = 1;
        }
        return;
    }

    fn div_rem_small(&mut self, divisor: u32) -> u32 {
        let mut rem: u64 = 0;
        let mut i = self.limbs.len();
        while i > 0 {
            i -= 1;
            let cur = (rem << 32) | self.limbs[i] as u64;
            self.limbs[i] = (cur / divisor as u64) as u32;
            rem = cur % divisor as u64;
        }
        self.normalize();
        return rem as u32;
    }

    pub(crate) fn add_one(&mut self) {
        if self.nan || self.inf != 0 {
            return;
        }
        if self.sign < 0 {
            // Adding one to a negative value moves it toward zero.
            self.sub_magnitude_one();
            return;
        }
        self.sign = 1;
        let mut carry: u64 = 1;
        let mut i: usize = 0;
        while i < self.limbs.len() && carry != 0 {
            let cur = self.limbs[i] as u64 + carry;
            self.limbs[i] = (cur & 0xffff_ffff) as u32;
            carry = cur >> 32;
            i += 1;
        }
        while carry != 0 {
            self.limbs.push((carry & 0xffff_ffff) as u32);
            carry >>= 32;
        }
        self.normalize();
        return;
    }

    fn sub_magnitude_one(&mut self) {
        if self.limbs.len() == 0 {
            return;
        }
        let mut borrow: u64 = 1;
        let mut i: usize = 0;
        while i < self.limbs.len() && borrow != 0 {
            let cur = self.limbs[i] as i64 - borrow as i64;
            if cur < 0 {
                self.limbs[i] = (cur + 0x1_0000_0000) as u32;
                borrow = 1;
            } else {
                self.limbs[i] = cur as u32;
                borrow = 0;
            }
            i += 1;
        }
        self.normalize();
        return;
    }

    pub(crate) fn magnitude_fits_u64(&self) -> bool {
        return self.limbs.len() <= 2;
    }

    pub(crate) fn magnitude_to_u64(&self) -> u64 {
        let mut out: u64 = 0;
        let mut i = self.limbs.len();
        while i > 0 {
            i -= 1;
            out = (out << 32) | self.limbs[i] as u64;
        }
        return out;
    }

    pub(crate) fn magnitude_from_u64(value: u64) -> Big_Int {
        let mut out = Big_Int::new();
        if value != 0 {
            out.sign = 1;
            out.limbs.push((value & 0xffff_ffff) as u32);
            let high = value >> 32;
            if high != 0 {
                out.limbs.push(high as u32);
            }
        }
        return out;
    }

    pub(crate) fn set_from_u64(&mut self, value: u64) {
        let magnitude = Big_Int::magnitude_from_u64(value);
        *self = magnitude;
        return;
    }

    /// Parses big-endian magnitude bytes into a new non-negative integer.
    pub(crate) fn from_be_bytes(bytes: &[u8]) -> Big_Int {
        let mut out = Big_Int::new();
        let mut i: usize = 0;
        while i < bytes.len() {
            out.mul_add_small(256, bytes[i] as u32);
            i += 1;
        }
        out.normalize();
        if out.limbs.len() > 0 {
            out.sign = 1;
        }
        return out;
    }

    /// Returns the minimal big-endian magnitude bytes (empty for zero).
    pub(crate) fn to_be_bytes(&self) -> Vec<u8> {
        if self.sign == 0 || self.limbs.len() == 0 {
            return Vec::new();
        }
        let mut raw: Vec<u8> = Vec::with_capacity(self.limbs.len() * 4);
        let mut i = self.limbs.len();
        while i > 0 {
            i -= 1;
            let limb = self.limbs[i];
            raw.push((limb >> 24) as u8);
            raw.push((limb >> 16) as u8);
            raw.push((limb >> 8) as u8);
            raw.push(limb as u8);
        }
        let mut start: usize = 0;
        while start < raw.len() && raw[start] == 0 {
            start += 1;
        }
        let mut out: Vec<u8> = Vec::with_capacity(raw.len() - start);
        let mut j = start;
        while j < raw.len() {
            out.push(raw[j]);
            j += 1;
        }
        return out;
    }

    pub(crate) fn sign_for_cbor(&self) -> i8 {
        return self.sign;
    }

    pub(crate) fn abs_minus_one(&self) -> Big_Int {
        let mut out = self.clone();
        if out.sign != 0 {
            out.sign = 1;
        }
        out.sub_magnitude_one();
        return out;
    }

    pub(crate) fn set_sign_negative(&mut self) {
        if self.sign != 0 {
            self.sign = -1;
        }
        return;
    }
}

impl std::fmt::Display for Big_Int {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f.write_str(&self.itoa());
    }
}
