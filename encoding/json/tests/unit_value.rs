use tinyjson::value::Value;
use tinyjson::Object;

#[test]
fn add_remove_and_unify() {
    let mut obj = Object::default();
    obj.add_str("a", "1", true);
    obj.add_str("a", "2", true); // unify: replaces the value
    obj.add_str("b", "3", false);
    obj.add_str("b", "4", false); // no unify: duplicate key kept
    assert_eq!(obj.pairs.len(), 3);
    assert_eq!(obj.find_pair("a").unwrap().value, Value::Str("2".into()));
    assert_eq!(obj.find_pair("b").unwrap().value, Value::Str("3".into()));
    assert!(obj.remove("a"));
    assert!(!obj.remove("a"));
    assert_eq!(obj.pairs.len(), 2);
}

#[test]
fn number_literals() {
    let v = Value::Int("0x1f".into());
    assert_eq!(v.as_i64(), Some(31));
    assert_eq!(Value::Int("007".into()).as_i64(), Some(7));
    assert_eq!(Value::Int("-.5".into()).as_f64(), Some(-0.5));
    assert_eq!(Value::Int("1e+6".into()).as_f64(), Some(1_000_000.0));
    assert_eq!(Value::Flt(".42".into()).as_f64(), Some(0.42));
    assert_eq!(v.number_literal(), Some("0x1f"));
}

#[test]
fn value_shape_helpers() {
    let mut v = Value::newarray();
    v.as_array().unwrap();
    assert!(!v.remove_index(0));
    v = Value::Array(vec![Value::Null, Value::Bool(true)]);
    assert!(v.remove_index(0));
    assert_eq!(v.as_array().unwrap().len(), 1);
    assert!(Value::Str("abc".into()).is_ident());
    assert!(!Value::Str("a b".into()).is_ident());
    assert!(Value::Null.is_null());
}
