//! API-level tests: entry points, flags, error reporting and the value model (including the object pair removal semantics).

use std::io::Cursor;
use tinyjson::error::ErrorCode;
use tinyjson::flags::{ParseFlags, PrintFlags};
use tinyjson::stream::RuneSource;
use tinyjson::utf8::Rune;
use tinyjson::{parse_reader, parse_str, pathval, print_value_to_string, Error, Object, Value};

#[test]
fn parse_str_and_parse_reader() {
    assert_eq!(
        parse_str("{\"a\": 1}", ParseFlags::EMPTY).unwrap(),
        Some(Value::Object({
            let mut o = Object::default();
            o.add_int("a", "1", true);
            o
        }))
    );

        // via reader
    let reader = Cursor::new(b"{\"a\": 1}".to_vec());
    assert_eq!(
        parse_reader(reader, ParseFlags::EMPTY).unwrap(),
        parse_str("{\"a\": 1}", ParseFlags::EMPTY).unwrap()
    );

        // empty inputs
    assert_eq!(parse_str("", ParseFlags::EMPTY).unwrap(), None);
    assert_eq!(
        parse_reader(Cursor::new(Vec::new()), ParseFlags::EMPTY).unwrap(),
        None
    );

        // errors carry positions: the counters are what the lexer counted (see AGENTS.md), so a token on the second line reports the first newline consumed plus the column inside that line
    let err = parse_str("{\n\"a\": ,}", ParseFlags::EMPTY).unwrap_err();
    assert_eq!(
        err,
        Error {
            code: ErrorCode::Val,
            line: 1,
            column: 6
        }
    );
}

/// A reader that fails or gets interrupted, to drive the retry and error paths of the stream reader.
struct FlakyReader {
    data: Vec<u8>,
    pos: usize,
    interrupts: u32,
    fail: bool,
}

impl std::io::Read for FlakyReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.fail {
            return Err(std::io::Error::other("boom"));
        }
        if self.interrupts > 0 {
            self.interrupts -= 1;
            return Err(std::io::Error::new(
                std::io::ErrorKind::Interrupted,
                "try again",
            ));
        }
        let n = (self.data.len() - self.pos).min(buf.len());
        buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}

#[test]
fn stream_reader_handles_failing_and_interrupted_reads() {
        // interrupted reads are retried transparently
    let mut src = RuneSource::new(FlakyReader {
        data: b"true".to_vec(),
        pos: 0,
        interrupts: 3,
        fail: false,
    });
    assert_eq!(src.getrune(), Rune::Ch('t'));
    assert_eq!(src.getrune(), Rune::Ch('r'));

        // other I/O errors act as end of input
    let mut src = RuneSource::new(FlakyReader {
        data: b"true".to_vec(),
        pos: 0,
        interrupts: 0,
        fail: true,
    });
    assert_eq!(src.getrune(), Rune::Eof);

        // the underlying reader can be taken back
    let src = RuneSource::new(Cursor::new(vec![7]));
    let inner: Cursor<Vec<u8>> = src.into_inner();
    assert_eq!(inner.into_inner(), vec![7]);
}

#[test]
fn parse_flags_api() {
    let f = ParseFlags::COMMENTS.union(ParseFlags::OPTCOLON);
    assert_eq!(f.bits(), 0x081);
    assert_eq!(ParseFlags::from_bits(0x081), f);
    assert_eq!(f.remove(ParseFlags::COMMENTS).bits(), 0x080);
    assert!(f.intersects(ParseFlags::OPTCOMMA | ParseFlags::COMMENTS));
    assert!(!f.intersects(ParseFlags::OPTCOMMA | ParseFlags::USEREPCHR));

        // BitOr / BitOrAssign
    let mut g = ParseFlags::OPTCOMMA;
    g |= ParseFlags::IDENTSTR;
    assert_eq!(g.bits(), 0x00A);
    assert_eq!(g | ParseFlags::COMMENTS, ParseFlags::from_bits(0x00B));

    assert_eq!(ParseFlags::default(), ParseFlags::EMPTY);
}

