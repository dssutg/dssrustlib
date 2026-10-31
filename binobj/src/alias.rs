// This package matches on the original's runtime reflection records. They live in
// the runtime and carry long names, so they are aliased here once rather
// than qualified at every use site. An alias is exactly the same type, so a
// type assertion against one of these is a match against the runtime's own
// union variant.
//
// [port] Rust has no the runtime to alias into, so the aliased records are
// mirrored here in name, field and order: the original `Type_Info` record becomes
// `Type_Info` + `Type_Info_Variant` (the original's `variant` union), and each
// `runtime.Type_Info_*` member becomes the payload struct of the same name.
// Pointer members (a type-info pointer) become `Rc<Type_Info>` handles: the original keys
// table entries on the *identity* of these pointers (see `wire::Type_Table`)
// and `Rc::ptr_eq` is the same identity test. Fields the serializer never
// reads are trimmed and listed in each record's note.
use std::rc::Rc;

// [port] `runtime.Platform_Endianness` — `Platform` marks a host-endian type,
// `Little`/`Big` the explicit `_le`/`_be` spellings; `wire` tests for `.Big`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Platform_Endianness {
    Platform = 0,
    Little = 1,
    Big = 2,
}

// [port] `runtime.Type_Info_String_Encoding_Kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Type_Info_String_Encoding_Kind {
    UTF_8 = 0,
    UTF_16 = 1,
}

// [port] `runtime.Type_Info_Enum_Value :: distinct i64` — a distinct type;
// the Rust port keeps it an alias because nothing compares the two types.
pub type Type_Info_Enum_Value = i64;

// [port] `Type_Info` itself: a small header shared by every kind plus the
// per-kind `variant` union. `typeid` stays an opaque id (`u64`) and
// `Type_Info_Flags` stays a raw `u32`; the serializer reads only `size`,
// `id` and `variant`.
#[derive(Clone, Debug)]
pub struct Type_Info {
    pub size: isize,
    pub align: isize,
    pub flags: u32,
    pub id: u64,
    pub variant: Type_Info_Variant,
}

// [port] the original's `variant` union, in its declaration order.
#[derive(Clone, Debug)]
pub enum Type_Info_Variant {
    Named(Type_Info_Named),
    Integer(Type_Info_Integer),
    Rune(Type_Info_Rune),
    Float(Type_Info_Float),
    Complex(Type_Info_Complex),
    Quaternion(Type_Info_Quaternion),
    String(Type_Info_String),
    Boolean(Type_Info_Boolean),
    Any(Type_Info_Any),
    Type_Id(Type_Info_Type_Id),
    Pointer(Type_Info_Pointer),
    Multi_Pointer(Type_Info_Multi_Pointer),
    Procedure(Type_Info_Procedure),
    Array(Type_Info_Array),
    Enumerated_Array(Type_Info_Enumerated_Array),
    Dynamic_Array(Type_Info_Dynamic_Array),
    Slice(Type_Info_Slice),
    Parameters(Type_Info_Parameters),
    Struct(Type_Info_Struct),
    Union(Type_Info_Union),
    Enum(Type_Info_Enum),
    Map(Type_Info_Map),
    Bit_Set(Type_Info_Bit_Set),
    Simd_Vector(Type_Info_Simd_Vector),
    Matrix(Type_Info_Matrix),
    Soa_Pointer(Type_Info_Soa_Pointer),
    Bit_Field(Type_Info_Bit_Field),
    Fixed_Capacity_Dynamic_Array(Type_Info_Fixed_Capacity_Dynamic_Array),
}

#[derive(Clone, Debug)]
pub struct Type_Info_Named {
    pub name: String,
    pub base: Rc<Type_Info>,
    pub pkg: String,
    // [port] the original also carries `loc: ^Source_Code_Location`; the serializer
    // never reads it, so it is not mirrored.
}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Integer {
    pub signed: bool,
    pub endianness: Platform_Endianness,
}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Rune {}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Float {
    pub endianness: Platform_Endianness,
}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Complex {}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Quaternion {}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_String {
    pub is_cstring: bool,
    pub encoding: Type_Info_String_Encoding_Kind,
}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Boolean {}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Any {}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Type_Id {}

#[derive(Clone, Debug)]
pub struct Type_Info_Pointer {
    // nil -> rawptr
    pub elem: Option<Rc<Type_Info>>,
}

