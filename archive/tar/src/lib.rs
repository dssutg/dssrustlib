//! # tar
//! Reads and writes tar archives: v7, ustar and pax as specified by POSIX.1-2024, and GNU tar's format, including GNU and pax sparse files.
//! Compression codecs (gzip through Deflate, BZip2, LZ4 frames, LZMA, lzip and XZ) are inlined privately so the crate has no dependencies.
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

mod bzip2_codec;
mod codec;
mod common;
mod deflate_codec;
mod error;
mod io;
mod lz4_codec;
mod reader;
mod writer;
mod xz_codec;

pub use common::*;
pub use error::*;
pub use io::{
    read_some, write_full, Seek_From, Slice_Stream, Stream, Stream_Mode, Stream_Mode_Set,
    Vec_Stream,
};
pub use reader::{
    current_entry, extract_current_to_dynamic, extract_current_to_writer, iterate, iterator_error,
    next_record, open_current, read_link, Iterator, Member, Reader,
};
pub use writer::{close_writer, create_from_path, create_from_stream, Writer};

/// Opens a tar archive held in memory.
pub fn open_from_bytes(data: &[u8], options: Compress_Options) -> Result<Reader, Error> {
    return Reader::open_from_bytes(data, options);
}

/// Opens a tar archive from a stream.
pub fn open_from_stream(
    stream: Box<dyn Stream>,
    options: Compress_Options,
) -> Result<Reader, Error> {
    return Reader::open_from_stream(stream, options);
}

/// Opens a tar archive from a filesystem path.
pub fn open_from_path(path: &str, options: Compress_Options) -> Result<Reader, Error> {
    return Reader::open_from_path(path, options);
}

/// Returns an archive summary.
pub fn info(reader: &Reader) -> Archive_Info {
    return reader.info();
}

/// Finds a member by path.
pub fn find(reader: &mut Reader, path: &str) -> Result<File_Info, Error> {
    return reader.find(path);
}

/// Creates an iterator over a reader's members.
pub fn iterator_create(reader: &mut Reader) -> Iterator<'_> {
    return reader.iterator_create();
}

/// Destroys an iterator (a no-op in Rust).
pub fn iterator_destroy(_it: &mut Iterator<'_>) {
    return;
}

/// Extracts a member by handle to a writer.
pub fn extract_to_writer(
    reader: &mut Reader,
    handle: Handle,
    w: &mut dyn Stream,
) -> Result<(), Error> {
    return reader.extract_to_writer(handle, w);
}

/// Extracts a member by handle into a buffer.
pub fn extract_to_dynamic(
    reader: &mut Reader,
    handle: Handle,
    output: &mut Vec<u8>,
) -> Result<(), Error> {
    return reader.extract_to_dynamic(handle, output);
}

/// Opens a member by handle as a reader.
pub fn open_member<'a>(reader: &'a mut Reader, handle: Handle) -> Result<Member<'a>, Error> {
    return reader.open_member(handle);
}

/// Closes a member reader (a no-op; Rust drops it).
pub fn close_member(_member: Member<'_>) {
    return;
}

/// Closes a reader.
pub fn close(reader: &mut Reader) {
    reader.close();
    return;
}

/// Closes a writer.
pub fn close_mut(writer: &mut Writer<'_>) {
    writer.close();
    return;
}

/// Adds a member described by `fi` to a writer.
pub fn write_entry_with_info(
    writer: &mut Writer<'_>,
    fi: &File_Info,
    data: Entry_Data,
) -> Result<(), Error> {
    return writer.write_entry_with_info(fi, data);
}

/// Adds a regular file by name to a writer.
pub fn write_entry(writer: &mut Writer<'_>, name: &str, data: Entry_Data) -> Result<(), Error> {
    return writer.write_entry(name, data);
}

/// Finishes a writer.
pub fn commit(writer: &mut Writer<'_>) -> Result<(), Error> {
    return writer.commit();
}

/// Adds a directory tree to a writer.
pub fn write_directory(writer: &mut Writer<'_>, dir: &str, prefix: &str) -> Result<(), Error> {
    return writer.write_directory(dir, prefix);
}

#[cfg(test)]
mod tar_test;
