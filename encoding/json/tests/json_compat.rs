//! Tests for the JSON-compatible Value, Map, json! macro and conversions.

use std::collections::BTreeMap;
use tinyjson::json::{
    from_slice, from_str, from_value, json, to_string, to_value, to_vec, to_vec_pretty, Error, Map,
    Number, Value,
};

fn sample_value() -> i32 {
    41 + 1
}

#[test]
fn json_macro_forms() {
    let x = 7;
    let nested = json!({
        "string": "text",
        "num": 3,
        "float": 1.5,
        "bool": true,
        "off": false,
        "nothing": null,
        "ident_key": x,
        "expr": x * 2 + 1,
        "call": sample_value(),
        "array": [1, 2, x, null,],
        "nested": {
            "inner": ["a", {"deep": true},],
        },
        "inner_macro": json!({"k": [1, 2, 3]}),
        "trailing": 9,
    });
    assert_eq!(nested["string"], json!("text"));
    assert_eq!(nested["num"], json!(3));
    assert_eq!(nested["float"].as_f64(), Some(1.5));
    assert_eq!(nested["bool"], json!(true));
    assert_eq!(nested["off"], json!(false));
    assert_eq!(nested["nothing"], Value::Null);
    assert_eq!(nested["ident_key"], json!(7));
    assert_eq!(nested["expr"], json!(15));
    assert_eq!(nested["call"], json!(42));
    assert_eq!(nested["trailing"], json!(9));
    assert_eq!(
        nested["array"],
        Value::Array(vec![json!(1), json!(2), json!(7), Value::Null])
    );
    assert_eq!(nested["nested"]["inner"][0], json!("a"));
    assert_eq!(nested["nested"]["inner"][1]["deep"], json!(true));
    assert_eq!(nested["nested"]["inner"].as_array().unwrap().len(), 2);
    assert_eq!(nested["inner_macro"]["k"][2], json!(3));

    let empty_object = json!({});
    assert!(empty_object.as_object().unwrap().is_empty());
    let empty_array = json!([]);
    assert!(empty_array.as_array().unwrap().is_empty());
    let literal = json!("hello");
    assert_eq!(literal, Value::String("hello".to_string()));
    let top_null = json!(null);
    assert!(top_null.is_null());
    let from_vec_expr = json!(vec![1, 2, 3]);
    assert_eq!(
        from_vec_expr,
        Value::Array(vec![json!(1), json!(2), json!(3)])
    );
    let variable = json!(x);
    assert_eq!(variable, json!(7));
}

#[test]
fn json_macro_in_expression_contexts() {
    let list = [json!({"id": 1}), json!({"id": 2})];
    assert_eq!(list.len(), 2);
    assert_eq!(list[1]["id"], json!(2));
    let ok_value = json!({"ok": true});
    let result = match ok_value {
        Value::Object(ref map) => map.get("ok"),
        _ => None,
    };
    assert_eq!(result, Some(&Value::Bool(true)));
    let condition = if x_is_truthy() { json!(1) } else { json!(2) };
    assert_eq!(condition, json!(1));
    let direct: Value = json_macro_alias();
    assert_eq!(direct["a"], json!([true, false]));
    let root_macro = tinyjson::json!({"root": 1});
    assert_eq!(root_macro["root"], json!(1));
}

fn x_is_truthy() -> bool {
    true
}

fn json_macro_alias() -> Value {
    tinyjson::json::json!({"a": [true, false]})
}

