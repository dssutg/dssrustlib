//! Serialization-compatible serialization and deserialization framework.
//!
//! The traits mirror the usual data-model shapes so configuration types can
//! derive [`Serialize`] and [`Deserialize`] and convert to and from JSON.

pub mod de;
mod impls;
pub mod ser;

pub use de::{
    Deserialize, DeserializeOwned, DeserializeSeed, Deserializer, EnumAccess, IgnoredAny,
    MapAccess, SeqAccess, Unexpected, VariantAccess, Visitor,
};
pub use ser::{
    Serialize, SerializeMap, SerializeSeq, SerializeStruct, SerializeTuple, SerializeTupleStruct,
    SerializeTupleVariant, Serializer,
};
pub use tinyjson_derive::{Deserialize, Serialize};

/// Implementation details used by the derive macros through a serialization-module path.
#[doc(hidden)]
pub mod __private {
    pub use super::*;
}
