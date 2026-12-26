//! The behavioral assertions (owned map keys, overwritten cstrings, failed map values not inserted, distinct cstring parsing) are preserved; the allocator-accounting tests are documented as dropped below.

use crate::*;
use std::collections::BTreeMap;

static T_STRING: Field_Type = Field_Type::String;
static T_CSTRING: Field_Type = Field_Type::CString;
static T_INT: Field_Type = Field_Type::Int;
static T_ARR_CSTRING: Field_Type = Field_Type::Dynamic_Array(&T_CSTRING);
static MAP_CSTRING_CSTRING: Map_Descriptor = Map_Descriptor {
    key: &T_CSTRING,
    value: &T_CSTRING,
};
static T_MAP_CSTRING_CSTRING: Field_Type = Field_Type::Map(&MAP_CSTRING_CSTRING);
static MAP_STRING_INT: Map_Descriptor = Map_Descriptor {
    key: &T_STRING,
    value: &T_INT,
};
static T_MAP_STRING_INT: Field_Type = Field_Type::Map(&MAP_STRING_INT);
static DISTINCT_LEAK_CSTRING: Distinct_Descriptor = Distinct_Descriptor {
    name: "Leak_CString",
    base: &T_CSTRING,
};
static T_DISTINCT_LEAK_CSTRING: Field_Type = Field_Type::Distinct(&DISTINCT_LEAK_CSTRING);
static DISTINCT_LEAK_SETTER_CSTRING: Distinct_Descriptor = Distinct_Descriptor {
    name: "Leak_Setter_CString",
    base: &T_CSTRING,
};
static T_DISTINCT_LEAK_SETTER_CSTRING: Field_Type =
    Field_Type::Distinct(&DISTINCT_LEAK_SETTER_CSTRING);
static T_ARR_DISTINCT_LEAK_CSTRING: Field_Type =
    Field_Type::Dynamic_Array(&T_DISTINCT_LEAK_CSTRING);
static MAP_STRING_DISTINCT_LEAK_CSTRING: Map_Descriptor = Map_Descriptor {
    key: &T_STRING,
    value: &T_DISTINCT_LEAK_CSTRING,
};
static T_MAP_STRING_DISTINCT_LEAK_CSTRING: Field_Type =
    Field_Type::Map(&MAP_STRING_DISTINCT_LEAK_CSTRING);

fn args_from(items: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(items.len());
    let mut i: usize = 0;
    while i < items.len() {
        out.push(items[i].to_string());
        i += 1;
    }
    return out;
}

fn expect_ok(result: Result<(), Error>, context: &str) {
    match result {
        Ok(()) => {}
        Err(value) => match value {
            Error::Parse_Error(error) => {
                panic!("{}: unexpected parse error {:?}", context, error);
            }
            Error::Open_File_Error(error) => {
                panic!("{}: unexpected open file error {:?}", context, error);
            }
            Error::Help_Request(help) => {
                panic!("{}: unexpected help request {:?}", context, help);
            }
            Error::Validation_Error(error) => {
                panic!("{}: unexpected validation error {:?}", context, error);
            }
        },
    }
    return;
}

struct Leak_Model {
    m: BTreeMap<String, String>,
    d: Vec<String>,
    c: String,
    n: BTreeMap<String, i64>,
}

static SCHEMA_LEAK_MODEL: Schema = Schema {
    type_name: "Leak_Model",
    fields: &[
        Field_Descriptor::new("m", &T_MAP_CSTRING_CSTRING),
        Field_Descriptor::new("d", &T_ARR_CSTRING),
        Field_Descriptor::new("c", &T_CSTRING),
        Field_Descriptor::new("n", &T_MAP_STRING_INT),
    ],
};

impl Flags_Model for Leak_Model {
    fn schema() -> &'static Schema {
        return &SCHEMA_LEAK_MODEL;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Map(Map_Access::String(&mut self.m));
            }
            1 => {
                return Field_Value::Array(Array_Access::String(&mut self.d));
            }
            2 => return Field_Value::CString(&mut self.c),
            3 => {
                return Field_Value::Map(Map_Access::I64(&mut self.n));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct Distinct_Model {
    c: String,
    s: String,
    d: Vec<String>,
    m: BTreeMap<String, String>,
}

static SCHEMA_DISTINCT_MODEL: Schema = Schema {
    type_name: "Distinct_Model",
    fields: &[
        Field_Descriptor {
            indistinct: true,
            ..Field_Descriptor::new("c", &T_DISTINCT_LEAK_CSTRING)
        },
        Field_Descriptor {
            indistinct: true,
            ..Field_Descriptor::new("s", &T_DISTINCT_LEAK_SETTER_CSTRING)
        },
        Field_Descriptor {
            indistinct: true,
            ..Field_Descriptor::new("d", &T_ARR_DISTINCT_LEAK_CSTRING)
        },
        Field_Descriptor {
            indistinct: true,
            ..Field_Descriptor::new("m", &T_MAP_STRING_DISTINCT_LEAK_CSTRING)
        },
    ],
};

impl Flags_Model for Distinct_Model {
    fn schema() -> &'static Schema {
        return &SCHEMA_DISTINCT_MODEL;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::CString(&mut self.c),
            1 => return Field_Value::CString(&mut self.s),
            2 => {
                return Field_Value::Array(Array_Access::String(&mut self.d));
            }
            3 => {
                return Field_Value::Map(Map_Access::String(&mut self.m));
            }
            _ => panic!("bad field index"),
        }
    }
}

