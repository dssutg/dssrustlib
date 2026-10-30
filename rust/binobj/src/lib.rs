// rust/binobj — Rust port of the Odin `binobj` reflection-based binary
// serializer (gob-style: descriptors transmitted once per type, values
// referring to them by id; wire format in binobj/SPEC.md).
//
// Phase 1 is complete: the whole library tree is here.
// - binobj.rs   — binobj.odin: stream constants, Wire_Kind/Wire_Type, Error,
//                 Options (its package doc is the module doc).
// - reader.rs   — reader.odin: Reader/Writer io helpers.
// - alias.rs    — alias.odin: the mirrored `base:runtime` reflection records.
// - varint.rs   — varint.odin: LEB128/zig-zag, byte runs, raw-block clones.
// - wire.rs     — wire.odin: Type_Table, descriptor build/release.
// - descriptor.rs — descriptor.odin: the exact descriptor field order.
// - value.rs    — value.odin: the dynamic `Value` layer.
// - store.rs    — store.odin: destination accessors, stores, range checks.
// - encode.rs   — encode.odin: the encode walk, byte packing, zero-skipping.
// - decode.rs   — decode.odin: the typed decode driver and skip paths.
//
// api.rs — api.odin: marshal/unmarshal entry points, the Encoder/Decoder
// message loops, and the dynamic read_value family. The typed `$T` surface
// takes the (raw pointer, mirrored Type_Info) reflection pair; see api.rs's
// header.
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

// The package-private modules hold Odin's `@(private)` procs — package scope
// in Odin, `pub(crate)` here — so their globs stay crate-scoped, the way Odin's
// flat package namespace shares them across files.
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
