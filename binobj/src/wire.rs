// [port] wire.rs — the shared `Type_Table` (descriptor + runtime-type
// index), and the procs that build a `Wire_Type` out of a type record.
// In the original this file walks real the runtime type info; in Rust it walks the
// mirrored records from `alias.rs`, so "runtime type" means an
// `Rc<Type_Info>` handle — the identity those records are keyed on is the
// `Rc` pointer, matching the original's raw-pointer keying exactly.

use std::rc::Rc;

use crate::alias::{
    backing_type_kind, type_info_base, Platform_Endianness, Type_Info, Type_Info_Struct,
    Type_Info_Union, Type_Info_Variant,
};
use crate::varint::clone_string;
use crate::{Error, Wire_Field, Wire_Kind, Wire_Type};

// Type_Table is the growing set of type descriptions a stream refers to by
// index. Type ids are implicit: the id of a type is the position at which its
// descriptor was appended. That is what allows a descriptor to reference a
// recursive type such as `struct { next: ^Node }` -- the id is already reserved
// by the time the struct's own fields are being filled in.
//
// Types are keyed by the address of their stripped runtime type information
// rather than by `typeid`, because every nested reference the original hands out
// (array element, struct field, map key, union variant) is a a type-info pointer, and
// stripping the `Type_Info_Named` layer from it makes two references to the
// same shape compare equal.
//
// [port] `infos` holds `Option<Rc<Type_Info>>` because a decode side that
// fills the table from the wire has no runtime record at all (the original appends
// `nil` there). The original's `allocator` field — the owner of the field names and id
// lists — is dropped: the `Vec`s and `String`s own their memory. The original's
// `destroy` proc has no counterpart: releasing the table is releasing the
// struct, which `Drop` does (running `free_description` on every entry first).
pub struct Type_Table {
    // types holds every registered description. Entries are appended to during
    // registration, including from inside the registration of an enclosing
    // type, so this can be reallocated at any moment and must never be held
    // across a recursive call.
    pub types: Vec<Wire_Type>,
    // infos mirrors types, holding the address each id was keyed on.
    pub infos: Vec<Option<Rc<Type_Info>>>,
}

// table_init returns an empty Type_Table.
// [port] the allocator parameter is dropped; the original seeds both lists at capacity 16.
pub fn table_init() -> Type_Table {
    Type_Table {
        types: Vec::with_capacity(16),
        infos: Vec::with_capacity(16),
    }
}

// free_description releases a single descriptor's owned allocations. It takes a
// pointer so it can be used on a loop copy as well as on a table entry.
//
// The allocator is passed rather than taken from the descriptor because a
// decoded descriptor's blocks and a built one are owned by different
// allocators: a message's table is filled with the allocator the caller handed
// to the decoder, while a table built for encoding is temporary.
//
// [port] the names and id lists are heap values inside the descriptor's `Vec`s,
// so replacing them with empty `Vec`s releases everything the original proc freed
// (dropping the descriptor entirely is the other route). The allocator
// parameter is gone for the same reason the field is.
pub(crate) fn free_description(description: &mut Wire_Type) {
    // The fields and variants are stored as slices, not dynamic arrays, so they
    // no longer carry their allocator; every released block and name is freed
    // with the allocator passed in, which is the one they were built with.
    description.fields = Vec::new();
    description.variants = Vec::new();
}

// lookup returns the id already registered for a runtime type, if any.
// [port] the original compares entry pointers (`entry == info`): two references to one
// runtime type are one address. The mirror replaces the address with the
// record's `typeid` slot (`id`), which is the same one-record-per-type
// contract — and is what lets a caller hand-build a cyclic runtime graph such
// as the original's `struct { value: int, children: []Tree }`, where the slice element
// record must *be* the struct record. An `Rc` graph cannot express that cycle
// without leaking, so the mirror's records for one type share the id and
// lookup keys on it.
pub(crate) fn lookup(t: &Type_Table, info: &Rc<Type_Info>) -> Option<usize> {
    for (index, entry) in t.infos.iter().enumerate() {
        if let Some(entry) = entry {
            if entry.id == info.id {
                return Some(index);
            }
        }
    }
    None
}

// reserve returns the id for a runtime type, appending an `Invalid` placeholder
// the first time it is seen. Reserving before the description is known is what
// makes recursive types work: the id exists and can be referenced by children
// while the description is still being built.
pub(crate) fn reserve(t: &mut Type_Table, info: Rc<Type_Info>) -> usize {
    if let Some(id) = lookup(t, &info) {
        return id;
    }
    let id = t.types.len();
    t.infos.push(Some(info));
    t.types.push(Wire_Type::default());
    id
}