#[derive(Clone, Debug)]
pub struct Type_Info_Multi_Pointer {
    // [port] the original also carries only `elem`; kept verbatim.
    pub elem: Rc<Type_Info>,
}

// [port] `params`/`results`/`variadic`/`convention` are dropped: procedures are
// a rejected kind, and only the kind itself is read (for the error name).
#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Procedure {}

#[derive(Clone, Debug)]
pub struct Type_Info_Array {
    pub elem: Rc<Type_Info>,
    pub elem_size: isize,
    pub count: isize,
}

// [port] rejected kind; the index ranges and sparseness flags are not mirrored.
#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Enumerated_Array {}

#[derive(Clone, Debug)]
pub struct Type_Info_Dynamic_Array {
    pub elem: Rc<Type_Info>,
    pub elem_size: isize,
}

#[derive(Clone, Debug)]
pub struct Type_Info_Slice {
    pub elem: Rc<Type_Info>,
    pub elem_size: isize,
}

// [port] only used for procedure parameters and results; a rejected kind.
#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Parameters {}

#[derive(Clone, Debug)]
pub struct Type_Info_Struct {
    // [port] the original slices these arrays with `field_count`.
    pub types: Vec<Rc<Type_Info>>,
    pub names: Vec<String>,
    // [port] the original: `offsets: [^]uintptr`, sliced by `field_count` — where each
    // destination field sits inside the struct's memory. `encode_struct`,
    // `decode_struct` and `is_zero` walk the destination through it.
    pub offsets: Vec<usize>,
    pub field_count: i32,
    // [port] `usings`/`tags`/`flags`/`soa_kind`/`soa_len`/
    // `soa_base_type`/`equal` are dropped: the serializer reads only the field
    // types, names and offsets.
}

#[derive(Clone, Debug)]
pub struct Type_Info_Union {
    pub variants: Vec<Rc<Type_Info>>,
    // [port] `tag_offset`/`tag_type` restored in the encode/decode phase: the
    // raw-tag helpers (`get_union_variant_raw_tag`/`set_union_variant_raw_tag`
    // below) read and write the tag integer at `tag_offset` through
    // `tag_type`'s width and signedness. `equal`/`custom_align`/`shared_nil`
    // stay dropped; the serializer reads the variant list, the tag, and
    // `no_nil`.
    pub tag_offset: usize,
    pub tag_type: Option<Rc<Type_Info>>,
    pub no_nil: bool,
}

// An enum travels as its backing integer, so only the base is needed here.
// [port] `names`/`values` (`[]Type_Info_Enum_Value`) are dropped: the names and
// values are never transmitted (see `wire::build`'s Enum arm).
#[derive(Clone, Debug)]
pub struct Type_Info_Enum {
    pub base: Rc<Type_Info>,
}

#[derive(Clone, Debug)]
pub struct Type_Info_Map {
    pub key: Rc<Type_Info>,
    pub value: Rc<Type_Info>,
    // [port] the original `map_info: ^Map_Info` — the raw map's cell layout, which
    // `encode_map` walks slot by slot. A map is never decoded (see
    // `decode_map`'s report), so nothing on the decode side reads it.
    pub map_info: Option<Rc<Map_Info>>,
}

#[derive(Clone, Debug)]
pub struct Type_Info_Bit_Set {
    pub elem: Rc<Type_Info>,
    pub underlying: Rc<Type_Info>,
    // false = bit_set[T], true = bit_set[T, U]
    pub explicit_underlying: bool,
    pub lower: i64,
    pub upper: i64,
}

