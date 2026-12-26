//! Shared types and constants for the regular expression engine.

/// Maximum number of capture groups, including group zero (the whole match).
pub const MAX_CAPTURE_GROUPS: usize = 10;

/// Maximum program size in bytes.
pub const MAX_PROGRAM_SIZE: usize = i16::MAX as usize;

/// Maximum number of rune classes kept in a compiled program.
pub const MAX_CLASSES: usize = u8::MAX as usize;

///
pub const DEBUG_REGEX: bool = false;

/// A single regular expression flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Flag {
    /// Multiline: treat `^` and `$` as if they also match newlines.
    Multiline = 0,
    /// Case Insensitive: treat `a-z` as if it was also `A-Z`.
    Case_Insensitive = 1,
    /// Ignore Whitespace: bypass unescaped whitespace outside of classes.
    Ignore_Whitespace = 2,
    /// Unicode: let the compiler and virtual machine know to expect Unicode strings.
    Unicode = 3,
    /// No Capture: avoid saving capture group data entirely.
    No_Capture = 4,
    /// No Optimization: do not pass the pattern through the optimizer; for debugging.
    No_Optimization = 5,
}

/// A bitset of [`Flag`] values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags(pub u8);

impl Flags {
    /// The empty flag set.
    pub const NONE: Flags = Flags(0);
    /// The [`Flag::Multiline`] flag alone.
    pub const Multiline: Flags = Flags(1 << 0);
    /// The [`Flag::Case_Insensitive`] flag alone.
    pub const Case_Insensitive: Flags = Flags(1 << 1);
    /// The [`Flag::Ignore_Whitespace`] flag alone.
    pub const Ignore_Whitespace: Flags = Flags(1 << 2);
    /// The [`Flag::Unicode`] flag alone.
    pub const Unicode: Flags = Flags(1 << 3);
    /// The [`Flag::No_Capture`] flag alone.
    pub const No_Capture: Flags = Flags(1 << 4);
    /// The [`Flag::No_Optimization`] flag alone.
    pub const No_Optimization: Flags = Flags(1 << 5);

    /// Builds a flag set containing only `flag`.
    pub const fn from_flag(flag: Flag) -> Flags {
        return Flags(1 << (flag as u8));
    }

    /// Returns true when `flag` is present in the set.
    pub const fn has(self, flag: Flag) -> bool {
        let mask = 1 << (flag as u8);
        return (self.0 & mask) != 0;
    }

    /// Returns true when every flag in `other` is present in the set.
    pub const fn contains(self, other: Flags) -> bool {
        return (self.0 & other.0) == other.0;
    }

    /// Returns the union of two flag sets.
    pub const fn union(self, other: Flags) -> Flags {
        return Flags(self.0 | other.0);
    }

    /// Adds `flag` to the set in place.
    pub fn insert(&mut self, flag: Flag) {
        self.0 |= 1 << (flag as u8);
        return;
    }
}

impl std::ops::BitOr for Flags {
    type Output = Flags;

    fn bitor(self, rhs: Flags) -> Flags {
        return Flags(self.0 | rhs.0);
    }
}

impl std::ops::BitOrAssign for Flags {
    fn bitor_assign(&mut self, rhs: Flags) {
        self.0 |= rhs.0;
        return;
    }
}

/// The letter for each flag, in [`Flag`] discriminant order.
pub const Flag_To_Letter: [u8; 6] = *b"mixun-";

/// Maps a flag to the letter accepted by `create_by_user`.
pub const fn flag_to_letter(flag: Flag) -> u8 {
    match flag {
        Flag::Multiline => return b'm',
        Flag::Case_Insensitive => return b'i',
        Flag::Ignore_Whitespace => return b'x',
        Flag::Unicode => return b'u',
        Flag::No_Capture => return b'n',
        Flag::No_Optimization => return b'-',
    }
}

/// Appends `n` as lowercase hexadecimal with a `0x` prefix and at least `zeroes` digits.
pub fn write_padded_hex(out: &mut Vec<u8>, n: u64, zeroes: usize) {
    let mut digits: [u8; 16] = [0; 16];
    let mut count: usize = 0;
    let mut value = n;

    if value == 0 {
        digits[0] = b'0';
        count = 1;
    } else {
        while value != 0 {
            let digit = (value & 0xF) as u8;
            let ch = if digit < 10 {
                b'0' + digit
            } else {
                b'a' + (digit - 10)
            };
            digits[count] = ch;
            count += 1;
            value >>= 4;
        }
    }

    out.push(b'0');
    out.push(b'x');
    let mut padding = 0usize;
    if zeroes > count {
        padding = zeroes - count;
    }
    let mut i = 0usize;
    while i < padding {
        out.push(b'0');
        i += 1;
    }
    i = count;
    while i > 0 {
        i -= 1;
        out.push(digits[i]);
    }
    return;
}
