// [port] binobj/binobj.odin — the file's package doc below, and the stream
// constants, wire vocabulary, error union and options it declares. These lived
// at the crate root during the part-1 split; they are definitions for the
// whole crate now and will be the api layer's vocabulary too.
#![allow(non_camel_case_types, non_upper_case_globals)]

// Package binobj implements a reflection-based binary object serialization
// format for Odin, in the spirit of Go's `encoding/gob` package.
//
// Unlike a hand-written binary format, binobj never requires a schema to be
// written by hand: it walks the runtime type information of a value, emits a
// compact type descriptor table once, and then encodes the value itself. That
// makes it possible to serialize arbitrary Odin values, including recursive
// data structures, without writing a single encode/decode proc by hand.
//
// # Basics
//
//	data, err := binobj.marshal(value)          // one self-contained message
//	err := binobj.unmarshal(data, &destination)  // typed decode
//	value, err := binobj.unmarshal_value(data)   // type-agnostic decode
//
// The destination is passed as a pointer rather than returned polymorphically,
// which is what `core:encoding/json` does for the same reason: this compiler
// does not infer a type from a polymorphic return.
//
// Use `unmarshal_value` when the schema is not known up front. It yields a
// `Value`, a reflection-shaped tree that can be inspected and walked, and it
// is the only fully memory-managed decode path (see #Memory).
//
// # Streams
//
// A buffer produced by `marshal` holds a header followed by exactly one
// message. `Encoder` and `Decoder` keep a growing type table across multiple
// messages, so a long stream of small values pays the descriptor cost only
// once for the types it actually repeats.
//
//	e := binobj.encoder_init(allocator)
//	defer binobj.destroy_encoder(&e)
//	binobj.encode(&e, first)
//	binobj.encode(&e, second)
//	stream := binobj.take_stream(&e)
//
// # Memory
//
// Encoding allocates the returned byte slice with the allocator passed to
// `marshal` and nothing else: the type table and the message scratch space are
// `context.temp_allocator` scratch, freed when `marshal` returns. The caller owns
// the returned slice.
//
// Decoding allocates every string, byte slice, slice, dynamic array and map it
// produces with the allocator passed in. Odin has no reflection-based
// destructor, so a value decoded into a concrete `T` cannot be freed
// automatically -- the caller owns the whole tree and is responsible for
// releasing it. When that is inconvenient, decode into a `Value` instead: it
// has a `destroy_value` proc that releases the entire tree recursively.
//
// # Schema evolution
//
// Structs are matched by field *name*, not by position, and fields whose value
// equals the zero value of their type are omitted entirely. Adding a field in
// the middle of a struct, or appending one at the end, therefore does not break
// data written by an older version of the type. Removing or renaming a field
// does: the decoder reports `Unknown_Field_Error` when a transmitted field has
// no home, unless `Options.skip_unknown_fields` is set.
//
// # Limits
//
// An Odin map can be decoded only into a `Value`, because this compiler's
// runtime exposes no way to build a map from a raw pointer. An `any` cannot be
// encoded at all, because its type is only known at runtime and this format
// transmits no type name. `SPEC.md` lists every rejected type.
//
// [port] the doc above is the Odin package header, kept verbatim: `Marshal`
// and `Unmarshal` are the typed reflection-driven entry points the api layer
// provides; this file (with encode.rs/decode.rs) supplies the machinery under
// them.

// MAGIC is the 4 byte signature that starts every binobj stream. It is written
// verbatim and compared verbatim, so it is a string constant rather than an
// array: a constant array is not addressable and so cannot be sliced or handed
// to a `[]u8` parameter.
pub const MAGIC: &str = "BOBJ";

// FORMAT_VERSION is the version of the wire format emitted by this package.
// A decoder rejects any other value with `Bad_Version_Error`.
pub const FORMAT_VERSION: u64 = 1;

// WIRE_KIND_MAX is the largest legal `Wire_Kind`. A descriptor naming anything
// higher is a corrupt stream rather than a kind this build does not know, so a
// newer writer is rejected instead of being misread. It must be kept in step
// with the last enumerator of `Wire_Kind`.
pub const WIRE_KIND_MAX: u8 = 17;

