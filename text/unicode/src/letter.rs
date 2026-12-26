//! Unicode constants, case mapping, and character-property predicates.

use crate::generated::{
    extra_digits_ranges, ll_ranges, lm_ranges, lo_ranges, lt_ranges, lu_ranges, mc_ranges,
    me_ranges, mn_ranges, nd_ranges, nl_ranges, no_ranges, other_lowercase_ranges,
    other_uppercase_ranges, pc_ranges, pd_ranges, pe_ranges, pf_ranges, pi_ranges, po_ranges,
    ps_ranges, sc_ranges, sk_ranges, sm_ranges, so_ranges, to_lower_ranges, to_lower_singlets,
    to_title_ranges, to_title_singlets, to_upper_ranges, to_upper_singlets, zs_ranges,
};
use crate::inrange::in_range;
use crate::tables::{
    char_properties, emoji_extended_pictographic_ranges, grapheme_extend_ranges,
    hangul_syllable_lv_singlets, hangul_syllable_lvt_ranges, indic_conjunct_break_consonant_ranges,
    indic_conjunct_break_extend_ranges, nonspacing_mark_ranges, normalized_east_asian_width_ranges,
    pC, pLmask, pN, pP, pS, pg, pp, space_ranges, spacing_mark_ranges,
};

///
pub type rune = i32;

/// The Unicode replacement character (`U+FFFD`), and the error rune.
pub const RUNE_ERROR: rune = 0xFFFD;
/// Maximum valid Unicode code point (`U+10FFFF`).
pub const MAX_RUNE: rune = 0x10FFFF;
/// The replacement character used to represent an invalid code point.
pub const REPLACEMENT_CHAR: rune = 0xFFFD;
/// Maximum ASCII value (`U+007F`).
pub const MAX_ASCII: rune = 0x007F;
/// Maximum Latin-1 value (`U+00FF`).
pub const MAX_LATIN1: rune = 0x00FF;
/// Zero width space (`U+200B`).
pub const ZERO_WIDTH_SPACE: rune = 0x200B;
/// Zero width non-joiner (`U+200C`).
pub const ZERO_WIDTH_NON_JOINER: rune = 0x200C;
/// Zero width joiner (`U+200D`).
pub const ZERO_WIDTH_JOINER: rune = 0x200D;
/// Word joiner (`U+2060`).
pub const WORD_JOINER: rune = 0x2060;

/// Binary searches a sorted table of records with the given `stride`.
/// `length` is the number of records (not values) and `stride` is the number of values per record. Returns the index of the last record whose key is `<= c`, or `-1` if no key satisfies that condition.
pub fn binary_search<T: PartialOrd + Copy>(
    c: T,
    table: &[T],
    length: isize,
    stride: isize,
) -> isize {
    if length < 0 || stride < 0 {
        panic!("binary_search length and stride must be non-negative");
    }
    let needed = length * stride;
    if needed > table.len() as isize {
        panic!("binary_search table bounds out of range");
    }

    let mut n = length;
    let mut t: isize = 0;
    while n > 1 {
        let m = n / 2;
        let p = t + m * stride;
        if c >= table[p as usize] {
            t = p;
            n -= m;
        } else {
            n = m;
        }
    }
    if n != 0 && c >= table[t as usize] {
        return t;
    }
    return -1;
}

/// Maps a rune to its simple single-code-point lowercase form.
/// Runes without a mapping are returned unchanged.
pub fn to_lower(r: rune) -> rune {
    let c = r;
    let mut p = binary_search(c, &to_lower_ranges, to_lower_ranges.len() as isize / 3, 3);
    if p >= 0 && to_lower_ranges[p as usize] <= c && c <= to_lower_ranges[(p + 1) as usize] {
        return (c + to_lower_ranges[(p + 2) as usize]) as rune;
    }
    p = binary_search(
        c,
        &to_lower_singlets,
        to_lower_singlets.len() as isize / 2,
        2,
    );
    if p >= 0 && c == to_lower_singlets[p as usize] {
        return (c + to_lower_singlets[(p + 1) as usize]) as rune;
    }
    return c as rune;
}

