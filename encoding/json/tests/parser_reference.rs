//! Parse-and-print reference tests.
//! The expected outputs in `tests/expected/*.print` are byte-exact references for the lenient dialect the parser accepts and the printer emits: comments, single quoted strings (when allowed), optional commas, bare identifiers as strings, prefixed numbers and all of the printer's escaping and layout options.

use tinyjson::error::ErrorCode;

use tinyjson::value::Value;
use tinyjson::{print_value, Error, ParseFlags, Parser, PrintFlags};

const PARSE_FLAGS: ParseFlags = ParseFlags::OPTCOMMA
    .union(ParseFlags::OPTCOLON)
    .union(ParseFlags::USEREPCHR)
    .union(ParseFlags::COMMENTS)
    .union(ParseFlags::IDENTSTR);

const PRINT_FLAGS: PrintFlags = PrintFlags::ESCCTRL
    .union(PrintFlags::OPTCOLONS)
    .union(PrintFlags::ARROPTCOMMAS)
    .union(PrintFlags::OBJOPTCOMMAS)
    .union(PrintFlags::ARRNOCOMMAS)
    .union(PrintFlags::OBJNOCOMMAS)
    .union(PrintFlags::OPTIMIZE_STRS);

/// Files small enough to compare byte for byte with the expected output.
const EXACT_FILES: &[&str] = &[
    "0.json",
    "1.json",
    "2.json",
    "3.json",
    "4.json",
    "anim.json",
    "bytes.json",
    "cmd.json",
    "nl.json",
    "nonascii.json",
    "numbers.json",
    "optcommas.json",
    "simple.json",
    "simple_err.json",
    "withcomments.json",
    "withcomments2.json",
    "withcomments2_err.json",
    "utf16.json",
];

/// Files big enough that only their round-trip stability is checked.
const ROUNDTRIP_FILES: &[&str] = &["large.json", "onepiece.json"];

fn read_test_file(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/tests/{}", env!("CARGO_MANIFEST_DIR"), name)).unwrap()
}

fn read_expected(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/expected/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    ))
    .unwrap()
}

fn parse(data: &[u8], flags: ParseFlags) -> Result<Option<tinyjson::Value>, Error> {
    Parser::new(data).parse(flags)
}

/// Parse and print with the reference flag set, returning the output bytes.
fn parse_and_print(data: &[u8]) -> Vec<u8> {
    let val = parse(data, PARSE_FLAGS).expect("the file must parse");
    let val = val.expect("the file is not empty");
    let mut out = Vec::new();
    print_value(&mut out, &val, 0, Some("  "), PRINT_FLAGS).unwrap();
    out
}

#[test]
fn exact_output_matches_reference() {
    for name in EXACT_FILES {
        let out = parse_and_print(&read_test_file(name));
        let expected = read_expected(&format!("{}.print", name));
        assert_eq!(
            out,
            expected,
            "printing {} diverged; got:\n{}",
            name,
            String::from_utf8_lossy(&out)
        );
    }
}

#[test]
fn large_files_roundtrip_stably() {
    for name in ROUNDTRIP_FILES {
        let data = read_test_file(name);
        let val = parse(&data, PARSE_FLAGS)
            .expect("the file must parse")
            .unwrap();
        let mut printed = Vec::new();
        print_value(&mut printed, &val, 0, Some("  "), PRINT_FLAGS).unwrap();

                // the printed form parses again into an equal value tree
        let val2 = parse(&printed, PARSE_FLAGS)
            .expect("the output must reparse")
            .unwrap();
        let mut printed2 = Vec::new();
        print_value(&mut printed2, &val2, 0, Some("  "), PRINT_FLAGS).unwrap();

        assert_eq!(printed, printed2);

                // spot check: the values are containers with content
        match &val {
            tinyjson::Value::Array(vals) => assert!(!vals.is_empty(), "{}", name),
            tinyjson::Value::Object(obj) => assert!(!obj.pairs.is_empty(), "{}", name),
            _ => panic!("expected a top-level container in {}", name),
        }
    }
}