#[test]
fn value_accessors_and_indexing() {
    let mut value = json!({
        "key": {"nested": 1},
        "text": "abc",
        "number": 42,
        "negative": -5,
        "big": 18446744073709551615u64,
        "float": 2.5,
        "flag": true,
        "list": [10, 20, 30],
        "nil": null,
    });
    assert_eq!(value["text"].as_str(), Some("abc"));
    assert_eq!(value["number"].as_i64(), Some(42));
    assert_eq!(value["number"].as_u64(), Some(42));
    assert_eq!(value["number"].as_f64(), Some(42.0));
    assert_eq!(value["negative"].as_i64(), Some(-5));
    assert_eq!(value["big"].as_u64(), Some(18446744073709551615u64));
    assert_eq!(value["big"].as_i64(), None);
    assert_eq!(value["float"].as_f64(), Some(2.5));
    assert_eq!(value["float"].as_i64(), None);
    assert_eq!(value["flag"].as_bool(), Some(true));
    assert_eq!(value["flag"].as_str(), None);
    assert!(value["nil"].is_null());
    assert_eq!(value["missing"], Value::Null);
    assert_eq!(value["list"].as_array().unwrap().len(), 3);
    assert_eq!(value["list"][1], json!(20));
    assert_eq!(value.get("text"), Some(&json!("abc")));
    assert_eq!(value.get("missing"), None);
    assert_eq!(value.get_index(0), None);
    assert!(value.as_object().unwrap().contains_key("key"));
    assert!(value.is_object());
    assert!(value["list"].is_array());
    assert_eq!(value["list"].as_array_mut().unwrap().pop(), Some(json!(30)));
    assert_eq!(value["list"].as_array_mut().unwrap().len(), 2);
    assert_eq!(value.get_mut("text").unwrap().as_str(), Some("abc"));

    let removed = value["key"].as_object_mut().unwrap().remove("nested");
    assert_eq!(removed, Some(json!(1)));
    assert!(value["key"].as_object().unwrap().is_empty());

    value["new_key"] = json!("inserted");
    assert_eq!(value["new_key"], json!("inserted"));
    value[String::from("via_string")] = json!(1);
    assert_eq!(value["via_string"], json!(1));
    value["list"][1] = json!(99);
    assert_eq!(value["list"][1], json!(99));
    assert_eq!(value[0], Value::Null);

    let mut null_value = Value::Null;
    null_value["made"]["nested"] = json!(5);
    assert_eq!(null_value["made"]["nested"], json!(5));
    let mut arr = Value::Array(vec![json!(1)]);
    arr[3] = json!(8);
    assert_eq!(arr[3], json!(8));
    assert_eq!(arr.as_array().unwrap()[2], Value::Null);

    assert!(Value::Array(vec![]).is_array());
    assert!(Value::Bool(true).is_boolean());
    assert!(Value::Number(Number::from(1)).is_number());
    assert!(Value::String("x".to_string()).is_string());
    assert!(Value::Null.is_null());
    assert!(!Value::Null.is_object());
}

#[test]
fn map_api_and_generic_default() {
    let defaulted = Map::new();
    assert!(defaulted.is_empty());
    let mut map = Map::new();
    map.insert("b".to_string(), json!(2));
    map.insert("a".to_string(), json!(1));
    assert_eq!(map.len(), 2);
    assert!(!map.is_empty());
    assert!(map.contains_key("a"));
    assert_eq!(map.get("a"), Some(&json!(1)));
    assert_eq!(map["b"], json!(2));
    assert_eq!(map.remove("b"), Some(json!(2)));
    assert_eq!(map.remove("b"), None);
    if let Some(value) = map.get_mut("a") {
        *value = json!(3);
    }
    assert_eq!(map.get("a"), Some(&json!(3)));
    let keys: Vec<&String> = map.keys().collect();
    assert_eq!(keys.len(), 1);
    let values: Vec<&Value> = map.values().collect();
    assert_eq!(values.len(), 1);
    let mut count = 0usize;
    for (_key, value) in &map {
        assert_eq!(value, &json!(3));
        count += 1;
    }
    assert_eq!(count, 1);
    for (_key, value) in map.iter_mut() {
        *value = json!(4);
    }
    assert_eq!(map["a"], json!(4));
    let mut typed: Map<String, Value> = Map::with_capacity(4);
    typed.insert("k".to_string(), Value::Null);
    let owned: Vec<(String, Value)> = typed.clone().into_iter().collect();
    assert_eq!(owned.len(), 1);
    typed.clear();
    assert!(typed.is_empty());
    let default_map: Map<String, Value> = Map::default();
    assert!(default_map.is_empty());
    let defaulted_map = Map::default();
    assert!(defaulted_map.is_empty());
    let object_value = Value::Object(map);
    assert_eq!(object_value["a"], json!(4));
    let mut converted: BTreeMap<String, Value> = BTreeMap::new();
    converted.insert("x".to_string(), json!(1));
    let wrapped: Map<String, Value> = typed_from_btree(converted);
    assert_eq!(wrapped.get("x"), Some(&json!(1)));
}

fn typed_from_btree(tree: BTreeMap<String, Value>) -> Map<String, Value> {
    let mut map = Map::new();
    for (key, value) in tree {
        map.insert(key, value);
    }
    map
}

#[test]
fn value_display_and_compact_output() {
    let value = json!({
        "a": 1,
        "b": [true, false, null, "text", {"nested": 2.5}],
        "escaped": "line\nbreak\t\"quote\"\\slash\u{0001}",
        "unicode": "héllo",
    });
    let text = value.to_string();
    assert_eq!(
        text,
        "{\"a\":1,\"b\":[true,false,null,\"text\",{\"nested\":2.5}],\"escaped\":\"line\\nbreak\\t\\\"quote\\\"\\\\slash\\u0001\",\"unicode\":\"héllo\"}"
    );
    let reparsed: Value = from_str(&text).unwrap();
    assert_eq!(reparsed, value);
    let parsed_display: Value = "{\"k\":[1,2]}".parse().unwrap();
    assert_eq!(parsed_display.to_string(), "{\"k\":[1,2]}");
    assert_eq!(format!("{}", json!(null)), "null");
    assert_eq!(format!("{}", json!("s")), "\"s\"");
    assert_eq!(format!("{}", Number::from_i64(-3)), "-3");
}

