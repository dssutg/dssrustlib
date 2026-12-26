use tinyjson::error::ErrorCode;
use tinyjson::{pathval, Object, Value};

// the helper from the main selector test module above

fn demo_value() -> Value {
    let mut inner = Object::default();
    inner.add_str("a", "1", false);
    let mut obj = Object::default();
    obj.add(
        "titles",
        Value::Array(vec![Value::Str("Stopover".into())]),
        false,
    );
    obj.add("inner", Value::Object(inner), false);
    obj.add("пр", Value::Int("42".into()), false);
    Value::Object(obj)
}

#[test]
fn select_fields_and_indexes() {
    let val = demo_value();
    assert_eq!(pathval(&val, "").unwrap(), &val); // empty path: the root itself
    assert_eq!(
        pathval(&val, ".titles[0]").unwrap(),
        &Value::Str("Stopover".into())
    );
    assert_eq!(pathval(&val, ".inner.a").unwrap(), &Value::Str("1".into()));
    assert_eq!(pathval(&val, ".'пр'").unwrap(), &Value::Int("42".into()));
    assert_eq!(pathval(&val, ".[0]titles").unwrap_err(), ErrorCode::Str);
    assert_eq!(pathval(&val, ".nothere").unwrap_err(), ErrorCode::ObjNoEnt);
    assert_eq!(pathval(&val, ".titles[5]").unwrap_err(), ErrorCode::BadIdx);
    assert_eq!(
        pathval(&val, ".inner[0]").unwrap_err(),
        ErrorCode::IndexType
    );
    assert_eq!(pathval(&val, "..").unwrap_err(), ErrorCode::Str);
    assert_eq!(pathval(&val, ".titles[").unwrap_err(), ErrorCode::Int);
    assert_eq!(
        pathval(&val, ".titles]0[").unwrap_err(),
        ErrorCode::DotLBrak
    );
    assert_eq!(pathval(&val, "titles").unwrap_err(), ErrorCode::DotLBrak);
    assert_eq!(pathval(&val, ".inner.").unwrap_err(), ErrorCode::Str);
    assert_eq!(pathval(&val, ".").unwrap_err(), ErrorCode::Str);
}

#[test]
fn path_lexing_specials() {
    let val = demo_value();

        // leading whitespace is skipped
    assert_eq!(
        pathval(&val, "   .titles[0]").unwrap().as_str(),
        Some("Stopover")
    );

        // a NUL character ends the path like the string terminator does
    assert_eq!(pathval(&val, "\0"), Ok(&val)); // reads as empty
    assert_eq!(pathval(&val, ".\0"), Err(ErrorCode::Str));
        // the NUL ends the path where it stands: the prefix selects a field
    assert!(pathval(&val, ".inner\0xx").is_ok());

        // bare non-ASCII runes cannot be field names
    assert_eq!(pathval(&val, ".é"), Err(ErrorCode::UnexpChar));
    assert_eq!(pathval(&val, ".ü"), Err(ErrorCode::UnexpChar));

        // huge indexes overflow before the bounds check
    assert_eq!(
        pathval(&val, ".titles[99999999999999999999]"),
        Err(ErrorCode::BigNum)
    );

        // unterminated and NUL-terminated quoted names
    assert_eq!(pathval(&val, ".'abc"), Err(ErrorCode::SNotTerm));
    assert_eq!(pathval(&val, ".'a\u{0}b'"), Err(ErrorCode::SNotTerm));
    assert_eq!(pathval(&val, ".\"abc"), Err(ErrorCode::SNotTerm));

        // selecting fields of non-objects and closing brackets
    assert_eq!(pathval(&val, ".titles.x"), Err(ErrorCode::FieldType));
    assert_eq!(pathval(&val, ".titles[0"), Err(ErrorCode::RBrak));
    assert_eq!(pathval(&val, ".titles[0"), Err(ErrorCode::RBrak));
    assert_eq!(pathval(&val, "[0"), Err(ErrorCode::RBrak));
}