/// Maps a rune to its simple single-code-point uppercase form.
/// Runes without a mapping are returned unchanged.
pub fn to_upper(r: rune) -> rune {
    let c = r;
    let mut p = binary_search(c, &to_upper_ranges, to_upper_ranges.len() as isize / 3, 3);
    if p >= 0 && to_upper_ranges[p as usize] <= c && c <= to_upper_ranges[(p + 1) as usize] {
        return (c + to_upper_ranges[(p + 2) as usize]) as rune;
    }
    p = binary_search(
        c,
        &to_upper_singlets,
        to_upper_singlets.len() as isize / 2,
        2,
    );
    if p >= 0 && c == to_upper_singlets[p as usize] {
        return (c + to_upper_singlets[(p + 1) as usize]) as rune;
    }
    return c as rune;
}

/// Maps a rune to its simple single-code-point titlecase form.
/// The titlecase tables only hold runes whose titlecase differs from their uppercase form; all other runes fall back to [`to_upper`].
pub fn to_title(r: rune) -> rune {
    let c = r;
    let mut p = binary_search(c, &to_title_ranges, to_title_ranges.len() as isize / 3, 3);
    if p >= 0 && to_title_ranges[p as usize] <= c && c <= to_title_ranges[(p + 1) as usize] {
        return (c + to_title_ranges[(p + 2) as usize]) as rune;
    }
    p = binary_search(
        c,
        &to_title_singlets,
        to_title_singlets.len() as isize / 2,
        2,
    );
    if p >= 0 && c == to_title_singlets[p as usize] {
        return (c + to_title_singlets[(p + 1) as usize]) as rune;
    }
    // The titlecase tables only hold the runes whose titlecase differs from their uppercase.
    return to_upper(r);
}

/// Reports whether `r` is a lowercase letter (`Ll` or `Other_Lowercase`).
pub fn is_lower(r: rune) -> bool {
    if r <= MAX_ASCII {
        return (r as u32).wrapping_sub(0x61) < 26;
    }
    return in_range(r, &ll_ranges) || in_range(r, &other_lowercase_ranges);
}

/// Reports whether `r` is an uppercase letter (`Lu` or `Other_Uppercase`).
pub fn is_upper(r: rune) -> bool {
    if r <= MAX_ASCII {
        return (r as u32).wrapping_sub(0x41) < 26;
    }
    return in_range(r, &lu_ranges) || in_range(r, &other_uppercase_ranges);
}

/// Alias for [`is_letter`].
pub fn is_alpha(r: rune) -> bool {
    return is_letter(r);
}

/// Reports whether `r` is a letter (general category `L`).
/// In practice this covers `Ll`, `Lm`, `Lo`, `Lt`, and `Lu`. Returns `true` when `r` is a letter and `false` otherwise.
pub fn is_letter(r: rune) -> bool {
    if (r as u32) <= (MAX_LATIN1 as u32) {
        return char_properties[r as usize] & pLmask != 0;
    }
    if is_upper(r) || is_lower(r) {
        return true;
    }

    let ll_lu = in_range(r, &ll_ranges) || in_range(r, &lu_ranges);

    return ll_lu || in_range(r, &lo_ranges) || in_range(r, &lt_ranges) || in_range(r, &lm_ranges);
}

/// Reports whether `r` is both uppercase and lowercase.
pub fn is_title(r: rune) -> bool {
    return is_upper(r) && is_lower(r);
}

/// Reports whether `r` is in Unicode general category `Nd`.
pub fn is_decimal(r: rune) -> bool {
    return in_range(r, &nd_ranges);
}

/// Reports whether `r` is a digit (`Numeric_Type` of `Digit` or `Decimal`).
pub fn is_digit(r: rune) -> bool {
    if r <= MAX_LATIN1 {
        return (0x30..=0x39).contains(&r) || r == 0x00B9 || (0x00B2..=0x00B3).contains(&r);
    }

    if in_range(r, &nd_ranges) {
        return true;
    }

    if in_range(r, &extra_digits_ranges) {
        return true;
    }

    return false;
}

/// Alias for [`is_space`].
pub fn is_white_space(r: rune) -> bool {
    return is_space(r);
}

/// Reports whether `r` is a whitespace character.
/// Latin-1 whitespace is checked directly, then the compressed space range table is searched.
pub fn is_space(r: rune) -> bool {
    if (r as u32) <= (MAX_LATIN1 as u32) {
        match r {
            0x09 | 0x0A | 0x0B | 0x0C | 0x0D | 0x20 | 0x85 | 0xA0 => return true,
            _ => return false,
        }
    }
    let c = r;
    let p = binary_search(c, &space_ranges, space_ranges.len() as isize / 2, 2);
    if p >= 0 && space_ranges[p as usize] <= c && c <= space_ranges[(p + 1) as usize] {
        return true;
    }
    return false;
}

