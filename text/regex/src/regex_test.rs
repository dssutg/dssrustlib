// All test vectors and assertions are kept.

use super::*;
use crate::common;
use crate::parser;
use crate::tokenizer;

/// Result of a single flags/pattern match check.
fn check_with_flags(pattern: &[u8], flags: Flags, haystack: &[u8], needles: &[&[u8]]) -> bool {
    let rex = match create(pattern, flags) {
        Ok(value) => value,
        Err(err) => {
            panic!(
                "create failed for {:?} with flags {:?}: {:?}",
                pattern, flags, err
            );
        }
    };

    let result = match_and_allocate_capture(&rex, haystack);
    let capture = result.0;
    let success = result.1;

    if !needles.is_empty() {
        assert!(
            success,
            "match failed: pattern {:?} haystack {:?} flags {:?}",
            pattern, haystack, flags
        );
    }

    assert_eq!(
        capture.groups.len(),
        needles.len(),
        "expected {} match groups, got {} for pattern {:?} flags {:?}",
        needles.len(),
        capture.groups.len(),
        pattern,
        flags
    );

    let mut i = 0usize;
    while i < needles.len() {
        assert!(
            capture.groups[i].as_slice() == needles[i],
            "match group {} was {:?}, expected {:?} for pattern {:?} flags {:?}",
            i,
            capture.groups[i],
            needles[i],
            pattern,
            flags
        );
        i += 1;
    }

    i = 0;
    while i < capture.pos.len() {
        let pos = capture.pos[i];
        let str_slice = &haystack[pos[0]..pos[1]];
        assert!(
            str_slice == capture.groups[i].as_slice(),
            "position {:?} {:?} does not correspond to group string {:?}",
            pos,
            str_slice,
            capture.groups[i]
        );
        i += 1;
    }

    return true;
}

///
fn check_expression_extra(
    pattern: &[u8],
    extra_flags: Flags,
    haystack: &[u8],
    needles: &[&[u8]],
) -> bool {
    let result = check_with_flags(pattern, extra_flags, haystack, needles);
    if !result {
        return false;
    }
    let with_no_opt = extra_flags | Flags::No_Optimization;
    if !check_with_flags(pattern, with_no_opt, haystack, needles) {
        return false;
    }
    let with_unicode = extra_flags | Flags::Unicode;
    if !check_with_flags(pattern, with_unicode, haystack, needles) {
        return false;
    }
    let with_both = extra_flags | Flags::Unicode | Flags::No_Optimization;
    if !check_with_flags(pattern, with_both, haystack, needles) {
        return false;
    }
    return true;
}

/// Checks a pattern across the four default optimization/Unicode modes.
fn check_expression(pattern: &[u8], haystack: &[u8], needles: &[&[u8]]) -> bool {
    return check_expression_extra(pattern, Flags::NONE, haystack, needles);
}

/// The error categories `expect_error` can check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Err_Check {
    Parser_Expected_Token,
    Parser_Invalid_Repetition,
    Parser_Invalid_Token,
    Parser_Invalid_Unicode,
    Parser_Too_Many_Capture_Groups,
    Parser_Unexpected_EOF,
    Compiler_Program_Too_Big,
    Compiler_Too_Many_Classes,
    Creation_Expected_Delimiter,
    Creation_Bad_Delimiter,
    Creation_Unknown_Flag,
}

/// Checks which error variant category a create call produced.
fn error_matches(err: Error, expected: Err_Check) -> bool {
    match err {
        Error::Parser_Error(parser_err) => match parser_err {
            parser::Error::Expected_Token(_) => {
                return expected == Err_Check::Parser_Expected_Token;
            }
            parser::Error::Invalid_Repetition(_) => {
                return expected == Err_Check::Parser_Invalid_Repetition;
            }
            parser::Error::Invalid_Token(_) => {
                return expected == Err_Check::Parser_Invalid_Token;
            }
            parser::Error::Invalid_Unicode(_) => {
                return expected == Err_Check::Parser_Invalid_Unicode;
            }
            parser::Error::Too_Many_Capture_Groups(_) => {
                return expected == Err_Check::Parser_Too_Many_Capture_Groups;
            }
            parser::Error::Unexpected_EOF(_) => {
                return expected == Err_Check::Parser_Unexpected_EOF;
            }
        },
        Error::Compiler_Error(compiler_err) => match compiler_err {
            compiler::Error::None => return false,
            compiler::Error::Program_Too_Big => {
                return expected == Err_Check::Compiler_Program_Too_Big;
            }
            compiler::Error::Too_Many_Classes => {
                return expected == Err_Check::Compiler_Too_Many_Classes;
            }
        },
        Error::Creation_Error(creation_err) => match creation_err {
            Creation_Error::None => return false,
            Creation_Error::Bad_Delimiter => {
                return expected == Err_Check::Creation_Bad_Delimiter;
            }
            Creation_Error::Expected_Delimiter => {
                return expected == Err_Check::Creation_Expected_Delimiter;
            }
            Creation_Error::Unknown_Flag => {
                return expected == Err_Check::Creation_Unknown_Flag;
            }
        },
    }
}

/// Checks that creating a pattern fails with the expected error category.
fn expect_error_flags(pattern: &[u8], flags: Flags, expected: Err_Check) {
    match create(pattern, flags) {
        Ok(_) => {
            panic!(
                "expected error {:?} for {:?}, but creation succeeded",
                expected, pattern
            );
        }
        Err(err) => {
            assert!(
                error_matches(err, expected),
                "expected {:?} for {:?}, got {:?}",
                expected,
                pattern,
                err
            );
        }
    }
    return;
}

/// Checks that creating a pattern fails with the expected error category.
fn expect_error(pattern: &[u8], expected: Err_Check) {
    expect_error_flags(pattern, Flags::NONE, expected);
    return;
}

/// Checks that a creation call fails with a specific creation error.
fn expect_creation_error(pattern: &[u8], expected: Creation_Error) {
    match create_by_user(pattern) {
        Ok(_) => {
            panic!(
                "expected creation error {:?} for {:?}, but creation succeeded",
                expected, pattern
            );
        }
        Err(err) => match err {
            Error::Creation_Error(actual) => {
                assert!(
                    actual == expected,
                    "expected creation error {:?}, got {:?}",
                    expected,
                    actual
                );
            }
            Error::Parser_Error(_) | Error::Compiler_Error(_) => {
                panic!("expected creation error {:?}, got {:?}", expected, err);
            }
        },
    }
    return;
}

/// Appends the decimal representation of `value` to `out`.
fn append_number(out: &mut Vec<u8>, value: usize) {
    let mut buffer: [u8; 32] = [0; 32];
    let mut count = 0usize;
    let mut n = value;
    if n == 0 {
        buffer[0] = b'0';
        count = 1;
    } else {
        while n > 0 {
            buffer[count] = b'0' + (n % 10) as u8;
            count += 1;
            n /= 10;
        }
    }
    let mut i = count;
    while i > 0 {
        i -= 1;
        out.push(buffer[i]);
    }
    return;
}

/// Appends one rune to `pattern` using the crate's UTF-8 encoder.
fn append_rune(pattern: &mut Vec<u8>, rune: i32) {
    let encoded = crate::utf8::encode_rune(rune);
    let bytes = encoded.0;
    let count = encoded.1;
    let mut i = 0usize;
    while i < count {
        pattern.push(bytes[i]);
        i += 1;
    }
    return;
}

/// Builds a Capture value from raw positions and byte groups.
fn make_capture(pos: &[[usize; 2]], groups: &[&[u8]]) -> Capture {
    let mut p: Vec<[usize; 2]> = Vec::with_capacity(pos.len());
    let mut g: Vec<Vec<u8>> = Vec::with_capacity(groups.len());
    let mut i = 0usize;
    while i < pos.len() {
        p.push(pos[i]);
        i += 1;
    }
    i = 0;
    while i < groups.len() {
        g.push(groups[i].to_vec());
        i += 1;
    }
    return Capture { pos: p, groups: g };
}