#[test]
fn errors() {
        // `{"a": .}`: `.` needs digits after it
    let err = parse(read_test_file("error1.json").as_slice(), PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::NumDigit);
    assert_eq!(err.line, 3);
    assert_eq!(err.column, 1);

        // `{"a": ,}`: a value is expected
    let err = parse(read_test_file("error2.json").as_slice(), PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Val);
    assert_eq!(err.line, 2);
    assert_eq!(err.column, 8);
    assert_eq!(err.to_string(), "expected value near line 2, column 8");

        // broken UTF-8 without replacement: an invalid rune is reported
    let flags = PARSE_FLAGS.remove(ParseFlags::USEREPCHR);
    for (name, line, column) in [
        ("utf8_broken.json", 1, 2),
        ("utf8_broken1.json", 1, 2),
        ("utf8_broken_surrogated800.json", 1, 1),
    ] {
        let err = parse(read_test_file(name).as_slice(), flags).unwrap_err();
        assert_eq!(err.code(), ErrorCode::BadRune, "{}", name);
        assert_eq!(err.line, line, "{}", name);
        assert_eq!(err.column, column, "{}", name);
    }
}

#[test]
fn broken_utf8_is_replaced_and_resynchronized() {
    for name in [
        "utf8_broken.json",
        "utf8_broken1.json",
        "utf8_broken_surrogated800.json",
    ] {
        let out = parse_and_print(&read_test_file(name));
        let expected = read_expected(&format!("{}.replaced", name));
        assert_eq!(out, expected, "printing {} with replacement diverged", name);
    }
}

#[test]
fn empty_input_has_no_value() {
    assert_eq!(parse(b"", PARSE_FLAGS).unwrap(), None);
    assert_eq!(parse(b"  \n\t ", PARSE_FLAGS).unwrap(), None);
}