/// Reports whether `r` is in one of the Unicode combining-diacritical blocks.
pub fn is_combining(r: rune) -> bool {
    let c = r;

    return c >= 0x0300
        && (c <= 0x036F
            || (0x1AB0..=0x1AFF).contains(&c)
            || (0x1DC0..=0x1DFF).contains(&c)
            || (0x20D0..=0x20FF).contains(&c)
            || (0xFE20..=0xFE2F).contains(&c));
}

/// Reports whether `r` is a graphical character.
/// Graphical characters are letters, numbers, punctuation, symbols, space separators, and marks.
pub fn is_graphic(r: rune) -> bool {
    if (r as u32) <= (MAX_LATIN1 as u32) {
        return char_properties[r as usize] & pg != 0;
    }

    if is_letter(r) || is_number(r) || is_punct(r) || is_symbol(r) || in_range(r, &zs_ranges) {
        return true;
    }

    if in_range(r, &mc_ranges) || in_range(r, &me_ranges) || in_range(r, &mn_ranges) {
        return true;
    }

    return false;
}

/// Reports whether `r` is reasonably likely to have a printable representation.
/// This returns `true` for letters, numbers, punctuation, symbols, and the ASCII space `0x20`. All marks (including combining characters) and separators (including line, paragraph, and non-ASCII space separators) are omitted. This is a practical classification for text output, not a guarantee that every font or editor renders the character visibly.
pub fn is_print(r: rune) -> bool {
    if (r as u32) <= (MAX_LATIN1 as u32) {
        return char_properties[r as usize] & pp != 0;
    }

    if is_letter(r) || is_number(r) || is_punct(r) || is_symbol(r) {
        return true;
    }

    return false;
}

/// Alias for [`is_print`].
pub fn is_printable(r: rune) -> bool {
    return is_print(r);
}

///
pub fn is_control(r: rune) -> bool {
    if (r as u32) <= (MAX_LATIN1 as u32) {
        return char_properties[r as usize] & pC != 0;
    }
    return false;
}

/// Reports whether `r` is a number (`Nd`, `Nl`, or `No`).
pub fn is_number(r: rune) -> bool {
    if (r as u32) <= (MAX_LATIN1 as u32) {
        return char_properties[r as usize] & pN != 0;
    }

    return in_range(r, &nd_ranges) || in_range(r, &nl_ranges) || in_range(r, &no_ranges);
}

/// Reports whether `r` is punctuation (`Pc`, `Pd`, `Pe`, `Pf`, `Pi`, `Po`, or `Ps`).
pub fn is_punct(r: rune) -> bool {
    if (r as u32) <= (MAX_LATIN1 as u32) {
        return char_properties[r as usize] & pP != 0;
    }

    if in_range(r, &pc_ranges) || in_range(r, &pd_ranges) || in_range(r, &pe_ranges) {
        return true;
    }

    if in_range(r, &pf_ranges) || in_range(r, &pi_ranges) || in_range(r, &po_ranges) {
        return true;
    }

    return in_range(r, &ps_ranges);
}

/// Reports whether `r` is a symbol (`Sc`, `Sm`, `So`, or `Sk`).
pub fn is_symbol(r: rune) -> bool {
    if (r as u32) <= (MAX_LATIN1 as u32) {
        return char_properties[r as usize] & pS != 0;
    }

    let s = in_range(r, &sc_ranges) || in_range(r, &sm_ranges);

    if s || in_range(r, &so_ranges) || in_range(r, &sk_ranges) {
        return true;
    }

    return false;
}

/// Reports whether `r` has the `Emoji_Modifier` property (`U+1F3FB..=U+1F3FF`).
/// The property predicates below are accurate as of Unicode 15.1.0.
pub fn is_emoji_modifier(r: rune) -> bool {
    return (0x1F3FB..=0x1F3FF).contains(&r);
}

/// Reports whether `r` is a regional indicator symbol (`U+1F1E6..=U+1F1FF`).
pub fn is_regional_indicator(r: rune) -> bool {
    return (0x1F1E6..=0x1F1FF).contains(&r);
}