// get returns the description for id, reporting `Unknown_Type_Error` when the id
// was never transmitted.
pub(crate) fn get(t: &mut Type_Table, id: isize) -> Result<&mut Wire_Type, Error> {
    if id < 0 || id as usize >= t.types.len() {
        return Err(Error::Unknown_Type_Error { id });
    }
    Ok(&mut t.types[id as usize])
}

// count returns how many descriptions the table holds.
pub(crate) fn count(t: &Type_Table) -> isize {
    t.types.len() as isize
}

// type_kind_name renders a runtime type's kind for error messages. a type-info pointer
// has no `kind` field in this compiler, so this goes through the reflect
// helper, which also resolves enums and bit sets.
// [port] `reflect.backing_type_kind(info.id)` walks the mirrored record instead
// of a `typeid`; `fmt.tprintf("%v", kind)` is `Type_Kind::to_string`, spelled
// with the same PascalCase the original enum prints.
pub(crate) fn type_kind_name(info: &Rc<Type_Info>) -> String {
    backing_type_kind(info).to_string()
}

// unsupported_type is the error reported for a type with no binobj
// representation.
pub(crate) fn unsupported_type(info: &Rc<Type_Info>) -> Error {
    Error::Unsupported_Type_Error {
        name: type_kind_name(info),
    }
}

// register returns the id of the description for info, building it and
// everything it references on first use. info is stripped of its `Named` layer
// internally, so callers may pass either form.
pub(crate) fn register(t: &mut Type_Table, info: &Rc<Type_Info>) -> Result<usize, Error> {
    let base = type_info_base(info);
    if let Some(found) = lookup(t, base) {
        return Ok(found);
    }
    // Reserve before building, so a self-referential type finds its own id.
    let id = reserve(t, base.clone());

    let description = build(t, base)?;
    // Assign by index rather than through a pointer: building a composite type
    // appended to t.types and may have reallocated it.
    t.types[id] = description;
    Ok(id)
}

// width_bits returns the width of a runtime type in bits, taken from the type
// information header because the per-kind records do not carry a size: a rune,
// a float and an integer all differ only in how their bits are interpreted.
pub(crate) fn width_bits(info: &Type_Info) -> isize {
    info.size * 8
}