#[test]
fn serialization_functions() {
    let value = json!({"b": [1, 2], "a": "x"});
    let compact = to_string(&value).unwrap();
    assert_eq!(compact, "{\"a\":\"x\",\"b\":[1,2]}");
    assert_eq!(to_vec(&value).unwrap(), compact.as_bytes());
    let pretty = String::from_utf8(to_vec_pretty(&value).unwrap()).unwrap();
    assert_eq!(
        pretty,
        "{\n  \"a\": \"x\",\n  \"b\": [\n    1,\n    2\n  ]\n}"
    );
    let pretty_empty =
        String::from_utf8(to_vec_pretty(&json!({"a": [], "b": {}})).unwrap()).unwrap();
    assert_eq!(pretty_empty, "{\n  \"a\": [],\n  \"b\": {}\n}");
    let direct = to_value(vec![1, 2, 3]).unwrap();
    assert_eq!(direct, json!([1, 2, 3]));
    let value_back: Vec<i32> = from_value(direct).unwrap();
    assert_eq!(value_back, vec![1, 2, 3]);
    let parsed: Vec<i32> = from_slice(b"[4,5]").unwrap();
    assert_eq!(parsed, vec![4, 5]);
    let parsed_str: String = from_str("\"abc\"").unwrap();
    assert_eq!(parsed_str, "abc");
    let root_text: Vec<u8> = tinyjson::to_vec(&json!({"x": 1})).unwrap();
    assert_eq!(root_text, b"{\"x\":1}");
    let root_parsed: i32 = tinyjson::from_str("12").unwrap();
    assert_eq!(root_parsed, 12);
}

#[test]
fn number_and_value_conversions() {
    let signed = Number::from_i64(-7);
    assert_eq!(signed.as_i64(), Some(-7));
    assert_eq!(signed.as_u64(), None);
    assert_eq!(signed.as_f64(), Some(-7.0));
    assert!(signed.is_i64());
    assert!(!signed.is_u64());
    assert!(!signed.is_f64());
    let unsigned = Number::from(7u64);
    assert_eq!(unsigned.as_u64(), Some(7));
    assert_eq!(unsigned.as_i64(), Some(7));
    assert!(unsigned.is_u64());
    let float = Number::from(1.5f64);
    assert!(!float.is_i64());
    assert!(!float.is_u64());
    assert!(float.is_f64());
    assert_eq!(float.as_f64(), Some(1.5));
    assert_eq!(Number::from(2.0f64).to_string(), "2.0");
    assert_eq!(Number::from_f64(f64::NAN), None);
    assert_eq!(Number::from(1.25f32).as_f64(), Some(1.25));
    assert_eq!(Number::from(3u8).as_i64(), Some(3));

    assert_eq!(Value::from(true), json!(true));
    assert_eq!(Value::from("abc"), json!("abc"));
    assert_eq!(Value::from(String::from("abc")), json!("abc"));
    assert_eq!(Value::from(1i8), json!(1));
    assert_eq!(Value::from(1i16), json!(1));
    assert_eq!(Value::from(1i32), json!(1));
    assert_eq!(Value::from(1i64), json!(1));
    assert_eq!(Value::from(1isize), json!(1));
    assert_eq!(Value::from(1u8), json!(1));
    assert_eq!(Value::from(1u16), json!(1));
    assert_eq!(Value::from(1u32), json!(1));
    assert_eq!(Value::from(1usize), json!(1));
    assert_eq!(Value::from(1u128), json!(1));
    assert_eq!(Value::from(-1i128), json!(-1));
    assert_eq!(Value::from(2.5f32), json!(2.5));
    assert_eq!(Value::from(f64::INFINITY), Value::Null);
    assert_eq!(Value::from(()), Value::Null);
    assert_eq!(Value::from(Some(1)), json!(1));
    assert_eq!(Value::from(Option::<i32>::None), Value::Null);
    assert_eq!(Value::from(vec![json!(1)]), json!([1]));
    assert_eq!(Value::from(vec![1, 2, 3]), json!([1, 2, 3]));
    assert_eq!(Value::from(&String::from("s")), json!("s"));
    let mut map = Map::new();
    map.insert("a".to_string(), json!(1));
    assert_eq!(Value::from(map), json!({"a": 1}));
    assert_eq!(Value::from(Number::from_u64(5)), json!(5));
}

