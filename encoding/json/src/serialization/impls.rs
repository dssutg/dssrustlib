//! Serialize and Deserialize implementations for standard library types.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::hash::Hash;
use std::marker::PhantomData;

use super::de::{
    self, Deserialize, Deserializer, Error as _, MapAccess, SeqAccess, Unexpected, Visitor,
};
use super::ser::{self, Serialize, SerializeMap, SerializeSeq, SerializeTuple, Serializer};

macro_rules! implement_serialize_signed {
    ($($ty:ty),*) => {
        $(
            impl Serialize for $ty {
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                where
                    S: Serializer,
                {
                    return serializer.serialize_i64(*self as i64);
                }
            }
        )*
    };
}

macro_rules! implement_serialize_unsigned {
    ($($ty:ty),*) => {
        $(
            impl Serialize for $ty {
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                where
                    S: Serializer,
                {
                    return serializer.serialize_u64(*self as u64);
                }
            }
        )*
    };
}

implement_serialize_signed!(i8, i16, i32, i64, isize);
implement_serialize_unsigned!(u8, u16, u32, u64, usize);

impl Serialize for i128 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_i128(*self)
    }
}

impl Serialize for u128 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u128(*self)
    }
}

impl Serialize for bool {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bool(*self)
    }
}

impl Serialize for char {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_char(*self)
    }
}

impl Serialize for str {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self)
    }
}

impl Serialize for String {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl Serialize for f32 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_f32(*self)
    }
}

impl Serialize for f64 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_f64(*self)
    }
}

impl Serialize for () {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_unit()
    }
}

impl<T: Serialize> Serialize for Option<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Some(value) => serializer.serialize_some(value),
            None => serializer.serialize_none(),
        }
    }
}

impl<T: Serialize> Serialize for Vec<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_slice().serialize(serializer)
    }
}

impl<K: Serialize, V: Serialize> Serialize for HashMap<K, V> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_map(Some(self.len()))?;
        for (key, value) in self {
            state.serialize_entry(key, value)?;
        }
        state.end()
    }
}

impl<K: Serialize, V: Serialize> Serialize for BTreeMap<K, V> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_map(Some(self.len()))?;
        for (key, value) in self {
            state.serialize_entry(key, value)?;
        }
        state.end()
    }
}

macro_rules! implement_serialize_tuple {
    ($len:expr; $($ty:ident => $idx:tt),*) => {
        impl<$($ty: Serialize),*> Serialize for ($($ty,)*) {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                let mut state = serializer.serialize_tuple($len)?;
                $(state.serialize_element(&self.$idx)?;)*
                return state.end();
            }
        }
    };
}

implement_serialize_tuple!(1; T0 => 0);
implement_serialize_tuple!(2; T0 => 0, T1 => 1);
implement_serialize_tuple!(3; T0 => 0, T1 => 1, T2 => 2);
implement_serialize_tuple!(4; T0 => 0, T1 => 1, T2 => 2, T3 => 3);
implement_serialize_tuple!(5; T0 => 0, T1 => 1, T2 => 2, T3 => 3, T4 => 4);
implement_serialize_tuple!(6; T0 => 0, T1 => 1, T2 => 2, T3 => 3, T4 => 4, T5 => 5);

macro_rules! implement_deserialize_int {
    ($($ty:ty),*) => {
        $(
            impl<'de> Deserialize<'de> for $ty {
                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                where
                    D: Deserializer<'de>,
                {
                    struct IntVisitor;
                    impl<'de> Visitor<'de> for IntVisitor {
                        type Value = $ty;
                        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                            return formatter.write_str(concat!("an integer (", stringify!($ty), ")"));
                        }
                        fn visit_i64<E: de::Error>(self, value: i64) -> Result<$ty, E> {
                            match <$ty>::try_from(value) {
                                Ok(result) => return Ok(result),
                                Err(_) => return Err(E::invalid_value(Unexpected::Signed(value), &self)),
                            }
                        }
                        fn visit_u64<E: de::Error>(self, value: u64) -> Result<$ty, E> {
                            match <$ty>::try_from(value) {
                                Ok(result) => return Ok(result),
                                Err(_) => return Err(E::invalid_value(Unexpected::Unsigned(value), &self)),
                            }
                        }
                        fn visit_i128<E: de::Error>(self, value: i128) -> Result<$ty, E> {
                            match <$ty>::try_from(value) {
                                Ok(result) => return Ok(result),
                                Err(_) => return Err(E::invalid_value(Unexpected::Other("i128"), &self)),
                            }
                        }
                        fn visit_u128<E: de::Error>(self, value: u128) -> Result<$ty, E> {
                            match <$ty>::try_from(value) {
                                Ok(result) => return Ok(result),
                                Err(_) => return Err(E::invalid_value(Unexpected::Other("u128"), &self)),
                            }
                        }
                    }
                    return deserializer.deserialize_any(IntVisitor);
                }
            }
        )*
    };
}