/// Reports whether `r` is an enclosing mark (general category `Me`).
pub fn is_enclosing_mark(r: rune) -> bool {
    match r {
        0x0488 | 0x0489 | 0x1ABE | 0x20DD..=0x20E0 | 0x20E2..=0x20E4 | 0xA670..=0xA672 => {
            return true;
        }
        _ => return false,
    }
}

/// Reports whether `r` has the `Prepended_Concatenation_Mark` property.
pub fn is_prepended_concatenation_mark(r: rune) -> bool {
    match r {
        0x00600..=0x00605 | 0x006DD | 0x0070F | 0x00890..=0x00891 | 0x008E2 | 0x110BD | 0x110CD => {
            return true
        }
        _ => return false,
    }
}

/// Reports whether `r` is a spacing mark (general category `Mc`).
pub fn is_spacing_mark(r: rune) -> bool {
    let c = r;
    let p = binary_search(
        c,
        &spacing_mark_ranges,
        spacing_mark_ranges.len() as isize / 2,
        2,
    );
    if p >= 0 && spacing_mark_ranges[p as usize] <= c && c <= spacing_mark_ranges[(p + 1) as usize]
    {
        return true;
    }
    return false;
}

/// Reports whether `r` is a nonspacing mark (general category `Mn`).
pub fn is_nonspacing_mark(r: rune) -> bool {
    let c = r;
    let p = binary_search(
        c,
        &nonspacing_mark_ranges,
        nonspacing_mark_ranges.len() as isize / 2,
        2,
    );
    if p >= 0
        && nonspacing_mark_ranges[p as usize] <= c
        && c <= nonspacing_mark_ranges[(p + 1) as usize]
    {
        return true;
    }
    return false;
}

/// Reports whether `r` has the `Extended_Pictographic` property.
pub fn is_emoji_extended_pictographic(r: rune) -> bool {
    let c = r;
    let p = binary_search(
        c,
        &emoji_extended_pictographic_ranges,
        emoji_extended_pictographic_ranges.len() as isize / 2,
        2,
    );
    if p >= 0
        && emoji_extended_pictographic_ranges[p as usize] <= c
        && c <= emoji_extended_pictographic_ranges[(p + 1) as usize]
    {
        return true;
    }
    return false;
}

/// Reports whether `r` has the `Grapheme_Extend` property.
pub fn is_grapheme_extend(r: rune) -> bool {
    let c = r;
    let p = binary_search(
        c,
        &grapheme_extend_ranges,
        grapheme_extend_ranges.len() as isize / 2,
        2,
    );
    if p >= 0
        && grapheme_extend_ranges[p as usize] <= c
        && c <= grapheme_extend_ranges[(p + 1) as usize]
    {
        return true;
    }
    return false;
}

/// Reports whether `r` has `Hangul_Syllable_Type=Leading_Jamo`.
pub fn is_hangul_syllable_leading(r: rune) -> bool {
    return (0x1100..=0x115F).contains(&r) || (0xA960..=0xA97C).contains(&r);
}

/// Reports whether `r` has `Hangul_Syllable_Type=Vowel_Jamo`.
pub fn is_hangul_syllable_vowel(r: rune) -> bool {
    return (0x1160..=0x11A7).contains(&r) || (0xD7B0..=0xD7C6).contains(&r);
}

/// Reports whether `r` has `Hangul_Syllable_Type=Trailing_Jamo`.
pub fn is_hangul_syllable_trailing(r: rune) -> bool {
    return (0x11A8..=0x11FF).contains(&r) || (0xD7CB..=0xD7FB).contains(&r);
}

/// Reports whether `r` has `Hangul_Syllable_Type=LV_Syllable`.
pub fn is_hangul_syllable_lv(r: rune) -> bool {
    let c = r;
    let p = binary_search(
        c,
        &hangul_syllable_lv_singlets,
        hangul_syllable_lv_singlets.len() as isize,
        1,
    );
    if p >= 0 && c == hangul_syllable_lv_singlets[p as usize] {
        return true;
    }
    return false;
}

/// Reports whether `r` has `Hangul_Syllable_Type=LVT_Syllable`.
pub fn is_hangul_syllable_lvt(r: rune) -> bool {
    let c = r;
    let p = binary_search(
        c,
        &hangul_syllable_lvt_ranges,
        hangul_syllable_lvt_ranges.len() as isize / 2,
        2,
    );
    if p >= 0
        && hangul_syllable_lvt_ranges[p as usize] <= c
        && c <= hangul_syllable_lvt_ranges[(p + 1) as usize]
    {
        return true;
    }
    return false;
}

