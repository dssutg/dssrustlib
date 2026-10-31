// Port of the original kvcfg test suite — package-internal tests.
use crate::*;
use std::collections::HashMap;

#[test]
fn test_parse_to_map() {
    let data = r"# Player properties
name = John
age  = 23

# Navigation
KEY_UP    = moveUp
KEY_DOWN  = moveDown
KEY_SPACE = shoot";
    let (m, err) = parse_to_map(data);
    assert!(err.is_none(), "no error");
    assert!(m["name"] == "John", "name");
    assert!(m["age"] == "23", "age");
    assert!(m["KEY_UP"] == "moveUp", "key up");
    assert!(m["KEY_DOWN"] == "moveDown", "key down");
    assert!(m["KEY_SPACE"] == "shoot", "key space");
    assert!(m.len() == 5, "all pairs parsed");
}

#[test]
fn test_parse_to_map_values_with_equals() {
    let data = "url = https://example.com/path?q=1";
    let (m, err) = parse_to_map(data);
    assert!(err.is_none(), "no error");
    assert!(
        m["url"] == "https://example.com/path?q=1",
        "value keeps equals"
    );
}

#[test]
fn test_parse_to_map_rounds_whitespace() {
    let data = "  key  =  value with spaces  ";
    let (m, err) = parse_to_map(data);
    assert!(err.is_none(), "no error");
    assert!(m["key"] == "value with spaces", "trimmed value");
}

#[test]
fn test_parse_error_missing_equals() {
    let data = "name = John\ninvalid line without equals";
    let (_m, err) = parse_to_map(data);
    let v = match err {
        Some(Error::ParseError(v)) => v,
        other => panic!("expected ParseError, got {:?}", other),
    };
    assert!(
        v.msg == ParseErrorMessage::Expected_Key_Value_Pair,
        "error message"
    );
    assert!(v.line_no == 2, "error line number");
}

#[test]
fn test_parse_error_callback() {
    #[derive(Clone, Copy, Debug, PartialEq, Default)]
    enum MyError {
        #[default]
        None,
        UnknownProperty,
    }

    let data = "name = 1\nwhoisit = 2";
    let mut user_data = ();
    let err = parse_with_callback(
        data,
        |key, _value: &str, _user_data: &mut ()| -> MyError {
            if key != "name" {
                return MyError::UnknownProperty;
            }
            MyError::None
        },
        &mut user_data,
    );
    assert!(err.is_some(), "callback failure reported");
    let v = match err {
        Some(Error::HandlerError(v)) => v,
        other => panic!("expected HandlerError, got {:?}", other),
    };
    assert!(v.line_no == 2, "error line number");
}

#[test]
fn test_parse_empty_data() {
    let (m, err) = parse_to_map("");
    assert!(err.is_none(), "no error");
    assert!(m.len() == 0, "empty map");
}

#[test]
fn test_parse_to_map_overwrites() {
    let data = "a = 1\na = 2";
    let (m, err) = parse_to_map(data);
    assert!(err.is_none(), "no error");
    assert!(m["a"] == "2", "last value wins");
}

#[test]
fn test_marshal_string_map_sorted() {
    let mut m = HashMap::new();
    m.insert("name", "John");
    m.insert("age", "23");
    m.insert("KEY", "moveUp");
    let out = marshal_string_map(&m);
    let expected = "KEY=moveUp\nage=23\nname=John\n";
    assert!(
        String::from_utf8(out).unwrap() == expected,
        "sorted marshal output"
    );
}

#[test]
fn test_marshal_parse_roundtrip() {
    let mut m = HashMap::new();
    m.insert("color", "red");
    m.insert("size", "large");
    let out = marshal_string_map(&m);

    let data = String::from_utf8(out).unwrap();
    let (parsed, err) = parse_to_map(&data);
    assert!(err.is_none(), "no error");
    assert!(parsed["color"] == "red", "color");
    assert!(parsed["size"] == "large", "size");
}