// Wire_Kind enumerates the type descriptors understood by this package. Every
// Odin type is normalized into exactly one of these before it is transmitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Wire_Kind {
    Invalid = 0,

    // Bool is a `bool`.
    Bool = 1,
    // Int is any Odin integer or `rune`, plus `rawptr`. Variable-width, sign
    // aware, and byte-order aware; see `Wire_Type.size_bits` and
    // `Wire_Type.signed`.
    Int = 2,
    // Float is an IEEE-754 binary or half precision float.
    Float = 3,
    // Complex is a pair of `Float` components.
    Complex = 4,
    // Quaternion is a pair of `Float` components holding a complex rotation.
    Quaternion = 5,
    // String is `string` or `cstring`.
    String = 6,
    // Bytes is `[]u8` written as a raw length-prefixed blob rather than as one
    // varint per element.
    Bytes = 7,
    // Array is a fixed length array. `matrix` and SIMD vector types are
    // normalized into this kind, row-major.
    Array = 8,
    // Slice is a slice of any element type other than `u8`.
    Slice = 9,
    // Dynamic_Array is an Odin dynamic array.
    Dynamic_Array = 10,
    // Fixed_Capacity_Dynamic_Array is a dynamic array with a capacity limit.
    Fixed_Capacity_Dynamic_Array = 11,
    // Map is an Odin map, transmitted in unspecified order.
    Map = 12,
    // Struct is a struct, matched by field name.
    Struct = 13,
    // Pointer is any Odin pointer. Nil is encoded as a zero presence byte;
    // dereferencing pointers are transmitted by value with no identity, so
    // cycles are not representable.
    Pointer = 14,
    // Variant is a union, including `Maybe`. A zero byte means the nil
    // variant, otherwise a variant index and that variant's value follow.
    Variant = 15,
    // Enum is a named enumeration, transmitted as its backing integer.
    Enum = 16,
    // Bit_Set is a `bit_set`, transmitted as one unsigned integer.
    Bit_Set = 17,
}

impl Wire_Kind {
    // [port] Odin casts a bounded raw varint with `Wire_Kind(raw_kind)`; this
    // is that unchecked cast spelled out for safe Rust. The only caller
    // (descriptor::read_description) has already rejected values above
    // `WIRE_KIND_MAX`, so the fallback arm is unreachable in practice.
    pub(crate) fn from_code(raw: u8) -> Wire_Kind {
        match raw {
            0 => Wire_Kind::Invalid,
            1 => Wire_Kind::Bool,
            2 => Wire_Kind::Int,
            3 => Wire_Kind::Float,
            4 => Wire_Kind::Complex,
            5 => Wire_Kind::Quaternion,
            6 => Wire_Kind::String,
            7 => Wire_Kind::Bytes,
            8 => Wire_Kind::Array,
            9 => Wire_Kind::Slice,
            10 => Wire_Kind::Dynamic_Array,
            11 => Wire_Kind::Fixed_Capacity_Dynamic_Array,
            12 => Wire_Kind::Map,
            13 => Wire_Kind::Struct,
            14 => Wire_Kind::Pointer,
            15 => Wire_Kind::Variant,
            16 => Wire_Kind::Enum,
            17 => Wire_Kind::Bit_Set,
            _ => Wire_Kind::Invalid,
        }
    }
}

// Wire_Field is a single named field of a `Struct` descriptor.
#[derive(Clone, Debug, PartialEq)]
pub struct Wire_Field {
    // name is the Odin field name. Structs are matched on it, so it is part
    // of the format rather than a hint.
    pub name: String,
    // type is the index of this field's type in the type table.
    // [port] spelled `r#type`: `type` is a Rust keyword.
    pub r#type: isize,
}

// Wire_Type is the wire description of one Odin type. A stream transmits these
// once per type id, and every value in the stream refers to its type by index
// into the table, exactly as Go's gob does.
//
// [port] Odin's `int` fields are `isize` (same signed 64-bit width, so the
// same bounds checks port line-for-line); the two nil-able slices are `Vec`s,
// where Odin's nil is the empty `Vec`.
#[derive(Clone, Debug, PartialEq)]
pub struct Wire_Type {
    // kind selects which of the remaining fields are meaningful.
    pub kind: Wire_Kind,

    // elem is the element type id for Array, Slice, Dynamic_Array,
    // Fixed_Capacity_Dynamic_Array, Pointer and Bit_Set.
    pub elem: isize,
    // key and val are the key and value type ids for Map.
    pub key: isize,
    pub val: isize,
    // count is the element count for Array, the variant count for Variant,
    // and the capacity for Fixed_Capacity_Dynamic_Array.
    pub count: isize,
    // size_bits is the width in bits of one component for Int, Float, Complex
    // and Quaternion. Complex and Quaternion components are this wide, so a
    // `complex64` has size_bits 32 and occupies 8 bytes.
    pub size_bits: isize,
    // lower and upper are the inclusive bounds of a Bit_Set.
    pub lower: isize,
    pub upper: isize,
    // fields is the field list of a Struct.
    pub fields: Vec<Wire_Field>,
    // variants is the variant type id list of a Variant, in declaration order.
    pub variants: Vec<isize>,

