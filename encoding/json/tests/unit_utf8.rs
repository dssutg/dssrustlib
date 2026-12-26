use tinyjson::utf8::{
    decode_rune, is_valid_rune, is_valid_rune_value, len1, rune_isnewline, rune_isspace,
    rune_to_utf16, str_is_ident,
};
#[test]
fn overlong_encodings_decode_to_their_value() {
        // 0xE0 0x80 0x80 is an overlong encoding of U+0000.
    assert_eq!(decode_rune(&[0xe0, 0x80, 0x80], 3), Some('\0'));
        // 0xF0 0x80 0x80 0x80 is an overlong encoding of U+0000.
    assert_eq!(decode_rune(&[0xf0, 0x80, 0x80, 0x80], 4), Some('\0'));
}

#[test]
fn decode_rune_slice_lengths() {
        // the one-byte branch is usable directly
    assert_eq!(decode_rune(&[0x41], 1), Some('A'));
        // any other slice length has no encoding
    assert_eq!(decode_rune(&[1, 2, 3, 4, 5], 5), None);
    assert_eq!(decode_rune(&[], 0), None);
}

#[test]
fn invalid_runes_are_rejected() {
        // 0xED 0xA0 0x80 encodes the surrogate half U+D800.
    assert_eq!(decode_rune(&[0xed, 0xa0, 0x80], 3), None);
    assert!(!is_valid_rune('\u{FFFE}'));
    assert!(!is_valid_rune('\u{FFFF}'));
    assert!(is_valid_rune('\u{10FFFF}'));
    assert!(!is_valid_rune_value(-1));
    assert!(!is_valid_rune_value(0x110000));
}

#[test]
fn utf16_conversion() {
    assert_eq!(rune_to_utf16('a'), vec![0x0061]);
    assert_eq!(rune_to_utf16('\u{1F300}'), vec![0xD83C, 0xDF00]);
}

#[test]
fn space_and_newline_sets() {
    assert!(rune_isspace('\u{200B}')); // zero width space
    assert!(rune_isspace('\u{FEFF}')); // zero width non-breaking space
    assert!(!rune_isspace('x'));
    assert!(rune_isnewline('\u{2028}'));
    assert!(!rune_isnewline('\u{200B}'));
}

#[test]
fn identifiers() {
    assert!(str_is_ident("foo_bar"));
    assert!(!str_is_ident(""));
    assert!(!str_is_ident("9foo"));
    assert!(!str_is_ident("a-b"));
}

#[test]
fn len1_of_lead_bytes() {
    assert_eq!(len1(0x00), 1);
    assert_eq!(len1(0x7f), 1);
    assert_eq!(len1(0xc0), 2);
    assert_eq!(len1(0xe0), 3);
    assert_eq!(len1(0xf0), 4);
    assert_eq!(len1(0x80), 0);
    assert_eq!(len1(0xff), 0);
}
