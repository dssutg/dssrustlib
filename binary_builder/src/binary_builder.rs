// Package binary_builder provides a growable byte buffer for serializing
// binary game resources — headers, strings, little-endian numbers, raw
// structs, booleans — and writing the result to a file. Every append/reserve
// proc returns the byte offset it wrote at, so a fixed-size header can be
// reserved first and patched in place afterwards with the copy_*_at procs.
// All offset-returning procs report the offset *before* the write (the
// builder's length at call time).
//
// (The original pulled in compiler intrinsics plus memory, filesystem and
// slice helpers from the standard library.)
use std::ffi::CStr;

// Little-endian marker types mirroring the original's u16le/u32le/u64le,
// i16le/i32le/i64le, f32le/f64le: the append procs take these (not the plain
// integer types) so the bytes are little-endian regardless of host endianness.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct u16le(pub u16);
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct u32le(pub u32);
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct u64le(pub u64);
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct i16le(pub i16);
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct i32le(pub i32);
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct i64le(pub i64);
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct f32le(pub f32);
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct f64le(pub f64);

impl From<u16> for u16le {
    fn from(v: u16) -> Self {
        Self(v)
    }
}
impl From<u32> for u32le {
    fn from(v: u32) -> Self {
        Self(v)
    }
}
impl From<u64> for u64le {
    fn from(v: u64) -> Self {
        Self(v)
    }
}
impl From<i16> for i16le {
    fn from(v: i16) -> Self {
        Self(v)
    }
}
impl From<i32> for i32le {
    fn from(v: i32) -> Self {
        Self(v)
    }
}
impl From<i64> for i64le {
    fn from(v: i64) -> Self {
        Self(v)
    }
}
impl From<f32> for f32le {
    fn from(v: f32) -> Self {
        Self(v)
    }
}
impl From<f64> for f64le {
    fn from(v: f64) -> Self {
        Self(v)
    }
}

// Binary_Builder is a growable byte buffer. In the original the backing dynamic array
// stores the allocator it was made with, so `destroy` pairs correctly even for
// builders created with a non-default allocator (e.g. an arena); in Rust the
// owned Vec<u8> is freed exactly once by ownership instead.
#[derive(Default)]
pub struct Binary_Builder {
    pub data: Vec<u8>,
}

// binary_builder_create returns an empty builder backed by the given
// allocator (defaults to `context.allocator`). (Rust has no allocator
// parameter; the backing buffer is a plain owned Vec<u8>.)
pub fn binary_builder_create() -> Binary_Builder {
    Binary_Builder { data: Vec::new() }
}

// binary_builder_create_with_header returns a builder pre-loaded with the raw
// bytes of a struct header. `T` must be a struct so its size and byte layout
// are well-defined; use a `[packed]` definition or a documented fixed size if
// you rely on byte offsets into the header. (the original's
// `where intrinsics.type_is_struct(T)` has no Rust equivalent; define T with
// #[repr(C)] or packed so its raw bytes are well-defined.)
pub fn binary_builder_create_with_header<T>(header: &T) -> Binary_Builder {
    let mut b = binary_builder_create();
    binary_builder_append_struct(&mut b, header);
    b
}

// binary_builder_destroy frees the backing buffer using the allocator the
// builder was created with, then zeroes `b`. (In Rust the drop of the old
// backing buffer inside the assignment plays the role of `delete(b.data)`.)
pub fn binary_builder_destroy(b: &mut Binary_Builder) {
    // `[dynamic]` stores the allocator it was made with, so `delete` pairs
    // correctly by itself even when the caller used a non-default allocator
    // (e.g. pack_sprites builds these from a per-atlas arena). In Rust the
    // Vec is dropped (freed) here, then the struct is zeroed.
    *b = Binary_Builder { data: Vec::new() };
}

// binary_builder_clear truncates the builder to empty, keeping the backing
// buffer and its allocator so it can be reused without reallocating.
pub fn binary_builder_clear(b: &mut Binary_Builder) {
    // Truncate to empty, keeping the backing buffer and its allocator so the
    // next build reuses the already-reserved capacity. (Vec::clear keeps the
    // allocation, like the original's resize to 0.)
    b.data.clear();
}

// binary_builder_offset returns the current length of the buffer — the offset
// the next append will write at.
pub fn binary_builder_offset(b: &Binary_Builder) -> isize {
    b.data.len() as isize
}

