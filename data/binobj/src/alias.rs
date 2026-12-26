// They live in the runtime and carry long names, so they are aliased here once rather than qualified at every use site. An alias is exactly the same type, so a type assertion against one of these is a match against the runtime's own union variant.
// Fields the serializer never reads are trimmed and listed in each record's note.
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Platform_Endianness {
    Platform = 0,
    Little = 1,
    Big = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Type_Info_String_Encoding_Kind {
    UTF_8 = 0,
    UTF_16 = 1,
}

pub type Type_Info_Enum_Value = i64;

// `typeid` stays an opaque id (`u64`) and `Type_Info_Flags` stays a raw `u32`; the serializer reads only `size`, `id` and `variant`.
#[derive(Clone, Debug)]
pub struct Type_Info {
    pub size: isize,
    pub align: isize,
    pub flags: u32,
    pub id: u64,
    pub variant: Type_Info_Variant,
}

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
    pub elem: Rc<Type_Info>,
}

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Procedure {}

#[derive(Clone, Debug)]
pub struct Type_Info_Array {
    pub elem: Rc<Type_Info>,
    pub elem_size: isize,
    pub count: isize,
}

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

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Parameters {}

#[derive(Clone, Debug)]
pub struct Type_Info_Struct {
    pub types: Vec<Rc<Type_Info>>,
    pub names: Vec<String>,
    // `encode_struct`, `decode_struct` and `is_zero` walk the destination through it.
    pub offsets: Vec<usize>,
    pub field_count: i32,
}

#[derive(Clone, Debug)]
pub struct Type_Info_Union {
    pub variants: Vec<Rc<Type_Info>>,
    // `equal`/`custom_align`/`shared_nil` stay dropped; the serializer reads the variant list, the tag, and `no_nil`.
    pub tag_offset: usize,
    pub tag_type: Option<Rc<Type_Info>>,
    pub no_nil: bool,
}

// An enum travels as its backing integer, so only the base is needed here.
#[derive(Clone, Debug)]
pub struct Type_Info_Enum {
    pub base: Rc<Type_Info>,
}

#[derive(Clone, Debug)]
pub struct Type_Info_Map {
    pub key: Rc<Type_Info>,
    pub value: Rc<Type_Info>,
    // A map is never decoded (see `decode_map`'s report), so nothing on the decode side reads it.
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

#[derive(Clone, Copy, Debug)]
pub struct Type_Info_Bit_Field {}

#[derive(Clone, Debug)]
pub struct Type_Info_Fixed_Capacity_Dynamic_Array {
    pub elem: Rc<Type_Info>,
    pub elem_size: isize,
    pub capacity: isize,
}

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

// Raw_Map is the header of a map, which is all the runtime exposes to a reflective reader.
#[derive(Clone, Copy, Debug)]
pub struct Raw_Map {
    pub data: usize,
    pub len: usize,
}

// A slot hash is valid when it is non-zero and its top bit (the tombstone marker) is clear.
pub type Map_Hash = usize;

// Map_Cell_Info is one cell's layout: how big one element is, and how the runtime packs `elements_per_cell` of them into a 64-byte cache-line sized cell, whose padding `map_cell_index_dynamic` re-derives when indexing.
#[derive(Clone, Copy, Debug)]
pub struct Map_Cell_Info {
    pub size_of_type: usize,
    pub align_of_type: usize,
    pub size_of_cell: usize,
    pub elements_per_cell: usize,
}

// The Map_Info structure is basically a pseudo-table of information for a given K and V pair.
#[derive(Clone, Debug)]
pub struct Map_Info {
    pub ks: Rc<Map_Cell_Info>,
    pub vs: Rc<Map_Cell_Info>,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Raw_Slice {
    pub data: *mut u8,
    pub len: isize,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Raw_Dynamic_Array {
    pub data: *mut u8,
    pub len: isize,
    pub cap: isize,
    pub allocator: usize,
}

pub fn type_info_union_is_pure_maybe(info: &Type_Info_Union) -> bool {
    info.variants.len() == 1 && is_pointer_internally(&info.variants[0])
}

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

// The tag is read at `tag_offset` through the tag type's width and signedness.
pub fn get_union_variant_raw_tag(data: *const u8, union_info: &Rc<Type_Info>) -> i64 {
    if data.is_null() {
        return -1;
    }
    let meta = match &union_info.variant {
        Type_Info_Variant::Union(meta) => meta,
        _ => panic!("expected a union to reflect.get_union_variant_raw_tag"),
    };
    if type_info_union_is_pure_maybe(meta) {
        return if !data.is_null() { 1 } else { 0 };
    }
    let tag_type = meta
        .tag_type
        .as_ref()
        .expect("union record carries a tag type");
    let tag_ptr = data.wrapping_add(meta.tag_offset);
    raw_tag_at(tag_ptr, tag_type)
}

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