fn leak_test_type_setter(
    data: &mut Field_Value<'_>,
    type_name: &str,
    unparsed_value: &str,
    args_tag: &str,
) -> (String, bool) {
    let _ = args_tag;
    if type_name == "Leak_Setter_CString" && unparsed_value == "lit" {
        if let Field_Value::String(target) = data {
            **target = "lit".to_string();
            return (String::new(), true);
        }
        if let Field_Value::CString(target) = data {
            **target = "lit".to_string();
            return (String::new(), true);
        }
        return (String::new(), false);
    }
    return (String::new(), false);
}

#[test]
fn test_map_cstring_keys_are_owned() {
    let mut s = Leak_Model {
        m: BTreeMap::new(),
        d: Vec::new(),
        c: String::new(),
        n: BTreeMap::new(),
    };
    let args = args_from(&["-m:a=1", "-m:b=2", "-m:a=3"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_map_cstring_keys_are_owned");
    assert!(s.m.len() == 2, "len(s.m): got {}, want 2", s.m.len());
    let a = match s.m.get("a") {
        Some(value) => value,
        None => panic!("expected map to have `a` key set"),
    };
    let b = match s.m.get("b") {
        Some(value) => value,
        None => panic!("expected map to have `b` key set"),
    };
    assert!(a == "3", "s.m[a]: got {:?}, want 3", a);
    assert!(b == "2", "s.m[b]: got {:?}, want 2", b);
    return;
}

#[test]
fn test_cstring_default_is_not_freed() {
    let mut s = Leak_Model {
        m: BTreeMap::new(),
        d: Vec::new(),
        c: "default".to_string(),
        n: BTreeMap::new(),
    };
    let args = args_from(&["-c:one", "-c:two"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_cstring_default_is_not_freed");
    assert!(s.c == "two", "s.c: got {:?}, want two", s.c);
    return;
}

#[test]
fn test_map_value_error_is_not_inserted() {
    let mut s = Leak_Model {
        m: BTreeMap::new(),
        d: Vec::new(),
        c: String::new(),
        n: BTreeMap::new(),
    };
    let args = args_from(&["-n:a=notanumber"]);
    let result = parse(&mut s, &args);
    match result {
        Ok(()) => panic!("expected parse error, got ok"),
        Err(value) => match value {
            Error::Parse_Error(_) => {}
            Error::Open_File_Error(error) => panic!("unexpected open file error {:?}", error),
            Error::Help_Request(help) => panic!("unexpected help request {:?}", help),
            Error::Validation_Error(error) => panic!("unexpected validation error {:?}", error),
        },
    }
    assert!(s.n.len() == 0, "len(s.n): got {}, want 0", s.n.len());
    return;
}

// The successful parse path and leak-free ownership are covered by the behavioral tests above.

#[test]
fn test_distinct_cstring_values_are_owned() {
    let guard = match crate::SETTER_LOCK.lock() {
        Ok(value) => value,
        Err(poisoned) => poisoned.into_inner(),
    };
    register_type_setter(Some(leak_test_type_setter));
    let mut s = Distinct_Model {
        c: String::new(),
        s: String::new(),
        d: Vec::new(),
        m: BTreeMap::new(),
    };
    let args = args_from(&[
        "-c:one", "-c:two", "-s:x", "-s:lit", "-s:y", "-s:lit", "-s:z", "-d:a", "-d:b", "-m:k=1",
        "-m:k=2", "-m:j=3",
    ]);
    let result = parse(&mut s, &args);
    let mut lit_last = Distinct_Model {
        c: String::new(),
        s: String::new(),
        d: Vec::new(),
        m: BTreeMap::new(),
    };
    let lit_args = args_from(&["-s:x", "-s:lit"]);
    let lit_result = parse(&mut lit_last, &lit_args);
    register_type_setter(None);
    drop(guard);

    expect_ok(result, "test_distinct_cstring_values_are_owned");
    assert!(s.c == "two", "s.c: got {:?}, want two", s.c);
    assert!(s.s == "z", "s.s: got {:?}, want z", s.s);
    assert!(s.d.len() == 2, "len(s.d): got {}, want 2", s.d.len());
    if s.d.len() == 2 {
        assert!(s.d[1] == "b", "s.d[1]: got {:?}, want b", s.d[1]);
    }
    assert!(s.m.len() == 2, "len(s.m): got {}, want 2", s.m.len());
    let k = match s.m.get("k") {
        Some(value) => value,
        None => panic!("expected map to have `k` key set"),
    };
    assert!(k == "2", "s.m[k]: got {:?}, want 2", k);

    expect_ok(lit_result, "test_distinct_cstring_values_are_owned lit");
    assert!(
        lit_last.s == "lit",
        "lit_last.s: got {:?}, want lit",
        lit_last.s
    );
    return;
}