/// Checks a capture against expected positions and groups.
fn check_capture(got: &Capture, expected: &Capture) -> bool {
    assert_eq!(
        got.pos.len(),
        got.groups.len(),
        "capture pos/groups length mismatch"
    );
    assert_eq!(
        got.pos.len(),
        expected.pos.len(),
        "capture pos length mismatch"
    );
    assert_eq!(
        got.groups.len(),
        expected.groups.len(),
        "capture groups length mismatch"
    );

    if got.pos.len() == expected.pos.len() {
        let mut i = 0usize;
        while i < got.pos.len() {
            assert_eq!(
                got.pos[i], expected.pos[i],
                "capture position mismatch at {}",
                i
            );
            assert!(
                got.groups[i].as_slice() == expected.groups[i].as_slice(),
                "capture group mismatch at {}: got {:?}, want {:?}",
                i,
                got.groups[i],
                expected.groups[i]
            );
            i += 1;
        }
    }
    return true;
}

#[test]
fn test_concatenation() {
    check_expression(b"abc", b"abc", &[b"abc"]);
    return;
}

#[test]
fn test_rune_class() {
    let expr: &[u8] = b"[abc]";
    check_expression(expr, b"a", &[b"a"]);
    check_expression(expr, b"b", &[b"b"]);
    check_expression(expr, b"c", &[b"c"]);
    return;
}

#[test]
fn test_rune_ranges() {
    let expr: &[u8] = b"0x[0-9A-Fa-f]+";
    check_expression(expr, b"0x0065c816", &[b"0x0065c816"]);
    return;
}

#[test]
fn test_rune_range_terminal_dash() {
    let expr: &[u8] = b"[a-]";
    check_expression(expr, b"a", &[b"a"]);
    check_expression(expr, b"-", &[b"-"]);

    let expr: &[u8] = b"[-a]";
    check_expression(expr, b"a", &[b"a"]);
    check_expression(expr, b"-", &[b"-"]);

    let expr: &[u8] = b"[-a-]";
    check_expression(expr, b"a", &[b"a"]);
    check_expression(expr, b"-", &[b"-"]);

    let expr: &[u8] = b"[-]";
    check_expression(expr, b"-", &[b"-"]);

    let expr: &[u8] = b"[--]";
    check_expression(expr, b"-", &[b"-"]);

    let expr: &[u8] = b"[---]";
    check_expression(expr, b"-", &[b"-"]);
    return;
}

#[test]
fn test_rune_range_escaping_class() {
    {
        let expr: &[u8] = br"[\]a\[\.]";
        check_expression(expr, b"a", &[b"a"]);
        check_expression(expr, b"[", &[b"["]);
        check_expression(expr, b"]", &[b"]"]);
        check_expression(expr, b".", &[b"."]);
        check_expression(expr, b"b", &[]);
    }
    {
        let expr: &[u8] = br"a[\\]b";
        check_expression(expr, br"a\b", &[br"a\b"]);
    }
    return;
}

#[test]
fn test_negated_rune_class() {
    let expr: &[u8] = b"[^ac-d]";
    check_expression(expr, b"a", &[]);
    check_expression(expr, b"b", &[b"b"]);
    check_expression(expr, b"e", &[b"e"]);
    check_expression(expr, b"c", &[]);
    check_expression(expr, b"d", &[]);
    return;
}

#[test]
fn test_shorthand_classes() {
    let expr_p: &[u8] = br"\d\w\s";
    check_expression(expr_p, b"1a ", &[b"1a "]);
    check_expression(expr_p, b"a!1", &[]);
    let expr_n: &[u8] = br"\D\W\S";
    check_expression(expr_n, b"a!1", &[b"a!1"]);
    check_expression(expr_n, b"1a ", &[]);
    return;
}

#[test]
fn test_shorthand_classes_in_classes() {
    let expr_p: &[u8] = br"[\d][\w][\s]";
    check_expression(expr_p, b"1a ", &[b"1a "]);
    check_expression(expr_p, b"a!1", &[]);

    let expr_np: &[u8] = br"[^\d][^\w][^\s]";
    check_expression(expr_np, b"a!1", &[b"a!1"]);
    check_expression(expr_np, b"1a ", &[]);

    let expr_n: &[u8] = br"[\D][\W][\S]";
    check_expression(expr_n, b"a!1", &[b"a!1"]);
    check_expression(expr_n, b"1a ", &[]);

    let expr_nn: &[u8] = br"[^\D][^\W][^\S]";
    check_expression(expr_nn, b"1a ", &[b"1a "]);
    check_expression(expr_nn, b"a!1", &[]);
    return;
}

#[test]
fn test_mixed_shorthand_class() {
    let expr_p: &[u8] = br"[\d\s]+";
    check_expression(expr_p, b"0123456789 98", &[b"0123456789 98"]);
    check_expression(expr_p, b"!@#$%^&*()_()", &[]);

    let expr_np: &[u8] = br"[^\d\s]+";
    check_expression(expr_np, b"!@#$%^&*()_()", &[b"!@#$%^&*()_()"]);
    check_expression(expr_np, b"0123456789 98", &[]);
    return;
}

#[test]
fn test_wildcard() {
    let expr: &[u8] = b".";
    check_expression(expr, b"a", &[b"a"]);
    check_expression(expr, b".", &[b"."]);
    return;
}

#[test]
fn test_alternation() {
    let expr: &[u8] = b"aa|bb|cc";
    check_expression(expr, b"aa", &[b"aa"]);
    check_expression(expr, b"bb", &[b"bb"]);
    check_expression(expr, b"cc", &[b"cc"]);
    return;
}

#[test]
fn test_alternation_order() {
    check_expression(b"a|ab", b"ab", &[b"a"]);
    check_expression(b"ab|a", b"ab", &[b"ab"]);
    return;
}

#[test]
fn test_optional() {
    let expr: &[u8] = b"a?a?a?aaa";
    check_expression(expr, b"aaa", &[b"aaa"]);
    return;
}

#[test]
fn test_repeat_zero() {
    let expr: &[u8] = b"a*b";
    check_expression(expr, b"aaab", &[b"aaab"]);
    return;
}

#[test]
fn test_repeat_one() {
    let expr: &[u8] = b"a+b";
    check_expression(expr, b"aaab", &[b"aaab"]);
    return;
}

#[test]
fn test_greedy() {
    let html: &[u8] = b"<html></html>";
    check_expression(b"<.+>", html, &[html]);
    check_expression(b"<.*>", html, &[html]);
    check_expression(b"aaa?", b"aaa", &[b"aaa"]);
    return;
}

#[test]
fn test_non_greedy() {
    let html: &[u8] = b"<html></html>";
    check_expression(b"<.+?>", html, &[b"<html>"]);
    check_expression(b"<.*?>", html, &[b"<html>"]);
    // NOTE: make a comment about optional non-greedy capture groups.
    check_expression(b"aaa??", b"aaa", &[b"aa"]);
    return;
}

#[test]
fn test_groups() {
    check_expression(b"a(b)", b"ab", &[b"ab", b"b"]);
    check_expression(b"(a)b", b"ab", &[b"ab", b"a"]);
    check_expression(b"(a)(b)", b"ab", &[b"ab", b"a", b"b"]);

    check_expression(b"(a(b))", b"ab", &[b"ab", b"ab", b"b"]);
    check_expression(b"((ab))", b"ab", &[b"ab", b"ab", b"ab"]);
    check_expression(b"((a)b)", b"ab", &[b"ab", b"ab", b"a"]);

    check_expression(b"(ab)+", b"ababababab", &[b"ababababab", b"ab"]);
    check_expression(
        b"((ab)+)",
        b"ababababab",
        &[b"ababababab", b"ababababab", b"ab"],
    );
    return;
}

#[test]
fn test_class_group_repeat() {
    let expr_1: &[u8] = b"([0-9]:?)+";
    let expr_2: &[u8] = b"([0-9]+:?)+";
    check_expression(expr_1, b"123:456:789", &[b"123:456:789", b"9"]);
    check_expression(expr_2, b"123:456:789", &[b"123:456:789", b"789"]);
    return;
}