#[derive(Clone, Debug)]
pub struct Type_Info_Simd_Vector {
    pub elem: Rc<Type_Info>,
    pub elem_size: isize,
    pub count: isize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Type_Info_Matrix_Layout {
    Column_Major = 0, // array of column vectors
    Row_Major = 1,    // array of row vectors
}

#[derive(Clone, Debug)]
pub struct Type_Info_Matrix {
    pub elem: Rc<Type_Info>,
    pub elem_size: isize,
    // elem_stride >= row_count
    pub elem_stride: isize,
    pub row_count: isize,
    pub column_count: isize,
    // Total element count = column_count * elem_stride
    pub layout: Type_Info_Matrix_Layout,
}

#[derive(Clone, Debug)]
pub struct Type_Info_Soa_Pointer {
    pub elem: Rc<Type_Info>,
}

// [port] rejected kind; the per-field bit offsets and names are not mirrored.
#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Bit_Field {}

#[derive(Clone, Debug)]
pub struct Type_Info_Fixed_Capacity_Dynamic_Array {
    pub elem: Rc<Type_Info>,
    pub elem_size: isize,
    pub capacity: isize,
    // [port] `len_offset: uintptr` is dropped: unread.
}

// Type_Kind [port] is the reflection module's `Type_Kind`, in declaration order; the
// `Display` impl reproduces what the original's `fmt.tprintf("%v", kind)` prints, and
// `type_kind_name` in `wire` relies on that for `Unsupported_Type_Error.name`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type_Kind {
    Invalid,
    Named,
    Integer,
    Rune,
    Float,
    Complex,
    Quaternion,
    String,
    Boolean,
    Any,
    Type_Id,
    Pointer,
    Multi_Pointer,
    Procedure,
    Array,
    Enumerated_Array,
    Dynamic_Array,
    Slice,
    Parameters,
    Struct,
    Union,
    Enum,
    Map,
    Bit_Set,
    Simd_Vector,
    Matrix,
    Soa_Pointer,
    Bit_Field,
    Fixed_Capacity_Dynamic_Array,
}

impl std::fmt::Display for Type_Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Type_Kind::Invalid => "Invalid",
            Type_Kind::Named => "Named",
            Type_Kind::Integer => "Integer",
            Type_Kind::Rune => "Rune",
            Type_Kind::Float => "Float",
            Type_Kind::Complex => "Complex",
            Type_Kind::Quaternion => "Quaternion",
            Type_Kind::String => "String",
            Type_Kind::Boolean => "Boolean",
            Type_Kind::Any => "Any",
            Type_Kind::Type_Id => "Type_Id",
            Type_Kind::Pointer => "Pointer",
            Type_Kind::Multi_Pointer => "Multi_Pointer",
            Type_Kind::Procedure => "Procedure",
            Type_Kind::Array => "Array",
            Type_Kind::Enumerated_Array => "Enumerated_Array",
            Type_Kind::Dynamic_Array => "Dynamic_Array",
            Type_Kind::Slice => "Slice",
            Type_Kind::Parameters => "Parameters",
            Type_Kind::Struct => "Struct",
            Type_Kind::Union => "Union",
            Type_Kind::Enum => "Enum",
            Type_Kind::Map => "Map",
            Type_Kind::Bit_Set => "Bit_Set",
            Type_Kind::Simd_Vector => "Simd_Vector",
            Type_Kind::Matrix => "Matrix",
            Type_Kind::Soa_Pointer => "Soa_Pointer",
            Type_Kind::Bit_Field => "Bit_Field",
            Type_Kind::Fixed_Capacity_Dynamic_Array => "Fixed_Capacity_Dynamic_Array",
        };
        f.write_str(name)
    }
}

// type_info_base [port of `core:reflect.type_info_base`] returns the base-type
// of a record, stripping the distinct/Named wrapping from the first level.
pub fn type_info_base(info: &Rc<Type_Info>) -> &Rc<Type_Info> {
    let mut base = info;
    loop {
        match &base.variant {
            Type_Info_Variant::Named(named) => base = &named.base,
            _ => break,
        }
    }
    base
}

// backing_type_kind [port of `core:reflect.backing_type_kind`] returns the
// `Type_Kind` of the *core* type of a record: like `reflect.type_info_core`,
// the Named wrapping is stripped and an enum resolves to its backing integer
// while a bit set resolves to its underlying integer.
pub fn backing_type_kind(info: &Rc<Type_Info>) -> Type_Kind {
    let mut base = info;
    loop {
        match &base.variant {
            Type_Info_Variant::Named(named) => base = &named.base,
            Type_Info_Variant::Enum(enum_meta) => base = &enum_meta.base,
            Type_Info_Variant::Bit_Set(bit_set) => base = &bit_set.underlying,
            _ => break,
        }
    }
    kind_of(base)
}

