//! End-to-end tests of the `jsonfmt` one-pass formatter binary.

use std::io::Write;
use std::process::{Command, Stdio};

fn format(args: &[&str], input: &[u8]) -> (i32, Vec<u8>, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jsonfmt"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.as_mut().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    let code = out.status.code().unwrap_or(-1);
    (
        code,
        out.stdout,
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn test_file(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/tests/{}", env!("CARGO_MANIFEST_DIR"), name)).unwrap()
}

fn expected(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/expected/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    ))
    .unwrap()
}

#[test]
fn formats_the_reference_documents() {
    for name in [
        "optcommas.json",
        "numbers.json",
        "nonascii.json",
        "anim.json",
    ] {
        let (code, out, err) = format(&[], &test_file(name));
        assert_eq!(code, 0, "{}: {}", name, err);
        assert_eq!(
            out,
            expected(&format!("{}.fmt", name)),
            "formatted {} diverged",
            name
        );
    }
}

#[test]
fn compact_mode() {
    let (code, out, err) = format(&["-c"], &test_file("optcommas.json"));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, expected("optcommas.json.fmt.compact"));
}

#[test]
fn escapes() {
        // \xNN escapes of control characters; \u escapes of non-ASCII
    let (code, out, _) = format(&["-e", "-a", "-u"], &test_file("bytes.json"));
    assert_eq!(code, 0);
    assert_eq!(out, expected("bytes.json.fmt.eau"));

    let (code, out, _) = format(&["-a", "-u"], &test_file("utf16.json"));
    assert_eq!(code, 0);
    assert_eq!(out, expected("utf16.json.fmt.au"));

    let (code, out, _) = format(&["-e", "-a"], &test_file("nonascii.json"));
    assert_eq!(code, 0);
    assert_eq!(out, expected("nonascii.json.fmt.ea"));
}

#[test]
fn custom_indent() {
    let (code, out, err) = format(&["-i", ".."], &test_file("optcommas.json"));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, expected("optcommas.json.fmt.i2"));

        // an empty indent still prints newlines
    let (code, out, _) = format(&["-i", ""], &test_file("2.json"));
    assert_eq!(code, 0);
    assert_eq!(out, b"[\ntrue\n]\n");
}

#[test]
fn bare_words_are_quoted() {
    let (code, out, _) = format(&[], b"loadsound sfx_warning \"sfx/warning.ogg\"");
    assert_eq!(code, 0);
    assert_eq!(
        String::from_utf8_lossy(&out),
        "\"loadsound\"\n\"sfx_warning\"\n\"sfx/warning.ogg\"\n"
    );
}

#[test]
fn missing_commas_are_repaired() {
        // lenient by default: missing commas are accepted and commas are printed instead
    let (code, out, _) = format(&[], b"[\"a\" \"b\"]");
    assert_eq!(code, 0);
    assert_eq!(String::from_utf8_lossy(&out), "[\n\t\"a\",\n\t\"b\"\n]\n");

        // with restricted commas the missing one ends the list and the next value is then unexpected; the partial output is still printed
    let (code, out, err) = format(&["-sc"], b"[\"a\" \"b\"]");
    assert_eq!(code, 1);
    assert_eq!(out, b"[\n\t\"a\"\n");
    assert_eq!(err.trim(), "jsonfmt:1:6: expected ]");

        // trailing commas are refused under -sC
    let (code, out, err) = format(&["-sC"], b"[1,]");
    assert_eq!(code, 1);
    assert_eq!(out, b"[\n\t1,\n\t");
    assert_eq!(err.trim(), "jsonfmt:1:5: expected value");
}

#[test]
fn single_quoted_strings() {
        // single quotes are fine by default
    let (code, out, _) = format(&[], b"['q']");
    assert_eq!(code, 0);
    assert_eq!(String::from_utf8_lossy(&out), "[\n\t\"q\"\n]\n");

        // and are refused under -ss (bare words are unaffected)
    let (code, out, err) = format(&["-ss"], b"['a']");
    assert_eq!(code, 1);
    assert_eq!(out, b"[");
    assert_eq!(err.trim(), "jsonfmt:1:2: single-quoted strings not allowed");
    let (code, out, _) = format(&["-ss"], b"[a]");
    assert_eq!(code, 0);
    assert_eq!(String::from_utf8_lossy(&out), "[\n\t\"a\"\n]\n");
}