// binary_builder_append_struct appends the raw bytes of a struct value.
// (the original's `where intrinsics.type_is_struct(T)` constraint becomes a doc
// note: only use #[repr(C)]/packed types so the raw bytes are well-defined.)
pub fn binary_builder_append_struct<T>(b: &mut Binary_Builder, s: &T) {
    b.data.extend_from_slice(any_to_bytes(s));
}

// any_to_bytes mirrors core:mem's mem.any_to_bytes: it reinterprets the
// memory of a struct value as its raw bytes.
fn any_to_bytes<T>(s: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts(s as *const T as *const u8, std::mem::size_of::<T>()) }
}

// slice_to_bytes mirrors core:slice's slice.to_bytes: it reinterprets a slice
// of any element type as its raw bytes (host byte order per element).
fn slice_to_bytes<T>(s: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(s.as_ptr() as *const u8, s.len() * std::mem::size_of::<T>())
    }
}

// binary_builder_append_string_with_nil appends a string plus a trailing NUL
// byte and returns the offset the string started at. Prefer this for
// fixed-size, C-string-style fields.
pub fn binary_builder_append_string_with_nil(b: &mut Binary_Builder, s: &str) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(s.as_bytes());
    b.data.push(0);
    offset
}

// binary_builder_append_string appends a string with no terminator and returns
// the offset it started at.
pub fn binary_builder_append_string(b: &mut Binary_Builder, s: &str) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(s.as_bytes());
    offset
}

// binary_builder_append_cstring appends a cstring's bytes, stopping at its NUL
// terminator (no terminator is emitted), and returns the offset it started at.
pub fn binary_builder_append_cstring(b: &mut Binary_Builder, s: &CStr) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(s.to_bytes());
    offset
}

// binary_builder_append_cstring_with_nil appends a cstring's bytes, stopping
// at its NUL terminator, plus a trailing NUL byte, and returns the offset it
// started at.
pub fn binary_builder_append_cstring_with_nil(b: &mut Binary_Builder, s: &CStr) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(s.to_bytes());
    b.data.push(0);
    offset
}

// binary_builder_append_bytes appends a raw byte buffer and returns the offset
// it started at.
pub fn binary_builder_append_bytes(b: &mut Binary_Builder, bytes: &[u8]) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(bytes);
    offset
}

// binary_builder_append_slice appends the raw bytes of a slice of any element
// type (the append-side mirror of `reserve_slice`) and returns the offset it
// started at.
pub fn binary_builder_append_slice<T>(b: &mut Binary_Builder, s: &[T]) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(slice_to_bytes(s));
    offset
}

// binary_builder_append_u64le appends an 8-byte little-endian value and
// returns its offset. Take a `u64le` (not `u64`) so the bytes are little-endian
// regardless of host endianness.
pub fn binary_builder_append_u64le(b: &mut Binary_Builder, x: u64le) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(&x.0.to_le_bytes());
    offset
}

// binary_builder_append_u32le appends a 4-byte little-endian value and returns
// its offset. Take a `u32le` (not `u32`) so the bytes are little-endian
// regardless of host endianness.
pub fn binary_builder_append_u32le(b: &mut Binary_Builder, x: u32le) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(&x.0.to_le_bytes());
    offset
}

// binary_builder_append_u8 appends a single byte and returns its offset.
pub fn binary_builder_append_u8(b: &mut Binary_Builder, x: u8) -> isize {
    let offset = b.data.len() as isize;
    b.data.push(x);
    offset
}

// binary_builder_append_i8 appends a single signed byte and returns its offset.
pub fn binary_builder_append_i8(b: &mut Binary_Builder, x: i8) -> isize {
    let offset = b.data.len() as isize;
    b.data.push(x as u8);
    offset
}

// binary_builder_append_u16le appends a 2-byte little-endian value and returns
// its offset. Take a `u16le` so the bytes are little-endian regardless of host
// endianness.
pub fn binary_builder_append_u16le(b: &mut Binary_Builder, x: u16le) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(&x.0.to_le_bytes());
    offset
}

// binary_builder_append_i16le appends a signed 2-byte little-endian value and
// returns its offset. Take an `i16le` so the bytes are little-endian
// regardless of host endianness.
pub fn binary_builder_append_i16le(b: &mut Binary_Builder, x: i16le) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(&x.0.to_le_bytes());
    offset
}

// binary_builder_append_i32le appends a signed 4-byte little-endian value and
// returns its offset. Take an `i32le` so the bytes are little-endian
// regardless of host endianness.
pub fn binary_builder_append_i32le(b: &mut Binary_Builder, x: i32le) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(&x.0.to_le_bytes());
    offset
}

