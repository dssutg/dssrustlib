//! Port of `jsonc_test.odin`. Odin's test file declares the plain
//! `package jsonc`, so this child module reaches the library through
//! `use super::*` (and the `core:encoding/json` import through `crate::json`).

use super::*;
use crate::json;

#[test]
fn test_sanitize_line_comments() {
    let input = r#"{"name": "John", // comment
"age": 23}"#;
    let clean = sanitize(input.as_bytes());
    assert!(clean.is_ok(), "no error");
    let clean = clean.unwrap();
    // (Odin: defer delete(clean))
    let expected = "{\"name\": \"John\", \n\"age\": 23}";
    assert!(clean == expected, "line comment removed");
}

#[test]
fn test_sanitize_block_comments() {
    let input = r#"{/* block
comment */"name": "John"}"#;
    let clean = sanitize(input.as_bytes());
    assert!(clean.is_ok(), "no error");
    let clean = clean.unwrap();
    let expected = r#"{"name": "John"}"#;
    assert!(clean == expected, "block comment removed");
}

#[test]
fn test_sanitize_keeps_strings() {
    let input = r#"{"url": "http://example.com/path", "path": "a//b", "star": "*/"}"#;
    let clean = sanitize(input.as_bytes());
    assert!(clean.is_ok(), "no error");
    let clean = clean.unwrap();
    let expected = r#"{"url": "http://example.com/path", "path": "a//b", "star": "*/"}"#;
    assert!(clean == expected, "strings preserved");
}

#[test]
fn test_sanitize_invalid_utf8() {
    let bad: &[u8] = &[0x7b, 0xff, 0x7d];
    let err = sanitize(bad);
    assert!(err.is_err(), "invalid utf-8 error");
    // _, is_invalid := err.(Invalid_UTF8_Error)
    let is_invalid = matches!(err, Err(Error::Invalid_UTF8_Error(_)));
    assert!(is_invalid, "Invalid_UTF8_Error type");
}

#[test]
fn test_has_comment_runes() {
    let with_line = r#"{"a": 1} // c"#;
    assert!(
        has_comment_runes(with_line.as_bytes()),
        "line comment detected"
    );

    let with_block = r#"{"a": 1} /* c */"#;
    assert!(
        has_comment_runes(with_block.as_bytes()),
        "block comment detected"
    );

    let plain = r#"{"a": 1}"#;
    assert!(!has_comment_runes(plain.as_bytes()), "no comments");
}

#[test]
fn test_unmarshal_into_struct() {
    // Odin: Config :: struct { name: string `json:"name"`, age: int `json:"age"` }
    struct Config {
        name: String,
        age: i64,
    }
    impl json::FromJson for Config {
        fn from_json(value: &json::Value) -> Result<Self, json::Unmarshal_Error> {
            match value {
                // (Odin zeroes the destination for null)
                json::Value::Null => Ok(Config {
                    name: String::new(),
                    age: 0,
                }),
                json::Value::Object(fields) => {
                    let mut name = String::new();
                    let mut age: i64 = 0;
                    for (key, value) in fields {
                        match key.as_str() {
                            "name" => name = json::FromJson::from_json(value)?,
                            "age" => age = json::FromJson::from_json(value)?,
                            // allows skipping unused struct fields
                            _ => {}
                        }
                    }
                    Ok(Config { name, age })
                }
                _ => Err(json::unsupported_type("Config", value)),
            }
        }
    }

    let data = r#"{ "name": "John", // the name
"age": 23 }"#;
    let mut cfg = Config {
        name: String::new(),
        age: 0,
    };
    let err = unmarshal(data.as_bytes(), &mut cfg);
    assert!(err.is_ok(), "no error");
    assert!(cfg.name == "John", "name field");
    assert!(cfg.age == 23, "age field");
}

#[test]
fn test_unmarshal_parse_error() {
    // Odin: Config :: struct { name: string `json:"name"` }
    // (the parsed value is never read; the field stays part of the port)
    struct Config {
        #[allow(dead_code)]
        name: String,
    }
    impl json::FromJson for Config {
        fn from_json(value: &json::Value) -> Result<Self, json::Unmarshal_Error> {
            match value {
                json::Value::Null => Ok(Config {
                    name: String::new(),
                }),
                json::Value::Object(fields) => {
                    let mut name = String::new();
                    for (key, value) in fields {
                        match key.as_str() {
                            "name" => name = json::FromJson::from_json(value)?,
                            // allows skipping unused struct fields
                            _ => {}
                        }
                    }
                    Ok(Config { name })
                }
                _ => Err(json::unsupported_type("Config", value)),
            }
        }
    }

    let data = r#"{ "name": }"#;
    let mut cfg = Config {
        name: String::new(),
    };
    let err = unmarshal(data.as_bytes(), &mut cfg);
    assert!(err.is_err(), "parse error reported");
}

#[test]
fn test_unmarshal_valid_json_without_comments() {
    // Odin: Config :: struct { age: int `json:"age"` }
    struct Config {
        age: i64,
    }
    impl json::FromJson for Config {
        fn from_json(value: &json::Value) -> Result<Self, json::Unmarshal_Error> {
            match value {
                json::Value::Null => Ok(Config { age: 0 }),
                json::Value::Object(fields) => {
                    let mut age: i64 = 0;
                    for (key, value) in fields {
                        match key.as_str() {
                            "age" => age = json::FromJson::from_json(value)?,
                            // allows skipping unused struct fields
                            _ => {}
                        }
                    }
                    Ok(Config { age })
                }
                _ => Err(json::unsupported_type("Config", value)),
            }
        }
    }

    let data = r#"{ "age": 42 }"#;
    let mut cfg = Config { age: 0 };
    let err = unmarshal(data.as_bytes(), &mut cfg);
    assert!(err.is_ok(), "no error");
    assert!(cfg.age == 42, "age field");
}

#[test]
fn test_sanitize_then_parse() {
    let input = r#"{ "a": 1, "b": "x" } // comment"#;
    let clean = sanitize(input.as_bytes());
    assert!(clean.is_ok(), "sanitize ok");
    let clean = clean.unwrap();
    let (parsed, perr) = json::parse(clean.as_bytes());
    // (Odin: defer json.destroy_value(parsed))
    json::destroy_value(parsed);
    assert!(perr == json::Error::None, "parse ok");
}
