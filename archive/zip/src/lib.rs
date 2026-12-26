//! # zip
//! Reads, writes and updates ZIP archives in pure Rust, following version 6.3.10 of PKWARE's APPNOTE.
//! Compression codecs (Deflate/Deflate64, BZip2, LZMA, XZ, PPMd and the legacy PKZIP decoders), AES and SHA-1 are inlined as private modules so the crate has no dependencies.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(clippy::needless_return)]
#![allow(
    clippy::question_mark,
    clippy::needless_late_init,
    clippy::field_reassign_with_default,
    clippy::redundant_field_names,
    clippy::upper_case_acronyms,
    clippy::manual_range_contains,
    clippy::single_match,
    clippy::manual_rotate,
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::unnecessary_cast,
    clippy::manual_is_multiple_of,
    clippy::len_zero,
    clippy::collapsible_match,
    clippy::manual_clamp,
    clippy::manual_div_ceil,
    clippy::if_same_then_else,
    clippy::needless_range_loop,
    clippy::manual_unwrap_or_default,
    clippy::needless_borrow,
    clippy::manual_unwrap_or,
    clippy::manual_swap,
    clippy::implicit_saturating_sub,
    clippy::unnecessary_mut_passed,
    clippy::byte_char_slices,
    clippy::arc_with_non_send_sync,
    clippy::type_complexity,
    clippy::wrong_self_convention,
    clippy::while_let_loop,
    clippy::slow_vector_initialization,
    clippy::redundant_slicing,
    clippy::match_like_matches_macro,
    clippy::identity_op,
    clippy::drop_non_drop,
    clippy::assign_op_pattern,
    clippy::needless_lifetimes,
    clippy::needless_borrows_for_generic_args,
    clippy::manual_range_patterns,
    clippy::large_enum_variant,
    clippy::assertions_on_constants,
    clippy::empty_line_after_doc_comments
)]
#![allow(
    dead_code,
    unused_imports,
    unused_mut,
    unused_variables,
    unused_assignments
)]

mod aes_codec;
mod bzip2_codec;
mod cipher;
mod codec;
mod common;
mod crypto;
mod deflate_codec;
mod error;
mod format;
mod io;
mod pkzip_legacy_codec;
mod ppmd_codec;
mod reader;
mod sha1_codec;
mod store;
mod writer;
mod xz_codec;

pub use cipher::derive_aes_keys;
pub use common::*;
pub use error::*;
pub use format::next_extra;
pub use io::{
    read_some, write_full, Seek_From, Slice_Stream, Stream, Stream_Mode, Stream_Mode_Set,
    Vec_Stream,
};
pub use reader::{
    current_entry, extract_current_to_dynamic, extract_current_to_writer, iterate, iterator_error,
    open_current, read_link, Iterator, Member, Reader,
};
pub use writer::{
    close_writer, create_from_path, create_from_stream, update_from_path, update_from_stream,
    Writer, Writer_Mode,
};

/// Convenience alias for the decompressed/read result type.
pub type Zip_Result<T> = Result<T, Error>;

/// Opens a zip archive held in memory.
pub fn open_from_bytes(data: &[u8], options: Compress_Options) -> Result<Reader, Error> {
    return Reader::open_from_bytes(data, options);
}

/// Opens a zip archive from an owned byte vector.
pub fn open_from_vec(data: Vec<u8>, options: Compress_Options) -> Result<Reader, Error> {
    return Reader::open_from_vec(data, options);
}

/// Opens a zip archive from a seekable stream.
pub fn open_from_stream(
    stream: Box<dyn Stream>,
    options: Compress_Options,
) -> Result<Reader, Error> {
    return Reader::open_from_stream(stream, options);
}

/// Opens a zip archive from a path.
pub fn open_from_path(path: &str, options: Compress_Options) -> Result<Reader, Error> {
    return Reader::open_from_path(path, options);
}

/// Returns an archive summary.
pub fn info(reader: &Reader) -> Archive_Info {
    return reader.info();
}

/// Finds a member by path.
pub fn find(reader: &Reader, path: &str) -> Result<File_Info, Error> {
    return reader.find(path);
}

/// Creates an iterator over a reader's members.
pub fn iterator_create(reader: &Reader) -> Iterator<'_> {
    return reader.iterator_create();
}

/// Extracts a member by handle to a writer.
pub fn extract_to_writer(
    reader: &Reader,
    handle: Handle,
    w: &mut dyn Stream,
    options: &Read_Options,
) -> Result<(), Error> {
    return reader.extract_to_writer(handle, w, options);
}

/// Extracts a member by handle into a dynamic buffer.
pub fn extract_to_dynamic(
    reader: &Reader,
    handle: Handle,
    output: &mut Vec<u8>,
    options: &Read_Options,
) -> Result<(), Error> {
    return reader.extract_to_dynamic(handle, output, options);
}

/// Opens a member by handle as a reader.
pub fn open_member<'a>(
    reader: &'a Reader,
    handle: Handle,
    options: &Read_Options,
) -> Result<Member<'a>, Error> {
    return reader.open_member(handle, options);
}

/// Closes a member reader (a no-op; Rust drops it).
pub fn close_member(_member: Member<'_>) {
    return;
}

/// Closes a reader (a no-op; Rust drops it).
pub fn close_reader(_reader: &mut Reader) {
    return;
}

/// Adds a member described by `fi` to a writer.
pub fn write_entry_with_info(
    writer: &mut Writer<'_>,
    fi: &File_Info,
    data: Entry_Data,
    options: Entry_Options,
) -> Result<(), Error> {
    return writer.write_entry_with_info(fi, data, options);
}

/// Adds a regular file by name to a writer.
pub fn write_entry_simple(
    writer: &mut Writer<'_>,
    name: &str,
    data: Entry_Data,
    options: Entry_Options,
) -> Result<(), Error> {
    return writer.write_entry(name, data, options);
}

/// Finishes a writer.
pub fn commit(writer: &mut Writer<'_>) -> Result<(), Error> {
    return writer.commit();
}

/// Removes a member from a writer opened for update at a path.
pub fn remove_entry(writer: &mut Writer<'_>, path: &str) -> Result<(), Error> {
    return writer.remove_entry(path);
}

/// Renames a member in a writer opened for update at a path.
pub fn rename_entry(writer: &mut Writer<'_>, old_path: &str, new_path: &str) -> Result<(), Error> {
    return writer.rename_entry(old_path, new_path);
}

/// Adds a directory tree to a writer.
pub fn write_directory(
    writer: &mut Writer<'_>,
    dir: &str,
    prefix: &str,
    options: Entry_Options,
) -> Result<(), Error> {
    return writer.write_directory(dir, prefix, options);
}

#[cfg(test)]
mod zip_test;