/// Reports whether `r` has `Indic_Syllabic_Category=Consonant_Preceding_Repha`.
pub fn is_indic_consonant_preceding_repha(r: rune) -> bool {
    match r {
        0x00D4E | 0x11941 | 0x11D46 | 0x11F02 => return true,
        _ => return false,
    }
}

/// Reports whether `r` has `Indic_Syllabic_Category=Consonant_Prefixed`.
pub fn is_indic_consonant_prefixed(r: rune) -> bool {
    match r {
        0x111C2..=0x111C3 | 0x1193F | 0x11A3A | 0x11A84..=0x11A89 => return true,
        _ => return false,
    }
}

/// Reports whether `r` has `Indic_Conjunct_Break=Linker`.
pub fn is_indic_conjunct_break_linker(r: rune) -> bool {
    match r {
        0x094D | 0x09CD | 0x0ACD | 0x0B4D | 0x0C4D | 0x0D4D => return true,
        _ => return false,
    }
}

/// Reports whether `r` has `Indic_Conjunct_Break=Consonant`.
pub fn is_indic_conjunct_break_consonant(r: rune) -> bool {
    let c = r;
    let p = binary_search(
        c,
        &indic_conjunct_break_consonant_ranges,
        indic_conjunct_break_consonant_ranges.len() as isize / 2,
        2,
    );
    if p >= 0
        && indic_conjunct_break_consonant_ranges[p as usize] <= c
        && c <= indic_conjunct_break_consonant_ranges[(p + 1) as usize]
    {
        return true;
    }
    return false;
}

/// Reports whether `r` has `Indic_Conjunct_Break=Extend`.
pub fn is_indic_conjunct_break_extend(r: rune) -> bool {
    let c = r;
    let p = binary_search(
        c,
        &indic_conjunct_break_extend_ranges,
        indic_conjunct_break_extend_ranges.len() as isize / 2,
        2,
    );
    if p >= 0
        && indic_conjunct_break_extend_ranges[p as usize] <= c
        && c <= indic_conjunct_break_extend_ranges[(p + 1) as usize]
    {
        return true;
    }
    return false;
}

/// Reports whether `r` belongs to the grapheme-cluster `Prepend` class.
/// From Unicode TR 29 Revision 43: `Indic_Syllabic_Category = Consonant_Preceding_Repha`, or `Indic_Syllabic_Category = Consonant_Prefixed`, or `Prepended_Concatenation_Mark = Yes`.
pub fn is_gcb_prepend_class(r: rune) -> bool {
    return is_indic_consonant_preceding_repha(r)
        || is_indic_consonant_prefixed(r)
        || is_prepended_concatenation_mark(r);
}

/// Reports whether `r` belongs to the grapheme-cluster `Extend` class.
/// From Unicode TR 29 Revision 43, this is `Grapheme_Extend = Yes` or `Emoji_Modifier = Yes`. It includes nonspacing marks, enclosing marks, `U+200C ZERO WIDTH NON-JOINER`, and a few spacing marks needed for canonical equivalence.
pub fn is_gcb_extend_class(r: rune) -> bool {
    return is_grapheme_extend(r) || is_emoji_modifier(r);
}

/// Returns the normalized East Asian display width of `r`.
/// Returns `2` for `East_Asian_Width=F` or `W`, `0` for non-printable or zero-width code points, and `1` otherwise.
pub fn normalized_east_asian_width(r: rune) -> isize {
    // This is a different interpretation of the BOM which occurs in the middle of text.
    let zero_width_no_break_space: rune = 0xFEFF;

    if is_control(r) {
        return 0;
    } else if r <= 0x10FF {
        // Easy early out for low runes.
        return 1;
    }

    if r == zero_width_no_break_space {
        return 0;
    }
    match r {
        0x200B | 0x200C | 0x200D | 0x2060 => return 0,
        _ => {}
    }

    let c = r;
    let p = binary_search(
        c,
        &normalized_east_asian_width_ranges,
        normalized_east_asian_width_ranges.len() as isize / 3,
        3,
    );
    if p >= 0
        && normalized_east_asian_width_ranges[p as usize] <= c
        && c <= normalized_east_asian_width_ranges[(p + 1) as usize]
    {
        return normalized_east_asian_width_ranges[(p + 2) as usize] as isize;
    }
    return 1;
}