#[test]
fn test_non_capture_group() {
    let expr: &[u8] = b"(?:a|b)c";
    check_expression(expr, b"ac", &[b"ac"]);
    check_expression(expr, b"bc", &[b"bc"]);
    check_expression(expr, b"cc", &[]);
    return;
}

#[test]
fn test_optional_capture_group() {
    let expr: &[u8] = b"^(blue|straw)?berry";
    check_expression(expr, b"berry", &[b"berry"]);
    check_expression(expr, b"blueberry", &[b"blueberry", b"blue"]);
    check_expression(expr, b"strawberry", &[b"strawberry", b"straw"]);
    check_expression(expr, b"cranberry", &[]);
    return;
}

#[test]
fn test_max_capture_groups() {
    let mut pattern: Vec<u8> = Vec::new();
    let mut haystack: Vec<u8> = Vec::new();
    let mut expected_captures: Vec<Vec<u8>> = Vec::new();

    let mut i = 1usize;
    while i < common::MAX_CAPTURE_GROUPS {
        append_number(&mut pattern, i);
        i += 1;
    }
    expected_captures.push(pattern.clone());
    pattern.clear();

    i = 1;
    while i < common::MAX_CAPTURE_GROUPS {
        pattern.push(b'(');
        append_number(&mut pattern, i);
        pattern.push(b')');
        append_number(&mut haystack, i);
        expected_captures.push(i.to_string().as_bytes().to_vec());
        i += 1;
    }

    let rex = match create(&pattern, Flags::NONE) {
        Ok(value) => value,
        Err(err) => {
            panic!("create failed: {:?}", err);
        }
    };

    let result = match_and_allocate_capture(&rex, &haystack);
    let capture = result.0;
    let ok = result.1;
    assert!(ok, "expected {:?} to match {:?}", pattern, haystack);
    assert_eq!(
        capture.groups.len(),
        common::MAX_CAPTURE_GROUPS,
        "capture group count"
    );

    let mut g = 0usize;
    while g < capture.groups.len() {
        assert!(
            capture.groups[g].as_slice() == expected_captures[g].as_slice(),
            "group {} got {:?}, want {:?}",
            g,
            capture.groups[g],
            expected_captures[g]
        );
        g += 1;
    }
    return;
}

#[test]
fn test_repetition() {
    {
        let expr: &[u8] = b"^a{3}$";
        check_expression(expr, b"aaa", &[b"aaa"]);
        check_expression(expr, b"aaaa", &[]);
    }
    {
        let expr: &[u8] = b"^a{3,5}$";
        check_expression(expr, b"aaa", &[b"aaa"]);
        check_expression(expr, b"aaaa", &[b"aaaa"]);
        check_expression(expr, b"aaaaa", &[b"aaaaa"]);
        check_expression(expr, b"aaaaaa", &[]);
    }
    {
        let expr: &[u8] = b"^(?:meow){2}$";
        check_expression(expr, b"meow", &[]);
        check_expression(expr, b"meowmeow", &[b"meowmeow"]);
        check_expression(expr, b"meowmeowmeow", &[]);
    }
    {
        let expr: &[u8] = b"a{2,}";
        check_expression(expr, b"a", &[]);
        check_expression(expr, b"aa", &[b"aa"]);
        check_expression(expr, b"aaa", &[b"aaa"]);
    }
    {
        let expr: &[u8] = b"a{,2}";
        check_expression(expr, b"a", &[b"a"]);
        check_expression(expr, b"aa", &[b"aa"]);
        check_expression(expr, b"aaa", &[b"aa"]);
    }
    {
        let expr: &[u8] = b"^a{3,3}$";
        check_expression(expr, b"aa", &[]);
        check_expression(expr, b"aaa", &[b"aaa"]);
        check_expression(expr, b"aaaa", &[]);
    }
    {
        let expr: &[u8] = b"a{0,}";
        check_expression(expr, b"aaa", &[b"aaa"]);
    }
    return;
}

#[test]
fn test_repeated_groups() {
    {
        let expr: &[u8] = b"(ab){3}";
        check_expression(expr, b"ababab", &[b"ababab", b"ab"]);
    }
    {
        let expr: &[u8] = b"((?:ab){3})";
        check_expression(expr, b"ababab", &[b"ababab", b"ababab"]);
    }
    return;
}

#[test]
fn test_escaped_newline() {
    let expr: &[u8] = br"\n[\n]";
    check_expression(expr, b"\n\n", &[b"\n\n"]);
    return;
}

#[test]
fn test_anchors() {
    {
        let expr: &[u8] = b"^ab";
        check_expression(expr, b"ab", &[b"ab"]);
        check_expression(expr, b"aab", &[]);
    }
    {
        let expr: &[u8] = b"ab$";
        check_expression(expr, b"ab", &[b"ab"]);
        check_expression(expr, b"aab", &[b"ab"]);
    }
    {
        let expr: &[u8] = b"^ab$";
        check_expression(expr, b"ab", &[b"ab"]);
        check_expression(expr, b"aab", &[]);
    }
    return;
}

#[test]
fn test_grouped_anchors() {
    {
        let expr: &[u8] = b"^a|b";
        check_expression(expr, b"ab", &[b"a"]);
        check_expression(expr, b"ba", &[b"b"]);
    }
    {
        let expr: &[u8] = b"b|c$";
        check_expression(expr, b"ac", &[b"c"]);
        check_expression(expr, b"cb", &[b"b"]);
    }
    {
        let expr: &[u8] = b"^hellope$|world";
        check_expression(expr, b"hellope", &[b"hellope"]);
        check_expression(expr, b"hellope world", &[b"world"]);
    }
    return;
}

#[test]
fn test_empty_alternation() {
    {
        let expr: &[u8] = b"(?:a|)b";
        check_expression(expr, b"ab", &[b"ab"]);
        check_expression(expr, b"b", &[b"b"]);
    }
    {
        let expr: &[u8] = b"(?:|a)b";
        check_expression(expr, b"ab", &[b"ab"]);
        check_expression(expr, b"b", &[b"b"]);
    }
    {
        let expr: &[u8] = b"|b";
        check_expression(expr, b"b", &[b""]);
        check_expression(expr, b"", &[b""]);
    }
    {
        let expr: &[u8] = b"a|";
        check_expression(expr, b"a", &[b"a"]);
        check_expression(expr, b"", &[b""]);
    }
    {
        let expr: &[u8] = b"|";
        check_expression(expr, b"a", &[b""]);
        check_expression(expr, b"", &[b""]);
    }
    return;
}

#[test]
fn test_empty_class() {
    let expr: &[u8] = b"a[]b";
    check_expression(expr, b"ab", &[b"ab"]);
    return;
}

#[test]
fn test_dot_in_class() {
    let expr: &[u8] = br"[a\..]";
    check_expression(expr, b"a", &[b"a"]);
    check_expression(expr, b".", &[b"."]);
    check_expression(expr, b"b", &[]);
    return;
}

#[test]
fn test_word_boundaries() {
    let str_: &[u8] = b"This is an island.";
    {
        let expr: &[u8] = br"\bis\b";
        check_expression(expr, str_, &[b"is"]);
    }
    {
        let expr: &[u8] = br"\bis\w+";
        check_expression(expr, str_, &[b"island"]);
    }
    {
        let expr: &[u8] = br"\w+is\b";
        check_expression(expr, str_, &[b"This"]);
    }
    {
        let expr: &[u8] = br"\b\w\w\b";
        check_expression(expr, str_, &[b"is"]);
    }
    return;
}

#[test]
fn test_pos_index_explicitly() {
    let str_: &[u8] = b"This is an island.";
    let expr: &[u8] = br"\bis\b";

    let rex = match create(expr, Flags::NONE) {
        Ok(value) => value,
        Err(err) => {
            panic!("create failed: {:?}", err);
        }
    };

    let result = match_and_allocate_capture(&rex, str_);
    let capture = result.0;
    let success = result.1;
    assert!(success, "expected match");

    assert_eq!(capture.pos.len(), 1, "capture pos length");
    assert_eq!(capture.pos[0][0], 5, "capture start");
    assert_eq!(capture.pos[0][1], 7, "capture end");
    return;
}