fn kind_of(info: &Type_Info) -> Type_Kind {
    match &info.variant {
        Type_Info_Variant::Named(_) => Type_Kind::Named,
        Type_Info_Variant::Integer(_) => Type_Kind::Integer,
        Type_Info_Variant::Rune(_) => Type_Kind::Rune,
        Type_Info_Variant::Float(_) => Type_Kind::Float,
        Type_Info_Variant::Complex(_) => Type_Kind::Complex,
        Type_Info_Variant::Quaternion(_) => Type_Kind::Quaternion,
        Type_Info_Variant::String(_) => Type_Kind::String,
        Type_Info_Variant::Boolean(_) => Type_Kind::Boolean,
        Type_Info_Variant::Any(_) => Type_Kind::Any,
        Type_Info_Variant::Type_Id(_) => Type_Kind::Type_Id,
        Type_Info_Variant::Pointer(_) => Type_Kind::Pointer,
        Type_Info_Variant::Multi_Pointer(_) => Type_Kind::Multi_Pointer,
        Type_Info_Variant::Procedure(_) => Type_Kind::Procedure,
        Type_Info_Variant::Array(_) => Type_Kind::Array,
        Type_Info_Variant::Enumerated_Array(_) => Type_Kind::Enumerated_Array,
        Type_Info_Variant::Dynamic_Array(_) => Type_Kind::Dynamic_Array,
        Type_Info_Variant::Slice(_) => Type_Kind::Slice,
        Type_Info_Variant::Parameters(_) => Type_Kind::Parameters,
        Type_Info_Variant::Struct(_) => Type_Kind::Struct,
        Type_Info_Variant::Union(_) => Type_Kind::Union,
        Type_Info_Variant::Enum(_) => Type_Kind::Enum,
        Type_Info_Variant::Map(_) => Type_Kind::Map,
        Type_Info_Variant::Bit_Set(_) => Type_Kind::Bit_Set,
        Type_Info_Variant::Simd_Vector(_) => Type_Kind::Simd_Vector,
        Type_Info_Variant::Matrix(_) => Type_Kind::Matrix,
        Type_Info_Variant::Soa_Pointer(_) => Type_Kind::Soa_Pointer,
        Type_Info_Variant::Bit_Field(_) => Type_Kind::Bit_Field,
        Type_Info_Variant::Fixed_Capacity_Dynamic_Array(_) => {
            Type_Kind::Fixed_Capacity_Dynamic_Array
        }
    }
}

// Raw_Map is the header of a map, which is all the runtime exposes to a
// reflective reader.
// [port] the original's third word is a `mem.Allocator` (16 bytes), which Rust
// ownership replaces; the two remaining words are the raw header, where `data`
// is a 64-byte-aligned block whose low 6 bits store log2(capacity).
#[derive(Clone, Copy, Debug)]
pub struct Raw_Map {
    pub data: usize, // The original: uintptr
    pub len: usize,  // The original: uintptr
}

// [port] `runtime.Map_Hash :: uintptr`. A slot hash is valid when it is
// non-zero and its top bit (the tombstone marker) is clear.
pub type Map_Hash = usize;

// Map_Cell_Info is one cell's layout: how big one element is, and how the
// runtime packs `elements_per_cell` of them into a 64-byte cache-line sized
// cell, whose padding `map_cell_index_dynamic` re-derives when indexing.
// [port] `runtime.Map_Cell_Info`, all four words.
#[derive(Clone, Copy, Debug)]
pub struct Map_Cell_Info {
    pub size_of_type: usize,
    pub align_of_type: usize,
    pub size_of_cell: usize,
    pub elements_per_cell: usize,
}

// The Map_Info structure is basically a pseudo-table of information for a
// given K and V pair.
// [port] `runtime.Map_Info`; its `key_hasher`/`key_equal` proc fields are
// dropped — nothing the serializer does with a raw map calls them, and the original's
// cell infos come from compiler intrinsics over the original typeids, so a Rust caller
// builds the two `Map_Cell_Info` values it needs by hand.
#[derive(Clone, Debug)]
pub struct Map_Info {
    pub ks: Rc<Map_Cell_Info>,
    pub vs: Rc<Map_Cell_Info>,
}

// [port] `runtime.Raw_Slice` — a `[]T` header: two words, the element
// storage and the count. A slice header carries no capacity, which is what
// makes `transmute(string -> []u8)` a same-size cast in the original package.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Raw_Slice {
    pub data: *mut u8,
    pub len: isize,
}

// [port] `runtime.Raw_Dynamic_Array` — a dynamic array's inline header, four
// words: data, len, cap, allocator. The allocator word is held as usize and
// written zero: the original stores an allocator vtable in it so `delete` frees
// through it, while the Rust decode frees through the rollback list (each
// record carries the block's size and alignment), so the word is not consulted.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Raw_Dynamic_Array {
    pub data: *mut u8,
    pub len: isize,
    pub cap: isize,
    pub allocator: usize,
}