#[test]
fn comments() {
        // comments are fine by default
    let (code, out, _) = format(&[], b"1 /*x*/ 2 //y\n3 #z\n");
    assert_eq!(code, 0);
    assert_eq!(String::from_utf8_lossy(&out), "1\n2\n3\n");

        // and are refused under -sm
    let (code, out, err) = format(&["-sm"], b"1 /*x*/");
    assert_eq!(code, 1);
    assert_eq!(out, b"1");
    assert_eq!(err.trim(), "jsonfmt:1:4: comments not allowed");

    let (code, _, err) = format(&["-sm"], b"1 //y");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:4: comments not allowed");

    let (code, _, err) = format(&["-sm"], b"1 #y");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:4: comments not allowed");

        // unterminated block comment
    let (code, _, err) = format(&[], b"1 /*x");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:7: unexpected EOF in /*-like comment");
}

#[test]
fn extra_closing_braces_are_ignored() {
    let (code, out, err) = format(&[], b"[]][][]");
    assert_eq!(code, 0, "{}", err);
    assert_eq!(String::from_utf8_lossy(&out), "[]\n[]\n[]\n");

        // under -sb they pass through and are unexpected
    let (code, out, err) = format(&["-sb"], b"]");
    assert_eq!(out, b"");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:1: expected value");

        // a missing closing bracket reports the unexpected end of input
    let (code, _, err) = format(&[], b"[1");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:4: expected value");
}

#[test]
fn broken_rune_is_fatal() {
        // the broken rune inside the very first string aborts before anything is printed
    let (code, out, err) = format(&[], &test_file("utf8_broken.json"));
    assert_eq!(code, 1);
    assert_eq!(out, Vec::<u8>::new());
    assert_eq!(err.trim(), "jsonfmt:1:2: bad rune");

    let (code, _, err) = format(&[], &test_file("utf8_broken_surrogated800.json"));
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:1: bad rune");
}

#[test]
fn number_errors() {
        // a `.` without digits
    let (code, _, err) = format(&[], &test_file("error1.json"));
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:3:1: expected decimal digit");

        // a missing value
    let (code, _, err) = format(&[], &test_file("error2.json"));
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:2:8: expected value");

        // odd literals keep parsing; a leading `+` and the exponent `+` are dropped, the exponent marker and hex digits are normalized
    let (code, out, _) = format(&[], b"[+1, -1, .5, 5., 1E+5, 0x2F, 0b101, 007, -0]");
    assert_eq!(code, 0);
    assert_eq!(
        String::from_utf8_lossy(&out),
        "[\n\t1,\n\t-1,\n\t.5,\n\t5.,\n\t1e5,\n\t0x2f,\n\t0b101,\n\t007,\n\t-0\n]\n"
    );
}

#[test]
fn argument_errors() {
        // missing -i argument
    let (code, _, err) = format(&["-i"], b"");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt: missing argument for -i");

        // unknown flag
    let (code, _, err) = format(&["-x"], b"");
    assert_eq!(code, 2);
    assert_eq!(err.trim(), "jsonfmt: unknown flag -x");
}

#[test]
fn escapes_in_strings() {
        // \uXXXX surrogate pairs, unknown escapes stand for themselves
    let (code, out, _) = format(
        &["-a"],
        br#"["\ud83c\udf00", "\u00e9", "\n", "\x41", "\101", "\a\v\e", "A\qB"]"#,
    );
    assert_eq!(code, 0);
    assert_eq!(
        String::from_utf8_lossy(&out),
                // \101 has no meaning here: the digits stand for themselves; control characters are not escaped without -e
        "[\n\t\"\\ud83c\\udf00\",\n\t\"\\u00e9\",\n\t\"\n\",\n\t\"A\",\n\t\"101\",\n\t\"\u{7}\u{b}\u{1b}\",\n\t\"AqB\"\n]\n"
    );
    let (code, out, _) = format(&["-e"], br#"["\a\v\e"]"#);
    assert_eq!(code, 0);
    assert_eq!(String::from_utf8_lossy(&out), "[\n\t\"\\a\\v\\e\"\n]\n");

        // lone surrogates are refused
    let (code, _, err) = format(&[], br#"["\ud800"]"#);
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:9: invalid \\uXXXX\\uXXXX");

        // noncharacters are refused
    let (code, _, err) = format(&[], br#"["\uffff"]"#);
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:8: invalid code point in escape");

        // unterminated strings and strings with a trailing backslash
    let (code, _, err) = format(&[], b"\"abc");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:5: eof in string");
    let (code, _, err) = format(&[], b"\"a\\");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:4: eof in string");
}

#[test]
fn empty_and_broken_objects() {
    let (code, out, err) = format(&[], b"{}");
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, b"{}\n");

    let (code, out, err) = format(&[], b"{  }");
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, b"{}\n");

        // a key must be a string; the partial output is flushed before the error
    let (code, out, err) = format(&[], b"{1}");
    assert_eq!(code, 1);
    assert_eq!(out, b"{\n"); // the newline is printed before the key is checked
    assert_eq!(err.trim(), "jsonfmt:1:2: expected string");
}

#[test]
fn restricted_colons() {
        // the colon is optional by default...
    let (code, out, err) = format(&[], b"{\"a\" 1 }");
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, b"{\n\t\"a\": 1\n}\n");

        // ... and required under -sn; the input `:` is only checked on input
    let (code, out, err) = format(&["-sn"], b"{\"a\" 1}");
    assert_eq!(code, 1);
    assert_eq!(out, b"{\n\t\"a\": ");
    assert_eq!(err.trim(), "jsonfmt:1:6: expected colon");

        // the printer itself always prints `:`
    let (code, out, _) = format(&["-sn"], b"{\"a\": 1}");
    assert_eq!(code, 0);
    assert_eq!(out, b"{\n\t\"a\": 1\n}\n");
}

#[test]
fn unexpected_tokens() {
        // a lone `/` is not a comment and cannot start a value
    let (code, out, err) = format(&[], b"/ 1");
    assert_eq!(out, b"");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:1: expected value");

        // bare non-ASCII runes cannot start a value either
    let (code, _, err) = format(&[], "é".as_bytes());
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:1: expected value");
}

#[test]
fn comment_forms_in_the_formatter() {
        // a hash comment may run to the end of the input
    let (code, out, _) = format(&[], b"1 #x");
    assert_eq!(code, 0);
    assert_eq!(out, b"1\n");

        // star runs are handled inside block comments
    for doc in [
        "1 /*x*/",
        "1 /**/",
        "1 /***/",
        "1 /**//**/",
        "1 /* * x * */",
    ] {
        let (code, out, err) = format(&[], doc.as_bytes());
        assert_eq!(code, 0, "{}: {}", doc, err);
        assert_eq!(out, b"1\n", "{}", doc);
    }

        // block comments spanning lines
    let (code, out, _) = format(&[], b"[/*a\nb*/1]");
    assert_eq!(code, 0);
    assert_eq!(out, b"[\n\t1\n]\n");
}