#[test]
fn surrogate_escapes() {
        // a lone surrogate half demands a pair
    let err = parse(b"\"\\ud800\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::UEsc2);

        // a pair composes the rune and noncharacters are invalid in escapes
    let val = parse(b"\"\\ud83d\\ude00\"", PARSE_FLAGS).unwrap().unwrap();
    assert_eq!(val.as_str(), Some("\u{1F600}"));
    let err = parse(b"\"\\uffff\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::UBadC);
}

#[test]
fn comma_restrictions() {
    let flags = ParseFlags::EMPTY.union(ParseFlags::IDENTSTR);

        // lenient by default: a missing comma joins the elements
    let val = parse(b"[\"one\" \"two\"]", flags).unwrap().unwrap();
    assert_eq!(val.as_array().map(|a| a.len()), Some(2));

        // with restricted commas only optional (trailing) ones are tolerated
    let restricted = flags.union(ParseFlags::RESTRICTED_COMMAS);
    assert!(parse(b"[\"one\" \"two\"]", restricted).is_err());
    assert!(parse(b"[\"one\", \"two\",]", restricted).is_ok());

        // with very restricted commas even the trailing comma is an error
    let very = flags.union(ParseFlags::VERY_RESTRICTED_COMMAS);
    assert!(parse(b"[\"one\", \"two\",]", very).is_err());
    assert!(parse(b"[\"one\", \"two\"]", very).is_ok());
}

#[test]
fn colon_options() {
        // `:` is required by default
    assert!(parse(b"{\"a\" 1}", ParseFlags::EMPTY).is_err());
        // ... unless optional
    assert!(parse(b"{\"a\" 1}", ParseFlags::EMPTY.union(ParseFlags::OPTCOLON)).is_ok());
}

#[test]
fn string_forms() {
    let flags = ParseFlags::EMPTY.union(ParseFlags::IDENTSTR);

        // unknown identifiers may stand for strings
    let val = parse(b"falsee", flags).unwrap().unwrap();
    assert_eq!(val.as_str(), Some("falsee"));
        // ... but not without the flag
    assert!(parse(b"falsee", ParseFlags::EMPTY).is_err());

        // single quotes need their own flag
    assert!(parse(b"{'q': 1}", ParseFlags::EMPTY.union(ParseFlags::SQSTRINGS)).is_ok());
    assert!(
        parse(b"{'q': 1}", ParseFlags::EMPTY.union(ParseFlags::SQSTRINGS))
            .unwrap()
            .unwrap()
            .get("q")
            .unwrap()
            .number_literal()
            == Some("1")
    );
    assert!(parse(b"{'q': 1}", ParseFlags::EMPTY).is_err());

        // raw newlines inside string literals are normalized to \n
    let val = parse(b"\"a\r\nb\"", ParseFlags::EMPTY).unwrap().unwrap();
    assert_eq!(val.as_str(), Some("a\nb"));
}

#[test]
fn number_lexemes_are_kept() {
    let flags = ParseFlags::EMPTY;
        // leading + is dropped, the exponent marker is normalized, hexadecimal digits stay lower case
    let cases: &[(&[u8], &str, bool)] = &[
        (b"+5", "5", false),
        (b"-5", "-5", false),
        (b".5", ".5", true),
        (b"5.", "5.", true),
        (b"1E+5", "1e5", true),
        (b"0X2F", "0x2f", false),
        (b"0b1010", "0b1010", false),
        (b"0077", "0077", false),
    ];
    for &(input, literal, is_flt) in cases {
        let val = parse(input, flags).unwrap().unwrap();
        if is_flt {
            assert_eq!(val, tinyjson::Value::Flt(literal.into()), "{:?}", input);
        } else {
            assert_eq!(val, tinyjson::Value::Int(literal.into()), "{:?}", input);
        }
    }
}

#[test]
fn field_unification() {
        // repeated keys unify by default: the last value wins, order is kept
    let val = parse(b"{\"a\": 1, \"b\": 2, \"a\": 3}", ParseFlags::EMPTY)
        .unwrap()
        .unwrap();
    let obj = val.as_object().unwrap();
    assert_eq!(obj.pairs.len(), 2);
    assert_eq!(
        obj.find_pair("a").unwrap().value.number_literal(),
        Some("3")
    );
    assert_eq!(
        obj.find_pair("b").unwrap().value.number_literal(),
        Some("2")
    );

        // without unification duplicates stay
    let flags = ParseFlags::EMPTY.union(ParseFlags::OBJNOUNIF);
    let val = parse(b"{\"a\": 1, \"a\": 3}", flags).unwrap().unwrap();
    let obj = val.as_object().unwrap();
    assert_eq!(obj.pairs.len(), 2);
    assert_eq!(
        obj.find_pair("a").unwrap().value.number_literal(),
        Some("1")
    );
}

#[test]
fn path_selection() {
    use tinyjson::pathval;
    use tinyjson::value::Object;

    let val = parse(read_test_file("1.json").as_slice(), PARSE_FLAGS)
        .unwrap()
        .unwrap();

    let selected = pathval(&val, ".titles[0]").unwrap();
    let mut out = Vec::new();
    print_value(&mut out, selected, 0, Some("  "), PrintFlags::EMPTY).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out),
        "{\n  \"names\": [\n    \"Stopover\"\n  ],\n  \"kind\": \"title\",\n  \"additional_kind\": \"tv-1\",\n  \"status\": \"marked\",\n  \"nrepeatitions\": 0,\n  \"nepisodes\": null,\n  \"now\": {\n    \"episode\": 7,\n    \"hour\": 0,\n    \"minute\": 0\n  }\n}\n"
    );

        // paths over plain and non-ASCII field names work alike
    let mut obj = Object::default();
    obj.add("пр", Value::Int("7".into()), false);
    let doc = Value::Object(obj);
    assert_eq!(pathval(&doc, ".'пр'").unwrap().number_literal(), Some("7"));

        // selector errors
    assert_eq!(pathval(&val, ".nosuchkey"), Err(ErrorCode::ObjNoEnt));
    assert_eq!(pathval(&val, ".titles[99]"), Err(ErrorCode::BadIdx));
    assert_eq!(pathval(&val, "[0].titles"), Err(ErrorCode::IndexType));
}