#[test]
fn test_non_word_boundaries() {
    {
        let expr: &[u8] = br".\B.";
        check_expression(expr, b"ab", &[b"ab"]);
        check_expression(expr, b"  ", &[b"  "]);
        check_expression(expr, b"a ", &[]);
        check_expression(expr, b" b", &[]);
    }
    {
        let expr: &[u8] = br"\B.\B";
        check_expression(expr, b"a", &[]);
        check_expression(expr, b"abc", &[b"b"]);
    }
    {
        let expr: &[u8] = br"\B.+";
        check_expression(expr, b"abc", &[b"bc"]);
    }
    {
        let expr: &[u8] = br".+\B";
        check_expression(expr, b"abc", &[b"ab"]);
    }
    {
        let expr: &[u8] = br"\B'";
        check_expression(expr, b"'", &[b"'"]);
    }
    return;
}

#[test]
fn test_empty_patterns() {
    {
        let expr: &[u8] = b"";
        check_expression(expr, b"abc", &[b""]);
    }
    {
        let expr: &[u8] = b"^$";
        check_expression(expr, b"", &[b""]);
        check_expression(expr, b"a", &[]);
    }
    return;
}

#[test]
fn test_unanchored() {
    let expr: &[u8] = b"ab";
    check_expression(expr, b"cab", &[b"ab"]);
    return;
}

#[test]
fn test_affixes() {
    let expr: &[u8] = b"^(?:samples|ample|sample)$";
    check_expression(expr, b"sample", &[b"sample"]);
    check_expression(expr, b"samples", &[b"samples"]);
    check_expression(expr, b"ample", &[b"ample"]);
    check_expression(expr, b"amples", &[]);
    return;
}

#[test]
fn test_anchored_capture_until_end() {
    {
        let expr: &[u8] = b"^hellope.*$";
        check_expression(expr, b"hellope world", &[b"hellope world"]);
        check_expression(expr, b"hellope", &[b"hellope"]);
        check_expression(expr, b"hellope !", &[b"hellope !"]);
    }
    {
        let expr: &[u8] = b"^hellope.+$";
        check_expression(expr, b"hellope world", &[b"hellope world"]);
        check_expression(expr, b"hellope", &[]);
        check_expression(expr, b"hellope !", &[b"hellope !"]);
    }
    {
        let expr: &[u8] = b"^(aa|bb|cc.+$).*$";
        check_expression(expr, b"aa", &[b"aa", b"aa"]);
        check_expression(expr, b"bb", &[b"bb", b"bb"]);
        check_expression(expr, b"bbaa", &[b"bbaa", b"bb"]);
        check_expression(expr, b"cc", &[]);
        check_expression(expr, b"ccc", &[b"ccc", b"ccc"]);
        check_expression(expr, b"cccc", &[b"cccc", b"cccc"]);
    }
    // This makes sure that the `.*$` optimization doesn't cause issues if someone puts it in the middle of an expression.
    {
        let expr: &[u8] = b"^(a(b.*$)c).*$";
        check_expression(expr, b"a", &[]);
        check_expression(expr, b"ab", &[]);
        check_expression(expr, b"abc", &[]);
    }
    {
        let expr: &[u8] = b"^(a(b.*$)?c).*$";
        check_expression(expr, b"a", &[]);
        check_expression(expr, b"ab", &[]);
        check_expression(expr, b"abc", &[]);
        check_expression(expr, b"ac", &[b"ac", b"ac"]);
        check_expression(expr, b"acc", &[b"acc", b"ac"]);
    }
    return;
}

#[test]
fn test_unicode_explicitly() {
    {
        let expr: &[u8] = b"^....!$";
        check_with_flags(
            expr,
            Flags::Unicode,
            "こにちは!".as_bytes(),
            &["こにちは!".as_bytes()],
        );
        check_with_flags(
            expr,
            Flags::Unicode | Flags::No_Optimization,
            "こにちは!".as_bytes(),
            &["こにちは!".as_bytes()],
        );
    }
    {
        let expr: &[u8] = "こにちは!".as_bytes();
        check_with_flags(
            expr,
            Flags::Unicode,
            "Hello こにちは!".as_bytes(),
            &["こにちは!".as_bytes()],
        );
        check_with_flags(
            expr,
            Flags::Unicode | Flags::No_Optimization,
            "Hello こにちは!".as_bytes(),
            &["こにちは!".as_bytes()],
        );
    }
    return;
}

#[test]
fn test_no_capture_match() {
    let expr: &[u8] = b"^abc$";
    let rex = match create(expr, Flags::No_Capture) {
        Ok(value) => value,
        Err(err) => {
            panic!("create failed: {:?}", err);
        }
    };
    let result = match_and_allocate_capture(&rex, b"abc");
    let matched = result.1;
    assert!(matched, "expected match with No_Capture");
    return;
}

#[test]
fn test_comments() {
    let expr: &[u8] = br#"^[abc]# This is a comment.
[def]# This is another comment.
\#$# This is a comment following an escaped '#'."#;
    check_expression(expr, b"ad#", &[b"ad#"]);
    return;
}

#[test]
fn test_ignore_whitespace() {
    let expr_str = concat!(
        "\u{000c}",
        "\\ H    e     l   # Note that the first space on this line is escaped, thus it is not ignored.\n",
        "\tl\n",
        "o    p     e [ ]   w   o  rld (?: [ ]) ! # Spaces in classes are fine, too.\n",
        "\r"
    );
    check_expression_extra(
        expr_str.as_bytes(),
        Flags::Ignore_Whitespace,
        b" Hellope world !",
        &[b" Hellope world !"],
    );
    return;
}

#[test]
fn test_case_insensitive() {
    let expr: &[u8] = b"hElLoPe [w!][o-P]+rLd!";
    check_expression_extra(
        expr,
        Flags::Case_Insensitive,
        b"HeLlOpE WoRlD!",
        &[b"HeLlOpE WoRlD!"],
    );
    return;
}

#[test]
fn test_multiline() {
    {
        let expr: &[u8] = b"^hellope$world$";
        check_expression_extra(
            expr,
            Flags::Multiline,
            b"hellope\nworld\n",
            &[b"hellope\nworld\n"],
        );
        check_expression_extra(
            expr,
            Flags::Multiline,
            b"hellope\nworld",
            &[b"hellope\nworld"],
        );
        check_expression_extra(
            expr,
            Flags::Multiline,
            b"hellope\rworld",
            &[b"hellope\rworld"],
        );
        check_expression_extra(
            expr,
            Flags::Multiline,
            b"hellope\r\nworld",
            &[b"hellope\r\nworld"],
        );
    }
    {
        let expr: &[u8] = b"^.$";
        check_expression_extra(expr, Flags::Multiline, b"h", &[b"h"]);
        check_expression_extra(expr, Flags::Multiline, b"h\n", &[b"h\n"]);
    }
    {
        let expr: &[u8] = b"^$";
        check_expression_extra(expr, Flags::Multiline, b"\n", &[b"\n"]);
        check_expression_extra(expr, Flags::Multiline, b"", &[b""]);
    }
    {
        let expr: &[u8] = b"$";
        check_expression_extra(expr, Flags::Multiline, b"\n", &[b"\n"]);
        check_expression_extra(expr, Flags::Multiline, b"", &[b""]);
    }
    return;
}

#[test]
fn test_optional_inside_optional() {
    let expr: &[u8] = b"(?:a?)?";
    check_expression(expr, b"a", &[b"a"]);
    check_expression(expr, b"", &[b""]);
    return;
}