#[test]
fn print_flags_api() {
    let f = PrintFlags::ESCCTRL.union(PrintFlags::OPTIMIZE_STRS);
    assert_eq!(f.bits(), 0x082);
    assert_eq!(PrintFlags::from_bits(0x082), f);
    assert!(f.contains(PrintFlags::ESCCTRL));
    assert!(!f.contains(PrintFlags::OPTCOLONS));
    assert!(f.intersects(PrintFlags::ARRNOCOMMAS | PrintFlags::ESCCTRL));
    assert!(!f.intersects(PrintFlags::ARRNOCOMMAS));
    assert_eq!(f.remove(PrintFlags::ESCCTRL), PrintFlags::OPTIMIZE_STRS);

    let mut g = PrintFlags::EMPTY;
    g |= PrintFlags::ESCUPPER;
    assert_eq!(g, PrintFlags::ESCUPPER);
    assert_eq!(f | PrintFlags::ESCUPPER, PrintFlags::from_bits(0x08A));
}

#[test]
fn error_messages() {
    use ErrorCode::*;
        // every code has a message and it shows up in the Display impl
    let cases = [
        (BadRune, "invalid rune"),
        (Colon, "expected `:'"),
        (Ident, "unexpected identifier"),
        (MlComEof, "unexpected EOF in multi-line comment"),
        (UnexpChar, "unexpected character"),
        (NumDigit, "expected decimal digit"),
        (NumXDigit, "expected hex digit after 0x"),
        (Eof, "expected end of file"),
        (RBrace, "expected `}'"),
        (RBrak, "expected `]'"),
        (Str, "expected string literal"),
        (UBadC, "invalid code point in escape"),
        (UEsc2, "invalid \\uXXXX\\uXXXX surrogate pair escape"),
        (Val, "expected value"),
        (XDigit, "expected hex digit after \\x"),
        (EofInStr, "end of file in string literal"),
        (SNotTerm, "string literal not terminated"),
        (Int, "expected integer"),
        (DotLBrak, "expected `.' or `['"),
        (BigNum, "numeric too big"),
        (IndexType, "attempt to index non-array"),
        (BadIdx, "index out of bounds"),
        (FieldType, "attempt to get field in non-object"),
        (ObjNoEnt, "key not found"),
    ];
    for (code, message) in cases {
        assert_eq!(code.message(), message);
        assert_eq!(code.to_string(), message);
        let err = Error::new(code, 3, 4);
        assert_eq!(err.code(), code);
        assert_eq!(
            err.to_string(),
            format!("{} near line 3, column 4", message)
        );
    }

        // selectors report codes as errors
    let tree = Value::newobject();
    assert!(matches!(
        pathval(&tree, ".x").map(|_| ()),
        Err(ErrorCode::ObjNoEnt)
    ));
}

#[test]
fn error_positions_clamp_to_one() {
        // zero counters mean "the very beginning of the input"
    assert_eq!(
        Error::new(ErrorCode::Val, 0, 0),
        Error::new(ErrorCode::Val, 1, 1)
    );
    assert_eq!(
        Error::new(ErrorCode::Str, 0, 7),
        Error::new(ErrorCode::Str, 1, 7)
    );
    assert_eq!(Error::new(ErrorCode::Str, 7, 0).column, 1);
}

#[test]
fn value_accessors() {
    assert_eq!(Value::Null.as_str(), None);
    assert!(Value::Null.is_null());
    assert!(!Value::Bool(true).is_null());
    assert!(!Value::Int("0".into()).is_null());
    assert_eq!(Value::Null.as_bool(), None);
    assert_eq!(Value::Null.as_array(), None);
    assert_eq!(Value::Null.as_object(), None);
    assert_eq!(Value::Null.number_literal(), None);
    assert_eq!(Value::Bool(true).as_bool(), Some(true));
    assert_eq!(Value::Bool(true).as_str(), None);
    assert_eq!(Value::Bool(true).as_object(), None);
    assert!(!Value::Bool(true).is_ident());

    let v = Value::Array(vec![Value::Bool(true)]);
    assert_eq!(v.as_bool(), None);
    assert_eq!(v.as_array().map(|a| a.len()), Some(1));
    assert_eq!(v.get("x"), None);
    assert_eq!(v.number_literal(), None);

    let mut obj = Object::default();
    obj.add_str("k", "v", false);
    let v = Value::Object(obj);
    assert!(v.as_object().is_some());
    assert_eq!(v.get("k").and_then(|v| v.as_str()), Some("v"));
    assert_eq!(v.get("nope"), None);
    assert_eq!(v.as_str(), None);
}