#[test]
fn empty_objects_and_arrays() {
        // empty containers skip their member/element lists entirely
    assert_eq!(
        parse(b"{}", PARSE_FLAGS).unwrap().unwrap(),
        Value::newobject()
    );
    assert_eq!(
        parse(b"[ ]", PARSE_FLAGS).unwrap().unwrap(),
        Value::newarray()
    );
    assert_eq!(
        parse(b"{\"a\": {}, \"b\": [[]]}", PARSE_FLAGS)
            .unwrap()
            .unwrap()
            .as_object()
            .map(|o| o.pairs.len()),
        Some(2)
    );
}

#[test]
fn trailing_content() {
        // a value followed by anything else is an "expected end of file" error, reported at the start of the offending token; zero counters (the very start of the input) are clamped to one
    let err = parse(b"1 2", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Eof);
    assert_eq!(err.line, 1); // was 0 before the clamp
                                                          // the column counts the peeked whitespace twice: it was counted when read first and again when the pushed-back rune was re-read
    assert_eq!(err.column, 4);
    let err2 = parse(b"1\n2", PARSE_FLAGS).unwrap_err();
    assert_eq!(err2.line, 2); // the line break re-counts once, too
    assert_eq!(err2.column, 1);
}

#[test]
fn lexer_error_paths() {
        // 0x followed by a non-hex digit
    let err = parse(b"[0xg]", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::NumXDigit);
    assert_eq!(err.column, 4); // reported at the current position

        // binary digits are checked after 0b as well
    let err = parse(b"[0b2]", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::NumXDigit);

        // no digits after the decimal point
    let err = parse(b"[.]", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::NumDigit);
    let err = parse(b"[-.]", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::NumDigit);

        // an exponent without digits
    let err = parse(b"[1e+]", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::NumDigit);
    let err = parse(b"[1.e+]", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::NumDigit);

        // a lone `-` reads as the integer "-" (see AGENTS.md on number lexemes)
    assert_eq!(
        parse(b"[-]", PARSE_FLAGS).unwrap().unwrap(),
        Value::Array(vec![Value::Int("-".into())])
    );
    assert_eq!(
        parse(b"[+]", PARSE_FLAGS).unwrap().unwrap(),
        Value::Array(vec![Value::Int("".into())])
    );
}

