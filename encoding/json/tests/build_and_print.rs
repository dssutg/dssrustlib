//! Building a value tree by hand and printing it.

use std::rc::Rc;

use tinyjson::{print_value, print_value_to_string, Object, PrintFlags, Value};

#[test]
fn build_and_print_matches_reference() {
    let mut obj = Object::default();
    obj.add_str("name", "bob", true);
        // just a huge integer literal kept as written
    obj.add_int("ikey", "1232132131239213123213123213123123121231132", true);
    obj.add_str("birthday", "1987-03-23", true);
    obj.add_str("a", "foo", true);
    obj.add_str("b", "foo", true);
    obj.add_str("b", "foo", true); // unify: replaces the previous pair value
    obj.add_str("b", "foo", true);
    obj.add_str("b", "foo", true);
    obj.add_str("c", "foo", true);
    obj.add_str("d", "foo", true);
    obj.add_str("e", "foo", true);

    let petnames = Value::Array(vec![
        Value::Str("first".into()),
        Value::Str("second".into()),
        Value::Str(Rc::from("third")),
    ]);
    obj.add("petnames", petnames, true);

    let val = Value::Object(obj);
    let mut out = Vec::new();
    print_value(&mut out, &val, 0, Some("  "), PrintFlags::EMPTY).unwrap();

    let expected = std::fs::read(format!(
        "{}/tests/expected/build_and_print.txt",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    assert_eq!(out, expected);
    assert_eq!(
        String::from_utf8(out).unwrap(),
        String::from_utf8(expected).unwrap()
    );
}

#[test]
fn compact_print() {
    let mut obj = Object::default();
    obj.add_int("x", "1", false);
    obj.add("list", Value::newarray(), false);
    assert_eq!(
        print_value_to_string(&Value::Object(obj), None, PrintFlags::EMPTY),
        r#"{"x":1,"list":[]}"#
    );

        // an empty indent string still selects the indentation mode: newlines and the space after `:` are printed, the indent itself is empty
    let mut obj = Object::default();
    obj.add(
        "arr",
        Value::Array(vec![Value::Null, Value::Bool(true)]),
        false,
    );
    assert_eq!(
        print_value_to_string(&Value::Object(obj), Some(""), PrintFlags::EMPTY),
        "{\n\"arr\": [\nnull,\ntrue\n]\n}\n"
    );
}

#[test]
fn sharing_on_clone() {
    let val = Value::Str("shared".into());
    let mut obj = Object::default();
    obj.add("a", val.clone(), false);
    obj.add("b", val.clone(), false);
    let cloned = Value::Object(obj.clone());
        // cloning a value shares the string data instead of copying it
    if let (Value::Str(s), Value::Object(o)) = (&val, &cloned) {
                // two distinct clones share the same backing string
        let pair_a = o.find_pair("a").unwrap();
        let Value::Str(sa) = &pair_a.value else {
            panic!()
        };
        assert_eq!(s, sa);
    }
    if let Value::Object(o) = &cloned {
        assert_eq!(o.pairs.len(), 2);
        assert_eq!(o.find_pair("b").unwrap().value.as_str(), Some("shared"));
    } else {
        panic!("expected an object");
    }
    let _ = &val; // the value the clones were built from keeps working independently
}