#[test]
fn value_building_helpers() {
    let mut obj = Object::default();
    obj.add_flt("f", ".5", true);
    obj.add_int("i", "42", true);
    obj.add_str("s", "text", true);
        // add() accepts anything that becomes a shared string
    obj.add("owned", Value::Null, false);
    obj.add(String::from("owned_str"), Value::Null, false);
    assert_eq!(obj.pairs.len(), 5);
    assert_eq!(obj.find_pair("f").unwrap().value, Value::Flt(".5".into()));
    assert_eq!(obj.find_pair("i").unwrap().value, Value::Int("42".into()));
    assert_eq!(obj.find_pair("s").unwrap().value, Value::Str("text".into()));

        // find_pair_mut can replace a pair's value
    obj.find_pair_mut("f").unwrap().value = Value::Flt("2.5".into());
    assert_eq!(obj.find_pair("f").unwrap().value, Value::Flt("2.5".into()));

        // newobject/newarray helpers
    let v = Value::newobject();
    assert_eq!(v.as_object().unwrap().pairs.len(), 0);
    let v = Value::newarray();
    assert_eq!(v.as_array().unwrap().len(), 0);
}

#[test]
fn object_remove_removes_the_first_pair_only() {
        // a key may repeat when field unification is off; removal takes the first pair and keeps the order of the rest
    let mut obj = Object::default();
    obj.add_str("a", "1", false);
    obj.add_str("a", "2", false);
    obj.add_str("b", "3", false);
    assert!(obj.remove("a"));
    assert_eq!(obj.pairs.len(), 2);
    assert_eq!(obj.find_pair("a").unwrap().value, Value::Str("2".into()));
    assert_eq!(obj.find_pair("b").unwrap().value, Value::Str("3".into()));
        // the second "a" pair is still there and is removed next
    assert!(obj.remove("a"));
    assert_eq!(obj.pairs.len(), 1);
    assert!(!obj.remove("a"));

    let mut obj = Object::default();
    obj.add_str("a", "1", false);
    obj.add_str("a", "2", false);
    obj.add_str("a", "3", false);
    assert!(obj.remove("a"));
    assert_eq!(obj.pairs.len(), 2);
    assert_eq!(obj.pairs[0].value, Value::Str("2".into()));
    assert_eq!(obj.pairs[1].value, Value::Str("3".into()));
    assert!(!obj.remove("zzz"));
}

#[test]
fn value_removal_helpers() {
        // remove_field on an object and on a non-object
    let mut v = Value::newobject();
    {
        let Value::Object(o) = &mut v else {
            unreachable!()
        };
        o.add_str("a", "1", true);
    }
    assert!(v.remove_field("a"));
    assert!(!v.remove_field("a"));
    assert!(!Value::Null.remove_field("a"));

        // remove_index on an array and on a non-array
    let mut v = Value::Array(vec![Value::Null, Value::Bool(true), Value::Null]);
    assert!(v.remove_index(2));
    assert!(v.remove_index(0));
    assert_eq!(v.as_array().map(|a| a.len()), Some(1));
    assert!(v.remove_index(0));
    assert!(!v.remove_index(0)); // now empty
    assert!(!v.remove_index(5));
    assert!(!Value::Null.remove_index(0));
}

#[test]
fn value_number_parsing() {
        // integers, prefixes and signs; non-integer spellings parse to None
    let cases: &[(&str, Option<i64>, Option<f64>)] = &[
        ("5", Some(5), Some(5.0)),
        ("+5", Some(5), Some(5.0)),
        ("-5", Some(-5), Some(-5.0)),
        ("0x1f", Some(31), None),
        ("0X2f", Some(47), None),
        ("-0x1f", Some(-31), None),
        ("0b1011", Some(11), None),
        ("0B0101", Some(5), None),
        ("0077", Some(63), Some(77.0)),
        ("0777", Some(511), Some(777.0)), // f64 reads it as decimal
        ("0", Some(0), Some(0.0)),
        ("-0", Some(0), Some(-0.0)),
        (".5", None, Some(0.5)),
        ("5.", None, Some(5.0)),
        ("1e6", None, Some(1_000_000.0)),
        ("1e+6", None, Some(1_000_000.0)),
        ("-.5", None, Some(-0.5)),
        ("0x", None, None),
        ("0b", None, None),
        ("9223372036854775808", None, Some(9223372036854775808.0)),
                // invalid digits never parse
        ("0b2", None, None),
        ("0xg", None, None),
        ("089", None, Some(89.0)),
                // values beyond the i64 range
        (
            "9223372036854775807",
            Some(i64::MAX),
            Some(9223372036854775807.0),
        ),
        ("18446744073709551616", None, Some(1.8446744073709552e19)),
        ("-18446744073709551616", None, Some(-1.8446744073709552e19)),
        ("0x8000000000000000", None, None),
    ];
    for &(literal, i64_value, f64_value) in cases {
        assert_eq!(
            Value::Int(literal.into()).as_i64(),
            i64_value,
            "{}",
            literal
        );
        assert_eq!(
            Value::Flt(literal.into()).as_i64(),
            i64_value,
            "{}",
            literal
        );
        assert_eq!(
            Value::Int(literal.into()).as_f64(),
            f64_value,
            "{}",
            literal
        );
        assert_eq!(Value::Str(literal.into()).as_i64(), None, "{}", literal);
        assert_eq!(Value::Null.as_i64(), None, "{}", literal);
        assert_eq!(Value::Null.as_f64(), None, "{}", literal);
        assert_eq!(Value::Bool(true).as_f64(), None, "{}", literal);
    }
}