#[test]
fn test_error_bad_repetitions() {
    expect_error(b"a{-1,2}", Err_Check::Parser_Invalid_Repetition);
    expect_error(b"a{2,1}", Err_Check::Parser_Invalid_Repetition);
    expect_error(b"a{bc}", Err_Check::Parser_Invalid_Repetition);
    expect_error(b"a{,-3}", Err_Check::Parser_Invalid_Repetition);
    expect_error(b"a{d,}", Err_Check::Parser_Invalid_Repetition);
    expect_error(b"a{}", Err_Check::Parser_Invalid_Repetition);
    expect_error(b"a{0,0}", Err_Check::Parser_Invalid_Repetition);
    expect_error(b"a{,0}", Err_Check::Parser_Invalid_Repetition);
    expect_error(b"a{,}", Err_Check::Parser_Invalid_Repetition);

    // Unclosed braces
    expect_error(b"a{", Err_Check::Parser_Unexpected_EOF);
    expect_error(b"a{", Err_Check::Parser_Unexpected_EOF);
    expect_error(b"a{1,2", Err_Check::Parser_Unexpected_EOF);
    expect_error(b"a{0,", Err_Check::Parser_Unexpected_EOF);
    expect_error(b"a{,3", Err_Check::Parser_Unexpected_EOF);
    expect_error(b"a{,", Err_Check::Parser_Unexpected_EOF);
    return;
}

#[test]
fn test_error_invalid_unicode_in_pattern() {
    expect_error(b"\xC0", Err_Check::Parser_Invalid_Unicode);
    return;
}

#[test]
fn test_error_invalid_unicode_in_string() {
    let expr: &[u8] = b"^...$";
    // NOTE: Matching on invalid Unicode is currently safe. If `utf8.decode_rune` ever changes, this test may fail.
    check_expression(expr, b"\xC0\xFF\xFE", &[b"\xC0\xFF\xFE"]);
    return;
}

#[test]
fn test_error_too_many_capture_groups() {
    let mut pattern: Vec<u8> = Vec::new();
    let mut i = 1usize;
    while i < common::MAX_CAPTURE_GROUPS + 1 {
        pattern.push(b'(');
        append_number(&mut pattern, i);
        pattern.push(b')');
        i += 1;
    }
    expect_error(&pattern, Err_Check::Parser_Too_Many_Capture_Groups);
    return;
}

#[test]
fn test_error_unclosed_paren() {
    expect_error(b"(Hellope", Err_Check::Parser_Expected_Token);
    return;
}

#[test]
fn test_error_unclosed_class() {
    expect_error(b"[helope", Err_Check::Parser_Unexpected_EOF);
    expect_error(br"a[\]b", Err_Check::Parser_Unexpected_EOF);
    expect_error(br"a[\b", Err_Check::Parser_Unexpected_EOF);
    expect_error(br"a[\", Err_Check::Parser_Unexpected_EOF);
    expect_error(b"a[", Err_Check::Parser_Unexpected_EOF);
    return;
}

#[test]
fn test_error_invalid_unicode_in_unclosed_class() {
    expect_error_flags(b"[\xC0", Flags::Unicode, Err_Check::Parser_Invalid_Unicode);
    return;
}

#[test]
fn test_program_too_big() {
    let mut pattern: Vec<u8> = Vec::new();
    let n = common::MAX_PROGRAM_SIZE / 2 - 2;
    let mut i = 0usize;
    while i < n {
        pattern.push(b'a');
        i += 1;
    }

    match create(&pattern, Flags::NONE) {
        Ok(_) => panic!("expected Program_Too_Big"),
        Err(err) => {
            assert!(
                error_matches(err, Err_Check::Compiler_Program_Too_Big),
                "expected Program_Too_Big, got {:?}",
                err
            );
        }
    }
    return;
}

#[test]
fn test_too_many_classes() {
    let mut pattern: Vec<u8> = Vec::new();
    let n = common::MAX_CLASSES;
    let mut i = 0i32;
    while i < n as i32 {
        pattern.push(b'[');
        append_rune(&mut pattern, b'a' as i32 + i);
        append_rune(&mut pattern, b'b' as i32 + i);
        pattern.push(b']');
        i += 1;
    }

    match create(&pattern, Flags::NONE) {
        Ok(_) => panic!("expected Too_Many_Classes"),
        Err(err) => {
            assert!(
                error_matches(err, Err_Check::Compiler_Too_Many_Classes),
                "expected Too_Many_Classes, got {:?}",
                err
            );
        }
    }
    return;
}

#[test]
fn test_empty_captures() {
    match create(b"(?:)()", Flags::NONE) {
        Ok(_) => panic!("expected parse error"),
        Err(Error::Parser_Error(parser::Error::Expected_Token(token_err))) => {
            assert_eq!(
                token_err.kind,
                tokenizer::Token_Kind::Close_Paren,
                "expected Close_Paren token kind"
            );
        }
        Err(err) => panic!("expected Expected_Token, got {:?}", err),
    }
    return;
}

#[test]
fn test_lone_enders() {
    check_expression(b")", b")", &[b")"]);
    check_expression(b"]", b"]", &[b"]"]);
    return;
}

#[test]
fn test_invalid_unary_tokens() {
    expect_error(b"*", Err_Check::Parser_Invalid_Token);
    expect_error(b"*?", Err_Check::Parser_Invalid_Token);
    expect_error(b"+", Err_Check::Parser_Invalid_Token);
    expect_error(b"+?", Err_Check::Parser_Invalid_Token);
    expect_error(b"?", Err_Check::Parser_Invalid_Token);
    expect_error(b"??", Err_Check::Parser_Invalid_Token);
    expect_error(b"{}", Err_Check::Parser_Invalid_Token);
    expect_error(b"{1,}", Err_Check::Parser_Invalid_Token);
    expect_error(b"{1,2}", Err_Check::Parser_Invalid_Token);
    expect_error(b"{,2}", Err_Check::Parser_Invalid_Token);
    expect_error(b"\\", Err_Check::Parser_Unexpected_EOF);
    return;
}

#[test]
fn test_everything_at_once() {
    let expr: &[u8] = br#"# Comment up here.
	^
	a
	.
	(?:bc|ad)
	e*                # A comment.
	f+
	g*?
	h+?
	i{0,1}
	j{1,2}			#Tabbed-out comment.
	k{,3}
	l{4,}
	m?
	n??
	[0-9]
	(?:oo#)     # Another comment.
	(p)
	$
# Comment down here.
"#;

    check_expression_extra(
        expr,
        Flags::Ignore_Whitespace,
        b"a_bceeffgghhhijjklllllmn7oo#p",
        &[b"a_bceeffgghhhijjklllllmn7oo#p", b"p"],
    );
    check_expression_extra(
        expr,
        Flags::Ignore_Whitespace,
        b"a_bcffhjkkklllln9oo#p",
        &[b"a_bcffhjkkklllln9oo#p", b"p"],
    );
    return;
}

#[test]
fn test_creation_from_user_string() {
    {
        let user_expr: &[u8] = b"/^hellope$/mixun-";
        let str_: &[u8] = b"hellope";
        let rex = match create_by_user(user_expr) {
            Ok(value) => value,
            Err(err) => panic!("create_by_user failed: {:?}", err),
        };
        assert_eq!(
            rex.flags,
            Flags::Multiline
                | Flags::Case_Insensitive
                | Flags::Ignore_Whitespace
                | Flags::Unicode
                | Flags::No_Capture
                | Flags::No_Optimization,
            "flags from user expression"
        );
        let result = match_and_allocate_capture(&rex, str_);
        assert!(result.1, "expected user-provided RegEx to match");
    }
    {
        let user_expr: &[u8] = br"/\/var\/log/";
        let str_: &[u8] = b"/var/log";
        let rex = match create_by_user(user_expr) {
            Ok(value) => value,
            Err(err) => panic!("create_by_user failed: {:?}", err),
        };
        assert_eq!(rex.flags, Flags::NONE, "flags from user expression");
        let result = match_and_allocate_capture(&rex, str_);
        assert!(result.1, "expected user-provided RegEx to match");
    }
    {
        let user_expr: &[u8] = b"@@";
        let str_: &[u8] = b"";
        let rex = match create_by_user(user_expr) {
            Ok(value) => value,
            Err(err) => panic!("create_by_user failed: {:?}", err),
        };
        assert_eq!(rex.flags, Flags::NONE, "flags from user expression");
        let result = match_and_allocate_capture(&rex, str_);
        assert!(result.1, "expected user-provided RegEx to match");
    }
    {
        let user_expr: &[u8] = "ほほ-".as_bytes();
        let str_: &[u8] = b"";
        let rex = match create_by_user(user_expr) {
            Ok(value) => value,
            Err(err) => panic!("create_by_user failed: {:?}", err),
        };
        assert_eq!(
            rex.flags,
            Flags::No_Optimization,
            "flags from user expression"
        );
        let result = match_and_allocate_capture(&rex, str_);
        assert!(result.1, "expected user-provided RegEx to match");
    }
    {
        let user_expr: &[u8] = "ほ\\ほほu".as_bytes();
        let str_: &[u8] = "ほ".as_bytes();
        let rex = match create_by_user(user_expr) {
            Ok(value) => value,
            Err(err) => panic!("create_by_user failed: {:?}", err),
        };
        assert_eq!(rex.flags, Flags::Unicode, "flags from user expression");
        let result = match_and_allocate_capture(&rex, str_);
        assert!(result.1, "expected user-provided RegEx to match");
    }
    {
        let user_expr: &[u8] = "ふわふu".as_bytes();
        let str_: &[u8] = "わ".as_bytes();
        let rex = match create_by_user(user_expr) {
            Ok(value) => value,
            Err(err) => panic!("create_by_user failed: {:?}", err),
        };
        assert_eq!(rex.flags, Flags::Unicode, "flags from user expression");
        let result = match_and_allocate_capture(&rex, str_);
        assert!(result.1, "expected user-provided RegEx to match");
    }
    expect_creation_error("なに".as_bytes(), Creation_Error::Expected_Delimiter);
    expect_creation_error(b"\\o/", Creation_Error::Bad_Delimiter);
    expect_creation_error(b"<=)<-<a", Creation_Error::Unknown_Flag);
    return;
}

// NOTE(Feoramund): The following are patterns found out in the wild to test coverage of how people might use RegEx.

#[test]
fn test_email_simple() {
    // Source: https://stackoverflow.com/a/50343015
    let expr: &[u8] = br"^[^@]+@[^@]+\.[^@]+$";
    check_expression(expr, b"bill@gingerbill.org", &[b"bill@gingerbill.org"]);
    check_expression(expr, b"@not-an-email.com", &[]);
    return;
}

#[test]
fn test_email_absurd() {
    // This is why you shouldn't use RegEx to parse rule-laden text. Source: https://emailregex.com/
    let expr: &[u8] = br###"(?:[a-z0-9!#$%&'*+/=?^_`{|}~-]+(?:\.[a-z0-9!#$%&'*+/=?^_`{|}~-]+)*|"(?:[\x01-\x08\x0b\x0c\x0e-\x1f\x21\x23-\x5b\x5d-\x7f]|\\[\x01-\x09\x0b\x0c\x0e-\x7f])*")@(?:(?:[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\.)+[a-z0-9](?:[a-z0-9-]*[a-z0-9])?|\[(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?|[a-z0-9-]*[a-z0-9]:(?:[\x01-\x08\x0b\x0c\x0e-\x1f\x21-\x5a\x53-\x7f]|\\[\x01-\x09\x0b\x0c\x0e-\x7f])+)\])"###;
    check_expression(expr, b"bill@gingerbill.org", &[b"bill@gingerbill.org"]);
    check_expression(expr, b"@not-their own- typeemail.com", &[]);
    return;
}

#[test]
fn test_uri_partition() {
    // Source: https://www.rfc-editor.org/rfc/rfc3986#appendix-B
    let expr: &[u8] = br"^(([^:/?#]+):)?(//([^/?#]*))?([^?#]*)(\?([^#]*))?(#(.*))?";
    check_expression(
        expr,
        b"https://\x6fdin-lang.org/",
        &[
            b"https://\x6fdin-lang.org/",
            b"https:",
            b"https",
            b"//\x6fdin-lang.org",
            b"\x6fdin-lang.org",
            b"/",
        ],
    );
    return;
}

#[test]
fn test_ipv4() {
    // Source: https://www.regular-expressions.info/ip.html
    let expr: &[u8] = br"\b(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])\.
	         (25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])\.
	         (25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])\.
	         (25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])\b";
    check_expression_extra(
        expr,
        Flags::Ignore_Whitespace,
        b"127.0.0.1",
        &[b"127.0.0.1", b"127", b"0", b"0", b"1"],
    );
    check_expression_extra(
        expr,
        Flags::Ignore_Whitespace,
        b"9.9.9.9",
        &[b"9.9.9.9", b"9", b"9", b"9", b"9"],
    );
    return;
}