    // signed is true when an Int can represent negative values.
    pub signed: bool,
    // big_endian records that the source Odin integer type was an explicit
    // `_be` type. The wire is always little-endian; this only records intent so
    // a round trip is lossless.
    pub big_endian: bool,
    // is_cstring is true when a String is a `cstring`.
    pub is_cstring: bool,
    // no_nil is true when a Variant has no nil variant, which is the case for
    // every `Maybe` in this compiler.
    pub no_nil: bool,
}

// [port] stands in for Odin's zero-initialized `Wire_Type{}` (kind 0, all
// counters 0, both lists nil).
impl Default for Wire_Type {
    fn default() -> Self {
        Wire_Type {
            kind: Wire_Kind::Invalid,
            elem: 0,
            key: 0,
            val: 0,
            count: 0,
            size_bits: 0,
            lower: 0,
            upper: 0,
            fields: Vec::new(),
            variants: Vec::new(),
            signed: false,
            big_endian: false,
            is_cstring: false,
            no_nil: false,
        }
    }
}

// [port] Odin declares each error record as its own enum or struct (the
// field comments below are those records' comments, kept verbatim) and merges
// the records into the `Error` union; the records become the variants here.
//
// [port] Odin's nil-able error union maps to `Result<T, Error>` -- "nil"
// is a successful `Ok`. Odin's Error union also carries two foreign members,
// `runtime.Allocator_Error` and `io.Error`; allocator failures abort in Rust
// (see store.rs/decode.rs notes), and an `io.Error` belongs to the stream
// API the api layer will port.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    // Bad_Magic_Error is returned when a stream does not start with MAGIC.
    // Bad_Magic means the leading 4 bytes were not MAGIC.
    Bad_Magic_Error,

    // Bad_Version_Error is returned when FORMAT_VERSION is not recognized.
    // found is the version the stream declares.
    Bad_Version_Error { found: u64 },

    // Invalid_Format_Error is returned when a stream is structurally impossible:
    // an overlong varint, a truncated descriptor, or a kind code that does not
    // exist. Invalid_Format covers every malformed-stream case.
    Invalid_Format_Error,

    // Unexpected_EOF_Error is returned when a stream ends in the middle of a value.
    // needed is how many bytes the decode wanted.
    // have is how many bytes remained.
    Unexpected_EOF_Error { needed: isize, have: isize },

    // Unknown_Type_Error is returned when a value refers to a type id that was
    // never transmitted. id is the offending type id.
    Unknown_Type_Error { id: isize },

    // Unsupported_Type_Error is returned when an Odin type has no binobj
    // representation. The set of rejected types is documented in SPEC.md.
    // name is the `Type_Kind` that was rejected, e.g. "Bit_Field".
    Unsupported_Type_Error { name: String },

    // Type_Mismatch_Error is returned when a transmitted value cannot be
    // represented by the destination Odin type.
    // wire is the kind that was on the wire.
    // dest is the `Type_Kind` of the destination field.
    Type_Mismatch_Error { wire: Wire_Kind, dest: String },

    // Out_Of_Range_Error is returned when a number does not fit the destination
    // Odin type. message describes the limit that was exceeded.
    Out_Of_Range_Error { message: String },

    // Unknown_Field_Error is returned when a transmitted struct field has no
    // matching field in the destination struct. Setting
    // `Options.skip_unknown_fields` downgrades this to a silent skip.
    // Unknown_Field means a transmitted field name is absent from the
    // destination struct.
    Unknown_Field_Error,

    // Missing_Field_Error is returned when a required destination field was not
    // transmitted and the destination cannot be left at its zero value.
    // name is the destination field that stayed at its zero value.
    Missing_Field_Error { name: String },
}

// Options controls encoding and decoding. Always start from
// `default_options`; the zero `Options` is not a useful configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    // skip_zero_fields omits struct fields whose value equals the zero value
    // of their type. This is what makes the format tolerant of added fields,
    // and it is on by default.
    pub skip_zero_fields: bool,
    // skip_unknown_fields silently discards transmitted struct fields that
    // have no counterpart in the destination, instead of returning
    // `Unknown_Field_Error`.
    pub skip_unknown_fields: bool,
}

// default_options returns the options used by `marshal` and `unmarshal` when
// the caller does not supply any: zero struct fields are skipped and an unknown
// field is an error.
pub fn default_options() -> Options {
    Options {
        skip_zero_fields: true,
        skip_unknown_fields: false,
    }
}