implement_deserialize_int!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl<'de> Deserialize<'de> for i128 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct I128Visitor;
        impl<'de> Visitor<'de> for I128Visitor {
            type Value = i128;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an integer (i128)")
            }
            fn visit_i64<E: de::Error>(self, value: i64) -> Result<i128, E> {
                Ok(value as i128)
            }
            fn visit_u64<E: de::Error>(self, value: u64) -> Result<i128, E> {
                Ok(value as i128)
            }
            fn visit_i128<E: de::Error>(self, value: i128) -> Result<i128, E> {
                Ok(value)
            }
        }
        deserializer.deserialize_i128(I128Visitor)
    }
}

impl<'de> Deserialize<'de> for u128 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct U128Visitor;
        impl<'de> Visitor<'de> for U128Visitor {
            type Value = u128;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an integer (u128)")
            }
            fn visit_u64<E: de::Error>(self, value: u64) -> Result<u128, E> {
                Ok(value as u128)
            }
            fn visit_u128<E: de::Error>(self, value: u128) -> Result<u128, E> {
                Ok(value)
            }
            fn visit_i64<E: de::Error>(self, value: i64) -> Result<u128, E> {
                match u128::try_from(value) {
                    Ok(result) => Ok(result),
                    Err(_) => Err(E::invalid_value(Unexpected::Signed(value), &self)),
                }
            }
        }
        deserializer.deserialize_u128(U128Visitor)
    }
}

impl<'de> Deserialize<'de> for bool {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct BoolVisitor;
        impl<'de> Visitor<'de> for BoolVisitor {
            type Value = bool;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a boolean")
            }
            fn visit_bool<E: de::Error>(self, value: bool) -> Result<bool, E> {
                Ok(value)
            }
        }
        deserializer.deserialize_bool(BoolVisitor)
    }
}

impl<'de> Deserialize<'de> for f32 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FloatVisitor;
        impl<'de> Visitor<'de> for FloatVisitor {
            type Value = f32;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a floating point number")
            }
            fn visit_f64<E: de::Error>(self, value: f64) -> Result<f32, E> {
                Ok(value as f32)
            }
            fn visit_i64<E: de::Error>(self, value: i64) -> Result<f32, E> {
                Ok(value as f32)
            }
            fn visit_u64<E: de::Error>(self, value: u64) -> Result<f32, E> {
                Ok(value as f32)
            }
        }
        deserializer.deserialize_f32(FloatVisitor)
    }
}

impl<'de> Deserialize<'de> for f64 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FloatVisitor;
        impl<'de> Visitor<'de> for FloatVisitor {
            type Value = f64;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a floating point number")
            }
            fn visit_f64<E: de::Error>(self, value: f64) -> Result<f64, E> {
                Ok(value)
            }
            fn visit_i64<E: de::Error>(self, value: i64) -> Result<f64, E> {
                Ok(value as f64)
            }
            fn visit_u64<E: de::Error>(self, value: u64) -> Result<f64, E> {
                Ok(value as f64)
            }
        }
        deserializer.deserialize_f64(FloatVisitor)
    }
}

impl<'de> Deserialize<'de> for char {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CharVisitor;
        impl<'de> Visitor<'de> for CharVisitor {
            type Value = char;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a character")
            }
            fn visit_char<E: de::Error>(self, value: char) -> Result<char, E> {
                Ok(value)
            }
            fn visit_str<E: de::Error>(self, value: &str) -> Result<char, E> {
                let mut chars = value.chars();
                let first = chars.next();
                let second = chars.next();
                match (first, second) {
                    (Some(c), None) => Ok(c),
                    _ => Err(E::invalid_value(Unexpected::Str(value), &self)),
                }
            }
        }
        deserializer.deserialize_char(CharVisitor)
    }
}

impl<'de> Deserialize<'de> for String {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct StringVisitor;
        impl<'de> Visitor<'de> for StringVisitor {
            type Value = String;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a string")
            }
            fn visit_str<E: de::Error>(self, value: &str) -> Result<String, E> {
                Ok(value.to_string())
            }
            fn visit_string<E: de::Error>(self, value: String) -> Result<String, E> {
                Ok(value)
            }
        }
        deserializer.deserialize_string(StringVisitor)
    }
}

impl<'de> Deserialize<'de> for &'de str {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct StrVisitor;
        impl<'de> Visitor<'de> for StrVisitor {
            type Value = &'de str;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a borrowed string")
            }
            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<&'de str, E> {
                Ok(value)
            }
        }
        deserializer.deserialize_str(StrVisitor)
    }
}