#[test]
fn test_floating_point() {
    // Source: https://www.regular-expressions.info/floatingpoint.html
    let expr: &[u8] = br"[-+]?[0-9]*\.?[0-9]+([eE][-+]?[0-9]+)?";
    check_expression(expr, b"-3.14", &[b"-3.14"]);
    check_expression(expr, b"2.17", &[b"2.17"]);
    check_expression(expr, b"1e9", &[b"1e9", b"e9"]);
    return;
}

#[test]
fn test_uk_postal_code() {
    // Source: https://www.html5pattern.com/Postal_Codes
    let expr: &[u8] = br"[A-Za-z]{1,2}[0-9Rr][0-9A-Za-z]? [0-9][ABD-HJLNP-UW-Zabd-hjlnp-uw-z]{2}";
    check_expression(expr, b"EC1A 1BB", &[b"EC1A 1BB"]);
    return;
}

#[test]
fn test_us_phone_number() {
    // Source: https://regexlib.com/REDetails.aspx?regexp_id=22
    let expr: &[u8] = br"^[2-9]\d{2}-\d{3}-\d{4}$";
    check_expression(expr, b"650-253-0001", &[b"650-253-0001"]);
    return;
}

#[test]
fn test_preallocated_capture() {
    let mut capture = preallocate_capture();

    let mut i = 0usize;
    while i < capture.pos.len() {
        assert_eq!(capture.pos[i], [0, 0], "preallocated pos slot {}", i);
        assert!(
            capture.groups[i].is_empty(),
            "preallocated group slot {}",
            i
        );
        i += 1;
    }

    let rex = match create(b"f(o)ob(ar)", Flags::NONE) {
        Ok(value) => value,
        Err(err) => panic!("create failed: {:?}", err),
    };

    let result = match_with_preallocated_capture(&rex, b"foobar", &mut capture);
    let num_groups = result.0;
    let success = result.1;
    assert_eq!(num_groups, 3, "num_groups");
    assert!(success, "match success");

    assert_eq!(capture.pos[0], [0, 6], "group 0 pos");
    assert_eq!(capture.pos[1], [1, 2], "group 1 pos");
    assert_eq!(capture.pos[2], [4, 6], "group 2 pos");
    i = 3;
    while i < capture.pos.len() {
        assert_eq!(capture.pos[i], [0, 0], "untouched pos slot {}", i);
        i += 1;
    }

    assert!(capture.groups[0].as_slice() == b"foobar", "group 0 text");
    assert!(capture.groups[1].as_slice() == b"o", "group 1 text");
    assert!(capture.groups[2].as_slice() == b"ar", "group 2 text");
    i = 3;
    while i < capture.groups.len() {
        assert!(capture.groups[i].is_empty(), "untouched group slot {}", i);
        i += 1;
    }
    return;
}

struct Iterator_Test {
    haystack: &'static [u8],
    pattern: &'static [u8],
    flags: Flags,
    expected: Vec<Capture>,
}

