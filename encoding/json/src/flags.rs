//! Parser and printer option flags.
//! Flags combine with `|` and are queried with `contains`.

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

/// Parser options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParseFlags(u32);

impl ParseFlags {
        /// No flags at all: plain JSON with lenient element separators.
    pub const EMPTY: ParseFlags = ParseFlags(0);
        /// Allow C-like multi-line, single-line comments?
    pub const COMMENTS: ParseFlags = ParseFlags(0x001);
        /// Allow optional commas at end of array, object list?
    pub const OPTCOMMA: ParseFlags = ParseFlags(0x002);
        /// Use replacement characters for bad runes; broken UTF-8 sequences are also resynchronized. Without this flag a broken sequence fails the parse.
    pub const USEREPCHR: ParseFlags = ParseFlags(0x004);
        /// Use unknown identifiers (not keywords) as string literals. Without this flag they fail the parse.
    pub const IDENTSTR: ParseFlags = ParseFlags(0x008);
        /// Single quoted strings are allowed.
    pub const SQSTRINGS: ParseFlags = ParseFlags(0x010);
        /// Basic restriction on commas: lists require commas between elements. Optional (trailing) commas are still allowed.
    pub const RESTRICTED_COMMAS: ParseFlags = ParseFlags(0x020);
        /// All restrictions on commas: no optional commas at all.
    pub const VERY_RESTRICTED_COMMAS: ParseFlags = ParseFlags(0x040);
        /// `:' token is optional. It is always required without this flag.
    pub const OPTCOLON: ParseFlags = ParseFlags(0x080);
        /// No field unification: repeated keys in one object are kept as separate pairs. Fields are unified by default, so the last value of a repeated key wins.
    pub const OBJNOUNIF: ParseFlags = ParseFlags(0x100);

        /// Combine flags with `|`.
    pub const fn union(self, other: ParseFlags) -> ParseFlags {
        ParseFlags(self.0 | other.0)
    }

        /// Do all bits of `other` present in `self`?
    pub fn contains(self, other: ParseFlags) -> bool {
        self.0 & other.0 == other.0
    }

        /// True if any bit of `other` is set.
    pub fn intersects(self, other: ParseFlags) -> bool {
        self.0 & other.0 != 0
    }

        /// The raw bit pattern.
    pub const fn bits(self) -> u32 {
        self.0
    }

        /// Flags from their raw bit pattern (mirror of [`bits`]).
    pub const fn from_bits(bits: u32) -> ParseFlags {
        ParseFlags(bits)
    }

        /// All bits of `other` cleared.
    pub const fn remove(self, other: ParseFlags) -> ParseFlags {
        ParseFlags(self.0 & !other.0)
    }
}

impl std::ops::BitOr for ParseFlags {
    type Output = ParseFlags;
    fn bitor(self, rhs: ParseFlags) -> ParseFlags {
        self.union(rhs)
    }
}

impl std::ops::BitOrAssign for ParseFlags {
    fn bitor_assign(&mut self, rhs: ParseFlags) {
        self.0 |= rhs.0;
    }
}

/// Printer options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrintFlags(u32);

impl PrintFlags {
        /// No flags at all: plain JSON.
    pub const EMPTY: PrintFlags = PrintFlags(0);
        /// Put `[`, `{` according to Eric Allman's style.
    pub const ALLMAN: PrintFlags = PrintFlags(0x01);
        /// Escape ASCII control characters.
    pub const ESCCTRL: PrintFlags = PrintFlags(0x02);
        /// Escape all non-ascii characters with \\u using UTF-16.
    pub const ESCNASCII: PrintFlags = PrintFlags(0x04);
        /// Escape with upper case hexadecimal digits. Default is lower case.
    pub const ESCUPPER: PrintFlags = PrintFlags(0x08);
        /// Do not print `:' token. When printing without indentation a space (0x20) is printed instead.
    pub const OPTCOLONS: PrintFlags = PrintFlags(0x10);
        /// Print `,' at the end of each array list. It's not printed by default.
    pub const ARROPTCOMMAS: PrintFlags = PrintFlags(0x20);
        /// Print `,' at the end of each key-pair list. It's not printed by default.
    pub const OBJOPTCOMMAS: PrintFlags = PrintFlags(0x40);
        /// Avoid quote marks as much as possible. They are printed anyway by default.
    pub const OPTIMIZE_STRS: PrintFlags = PrintFlags(0x80);
        /// Do not print `,' in all array lists. They are printed by default. When printing without indentation a space (0x20) is printed instead.
    pub const ARRNOCOMMAS: PrintFlags = PrintFlags(0x100);
        /// Do not print `,' in all key-pair lists. They are printed by default. When printing without indentation a space (0x20) is printed instead.
    pub const OBJNOCOMMAS: PrintFlags = PrintFlags(0x200);

        /// Combine flags with `|`.
    pub const fn union(self, other: PrintFlags) -> PrintFlags {
        PrintFlags(self.0 | other.0)
    }

        /// Do all bits of `other` present in `self`?
    pub fn contains(self, other: PrintFlags) -> bool {
        self.0 & other.0 == other.0
    }

        /// True if any bit of `other` is set.
    pub fn intersects(self, other: PrintFlags) -> bool {
        self.0 & other.0 != 0
    }

        /// The raw bit pattern.
    pub const fn bits(self) -> u32 {
        self.0
    }

        /// Flags from their raw bit pattern (mirror of [`bits`]).
    pub const fn from_bits(bits: u32) -> PrintFlags {
        PrintFlags(bits)
    }

        /// All bits of `other` cleared.
    pub const fn remove(self, other: PrintFlags) -> PrintFlags {
        PrintFlags(self.0 & !other.0)
    }
}

impl std::ops::BitOr for PrintFlags {
    type Output = PrintFlags;
    fn bitor(self, rhs: PrintFlags) -> PrintFlags {
        self.union(rhs)
    }
}

impl std::ops::BitOrAssign for PrintFlags {
    fn bitor_assign(&mut self, rhs: PrintFlags) {
        self.0 |= rhs.0;
    }
}
