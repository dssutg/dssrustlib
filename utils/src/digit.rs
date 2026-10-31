// Decimal/hex digit predicates.
//
// Port adaptation: the original's generic character parameter becomes a
// generic over the `Digit_Char` trait (comparisons against the '0'..'9' /
// 'a..'f' bounds), implemented for the integer/byte types and char.

// is_hex_digit reports whether c is a hexadecimal digit: 0-9, a-f, A-F.
pub fn is_hex_digit<T: Digit_Char>(c: T) -> bool {
    is_decimal_digit(c) || is_hex_letter(c)
}

// is_upper_hex_digit reports whether c is an uppercase hexadecimal digit: 0-9, A-F.
pub fn is_upper_hex_digit<T: Digit_Char>(c: T) -> bool {
    is_decimal_digit(c) || is_upper_hex_letter(c)
}

// is_lower_hex_digit reports whether c is a lowercase hexadecimal digit: 0-9, a-f.
pub fn is_lower_hex_digit<T: Digit_Char>(c: T) -> bool {
    is_decimal_digit(c) || is_lower_hex_letter(c)
}

// is_hex_letter reports whether c is a hexadecimal letter: a-f, A-F.
pub fn is_hex_letter<T: Digit_Char>(c: T) -> bool {
    is_upper_hex_letter(c) || is_lower_hex_letter(c)
}

// is_upper_hex_letter reports whether c is an uppercase hexadecimal letter: A-F.
pub fn is_upper_hex_letter<T: Digit_Char>(c: T) -> bool {
    c >= T::UPPER_A && c <= T::UPPER_F
}

// is_lower_hex_letter reports whether c is a lowercase hexadecimal letter: a-f.
pub fn is_lower_hex_letter<T: Digit_Char>(c: T) -> bool {
    c >= T::LOWER_A && c <= T::LOWER_F
}

// is_decimal_digit reports whether c is a decimal digit: 0-9.
pub fn is_decimal_digit<T: Digit_Char>(c: T) -> bool {
    c >= T::ZERO && c <= T::NINE
}

// Digit_Char provides the character-range bounds used by the digit predicates.
// The original compares the generic character against the untyped bounds
// '0'..'9', 'A'..'F', 'a'..'f'; these constants hold the same bounds per type.
pub trait Digit_Char: Copy + PartialOrd {
    const ZERO: Self;
    const NINE: Self;
    const UPPER_A: Self;
    const UPPER_F: Self;
    const LOWER_A: Self;
    const LOWER_F: Self;
}

macro_rules! impl_digit_char {
    ($($t:ty),*) => {
        $(
            impl Digit_Char for $t {
                const ZERO: Self = b'0' as Self;
                const NINE: Self = b'9' as Self;
                const UPPER_A: Self = b'A' as Self;
                const UPPER_F: Self = b'F' as Self;
                const LOWER_A: Self = b'a' as Self;
                const LOWER_F: Self = b'f' as Self;
            }
        )*
    };
}

impl_digit_char!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, char);