// build turns one stripped runtime type into its wire description, registering
// the types it references as a side effect.
// [port] the original's `partial switch meta in info.variant` becomes a match over
// `Type_Info_Variant`; the trailing `return Wire_Type{}, Invalid_Format_Error`
// (unreachable after every union variant was handled) is gone for the same
// reason the match is exhaustive.
pub(crate) fn build(t: &mut Type_Table, info: &Rc<Type_Info>) -> Result<Wire_Type, Error> {
    // The union variant holds a *value*, not a pointer, so each arm makes its
    // own copy of the small record and follows the a type-info pointer members.
    match &info.variant {
        Type_Info_Variant::Boolean(_) => Ok(Wire_Type {
            kind: Wire_Kind::Bool,
            ..Default::default()
        }),

        Type_Info_Variant::Integer(meta) => Ok(Wire_Type {
            kind: Wire_Kind::Int,
            size_bits: width_bits(info),
            signed: meta.signed,
            big_endian: meta.endianness == Platform_Endianness::Big,
            ..Default::default()
        }),

        Type_Info_Variant::Rune(_) => {
            // A rune is a code point: signed, with no byte order of its own.
            Ok(Wire_Type {
                kind: Wire_Kind::Int,
                size_bits: width_bits(info),
                signed: true,
                ..Default::default()
            })
        }

        Type_Info_Variant::Enum(meta) => {
            // An enum travels as its backing integer. The names are not sent: the
            // integer is the whole of the value, and re-deriving a name on decode
            // would be a guess rather than data.
            let backing = register(t, &meta.base)?;
            let backing_type = t.infos[backing]
                .as_ref()
                .expect("registered entries always carry their runtime record");
            Ok(Wire_Type {
                kind: Wire_Kind::Enum,
                elem: backing as isize,
                size_bits: width_bits(backing_type),
                signed: int_signed(backing_type),
                big_endian: int_big_endian(backing_type),
                ..Default::default()
            })
        }

        Type_Info_Variant::Float(meta) => Ok(Wire_Type {
            kind: Wire_Kind::Float,
            size_bits: width_bits(info),
            big_endian: meta.endianness == Platform_Endianness::Big,
            ..Default::default()
        }),

        Type_Info_Variant::Complex(_) => {
            // A complex is two components, so the width that travels is the width of
            // one of them: `complex64` is 8 bytes of two 32 bit halves. The runtime
            // describes neither the component type nor a component count, so the
            // count of two is the one thing this package knows for certain.
            Ok(Wire_Type {
                kind: Wire_Kind::Complex,
                size_bits: info.size * 8 / 2,
                ..Default::default()
            })
        }

        Type_Info_Variant::Quaternion(_) => {
            // A quaternion is four components of the same width as each other, so
            // the same reasoning applies to a quarter of the whole.
            Ok(Wire_Type {
                kind: Wire_Kind::Quaternion,
                size_bits: info.size * 8 / 4,
                ..Default::default()
            })
        }

        Type_Info_Variant::String(meta) => Ok(Wire_Type {
            kind: Wire_Kind::String,
            is_cstring: meta.is_cstring,
            ..Default::default()
        }),

        Type_Info_Variant::Pointer(meta) => {
            if meta.elem.is_none() {
                // `rawptr` points at something the compiler does not describe, so
                // it travels as the address it holds.
                return Ok(Wire_Type {
                    kind: Wire_Kind::Int,
                    size_bits: 64,
                    signed: false,
                    ..Default::default()
                });
            }
            let elem = register(t, meta.elem.as_ref().unwrap())?;
            Ok(Wire_Type {
                kind: Wire_Kind::Pointer,
                elem: elem as isize,
                ..Default::default()
            })
        }

        Type_Info_Variant::Array(meta) => {
            let elem = register(t, &meta.elem)?;
            Ok(Wire_Type {
                kind: Wire_Kind::Array,
                count: meta.count,
                elem: elem as isize,
                ..Default::default()
            })
        }

        Type_Info_Variant::Matrix(meta) => {
            // A matrix is stored row-major with no padding between rows, so it
            // normalizes into a flat array of `row_count * column_count` elements and
            // needs no kind of its own. Decoding needs a matrix-shaped destination to
            // put it back into.
            let elem = register(t, &meta.elem)?;
            Ok(Wire_Type {
                kind: Wire_Kind::Array,
                count: meta.row_count * meta.column_count,
                elem: elem as isize,
                ..Default::default()
            })
        }

        Type_Info_Variant::Simd_Vector(meta) => {
            // A SIMD vector is a plain run of `count` elements, which is already
            // what a fixed array is.
            let elem = register(t, &meta.elem)?;
            Ok(Wire_Type {
                kind: Wire_Kind::Array,
                count: meta.count,
                elem: elem as isize,
                ..Default::default()
            })
        }

        Type_Info_Variant::Slice(meta) => {
            let elem = register(t, &meta.elem)?;
            // `[]u8` is a blob, not a run of one-byte varints.
            if is_byte_type(&meta.elem) {
                return Ok(Wire_Type {
                    kind: Wire_Kind::Bytes,
                    ..Default::default()
                });
            }
            Ok(Wire_Type {
                kind: Wire_Kind::Slice,
                elem: elem as isize,
                ..Default::default()
            })
        }

        Type_Info_Variant::Dynamic_Array(meta) => {
            let elem = register(t, &meta.elem)?;
            Ok(Wire_Type {
                kind: Wire_Kind::Dynamic_Array,
                elem: elem as isize,
                ..Default::default()
            })
        }

        Type_Info_Variant::Fixed_Capacity_Dynamic_Array(meta) => {
            let elem = register(t, &meta.elem)?;
            Ok(Wire_Type {
                kind: Wire_Kind::Fixed_Capacity_Dynamic_Array,
                count: meta.capacity,
                elem: elem as isize,
                ..Default::default()
            })
        }

        Type_Info_Variant::Soa_Pointer(_) => {
            // Struct-of-arrays storage has no sensible element-at-a-time view, so
            // it is rejected rather than silently re-laid-out.
            Err(unsupported_type(info))
        }

        Type_Info_Variant::Map(meta) => {
            let key = register(t, &meta.key)?;
            let val = register(t, &meta.value)?;
            Ok(Wire_Type {
                kind: Wire_Kind::Map,
                key: key as isize,
                val: val as isize,
                ..Default::default()
            })
        }

        Type_Info_Variant::Struct(meta) => build_struct(t, info, meta),

        Type_Info_Variant::Union(meta) => build_union(t, info, meta),

        Type_Info_Variant::Bit_Set(meta) => {
            let elem = register(t, &meta.elem)?;
            // A bit set is one unsigned integer of the backing type's width.
            let underlying = type_info_base(&meta.underlying);
            Ok(Wire_Type {
                kind: Wire_Kind::Bit_Set,
                elem: elem as isize,
                lower: meta.lower as isize,
                upper: meta.upper as isize,
                size_bits: width_bits(underlying),
                ..Default::default()
            })
        }

        _ =>
        // `Bit_Field`, `Enumerated_Array`, `Multi_Pointer`, `Procedure` and
        // `Type_Id` all land here, and so does `Any`: an `any` names its type at
        // runtime, so encoding one would need a name transmitted with the
        // descriptor and a resolver to turn that name back into a `typeid`. This
        // package has no such table, so an `any` is rejected rather than
        // half-encoded. The rejected set is fixed and documented in SPEC.md.
        {
            Err(unsupported_type(info))
        }
    }
}