impl<'de> Deserialize<'de> for () {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct UnitVisitor;
        impl<'de> Visitor<'de> for UnitVisitor {
            type Value = ();
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("unit")
            }
            fn visit_unit<E: de::Error>(self) -> Result<(), E> {
                Ok(())
            }
        }
        deserializer.deserialize_unit(UnitVisitor)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Option<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OptionVisitor<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for OptionVisitor<T> {
            type Value = Option<T>;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an option")
            }
            fn visit_none<E: de::Error>(self) -> Result<Option<T>, E> {
                Ok(None)
            }
            fn visit_unit<E: de::Error>(self) -> Result<Option<T>, E> {
                Ok(None)
            }
            fn visit_some<D: Deserializer<'de>>(
                self,
                deserializer: D,
            ) -> Result<Option<T>, D::Error> {
                let value = T::deserialize(deserializer)?;
                Ok(Some(value))
            }
        }
        deserializer.deserialize_option(OptionVisitor(PhantomData))
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Vec<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct VecVisitor<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for VecVisitor<T> {
            type Value = Vec<T>;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a sequence")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<T>, A::Error> {
                let mut values = Vec::new();
                loop {
                    let next = seq.next_element::<T>()?;
                    match next {
                        Some(value) => values.push(value),
                        None => break,
                    }
                }
                Ok(values)
            }
        }
        deserializer.deserialize_seq(VecVisitor(PhantomData))
    }
}

impl<'de, T: Deserialize<'de>, const N: usize> Deserialize<'de> for [T; N] {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ArrayVisitor<T, const N: usize>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>, const N: usize> Visitor<'de> for ArrayVisitor<T, N> {
            type Value = [T; N];
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a fixed-size array")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<[T; N], A::Error> {
                let mut values = Vec::new();
                loop {
                    let next = seq.next_element::<T>()?;
                    match next {
                        Some(value) => values.push(value),
                        None => break,
                    }
                }
                if values.len() != N {
                    return Err(A::Error::invalid_length(values.len(), &self));
                }
                match <[T; N]>::try_from(values) {
                    Ok(array) => Ok(array),
                    Err(_) => Err(A::Error::invalid_length(N, &self)),
                }
            }
        }
        deserializer.deserialize_tuple(N, ArrayVisitor(PhantomData))
    }
}

impl<'de, K, V> Deserialize<'de> for HashMap<K, V>
where
    K: Deserialize<'de> + Eq + Hash,
    V: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MapVisitor<K, V>(PhantomData<(K, V)>);
        impl<'de, K, V> Visitor<'de> for MapVisitor<K, V>
        where
            K: Deserialize<'de> + Eq + Hash,
            V: Deserialize<'de>,
        {
            type Value = HashMap<K, V>;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a map")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<HashMap<K, V>, A::Error> {
                let mut values = HashMap::new();
                loop {
                    let key = match map.next_key::<K>()? {
                        Some(key) => key,
                        None => break,
                    };
                    let value = map.next_value::<V>()?;
                    values.insert(key, value);
                }
                Ok(values)
            }
        }
        deserializer.deserialize_map(MapVisitor(PhantomData))
    }
}

impl<'de, K, V> Deserialize<'de> for BTreeMap<K, V>
where
    K: Deserialize<'de> + Ord,
    V: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MapVisitor<K, V>(PhantomData<(K, V)>);
        impl<'de, K, V> Visitor<'de> for MapVisitor<K, V>
        where
            K: Deserialize<'de> + Ord,
            V: Deserialize<'de>,
        {
            type Value = BTreeMap<K, V>;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a map")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<BTreeMap<K, V>, A::Error> {
                let mut values = BTreeMap::new();
                loop {
                    let key = match map.next_key::<K>()? {
                        Some(key) => key,
                        None => break,
                    };
                    let value = map.next_value::<V>()?;
                    values.insert(key, value);
                }
                Ok(values)
            }
        }
        deserializer.deserialize_map(MapVisitor(PhantomData))
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Box<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = T::deserialize(deserializer)?;
        Ok(Box::new(value))
    }
}

macro_rules! implement_deserialize_tuple {
    ($($ty:ident $var:ident),+) => {
        impl<'de, $($ty: Deserialize<'de>),+> Deserialize<'de> for ($($ty,)+) {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                struct TupleVisitor<$($ty),+>(PhantomData<($($ty,)+)>);
                impl<'de, $($ty: Deserialize<'de>),+> Visitor<'de> for TupleVisitor<$($ty),+> {
                    type Value = ($($ty,)+);
                    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                        return formatter.write_str("a tuple");
                    }
                    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                        $(
                            let $var = match seq.next_element::<$ty>()? {
                                Some(value) => value,
                                None => return Err(A::Error::invalid_length(0, &self)),
                            };
                        )+
                        return Ok(($($var,)+));
                    }
                }
                return deserializer.deserialize_tuple(0, TupleVisitor(PhantomData));
            }
        }
    };
}