#[test]
fn utf_rune_helpers() {
    use tinyjson::utf8;
    assert_eq!(Rune::Ch('x').ch(), Some('x'));
    assert_eq!(Rune::Bad.ch(), None);
    assert_eq!(Rune::Eof.ch(), None);
    assert!(Rune::Ch('x').is_ch());
    assert!(!Rune::Bad.is_ch());
    assert!(!Rune::Eof.is_ch());

    assert!(utf8::is_ctrl('\u{0000}'));
    assert!(utf8::is_ctrl('\u{001F}'));
    assert!(utf8::is_ctrl('\u{007F}'));
    assert!(!utf8::is_ctrl(' '));
    assert!(!utf8::is_ctrl('\u{0080}'));

    assert_eq!(utf8::octdigit2val('7'), Some(7));
    assert_eq!(utf8::octdigit2val('8'), None);

        // the validity helper covers escape arithmetic outcomes
    assert!(!utf8::is_valid_rune_value(-1));
    assert!(!utf8::is_valid_rune_value(0x110000));
    assert!(!utf8::is_valid_rune_value(0xD800));
    assert!(!utf8::is_valid_rune_value(0xDFFF));
    assert!(!utf8::is_valid_rune_value(0xFFFE));
    assert!(!utf8::is_valid_rune_value(0xFFFF));
    assert!(utf8::is_valid_rune_value(0x10FFFF));
}

#[test]
fn clone_shares_string_data() {
    let a = Value::Str("shared".into());
    let b = a.clone();
    let mut obj = Object::default();
    obj.add("k", a.clone(), false);
    obj.add("k2", b.clone(), false);
        // every clone of the same string data stays equal...
    for v in [&a, &b, obj.find_pair("k").map(|p| &p.value).unwrap()] {
        let Value::Str(s) = v else { panic!() };
        assert_eq!(s.as_ref(), "shared");
    }
        // ...and independently usable
    assert!(obj.find_pair("k2").is_some());
}

#[test]
fn printed_objects_use_allman_and_space_separators() {
        // ALLMAN style puts non-empty containers on their own line; other values stay inline, and non-container values answer false to the container check
    let mut obj = Object::default();
    obj.add("arr", Value::newarray(), false);
    obj.add_str("k", "v", false);
    obj.add("empty_obj", Value::newobject(), true);

        // ALLMAN layout with a two-space indent: a non-empty array value goes on its own line, plain values stay inline, empty containers print compactly
    let printed = print_value_to_string(
        &Value::Object(obj),
        Some("  "),
        PrintFlags::ALLMAN | PrintFlags::EMPTY,
    );
    assert_eq!(
        printed,
        "{\n  \"arr\": [],\n  \"k\": \"v\",\n  \"empty_obj\": {}\n}\n"
    );

        // a NON-empty container goes to its own line under ALLMAN
    let mut obj = Object::default();
    obj.add("arr", Value::Array(vec![Value::Int("1".into())]), true);
    obj.add_str("k", "v", true);
    let printed = print_value_to_string(
        &Value::Object(obj),
        Some("  "),
        PrintFlags::ALLMAN | PrintFlags::EMPTY,
    );
    assert_eq!(
        printed,
        "{\n  \"arr\":\n  [\n    1\n  ],\n  \"k\": \"v\"\n}\n"
    );
}