#[test]
fn test_match_iterator() {
    let vectors: [Iterator_Test; 19] = [
        Iterator_Test {
            haystack: b"xxab32ab52xx",
            pattern: br"(ab\d{1})",
            flags: Flags::NONE,
            expected: vec![
                make_capture(&[[2, 5], [2, 5]], &[b"ab3", b"ab3"]),
                make_capture(&[[6, 9], [6, 9]], &[b"ab5", b"ab5"]),
            ],
        },
        Iterator_Test {
            haystack: b"xxfoobarxfoobarxx",
            pattern: b"f(o)ob(ar)",
            flags: Flags::NONE,
            expected: vec![
                make_capture(&[[2, 8], [3, 4], [6, 8]], &[b"foobar", b"o", b"ar"]),
                make_capture(&[[9, 15], [10, 11], [13, 15]], &[b"foobar", b"o", b"ar"]),
            ],
        },
        Iterator_Test {
            haystack: b"aaa",
            pattern: b"a",
            flags: Flags::NONE,
            expected: vec![
                make_capture(&[[0, 1]], &[b"a"]),
                make_capture(&[[1, 2]], &[b"a"]),
                make_capture(&[[2, 3]], &[b"a"]),
            ],
        },
        Iterator_Test {
            haystack: b"aaa",
            pattern: br"\w",
            flags: Flags::NONE,
            expected: vec![
                make_capture(&[[0, 1]], &[b"a"]),
                make_capture(&[[1, 2]], &[b"a"]),
                make_capture(&[[2, 3]], &[b"a"]),
            ],
        },
        Iterator_Test {
            haystack: "aかか".as_bytes(),
            pattern: b".",
            flags: Flags::Unicode,
            expected: vec![
                make_capture(&[[0, 1]], &[b"a"]),
                make_capture(&[[1, 4]], &["か".as_bytes()]),
                make_capture(&[[4, 7]], &["か".as_bytes()]),
            ],
        },
        Iterator_Test {
            haystack: "ゆめ.".as_bytes(),
            pattern: b".",
            flags: Flags::Unicode,
            expected: vec![
                make_capture(&[[0, 3]], &["ゆ".as_bytes()]),
                make_capture(&[[3, 6]], &["め".as_bytes()]),
                make_capture(&[[6, 7]], &[b"."]),
            ],
        },
        // This pattern is not anchored, so this is valid per the new behavior.
        Iterator_Test {
            haystack: b"ababa",
            pattern: b"(?:a|ab)",
            flags: Flags::NONE,
            expected: vec![
                make_capture(&[[0, 1]], &[b"a"]),
                make_capture(&[[2, 3]], &[b"a"]),
                make_capture(&[[4, 5]], &[b"a"]),
            ],
        },
        // Ensure alternation follows expected ordering of left-higher priority.
        Iterator_Test {
            haystack: b"ababa",
            pattern: b"(?:ab|a)",
            flags: Flags::NONE,
            expected: vec![
                make_capture(&[[0, 2]], &[b"ab"]),
                make_capture(&[[2, 4]], &[b"ab"]),
                make_capture(&[[4, 5]], &[b"a"]),
            ],
        },
        // This one is anchored, so only one match.
        // This test ensures the behavior of `Assert_Start` is checking against the start of the string and we haven't just slid the memory string.
        Iterator_Test {
            haystack: b"ababa",
            pattern: b"^(?:a|b)",
            flags: Flags::NONE,
            expected: vec![make_capture(&[[0, 1]], &[b"a"])],
        },
        Iterator_Test {
            haystack: b"ababa",
            pattern: b"a$",
            flags: Flags::NONE,
            expected: vec![make_capture(&[[4, 5]], &[b"a"])],
        },
        // A blank pattern on a blank string is valid and must not loop.
        Iterator_Test {
            haystack: b"",
            pattern: b"",
            flags: Flags::NONE,
            expected: vec![make_capture(&[[0, 0]], &[b""])],
        },
        // These too are valid.
        Iterator_Test {
            haystack: b"a",
            pattern: b"",
            flags: Flags::NONE,
            expected: vec![make_capture(&[[0, 0]], &[b""])],
        },
        Iterator_Test {
            haystack: b"",
            pattern: b"$",
            flags: Flags::NONE,
            expected: vec![make_capture(&[[0, 0]], &[b""])],
        },
        Iterator_Test {
            haystack: b"aaa",
            pattern: b"$",
            flags: Flags::NONE,
            expected: vec![make_capture(&[[3, 3]], &[b""])],
        },
        // Multiline iteration is supported, but it must follow the `^...$` scheme.
        Iterator_Test {
            haystack: b"foo1\nfoo2\r\nfoo3\rfoo4",
            pattern: b"^foo.$",
            flags: Flags::Multiline,
            expected: vec![
                make_capture(&[[0, 5]], &[b"foo1\n"]),
                make_capture(&[[5, 11]], &[b"foo2\r\n"]),
                make_capture(&[[11, 16]], &[b"foo3\r"]),
                make_capture(&[[16, 20]], &[b"foo4"]),
            ],
        },
        Iterator_Test {
            haystack: b"a\nb\n\r",
            pattern: b"^$",
            flags: Flags::Multiline,
            expected: Vec::new(),
        },
        Iterator_Test {
            haystack: b"a\nb\n",
            pattern: b"^$",
            flags: Flags::Multiline,
            expected: Vec::new(),
        },
        Iterator_Test {
            haystack: b"a\nb",
            pattern: b"^$",
            flags: Flags::Multiline,
            expected: Vec::new(),
        },
        Iterator_Test {
            haystack: b"a\nb\na\nb",
            pattern: b"(?:^a$|^b$)",
            flags: Flags::Multiline,
            expected: vec![
                make_capture(&[[0, 2]], &[b"a\n"]),
                make_capture(&[[2, 4]], &[b"b\n"]),
                make_capture(&[[4, 6]], &[b"a\n"]),
                make_capture(&[[6, 7]], &[b"b"]),
            ],
        },
    ];

    let mut vector_index = 0usize;
    while vector_index < vectors.len() {
        let test = &vectors[vector_index];
        let mut it = match create_iterator(test.haystack, test.pattern, test.flags) {
            Ok(value) => value,
            Err(err) => {
                panic!("create_iterator failed for {:?}: {:?}", test.pattern, err);
            }
        };

        let mut expected_index = 0usize;
        loop {
            let found = match_iterator(&mut it);
            let capture = found.0;
            let index = found.1;
            let ok = found.2;
            if !ok {
                break;
            }
            if index >= test.expected.len() {
                panic!(
                    "got more than expected number of captures for {:?} against {:?}",
                    test.haystack, test.pattern
                );
            }
            assert!(
                check_capture(&capture, &test.expected[index]),
                "capture check failed on {:?} against {:?}",
                test.haystack,
                test.pattern
            );
            expected_index += 1;
        }

        assert_eq!(
            it.idx,
            test.expected.len(),
            "expected idx {}, got {} on {:?} against {:?}",
            test.expected.len(),
            it.idx,
            test.haystack,
            test.pattern
        );
        assert_eq!(expected_index, test.expected.len(), "iteration count");
        vector_index += 1;
    }

    let extra: [Iterator_Test; 3] = [
        Iterator_Test {
            haystack: b"a\nb\na\nb",
            pattern: b"^a(?:b|$)",
            flags: Flags::Multiline,
            expected: vec![make_capture(&[[0, 2]], &[b"a\n"])],
        },
        Iterator_Test {
            haystack: b"a\nb\na\nb",
            pattern: b"^ab?$?",
            flags: Flags::Multiline,
            expected: vec![make_capture(&[[0, 2]], &[b"a\n"])],
        },
        Iterator_Test {
            haystack: b"can, can't, 'can't'",
            pattern: br"\b[a-z0-9']+\b",
            flags: Flags::NONE,
            expected: vec![
                make_capture(&[[0, 3]], &[b"can"]),
                make_capture(&[[5, 10]], &[b"can't"]),
                make_capture(&[[13, 18]], &[b"can't"]),
            ],
        },
    ];
    let mut extra_index = 0usize;
    while extra_index < extra.len() {
        let test = &extra[extra_index];
        let mut it = match create_iterator(test.haystack, test.pattern, test.flags) {
            Ok(value) => value,
            Err(err) => panic!("create_iterator failed: {:?}", err),
        };
        loop {
            let found = match_iterator(&mut it);
            if !found.2 {
                break;
            }
            let current = found.1;
            assert!(current < test.expected.len(), "extra capture overflow");
            assert!(
                check_capture(&found.0, &test.expected[current]),
                "extra capture"
            );
        }
        assert_eq!(it.idx, test.expected.len(), "extra iterator idx");
        extra_index += 1;
    }
    return;
}

