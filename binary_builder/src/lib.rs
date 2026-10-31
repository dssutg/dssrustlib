// Package binary_builder provides a growable byte buffer for serializing
// binary game resources — headers, strings, little-endian numbers, raw
// structs, booleans — and writing the result to a file. Every append/reserve
// proc returns the byte offset it wrote at, so a fixed-size header can be
// reserved first and patched in place afterwards with the copy_*_at procs.
// All offset-returning procs report the offset *before* the write (the
// builder's length at call time).
#![allow(non_camel_case_types)] // legacy-named marker types (u16le, i32le, ...)

mod binary_builder;

pub use binary_builder::{
    binary_builder_append_bool, binary_builder_append_bytes, binary_builder_append_cstring,
    binary_builder_append_cstring_with_nil, binary_builder_append_f32le,
    binary_builder_append_f64le, binary_builder_append_i16le, binary_builder_append_i32le,
    binary_builder_append_i64le, binary_builder_append_i8, binary_builder_append_slice,
    binary_builder_append_string, binary_builder_append_string_with_nil,
    binary_builder_append_struct, binary_builder_append_u16le, binary_builder_append_u32le,
    binary_builder_append_u64le, binary_builder_append_u8, binary_builder_clear,
    binary_builder_copy_cstring_at, binary_builder_copy_slice_at, binary_builder_copy_string_at,
    binary_builder_create, binary_builder_create_with_header, binary_builder_destroy,
    binary_builder_offset, binary_builder_reserve_bytes, binary_builder_reserve_slice,
    binary_builder_write_to_file, f32le, f64le, i16le, i32le, i64le, u16le, u32le, u64le,
    Binary_Builder,
};

#[cfg(test)]
mod binary_builder_test;