#[test]
fn quoted_string_printing_escapes() {
        // strings with quotes and backslashes are always escaped
    let val = Value::Str("a\"b\\c".into());
    assert_eq!(
        print_value_to_string(&val, None, PrintFlags::EMPTY),
        r#""a\"b\\c""#
    );
        // identifiers print unquoted under OPTIMIZE_STRS
    assert_eq!(
        print_value_to_string(&Value::Str("id_2x".into()), None, PrintFlags::OPTIMIZE_STRS),
        "id_2x"
    );
        // non-identifiers stay quoted even under OPTIMIZE_STRS
    assert_eq!(
        print_value_to_string(&Value::Str("a b".into()), None, PrintFlags::OPTIMIZE_STRS),
        "\"a b\""
    );
}

#[test]
fn printer_escape_matrix() {
        // every control character gets its short escape; other bytes become \xNN; non-ASCII becomes \uXXXX with surrogate pairs when astral
    let value =
        Value::Str("\t\u{0008}\r\u{000C}\u{0007}\u{000B}\u{001B}\u{0001}\u{007F}\u{0000}".into());
    let flags = PrintFlags::ESCCTRL | PrintFlags::ESCUPPER;
    assert_eq!(
        print_value_to_string(&value, None, flags),
        r#""\t\b\r\f\a\v\e\x01\x7F\x00""#
    );
    let flags = PrintFlags::ESCCTRL;
    assert_eq!(
        print_value_to_string(&value, None, flags),
        r#""\t\b\r\f\a\v\e\x01\x7f\x00""#
    );

        // non-ASCII is escaped with UTF-16 code units, pairs for astral runes
    let value = Value::Str("é\u{2028}\u{1F600}x".into());
    assert_eq!(
        print_value_to_string(&value, None, PrintFlags::ESCNASCII),
        "\"\\u00e9\\u2028\\ud83d\\ude00x\""
    );
    assert_eq!(
        print_value_to_string(&value, None, PrintFlags::ESCNASCII | PrintFlags::ESCUPPER),
        "\"\\u00E9\\u2028\\uD83D\\uDE00x\""
    );

        // NEL is not a control character here (only bytes below 0x20 and 0x7F are), so ESCCTRL leaves it alone; strings without OPTIMIZE_STRS stay quoted
    let value = Value::Str("\u{85}".into());
    assert_eq!(
        print_value_to_string(&value, None, PrintFlags::ESCCTRL),
        "\"\u{85}\""
    );
}

#[test]
fn printer_flag_layouts() {
    let mut obj = Object::default();
    obj.add_str("a", "1", false);
    obj.add_str("b", "2", false);
    let inner = {
        let mut i = Object::default();
        i.add_str("c", "3", false);
        i
    };
    obj.add("in", Value::Object(inner), true);
    let val = Value::Object(obj);

        // OPTCOLONS prints no colon: a space separates key and value when printing without indentation
    assert_eq!(
        print_value_to_string(&val, None, PrintFlags::OPTCOLONS),
        r#"{"a" "1","b" "2","in" {"c" "3"}}"#
    );
        // and the colon is printed as usual otherwise
    assert_eq!(
        print_value_to_string(&val, None, PrintFlags::EMPTY),
        r#"{"a":"1","b":"2","in":{"c":"3"}}"#
    );

        // NOCOMMAS variants: spaces between pairs and elements when compact
    assert_eq!(
        print_value_to_string(&val, None, PrintFlags::OBJNOCOMMAS),
        r#"{"a":"1" "b":"2" "in":{"c":"3" } }"# // last pairs get their space, too
    );

        // optional trailing commas printed on demand
    let arr = Value::Array(vec![Value::Int("1".into()), Value::Int("2".into())]);
    assert_eq!(
        print_value_to_string(&arr, None, PrintFlags::ARROPTCOMMAS),
        r#"[1,2,]"#
    );
    assert_eq!(
        print_value_to_string(&val, None, PrintFlags::OBJOPTCOMMAS),
        r#"{"a":"1","b":"2","in":{"c":"3",},}"#
    );

        // ARRNOCOMMAS: spaces between elements when compact, newlines when indenting
    let arr = Value::Array(vec![Value::Int("1".into()), Value::Int("2".into())]);
    assert_eq!(
        print_value_to_string(&arr, None, PrintFlags::ARRNOCOMMAS),
        r#"[1 2 ]"#
    );
    assert_eq!(
        print_value_to_string(&arr, Some(""), PrintFlags::ARRNOCOMMAS),
        "[\n1\n2\n]\n"
    );
}
