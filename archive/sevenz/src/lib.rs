//! Reads, writes and updates 7z archives.
//! The format follows `DOC/7zFormat.txt` and `DOC/Methods.txt` in Igor Pavlov's public-domain LZMA SDK.
//! The crate has no dependencies, external or workspace. The compression and cryptographic implementations it needs (LZMA/LZMA2, PPMd, Deflate/Deflate64, bzip2, the branch/delta/swap/BCJ2 filters, AES-256, SHA-256 and CRC-32) are inlined as private modules under `deps`.
#![deny(missing_docs)]
#![allow(
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_imports,
    unused_variables,
    clippy::needless_return,
    clippy::question_mark,
    clippy::field_reassign_with_default,
    clippy::needless_late_init,
    clippy::unnecessary_mut_passed,
    clippy::redundant_field_names,
    clippy::manual_swap,
    clippy::manual_rotate,
    clippy::upper_case_acronyms,
    clippy::unnecessary_cast,
    clippy::unnecessary_unwrap,
    clippy::manual_div_ceil,
    clippy::manual_clamp,
    clippy::manual_unwrap_or_default,
    clippy::manual_unwrap_or,
    clippy::manual_is_multiple_of,
    clippy::collapsible_match,
    clippy::redundant_pattern_matching,
    clippy::needless_borrow,
    clippy::implicit_saturating_sub,
    clippy::if_same_then_else,
    clippy::ptr_arg,
    clippy::module_inception,
    clippy::manual_map,
    clippy::int_plus_one,
    clippy::identity_op,
    clippy::clone_on_copy,
    clippy::assign_op_pattern,
    clippy::wrong_self_convention,
    clippy::slow_vector_initialization,
    clippy::reserve_after_initialization,
    clippy::redundant_slicing,
    clippy::op_ref,
    clippy::needless_lifetimes,
    clippy::mem_replace_option_with_none,
    clippy::match_single_binding,
    clippy::empty_line_after_doc_comments,
    clippy::drop_non_drop,
    clippy::byte_char_slices,
    clippy::bool_assert_comparison,
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::single_match,
    clippy::collapsible_if,
    clippy::len_zero,
    clippy::manual_range_contains
)]

#[allow(clippy::vec_init_then_push)]
mod deps;

pub mod common;
pub mod crypto;
pub mod disk;
mod folder;
pub mod format;
pub mod fs;
pub mod io;
pub mod reader;
pub mod update;
pub mod vfs;
pub mod writer;

pub use common::*;
pub use folder::{
    bcj2_chunk, crc_of, decode_folder, folder_memory, memory_limit, store_read, store_read_raw,
    Decode_Result,
};
pub use format::*;
pub use io::{Seek_From, Shared_Stream, Stream};
pub use reader::{
    close_member, close_reader, current_entry, extract_current_to_dynamic,
    extract_current_to_writer, extract_to_dynamic, extract_to_writer, find, find_bytes, info,
    iterate, iterator_create, iterator_destroy, iterator_error, open_current, open_from_bytes,
    open_from_path, open_from_stream, open_member, read_link, Iterator, Member_Stream, Reader,
};
pub use update::{
    remove_entry, rename_entry, update_from_path, update_from_stream, write_anti_item,
};
pub use vfs::{reader_to_file, writer_to_file, Vfs_File, Vfs_Metadata, Vfs_Node, Vfs_State};
pub use writer::create_from_path;
pub use writer::{
    close_writer, commit, create_from_stream, lzma_options_7zip, write_directory, write_entry_info,
    write_entry_named, Filter_Pick, Writer, Writer_Mode,
};

/// Public LZMA option types used by writer entry options.
pub mod lzma {
    pub use crate::deps::lzma::common::{
        level_options, Level, Match_Finder_Kind, Options, Properties, DICT_SIZE_MIN, LC_MAX,
        LP_MAX, LZMA2_LCLP_MAX, PB_MAX,
    };
}

/// Public PPMd option types used by writer entry options.
pub mod ppmd {
    pub use crate::deps::ppmd::common::{
        encode_properties_7z, level_properties, Level, Properties, Restore_Method, Variant,
    };
}

#[cfg(test)]
mod sevenz_test;