// raw_pointer_int is the description used for pointers the compiler does not
// describe: a 64 bit unsigned integer holding the address.
pub(crate) fn raw_pointer_int() -> Wire_Type {
    Wire_Type {
        kind: Wire_Kind::Int,
        size_bits: 64,
        signed: false,
        ..Default::default()
    }
}

// is_byte_type reports whether a runtime type is `u8` or `i8`, the element types
// that make a slice a blob rather than a sequence.
pub(crate) fn is_byte_type(info: &Rc<Type_Info>) -> bool {
    let base = type_info_base(info);
    match &base.variant {
        Type_Info_Variant::Integer(_) => {}
        _ => return false,
    }
    base.size == 1
}

// int_signed reads the signedness of a registered integer description's runtime
// type, which is how an Enum borrows its backing integer's shape.
pub(crate) fn int_signed(info: &Type_Info) -> bool {
    match &info.variant {
        Type_Info_Variant::Integer(meta) => meta.signed,
        _ => true,
    }
}

// int_big_endian reads the byte order of a registered integer description's
// runtime type.
pub(crate) fn int_big_endian(info: &Type_Info) -> bool {
    match &info.variant {
        Type_Info_Variant::Integer(meta) => meta.endianness == Platform_Endianness::Big,
        _ => false,
    }
}

// build_struct builds a struct description, copying each field name so the table
// does not depend on the original read-only data staying alive.
// [port] `clone_string` hands the copy to an owned `String` — the copy is kept
// for the same reason the original makes it: the descriptor must not alias source data.
// The original releases the partially built list on a field error (`release_fields`);
// here the `Vec` drops on the `?`, which is the identical release.
pub(crate) fn build_struct(
    t: &mut Type_Table,
    _info: &Rc<Type_Info>,
    meta: &Type_Info_Struct,
) -> Result<Wire_Type, Error> {
    let count = meta.field_count as isize;
    let mut fields: Vec<Wire_Field> = Vec::with_capacity(count as usize);
    for field_index in 0..count {
        let field_type = register(t, &meta.types[field_index as usize])?;
        fields.push(Wire_Field {
            name: clone_string(&meta.names[field_index as usize]),
            r#type: field_type as isize,
        });
    }
    Ok(Wire_Type {
        kind: Wire_Kind::Struct,
        fields,
        ..Default::default()
    })
}

// release_fields frees a partially built field list.
// [port] the original proc frees each name block and the list; here the
// `Vec<Wire_Field>` drop inside does exactly that. Kept so a later port that
// mirrors an error path call site can.
pub(crate) fn release_fields(fields: Vec<Wire_Field>) {
    drop(fields);
}

// build_union builds a union description. `Maybe` needs no special case: in this
// compiler it is a one variant union whose variant is a pointer, which the
// Variant kind already describes.
// [port] the original releases the variant list on error (`delete(variants)`); here the
// local `Vec` drops on `?`.
pub(crate) fn build_union(
    t: &mut Type_Table,
    _info: &Rc<Type_Info>,
    meta: &Type_Info_Union,
) -> Result<Wire_Type, Error> {
    let mut variants: Vec<isize> = Vec::with_capacity(meta.variants.len());
    for variant in &meta.variants {
        let id = register(t, variant)?;
        variants.push(id as isize);
    }
    Ok(Wire_Type {
        kind: Wire_Kind::Variant,
        count: variants.len() as isize,
        no_nil: meta.no_nil,
        variants,
        ..Default::default()
    })
}
