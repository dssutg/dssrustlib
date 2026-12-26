//! Serialization compatibility tests: traits, standard impls, and derive attributes.

use std::collections::{BTreeMap, HashMap};
use tinyjson::json::{
    from_slice, from_str, from_value, json, to_string, to_value, to_vec, to_vec_pretty, Value,
};
use tinyjson::serialization::de::DeserializeOwned;
use tinyjson::serialization::{Deserialize, Serialize};

pub use tinyjson::__private;

fn roundtrip<T>(value: &T) -> T
where
    T: Serialize + DeserializeOwned,
{
    let text = match to_string(value) {
        Ok(text) => text,
        Err(error) => panic!("serialize failed: {}", error),
    };
    match from_str::<T>(&text) {
        Ok(decoded) => decoded,
        Err(error) => panic!("deserialize failed for {}: {}", text, error),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson", rename_all = "snake_case")]
struct NetworkConfig {
    host_name: String,
    #[json(rename = "portNumber")]
    port: u16,
    enabled: bool,
    retries: u32,
}

#[test]
fn derive_struct_with_rename_all_and_rename() {
    let config = NetworkConfig {
        host_name: "localhost".to_string(),
        port: 8080,
        enabled: true,
        retries: 3,
    };
    let text = to_string(&config).unwrap();
    assert_eq!(
        text,
        "{\"enabled\":true,\"host_name\":\"localhost\",\"portNumber\":8080,\"retries\":3}"
    );
    assert_eq!(roundtrip(&config), config);
    let from_value_result = from_value::<NetworkConfig>(json!({
        "host_name": "example",
        "portNumber": 443,
        "enabled": false,
        "retries": 1
    }))
    .unwrap();
    assert_eq!(from_value_result.host_name, "example");
    assert_eq!(from_value_result.port, 443);
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[json(crate = "tinyjson", default)]
struct DefaultsConfig {
    name: String,
    count: u32,
    #[json(default = "default_items")]
    items: Vec<String>,
}

fn default_items() -> Vec<String> {
    vec!["a".to_string(), "b".to_string()]
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson", default)]
struct CustomDefaults {
    enabled: bool,
    count: u32,
    label: String,
    optional: Option<String>,
    #[json(default = "custom_field_default")]
    override_count: u32,
}

fn custom_field_default() -> u32 {
    return 99;
}

impl Default for CustomDefaults {
    fn default() -> Self {
        return Self {
            enabled: true,
            count: 7,
            label: "struct-default".to_string(),
            optional: Some("present".to_string()),
            override_count: 11,
        };
    }
}

#[test]
fn derive_struct_level_default_uses_struct_default() {
    let parsed: CustomDefaults = from_str("{}").unwrap();
    assert!(parsed.enabled);
    assert_eq!(parsed.count, 7);
    assert_eq!(parsed.label, "struct-default");
    assert_eq!(parsed.optional.as_deref(), Some("present"));
    assert_eq!(parsed.override_count, 99);
    let partial: CustomDefaults = from_str("{\"count\":3}").unwrap();
    assert!(partial.enabled);
    assert_eq!(partial.count, 3);
    assert_eq!(partial.label, "struct-default");
    assert_eq!(partial.optional.as_deref(), Some("present"));
    assert_eq!(partial.override_count, 99);

    let seq: CustomDefaults = from_str("[true, 4]").unwrap();
    assert!(seq.enabled);
    assert_eq!(seq.count, 4);
    assert_eq!(seq.label, "struct-default");
    assert_eq!(seq.optional.as_deref(), Some("present"));
    assert_eq!(seq.override_count, 99);
}

#[test]
fn derive_struct_defaults() {
    let parsed: DefaultsConfig = from_str("{}").unwrap();
    assert_eq!(parsed.name, "");
    assert_eq!(parsed.count, 0);
    assert_eq!(parsed.items, vec!["a".to_string(), "b".to_string()]);
    let text = to_string(&parsed).unwrap();
    assert_eq!(text, "{\"count\":0,\"items\":[\"a\",\"b\"],\"name\":\"\"}");

    let custom: DefaultsConfig = from_str("{\"name\":\"x\",\"count\":5}").unwrap();
    assert_eq!(custom.name, "x");
    assert_eq!(custom.count, 5);
    assert_eq!(custom.items, vec!["a".to_string(), "b".to_string()]);
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson")]
struct PartialDefaults {
    required: i32,
    #[json(default)]
    optional: bool,
    #[json(skip)]
    skipped: String,
    #[json(skip_serializing)]
    write_only: i32,
    #[json(skip_deserializing)]
    read_only: i32,
}

#[test]
fn derive_field_default_and_skip_attributes() {
    let parsed: PartialDefaults = from_str("{\"required\":7,\"write_only\":9}").unwrap();
    assert_eq!(parsed.required, 7);
    assert!(!parsed.optional);
    assert_eq!(parsed.skipped, "");
    assert_eq!(parsed.write_only, 9);
    assert_eq!(parsed.read_only, 0);
    let text = to_string(&parsed).unwrap();
    assert!(!text.contains("skipped"));
    assert!(!text.contains("write_only"));
    assert!(text.contains("\"read_only\":0"));
    assert_eq!(text, "{\"optional\":false,\"read_only\":0,\"required\":7}");
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson", deny_unknown_fields)]
struct StrictConfig {
    value: i32,
}

#[test]
fn deny_unknown_fields_rejects_extra_keys() {
    let ok: StrictConfig = from_str("{\"value\":1}").unwrap();
    assert_eq!(ok.value, 1);
    let err = from_str::<StrictConfig>("{\"value\":1,\"extra\":2}").unwrap_err();
    assert!(err.to_string().contains("unknown field"));
    let err2 = from_str::<StrictConfig>("{\"value\":1,\"nested\":{\"a\":[1,2,3]}}").unwrap_err();
    assert!(err2.to_string().contains("unknown field"));
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson")]
struct LooseConfig {
    value: i32,
}

#[test]
fn unknown_fields_are_ignored_by_default() {
    let parsed: LooseConfig =
        from_str("{\"value\":1,\"extra\":{\"nested\":[1,2,3]},\"list\":[1,2]}").unwrap();
    assert_eq!(parsed.value, 1);
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson", rename_all = "camelCase")]
struct CamelConfig {
    first_name: String,
    last_name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson", rename_all = "PascalCase")]
struct PascalConfig {
    first_name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson", rename_all = "kebab-case")]
struct KebabConfig {
    first_name: String,
    #[json(default)]
    other_field: i32,
}

#[test]
fn rename_all_styles() {
    let camel = CamelConfig {
        first_name: "Ada".to_string(),
        last_name: "Lovelace".to_string(),
    };
    assert_eq!(
        to_string(&camel).unwrap(),
        "{\"firstName\":\"Ada\",\"lastName\":\"Lovelace\"}"
    );
    assert_eq!(roundtrip(&camel), camel);
    let pascal = PascalConfig {
        first_name: "Ada".to_string(),
    };
    assert_eq!(to_string(&pascal).unwrap(), "{\"FirstName\":\"Ada\"}");
    let kebab = KebabConfig {
        first_name: "Ada".to_string(),
        other_field: 2,
    };
    assert_eq!(
        to_string(&kebab).unwrap(),
        "{\"first-name\":\"Ada\",\"other-field\":2}"
    );
    assert_eq!(roundtrip(&kebab), kebab);
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson", rename_all = "snake_case")]
enum Mode {
    Fast,
    Slow,
    #[json(rename = "custom-name")]
    Custom,
}

#[test]
fn derive_enum_unit_variants() {
    assert_eq!(to_string(&Mode::Fast).unwrap(), "\"fast\"");
    assert_eq!(to_string(&Mode::Slow).unwrap(), "\"slow\"");
    assert_eq!(to_string(&Mode::Custom).unwrap(), "\"custom-name\"");
    assert_eq!(from_str::<Mode>("\"fast\"").unwrap(), Mode::Fast);
    assert_eq!(from_str::<Mode>("\"slow\"").unwrap(), Mode::Slow);
    assert_eq!(from_str::<Mode>("\"custom-name\"").unwrap(), Mode::Custom);
    let err = from_str::<Mode>("\"unknown\"").unwrap_err();
    assert!(err.to_string().contains("unknown variant"));
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[json(crate = "tinyjson", try_from = "String", into = "String")]
enum Key {
    Alpha,
    Beta,
}

impl From<Key> for String {
    fn from(value: Key) -> String {
        match value {
            Key::Alpha => "alpha".to_string(),
            Key::Beta => "beta".to_string(),
        }
    }
}

impl TryFrom<String> for Key {
    type Error = String;
    fn try_from(value: String) -> Result<Key, String> {
        match value.as_str() {
            "alpha" => Ok(Key::Alpha),
            "beta" => Ok(Key::Beta),
            other => Err(format!("bad key: {}", other)),
        }
    }
}

#[test]
fn derive_try_from_and_into() {
    assert_eq!(to_string(&Key::Alpha).unwrap(), "\"alpha\"");
    assert_eq!(to_string(&Key::Beta).unwrap(), "\"beta\"");
    assert_eq!(from_str::<Key>("\"alpha\"").unwrap(), Key::Alpha);
    let err = from_str::<Key>("\"gamma\"").unwrap_err();
    assert!(err.to_string().contains("bad key: gamma"));
    let map: BTreeMap<Key, i32> = from_str("{\"alpha\":1,\"beta\":2}").unwrap();
    assert_eq!(map.get(&Key::Alpha), Some(&1));
    assert_eq!(map.get(&Key::Beta), Some(&2));
    assert_eq!(to_string(&map).unwrap(), "{\"alpha\":1,\"beta\":2}");
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson")]
struct Nested {
    title: String,
    mode: Mode,
    key: Key,
    tags: Vec<String>,
    optional: Option<u32>,
    fixed: [u8; 3],
    pairs: Vec<(u32, String)>,
    boxed: Box<u8>,
    marker: char,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson")]
struct OptionalField {
    required: i32,
    maybe: Option<String>,
    qualified: std::option::Option<u8>,
}

#[test]
fn missing_option_fields_default_to_none() {
    let parsed: OptionalField = from_str("{\"required\":3}").unwrap();
    assert_eq!(parsed.required, 3);
    assert_eq!(parsed.maybe, None);
    assert_eq!(parsed.qualified, None);
    let parsed_some: OptionalField =
        from_str("{\"required\":3,\"maybe\":\"yes\",\"qualified\":7}").unwrap();
    assert_eq!(parsed_some.maybe.as_deref(), Some("yes"));
    assert_eq!(parsed_some.qualified, Some(7));
}

#[test]
fn derive_nested_structs_enums_containers() {
    let value = Nested {
        title: "demo".to_string(),
        mode: Mode::Slow,
        key: Key::Beta,
        tags: vec!["x".to_string(), "y".to_string()],
        optional: Some(9),
        fixed: [1, 2, 3],
        pairs: vec![(1, "one".to_string()), (2, "two".to_string())],
        boxed: Box::new(4),
        marker: 'z',
    };
    let encoded = to_value(&value).unwrap();
    assert_eq!(encoded["title"], json!("demo"));
    assert_eq!(encoded["mode"], json!("slow"));
    assert_eq!(encoded["key"], json!("beta"));
    assert_eq!(encoded["optional"], json!(9));
    assert_eq!(encoded["fixed"], json!([1, 2, 3]));
    assert_eq!(roundtrip(&value), value);

    let none_value = Nested {
        optional: None,
        ..value
    };
    let decoded = from_str::<Nested>(&to_string(&none_value).unwrap()).unwrap();
    assert_eq!(decoded.optional, None);

    let from_slice_value: Nested = from_slice(to_string(&none_value).unwrap().as_bytes()).unwrap();
    assert_eq!(from_slice_value, none_value);

    let pretty = String::from_utf8(to_vec_pretty(&none_value).unwrap()).unwrap();
    assert!(pretty.contains("\n  \"fixed\""));
    let vec_bytes = to_vec(&none_value).unwrap();
    assert_eq!(
        String::from_utf8(vec_bytes).unwrap(),
        to_string(&none_value).unwrap()
    );
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson", rename_all = "camelCase")]
struct MapHost {
    by_name: HashMap<String, i32>,
    ordered: BTreeMap<String, bool>,
    names: Vec<String>,
}

#[test]
fn hashmap_and_btreemap() {
    let mut by_name = HashMap::new();
    by_name.insert("a".to_string(), 1);
    by_name.insert("b".to_string(), 2);
    let mut ordered = BTreeMap::new();
    ordered.insert("z".to_string(), true);
    ordered.insert("a".to_string(), false);
    let host = MapHost {
        by_name,
        ordered,
        names: vec!["n".to_string()],
    };
    let text = to_string(&host).unwrap();
    assert_eq!(
        text,
        "{\"byName\":{\"a\":1,\"b\":2},\"names\":[\"n\"],\"ordered\":{\"a\":false,\"z\":true}}"
    );
    assert_eq!(roundtrip(&host), host);
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "crate")]
struct UsesCratePath {
    flag: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct UsesDefaultPath {
    count: i64,
}

mod facade {
    pub use tinyjson::__private;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "crate::facade")]
struct UsesQualifiedFacadePath {
    value: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct DerivedWithoutCrateAttribute {
    value: f64,
}

#[derive(Clone, Debug, PartialEq, tinyjson::Serialize, tinyjson::Deserialize)]
#[json(crate = "::tinyjson")]
struct LeadingColonPath {
    value: i16,
}

#[test]
fn hidden_crate_paths_work() {
    let a = UsesCratePath { flag: true };
    assert_eq!(roundtrip(&a), a);
    let b = UsesDefaultPath { count: -5 };
    assert_eq!(roundtrip(&b), b);
    let c = UsesQualifiedFacadePath { value: 42 };
    assert_eq!(roundtrip(&c), c);
    let d = DerivedWithoutCrateAttribute { value: 1.5 };
    assert_eq!(roundtrip(&d), d);
    let e = LeadingColonPath { value: 3 };
    assert_eq!(roundtrip(&e), e);
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson")]
struct TupleHolder {
    tuple: (u8, String, bool),
    unit: (),
}

#[test]
fn tuples_and_unit() {
    let value = TupleHolder {
        tuple: (1, "two".to_string(), true),
        unit: (),
    };
    let encoded = to_value(&value).unwrap();
    assert_eq!(encoded["tuple"], json!([1, "two", true]));
    assert_eq!(encoded["unit"], Value::Null);
    assert_eq!(roundtrip(&value), value);
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson")]
struct Numbers {
    small: i8,
    signed: i64,
    big: u64,
    large_signed: i128,
    large_unsigned: u128,
    single: f32,
    double: f64,
    flag: bool,
    letter: char,
}

#[test]
fn primitive_roundtrip_and_errors() {
    let numbers = Numbers {
        small: -3,
        signed: -123456789,
        big: 18446744073709551615,
        large_signed: -170141183460469231731687303715884105728i128,
        large_unsigned: 340282366920938463463374607431768211455u128,
        single: 1.5f32,
        double: 2.25,
        flag: true,
        letter: 'q',
    };
    let value = to_value(&numbers).unwrap();
    assert_eq!(value["small"], json!(-3));
    assert_eq!(value["big"], json!(18446744073709551615u64));
    let text = match to_string(&numbers) {
        Ok(text) => text,
        Err(error) => panic!("serialize failed: {}", error),
    };
    assert!(text.contains("\"big\":18446744073709551615"));
    let decoded: Numbers = from_str(&text).unwrap();
    assert_eq!(decoded, numbers);
    let bad = from_str::<Numbers>("{\"small\":999,\"signed\":1,\"big\":1,\"large_signed\":1,\"large_unsigned\":1,\"single\":1,\"double\":1,\"flag\":true,\"letter\":\"q\"}");
    assert!(bad.is_err());
    let bad_char = from_str::<Numbers>("{\"small\":1,\"signed\":1,\"big\":1,\"large_signed\":1,\"large_unsigned\":1,\"single\":1,\"double\":1,\"flag\":true,\"letter\":\"qq\"}");
    assert!(bad_char.is_err());
}

#[test]
fn missing_field_error() {
    let err = from_str::<NetworkConfig>("{\"host_name\":\"h\"}").unwrap_err();
    assert!(err.to_string().contains("missing field"));
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[json(crate = "tinyjson")]
struct UntaggedLike {
    a: i32,
    b: String,
}

#[test]
fn struct_from_sequence_and_error_paths() {
    let parsed: UntaggedLike = from_str("[1,\"two\"]").unwrap();
    assert_eq!(
        parsed,
        UntaggedLike {
            a: 1,
            b: "two".to_string()
        }
    );
    let err = from_str::<UntaggedLike>("[1]").unwrap_err();
    assert!(err.to_string().contains("invalid length"));
    let err2 = from_str::<UntaggedLike>("123").unwrap_err();
    assert!(err2.to_string().contains("invalid type"));
}

#[test]
fn standard_type_serialization_paths() {
    let slice: &[i32] = &[1, 2, 3];
    assert_eq!(to_string(&slice).unwrap(), "[1,2,3]");
    let array = [1u16, 2, 3];
    assert_eq!(to_string(&array).unwrap(), "[1,2,3]");
    assert_eq!(to_string(&()).unwrap(), "null");
    assert_eq!(to_string(&Option::<u8>::None).unwrap(), "null");
    assert_eq!(to_string(&Some(3u8)).unwrap(), "3");
    assert_eq!(to_string(&boxed_value()).unwrap(), "5");
    assert_eq!(to_string(&true).unwrap(), "true");
    assert_eq!(to_string(&'x').unwrap(), "\"x\"");
    assert_eq!(to_string(&"text").unwrap(), "\"text\"");
    assert_eq!(to_string(&0x7fu8).unwrap(), "127");
    assert_eq!(to_string(&128u16).unwrap(), "128");
}

fn boxed_value() -> Box<i32> {
    Box::new(5)
}

#[test]
fn tinyjson_value_roundtrip() {
    let original = tinyjson::parse_str(
        "{\"a\":1,\"b\":[true,\"x\",2.5]}",
        tinyjson::ParseFlags::EMPTY,
    )
    .unwrap()
    .unwrap();
    let json_value = to_value(&original).unwrap();
    assert_eq!(json_value["a"], json!(1));
    let back = from_value::<tinyjson::Value>(json_value).unwrap();
    let encoded = to_string(&back).unwrap();
    assert!(encoded.contains("\"a\":1"));
    let decoded: tinyjson::Value = from_str("null").unwrap();
    assert!(decoded.is_null());
    let obj = tinyjson::Object::default();
    assert_eq!(to_string(&obj).unwrap(), "{}");
}

#[test]
fn root_derive_macros() {
    #[derive(Clone, Debug, PartialEq, tinyjson::Serialize, tinyjson::Deserialize)]
    #[json(crate = "tinyjson")]
    struct ViaRoot {
        value: i32,
    }
    let item = ViaRoot { value: 4 };
    assert_eq!(to_string(&item).unwrap(), "{\"value\":4}");
    let decoded: ViaRoot = from_str("{\"value\":4}").unwrap();
    assert_eq!(decoded, item);
}

#[test]
fn serialization_module_reexports() {
    #[derive(
        Clone,
        Debug,
        PartialEq,
        tinyjson::serialization::Serialize,
        tinyjson::serialization::Deserialize,
    )]
    #[json(crate = "tinyjson")]
    struct ViaModule {
        value: i32,
    }
    let item = ViaModule { value: 8 };
    assert_eq!(to_string(&item).unwrap(), "{\"value\":8}");
    let decoded: ViaModule = from_str("{\"value\":8}").unwrap();
    assert_eq!(decoded, item);
}