// binary_builder_append_i64le appends a signed 8-byte little-endian value and
// returns its offset. Take an `i64le` so the bytes are little-endian
// regardless of host endianness.
pub fn binary_builder_append_i64le(b: &mut Binary_Builder, x: i64le) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(&x.0.to_le_bytes());
    offset
}

// binary_builder_append_f32le appends a 4-byte little-endian IEEE-754 float
// and returns its offset. Take an `f32le` so the bytes are little-endian
// regardless of host endianness.
pub fn binary_builder_append_f32le(b: &mut Binary_Builder, x: f32le) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(&x.0.to_le_bytes());
    offset
}

// binary_builder_append_f64le appends an 8-byte little-endian IEEE-754 float
// and returns its offset. Take an `f64le` so the bytes are little-endian
// regardless of host endianness.
pub fn binary_builder_append_f64le(b: &mut Binary_Builder, x: f64le) -> isize {
    let offset = b.data.len() as isize;
    b.data.extend_from_slice(&x.0.to_le_bytes());
    offset
}

// binary_builder_append_bool appends a bool as a single byte (1 for true, 0
// for false) and returns its offset.
pub fn binary_builder_append_bool(b: &mut Binary_Builder, x: bool) -> isize {
    let offset = b.data.len() as isize;
    b.data.push(if x { 1 } else { 0 });
    offset
}

// copy_bytes mirrors the original's `copy(dst, src)` against a `dst[offset:]` tail:
// it writes min(dst_len, src_len) bytes starting at `offset`, truncating
// silently when the source does not fit.
fn copy_bytes(data: &mut Vec<u8>, src: &[u8], offset: usize) {
    let dst = &mut data[offset..];
    let n = dst.len().min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
}

// binary_builder_copy_slice_at overwrites the buffer in place at `offset` with
// the raw bytes of a slice. It uses `copy`, so it truncates silently if
// `offset + len(s)` exceeds the current length — reserve enough room first.
pub fn binary_builder_copy_slice_at<T>(b: &mut Binary_Builder, s: &[T], offset: isize) {
    copy_bytes(&mut b.data, slice_to_bytes(s), offset as usize);
}

// binary_builder_copy_string_at is `copy_slice_at` for strings: overwrites the
// buffer in place at `offset`, truncating silently if the string overflows —
// reserve enough room first.
pub fn binary_builder_copy_string_at(b: &mut Binary_Builder, s: &str, offset: isize) {
    copy_bytes(&mut b.data, s.as_bytes(), offset as usize);
}

// binary_builder_copy_cstring_at is `copy_string_at` for cstrings: overwrites
// the buffer in place at `offset` with the cstring's bytes up to (not
// including) its NUL terminator, truncating silently if it overflows — reserve
// enough room first.
pub fn binary_builder_copy_cstring_at(b: &mut Binary_Builder, s: &CStr, offset: isize) {
    copy_bytes(&mut b.data, s.to_bytes(), offset as usize);
}

// binary_builder_reserve_bytes grows the buffer by `byte_count` zeroed bytes
// and returns the offset of the reserved region.
pub fn binary_builder_reserve_bytes(b: &mut Binary_Builder, byte_count: isize) -> isize {
    let offset = b.data.len() as isize;
    // Vec::resize zero-fills grown bytes, matching the original's zero-init resize.
    b.data.resize((offset + byte_count) as usize, 0);
    offset
}

// binary_builder_reserve_slice grows the buffer by the byte length of a slice
// (zeroed) and returns the offset of the reserved region — the reserve-side
// mirror of `append_slice`.
pub fn binary_builder_reserve_slice<T>(b: &mut Binary_Builder, s: &[T]) -> isize {
    let offset = b.data.len() as isize;
    let grow = slice_to_bytes(s).len();
    b.data.resize(offset as usize + grow, 0);
    offset
}

// binary_builder_write_to_file writes the buffer's contents to `filename`
// with the given permissions (default: read-all plus user-write).
// (os.write_entire_file with `os.Permissions_Read_All + {.Write_User}` (0o644)
// maps to std::fs::write's default 0o644 creation mode, and os.Error to
// std::io::Result — the empty Ok is the nil error.)
pub fn binary_builder_write_to_file(b: &Binary_Builder, filename: &str) -> std::io::Result<()> {
    std::fs::write(filename, &b.data)
}