#[test]
fn tinyjson_value_conversions() {
    let original = tinyjson::parse_str(
        "{\"a\":1,\"b\":[true,\"x\",2.5],\"c\":null}",
        tinyjson::ParseFlags::EMPTY,
    )
    .unwrap()
    .unwrap();
    let converted = Value::from(original.clone());
    assert_eq!(converted["a"], json!(1));
    assert_eq!(converted["b"][1], json!("x"));
    assert_eq!(converted["c"], Value::Null);
    let back = tinyjson::Value::from(converted);
    assert_eq!(back, original);

    let hex = tinyjson::Value::Int(tinyjson::SharedStr::from("0x1f".to_string()));
    let hex_value = Value::from(hex);
    assert_eq!(hex_value, json!(31));
    let hex_back = tinyjson::Value::from(json!(31));
    assert_eq!(hex_back.as_i64(), Some(31));
    let huge = tinyjson::Value::Int(tinyjson::SharedStr::from(
        "170141183460469231731687303715884105727".to_string(),
    ));
    let huge_value = Value::from(huge);
    assert_eq!(
        huge_value.to_string(),
        "170141183460469231731687303715884105727"
    );
    let huge_back = tinyjson::Value::from(huge_value);
    assert_eq!(
        huge_back.number_literal(),
        Some("170141183460469231731687303715884105727")
    );
    let float_back = tinyjson::Value::from(json!(2.5));
    assert_eq!(float_back.number_literal(), Some("2.5"));
    let object = tinyjson::Value::from(json!({"z": 1, "a": 2}));
    assert_eq!(object.get("a").unwrap().as_i64(), Some(2));
}

#[test]
fn error_type_and_conversions() {
    let tiny_error =
        tinyjson::parse_str("{\n  \"a\": ,\n}", tinyjson::ParseFlags::EMPTY).unwrap_err();
    let parse_error = from_str::<Value>("{\n  \"a\": ,\n}").unwrap_err();
    assert_eq!(parse_error.line(), tiny_error.line as usize);
    assert_eq!(parse_error.column(), tiny_error.column as usize);
    assert!(parse_error.line() >= 1);
    assert!(parse_error.to_string().contains("expected value"));
    assert!(parse_error.to_string().contains("line"));
    let converted = Error::from(tiny_error);
    assert_eq!(converted.line(), tiny_error.line as usize);
    assert_eq!(converted.column(), tiny_error.column as usize);
    assert!(!converted.to_string().contains("near line"));
    let back: tinyjson::Error = converted.into();
    assert_eq!(back, tiny_error);

    let data_error = from_str::<i32>("\"text\"").unwrap_err();
    assert_eq!(data_error.line(), 0);
    assert_eq!(data_error.column(), 0);
    assert!(data_error.to_string().contains("invalid type"));
    let back_data: tinyjson::Error = data_error.into();
    assert_eq!(back_data.line, 1);
    assert_eq!(back_data.column, 1);

    let empty_error = from_str::<Value>("").unwrap_err();
    assert_eq!(empty_error.line(), 1);
    let invalid_utf8 = from_slice::<Value>(&[0xff, 0xfe]).unwrap_err();
    assert!(invalid_utf8.to_string().contains("invalid UTF-8"));
    assert_eq!(invalid_utf8.column(), 1);
    let manual = Error::new("boom", 3, 4);
    assert_eq!(manual.to_string(), "boom at line 3 column 4");
    assert_eq!(manual.line(), 3);
    assert_eq!(manual.column(), 4);
    let boxed: Box<dyn std::error::Error> = Box::new(manual);
    assert!(boxed.to_string().contains("boom"));
    assert!(Error::from(tiny_error)
        .to_string()
        .contains("expected value"));
}

#[test]
fn result_alias_and_error_message_helper() {
    let result: tinyjson::json::Result<Value> = from_str("true");
    assert_eq!(result.unwrap(), json!(true));
    assert!(!tinyjson::json::error_message("abc").is_empty());
    let err = to_value(FailingSerialize).unwrap_err();
    assert!(err.to_string().contains("key must be a string"));
}

struct FailingSerialize;

impl tinyjson::serialization::Serialize for FailingSerialize {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: tinyjson::serialization::Serializer,
    {
        let mut state = serializer.serialize_map(Some(1))?;
        tinyjson::serialization::SerializeMap::serialize_key(&mut state, &vec![1, 2])?;
        tinyjson::serialization::SerializeMap::serialize_value(&mut state, &1)?;
        tinyjson::serialization::SerializeMap::end(state)
    }
}
