//! Its header carries the following notice:
//! Copyright David Carlisle 1999-2025. Use and distribution of this code are permitted under the terms of the W3C Software Notice and License, <http://www.w3.org/Consortium/Legal/2002/copyright-software-20021231.html>. See the included `LICENSE_table.md` for the full notice.

/// The shortest name in the XML entity table.
pub const XML_NAME_TO_RUNE_MIN_LENGTH: usize = 2;
/// The longest name in the XML entity table.
pub const XML_NAME_TO_RUNE_MAX_LENGTH: usize = 31;

/// The longest legacy HTML entity name accepted without a trailing semicolon.
pub(crate) const HTML5_LEGACY_NAME_MAX_LENGTH: usize = 6;

/// One named entity mapping from the generated table.
struct Named_Entity {
    /// The entity name without the leading `&` or trailing `;`.
    name: &'static [u8],
    /// The decoded runes, with unused slots zeroed.
    runes: [i32; 2],
    /// The number of decoded runes (`1` or `2`).
    count: usize,
}

/// All XML/HTML named entities from `unicode.xml`, sorted by name.
static NAMED_XML_ENTITIES: [Named_Entity; 2408] = [
    Named_Entity {
        name: b"AElig",
        runes: [0x00C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"AMP",
        runes: [0x0026, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Aacgr",
        runes: [0x0386, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Aacute",
        runes: [0x00C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Abreve",
        runes: [0x0102, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Acirc",
        runes: [0x00C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Acy",
        runes: [0x0410, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Afr",
        runes: [0x1D504, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Agr",
        runes: [0x0391, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Agrave",
        runes: [0x00C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Alpha",
        runes: [0x0391, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Amacr",
        runes: [0x0100, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"And",
        runes: [0x2A53, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Aogon",
        runes: [0x0104, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Aopf",
        runes: [0x1D538, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ApplyFunction",
        runes: [0x2061, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Aring",
        runes: [0x00C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ascr",
        runes: [0x1D49C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Assign",
        runes: [0x2254, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ast",
        runes: [0x2051, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Atilde",
        runes: [0x00C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Auml",
        runes: [0x00C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Backslash",
        runes: [0x2216, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Barint",
        runes: [0x2A0E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Barv",
        runes: [0x2AE7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Barwed",
        runes: [0x2306, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Barwedl",
        runes: [0x2A5E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Bcy",
        runes: [0x0411, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Because",
        runes: [0x2235, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Bernoullis",
        runes: [0x212C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Beta",
        runes: [0x0392, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Bfr",
        runes: [0x1D505, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Bgr",
        runes: [0x0392, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Bopf",
        runes: [0x1D539, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Breve",
        runes: [0x02D8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Bscr",
        runes: [0x212C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Bumpeq",
        runes: [0x224E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Bvert",
        runes: [0x2506, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CHcy",
        runes: [0x0427, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"COPY",
        runes: [0x00A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cacute",
        runes: [0x0106, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cap",
        runes: [0x22D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CapitalDifferentialD",
        runes: [0x2145, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cayleys",
        runes: [0x212D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ccaron",
        runes: [0x010C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ccedil",
        runes: [0x00C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ccirc",
        runes: [0x0108, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cconint",
        runes: [0x2230, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cdot",
        runes: [0x010A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cedilla",
        runes: [0x00B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CenterDot",
        runes: [0x00B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cfr",
        runes: [0x212D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Chi",
        runes: [0x03A7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CircleDot",
        runes: [0x2299, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CircleMinus",
        runes: [0x2296, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CirclePlus",
        runes: [0x2295, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CircleTimes",
        runes: [0x2297, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ClockwiseContourIntegral",
        runes: [0x2232, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CloseCurlyDoubleQuote",
        runes: [0x201D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CloseCurlyQuote",
        runes: [0x2019, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Colon",
        runes: [0x2237, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Colone",
        runes: [0x2A74, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Congruent",
        runes: [0x2261, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Conint",
        runes: [0x222F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ContourIntegral",
        runes: [0x222E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Copf",
        runes: [0x2102, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Coproduct",
        runes: [0x2210, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CounterClockwiseContourIntegral",
        runes: [0x2233, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cross",
        runes: [0x2A2F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cscr",
        runes: [0x1D49E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Cup",
        runes: [0x22D3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"CupCap",
        runes: [0x224D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DD",
        runes: [0x2145, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DDotrahd",
        runes: [0x2911, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DJcy",
        runes: [0x0402, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DScy",
        runes: [0x0405, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DZcy",
        runes: [0x040F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dagger",
        runes: [0x2021, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Darr",
        runes: [0x21A1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dashv",
        runes: [0x2AE4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dcaron",
        runes: [0x010E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dcy",
        runes: [0x0414, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Del",
        runes: [0x2207, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Delta",
        runes: [0x0394, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dfr",
        runes: [0x1D507, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dgr",
        runes: [0x0394, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DiacriticalAcute",
        runes: [0x00B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DiacriticalDot",
        runes: [0x02D9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DiacriticalDoubleAcute",
        runes: [0x02DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DiacriticalGrave",
        runes: [0x0060, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DiacriticalTilde",
        runes: [0x02DC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Diamond",
        runes: [0x22C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DifferentialD",
        runes: [0x2146, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dopf",
        runes: [0x1D53B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dot",
        runes: [0x00A8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DotDot",
        runes: [0x20DC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DotEqual",
        runes: [0x2250, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleContourIntegral",
        runes: [0x222F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleDot",
        runes: [0x00A8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleDownArrow",
        runes: [0x21D3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleLeftArrow",
        runes: [0x21D0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleLeftRightArrow",
        runes: [0x21D4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleLeftTee",
        runes: [0x2AE4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleLongLeftArrow",
        runes: [0x27F8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleLongLeftRightArrow",
        runes: [0x27FA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleLongRightArrow",
        runes: [0x27F9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleRightArrow",
        runes: [0x21D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleRightTee",
        runes: [0x22A8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleUpArrow",
        runes: [0x21D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleUpDownArrow",
        runes: [0x21D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DoubleVerticalBar",
        runes: [0x2225, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownArrow",
        runes: [0x2193, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownArrowBar",
        runes: [0x2913, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownArrowUpArrow",
        runes: [0x21F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownBreve",
        runes: [0x0311, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownLeftRightVector",
        runes: [0x2950, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownLeftTeeVector",
        runes: [0x295E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownLeftVector",
        runes: [0x21BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownLeftVectorBar",
        runes: [0x2956, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownRightTeeVector",
        runes: [0x295F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownRightVector",
        runes: [0x21C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownRightVectorBar",
        runes: [0x2957, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownTee",
        runes: [0x22A4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"DownTeeArrow",
        runes: [0x21A7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Downarrow",
        runes: [0x21D3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dscr",
        runes: [0x1D49F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Dstrok",
        runes: [0x0110, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"EEacgr",
        runes: [0x0389, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"EEgr",
        runes: [0x0397, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ENG",
        runes: [0x014A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ETH",
        runes: [0x00D0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Eacgr",
        runes: [0x0388, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Eacute",
        runes: [0x00C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ecaron",
        runes: [0x011A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ecirc",
        runes: [0x00CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ecy",
        runes: [0x042D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Edot",
        runes: [0x0116, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Efr",
        runes: [0x1D508, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Egr",
        runes: [0x0395, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Egrave",
        runes: [0x00C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Element",
        runes: [0x2208, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Emacr",
        runes: [0x0112, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"EmptySmallSquare",
        runes: [0x25FB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"EmptyVerySmallSquare",
        runes: [0x25AB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Eogon",
        runes: [0x0118, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Eopf",
        runes: [0x1D53C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Epsilon",
        runes: [0x0395, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Equal",
        runes: [0x2A75, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"EqualTilde",
        runes: [0x2242, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Equilibrium",
        runes: [0x21CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Escr",
        runes: [0x2130, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Esim",
        runes: [0x2A73, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Eta",
        runes: [0x0397, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Euml",
        runes: [0x00CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Exists",
        runes: [0x2203, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ExponentialE",
        runes: [0x2147, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Fcy",
        runes: [0x0424, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ffr",
        runes: [0x1D509, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"FilledSmallSquare",
        runes: [0x25FC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"FilledVerySmallSquare",
        runes: [0x25AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Fopf",
        runes: [0x1D53D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ForAll",
        runes: [0x2200, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Fouriertrf",
        runes: [0x2131, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Fscr",
        runes: [0x2131, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"GJcy",
        runes: [0x0403, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"GT",
        runes: [0x003E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Game",
        runes: [0x2141, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gamma",
        runes: [0x0393, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gammad",
        runes: [0x03DC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gbreve",
        runes: [0x011E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gcedil",
        runes: [0x0122, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gcirc",
        runes: [0x011C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gcy",
        runes: [0x0413, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gdot",
        runes: [0x0120, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gfr",
        runes: [0x1D50A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gg",
        runes: [0x22D9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ggr",
        runes: [0x0393, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gopf",
        runes: [0x1D53E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"GreaterEqual",
        runes: [0x2265, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"GreaterEqualLess",
        runes: [0x22DB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"GreaterFullEqual",
        runes: [0x2267, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"GreaterGreater",
        runes: [0x2AA2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"GreaterLess",
        runes: [0x2277, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"GreaterSlantEqual",
        runes: [0x2A7E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"GreaterTilde",
        runes: [0x2273, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gscr",
        runes: [0x1D4A2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Gt",
        runes: [0x226B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"HARDcy",
        runes: [0x042A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Hacek",
        runes: [0x02C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Hat",
        runes: [0x005E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Hcirc",
        runes: [0x0124, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Hfr",
        runes: [0x210C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"HilbertSpace",
        runes: [0x210B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Hopf",
        runes: [0x210D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"HorizontalLine",
        runes: [0x2500, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Hscr",
        runes: [0x210B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Hstrok",
        runes: [0x0126, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"HumpDownHump",
        runes: [0x224E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"HumpEqual",
        runes: [0x224F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"IEcy",
        runes: [0x0415, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"IJlig",
        runes: [0x0132, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"IOcy",
        runes: [0x0401, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Iacgr",
        runes: [0x038A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Iacute",
        runes: [0x00CD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Icirc",
        runes: [0x00CE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Icy",
        runes: [0x0418, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Idigr",
        runes: [0x03AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Idot",
        runes: [0x0130, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ifr",
        runes: [0x2111, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Igr",
        runes: [0x0399, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Igrave",
        runes: [0x00CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Im",
        runes: [0x2111, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Imacr",
        runes: [0x012A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ImaginaryI",
        runes: [0x2148, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Implies",
        runes: [0x21D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Int",
        runes: [0x222C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Integral",
        runes: [0x222B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Intersection",
        runes: [0x22C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"InvisibleComma",
        runes: [0x2063, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"InvisibleTimes",
        runes: [0x2062, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Iogon",
        runes: [0x012E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Iopf",
        runes: [0x1D540, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Iota",
        runes: [0x0399, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Iscr",
        runes: [0x2110, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Itilde",
        runes: [0x0128, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Iukcy",
        runes: [0x0406, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Iuml",
        runes: [0x00CF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Jcirc",
        runes: [0x0134, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Jcy",
        runes: [0x0419, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Jfr",
        runes: [0x1D50D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Jopf",
        runes: [0x1D541, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Jscr",
        runes: [0x1D4A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Jsercy",
        runes: [0x0408, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Jukcy",
        runes: [0x0404, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"KHcy",
        runes: [0x0425, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"KHgr",
        runes: [0x03A7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"KJcy",
        runes: [0x040C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Kappa",
        runes: [0x039A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Kcedil",
        runes: [0x0136, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Kcy",
        runes: [0x041A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Kfr",
        runes: [0x1D50E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Kgr",
        runes: [0x039A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Kopf",
        runes: [0x1D542, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Kscr",
        runes: [0x1D4A6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LJcy",
        runes: [0x0409, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LT",
        runes: [0x003C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lacute",
        runes: [0x0139, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lambda",
        runes: [0x039B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lang",
        runes: [0x27EA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Laplacetrf",
        runes: [0x2112, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Larr",
        runes: [0x219E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lcaron",
        runes: [0x013D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lcedil",
        runes: [0x013B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lcy",
        runes: [0x041B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftAngleBracket",
        runes: [0x27E8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftArrow",
        runes: [0x2190, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftArrowBar",
        runes: [0x21E4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftArrowRightArrow",
        runes: [0x21C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftCeiling",
        runes: [0x2308, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftDoubleBracket",
        runes: [0x27E6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftDownTeeVector",
        runes: [0x2961, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftDownVector",
        runes: [0x21C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftDownVectorBar",
        runes: [0x2959, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftFloor",
        runes: [0x230A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftRightArrow",
        runes: [0x2194, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftRightVector",
        runes: [0x294E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftTee",
        runes: [0x22A3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftTeeArrow",
        runes: [0x21A4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftTeeVector",
        runes: [0x295A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftTriangle",
        runes: [0x22B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftTriangleBar",
        runes: [0x29CF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftTriangleEqual",
        runes: [0x22B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftUpDownVector",
        runes: [0x2951, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftUpTeeVector",
        runes: [0x2960, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftUpVector",
        runes: [0x21BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftUpVectorBar",
        runes: [0x2958, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftVector",
        runes: [0x21BC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LeftVectorBar",
        runes: [0x2952, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Leftarrow",
        runes: [0x21D0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Leftrightarrow",
        runes: [0x21D4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LessEqualGreater",
        runes: [0x22DA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LessFullEqual",
        runes: [0x2266, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LessGreater",
        runes: [0x2276, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LessLess",
        runes: [0x2AA1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LessSlantEqual",
        runes: [0x2A7D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LessTilde",
        runes: [0x2272, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lfr",
        runes: [0x1D50F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lgr",
        runes: [0x039B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ll",
        runes: [0x22D8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lleftarrow",
        runes: [0x21DA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lmidot",
        runes: [0x013F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LongLeftArrow",
        runes: [0x27F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LongLeftRightArrow",
        runes: [0x27F7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LongRightArrow",
        runes: [0x27F6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Longleftarrow",
        runes: [0x27F8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Longleftrightarrow",
        runes: [0x27FA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Longrightarrow",
        runes: [0x27F9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lopf",
        runes: [0x1D543, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LowerLeftArrow",
        runes: [0x2199, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"LowerRightArrow",
        runes: [0x2198, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lscr",
        runes: [0x2112, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lsh",
        runes: [0x21B0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lstrok",
        runes: [0x0141, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Lt",
        runes: [0x226A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ltbar",
        runes: [0x2AA3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Map",
        runes: [0x2905, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Mapfrom",
        runes: [0x2906, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Mapto",
        runes: [0x2907, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Mcy",
        runes: [0x041C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"MediumSpace",
        runes: [0x205F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Mellintrf",
        runes: [0x2133, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Mfr",
        runes: [0x1D510, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Mgr",
        runes: [0x039C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"MinusPlus",
        runes: [0x2213, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Mopf",
        runes: [0x1D544, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Mscr",
        runes: [0x2133, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Mu",
        runes: [0x039C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NJcy",
        runes: [0x040A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Nacute",
        runes: [0x0143, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ncaron",
        runes: [0x0147, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ncedil",
        runes: [0x0145, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ncy",
        runes: [0x041D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NegativeMediumSpace",
        runes: [0x200B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NegativeThickSpace",
        runes: [0x200B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NegativeThinSpace",
        runes: [0x200B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NegativeVeryThinSpace",
        runes: [0x200B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NestedGreaterGreater",
        runes: [0x226B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NestedLessLess",
        runes: [0x226A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NewLine",
        runes: [0x000A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Nfr",
        runes: [0x1D511, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ngr",
        runes: [0x039D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NoBreak",
        runes: [0x2060, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NonBreakingSpace",
        runes: [0x00A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Nopf",
        runes: [0x2115, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Not",
        runes: [0x2AEC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotCongruent",
        runes: [0x2262, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotCupCap",
        runes: [0x226D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotDoubleVerticalBar",
        runes: [0x2226, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotElement",
        runes: [0x2209, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotEqual",
        runes: [0x2260, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotEqualTilde",
        runes: [0x2242, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotExists",
        runes: [0x2204, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotGreater",
        runes: [0x226F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotGreaterEqual",
        runes: [0x2271, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotGreaterFullEqual",
        runes: [0x2267, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotGreaterGreater",
        runes: [0x226B, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotGreaterLess",
        runes: [0x2279, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotGreaterSlantEqual",
        runes: [0x2A7E, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotGreaterTilde",
        runes: [0x2275, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotHumpDownHump",
        runes: [0x224E, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotHumpEqual",
        runes: [0x224F, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotLeftTriangle",
        runes: [0x22EA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotLeftTriangleBar",
        runes: [0x29CF, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotLeftTriangleEqual",
        runes: [0x22EC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotLess",
        runes: [0x226E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotLessEqual",
        runes: [0x2270, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotLessGreater",
        runes: [0x2278, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotLessLess",
        runes: [0x226A, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotLessSlantEqual",
        runes: [0x2A7D, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotLessTilde",
        runes: [0x2274, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotNestedGreaterGreater",
        runes: [0x2AA2, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotNestedLessLess",
        runes: [0x2AA1, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotPrecedes",
        runes: [0x2280, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotPrecedesEqual",
        runes: [0x2AAF, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotPrecedesSlantEqual",
        runes: [0x22E0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotReverseElement",
        runes: [0x220C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotRightTriangle",
        runes: [0x22EB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotRightTriangleBar",
        runes: [0x29D0, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotRightTriangleEqual",
        runes: [0x22ED, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotSquareSubset",
        runes: [0x228F, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotSquareSubsetEqual",
        runes: [0x22E2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotSquareSuperset",
        runes: [0x2290, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotSquareSupersetEqual",
        runes: [0x22E3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotSubset",
        runes: [0x2282, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"NotSubsetEqual",
        runes: [0x2288, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotSucceeds",
        runes: [0x2281, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotSucceedsEqual",
        runes: [0x2AB0, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotSucceedsSlantEqual",
        runes: [0x22E1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotSucceedsTilde",
        runes: [0x227F, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"NotSuperset",
        runes: [0x2283, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"NotSupersetEqual",
        runes: [0x2289, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotTilde",
        runes: [0x2241, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotTildeEqual",
        runes: [0x2244, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotTildeFullEqual",
        runes: [0x2247, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotTildeTilde",
        runes: [0x2249, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"NotVerticalBar",
        runes: [0x2224, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Nscr",
        runes: [0x1D4A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ntilde",
        runes: [0x00D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Nu",
        runes: [0x039D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"OElig",
        runes: [0x0152, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"OHacgr",
        runes: [0x038F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"OHgr",
        runes: [0x03A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Oacgr",
        runes: [0x038C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Oacute",
        runes: [0x00D3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ocirc",
        runes: [0x00D4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ocy",
        runes: [0x041E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Odblac",
        runes: [0x0150, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ofr",
        runes: [0x1D512, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ogr",
        runes: [0x039F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ograve",
        runes: [0x00D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Omacr",
        runes: [0x014C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Omega",
        runes: [0x03A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Omicron",
        runes: [0x039F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Oopf",
        runes: [0x1D546, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"OpenCurlyDoubleQuote",
        runes: [0x201C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"OpenCurlyQuote",
        runes: [0x2018, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Or",
        runes: [0x2A54, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Oscr",
        runes: [0x1D4AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Oslash",
        runes: [0x00D8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Otilde",
        runes: [0x00D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Otimes",
        runes: [0x2A37, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ouml",
        runes: [0x00D6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"OverBar",
        runes: [0x203E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"OverBrace",
        runes: [0x23DE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"OverBracket",
        runes: [0x23B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"OverParenthesis",
        runes: [0x23DC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"PHgr",
        runes: [0x03A6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"PSgr",
        runes: [0x03A8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"PartialD",
        runes: [0x2202, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Pcy",
        runes: [0x041F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Pfr",
        runes: [0x1D513, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Pgr",
        runes: [0x03A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Phi",
        runes: [0x03A6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Pi",
        runes: [0x03A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"PlusMinus",
        runes: [0x00B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Poincareplane",
        runes: [0x210C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Popf",
        runes: [0x2119, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Pr",
        runes: [0x2ABB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Precedes",
        runes: [0x227A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"PrecedesEqual",
        runes: [0x2AAF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"PrecedesSlantEqual",
        runes: [0x227C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"PrecedesTilde",
        runes: [0x227E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Prime",
        runes: [0x2033, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Product",
        runes: [0x220F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Proportion",
        runes: [0x2237, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Proportional",
        runes: [0x221D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Pscr",
        runes: [0x1D4AB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Psi",
        runes: [0x03A8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"QUOT",
        runes: [0x0022, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Qfr",
        runes: [0x1D514, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Qopf",
        runes: [0x211A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Qscr",
        runes: [0x1D4AC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RBarr",
        runes: [0x2910, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"REG",
        runes: [0x00AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Racute",
        runes: [0x0154, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rang",
        runes: [0x27EB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rarr",
        runes: [0x21A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rarrtl",
        runes: [0x2916, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rcaron",
        runes: [0x0158, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rcedil",
        runes: [0x0156, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rcy",
        runes: [0x0420, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Re",
        runes: [0x211C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ReverseElement",
        runes: [0x220B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ReverseEquilibrium",
        runes: [0x21CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ReverseUpEquilibrium",
        runes: [0x296F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rfr",
        runes: [0x211C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rgr",
        runes: [0x03A1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rho",
        runes: [0x03A1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightAngleBracket",
        runes: [0x27E9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightArrow",
        runes: [0x2192, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightArrowBar",
        runes: [0x21E5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightArrowLeftArrow",
        runes: [0x21C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightCeiling",
        runes: [0x2309, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightDoubleBracket",
        runes: [0x27E7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightDownTeeVector",
        runes: [0x295D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightDownVector",
        runes: [0x21C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightDownVectorBar",
        runes: [0x2955, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightFloor",
        runes: [0x230B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightTee",
        runes: [0x22A2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightTeeArrow",
        runes: [0x21A6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightTeeVector",
        runes: [0x295B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightTriangle",
        runes: [0x22B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightTriangleBar",
        runes: [0x29D0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightTriangleEqual",
        runes: [0x22B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightUpDownVector",
        runes: [0x294F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightUpTeeVector",
        runes: [0x295C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightUpVector",
        runes: [0x21BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightUpVectorBar",
        runes: [0x2954, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightVector",
        runes: [0x21C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RightVectorBar",
        runes: [0x2953, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rightarrow",
        runes: [0x21D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ropf",
        runes: [0x211D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RoundImplies",
        runes: [0x2970, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rrightarrow",
        runes: [0x21DB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rscr",
        runes: [0x211B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Rsh",
        runes: [0x21B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"RuleDelayed",
        runes: [0x29F4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SHCHcy",
        runes: [0x0429, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SHcy",
        runes: [0x0428, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SOFTcy",
        runes: [0x042C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sacute",
        runes: [0x015A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sc",
        runes: [0x2ABC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Scaron",
        runes: [0x0160, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Scedil",
        runes: [0x015E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Scirc",
        runes: [0x015C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Scy",
        runes: [0x0421, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sfr",
        runes: [0x1D516, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sgr",
        runes: [0x03A3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ShortDownArrow",
        runes: [0x2193, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ShortLeftArrow",
        runes: [0x2190, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ShortRightArrow",
        runes: [0x2192, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ShortUpArrow",
        runes: [0x2191, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sigma",
        runes: [0x03A3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SmallCircle",
        runes: [0x2218, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sopf",
        runes: [0x1D54A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sqrt",
        runes: [0x221A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Square",
        runes: [0x25A1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SquareIntersection",
        runes: [0x2293, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SquareSubset",
        runes: [0x228F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SquareSubsetEqual",
        runes: [0x2291, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SquareSuperset",
        runes: [0x2290, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SquareSupersetEqual",
        runes: [0x2292, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SquareUnion",
        runes: [0x2294, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sscr",
        runes: [0x1D4AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Star",
        runes: [0x22C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sub",
        runes: [0x22D0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Subset",
        runes: [0x22D0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SubsetEqual",
        runes: [0x2286, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Succeeds",
        runes: [0x227B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SucceedsEqual",
        runes: [0x2AB0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SucceedsSlantEqual",
        runes: [0x227D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SucceedsTilde",
        runes: [0x227F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SuchThat",
        runes: [0x220B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sum",
        runes: [0x2211, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Sup",
        runes: [0x22D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Superset",
        runes: [0x2283, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"SupersetEqual",
        runes: [0x2287, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Supset",
        runes: [0x22D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"THORN",
        runes: [0x00DE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"THgr",
        runes: [0x0398, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"TRADE",
        runes: [0x2122, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"TSHcy",
        runes: [0x040B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"TScy",
        runes: [0x0426, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tab",
        runes: [0x0009, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tau",
        runes: [0x03A4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tcaron",
        runes: [0x0164, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tcedil",
        runes: [0x0162, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tcy",
        runes: [0x0422, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tfr",
        runes: [0x1D517, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tgr",
        runes: [0x03A4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Therefore",
        runes: [0x2234, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Theta",
        runes: [0x0398, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Thetav",
        runes: [0x03F4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ThickSpace",
        runes: [0x205F, 0x200A],
        count: 2,
    },
    Named_Entity {
        name: b"ThinSpace",
        runes: [0x2009, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tilde",
        runes: [0x223C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"TildeEqual",
        runes: [0x2243, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"TildeFullEqual",
        runes: [0x2245, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"TildeTilde",
        runes: [0x2248, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Topf",
        runes: [0x1D54B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"TripleDot",
        runes: [0x20DB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tscr",
        runes: [0x1D4AF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Tstrok",
        runes: [0x0166, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uacgr",
        runes: [0x038E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uacute",
        runes: [0x00DA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uarr",
        runes: [0x219F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uarrocir",
        runes: [0x2949, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ubrcy",
        runes: [0x040E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ubreve",
        runes: [0x016C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ucirc",
        runes: [0x00DB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ucy",
        runes: [0x0423, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Udblac",
        runes: [0x0170, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Udigr",
        runes: [0x03AB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ufr",
        runes: [0x1D518, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ugr",
        runes: [0x03A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ugrave",
        runes: [0x00D9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Umacr",
        runes: [0x016A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UnderBar",
        runes: [0x005F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UnderBrace",
        runes: [0x23DF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UnderBracket",
        runes: [0x23B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UnderParenthesis",
        runes: [0x23DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Union",
        runes: [0x22C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UnionPlus",
        runes: [0x228E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uogon",
        runes: [0x0172, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uopf",
        runes: [0x1D54C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UpArrow",
        runes: [0x2191, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UpArrowBar",
        runes: [0x2912, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UpArrowDownArrow",
        runes: [0x21C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UpDownArrow",
        runes: [0x2195, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UpEquilibrium",
        runes: [0x296E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UpTee",
        runes: [0x22A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UpTeeArrow",
        runes: [0x21A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uparrow",
        runes: [0x21D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Updownarrow",
        runes: [0x21D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UpperLeftArrow",
        runes: [0x2196, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"UpperRightArrow",
        runes: [0x2197, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Upsi",
        runes: [0x03D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Upsilon",
        runes: [0x03A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uring",
        runes: [0x016E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uscr",
        runes: [0x1D4B0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Utilde",
        runes: [0x0168, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Uuml",
        runes: [0x00DC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"VDash",
        runes: [0x22AB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vbar",
        runes: [0x2AEB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vcy",
        runes: [0x0412, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vdash",
        runes: [0x22A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vdashl",
        runes: [0x2AE6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vee",
        runes: [0x22C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Verbar",
        runes: [0x2016, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vert",
        runes: [0x2016, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"VerticalBar",
        runes: [0x2223, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"VerticalLine",
        runes: [0x007C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"VerticalSeparator",
        runes: [0x2758, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"VerticalTilde",
        runes: [0x2240, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"VeryThinSpace",
        runes: [0x200A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vfr",
        runes: [0x1D519, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vopf",
        runes: [0x1D54D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vscr",
        runes: [0x1D4B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Vvdash",
        runes: [0x22AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Wcirc",
        runes: [0x0174, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Wedge",
        runes: [0x22C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Wfr",
        runes: [0x1D51A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Wopf",
        runes: [0x1D54E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Wscr",
        runes: [0x1D4B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Xfr",
        runes: [0x1D51B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Xgr",
        runes: [0x039E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Xi",
        runes: [0x039E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Xopf",
        runes: [0x1D54F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Xscr",
        runes: [0x1D4B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"YAcy",
        runes: [0x042F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"YIcy",
        runes: [0x0407, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"YUcy",
        runes: [0x042E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Yacute",
        runes: [0x00DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ycirc",
        runes: [0x0176, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Ycy",
        runes: [0x042B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Yfr",
        runes: [0x1D51C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Yopf",
        runes: [0x1D550, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Yscr",
        runes: [0x1D4B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Yuml",
        runes: [0x0178, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ZHcy",
        runes: [0x0416, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Zacute",
        runes: [0x0179, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Zcaron",
        runes: [0x017D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Zcy",
        runes: [0x0417, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Zdot",
        runes: [0x017B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ZeroWidthSpace",
        runes: [0x200B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Zeta",
        runes: [0x0396, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Zfr",
        runes: [0x2128, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Zgr",
        runes: [0x0396, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Zopf",
        runes: [0x2124, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"Zscr",
        runes: [0x1D4B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"aacgr",
        runes: [0x03AC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"aacute",
        runes: [0x00E1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"abreve",
        runes: [0x0103, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ac",
        runes: [0x223E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"acE",
        runes: [0x223E, 0x0333],
        count: 2,
    },
    Named_Entity {
        name: b"acd",
        runes: [0x223F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"acirc",
        runes: [0x00E2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"actuary",
        runes: [0x20E7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"acute",
        runes: [0x00B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"acy",
        runes: [0x0430, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"aelig",
        runes: [0x00E6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"af",
        runes: [0x2061, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"afr",
        runes: [0x1D51E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"agr",
        runes: [0x03B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"agrave",
        runes: [0x00E0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"alefsym",
        runes: [0x2135, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"aleph",
        runes: [0x2135, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"alpha",
        runes: [0x03B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"amacr",
        runes: [0x0101, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"amalg",
        runes: [0x2A3F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"amp",
        runes: [0x0026, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"and",
        runes: [0x2227, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"andand",
        runes: [0x2A55, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"andd",
        runes: [0x2A5C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"andslope",
        runes: [0x2A58, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"andv",
        runes: [0x2A5A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ang",
        runes: [0x2220, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ang90",
        runes: [0x221F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angdnl",
        runes: [0x29A2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angdnr",
        runes: [0x299F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ange",
        runes: [0x29A4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angle",
        runes: [0x2220, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angles",
        runes: [0x299E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angmsd",
        runes: [0x2221, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angmsdaa",
        runes: [0x29A8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angmsdab",
        runes: [0x29A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angmsdac",
        runes: [0x29AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angmsdad",
        runes: [0x29AB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angmsdae",
        runes: [0x29AC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angmsdaf",
        runes: [0x29AD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angmsdag",
        runes: [0x29AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angmsdah",
        runes: [0x29AF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angrt",
        runes: [0x221F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angrtvb",
        runes: [0x22BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angrtvbd",
        runes: [0x299D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angsph",
        runes: [0x2222, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angst",
        runes: [0x00C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angupl",
        runes: [0x29A3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"angzarr",
        runes: [0x237C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"aogon",
        runes: [0x0105, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"aopf",
        runes: [0x1D552, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ap",
        runes: [0x2248, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"apE",
        runes: [0x2A70, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"apacir",
        runes: [0x2A6F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ape",
        runes: [0x224A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"apid",
        runes: [0x224B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"apos",
        runes: [0x0027, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"approx",
        runes: [0x2248, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"approxeq",
        runes: [0x224A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"aring",
        runes: [0x00E5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"arrllsr",
        runes: [0x2943, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"arrlrsl",
        runes: [0x2942, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"arrsrll",
        runes: [0x2944, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ascr",
        runes: [0x1D4B6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ast",
        runes: [0x002A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"astb",
        runes: [0x29C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"asymp",
        runes: [0x2248, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"asympeq",
        runes: [0x224D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"atilde",
        runes: [0x00E3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"auml",
        runes: [0x00E4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"awconint",
        runes: [0x2233, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"awint",
        runes: [0x2A11, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Delta",
        runes: [0x1D6AB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Gamma",
        runes: [0x1D6AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Gammad",
        runes: [0x1D7CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Lambda",
        runes: [0x1D6B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Omega",
        runes: [0x1D6C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Phi",
        runes: [0x1D6BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Pi",
        runes: [0x1D6B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Psi",
        runes: [0x1D6BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Sigma",
        runes: [0x1D6BA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Theta",
        runes: [0x1D6AF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Upsi",
        runes: [0x1D6BC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.Xi",
        runes: [0x1D6B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.alpha",
        runes: [0x1D6C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.beta",
        runes: [0x1D6C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.chi",
        runes: [0x1D6D8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.delta",
        runes: [0x1D6C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.epsi",
        runes: [0x1D6C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.epsiv",
        runes: [0x1D6DC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.eta",
        runes: [0x1D6C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.gamma",
        runes: [0x1D6C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.gammad",
        runes: [0x1D7CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.iota",
        runes: [0x1D6CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.kappa",
        runes: [0x1D6CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.kappav",
        runes: [0x1D6DE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.lambda",
        runes: [0x1D6CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.mu",
        runes: [0x1D6CD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.nu",
        runes: [0x1D6CE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.omega",
        runes: [0x1D6DA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.phi",
        runes: [0x1D6D7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.phiv",
        runes: [0x1D6DF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.pi",
        runes: [0x1D6D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.piv",
        runes: [0x1D6E1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.psi",
        runes: [0x1D6D9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.rho",
        runes: [0x1D6D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.rhov",
        runes: [0x1D6E0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.sigma",
        runes: [0x1D6D4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.sigmav",
        runes: [0x1D6D3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.tau",
        runes: [0x1D6D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.thetas",
        runes: [0x1D6C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.thetav",
        runes: [0x1D6DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.upsi",
        runes: [0x1D6D6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.xi",
        runes: [0x1D6CF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"b.zeta",
        runes: [0x1D6C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bNot",
        runes: [0x2AED, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"backcong",
        runes: [0x224C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"backepsilon",
        runes: [0x03F6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"backprime",
        runes: [0x2035, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"backsim",
        runes: [0x223D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"backsimeq",
        runes: [0x22CD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"barV",
        runes: [0x2AEA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"barvee",
        runes: [0x22BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"barwed",
        runes: [0x2305, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"barwedge",
        runes: [0x2305, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bbrk",
        runes: [0x23B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bbrktbrk",
        runes: [0x23B6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bcong",
        runes: [0x224C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bcy",
        runes: [0x0431, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bdlhar",
        runes: [0x2961, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bdquo",
        runes: [0x201E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bdrhar",
        runes: [0x295D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"becaus",
        runes: [0x2235, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"because",
        runes: [0x2235, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bemptyv",
        runes: [0x29B0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bepsi",
        runes: [0x03F6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bernou",
        runes: [0x212C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"beta",
        runes: [0x03B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"beth",
        runes: [0x2136, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"between",
        runes: [0x226C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bfr",
        runes: [0x1D51F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bgr",
        runes: [0x03B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigcap",
        runes: [0x22C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigcirc",
        runes: [0x25EF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigcup",
        runes: [0x22C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigodot",
        runes: [0x2A00, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigoplus",
        runes: [0x2A01, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigotimes",
        runes: [0x2A02, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigsqcup",
        runes: [0x2A06, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigstar",
        runes: [0x2605, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigtriangledown",
        runes: [0x25BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigtriangleup",
        runes: [0x25B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"biguplus",
        runes: [0x2A04, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigvee",
        runes: [0x22C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bigwedge",
        runes: [0x22C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bkarow",
        runes: [0x290D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blacklozenge",
        runes: [0x29EB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blacksquare",
        runes: [0x25AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blacktriangle",
        runes: [0x25B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blacktriangledown",
        runes: [0x25BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blacktriangleleft",
        runes: [0x25C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blacktriangleright",
        runes: [0x25B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blank",
        runes: [0x2423, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bldhar",
        runes: [0x295E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blk12",
        runes: [0x2592, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blk14",
        runes: [0x2591, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"blk34",
        runes: [0x2593, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"block",
        runes: [0x2588, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bluhar",
        runes: [0x295A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bne",
        runes: [0x003D, 0x20E5],
        count: 2,
    },
    Named_Entity {
        name: b"bnequiv",
        runes: [0x2261, 0x20E5],
        count: 2,
    },
    Named_Entity {
        name: b"bnot",
        runes: [0x2310, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bopf",
        runes: [0x1D553, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bot",
        runes: [0x22A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bottom",
        runes: [0x22A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bowtie",
        runes: [0x22C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxDL",
        runes: [0x2557, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxDR",
        runes: [0x2554, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxDl",
        runes: [0x2556, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxDr",
        runes: [0x2553, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxH",
        runes: [0x2550, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxHD",
        runes: [0x2566, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxHU",
        runes: [0x2569, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxHd",
        runes: [0x2564, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxHu",
        runes: [0x2567, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxUL",
        runes: [0x255D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxUR",
        runes: [0x255A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxUl",
        runes: [0x255C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxUr",
        runes: [0x2559, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxV",
        runes: [0x2551, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxVH",
        runes: [0x256C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxVL",
        runes: [0x2563, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxVR",
        runes: [0x2560, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxVh",
        runes: [0x256B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxVl",
        runes: [0x2562, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxVr",
        runes: [0x255F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxbox",
        runes: [0x29C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxdL",
        runes: [0x2555, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxdR",
        runes: [0x2552, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxdl",
        runes: [0x2510, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxdr",
        runes: [0x250C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxh",
        runes: [0x2500, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxhD",
        runes: [0x2565, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxhU",
        runes: [0x2568, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxhd",
        runes: [0x252C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxhu",
        runes: [0x2534, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxminus",
        runes: [0x229F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxplus",
        runes: [0x229E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxtimes",
        runes: [0x22A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxuL",
        runes: [0x255B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxuR",
        runes: [0x2558, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxul",
        runes: [0x2518, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxur",
        runes: [0x2514, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxv",
        runes: [0x2502, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxvH",
        runes: [0x256A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxvL",
        runes: [0x2561, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxvR",
        runes: [0x255E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxvh",
        runes: [0x253C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxvl",
        runes: [0x2524, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"boxvr",
        runes: [0x251C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bprime",
        runes: [0x2035, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"brdhar",
        runes: [0x295F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"breve",
        runes: [0x02D8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bruhar",
        runes: [0x295B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"brvbar",
        runes: [0x00A6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bscr",
        runes: [0x1D4B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bsemi",
        runes: [0x204F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bsim",
        runes: [0x223D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bsime",
        runes: [0x22CD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bsol",
        runes: [0x005C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bsolb",
        runes: [0x29C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bsolhsub",
        runes: [0x27C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"btimes",
        runes: [0x2A32, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bulhar",
        runes: [0x2960, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bull",
        runes: [0x2022, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bullet",
        runes: [0x2022, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bump",
        runes: [0x224E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bumpE",
        runes: [0x2AAE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bumpe",
        runes: [0x224F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"bumpeq",
        runes: [0x224F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"burhar",
        runes: [0x295C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cacute",
        runes: [0x0107, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cap",
        runes: [0x2229, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"capand",
        runes: [0x2A44, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"capbrcup",
        runes: [0x2A49, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"capcap",
        runes: [0x2A4B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"capcup",
        runes: [0x2A47, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"capdot",
        runes: [0x2A40, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"capint",
        runes: [0x2A19, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"caps",
        runes: [0x2229, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"caret",
        runes: [0x2041, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"caron",
        runes: [0x02C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ccaps",
        runes: [0x2A4D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ccaron",
        runes: [0x010D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ccedil",
        runes: [0x00E7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ccirc",
        runes: [0x0109, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ccups",
        runes: [0x2A4C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ccupssm",
        runes: [0x2A50, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cdot",
        runes: [0x010B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cedil",
        runes: [0x00B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cemptyv",
        runes: [0x29B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cent",
        runes: [0x00A2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"centerdot",
        runes: [0x00B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cfr",
        runes: [0x1D520, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"chcy",
        runes: [0x0447, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"check",
        runes: [0x2713, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"checkmark",
        runes: [0x2713, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"chi",
        runes: [0x03C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cir",
        runes: [0x25CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cirE",
        runes: [0x29C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cirb",
        runes: [0x29C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"circ",
        runes: [0x02C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"circeq",
        runes: [0x2257, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"circlearrowleft",
        runes: [0x21BA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"circlearrowright",
        runes: [0x21BB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"circledR",
        runes: [0x00AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"circledS",
        runes: [0x24C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"circledast",
        runes: [0x229B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"circledcirc",
        runes: [0x229A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"circleddash",
        runes: [0x229D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cirdarr",
        runes: [0x29EC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cire",
        runes: [0x2257, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cirerr",
        runes: [0x29F2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cirfdarr",
        runes: [0x29ED, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cirferr",
        runes: [0x29F3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cirfnint",
        runes: [0x2A10, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cirmid",
        runes: [0x2AEF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cirscir",
        runes: [0x29C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"closur",
        runes: [0x2050, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"clubs",
        runes: [0x2663, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"clubsuit",
        runes: [0x2663, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"colon",
        runes: [0x003A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"colone",
        runes: [0x2254, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"coloneq",
        runes: [0x2254, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"comma",
        runes: [0x002C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"commat",
        runes: [0x0040, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"comp",
        runes: [0x2201, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"compfn",
        runes: [0x2218, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"complement",
        runes: [0x2201, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"complexes",
        runes: [0x2102, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cong",
        runes: [0x2245, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"congdot",
        runes: [0x2A6D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"conint",
        runes: [0x222E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"copf",
        runes: [0x1D554, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"coprod",
        runes: [0x2210, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"copy",
        runes: [0x00A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"copysr",
        runes: [0x2117, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"crarr",
        runes: [0x21B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cross",
        runes: [0x2717, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cscr",
        runes: [0x1D4B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"csub",
        runes: [0x2ACF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"csube",
        runes: [0x2AD1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"csup",
        runes: [0x2AD0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"csupe",
        runes: [0x2AD2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ctdot",
        runes: [0x22EF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cudarrl",
        runes: [0x2938, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cudarrr",
        runes: [0x2935, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cuepr",
        runes: [0x22DE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cuesc",
        runes: [0x22DF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cularr",
        runes: [0x21B6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cularrp",
        runes: [0x293D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cup",
        runes: [0x222A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cupbrcap",
        runes: [0x2A48, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cupcap",
        runes: [0x2A46, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cupcup",
        runes: [0x2A4A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cupdot",
        runes: [0x228D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cupint",
        runes: [0x2A1A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cupor",
        runes: [0x2A45, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cupre",
        runes: [0x227C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cups",
        runes: [0x222A, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"curarr",
        runes: [0x21B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"curarrm",
        runes: [0x293C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"curlyeqprec",
        runes: [0x22DE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"curlyeqsucc",
        runes: [0x22DF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"curlyvee",
        runes: [0x22CE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"curlywedge",
        runes: [0x22CF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"curren",
        runes: [0x00A4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"curvearrowleft",
        runes: [0x21B6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"curvearrowright",
        runes: [0x21B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cuvee",
        runes: [0x22CE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cuwed",
        runes: [0x22CF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cwconint",
        runes: [0x2232, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cwint",
        runes: [0x2231, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"cylcty",
        runes: [0x232D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dAarr",
        runes: [0x290B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dArr",
        runes: [0x21D3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dHar",
        runes: [0x2965, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dagger",
        runes: [0x2020, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dalembrt",
        runes: [0x29E0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"daleth",
        runes: [0x2138, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"darr",
        runes: [0x2193, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"darr2",
        runes: [0x21CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"darrb",
        runes: [0x2913, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"darrln",
        runes: [0x2908, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dash",
        runes: [0x2010, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dashV",
        runes: [0x2AE3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dashv",
        runes: [0x22A3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dbkarow",
        runes: [0x290F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dblac",
        runes: [0x02DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dcaron",
        runes: [0x010F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dcy",
        runes: [0x0434, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dd",
        runes: [0x2146, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ddagger",
        runes: [0x2021, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ddarr",
        runes: [0x21CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ddotseq",
        runes: [0x2A77, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"deg",
        runes: [0x00B0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"delta",
        runes: [0x03B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"demptyv",
        runes: [0x29B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dfisht",
        runes: [0x297F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dfr",
        runes: [0x1D521, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dgr",
        runes: [0x03B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dharl",
        runes: [0x21C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dharr",
        runes: [0x21C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"diam",
        runes: [0x22C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"diamdarr",
        runes: [0x29EA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"diamerr",
        runes: [0x29F0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"diamerrf",
        runes: [0x29F1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"diamond",
        runes: [0x22C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"diamondsuit",
        runes: [0x2666, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"diams",
        runes: [0x2666, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"die",
        runes: [0x00A8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"digamma",
        runes: [0x03DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"disin",
        runes: [0x22F2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"div",
        runes: [0x00F7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"divide",
        runes: [0x00F7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"divideontimes",
        runes: [0x22C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"divonx",
        runes: [0x22C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"djcy",
        runes: [0x0452, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dlarr",
        runes: [0x2199, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dlcorn",
        runes: [0x231E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dlcrop",
        runes: [0x230D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dlharb",
        runes: [0x2959, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dollar",
        runes: [0x0024, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dopf",
        runes: [0x1D555, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dot",
        runes: [0x02D9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"doteq",
        runes: [0x2250, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"doteqdot",
        runes: [0x2251, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dotminus",
        runes: [0x2238, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dotplus",
        runes: [0x2214, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dotsquare",
        runes: [0x22A1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"doublebarwedge",
        runes: [0x2306, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"downarrow",
        runes: [0x2193, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"downdownarrows",
        runes: [0x21CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"downharpoonleft",
        runes: [0x21C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"downharpoonright",
        runes: [0x21C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"drarr",
        runes: [0x2198, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"drbkarow",
        runes: [0x2910, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"drcorn",
        runes: [0x231F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"drcrop",
        runes: [0x230C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"drharb",
        runes: [0x2955, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dscr",
        runes: [0x1D4B9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dscy",
        runes: [0x0455, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dsol",
        runes: [0x29F6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dstrok",
        runes: [0x0111, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dtdot",
        runes: [0x22F1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dtri",
        runes: [0x25BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dtrif",
        runes: [0x25BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dtrilf",
        runes: [0x29E8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dtrirf",
        runes: [0x29E9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"duarr",
        runes: [0x21F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"duhar",
        runes: [0x296F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dumap",
        runes: [0x29DF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dwangle",
        runes: [0x29A6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dzcy",
        runes: [0x045F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"dzigrarr",
        runes: [0x27FF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eDDot",
        runes: [0x2A77, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eDot",
        runes: [0x2251, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eacgr",
        runes: [0x03AD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eacute",
        runes: [0x00E9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"easter",
        runes: [0x2A6E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ecaron",
        runes: [0x011B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ecir",
        runes: [0x2256, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ecirc",
        runes: [0x00EA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ecolon",
        runes: [0x2255, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ecy",
        runes: [0x044D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"edot",
        runes: [0x0117, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ee",
        runes: [0x2147, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eeacgr",
        runes: [0x03AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eegr",
        runes: [0x03B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"efDot",
        runes: [0x2252, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"efr",
        runes: [0x1D522, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eg",
        runes: [0x2A9A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"egr",
        runes: [0x03B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"egrave",
        runes: [0x00E8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"egs",
        runes: [0x2A96, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"egsdot",
        runes: [0x2A98, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"el",
        runes: [0x2A99, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"elinters",
        runes: [0x23E7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ell",
        runes: [0x2113, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"els",
        runes: [0x2A95, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"elsdot",
        runes: [0x2A97, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"emacr",
        runes: [0x0113, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"empty",
        runes: [0x2205, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"emptyset",
        runes: [0x2205, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"emptyv",
        runes: [0x2205, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"emsp",
        runes: [0x2003, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"emsp13",
        runes: [0x2004, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"emsp14",
        runes: [0x2005, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eng",
        runes: [0x014B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ensp",
        runes: [0x2002, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eogon",
        runes: [0x0119, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eopf",
        runes: [0x1D556, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"epar",
        runes: [0x22D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eparsl",
        runes: [0x29E3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eplus",
        runes: [0x2A71, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"epsi",
        runes: [0x03B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"epsilon",
        runes: [0x03B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"epsis",
        runes: [0x03F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"epsiv",
        runes: [0x03F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eqcirc",
        runes: [0x2256, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eqcolon",
        runes: [0x2255, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eqeq",
        runes: [0x2A75, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eqsim",
        runes: [0x2242, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eqslantgtr",
        runes: [0x2A96, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eqslantless",
        runes: [0x2A95, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"equals",
        runes: [0x003D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"equest",
        runes: [0x225F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"equiv",
        runes: [0x2261, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"equivDD",
        runes: [0x2A78, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eqvparsl",
        runes: [0x29E5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"erDot",
        runes: [0x2253, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"erarr",
        runes: [0x2971, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"escr",
        runes: [0x212F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"esdot",
        runes: [0x2250, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"esim",
        runes: [0x2242, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eta",
        runes: [0x03B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"eth",
        runes: [0x00F0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"euml",
        runes: [0x00EB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"euro",
        runes: [0x20AC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"excl",
        runes: [0x0021, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"exist",
        runes: [0x2203, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"expectation",
        runes: [0x2130, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"exponentiale",
        runes: [0x2147, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fallingdotseq",
        runes: [0x2252, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fbowtie",
        runes: [0x29D3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fcy",
        runes: [0x0444, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fdiag",
        runes: [0x2572, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fdiordi",
        runes: [0x292C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fdonearr",
        runes: [0x292F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"female",
        runes: [0x2640, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ffilig",
        runes: [0xFB03, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fflig",
        runes: [0xFB00, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ffllig",
        runes: [0xFB04, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ffr",
        runes: [0x1D523, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fhrglass",
        runes: [0x29D7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"filig",
        runes: [0xFB01, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fjlig",
        runes: [0x0066, 0x006A],
        count: 2,
    },
    Named_Entity {
        name: b"flat",
        runes: [0x266D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fllig",
        runes: [0xFB02, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fltns",
        runes: [0x25B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fnof",
        runes: [0x0192, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fopf",
        runes: [0x1D557, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"forall",
        runes: [0x2200, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fork",
        runes: [0x22D4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"forkv",
        runes: [0x2AD9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fpartint",
        runes: [0x2A0D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac12",
        runes: [0x00BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac13",
        runes: [0x2153, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac14",
        runes: [0x00BC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac15",
        runes: [0x2155, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac16",
        runes: [0x2159, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac18",
        runes: [0x215B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac23",
        runes: [0x2154, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac25",
        runes: [0x2156, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac34",
        runes: [0x00BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac35",
        runes: [0x2157, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac38",
        runes: [0x215C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac45",
        runes: [0x2158, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac56",
        runes: [0x215A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac58",
        runes: [0x215D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frac78",
        runes: [0x215E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frasl",
        runes: [0x2044, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"frown",
        runes: [0x2322, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"fscr",
        runes: [0x1D4BB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gE",
        runes: [0x2267, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gEl",
        runes: [0x2A8C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gacute",
        runes: [0x01F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gamma",
        runes: [0x03B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gammad",
        runes: [0x03DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gap",
        runes: [0x2A86, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gbreve",
        runes: [0x011F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gcedil",
        runes: [0x0123, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gcirc",
        runes: [0x011D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gcy",
        runes: [0x0433, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gdot",
        runes: [0x0121, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ge",
        runes: [0x2265, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gel",
        runes: [0x22DB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"geq",
        runes: [0x2265, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"geqq",
        runes: [0x2267, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"geqslant",
        runes: [0x2A7E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ges",
        runes: [0x2A7E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gescc",
        runes: [0x2AA9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gesdot",
        runes: [0x2A80, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gesdoto",
        runes: [0x2A82, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gesdotol",
        runes: [0x2A84, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gesl",
        runes: [0x22DB, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"gesles",
        runes: [0x2A94, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gfr",
        runes: [0x1D524, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gg",
        runes: [0x226B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ggg",
        runes: [0x22D9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ggr",
        runes: [0x03B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gimel",
        runes: [0x2137, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gjcy",
        runes: [0x0453, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gl",
        runes: [0x2277, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"glE",
        runes: [0x2A92, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gla",
        runes: [0x2AA5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"glj",
        runes: [0x2AA4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gnE",
        runes: [0x2269, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gnap",
        runes: [0x2A8A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gnapprox",
        runes: [0x2A8A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gne",
        runes: [0x2A88, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gneq",
        runes: [0x2A88, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gneqq",
        runes: [0x2269, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gnsim",
        runes: [0x22E7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gopf",
        runes: [0x1D558, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"grave",
        runes: [0x0060, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gscr",
        runes: [0x210A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gsdot",
        runes: [0x22D7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gsim",
        runes: [0x2273, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gsime",
        runes: [0x2A8E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gsiml",
        runes: [0x2A90, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gt",
        runes: [0x003E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtcc",
        runes: [0x2AA7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtcir",
        runes: [0x2A7A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtdot",
        runes: [0x22D7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtlPar",
        runes: [0x2995, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtquest",
        runes: [0x2A7C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtrapprox",
        runes: [0x2A86, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtrarr",
        runes: [0x2978, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtrdot",
        runes: [0x22D7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtreqless",
        runes: [0x22DB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtreqqless",
        runes: [0x2A8C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtrless",
        runes: [0x2277, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtrpar",
        runes: [0x29A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gtrsim",
        runes: [0x2273, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"gvertneqq",
        runes: [0x2269, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"gvnE",
        runes: [0x2269, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"hArr",
        runes: [0x21D4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hairsp",
        runes: [0x200A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"half",
        runes: [0x00BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hamilt",
        runes: [0x210B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hardcy",
        runes: [0x044A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"harr",
        runes: [0x2194, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"harrcir",
        runes: [0x2948, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"harrw",
        runes: [0x21AD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hbar",
        runes: [0x210F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hcirc",
        runes: [0x0125, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hearts",
        runes: [0x2665, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"heartsuit",
        runes: [0x2665, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hellip",
        runes: [0x2026, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hercon",
        runes: [0x22B9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hfr",
        runes: [0x1D525, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hksearow",
        runes: [0x2925, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hkswarow",
        runes: [0x2926, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hoarr",
        runes: [0x21FF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"homtht",
        runes: [0x223B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hookleftarrow",
        runes: [0x21A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hookrightarrow",
        runes: [0x21AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hopf",
        runes: [0x1D559, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"horbar",
        runes: [0x2015, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hrglass",
        runes: [0x29D6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hscr",
        runes: [0x1D4BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hslash",
        runes: [0x210F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hstrok",
        runes: [0x0127, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"htimes",
        runes: [0x2A2F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hybull",
        runes: [0x2043, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"hyphen",
        runes: [0x2010, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iacgr",
        runes: [0x03AF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iacute",
        runes: [0x00ED, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ic",
        runes: [0x2063, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"icirc",
        runes: [0x00EE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"icy",
        runes: [0x0438, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"idiagr",
        runes: [0x0390, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"idigr",
        runes: [0x03CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iecy",
        runes: [0x0435, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iexcl",
        runes: [0x00A1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iff",
        runes: [0x21D4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ifr",
        runes: [0x1D526, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"igr",
        runes: [0x03B9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"igrave",
        runes: [0x00EC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ii",
        runes: [0x2148, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iiiint",
        runes: [0x2A0C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iiint",
        runes: [0x222D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iinfin",
        runes: [0x29DC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iiota",
        runes: [0x2129, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ijlig",
        runes: [0x0133, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"imacr",
        runes: [0x012B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"image",
        runes: [0x2111, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"imagline",
        runes: [0x2110, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"imagpart",
        runes: [0x2111, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"imath",
        runes: [0x0131, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"imof",
        runes: [0x22B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"imped",
        runes: [0x01B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"in",
        runes: [0x2208, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"incare",
        runes: [0x2105, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"infin",
        runes: [0x221E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"infintie",
        runes: [0x29DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"inodot",
        runes: [0x0131, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"int",
        runes: [0x222B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"intcal",
        runes: [0x22BA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"integers",
        runes: [0x2124, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"intercal",
        runes: [0x22BA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"intlarhk",
        runes: [0x2A17, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"intprod",
        runes: [0x2A3C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iocy",
        runes: [0x0451, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iogon",
        runes: [0x012F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iopf",
        runes: [0x1D55A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iota",
        runes: [0x03B9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iprod",
        runes: [0x2A3C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iprodr",
        runes: [0x2A3D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iquest",
        runes: [0x00BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iscr",
        runes: [0x1D4BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"isin",
        runes: [0x2208, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"isinE",
        runes: [0x22F9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"isindot",
        runes: [0x22F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"isins",
        runes: [0x22F4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"isinsv",
        runes: [0x22F3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"isinv",
        runes: [0x2208, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"isinvb",
        runes: [0x22F8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"it",
        runes: [0x2062, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"itilde",
        runes: [0x0129, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iukcy",
        runes: [0x0456, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"iuml",
        runes: [0x00EF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"jcirc",
        runes: [0x0135, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"jcy",
        runes: [0x0439, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"jfr",
        runes: [0x1D527, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"jmath",
        runes: [0x0237, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"jnodot",
        runes: [0x0237, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"jopf",
        runes: [0x1D55B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"jscr",
        runes: [0x1D4BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"jsercy",
        runes: [0x0458, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"jukcy",
        runes: [0x0454, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kappa",
        runes: [0x03BA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kappav",
        runes: [0x03F0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kcedil",
        runes: [0x0137, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kcy",
        runes: [0x043A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kfr",
        runes: [0x1D528, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kgr",
        runes: [0x03BA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kgreen",
        runes: [0x0138, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"khcy",
        runes: [0x0445, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"khgr",
        runes: [0x03C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kjcy",
        runes: [0x045C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kopf",
        runes: [0x1D55C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"koppa",
        runes: [0x03DE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"kscr",
        runes: [0x1D4C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lAarr",
        runes: [0x21DA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lArr",
        runes: [0x21D0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lAtail",
        runes: [0x291B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lBarr",
        runes: [0x290E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lE",
        runes: [0x2266, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lEg",
        runes: [0x2A8B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lHar",
        runes: [0x2962, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lacute",
        runes: [0x013A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"laemptyv",
        runes: [0x29B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lagran",
        runes: [0x2112, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lambda",
        runes: [0x03BB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lang",
        runes: [0x27E8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"langd",
        runes: [0x2991, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"langle",
        runes: [0x27E8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lap",
        runes: [0x2A85, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"laquo",
        runes: [0x00AB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larr",
        runes: [0x2190, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larr2",
        runes: [0x21C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larrb",
        runes: [0x21E4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larrbfs",
        runes: [0x291F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larrfs",
        runes: [0x291D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larrhk",
        runes: [0x21A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larrlp",
        runes: [0x21AB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larrpl",
        runes: [0x2939, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larrsim",
        runes: [0x2973, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"larrtl",
        runes: [0x21A2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lat",
        runes: [0x2AAB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"latail",
        runes: [0x2919, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"late",
        runes: [0x2AAD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lates",
        runes: [0x2AAD, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"lbarr",
        runes: [0x290C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lbbrk",
        runes: [0x2772, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lbrace",
        runes: [0x007B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lbrack",
        runes: [0x005B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lbrke",
        runes: [0x298B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lbrksld",
        runes: [0x298F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lbrkslu",
        runes: [0x298D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lcaron",
        runes: [0x013E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lcedil",
        runes: [0x013C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lceil",
        runes: [0x2308, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lcub",
        runes: [0x007B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lcy",
        runes: [0x043B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ldca",
        runes: [0x2936, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ldharb",
        runes: [0x2956, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ldot",
        runes: [0x22D6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ldquo",
        runes: [0x201C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ldquor",
        runes: [0x201E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ldrdhar",
        runes: [0x2967, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ldrdshar",
        runes: [0x2950, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ldrushar",
        runes: [0x294B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ldsh",
        runes: [0x21B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"le",
        runes: [0x2264, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftarrow",
        runes: [0x2190, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftarrowtail",
        runes: [0x21A2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftharpoondown",
        runes: [0x21BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftharpoonup",
        runes: [0x21BC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftleftarrows",
        runes: [0x21C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftrightarrow",
        runes: [0x2194, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftrightarrows",
        runes: [0x21C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftrightharpoons",
        runes: [0x21CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftrightsquigarrow",
        runes: [0x21AD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leftthreetimes",
        runes: [0x22CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leg",
        runes: [0x22DA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leq",
        runes: [0x2264, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leqq",
        runes: [0x2266, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"leqslant",
        runes: [0x2A7D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"les",
        runes: [0x2A7D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lescc",
        runes: [0x2AA8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lesdot",
        runes: [0x2A7F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lesdoto",
        runes: [0x2A81, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lesdotor",
        runes: [0x2A83, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lesg",
        runes: [0x22DA, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"lesges",
        runes: [0x2A93, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lessapprox",
        runes: [0x2A85, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lessdot",
        runes: [0x22D6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lesseqgtr",
        runes: [0x22DA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lesseqqgtr",
        runes: [0x2A8B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lessgtr",
        runes: [0x2276, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lesssim",
        runes: [0x2272, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lfbowtie",
        runes: [0x29D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lfisht",
        runes: [0x297C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lfloor",
        runes: [0x230A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lfr",
        runes: [0x1D529, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lftimes",
        runes: [0x29D4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lg",
        runes: [0x2276, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lgE",
        runes: [0x2A91, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lgr",
        runes: [0x03BB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lhard",
        runes: [0x21BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lharu",
        runes: [0x21BC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lharul",
        runes: [0x296A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lhblk",
        runes: [0x2584, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ljcy",
        runes: [0x0459, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ll",
        runes: [0x226A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"llarr",
        runes: [0x21C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"llcorner",
        runes: [0x231E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"llhard",
        runes: [0x296B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lltri",
        runes: [0x25FA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lltrif",
        runes: [0x25E3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lmidot",
        runes: [0x0140, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lmoust",
        runes: [0x23B0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lmoustache",
        runes: [0x23B0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lnE",
        runes: [0x2268, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lnap",
        runes: [0x2A89, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lnapprox",
        runes: [0x2A89, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lne",
        runes: [0x2A87, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lneq",
        runes: [0x2A87, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lneqq",
        runes: [0x2268, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lnsim",
        runes: [0x22E6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"loang",
        runes: [0x27EC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"loarr",
        runes: [0x21FD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lobrk",
        runes: [0x27E6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"locub",
        runes: [0x2983, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"longleftarrow",
        runes: [0x27F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"longleftrightarrow",
        runes: [0x27F7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"longmapsto",
        runes: [0x27FC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"longrightarrow",
        runes: [0x27F6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"looparrowleft",
        runes: [0x21AB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"looparrowright",
        runes: [0x21AC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lopar",
        runes: [0x2985, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lopf",
        runes: [0x1D55D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"loplus",
        runes: [0x2A2D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lotimes",
        runes: [0x2A34, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lowast",
        runes: [0x2217, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lowbar",
        runes: [0x005F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lowint",
        runes: [0x2A1C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"loz",
        runes: [0x25CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lozenge",
        runes: [0x25CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lozf",
        runes: [0x29EB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lpar",
        runes: [0x0028, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lpargt",
        runes: [0x29A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lparlt",
        runes: [0x2993, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lrarr",
        runes: [0x21C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lrarr2",
        runes: [0x21C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lrcorner",
        runes: [0x231F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lrhar",
        runes: [0x21CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lrhar2",
        runes: [0x21CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lrhard",
        runes: [0x296D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lrm",
        runes: [0x200E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lrtri",
        runes: [0x22BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lsaquo",
        runes: [0x2039, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lscr",
        runes: [0x1D4C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lsh",
        runes: [0x21B0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lsim",
        runes: [0x2272, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lsime",
        runes: [0x2A8D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lsimg",
        runes: [0x2A8F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lsqb",
        runes: [0x005B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lsquo",
        runes: [0x2018, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lsquor",
        runes: [0x201A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lstrok",
        runes: [0x0142, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lt",
        runes: [0x003C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltcc",
        runes: [0x2AA6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltcir",
        runes: [0x2A79, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltdot",
        runes: [0x22D6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lthree",
        runes: [0x22CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltimes",
        runes: [0x22C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltlarr",
        runes: [0x2976, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltquest",
        runes: [0x2A7B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltrPar",
        runes: [0x2996, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltri",
        runes: [0x25C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltrie",
        runes: [0x22B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltrif",
        runes: [0x25C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ltrivb",
        runes: [0x29CF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"luharb",
        runes: [0x2952, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lurdshar",
        runes: [0x294A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"luruhar",
        runes: [0x2966, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lurushar",
        runes: [0x294E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"lvertneqq",
        runes: [0x2268, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"lvnE",
        runes: [0x2268, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"mDDot",
        runes: [0x223A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"macr",
        runes: [0x00AF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"male",
        runes: [0x2642, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"malt",
        runes: [0x2720, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"maltese",
        runes: [0x2720, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"map",
        runes: [0x21A6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mapsto",
        runes: [0x21A6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mapstodown",
        runes: [0x21A7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mapstoleft",
        runes: [0x21A4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mapstoup",
        runes: [0x21A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"marker",
        runes: [0x25AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mcomma",
        runes: [0x2A29, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mcy",
        runes: [0x043C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mdash",
        runes: [0x2014, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"measuredangle",
        runes: [0x2221, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mfr",
        runes: [0x1D52A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mgr",
        runes: [0x03BC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mho",
        runes: [0x2127, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"micro",
        runes: [0x00B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mid",
        runes: [0x2223, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"midast",
        runes: [0x002A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"midcir",
        runes: [0x2AF0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"middot",
        runes: [0x00B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"minus",
        runes: [0x2212, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"minusb",
        runes: [0x229F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"minusd",
        runes: [0x2238, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"minusdu",
        runes: [0x2A2A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mlcp",
        runes: [0x2ADB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mldr",
        runes: [0x2026, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mnplus",
        runes: [0x2213, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"models",
        runes: [0x22A7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mopf",
        runes: [0x1D55E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mp",
        runes: [0x2213, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mscr",
        runes: [0x1D4C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mstpos",
        runes: [0x223E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mu",
        runes: [0x03BC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"multimap",
        runes: [0x22B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"mumap",
        runes: [0x22B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nGg",
        runes: [0x22D9, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nGt",
        runes: [0x226B, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nGtv",
        runes: [0x226B, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nLeftarrow",
        runes: [0x21CD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nLeftrightarrow",
        runes: [0x21CE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nLl",
        runes: [0x22D8, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nLt",
        runes: [0x226A, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nLtv",
        runes: [0x226A, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nRightarrow",
        runes: [0x21CF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nVDash",
        runes: [0x22AF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nVdash",
        runes: [0x22AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nabla",
        runes: [0x2207, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nacute",
        runes: [0x0144, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nang",
        runes: [0x2220, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nap",
        runes: [0x2249, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"napE",
        runes: [0x2A70, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"napid",
        runes: [0x224B, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"napos",
        runes: [0x0149, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"napprox",
        runes: [0x2249, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"natur",
        runes: [0x266E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"natural",
        runes: [0x266E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"naturals",
        runes: [0x2115, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nbsp",
        runes: [0x00A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nbump",
        runes: [0x224E, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nbumpe",
        runes: [0x224F, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"ncap",
        runes: [0x2A43, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ncaron",
        runes: [0x0148, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ncedil",
        runes: [0x0146, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ncong",
        runes: [0x2247, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ncongdot",
        runes: [0x2A6D, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"ncup",
        runes: [0x2A42, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ncy",
        runes: [0x043D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ndash",
        runes: [0x2013, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ne",
        runes: [0x2260, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"neArr",
        runes: [0x21D7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nearhk",
        runes: [0x2924, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nearr",
        runes: [0x2197, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nearrow",
        runes: [0x2197, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nedot",
        runes: [0x2250, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"neonwarr",
        runes: [0x2931, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"neosearr",
        runes: [0x292E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nequiv",
        runes: [0x2262, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nesear",
        runes: [0x2928, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nesim",
        runes: [0x2242, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"neswsarr",
        runes: [0x2922, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nexist",
        runes: [0x2204, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nexists",
        runes: [0x2204, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nfr",
        runes: [0x1D52B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ngE",
        runes: [0x2267, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nge",
        runes: [0x2271, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ngeq",
        runes: [0x2271, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ngeqq",
        runes: [0x2267, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"ngeqslant",
        runes: [0x2A7E, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nges",
        runes: [0x2A7E, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"ngr",
        runes: [0x03BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ngsim",
        runes: [0x2275, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ngt",
        runes: [0x226F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ngtr",
        runes: [0x226F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nhArr",
        runes: [0x21CE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nharr",
        runes: [0x21AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nhpar",
        runes: [0x2AF2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ni",
        runes: [0x220B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nis",
        runes: [0x22FC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nisd",
        runes: [0x22FA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"niv",
        runes: [0x220B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"njcy",
        runes: [0x045A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nlArr",
        runes: [0x21CD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nlE",
        runes: [0x2266, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nlarr",
        runes: [0x219A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nldr",
        runes: [0x2025, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nle",
        runes: [0x2270, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nleftarrow",
        runes: [0x219A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nleftrightarrow",
        runes: [0x21AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nleq",
        runes: [0x2270, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nleqq",
        runes: [0x2266, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nleqslant",
        runes: [0x2A7D, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nles",
        runes: [0x2A7D, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nless",
        runes: [0x226E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nlsim",
        runes: [0x2274, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nlt",
        runes: [0x226E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nltri",
        runes: [0x22EA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nltrie",
        runes: [0x22EC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nltrivb",
        runes: [0x29CF, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nmid",
        runes: [0x2224, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nopf",
        runes: [0x1D55F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"not",
        runes: [0x00AC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"notin",
        runes: [0x2209, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"notinE",
        runes: [0x22F9, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"notindot",
        runes: [0x22F5, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"notinva",
        runes: [0x2209, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"notinvb",
        runes: [0x22F7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"notinvc",
        runes: [0x22F6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"notni",
        runes: [0x220C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"notniva",
        runes: [0x220C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"notnivb",
        runes: [0x22FE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"notnivc",
        runes: [0x22FD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"npar",
        runes: [0x2226, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nparallel",
        runes: [0x2226, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nparsl",
        runes: [0x2AFD, 0x20E5],
        count: 2,
    },
    Named_Entity {
        name: b"npart",
        runes: [0x2202, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"npolint",
        runes: [0x2A14, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"npr",
        runes: [0x2280, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nprcue",
        runes: [0x22E0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"npre",
        runes: [0x2AAF, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nprec",
        runes: [0x2280, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"npreceq",
        runes: [0x2AAF, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nprsim",
        runes: [0x227E, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nrArr",
        runes: [0x21CF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nrarr",
        runes: [0x219B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nrarrc",
        runes: [0x2933, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nrarrw",
        runes: [0x219D, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nrightarrow",
        runes: [0x219B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nrtri",
        runes: [0x22EB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nrtrie",
        runes: [0x22ED, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsGt",
        runes: [0x2AA2, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nsLt",
        runes: [0x2AA1, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nsc",
        runes: [0x2281, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsccue",
        runes: [0x22E1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsce",
        runes: [0x2AB0, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nscr",
        runes: [0x1D4C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nscsim",
        runes: [0x227F, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nshortmid",
        runes: [0x2224, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nshortparallel",
        runes: [0x2226, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsim",
        runes: [0x2241, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsime",
        runes: [0x2244, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsimeq",
        runes: [0x2244, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsmid",
        runes: [0x2224, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nspar",
        runes: [0x2226, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsqsub",
        runes: [0x228F, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nsqsube",
        runes: [0x22E2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsqsup",
        runes: [0x2290, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nsqsupe",
        runes: [0x22E3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsub",
        runes: [0x2284, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsubE",
        runes: [0x2AC5, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nsube",
        runes: [0x2288, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsubset",
        runes: [0x2282, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nsubseteq",
        runes: [0x2288, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsubseteqq",
        runes: [0x2AC5, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nsucc",
        runes: [0x2281, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsucceq",
        runes: [0x2AB0, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nsup",
        runes: [0x2285, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsupE",
        runes: [0x2AC6, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nsupe",
        runes: [0x2289, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsupset",
        runes: [0x2283, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nsupseteq",
        runes: [0x2289, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nsupseteqq",
        runes: [0x2AC6, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"ntgl",
        runes: [0x2279, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ntilde",
        runes: [0x00F1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ntlg",
        runes: [0x2278, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ntriangleleft",
        runes: [0x22EA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ntrianglelefteq",
        runes: [0x22EC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ntriangleright",
        runes: [0x22EB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ntrianglerighteq",
        runes: [0x22ED, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nu",
        runes: [0x03BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"num",
        runes: [0x0023, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"numero",
        runes: [0x2116, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"numsp",
        runes: [0x2007, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nvDash",
        runes: [0x22AD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nvHarr",
        runes: [0x2904, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nvap",
        runes: [0x224D, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nvbrtri",
        runes: [0x29D0, 0x0338],
        count: 2,
    },
    Named_Entity {
        name: b"nvdash",
        runes: [0x22AC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nvge",
        runes: [0x2265, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nvgt",
        runes: [0x003E, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nvinfin",
        runes: [0x29DE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nvlArr",
        runes: [0x2902, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nvle",
        runes: [0x2264, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nvlt",
        runes: [0x003C, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nvltrie",
        runes: [0x22B4, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nvrArr",
        runes: [0x2903, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nvrtrie",
        runes: [0x22B5, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nvsim",
        runes: [0x223C, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"nwArr",
        runes: [0x21D6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nwarhk",
        runes: [0x2923, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nwarr",
        runes: [0x2196, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nwarrow",
        runes: [0x2196, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nwnear",
        runes: [0x2927, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nwonearr",
        runes: [0x2932, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"nwsesarr",
        runes: [0x2921, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oS",
        runes: [0x24C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oacgr",
        runes: [0x03CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oacute",
        runes: [0x00F3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oast",
        runes: [0x229B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"obsol",
        runes: [0x29B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ocir",
        runes: [0x229A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ocirc",
        runes: [0x00F4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ocy",
        runes: [0x043E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"odash",
        runes: [0x229D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"odblac",
        runes: [0x0151, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"odiv",
        runes: [0x2A38, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"odot",
        runes: [0x2299, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"odsold",
        runes: [0x29BC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oelig",
        runes: [0x0153, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ofcir",
        runes: [0x29BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ofr",
        runes: [0x1D52C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ogon",
        runes: [0x02DB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ogr",
        runes: [0x03BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ograve",
        runes: [0x00F2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ogt",
        runes: [0x29C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ohacgr",
        runes: [0x03CE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ohbar",
        runes: [0x29B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ohgr",
        runes: [0x03C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ohm",
        runes: [0x03A9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oint",
        runes: [0x222E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"olarr",
        runes: [0x21BA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"olcir",
        runes: [0x29BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"olcross",
        runes: [0x29BB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oline",
        runes: [0x203E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"olt",
        runes: [0x29C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"omacr",
        runes: [0x014D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"omega",
        runes: [0x03C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"omicron",
        runes: [0x03BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"omid",
        runes: [0x29B6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ominus",
        runes: [0x2296, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oopf",
        runes: [0x1D560, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"opar",
        runes: [0x29B7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"operp",
        runes: [0x29B9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"opfgamma",
        runes: [0x213D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"opfpi",
        runes: [0x213F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"opfsum",
        runes: [0x2140, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oplus",
        runes: [0x2295, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"or",
        runes: [0x2228, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"orarr",
        runes: [0x21BB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ord",
        runes: [0x2A5D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"order",
        runes: [0x2134, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"orderof",
        runes: [0x2134, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ordf",
        runes: [0x00AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ordm",
        runes: [0x00BA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"origof",
        runes: [0x22B6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oror",
        runes: [0x2A56, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"orslope",
        runes: [0x2A57, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"orv",
        runes: [0x2A5B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oscr",
        runes: [0x2134, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oslash",
        runes: [0x00F8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"osol",
        runes: [0x2298, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"otilde",
        runes: [0x00F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"otimes",
        runes: [0x2297, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"otimesas",
        runes: [0x2A36, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ouml",
        runes: [0x00F6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ovbar",
        runes: [0x233D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ovrbrk",
        runes: [0x23B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ovrcub",
        runes: [0x23DE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ovrpar",
        runes: [0x23DC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"oxuarr",
        runes: [0x29BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"par",
        runes: [0x2225, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"para",
        runes: [0x00B6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"parallel",
        runes: [0x2225, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"parsim",
        runes: [0x2AF3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"parsl",
        runes: [0x2AFD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"part",
        runes: [0x2202, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pcy",
        runes: [0x043F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"percnt",
        runes: [0x0025, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"period",
        runes: [0x002E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"permil",
        runes: [0x2030, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"perp",
        runes: [0x22A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pertenk",
        runes: [0x2031, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pfr",
        runes: [0x1D52D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pgr",
        runes: [0x03C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"phgr",
        runes: [0x03C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"phi",
        runes: [0x03C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"phis",
        runes: [0x03D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"phiv",
        runes: [0x03D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"phmmat",
        runes: [0x2133, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"phone",
        runes: [0x260E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pi",
        runes: [0x03C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pitchfork",
        runes: [0x22D4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"piv",
        runes: [0x03D6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"planck",
        runes: [0x210F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"planckh",
        runes: [0x210E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plankv",
        runes: [0x210F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plus",
        runes: [0x002B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plusacir",
        runes: [0x2A23, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plusb",
        runes: [0x229E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pluscir",
        runes: [0x2A22, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plusdo",
        runes: [0x2214, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plusdu",
        runes: [0x2A25, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pluse",
        runes: [0x2A72, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plusmn",
        runes: [0x00B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plussim",
        runes: [0x2A26, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plustrif",
        runes: [0x2A28, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"plustwo",
        runes: [0x2A27, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pm",
        runes: [0x00B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pointint",
        runes: [0x2A15, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"popf",
        runes: [0x1D561, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pound",
        runes: [0x00A3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pr",
        runes: [0x227A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prE",
        runes: [0x2AB3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prap",
        runes: [0x2AB7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prcue",
        runes: [0x227C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pre",
        runes: [0x2AAF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prec",
        runes: [0x227A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"precapprox",
        runes: [0x2AB7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"preccurlyeq",
        runes: [0x227C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"preceq",
        runes: [0x2AAF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"precnapprox",
        runes: [0x2AB9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"precneqq",
        runes: [0x2AB5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"precnsim",
        runes: [0x22E8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"precsim",
        runes: [0x227E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prime",
        runes: [0x2032, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"primes",
        runes: [0x2119, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prnE",
        runes: [0x2AB5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prnap",
        runes: [0x2AB9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prnsim",
        runes: [0x22E8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prod",
        runes: [0x220F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"profalar",
        runes: [0x232E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"profline",
        runes: [0x2312, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"profsurf",
        runes: [0x2313, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prop",
        runes: [0x221D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"propto",
        runes: [0x221D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prsim",
        runes: [0x227E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"prurel",
        runes: [0x22B0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"pscr",
        runes: [0x1D4C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"psgr",
        runes: [0x03C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"psi",
        runes: [0x03C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"puncsp",
        runes: [0x2008, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"qfr",
        runes: [0x1D52E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"qint",
        runes: [0x2A0C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"qopf",
        runes: [0x1D562, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"qprime",
        runes: [0x2057, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"qscr",
        runes: [0x1D4C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"quaternions",
        runes: [0x210D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"quatint",
        runes: [0x2A16, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"quest",
        runes: [0x003F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"questeq",
        runes: [0x225F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"quot",
        runes: [0x0022, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rAarr",
        runes: [0x21DB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rArr",
        runes: [0x21D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rAtail",
        runes: [0x291C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rBarr",
        runes: [0x290F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rHar",
        runes: [0x2964, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"race",
        runes: [0x223D, 0x0331],
        count: 2,
    },
    Named_Entity {
        name: b"racute",
        runes: [0x0155, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"radic",
        runes: [0x221A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"raemptyv",
        runes: [0x29B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rang",
        runes: [0x27E9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rangd",
        runes: [0x2992, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"range",
        runes: [0x29A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rangle",
        runes: [0x27E9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"raquo",
        runes: [0x00BB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarr",
        runes: [0x2192, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarr2",
        runes: [0x21C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarr3",
        runes: [0x21F6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrap",
        runes: [0x2975, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrb",
        runes: [0x21E5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrbfs",
        runes: [0x2920, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrc",
        runes: [0x2933, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrfs",
        runes: [0x291E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrhk",
        runes: [0x21AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrlp",
        runes: [0x21AC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrpl",
        runes: [0x2945, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrsim",
        runes: [0x2974, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrtl",
        runes: [0x21A3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrw",
        runes: [0x219D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rarrx",
        runes: [0x2947, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ratail",
        runes: [0x291A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ratio",
        runes: [0x2236, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rationals",
        runes: [0x211A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rbarr",
        runes: [0x290D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rbbrk",
        runes: [0x2773, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rbrace",
        runes: [0x007D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rbrack",
        runes: [0x005D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rbrke",
        runes: [0x298C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rbrksld",
        runes: [0x298E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rbrkslu",
        runes: [0x2990, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rcaron",
        runes: [0x0159, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rcedil",
        runes: [0x0157, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rceil",
        runes: [0x2309, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rcub",
        runes: [0x007D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rcy",
        runes: [0x0440, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rdca",
        runes: [0x2937, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rdharb",
        runes: [0x2957, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rdiag",
        runes: [0x2571, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rdiofdi",
        runes: [0x292B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rdldhar",
        runes: [0x2969, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rdosearr",
        runes: [0x2930, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rdquo",
        runes: [0x201D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rdquor",
        runes: [0x201D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rdsh",
        runes: [0x21B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"real",
        runes: [0x211C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"realine",
        runes: [0x211B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"realpart",
        runes: [0x211C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"reals",
        runes: [0x211D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rect",
        runes: [0x25AD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"reg",
        runes: [0x00AE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rfbowtie",
        runes: [0x29D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rfisht",
        runes: [0x297D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rfloor",
        runes: [0x230B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rfr",
        runes: [0x1D52F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rftimes",
        runes: [0x29D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rgr",
        runes: [0x03C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rhard",
        runes: [0x21C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rharu",
        runes: [0x21C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rharul",
        runes: [0x296C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rho",
        runes: [0x03C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rhov",
        runes: [0x03F1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rightarrow",
        runes: [0x2192, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rightarrowtail",
        runes: [0x21A3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rightharpoondown",
        runes: [0x21C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rightharpoonup",
        runes: [0x21C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rightleftarrows",
        runes: [0x21C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rightleftharpoons",
        runes: [0x21CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rightrightarrows",
        runes: [0x21C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rightsquigarrow",
        runes: [0x219D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rightthreetimes",
        runes: [0x22CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rimply",
        runes: [0x2970, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ring",
        runes: [0x02DA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"risingdotseq",
        runes: [0x2253, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rlarr",
        runes: [0x21C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rlarr2",
        runes: [0x21C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rlhar",
        runes: [0x21CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rlhar2",
        runes: [0x21CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rlm",
        runes: [0x200F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rmoust",
        runes: [0x23B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rmoustache",
        runes: [0x23B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rnmid",
        runes: [0x2AEE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"roang",
        runes: [0x27ED, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"roarr",
        runes: [0x21FE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"robrk",
        runes: [0x27E7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rocub",
        runes: [0x2984, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ropar",
        runes: [0x2986, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ropf",
        runes: [0x1D563, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"roplus",
        runes: [0x2A2E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rotimes",
        runes: [0x2A35, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rpar",
        runes: [0x0029, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rpargt",
        runes: [0x2994, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rppolint",
        runes: [0x2A12, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rrarr",
        runes: [0x21C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rsaquo",
        runes: [0x203A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rscr",
        runes: [0x1D4C7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rsh",
        runes: [0x21B1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rsolbar",
        runes: [0x29F7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rsqb",
        runes: [0x005D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rsquo",
        runes: [0x2019, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rsquor",
        runes: [0x2019, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rthree",
        runes: [0x22CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rtimes",
        runes: [0x22CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rtri",
        runes: [0x25B9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rtrie",
        runes: [0x22B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rtrif",
        runes: [0x25B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rtriltri",
        runes: [0x29CE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ruharb",
        runes: [0x2953, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ruluhar",
        runes: [0x2968, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"rx",
        runes: [0x211E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sacute",
        runes: [0x015B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"samalg",
        runes: [0x2210, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sampi",
        runes: [0x03E0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sbquo",
        runes: [0x201A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sbsol",
        runes: [0xFE68, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sc",
        runes: [0x227B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scE",
        runes: [0x2AB4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scap",
        runes: [0x2AB8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scaron",
        runes: [0x0161, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sccue",
        runes: [0x227D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sce",
        runes: [0x2AB0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scedil",
        runes: [0x015F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scirc",
        runes: [0x015D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scnE",
        runes: [0x2AB6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scnap",
        runes: [0x2ABA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scnsim",
        runes: [0x22E9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scpolint",
        runes: [0x2A13, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scsim",
        runes: [0x227F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"scy",
        runes: [0x0441, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sdot",
        runes: [0x22C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sdotb",
        runes: [0x22A1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sdote",
        runes: [0x2A66, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"seArr",
        runes: [0x21D8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"searhk",
        runes: [0x2925, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"searr",
        runes: [0x2198, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"searrow",
        runes: [0x2198, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sect",
        runes: [0x00A7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"semi",
        runes: [0x003B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"seonearr",
        runes: [0x292D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"seswar",
        runes: [0x2929, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"setminus",
        runes: [0x2216, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"setmn",
        runes: [0x2216, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sext",
        runes: [0x2736, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sfgr",
        runes: [0x03C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sfr",
        runes: [0x1D530, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sfrown",
        runes: [0x2322, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sgr",
        runes: [0x03C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sharp",
        runes: [0x266F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"shchcy",
        runes: [0x0449, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"shcy",
        runes: [0x0448, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"shortmid",
        runes: [0x2223, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"shortparallel",
        runes: [0x2225, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"shuffle",
        runes: [0x29E2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"shy",
        runes: [0x00AD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sigma",
        runes: [0x03C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sigmaf",
        runes: [0x03C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sigmav",
        runes: [0x03C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sim",
        runes: [0x223C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"simdot",
        runes: [0x2A6A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sime",
        runes: [0x2243, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"simeq",
        runes: [0x2243, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"simg",
        runes: [0x2A9E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"simgE",
        runes: [0x2AA0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"siml",
        runes: [0x2A9D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"simlE",
        runes: [0x2A9F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"simne",
        runes: [0x2246, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"simplus",
        runes: [0x2A24, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"simrarr",
        runes: [0x2972, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"slarr",
        runes: [0x2190, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"slint",
        runes: [0x2A0F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"smallsetminus",
        runes: [0x2216, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"smashp",
        runes: [0x2A33, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"smeparsl",
        runes: [0x29E4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"smid",
        runes: [0x2223, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"smile",
        runes: [0x2323, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"smt",
        runes: [0x2AAA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"smte",
        runes: [0x2AAC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"smtes",
        runes: [0x2AAC, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"softcy",
        runes: [0x044C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sol",
        runes: [0x002F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"solb",
        runes: [0x29C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"solbar",
        runes: [0x233F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sopf",
        runes: [0x1D564, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"spades",
        runes: [0x2660, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"spadesuit",
        runes: [0x2660, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"spar",
        runes: [0x2225, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqcap",
        runes: [0x2293, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqcaps",
        runes: [0x2293, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"sqcup",
        runes: [0x2294, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqcups",
        runes: [0x2294, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"sqsub",
        runes: [0x228F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqsube",
        runes: [0x2291, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqsubset",
        runes: [0x228F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqsubseteq",
        runes: [0x2291, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqsup",
        runes: [0x2290, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqsupe",
        runes: [0x2292, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqsupset",
        runes: [0x2290, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sqsupseteq",
        runes: [0x2292, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"squ",
        runes: [0x25A1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"square",
        runes: [0x25A1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"squarf",
        runes: [0x25AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"squb",
        runes: [0x29C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"squerr",
        runes: [0x29EE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"squf",
        runes: [0x25AA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"squferr",
        runes: [0x29EF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"srarr",
        runes: [0x2192, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sscr",
        runes: [0x1D4C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ssetmn",
        runes: [0x2216, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ssmile",
        runes: [0x2323, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sstarf",
        runes: [0x22C6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"star",
        runes: [0x2606, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"starf",
        runes: [0x2605, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"stigma",
        runes: [0x03DA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"straightepsilon",
        runes: [0x03F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"straightphi",
        runes: [0x03D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"strns",
        runes: [0x00AF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sub",
        runes: [0x2282, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subE",
        runes: [0x2AC5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subdot",
        runes: [0x2ABD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sube",
        runes: [0x2286, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subedot",
        runes: [0x2AC3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"submult",
        runes: [0x2AC1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subnE",
        runes: [0x2ACB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subne",
        runes: [0x228A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subplus",
        runes: [0x2ABF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subrarr",
        runes: [0x2979, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subset",
        runes: [0x2282, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subseteq",
        runes: [0x2286, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subseteqq",
        runes: [0x2AC5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subsetneq",
        runes: [0x228A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subsetneqq",
        runes: [0x2ACB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subsim",
        runes: [0x2AC7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subsub",
        runes: [0x2AD5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"subsup",
        runes: [0x2AD3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"succ",
        runes: [0x227B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"succapprox",
        runes: [0x2AB8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"succcurlyeq",
        runes: [0x227D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"succeq",
        runes: [0x2AB0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"succnapprox",
        runes: [0x2ABA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"succneqq",
        runes: [0x2AB6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"succnsim",
        runes: [0x22E9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"succsim",
        runes: [0x227F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sum",
        runes: [0x2211, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sumint",
        runes: [0x2A0B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sung",
        runes: [0x266A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sup",
        runes: [0x2283, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sup1",
        runes: [0x00B9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sup2",
        runes: [0x00B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"sup3",
        runes: [0x00B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supE",
        runes: [0x2AC6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supdot",
        runes: [0x2ABE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supdsub",
        runes: [0x2AD8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supe",
        runes: [0x2287, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supedot",
        runes: [0x2AC4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"suphsol",
        runes: [0x27C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"suphsub",
        runes: [0x2AD7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"suplarr",
        runes: [0x297B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supmult",
        runes: [0x2AC2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supnE",
        runes: [0x2ACC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supne",
        runes: [0x228B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supplus",
        runes: [0x2AC0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supset",
        runes: [0x2283, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supseteq",
        runes: [0x2287, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supseteqq",
        runes: [0x2AC6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supsetneq",
        runes: [0x228B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supsetneqq",
        runes: [0x2ACC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supsim",
        runes: [0x2AC8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supsub",
        runes: [0x2AD4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"supsup",
        runes: [0x2AD6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"swArr",
        runes: [0x21D9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"swarhk",
        runes: [0x2926, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"swarr",
        runes: [0x2199, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"swarrow",
        runes: [0x2199, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"swnwar",
        runes: [0x292A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"szlig",
        runes: [0x00DF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"target",
        runes: [0x2316, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tau",
        runes: [0x03C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tbrk",
        runes: [0x23B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tcaron",
        runes: [0x0165, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tcedil",
        runes: [0x0163, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tcy",
        runes: [0x0442, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tdot",
        runes: [0x20DB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"telrec",
        runes: [0x2315, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tfr",
        runes: [0x1D531, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tgr",
        runes: [0x03C4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"there4",
        runes: [0x2234, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"therefore",
        runes: [0x2234, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thermod",
        runes: [0x29E7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"theta",
        runes: [0x03B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thetas",
        runes: [0x03B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thetasym",
        runes: [0x03D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thetav",
        runes: [0x03D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thgr",
        runes: [0x03B8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thickapprox",
        runes: [0x2248, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thicksim",
        runes: [0x223C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thinsp",
        runes: [0x2009, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thkap",
        runes: [0x2248, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thksim",
        runes: [0x223C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"thorn",
        runes: [0x00FE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tilde",
        runes: [0x02DC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"timeint",
        runes: [0x2A18, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"times",
        runes: [0x00D7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"timesb",
        runes: [0x22A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"timesbar",
        runes: [0x2A31, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"timesd",
        runes: [0x2A30, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tint",
        runes: [0x222D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"toea",
        runes: [0x2928, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"top",
        runes: [0x22A4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"topbot",
        runes: [0x2336, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"topcir",
        runes: [0x2AF1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"topf",
        runes: [0x1D565, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"topfork",
        runes: [0x2ADA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tosa",
        runes: [0x2929, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tprime",
        runes: [0x2034, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"trade",
        runes: [0x2122, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"triS",
        runes: [0x29CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"triangle",
        runes: [0x25B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"triangledown",
        runes: [0x25BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"triangleleft",
        runes: [0x25C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"trianglelefteq",
        runes: [0x22B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"triangleq",
        runes: [0x225C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"triangleright",
        runes: [0x25B9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"trianglerighteq",
        runes: [0x22B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tribar",
        runes: [0x29CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tridot",
        runes: [0x25EC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tridoto",
        runes: [0x29CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"trie",
        runes: [0x225C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"triminus",
        runes: [0x2A3A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"triplus",
        runes: [0x2A39, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"trisb",
        runes: [0x29CD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tritime",
        runes: [0x2A3B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"trpezium",
        runes: [0x23E2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tscr",
        runes: [0x1D4C9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tscy",
        runes: [0x0446, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tshcy",
        runes: [0x045B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tstrok",
        runes: [0x0167, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"tverbar",
        runes: [0x2980, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"twixt",
        runes: [0x226C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"twoheadleftarrow",
        runes: [0x219E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"twoheadrightarrow",
        runes: [0x21A0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uAarr",
        runes: [0x290A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uArr",
        runes: [0x21D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uHar",
        runes: [0x2963, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uacgr",
        runes: [0x03CD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uacute",
        runes: [0x00FA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uarr",
        runes: [0x2191, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uarr2",
        runes: [0x21C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uarrb",
        runes: [0x2912, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uarrln",
        runes: [0x2909, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ubrcy",
        runes: [0x045E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ubreve",
        runes: [0x016D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ucirc",
        runes: [0x00FB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ucy",
        runes: [0x0443, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"udarr",
        runes: [0x21C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"udblac",
        runes: [0x0171, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"udhar",
        runes: [0x296E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"udiagr",
        runes: [0x03B0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"udigr",
        runes: [0x03CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"udrbrk",
        runes: [0x23B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"udrcub",
        runes: [0x23DF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"udrpar",
        runes: [0x23DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ufisht",
        runes: [0x297E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ufr",
        runes: [0x1D532, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ugr",
        runes: [0x03C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ugrave",
        runes: [0x00F9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uharl",
        runes: [0x21BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uharr",
        runes: [0x21BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uhblk",
        runes: [0x2580, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ulcorn",
        runes: [0x231C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ulcorner",
        runes: [0x231C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ulcrop",
        runes: [0x230F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uldlshar",
        runes: [0x2951, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ulharb",
        runes: [0x2958, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ultri",
        runes: [0x25F8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"umacr",
        runes: [0x016B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uml",
        runes: [0x00A8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uogon",
        runes: [0x0173, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uopf",
        runes: [0x1D566, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uparrow",
        runes: [0x2191, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"updownarrow",
        runes: [0x2195, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"upharpoonleft",
        runes: [0x21BF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"upharpoonright",
        runes: [0x21BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"upint",
        runes: [0x2A1B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uplus",
        runes: [0x228E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"upsi",
        runes: [0x03C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"upsih",
        runes: [0x03D2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"upsilon",
        runes: [0x03C5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"upuparrows",
        runes: [0x21C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"urcorn",
        runes: [0x231D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"urcorner",
        runes: [0x231D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"urcrop",
        runes: [0x230E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"urdrshar",
        runes: [0x294F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"urharb",
        runes: [0x2954, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uring",
        runes: [0x016F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"urtri",
        runes: [0x25F9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"urtrif",
        runes: [0x25E5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uscr",
        runes: [0x1D4CA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"utdot",
        runes: [0x22F0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"utilde",
        runes: [0x0169, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"utri",
        runes: [0x25B5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"utrif",
        runes: [0x25B4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uuarr",
        runes: [0x21C8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uuml",
        runes: [0x00FC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"uwangle",
        runes: [0x29A7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vArr",
        runes: [0x21D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vBar",
        runes: [0x2AE8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vBarv",
        runes: [0x2AE9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vDash",
        runes: [0x22A8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vDdash",
        runes: [0x2AE2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vangrt",
        runes: [0x299C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varepsilon",
        runes: [0x03F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varkappa",
        runes: [0x03F0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varnothing",
        runes: [0x2205, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varphi",
        runes: [0x03D5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varpi",
        runes: [0x03D6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varpropto",
        runes: [0x221D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varr",
        runes: [0x2195, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varrho",
        runes: [0x03F1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varsigma",
        runes: [0x03C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"varsubsetneq",
        runes: [0x228A, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"varsubsetneqq",
        runes: [0x2ACB, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"varsupsetneq",
        runes: [0x228B, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"varsupsetneqq",
        runes: [0x2ACC, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"vartheta",
        runes: [0x03D1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vartriangleleft",
        runes: [0x22B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vartriangleright",
        runes: [0x22B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vbrtri",
        runes: [0x29D0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vcy",
        runes: [0x0432, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vdash",
        runes: [0x22A2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vee",
        runes: [0x2228, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"veeBar",
        runes: [0x2A63, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"veebar",
        runes: [0x22BB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"veeeq",
        runes: [0x225A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vellip",
        runes: [0x22EE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vellip4",
        runes: [0x2999, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vellipv",
        runes: [0x2AF6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"verbar",
        runes: [0x007C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vert",
        runes: [0x007C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vert3",
        runes: [0x2AF4, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vfr",
        runes: [0x1D533, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vldash",
        runes: [0x23A3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vltri",
        runes: [0x22B2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vnsub",
        runes: [0x2282, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"vnsup",
        runes: [0x2283, 0x20D2],
        count: 2,
    },
    Named_Entity {
        name: b"vopf",
        runes: [0x1D567, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vprime",
        runes: [0x2032, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vprop",
        runes: [0x221D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vrtri",
        runes: [0x22B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vscr",
        runes: [0x1D4CB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"vsubnE",
        runes: [0x2ACB, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"vsubne",
        runes: [0x228A, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"vsupnE",
        runes: [0x2ACC, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"vsupne",
        runes: [0x228B, 0xFE00],
        count: 2,
    },
    Named_Entity {
        name: b"vzigzag",
        runes: [0x299A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wcirc",
        runes: [0x0175, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wedbar",
        runes: [0x2A5F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wedge",
        runes: [0x2227, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wedgeq",
        runes: [0x2259, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"weierp",
        runes: [0x2118, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wfr",
        runes: [0x1D534, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wopf",
        runes: [0x1D568, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wp",
        runes: [0x2118, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wr",
        runes: [0x2240, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wreath",
        runes: [0x2240, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"wscr",
        runes: [0x1D4CC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xandand",
        runes: [0x2A07, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xbsol",
        runes: [0x2571, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xcap",
        runes: [0x22C2, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xcirc",
        runes: [0x25EF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xcup",
        runes: [0x22C3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xcupdot",
        runes: [0x2A03, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xdtri",
        runes: [0x25BD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xfr",
        runes: [0x1D535, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xgr",
        runes: [0x03BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xhArr",
        runes: [0x27FA, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xharr",
        runes: [0x27F7, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xi",
        runes: [0x03BE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xlArr",
        runes: [0x27F8, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xlarr",
        runes: [0x27F5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xmap",
        runes: [0x27FC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xnis",
        runes: [0x22FB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xodot",
        runes: [0x2A00, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xopf",
        runes: [0x1D569, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xoplus",
        runes: [0x2A01, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xoror",
        runes: [0x2A08, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xotime",
        runes: [0x2A02, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xrArr",
        runes: [0x27F9, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xrarr",
        runes: [0x27F6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xscr",
        runes: [0x1D4CD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xsol",
        runes: [0x2572, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xsqcap",
        runes: [0x2A05, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xsqcup",
        runes: [0x2A06, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xsqu",
        runes: [0x25FB, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xsquf",
        runes: [0x25FC, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xtimes",
        runes: [0x2A09, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xuplus",
        runes: [0x2A04, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xutri",
        runes: [0x25B3, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xvee",
        runes: [0x22C1, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"xwedge",
        runes: [0x22C0, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"yacute",
        runes: [0x00FD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"yacy",
        runes: [0x044F, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ycirc",
        runes: [0x0177, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"ycy",
        runes: [0x044B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"yen",
        runes: [0x00A5, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"yfr",
        runes: [0x1D536, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"yicy",
        runes: [0x0457, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"yopf",
        runes: [0x1D56A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"yscr",
        runes: [0x1D4CE, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"yucy",
        runes: [0x044E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"yuml",
        runes: [0x00FF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zacute",
        runes: [0x017A, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zcaron",
        runes: [0x017E, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zcy",
        runes: [0x0437, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zdot",
        runes: [0x017C, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zeetrf",
        runes: [0x2128, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zeta",
        runes: [0x03B6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zfr",
        runes: [0x1D537, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zgr",
        runes: [0x03B6, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zhcy",
        runes: [0x0436, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zigrarr",
        runes: [0x21DD, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zopf",
        runes: [0x1D56B, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zscr",
        runes: [0x1D4CF, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zwj",
        runes: [0x200D, 0x0000],
        count: 1,
    },
    Named_Entity {
        name: b"zwnj",
        runes: [0x200C, 0x0000],
        count: 1,
    },
];

/// Looks up an entity name in the generated XML/HTML table.
pub fn named_xml_entity_to_rune(name: &[u8]) -> ([i32; 2], usize, bool) {
    // Early out if the name is too short or too long.
    let mut minimum: usize = 1;
    if XML_NAME_TO_RUNE_MIN_LENGTH > minimum {
        minimum = XML_NAME_TO_RUNE_MIN_LENGTH;
    }
    if name.len() < minimum || name.len() > XML_NAME_TO_RUNE_MAX_LENGTH {
        return ([0, 0], 0, false);
    }

    let mut low: usize = 0;
    let mut high: usize = NAMED_XML_ENTITIES.len();
    while low < high {
        let mid: usize = low + (high - low) / 2;
        let entry = &NAMED_XML_ENTITIES[mid];
        if entry.name == name {
            return (entry.runes, entry.count, true);
        }
        if entry.name < name {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    return ([0, 0], 0, false);
}

/// The HTML5 legacy entity names that may appear without a trailing `;`.
static HTML5_LEGACY_ENTITY_NAMES: [&[u8]; 106] = [
    b"AElig", b"AMP", b"Aacute", b"Acirc", b"Agrave", b"Aring", b"Atilde", b"Auml", b"COPY",
    b"Ccedil", b"ETH", b"Eacute", b"Ecirc", b"Egrave", b"Euml", b"GT", b"Iacute", b"Icirc",
    b"Igrave", b"Iuml", b"LT", b"Ntilde", b"Oacute", b"Ocirc", b"Ograve", b"Oslash", b"Otilde",
    b"Ouml", b"QUOT", b"REG", b"THORN", b"Uacute", b"Ucirc", b"Ugrave", b"Uuml", b"Yacute",
    b"aacute", b"acirc", b"acute", b"aelig", b"agrave", b"amp", b"aring", b"atilde", b"auml",
    b"brvbar", b"ccedil", b"cedil", b"cent", b"copy", b"curren", b"deg", b"divide", b"eacute",
    b"ecirc", b"egrave", b"eth", b"euml", b"frac12", b"frac14", b"frac34", b"gt", b"iacute",
    b"icirc", b"iexcl", b"igrave", b"iquest", b"iuml", b"laquo", b"lt", b"macr", b"micro",
    b"middot", b"nbsp", b"not", b"ntilde", b"oacute", b"ocirc", b"ograve", b"ordf", b"ordm",
    b"oslash", b"otilde", b"ouml", b"para", b"plusmn", b"pound", b"quot", b"raquo", b"reg",
    b"sect", b"shy", b"sup1", b"sup2", b"sup3", b"szlig", b"thorn", b"times", b"uacute", b"ucirc",
    b"ugrave", b"uml", b"uuml", b"yacute", b"yen", b"yuml",
];

/// Names that are in `unicode.xml` but not in the HTML5 entity table.
static NON_HTML5_ENTITY_NAMES: [&[u8]; 283] = [
    b"Aacgr",
    b"Agr",
    b"Ast",
    b"Barint",
    b"Barwedl",
    b"Bgr",
    b"Bvert",
    b"Dgr",
    b"EEacgr",
    b"EEgr",
    b"Eacgr",
    b"Egr",
    b"Game",
    b"Ggr",
    b"Iacgr",
    b"Idigr",
    b"Igr",
    b"KHgr",
    b"Kgr",
    b"Lgr",
    b"Ltbar",
    b"Mapfrom",
    b"Mapto",
    b"Mgr",
    b"Ngr",
    b"OHacgr",
    b"OHgr",
    b"Oacgr",
    b"Ogr",
    b"PHgr",
    b"PSgr",
    b"Pgr",
    b"Rgr",
    b"Sgr",
    b"THgr",
    b"Tgr",
    b"Thetav",
    b"Uacgr",
    b"Udigr",
    b"Ugr",
    b"Xgr",
    b"Zgr",
    b"aacgr",
    b"actuary",
    b"agr",
    b"ang90",
    b"angdnl",
    b"angdnr",
    b"angles",
    b"angupl",
    b"arrllsr",
    b"arrlrsl",
    b"arrsrll",
    b"astb",
    b"b.Delta",
    b"b.Gamma",
    b"b.Gammad",
    b"b.Lambda",
    b"b.Omega",
    b"b.Phi",
    b"b.Pi",
    b"b.Psi",
    b"b.Sigma",
    b"b.Theta",
    b"b.Upsi",
    b"b.Xi",
    b"b.alpha",
    b"b.beta",
    b"b.chi",
    b"b.delta",
    b"b.epsi",
    b"b.epsiv",
    b"b.eta",
    b"b.gamma",
    b"b.gammad",
    b"b.iota",
    b"b.kappa",
    b"b.kappav",
    b"b.lambda",
    b"b.mu",
    b"b.nu",
    b"b.omega",
    b"b.phi",
    b"b.phiv",
    b"b.pi",
    b"b.piv",
    b"b.psi",
    b"b.rho",
    b"b.rhov",
    b"b.sigma",
    b"b.sigmav",
    b"b.tau",
    b"b.thetas",
    b"b.thetav",
    b"b.upsi",
    b"b.xi",
    b"b.zeta",
    b"barV",
    b"bdlhar",
    b"bdrhar",
    b"bgr",
    b"bldhar",
    b"bluhar",
    b"brdhar",
    b"bruhar",
    b"btimes",
    b"bulhar",
    b"burhar",
    b"capint",
    b"cirb",
    b"cirdarr",
    b"cirerr",
    b"cirfdarr",
    b"cirferr",
    b"closur",
    b"cupint",
    b"cupre",
    b"dAarr",
    b"dalembrt",
    b"darr2",
    b"darrb",
    b"darrln",
    b"dashV",
    b"dgr",
    b"diamdarr",
    b"diamerr",
    b"diamerrf",
    b"dlarr",
    b"dlharb",
    b"drarr",
    b"drharb",
    b"dtrilf",
    b"dtrirf",
    b"dumap",
    b"eacgr",
    b"eeacgr",
    b"eegr",
    b"egr",
    b"epsis",
    b"eqeq",
    b"fbowtie",
    b"fdiag",
    b"fdiordi",
    b"fdonearr",
    b"fhrglass",
    b"gcedil",
    b"ggr",
    b"gsdot",
    b"gtrpar",
    b"hrglass",
    b"htimes",
    b"iacgr",
    b"idiagr",
    b"idigr",
    b"igr",
    b"iprodr",
    b"isinvb",
    b"jnodot",
    b"kgr",
    b"khgr",
    b"koppa",
    b"larr2",
    b"ldharb",
    b"ldot",
    b"ldrdshar",
    b"lfbowtie",
    b"lftimes",
    b"lgr",
    b"lltrif",
    b"locub",
    b"lowint",
    b"lpargt",
    b"lrarr2",
    b"lrhar2",
    b"ltrivb",
    b"luharb",
    b"lurushar",
    b"mgr",
    b"neonwarr",
    b"neosearr",
    b"neswsarr",
    b"ngr",
    b"nltrivb",
    b"nprsim",
    b"nsGt",
    b"nsLt",
    b"nscsim",
    b"nsqsub",
    b"nsqsup",
    b"nvbrtri",
    b"nwonearr",
    b"nwsesarr",
    b"oacgr",
    b"obsol",
    b"ogr",
    b"ohacgr",
    b"ohgr",
    b"opfgamma",
    b"opfpi",
    b"opfsum",
    b"ovrbrk",
    b"ovrcub",
    b"ovrpar",
    b"oxuarr",
    b"pgr",
    b"phgr",
    b"phis",
    b"plustrif",
    b"psgr",
    b"rarr2",
    b"rarr3",
    b"rarrx",
    b"rdharb",
    b"rdiag",
    b"rdiofdi",
    b"rdosearr",
    b"rfbowtie",
    b"rftimes",
    b"rgr",
    b"rimply",
    b"rlarr2",
    b"rlhar2",
    b"rocub",
    b"rsolbar",
    b"ruharb",
    b"samalg",
    b"sampi",
    b"sbsol",
    b"seonearr",
    b"sfgr",
    b"sgr",
    b"shuffle",
    b"slint",
    b"squb",
    b"squerr",
    b"squferr",
    b"stigma",
    b"sumint",
    b"tgr",
    b"thermod",
    b"thetas",
    b"thgr",
    b"timeint",
    b"triS",
    b"tribar",
    b"tridoto",
    b"tverbar",
    b"uAarr",
    b"uacgr",
    b"uarr2",
    b"uarrb",
    b"uarrln",
    b"udiagr",
    b"udigr",
    b"udrbrk",
    b"udrcub",
    b"udrpar",
    b"ugr",
    b"uldlshar",
    b"ulharb",
    b"upint",
    b"urdrshar",
    b"urharb",
    b"urtrif",
    b"vDdash",
    b"vbrtri",
    b"veeBar",
    b"vellip4",
    b"vellipv",
    b"vert3",
    b"vldash",
    b"vprime",
    b"xandand",
    b"xbsol",
    b"xcupdot",
    b"xgr",
    b"xoror",
    b"xsol",
    b"xsqcap",
    b"xsqu",
    b"xsquf",
    b"xtimes",
    b"zgr",
];

/// Reports whether a byte slice is present in a sorted name table.
fn sorted_name_contains(table: &[&[u8]], name: &[u8]) -> bool {
    let mut low: usize = 0;
    let mut high: usize = table.len();
    while low < high {
        let mid: usize = low + (high - low) / 2;
        if table[mid] == name {
            return true;
        }
        if table[mid] < name {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    return false;
}

/// Reports whether `name` is an HTML5 legacy entity that may omit its trailing semicolon.
pub(crate) fn is_html5_legacy_entity_name(name: &[u8]) -> bool {
    return sorted_name_contains(&HTML5_LEGACY_ENTITY_NAMES, name);
}

/// Reports whether `name` is an ISO/XML name that HTML5 does not define, so the full-name semicolon path in `unescape_entity` must skip it.
pub(crate) fn is_non_html5_entity_name(name: &[u8]) -> bool {
    return sorted_name_contains(&NON_HTML5_ENTITY_NAMES, name);
}