#[test]
fn number_escape_errors() {
        // hex after 0x
    let (code, out, err) = format(&[], b"[0xg]");
    assert_eq!(out, b"[");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:4: expected hex digit after 0x or 0X");

        // binary digits are checked too
    let (code, _, err) = format(&[], b"[0b2]");
    assert_eq!(code, 1);
    assert_eq!(
        err.trim(),
        "jsonfmt:1:4: expected binary digit after 0b or 0B"
    );

        // no digits after the fraction point
    let (code, _, err) = format(&[], b"[.]");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:3: expected decimal digit");

        // no digits after the exponent marker
    let (code, _, err) = format(&[], b"[1e]");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:4: expected decimal digit");
    let (code, _, err) = format(&[], b"[1e+]");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:5: expected decimal digit");

        // \\x and \\u escapes need their digits; end of input counts as a column
    let (code, _, err) = format(&[], br#"["\u12"]"#);
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:7: expected hex digit after \\x");
    let (code, _, err) = format(&[], br#"["\x4"]"#);
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:6: expected hex digit after \\x");

        // a surrogate half demands its pair
    let (code, _, err) = format(&[], br#""\ud800x""#);
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:8: invalid \\uXXXX\\uXXXX");

        // ... and the pair arithmetic yields the same rune as the reference
    let (code, out, _) = format(&[], br#""\ud800\ud83d""#);
    assert_eq!(code, 0);
    assert_eq!(out, "\"\u{FC3D}\"\n".as_bytes());
}

#[test]
fn string_escape_printing() {
        // control characters are printed raw without -e octal escapes do not exist in the formatter: the digits after \0 stand for themselves
    let (code, out, _) = format(&[], br#"["\t\a\001", "a\nb"]"#);
    assert_eq!(code, 0);
    assert_eq!(out, b"[\n\t\"\t\x07001\",\n\t\"a\nb\"\n]\n");

        // ... and become escapes with -e; \\xNN uses upper or lower case
    let (code, out, _) = format(&["-e"], br#"["\x7f\x01\t\b\r\f\a\v\e\n\x00"]"#);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        b"[\n\t\"\\x7f\\x01\\t\\b\\r\\f\\a\\v\\e\\n\\x00\"\n]\n"
    );
    let (code, out, _) = format(&["-e", "-u"], br#"["\x7f\x01"]"#);
    assert_eq!(code, 0);
    assert_eq!(out, b"[\n\t\"\\x7F\\x01\"\n]\n");

        // non-ASCII only escapes with -a; bare non-ASCII runes are not values
    let (code, out, _) = format(&[], b"\"\xc3\xa9\"");
    assert_eq!(code, 0);
    assert_eq!(out, b"\"\xc3\xa9\"\n");
    let (code, out, _) = format(&["-a"], b"\"\xc3\xa9\"");
    assert_eq!(code, 0);
    assert_eq!(out, b"\"\\u00e9\"\n");
    let (code, _, err) = format(&[], "\u{e9}".as_bytes());
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:1: expected value");

        // quotes and backslashes are always escaped
    let (code, out, _) = format(&[], br#""a\b\"c""#);
    assert_eq!(code, 0);
    assert_eq!(out, b"\"a\\\"c\"\n");

        // empty strings round-trip
    let (code, out, _) = format(&[], b"\"\"");
    assert_eq!(code, 0);
    assert_eq!(out, b"\"\"\n");
}

#[test]
fn nul_bytes_are_skipped() {
        // NUL runes act as whitespace between tokens...
    let (code, out, _) = format(&[], b"[1\x00,\x002]");
    assert_eq!(code, 0);
    assert_eq!(out, b"[\n\t1,\n\t2\n]\n");

        // ... but stay inside strings
    let (code, out, _) = format(&[], b"\"a\x00b\"");
    assert_eq!(code, 0);
    assert_eq!(out, b"\"a\x00b\"\n");
}

#[test]
fn write_errors_are_fatal() {
        // when the standard output goes away mid-write, the formatter reports an output error and exits; feed enough data that writing cannot fit into the pipe buffer before the reader side is dropped
    let data = std::fs::read(format!(
        "{}/tests/onepiece.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_jsonfmt"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&data);
        let _ = stdin.flush();
    });
        // closing the reader end makes the formatter's writes fail
    child.stdout.take().unwrap();
    let status = child.wait().unwrap();
    writer.join().unwrap();
    assert_eq!(status.code(), Some(1), "expected the output error exit");
}

#[test]
fn braces_pass_through_under_sb() {
        // with -sb the braces and brackets are passed through without the nesting bookkeeping, so balanced input still formats
    let (code, out, err) = format(&["-sb"], b"[]{ }");
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, b"[]\n{}\n");

        // ... and stray closers are unexpected values
    let (code, _, err) = format(&["-sb"], b"]");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:1: expected value");
    let (code, _, err) = format(&["-sb"], b"}");
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:1: expected value");
}

#[test]
fn surrogate_pair_second_half_checks() {
        // the pair must be introduced by `\u`
    let (code, _, err) = format(&[], br#""\ud800\y""#);
    assert_eq!(code, 1);
    assert_eq!(err.trim(), "jsonfmt:1:9: invalid \\uXXXX\\uXXXX");

        // longer fractions and exponents keep every digit
    let (code, out, err) = format(&[], b"[1.25e30]");
    assert_eq!(code, 0, "{}", err);
    assert_eq!(String::from_utf8_lossy(&out), "[\n\t1.25e30\n]\n");
}