#[test]
fn test_iterator_reset() {
    let expected = [
        make_capture(&[[0, 1]], &[b"a"]),
        make_capture(&[[1, 2]], &[b"a"]),
        make_capture(&[[2, 3]], &[b"a"]),
    ];

    let mut it = match create_iterator(b"aaa", b"a", Flags::NONE) {
        Ok(value) => value,
        Err(err) => panic!("create_iterator failed: {:?}", err),
    };

    let mut idx = 0usize;
    loop {
        let found = match_iterator(&mut it);
        if !found.2 {
            break;
        }
        assert!(found.1 < expected.len(), "first pass overflow");
        assert!(
            check_capture(&found.0, &expected[found.1]),
            "first pass capture"
        );
        idx += 1;
    }
    assert_eq!(it.idx, expected.len(), "first pass idx");
    assert_eq!(idx, expected.len(), "first pass iterations");

    reset(&mut it);

    let mut iterations = 0usize;
    loop {
        let found = match_iterator(&mut it);
        if !found.2 {
            break;
        }
        iterations += 1;
        assert!(found.1 < expected.len(), "second pass overflow");
        assert!(
            check_capture(&found.0, &expected[found.1]),
            "second pass capture"
        );
    }
    assert_eq!(it.idx, expected.len(), "second pass idx");
    assert_eq!(iterations, expected.len(), "second pass iterations");
    return;
}

#[test]
fn test_tokenizer_error_inside_scan_terminates() {
    let patterns: [&[u8]; 9] = [
        b"#\x00",
        b"#\xff",
        b"a#\x00b",
        b"a{\x00",
        b"a{1\x00}",
        b"a{1,\x00}",
        b"a{1\xff}",
        b"a{\xef\xbb\xbf}",
        b"\\p{\x00\x00\x00",
    ];
    let flag_sets: [Flags; 4] = [
        Flags::NONE,
        Flags::Ignore_Whitespace,
        Flags::Unicode,
        Flags::Ignore_Whitespace | Flags::Unicode | Flags::No_Optimization,
    ];

    let mut pi = 0usize;
    while pi < patterns.len() {
        let pattern = patterns[pi];
        let mut fi = 0usize;
        while fi < flag_sets.len() {
            let flags = flag_sets[fi];
            if create(pattern, flags).is_ok() {
                panic!("expected error for {:?} with flags {:?}", pattern, flags);
            }
            fi += 1;
        }
        pi += 1;
    }
    return;
}

#[test]
fn test_write_node_frees_its_alternation_list() {
    let node = match parser::parse(b"a|b|c", Flags::NONE) {
        Ok(value) => value,
        Err(err) => panic!("parse failed: {:?}", err),
    };

    let mut out: Vec<u8> = Vec::new();
    parser::write_node(&mut out, &node);
    assert!(
        out.as_slice() == "《《a|b》|c》".as_bytes(),
        "write_node output: {:?}",
        out
    );
    return;
}

#[test]
fn test_repetition_at_the_limit_still_compiles() {
    check_expression(b"^a{3}$", b"aaa", &[b"aaa"]);
    check_expression(b"^a{,3}$", b"aa", &[b"aa"]);
    check_expression(b"^a{2,}$", b"aaaa", &[b"aaaa"]);
    check_expression(b"^a{1,3}$", b"aaa", &[b"aaa"]);

    match create(b"a{1000}", Flags::NONE) {
        Ok(_) => {}
        Err(err) => panic!("expected a{{1000}} to compile, got {:?}", err),
    }
    return;
}

// Rust allocation is infallible and ownership prevents partial leaks, so there is no equivalent failure-injection test. The normal allocation shape is covered by `test_preallocated_capture`.

#[test]
fn test_benchmark_expensive_for_backtrackers_vectors() {
    let counts: [usize; 4] = [8, 16, 32, 64];
    let mut ci = 0usize;
    while ci < counts.len() {
        let count = counts[ci];
        let mut pattern: Vec<u8> = Vec::with_capacity(3 * count);
        let mut i = 0usize;
        while i < 2 * count {
            if (i & 1) == 0 {
                pattern.push(b'a');
            } else {
                pattern.push(b'?');
            }
            i += 1;
        }
        i = 0;
        while i < count {
            pattern.push(b'a');
            i += 1;
        }
        let haystack: Vec<u8> = vec![b'a'; count];

        let rex = match create(&pattern, Flags::NONE) {
            Ok(value) => value,
            Err(err) => panic!("create failed for count {}: {:?}", count, err),
        };
        let result = match_and_allocate_capture(&rex, &haystack);
        assert!(result.1, "expected match for count {}", count);
        assert_eq!(
            result.0.pos[0],
            [0, count],
            "capture span for count {}",
            count
        );
        ci += 1;
    }
    return;
}

#[test]
fn test_benchmark_global_capture_end_word() {
    let expr: &[u8] = b"Hellope World!";
    let size = 2 * 1024;
    let mut data: Vec<u8> = vec![b'x'; size];
    let start = size - expr.len();
    let mut i = 0usize;
    while i < expr.len() {
        data[start + i] = expr[i];
        i += 1;
    }

    let rex = match create(expr, Flags::NONE) {
        Ok(value) => value,
        Err(err) => panic!("create failed: {:?}", err),
    };
    let result = match_and_allocate_capture(&rex, &data);
    assert!(result.1, "expected match at end of ascii block");
    assert_eq!(result.0.pos[0], [start, size], "capture span");
    return;
}

#[test]
fn test_benchmark_global_capture_end_word_unicode() {
    let needle: &[u8] = "こにちは".as_bytes();
    let size = 2 * 1024;
    let mut data: Vec<u8> = vec![0; size];
    let start = size - needle.len();
    let mut i = 0usize;
    while i < needle.len() {
        data[start + i] = needle[i];
        i += 1;
    }

    let rex = match create("こにちは".as_bytes(), Flags::Unicode) {
        Ok(value) => value,
        Err(err) => panic!("create failed: {:?}", err),
    };
    let result = match_and_allocate_capture(&rex, &data);
    assert!(result.1, "expected match at end of unicode block");
    assert!(
        result.0.groups[0].as_slice() == needle,
        "capture group text"
    );
    return;
}

#[test]
fn test_benchmark_alternations() {
    let expr: &[u8] = br"a(?:bb|cc|dd|ee|ff)";
    let size = 2 * 1024;
    let data: Vec<u8> = vec![b'a'; size];
    let rex = match create(expr, Flags::No_Capture) {
        Ok(value) => value,
        Err(err) => panic!("create failed: {:?}", err),
    };
    let result = match_and_allocate_capture(&rex, &data);
    assert!(!result.1, "expected no match over only 'a's");
    return;
}

#[test]
fn test_benchmark_classes() {
    let expr: &[u8] = br"[\w\d]+";
    let needle: &[u8] = b"0123456789abcdef";
    let size = 1024;
    let mut data: Vec<u8> = vec![b' '; size];
    let start = size - needle.len();
    let mut i = 0usize;
    while i < needle.len() {
        data[start + i] = needle[i];
        i += 1;
    }
    let rex = match create(expr, Flags::NONE) {
        Ok(value) => value,
        Err(err) => panic!("create failed: {:?}", err),
    };
    let result = match_and_allocate_capture(&rex, &data);
    assert!(result.1, "expected match at end of spaces");
    assert_eq!(result.0.pos[0], [start, size], "capture span");
    assert!(
        result.0.groups[0].as_slice() == needle,
        "capture group text"
    );
    return;
}

#[test]
fn test_debug_trace_smoke() {
    let rex = match create(br"a(b|c)*$", Flags::NONE) {
        Ok(value) => value,
        Err(err) => panic!("create failed: {:?}", err),
    };
    let mut out: Vec<u8> = Vec::new();
    compiler::trace(&mut out, &rex.program);
    assert!(!out.is_empty(), "trace output should not be empty");
    let targets = compiler::get_jump_targets(&rex.program);
    assert!(
        !targets.is_empty(),
        "compiled program should have jump targets"
    );
    return;
}