implement_deserialize_tuple!(T0 v0);
implement_deserialize_tuple!(T0 v0, T1 v1);
implement_deserialize_tuple!(T0 v0, T1 v1, T2 v2);
implement_deserialize_tuple!(T0 v0, T1 v1, T2 v2, T3 v3);
implement_deserialize_tuple!(T0 v0, T1 v1, T2 v2, T3 v3, T4 v4);
implement_deserialize_tuple!(T0 v0, T1 v1, T2 v2, T3 v3, T4 v4, T5 v5);

impl Serialize for crate::Value {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            crate::Value::Array(values) => {
                let mut state = serializer.serialize_seq(Some(values.len()))?;
                for value in values {
                    state.serialize_element(value)?;
                }
                state.end()
            }
            crate::Value::Bool(value) => serializer.serialize_bool(*value),
            crate::Value::Null => serializer.serialize_unit(),
            crate::Value::Int(text) => {
                if let Ok(value) = text.parse::<i64>() {
                    return serializer.serialize_i64(value);
                }
                if let Ok(value) = text.parse::<u64>() {
                    return serializer.serialize_u64(value);
                }
                match text.parse::<f64>() {
                    Ok(value) => serializer.serialize_f64(value),
                    Err(_) => Err(<S::Error as ser::Error>::custom("invalid integer literal")),
                }
            }
            crate::Value::Flt(text) => match text.parse::<f64>() {
                Ok(value) => serializer.serialize_f64(value),
                Err(_) => Err(<S::Error as ser::Error>::custom("invalid float literal")),
            },
            crate::Value::Object(object) => {
                let mut state = serializer.serialize_map(Some(object.pairs.len()))?;
                for pair in &object.pairs {
                    let key: &str = pair.key.as_ref();
                    state.serialize_entry(key, &pair.value)?;
                }
                state.end()
            }
            crate::Value::Str(text) => serializer.serialize_str(text.as_ref()),
        }
    }
}

impl<'de> Deserialize<'de> for crate::Value {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ValueVisitor;
        impl<'de> Visitor<'de> for ValueVisitor {
            type Value = crate::Value;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }
            fn visit_bool<E: de::Error>(self, value: bool) -> Result<crate::Value, E> {
                Ok(crate::Value::Bool(value))
            }
            fn visit_i64<E: de::Error>(self, value: i64) -> Result<crate::Value, E> {
                let shared: crate::SharedStr = crate::SharedStr::from(value.to_string());
                Ok(crate::Value::Int(shared))
            }
            fn visit_u64<E: de::Error>(self, value: u64) -> Result<crate::Value, E> {
                let shared: crate::SharedStr = crate::SharedStr::from(value.to_string());
                Ok(crate::Value::Int(shared))
            }
            fn visit_f64<E: de::Error>(self, value: f64) -> Result<crate::Value, E> {
                let shared: crate::SharedStr = crate::SharedStr::from(value.to_string());
                Ok(crate::Value::Flt(shared))
            }
            fn visit_str<E: de::Error>(self, value: &str) -> Result<crate::Value, E> {
                let shared: crate::SharedStr = crate::SharedStr::from(value.to_string());
                Ok(crate::Value::Str(shared))
            }
            fn visit_string<E: de::Error>(self, value: String) -> Result<crate::Value, E> {
                let shared: crate::SharedStr = crate::SharedStr::from(value);
                Ok(crate::Value::Str(shared))
            }
            fn visit_none<E: de::Error>(self) -> Result<crate::Value, E> {
                Ok(crate::Value::Null)
            }
            fn visit_unit<E: de::Error>(self) -> Result<crate::Value, E> {
                Ok(crate::Value::Null)
            }
            fn visit_some<D: Deserializer<'de>>(
                self,
                deserializer: D,
            ) -> Result<crate::Value, D::Error> {
                crate::Value::deserialize(deserializer)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<crate::Value, A::Error> {
                let mut values = Vec::new();
                loop {
                    let next = seq.next_element::<crate::Value>()?;
                    match next {
                        Some(value) => values.push(value),
                        None => break,
                    }
                }
                Ok(crate::Value::Array(values))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<crate::Value, A::Error> {
                let mut object = crate::Object::default();
                loop {
                    let key = match map.next_key::<String>()? {
                        Some(key) => key,
                        None => break,
                    };
                    let value = map.next_value::<crate::Value>()?;
                    object.add(key, value, false);
                }
                Ok(crate::Value::Object(object))
            }
        }
        deserializer.deserialize_any(ValueVisitor)
    }
}

impl Serialize for crate::Object {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_map(Some(self.pairs.len()))?;
        for pair in &self.pairs {
            let key: &str = pair.key.as_ref();
            state.serialize_entry(key, &pair.value)?;
        }
        state.end()
    }
}
