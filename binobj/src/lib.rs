// Reflection-based binary serializer for typed values (gob-style: descriptors
// transmitted once per type, values referring to them by id; wire format in
// SPEC.md).
//
// Module layout:
// - binobj.rs     — stream constants, Wire_Kind/Wire_Type, Error, Options
//                   (its module doc is the package doc).
// - reader.rs     — Reader/Writer io helpers.
// - alias.rs      — the mirrored runtime reflection records.
// - varint.rs     — LEB128/zig-zag, byte runs, raw-block clones.
// - wire.rs       — Type_Table, descriptor build/release.
// - descriptor.rs — the exact descriptor field order.
// - value.rs      — the dynamic `Value` layer.
// - store.rs      — destination accessors, stores, range checks.
// - encode.rs     — the encode walk, byte packing, zero-skipping.
// - decode.rs     — the typed decode driver and skip paths.
// - api.rs        — marshal/unmarshal entry points, the Encoder/Decoder
//                   message loops, and the dynamic read_value family. The
//                   typed surface takes the (raw pointer, mirrored Type_Info)
//                   reflection pair; see api.rs's header.
#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub mod alias;
pub mod api;
pub mod binobj;
pub mod decode;
pub mod descriptor;
pub mod encode;
pub mod reader;
pub mod store;
pub mod value;
pub mod varint;
pub mod wire;

pub use alias::*;
pub use api::*;
pub use binobj::*;
pub use reader::*;
pub use value::*;
pub use varint::*;
pub use wire::*;

// The package-private modules hold crate-internal functions — `pub(crate)` — so
// their globs stay crate-scoped while the flat module namespace still shares
// them across files.
#[allow(unused_imports)]
pub(crate) use decode::*;
#[allow(unused_imports)]
pub(crate) use descriptor::*;
#[allow(unused_imports)]
pub(crate) use encode::*;
#[allow(unused_imports)]
pub(crate) use store::*;

#[cfg(test)]
mod binobj_test;
