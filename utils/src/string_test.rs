// Rust port of string_test.rs: 13 tests with the same names, inputs,
// and expected values as the originals. The original `defer delete(...)`
// allocator-tracking assertions are not portable to Rust (ownership frees
// deterministically) and are dropped. The `x, ok := f()` / `ok2`
// redeclaration patterns map onto `let part = ...` / `let part2 = ...`
// shadow-free bindings over `Option`.

use crate::string::{
    capitalize_string, get_split_part, is_ascii_control, split_to_slice, string_collapse_spaces,
    string_contains_fold, string_has_leading_whitespace,
    string_has_only_non_consecutive_ascii_spaces, string_has_prefix_fold, string_has_suffix_fold,
    string_has_trailing_whitespace, string_has_whitespace, string_trim_prefix_fold,
    string_trim_suffix_fold, trim_string_to_rune_count, truncate_string_bytes, uncapitalize_string,
    utf8_to_win1251_soft, win1251_to_string_soft,
};

#[test]
fn test_capitalize_string() {
    let got = capitalize_string("hello");
    assert_eq!(got, "Hello", "got {:?}", got);

    let got2 = capitalize_string("");
    assert_eq!(got2, "", "empty string");
}

#[test]
fn test_uncapitalize_string() {
    let got = uncapitalize_string("Hello");
    assert_eq!(got, "hello", "got {:?}", got);
}

#[test]
fn test_string_whitespace_checks() {
    assert!(string_has_leading_whitespace("  x"), "leading ws");
    assert!(!string_has_leading_whitespace("x "), "no leading ws");
    assert!(!string_has_leading_whitespace(""), "empty");

    assert!(string_has_trailing_whitespace("x "), "trailing ws");
    assert!(!string_has_trailing_whitespace(" x"), "no trailing ws");

    assert!(string_has_whitespace("a b"), "has ws");
    assert!(!string_has_whitespace("ab"), "no ws");
}

#[test]
fn test_string_contains_fold() {
    assert!(
        string_contains_fold("Hello World", "WORLD"),
        "fold contains"
    );
    assert!(string_contains_fold("Hello", ""), "empty substr");
    assert!(!string_contains_fold("hello", "world"), "no match");
}

#[test]
fn test_win1251_round_trip() {
    // UTF-8 "Привет" -> Windows-1251 bytes.
    let got = utf8_to_win1251_soft("Привет");
    let want: [u8; 6] = [0xCF, 0xF0, 0xE8, 0xE2, 0xE5, 0xF2];
    assert_eq!(got, want);

    // ASCII passes through.
    let ascii = utf8_to_win1251_soft("Hello");
    assert_eq!(ascii, [b'H', b'e', b'l', b'l', b'o']);

    // Characters without a mapping are ignored.
    let ignored = utf8_to_win1251_soft("日本語");
    assert!(ignored.is_empty(), "got {:?}", ignored);

    // Round trip.
    let back = win1251_to_string_soft(&got);
    assert_eq!(back, "Привет", "got {:?}", back);

    // NUL-terminated input stops at the first NUL.
    let terminated = win1251_to_string_soft(&[b'A', b'B', 0, 0xCF]);
    assert_eq!(terminated, "AB", "got {:?}", terminated);
}

#[test]
fn test_trim_string_to_rune_count() {
    assert_eq!(
        trim_string_to_rune_count("Привет мир", 4),
        "Прив",
        "rune truncation"
    );
    assert_eq!(
        trim_string_to_rune_count("hello", 10),
        "hello",
        "no truncation"
    );
    assert_eq!(trim_string_to_rune_count("hello", 0), "", "zero limit");
    assert_eq!(trim_string_to_rune_count("hello", -1), "", "negative limit");
}

#[test]
fn test_string_collapse_spaces() {
    let got = string_collapse_spaces("  a  b   c ");
    assert_eq!(got, "a b c", "got {:?}", got);

    // Already clean: no allocation, the original slice is returned.
    let s = "a b c";
    let got2 = string_collapse_spaces(s);
    assert_eq!(got2, "a b c", "got {:?}", got2);
}

#[test]
fn test_string_has_only_non_consecutive_ascii_spaces() {
    assert!(
        string_has_only_non_consecutive_ascii_spaces("a b"),
        "single spaces ok"
    );
    assert!(
        string_has_only_non_consecutive_ascii_spaces("ab"),
        "no whitespace ok"
    );
    assert!(
        !string_has_only_non_consecutive_ascii_spaces("a  b"),
        "consecutive spaces"
    );
    assert!(!string_has_only_non_consecutive_ascii_spaces("a\tb"), "tab");
}

#[test]
fn test_truncate_string_bytes() {
    // "Привет" is 6 bytes: П(2) р(2) и(2) ... 5 bytes cuts inside a rune.
    let got = truncate_string_bytes("Привет", 5);
    assert_eq!(got, "Пр", "got {:?}", got);

    assert_eq!(truncate_string_bytes("hello", 10), "hello", "within limit");
    assert_eq!(truncate_string_bytes("hello", 0), "", "zero limit");
}

#[test]
fn test_is_ascii_control() {
    assert!(is_ascii_control(0x1Fu8), "0x1F is control");
    assert!(is_ascii_control(0x7Fu8), "0x7F is control");
    assert!(!is_ascii_control(b'A'), "'A' is not control");
    assert!(is_ascii_control('\n'), "'\\n' is control");
    assert!(!is_ascii_control('z'), "'z' is not control");
}

#[test]
fn test_split_to_slice() {
    let mut parts: [&str; 3] = ["", "", ""]; // The original: make([]string, 3)
    let n = split_to_slice(&mut parts, "a,b,c,d", ",");
    assert_eq!(n, 4, "n = {}, want 4", n);
    assert!(
        parts[0] == "a" && parts[1] == "b" && parts[2] == "c",
        "parts = {:?}",
        parts
    );
}

#[test]
fn test_get_split_part() {
    let part = get_split_part("a,b,c", ",", 1);
    assert!(part.is_some() && part.unwrap() == "b", "got {:?}", part);

    let part2 = get_split_part("a,b,c", ",", 5);
    assert!(
        part2.is_none() && part2.unwrap_or("") == "",
        "got {:?}",
        part2
    );
}

#[test]
fn test_string_prefix_suffix_fold() {
    assert!(string_has_prefix_fold("HelloWorld", "hello"), "prefix fold");
    assert!(string_has_suffix_fold("HelloWorld", "WORLD"), "suffix fold");

    assert_eq!(
        string_trim_prefix_fold("HelloWorld", "hello"),
        "World",
        "trim prefix fold"
    );
    assert_eq!(
        string_trim_suffix_fold("HelloWorld", "world"),
        "Hello",
        "trim suffix fold"
    );
    assert_eq!(string_trim_prefix_fold("Hello", "zzz"), "Hello", "no trim");
}