#[test]
fn string_escape_errors() {
        // octal and hex escapes
    assert_eq!(
        parse(b"\"\\4\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some("\u{0004}")
    );
        // three digits as long as the value stays within a byte
    assert_eq!(
        parse(b"\"\\101\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some("A")
    );
        // "\400" would overflow on the third digit: only two apply and the third one comes back as a plain character
    assert_eq!(
        parse(b"\"\\400\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some(" 0")
    );
        // "\4000": the escape takes the 4 and one 0, the remaining zeros are plain characters
    assert_eq!(
        parse(b"\"\\4000\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some(" 00")
    );
        // one digit only: the next rune is given back
    assert_eq!(
        parse(b"\"\\7x\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some("\u{0007}x")
    );

        // hex escape errors
    let err = parse(b"\"\\xg\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::XDigit);
    let err = parse(b"\"\\x\"", PARSE_FLAGS).unwrap_err(); // input ends
    assert_eq!(err.code(), ErrorCode::XDigit);

        // \\uXXXX errors
    let err = parse(b"\"\\ug\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::XDigit);
    let err = parse(b"\"\\u\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::XDigit);
        // a surrogate half demands its pair
    let err = parse(b"\"\\udc00\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::UEsc2);
    let err = parse(b"\"\\ud800x\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::UEsc2);
    let err = parse(b"\"\\ud8009\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::UEsc2);
        // two halves join into a too-big value
    let err = parse(b"\"\\udfff\\udfff\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::UBadC);
        // \xff bytes in escapes become the corresponding codepoints
    assert_eq!(
        parse(b"\"\\xff\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some("\u{00FF}")
    );

        // unknown escapes keep the character as-is
    assert_eq!(
        parse(b"\"\\q\\z\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some("qz")
    );
        // an embedded NUL stays in the string
    assert_eq!(
        parse(b"\"a\\0b\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some("a\0b")
    );
}

#[test]
fn string_termination_errors() {
    let err = parse(b"\"abc", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::EofInStr);
    assert_eq!(err.column, 5); // the eof rune counts as a column too

    let err = parse(b"\"a\\", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::EofInStr);

        // a string may span raw newlines (they normalize to \n)
    assert_eq!(
        parse(b"\"ab\ncd\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some("ab\ncd")
    );
}

#[test]
fn comment_forms() {
        // hash comments, // and /* */; the hash needs the comments flag too
    assert_eq!(
        parse(b"1", PARSE_FLAGS).unwrap().unwrap().number_literal(),
        Some("1")
    );
    assert_eq!(
        parse(b"[1/*x*/,\n#y\n2]//z", PARSE_FLAGS)
            .unwrap()
            .unwrap()
            .as_array()
            .map(|a| a.len()),
        Some(2)
    );
        // multi-line comments need stars handled properly
    for doc in [
        b"/**/1".as_slice(),
        b"/***/1",
        b"/****/1",
        b"/**//**/1",
        b"/* ** * */1",
    ] {
        assert_eq!(
            parse(doc, PARSE_FLAGS).unwrap().unwrap().number_literal(),
            Some("1"),
            "{:?}",
            String::from_utf8_lossy(doc)
        );
    }
        // unterminated block comments
    let err = parse(b"1 /*x", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::MlComEof);

        // hash comments may run to the end of the input
    assert_eq!(
        parse(b"#y\n1", PARSE_FLAGS)
            .unwrap()
            .unwrap()
            .number_literal(),
        Some("1")
    );
    assert_eq!(parse(b"#y", PARSE_FLAGS).unwrap(), None); // nothing but a comment

        // without the comments flag the markers are ordinary tokens
    let plain = PARSE_FLAGS.remove(ParseFlags::COMMENTS);
    assert!(parse(b"#y", plain).is_err());
    assert!(parse(b"/1", plain).is_err());
        // ... unless they start a comment-looking form that the lexer then reports as an unexpected value marker
    assert!(parse(b"/*/", plain).is_err());
}

#[test]
fn special_bytes() {
        // NUL bytes are skipped as whitespace between tokens
    assert_eq!(
        parse(b"[\x00 1\x00,\x00 2]", PARSE_FLAGS)
            .unwrap()
            .unwrap()
            .as_array()
            .map(|a| a.len()),
        Some(2)
    );
        // a NUL inside a string stays in it
    assert_eq!(
        parse(b"\"a\x00b\"", PARSE_FLAGS).unwrap().unwrap().as_str(),
        Some("a\0b")
    );

        // bare non-ASCII runes are not values
    let err = parse("é".as_bytes(), PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Val);

        // a token that cannot start a value reports its start position
    let err = parse(b"/ 1", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Val);
    assert_eq!(err.line, 1); // the counter was zero, clamped to one
    assert_eq!(err.column, 1);

        // a lone single quote is not a string unless single-quoted strings are allowed
    assert!(parse(b"'q'", ParseFlags::EMPTY).is_err());
    let val = parse(b"'q'", PARSE_FLAGS.union(ParseFlags::SQSTRINGS))
        .unwrap()
        .unwrap();
    assert_eq!(val.as_str(), Some("q"));
}

#[test]
fn object_and_array_errors() {
        // without comma restrictions a list continues after any non-comma token, so a wrong closing token is reported while reading the next value; with restricted commas the missing brace/bracket surfaces as its own error
    let lenient_flags = PARSE_FLAGS;
    let err = parse(b"{\"a\": 1 ]", lenient_flags).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Str); // `]` is not a string literal

    let restricted = PARSE_FLAGS.union(ParseFlags::RESTRICTED_COMMAS);
    let err = parse(b"{\"a\": 1 ]", restricted).unwrap_err();
    assert_eq!(err.code(), ErrorCode::RBrace);
    let err = parse(b"{\"a\": 1", restricted).unwrap_err();
    assert_eq!(err.code(), ErrorCode::RBrace);
    let err = parse(b"[1}", restricted).unwrap_err();
    assert_eq!(err.code(), ErrorCode::RBrak);
    let err = parse(b"[1", restricted).unwrap_err();
    assert_eq!(err.code(), ErrorCode::RBrak);

        // the very restricted mode refuses trailing commas as well
    let very = PARSE_FLAGS.union(ParseFlags::VERY_RESTRICTED_COMMAS);
    assert!(parse(b"[1,]", very).is_err());
    assert!(parse(b"{\"a\": 1,}", very).is_err());

        // a key must be a string literal
    let err = parse(b"{ 1: 2}", PARSE_FLAGS.union(ParseFlags::OPTCOLON)).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Str);

        // a colon is required unless optional
    let err = parse(b"{\"a\" 1}", PARSE_FLAGS.remove(ParseFlags::OPTCOLON)).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Colon);
    assert!(parse(b"{\"a\" 1}", PARSE_FLAGS.remove(ParseFlags::OPTCOLON)).is_err());

        // identifiers without the IDENTSTR flag
    let err = parse(b"ident", PARSE_FLAGS.remove(ParseFlags::IDENTSTR)).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Ident);
}

#[test]
fn string_escapes_matrix() {
        // every short escape decodes to its rune
    assert_eq!(
        parse(b"\"\\n\\t\\b\\r\\f\\a\\v\\e\"", PARSE_FLAGS)
            .unwrap()
            .unwrap()
            .as_str(),
        Some("\n\t\u{0008}\r\u{000C}\u{0007}\u{000B}\u{001B}")
    );

        // multi-digit fractions and exponents keep all their digits
    let val = parse(b"[1.25e30]", PARSE_FLAGS).unwrap().unwrap();
    assert_eq!(val.as_array().unwrap()[0], Value::Flt("1.25e30".into()));
    assert_eq!(
        parse(b"[-1.2500E+300]", PARSE_FLAGS).unwrap().unwrap(),
        Value::Array(vec![Value::Flt("-1.2500e300".into())])
    );

        // binary literals end at the first non-binary rune
    assert_eq!(
        parse(b"[0b10]xx", PARSE_FLAGS).unwrap_err().code(),
        ErrorCode::Eof
    );
    assert_eq!(
        parse(b"[0b1010]", PARSE_FLAGS).unwrap().unwrap(),
        Value::Array(vec![Value::Int("0b1010".into())])
    );
}

#[test]
fn unicode_escape_position_errors() {
        // end of input right after \\u
    let err = parse(b"\"\\u", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::XDigit);

        // a surrogate half followed by something that is not its pair
    let err = parse(b"\"\\ud800\\y\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::UEsc2);

        // the second half's digits run past the end of the input
    let err = parse(b"\"\\ud800\\u", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::UEsc2);

        // a lone low surrogate half demands a high half first
    let err = parse(b"\"\\udc00\"", PARSE_FLAGS).unwrap_err();
    assert_eq!(err.code(), ErrorCode::UEsc2);

        // a broken rune right after a carriage return suspends the counting and reports a bad rune without the replacement mode
    let err = parse(b"\"\r\xc2\"", PARSE_FLAGS.remove(ParseFlags::USEREPCHR)).unwrap_err();
    assert_eq!(err.code(), ErrorCode::BadRune);
}