// type_info_union_is_pure_maybe [port of core:reflect.type_info_union_is_pure_maybe]
// reports whether a union is a one-pointer `Maybe`.
pub fn type_info_union_is_pure_maybe(info: &Type_Info_Union) -> bool {
    info.variants.len() == 1 && is_pointer_internally(&info.variants[0])
}

// is_pointer_internally [port of core:reflect.is_pointer_internally] — returns
// true when the type is a pointer-like type, false otherwise.
fn is_pointer_internally(info: &Rc<Type_Info>) -> bool {
    let base = type_info_base(info);
    match &base.variant {
        Type_Info_Variant::Pointer(_)
        | Type_Info_Variant::Multi_Pointer(_)
        | Type_Info_Variant::Procedure(_) => true,
        Type_Info_Variant::String(v) => v.is_cstring,
        _ => false,
    }
}

// get_union_variant_raw_tag [port of core:reflect.get_union_variant_raw_tag] —
// The original is handed an `any{data, info.id}`; the Rust port takes the same address
// and the union's own record. The tag is read at `tag_offset` through the
// tag type's width and signedness.
pub fn get_union_variant_raw_tag(data: *const u8, union_info: &Rc<Type_Info>) -> i64 {
    if data.is_null() {
        return -1;
    }
    let meta = match &union_info.variant {
        Type_Info_Variant::Union(meta) => meta,
        _ => panic!("expected a union to reflect.get_union_variant_raw_tag"),
    };
    if type_info_union_is_pure_maybe(meta) {
        // The original: `1 if a.data != nil else 0` — a.data is the union value's own
        // address, which this form already holds, so the nil arm is dead here
        // as well.
        return if !data.is_null() { 1 } else { 0 };
    }
    let tag_type = meta
        .tag_type
        .as_ref()
        .expect("union record carries a tag type");
    let tag_ptr = data.wrapping_add(meta.tag_offset);
    raw_tag_at(tag_ptr, tag_type)
}

// set_union_variant_raw_tag [port of core:reflect.set_union_variant_raw_tag] —
// writes the tag through the tag type's width, truncating as the original's casts do.
pub fn set_union_variant_raw_tag(data: *mut u8, union_info: &Rc<Type_Info>, tag: i64) {
    let meta = match &union_info.variant {
        Type_Info_Variant::Union(meta) => meta,
        _ => panic!("expected a union to reflect.set_union_variant_raw_tag"),
    };
    if type_info_union_is_pure_maybe(meta) {
        // Cannot do anything.
        return;
    }
    let tag_type = meta
        .tag_type
        .as_ref()
        .expect("union record carries a tag type");
    let tag_ptr = data.wrapping_add(meta.tag_offset);
    raw_tag_set(tag_ptr, tag_type, tag)
}

fn raw_tag_at(tag_ptr: *const u8, tag_type: &Rc<Type_Info>) -> i64 {
    match &tag_type.variant {
        Type_Info_Variant::Integer(meta) => {
            // [port] the original's `switch i in tag_any` accepts exactly the u8..u64
            // / i8..i64 tag types and calls `unimplemented()` otherwise.
            let width = tag_type.size as usize;
            let mut raw: u64 = 0;
            for index in 0..width {
                raw |= (unsafe { *tag_ptr.wrapping_add(index) } as u64) << (8 * index);
            }
            if meta.signed {
                if width < 8 {
                    let shift = (8 - width as u32) * 8;
                    ((raw << shift) as i64) >> shift
                } else {
                    raw as i64
                }
            } else {
                raw as i64
            }
        }
        _ => panic!("unimplemented tag type for the raw-tag helpers"),
    }
}

fn raw_tag_set(tag_ptr: *mut u8, tag_type: &Rc<Type_Info>, tag: i64) {
    match &tag_type.variant {
        Type_Info_Variant::Integer(_) => {
            let width = tag_type.size as usize;
            let raw = tag as u64;
            for index in 0..width {
                unsafe {
                    tag_ptr
                        .wrapping_add(index)
                        .write((raw >> (8 * index)) as u8);
                }
            }
        }
        _ => panic!("unimplemented tag type for the raw-tag helpers"),
    }
}