#[test]
fn quoted_and_escaped_field_names() {
    let mut obj = Object::default();
    obj.add_str("a b", "x", false);
    obj.add_str("tab\ta", "y", false);
    obj.add_str("ü", "z", false);
    obj.add_str("😀", "e", false);
    let val = Value::Object(obj);

    assert_eq!(pathval(&val, ".'a b'").unwrap().as_str(), Some("x"));
    assert_eq!(pathval(&val, ".\"a b\"").unwrap().as_str(), Some("x"));
    assert_eq!(pathval(&val, ".'tab\\ta'").unwrap().as_str(), Some("y"));
    assert_eq!(pathval(&val, ".'ü'").unwrap().as_str(), Some("z"));
    assert_eq!(
        pathval(&val, ".'\\ud83d\\ude00'").unwrap().as_str(),
        Some("e")
    );
    assert_eq!(pathval(&val, ".'\\uffff'").unwrap_err(), ErrorCode::BadRune);
    assert_eq!(pathval(&val, ".'\\u'").unwrap_err(), ErrorCode::XDigit);
    assert_eq!(pathval(&val, ".'a b'x").unwrap_err(), ErrorCode::DotLBrak);

        // surrogate halves demand their pair, with the same position semantics as the string escapes
    assert_eq!(pathval(&val, ".'\\ud800x'"), Err(ErrorCode::UEsc2));
    assert_eq!(pathval(&val, ".'\\ud800\\y'"), Err(ErrorCode::UEsc2));
    assert_eq!(pathval(&val, ".'\\ud800\\u'"), Err(ErrorCode::UEsc2));
    assert_eq!(pathval(&val, ".'\\udc00'"), Err(ErrorCode::UEsc2));

        // every short escape and the octal, hex escapes work
    let mut obj = Object::default();
    obj.add_str("\n", "n", false);
    obj.add_str("\t", "t2", false);
    obj.add_str("\u{0008}", "b", false);
    obj.add_str("\r", "r", false);
    obj.add_str("\u{000C}", "f", false);
    obj.add_str("\u{0007}", "a", false);
    obj.add_str("\u{000B}", "v", false);
    obj.add_str("\u{001B}", "e", false);
    obj.add_str("A", "oct", false);
    obj.add_str("\u{00FF}", "xff", false);
    obj.add_str("qz", "unknown", false);
    obj.add_str(" ", "twodigit", false);
    let val = Value::Object(obj);

    assert_eq!(pathval(&val, ".'\\n'").unwrap().as_str(), Some("n"));
    assert_eq!(pathval(&val, ".'\\t'").unwrap().as_str(), Some("t2"));
    assert_eq!(pathval(&val, ".'\\b'").unwrap().as_str(), Some("b"));
    assert_eq!(pathval(&val, ".'\\r'").unwrap().as_str(), Some("r"));
    assert_eq!(pathval(&val, ".'\\f'").unwrap().as_str(), Some("f"));
    assert_eq!(pathval(&val, ".'\\a'").unwrap().as_str(), Some("a"));
    assert_eq!(pathval(&val, ".'\\v'").unwrap().as_str(), Some("v"));
    assert_eq!(pathval(&val, ".'\\e'").unwrap().as_str(), Some("e"));
        // octal escapes: one, two and three digits
    assert_eq!(pathval(&val, ".'\\7'").unwrap().as_str(), Some("a"));
    assert_eq!(pathval(&val, ".'\\40'").unwrap().as_str(), Some("twodigit"));
    assert_eq!(pathval(&val, ".'\\101'").unwrap().as_str(), Some("oct"));
        // an octal escape whose third digit would overflow keeps the rest as plain characters (so this key does not exist)
    assert_eq!(pathval(&val, ".'\\400'"), Err(ErrorCode::ObjNoEnt));
    assert_eq!(pathval(&val, ".'\\xff'").unwrap().as_str(), Some("xff"));
    assert_eq!(pathval(&val, ".'\\x'"), Err(ErrorCode::XDigit));
    assert_eq!(
        pathval(&val, ".'\\q\\z'").unwrap().as_str(),
        Some("unknown")
    );
}
