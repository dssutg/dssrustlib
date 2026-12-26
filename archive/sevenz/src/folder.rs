//! In-memory folder decoding.
//! Partial output is kept alongside an error where the format tests expect bytes written before a size or CRC failure.

use crate::common::AES_POWER_MAX;
use crate::common::{
    BCJ2_Error, Compress_Error, Compress_General_Error, Compress_Options, Error, Filter,
    General_Error, Method, SevenZ_Error,
};
use crate::crypto::{
    aes_key, cbc_decrypt_packed, get_u32, Key_Cache, AES_BLOCK_SIZE, AES_POWER_RAW,
};
use crate::deps::bzip2::common as bz_common;
use crate::deps::bzip2::decompress as bz_decompress;
use crate::deps::deflate::compress as df_compress;
use crate::deps::deflate::inflate as df_inflate;
use crate::deps::filters::bcj2 as flt_bcj2;
use crate::deps::filters::branch as flt_branch;
use crate::deps::filters::common as flt_common;
use crate::deps::filters::delta as flt_delta;
use crate::deps::filters::swap as flt_swap;
use crate::deps::hash::crc32;
use crate::deps::lzma::common as lz_common;
use crate::deps::lzma::decompress as lz_decompress;
use crate::deps::lzma::errors as lz_errors;
use crate::deps::lzma::io as lz_io;
use crate::deps::ppmd::common as pp_common;
use crate::deps::ppmd::decoder as pp_decoder;
use crate::format::{
    branch_arch, Coder, Coder_Kind, Folder, Streams, BCJ2_PACK_STREAMS, BZIP2_MEMORY, CODER_MEMORY,
    DEFLATE64_MEMORY, DEFLATE_MEMORY, FILTER_BUFFER_SIZE, LZMA_BASE_PROBS, LZMA_LITERAL_PROBS,
};
use crate::io;

/// The in-memory result of decoding a folder: any produced prefix plus an error that stopped decoding (if any).
#[derive(Default)]
pub struct Decode_Result {
    /// Decoded bytes produced before a failure.
    pub data: Vec<u8>,
    /// The first error, if decoding failed.
    pub err: Option<Error>,
}

/// Converts a 7z error into `Option<Error>`.
fn fail(err: Error) -> Option<Error> {
    return Some(err);
}

/// Returns the configured working-memory cap.
pub fn memory_limit(options: &Compress_Options) -> u64 {
    if options.max_memory == 0 {
        return 1u64 << 32;
    }
    if options.max_memory < 0 {
        return 0;
    }
    return options.max_memory as u64;
}

/// Saturating add for memory accounting.
fn add_u64(a: u64, b: u64) -> u64 {
    if b > u64::MAX - a {
        return u64::MAX;
    }
    return a + b;
}

/// Clamps a value to `[min, max]`.
fn clamp_i64(value: i64, min: i64, max: i64) -> i64 {
    if value < min {
        return min;
    }
    if value > max {
        return max;
    }
    return value;
}

/// Computes the LZMA decoder memory requirement for accounting.
fn lzma_memory(dict_size: u32, lclp: u8, size: u64, options: &Compress_Options) -> u64 {
    let mut dict = dict_size as u64;
    if dict < lz_common::DICT_SIZE_MIN as u64 {
        dict = lz_common::DICT_SIZE_MIN as u64;
    }
    let mut window = size;
    if size > dict {
        let mut step = lz_common::CHUNK_SIZE as u64;
        if options.chunk_size > 0 {
            step = options.chunk_size as u64;
        }
        let quarter = dict / 4;
        let chosen = if step > quarter { step } else { quarter };
        window = dict + chosen;
    }
    let probs = LZMA_LITERAL_PROBS << (lclp as u32);
    return window + 2 * (LZMA_BASE_PROBS + probs);
}

/// Clamps a BCJ2 chunk size to the filter buffer range.
pub fn bcj2_chunk(size: i64) -> i64 {
    return clamp_i64(
        size,
        flt_common::FILTER_BUFFER_MIN as i64,
        FILTER_BUFFER_SIZE as i64,
    );
}

/// Checks a folder's codecs' working memory against `options.max_memory`.
pub fn folder_memory(
    streams: &Streams,
    folder: &Folder,
    options: &Compress_Options,
) -> Result<(), Error> {
    let limit = memory_limit(options);
    let mut total: u64 = 0;
    let first = folder.first_coder as usize;
    let count = folder.coder_count as usize;
    let mut k: usize = 0;
    while k < count {
        let coder = &streams.coders[first + k];
        let mut need: u64 = CODER_MEMORY;
        let mut size: u64 = 0;
        if coder.unpack_size > 0 {
            size = coder.unpack_size as u64;
        }
        match coder.kind {
            Coder_Kind::LZMA => {
                let props = match lz_common::decode_properties(&coder.properties) {
                    Ok(v) => v,
                    Err(_) => return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder)),
                };
                need = add_u64(
                    need,
                    lzma_memory(props.dict_size, props.lc + props.lp, size, options),
                );
            }
            Coder_Kind::LZMA2 => {
                if coder.properties.len() < 1 {
                    return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                }
                let dict = match lz_common::lzma2_dict_size(coder.properties[0]) {
                    Ok(v) => v,
                    Err(_) => return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder)),
                };
                need = add_u64(
                    need,
                    lzma_memory(dict, lz_common::LZMA2_LCLP_MAX, size, options),
                );
            }
            Coder_Kind::PPMd => {
                let props = match pp_common::decode_properties_7z(&coder.properties) {
                    Ok(v) => v,
                    Err(_) => return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder)),
                };
                need = add_u64(need, props.mem_size as u64);
            }
            Coder_Kind::Deflate => {
                need = add_u64(need, DEFLATE_MEMORY);
            }
            Coder_Kind::Deflate64 => {
                need = add_u64(need, DEFLATE64_MEMORY);
            }
            Coder_Kind::BZip2 => {
                need = add_u64(need, BZIP2_MEMORY);
            }
            Coder_Kind::Branch
            | Coder_Kind::Delta
            | Coder_Kind::Swap2
            | Coder_Kind::Swap4
            | Coder_Kind::AES => {
                need = add_u64(need, FILTER_BUFFER_SIZE as u64);
            }
            Coder_Kind::BCJ2 => {
                let chunk = bcj2_chunk(coder.unpack_size) as u64;
                let mut side = chunk / 8;
                if side < 8 {
                    side = 8;
                }
                if side > flt_common::BCJ2_SIDE_BUFFER_SIZE as u64 {
                    side = flt_common::BCJ2_SIDE_BUFFER_SIZE as u64;
                }
                need = add_u64(need, chunk + 3 * side);
            }
            Coder_Kind::Copy | Coder_Kind::Unsupported => {}
        }
        total = add_u64(total, need);
        if total > limit {
            return Err(Error::compress(
                Compress_General_Error::Memory_Limit_Exceeded,
            ));
        }
        k += 1;
    }
    return Ok(());
}

pub(crate) fn map_lzma_error(err: lz_errors::Error) -> Error {
    match err {
        lz_errors::Error::General(inner) => return map_lz_general(inner),
        lz_errors::Error::LZMA(inner) => match inner {
            lz_errors::LZMA_Error::Invalid_Properties => {
                return Error::SevenZ(SevenZ_Error::Invalid_Folder)
            }
            lz_errors::LZMA_Error::Invalid_Header => {
                return Error::SevenZ(SevenZ_Error::Invalid_Header)
            }
            lz_errors::LZMA_Error::None
            | lz_errors::LZMA_Error::Corrupt_Range_Coder
            | lz_errors::LZMA_Error::Invalid_Distance
            | lz_errors::LZMA_Error::Invalid_Chunk
            | lz_errors::LZMA_Error::Input_Too_Large => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
        lz_errors::Error::LZIP(inner) => match inner {
            lz_errors::LZIP_Error::Data_Size_Invalid => {
                return Error::SevenZ(SevenZ_Error::Size_Mismatch)
            }
            lz_errors::LZIP_Error::Data_CRC_Invalid => {
                return Error::compress(Compress_General_Error::Checksum_Failed)
            }
            lz_errors::LZIP_Error::None
            | lz_errors::LZIP_Error::Invalid_Magic
            | lz_errors::LZIP_Error::Unsupported_Version
            | lz_errors::LZIP_Error::Invalid_Dictionary_Size
            | lz_errors::LZIP_Error::Invalid_Marker
            | lz_errors::LZIP_Error::Empty_Member
            | lz_errors::LZIP_Error::Member_Size_Invalid => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
        lz_errors::Error::Io(inner) => return map_lz_io(inner),
    }
}

fn map_lz_general(err: lz_errors::General_Error) -> Error {
    match err {
        lz_errors::General_Error::Output_Too_Short => {
            return Error::compress(Compress_General_Error::Output_Too_Short)
        }
        lz_errors::General_Error::Stream_Too_Short => {
            return Error::compress(Compress_General_Error::Stream_Too_Short)
        }
        lz_errors::General_Error::Size_Mismatch => {
            return Error::SevenZ(SevenZ_Error::Size_Mismatch)
        }
        lz_errors::General_Error::Memory_Limit_Exceeded => {
            return Error::compress(Compress_General_Error::Memory_Limit_Exceeded)
        }
        lz_errors::General_Error::Incompatible_Options => {
            return Error::compress(Compress_General_Error::Incompatible_Options)
        }
        lz_errors::General_Error::Canceled => {
            return Error::compress(Compress_General_Error::Canceled)
        }
        lz_errors::General_Error::Allocation_Failed => {
            return Error::compress(Compress_General_Error::Allocation_Failed)
        }
        lz_errors::General_Error::Checksum_Failed => {
            return Error::compress(Compress_General_Error::Checksum_Failed)
        }
        lz_errors::General_Error::File_Too_Short => {
            return Error::compress(Compress_General_Error::File_Too_Short)
        }
        lz_errors::General_Error::File_Not_Found => {
            return Error::compress(Compress_General_Error::File_Not_Found)
        }
        lz_errors::General_Error::Cannot_Open_File => {
            return Error::compress(Compress_General_Error::Cannot_Open_File)
        }
        lz_errors::General_Error::Unknown_Compression_Method => {
            return Error::compress(Compress_General_Error::Unknown_Compression_Method)
        }
        lz_errors::General_Error::Unimplemented => {
            return Error::compress(Compress_General_Error::Unimplemented)
        }
        lz_errors::General_Error::None => return Error::Io(crate::common::Io_Error::Unknown),
    }
}

fn map_lz_io(err: lz_errors::Io_Error) -> Error {
    match err {
        lz_errors::Io_Error::EOF => {
            return Error::compress(Compress_General_Error::Stream_Too_Short)
        }
        lz_errors::Io_Error::Unexpected_EOF => {
            return Error::compress(Compress_General_Error::Stream_Too_Short)
        }
        lz_errors::Io_Error::Short_Buffer => {
            return Error::compress(Compress_General_Error::Stream_Too_Short)
        }
        lz_errors::Io_Error::No_Progress => return Error::Io(crate::common::Io_Error::No_Progress),
        lz_errors::Io_Error::Unsupported => return Error::Io(crate::common::Io_Error::Unsupported),
        lz_errors::Io_Error::Buffer_Full
        | lz_errors::Io_Error::Short_Write
        | lz_errors::Io_Error::Closed
        | lz_errors::Io_Error::Invalid_Offset
        | lz_errors::Io_Error::Permission_Denied
        | lz_errors::Io_Error::Unknown => return Error::Io(crate::common::Io_Error::Unknown),
    }
}

pub(crate) fn map_ppmd_error(err: pp_common::Error) -> Error {
    match err {
        pp_common::Error::General(inner) => match inner {
            pp_common::General_Error::Output_Too_Short => {
                return Error::compress(Compress_General_Error::Output_Too_Short)
            }
            pp_common::General_Error::Stream_Too_Short => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
            pp_common::General_Error::Size_Mismatch => {
                return Error::SevenZ(SevenZ_Error::Size_Mismatch)
            }
            pp_common::General_Error::Memory_Limit_Exceeded => {
                return Error::compress(Compress_General_Error::Memory_Limit_Exceeded)
            }
            pp_common::General_Error::Incompatible_Options => {
                return Error::compress(Compress_General_Error::Incompatible_Options)
            }
            pp_common::General_Error::Canceled => {
                return Error::compress(Compress_General_Error::Canceled)
            }
            pp_common::General_Error::Allocation_Failed => {
                return Error::compress(Compress_General_Error::Allocation_Failed)
            }
            pp_common::General_Error::None
            | pp_common::General_Error::File_Not_Found
            | pp_common::General_Error::Cannot_Open_File
            | pp_common::General_Error::File_Too_Short
            | pp_common::General_Error::Unknown_Compression_Method
            | pp_common::General_Error::Checksum_Failed
            | pp_common::General_Error::Unimplemented => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
        pp_common::Error::PPMd(inner) => match inner {
            pp_common::PPMd_Error::Invalid_Properties => {
                return Error::SevenZ(SevenZ_Error::Invalid_Folder)
            }
            pp_common::PPMd_Error::None
            | pp_common::PPMd_Error::Corrupt_Data
            | pp_common::PPMd_Error::Unsupported_Restore_Method => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
        pp_common::Error::IO(inner) => match inner {
            crate::deps::ppmd::io::Error::Unsupported => {
                return Error::Io(crate::common::Io_Error::Unsupported)
            }
            crate::deps::ppmd::io::Error::No_Progress => {
                return Error::Io(crate::common::Io_Error::No_Progress)
            }
            crate::deps::ppmd::io::Error::None
            | crate::deps::ppmd::io::Error::EOF
            | crate::deps::ppmd::io::Error::Unexpected_EOF
            | crate::deps::ppmd::io::Error::Short_Write
            | crate::deps::ppmd::io::Error::Invalid_Write
            | crate::deps::ppmd::io::Error::Short_Buffer
            | crate::deps::ppmd::io::Error::Invalid_Whence
            | crate::deps::ppmd::io::Error::Invalid_Offset
            | crate::deps::ppmd::io::Error::Invalid_Unread
            | crate::deps::ppmd::io::Error::Negative_Read
            | crate::deps::ppmd::io::Error::Negative_Write
            | crate::deps::ppmd::io::Error::Negative_Count
            | crate::deps::ppmd::io::Error::Buffer_Full
            | crate::deps::ppmd::io::Error::Unknown
            | crate::deps::ppmd::io::Error::No_Size
            | crate::deps::ppmd::io::Error::Permission_Denied
            | crate::deps::ppmd::io::Error::Closed => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
    }
}

pub(crate) fn map_deflate_error(err: crate::deps::deflate::compress::Error) -> Error {
    match err {
        crate::deps::deflate::compress::Error::General(inner) => match inner {
            crate::deps::deflate::compress::General_Error::Output_Too_Short => {
                return Error::compress(Compress_General_Error::Output_Too_Short)
            }
            crate::deps::deflate::compress::General_Error::Stream_Too_Short => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
            crate::deps::deflate::compress::General_Error::Size_Mismatch => {
                return Error::SevenZ(SevenZ_Error::Size_Mismatch)
            }
            crate::deps::deflate::compress::General_Error::Memory_Limit_Exceeded => {
                return Error::compress(Compress_General_Error::Memory_Limit_Exceeded)
            }
            crate::deps::deflate::compress::General_Error::Incompatible_Options => {
                return Error::compress(Compress_General_Error::Incompatible_Options)
            }
            crate::deps::deflate::compress::General_Error::Canceled => {
                return Error::compress(Compress_General_Error::Canceled)
            }
            crate::deps::deflate::compress::General_Error::Allocation_Failed => {
                return Error::compress(Compress_General_Error::Allocation_Failed)
            }
            crate::deps::deflate::compress::General_Error::None
            | crate::deps::deflate::compress::General_Error::File_Not_Found
            | crate::deps::deflate::compress::General_Error::Cannot_Open_File
            | crate::deps::deflate::compress::General_Error::File_Too_Short
            | crate::deps::deflate::compress::General_Error::Unknown_Compression_Method
            | crate::deps::deflate::compress::General_Error::Checksum_Failed
            | crate::deps::deflate::compress::General_Error::Unimplemented => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
        crate::deps::deflate::compress::Error::Deflate(_)
        | crate::deps::deflate::compress::Error::ZLIB(_)
        | crate::deps::deflate::compress::Error::GZIP(_) => {
            return Error::compress(Compress_General_Error::Stream_Too_Short)
        }
        crate::deps::deflate::compress::Error::Io(inner) => match inner {
            crate::deps::deflate::compress::IoError::EOF => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
            crate::deps::deflate::compress::IoError::None
            | crate::deps::deflate::compress::IoError::Permission_Denied
            | crate::deps::deflate::compress::IoError::Unexpected_EOF
            | crate::deps::deflate::compress::IoError::Short_Buffer
            | crate::deps::deflate::compress::IoError::Buffer_Full
            | crate::deps::deflate::compress::IoError::No_Progress
            | crate::deps::deflate::compress::IoError::Unsupported
            | crate::deps::deflate::compress::IoError::Invalid_Offset
            | crate::deps::deflate::compress::IoError::Invalid_Whence
            | crate::deps::deflate::compress::IoError::Short_Write
            | crate::deps::deflate::compress::IoError::Closed
            | crate::deps::deflate::compress::IoError::Unknown => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
    }
}

pub(crate) fn map_bzip2_error(err: bz_common::Error) -> Error {
    match err {
        bz_common::Error::General(inner) => match inner {
            bz_common::General_Error::Output_Too_Short => {
                return Error::compress(Compress_General_Error::Output_Too_Short)
            }
            bz_common::General_Error::Stream_Too_Short => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
            bz_common::General_Error::Size_Mismatch => {
                return Error::SevenZ(SevenZ_Error::Size_Mismatch)
            }
            bz_common::General_Error::Memory_Limit_Exceeded => {
                return Error::compress(Compress_General_Error::Memory_Limit_Exceeded)
            }
            bz_common::General_Error::Incompatible_Options => {
                return Error::compress(Compress_General_Error::Incompatible_Options)
            }
            bz_common::General_Error::Canceled => {
                return Error::compress(Compress_General_Error::Canceled)
            }
            bz_common::General_Error::Allocation_Failed => {
                return Error::compress(Compress_General_Error::Allocation_Failed)
            }
            bz_common::General_Error::File_Not_Found
            | bz_common::General_Error::Cannot_Open_File
            | bz_common::General_Error::File_Too_Short
            | bz_common::General_Error::Unknown_Compression_Method
            | bz_common::General_Error::Checksum_Failed
            | bz_common::General_Error::Unimplemented => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
        bz_common::Error::BZip2(inner) => match inner {
            bz_common::BZip2_Error::Block_Checksum_Failed
            | bz_common::BZip2_Error::Stream_Checksum_Failed => {
                return Error::compress(Compress_General_Error::Checksum_Failed)
            }
            bz_common::BZip2_Error::Invalid_Magic
            | bz_common::BZip2_Error::Invalid_Block_Magic
            | bz_common::BZip2_Error::Invalid_Original_Pointer
            | bz_common::BZip2_Error::No_Symbols_In_Use
            | bz_common::BZip2_Error::Invalid_Group_Count
            | bz_common::BZip2_Error::Invalid_Selector_Count
            | bz_common::BZip2_Error::Invalid_Selector
            | bz_common::BZip2_Error::Invalid_Code_Length
            | bz_common::BZip2_Error::Invalid_Huffman_Code
            | bz_common::BZip2_Error::Selectors_Exhausted
            | bz_common::BZip2_Error::Run_Too_Long
            | bz_common::BZip2_Error::Block_Too_Large
            | bz_common::BZip2_Error::Input_Too_Large => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
        bz_common::Error::IO(inner) => match inner {
            bz_common::IO_Error::Unsupported => {
                return Error::Io(crate::common::Io_Error::Unsupported)
            }
            bz_common::IO_Error::No_Progress => {
                return Error::Io(crate::common::Io_Error::No_Progress)
            }
            bz_common::IO_Error::EOF
            | bz_common::IO_Error::Unexpected_EOF
            | bz_common::IO_Error::Short_Buffer
            | bz_common::IO_Error::Buffer_Full
            | bz_common::IO_Error::Closed
            | bz_common::IO_Error::Short_Write
            | bz_common::IO_Error::Permission_Denied
            | bz_common::IO_Error::Unknown
            | bz_common::IO_Error::Invalid_Offset
            | bz_common::IO_Error::Invalid_Whence => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
    }
}

pub(crate) fn map_filter_error(err: flt_common::Error) -> Error {
    match err {
        flt_common::Error::General(inner) => match inner {
            flt_common::General_Error::Output_Too_Short => {
                return Error::compress(Compress_General_Error::Output_Too_Short)
            }
            flt_common::General_Error::Memory_Limit_Exceeded => {
                return Error::compress(Compress_General_Error::Memory_Limit_Exceeded)
            }
            flt_common::General_Error::Incompatible_Options => {
                return Error::SevenZ(SevenZ_Error::Invalid_Folder)
            }
            flt_common::General_Error::Canceled => {
                return Error::compress(Compress_General_Error::Canceled)
            }
            flt_common::General_Error::None
            | flt_common::General_Error::File_Not_Found
            | flt_common::General_Error::Cannot_Open_File
            | flt_common::General_Error::File_Too_Short
            | flt_common::General_Error::Stream_Too_Short
            | flt_common::General_Error::Size_Mismatch
            | flt_common::General_Error::Unknown_Compression_Method
            | flt_common::General_Error::Checksum_Failed
            | flt_common::General_Error::Unimplemented
            | flt_common::General_Error::Allocation_Failed => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
        flt_common::Error::BCJ2(inner) => match inner {
            flt_common::BCJ2_Error::Corrupt_Data => return Error::bcj2(BCJ2_Error::Corrupt_Data),
            flt_common::BCJ2_Error::None => {
                return Error::compress(Compress_General_Error::Stream_Too_Short)
            }
        },
        flt_common::Error::IO(_) => {
            return Error::compress(Compress_General_Error::Stream_Too_Short)
        }
    }
}

pub(crate) fn lzma_codec_options(
    options: &Compress_Options,
    expected: i64,
) -> lz_io::Compress_Options {
    let mut out = lz_io::Compress_Options::default();
    out.max_output_size = expected;
    out.max_memory = options.max_memory;
    out.chunk_size = options.chunk_size;
    out.buffer = None;
    out.progress = None;
    out.progress_interval = options.progress_interval;
    return out;
}

pub(crate) fn ppmd_codec_options(
    options: &Compress_Options,
    expected: isize,
) -> pp_common::Options<'static> {
    let mut out = pp_common::Options::default();
    out.max_output_size = expected;
    out.max_memory = options.max_memory as isize;
    out.chunk_size = options.chunk_size as isize;
    out.buffer = None;
    out.progress = None;
    out.progress_interval = options.progress_interval as isize;
    return out;
}

pub(crate) fn deflate_codec_options(
    options: &Compress_Options,
    expected: isize,
) -> df_compress::Options<'static> {
    let mut out = df_compress::Options::default();
    out.max_output_size = expected;
    out.max_memory = options.max_memory as isize;
    out.chunk_size = options.chunk_size as isize;
    out.buffer = Vec::new();
    out.progress = None;
    out.progress_interval = options.progress_interval as isize;
    return out;
}

pub(crate) fn bzip2_codec_options(
    options: &Compress_Options,
    expected: isize,
) -> bz_common::Options<'static> {
    let mut out = bz_common::Options::default();
    out.max_output_size = expected;
    out.max_memory = options.max_memory as isize;
    out.chunk_size = options.chunk_size as isize;
    out.buffer = None;
    out.progress = None;
    out.progress_interval = options.progress_interval as isize;
    return out;
}

pub(crate) fn to_isize(value: i64) -> Option<isize> {
    if value < isize::MIN as i64 || value > isize::MAX as i64 {
        return None;
    }
    return Some(value as isize);
}

/// Decodes one folder into memory.
/// `packed` is the folder's packed streams in pack order. Returns partial data with the first error when decoding fails after producing bytes.
pub fn decode_folder(
    store: &mut crate::format::Store,
    streams: &Streams,
    folder_index: usize,
    options: &Compress_Options,
    keys: &mut Key_Cache,
    password: &str,
) -> Decode_Result {
    let mut result = Decode_Result::default();
    if folder_index >= streams.folders.len() {
        result.err = fail(Error::SevenZ(SevenZ_Error::Invalid_Folder));
        return result;
    }
    let folder = &streams.folders[folder_index];
    if !folder.supported {
        result.err = fail(Error::General(General_Error::Unsupported_Method));
        return result;
    }
    if folder.encrypted && password.is_empty() {
        result.err = fail(Error::General(General_Error::Encrypted));
        return result;
    }
    let first_coder = folder.first_coder as usize;
    let coder_count = folder.coder_count as usize;
    let mut i: usize = 0;
    while i < coder_count {
        if streams.coders[first_coder + i].unpack_size < 0 {
            result.err = fail(Error::SevenZ(SevenZ_Error::Size_Mismatch));
            return result;
        }
        i += 1;
    }
    match folder_memory(streams, folder, options) {
        Ok(()) => {}
        Err(err) => {
            result.err = fail(err);
            return result;
        }
    }
    let mut packed: Vec<Vec<u8>> = Vec::with_capacity(folder.packed_count as usize);
    let first_pack = folder.first_pack as usize;
    let pack_count = folder.packed_count as usize;
    let mut p: usize = 0;
    while p < pack_count {
        let offset = match streams.pack_offsets.get(first_pack + p) {
            Some(value) => *value,
            None => {
                result.err = fail(Error::SevenZ(SevenZ_Error::Invalid_Header));
                return result;
            }
        };
        let size = match streams.pack_sizes.get(first_pack + p) {
            Some(value) => *value,
            None => {
                result.err = fail(Error::SevenZ(SevenZ_Error::Invalid_Header));
                return result;
            }
        };
        if size < 0 || size > isize::MAX as i64 {
            result.err = fail(Error::SevenZ(SevenZ_Error::Invalid_Header));
            return result;
        }
        let mut data = vec![0u8; size as usize];
        match store_read(store, &mut data, offset) {
            Ok(()) => {}
            Err(err) => {
                result.err = fail(err);
                return result;
            }
        }
        packed.push(data);
        p += 1;
    }
    let mut visiting = vec![false; coder_count];
    let decoded = decode_node(
        streams,
        folder,
        folder.unpack_coder,
        &packed,
        options,
        keys,
        password,
        &mut visiting,
    );
    result.data = decoded.data;
    if decoded.err.is_some() {
        result.err = decoded.err;
    }
    if result.data.len() as i64 != folder.unpack_size && result.err.is_none() {
        result.err = fail(Error::SevenZ(SevenZ_Error::Size_Mismatch));
    }
    if let Some(expected) = folder.crc {
        if result.err.is_none() {
            let crc = crc32::crc32(&result.data, 0);
            if crc != expected {
                result.err = fail(Error::SevenZ(SevenZ_Error::CRC_Mismatch));
            }
        }
    }
    if folder.encrypted && result.err.is_some() {
        result.err = password_error(result.err.unwrap());
    }
    return result;
}

fn password_error(err: Error) -> Option<Error> {
    match err {
        Error::SevenZ(_) => return Some(Error::General(General_Error::Wrong_Password)),
        Error::Compress(inner) => match inner {
            Compress_Error::General(gen) => match gen {
                Compress_General_Error::Canceled
                | Compress_General_Error::Memory_Limit_Exceeded
                | Compress_General_Error::Allocation_Failed
                | Compress_General_Error::Incompatible_Options
                | Compress_General_Error::Unimplemented
                | Compress_General_Error::Output_Too_Short => return Some(err),
                Compress_General_Error::None
                | Compress_General_Error::File_Not_Found
                | Compress_General_Error::Cannot_Open_File
                | Compress_General_Error::File_Too_Short
                | Compress_General_Error::Stream_Too_Short
                | Compress_General_Error::Size_Mismatch
                | Compress_General_Error::Unknown_Compression_Method
                | Compress_General_Error::Checksum_Failed => {
                    return Some(Error::General(General_Error::Wrong_Password))
                }
            },
            Compress_Error::BCJ2(_) => return Some(Error::General(General_Error::Wrong_Password)),
        },
        Error::Io(_) => return Some(err),
        Error::Os(_) => return Some(err),
        Error::General(g) => {
            if g == General_Error::Limit_Exceeded {
                return Some(err);
            }
            return Some(err);
        }
    }
}

struct Node_Result {
    data: Vec<u8>,
    err: Option<Error>,
}

fn find_packed_slot(streams: &Streams, folder: &Folder, in_index: i64) -> i64 {
    let first = folder.first_packed as usize;
    let count = folder.packed_count as usize;
    let mut i: usize = 0;
    while i < count {
        if let Some(value) = streams.packed.get(first + i) {
            if *value == in_index {
                return i as i64;
            }
        }
        i += 1;
    }
    return -1;
}

fn find_bind_child(streams: &Streams, folder: &Folder, in_index: i64) -> i64 {
    let first = folder.first_bind as usize;
    let count = folder.bind_count as usize;
    let mut i: usize = 0;
    while i < count {
        let bind = &streams.bind_pairs[first + i];
        if bind.in_index == in_index {
            return bind.out_index;
        }
        i += 1;
    }
    return -1;
}

fn decode_node(
    streams: &Streams,
    folder: &Folder,
    coder_index: i64,
    packed: &[Vec<u8>],
    options: &Compress_Options,
    keys: &mut Key_Cache,
    password: &str,
    visiting: &mut Vec<bool>,
) -> Node_Result {
    let mut out = Node_Result {
        data: Vec::new(),
        err: None,
    };
    if coder_index < 0 || coder_index >= folder.coder_count {
        out.err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
        return out;
    }
    let ci = coder_index as usize;
    if visiting[ci] {
        out.err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
        return out;
    }
    visiting[ci] = true;
    let coder = &streams.coders[folder.first_coder as usize + ci];
    let want_inputs: i64 = if coder.kind == Coder_Kind::BCJ2 { 4 } else { 1 };
    if coder.in_streams != want_inputs {
        visiting[ci] = false;
        out.err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
        return out;
    }
    let mut inputs: Vec<Vec<u8>> = Vec::new();
    let mut child_err: Option<Error> = None;
    let mut k: i64 = 0;
    while k < coder.in_streams {
        let in_index = coder.first_in + k;
        let child = find_bind_child(streams, folder, in_index);
        if child >= 0 {
            let child_result = decode_node(
                streams, folder, child, packed, options, keys, password, visiting,
            );
            if child_err.is_none() && child_result.err.is_some() {
                child_err = child_result.err;
            }
            inputs.push(child_result.data);
        } else {
            let slot = find_packed_slot(streams, folder, in_index);
            if slot < 0 || slot as usize >= packed.len() {
                visiting[ci] = false;
                out.err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                return out;
            }
            inputs.push(packed[slot as usize].clone());
        }
        k += 1;
    }

    if child_err.is_some() {
        visiting[ci] = false;
        out.err = child_err;
        return out;
    }
    let expected = coder.unpack_size;
    let mut codec_err: Option<Error> = None;
    let mut data: Vec<u8> = Vec::new();
    match coder.kind {
        Coder_Kind::Copy => {
            if !coder.properties.is_empty() {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            } else {
                data = inputs[0].clone();
                if data.len() as i64 != expected {
                    codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                }
            }
        }
        Coder_Kind::LZMA => {
            let props = match lz_common::decode_properties(&coder.properties) {
                Ok(v) => v,
                Err(_) => {
                    codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                    lz_common::Properties::default()
                }
            };
            if codec_err.is_none() {
                let opts = lzma_codec_options(options, expected);
                let mut ctx = lz_io::Context::init_context_from_slice(&inputs[0]);
                match lz_decompress::decompress_raw_from_context(
                    &mut ctx, &mut data, props, expected, opts,
                ) {
                    Ok(()) => {
                        if ctx.window_len() != 0 {
                            codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                        }
                    }
                    Err(err) => codec_err = Some(map_lzma_error(err)),
                }
            }
        }
        Coder_Kind::LZMA2 => {
            if coder.properties.len() != 1 {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            let mut dict: u32 = 0;
            if codec_err.is_none() {
                match lz_common::lzma2_dict_size(coder.properties[0]) {
                    Ok(v) => dict = v,
                    Err(_) => codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder)),
                }
            }
            if codec_err.is_none() {
                let opts = lzma_codec_options(options, expected);
                let mut ctx = lz_io::Context::init_context_from_slice(&inputs[0]);
                match lz_decompress::decompress_lzma2_from_context(
                    &mut ctx, &mut data, dict, expected, opts,
                ) {
                    Ok(()) => {
                        if ctx.window_len() != 0 {
                            codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                        }
                    }
                    Err(err) => codec_err = Some(map_lzma_error(err)),
                }
            }
        }
        Coder_Kind::PPMd => {
            if coder.properties.len() != pp_common::PROPERTIES_7Z_SIZE {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            let mut props = pp_common::Properties::default();
            if codec_err.is_none() {
                match pp_common::decode_properties_7z(&coder.properties) {
                    Ok(v) => props = v,
                    Err(_) => codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder)),
                }
            }
            if codec_err.is_none() {
                let exp = match to_isize(expected) {
                    Some(v) => v,
                    None => {
                        codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                        exp_placeholder()
                    }
                };
                if codec_err.is_none() {
                    let mut ctx = pp_common::init_context_from_slice(&inputs[0]);
                    match pp_decoder::decompress_from_context(
                        &mut ctx,
                        props,
                        exp,
                        ppmd_codec_options(options, exp),
                    ) {
                        Ok(()) => {
                            data = std::mem::take(&mut ctx.output);
                            if ctx.window_len() != 0 {
                                codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                            }
                        }
                        Err(err) => {
                            data = std::mem::take(&mut ctx.output);
                            codec_err = Some(map_ppmd_error(err));
                        }
                    }
                }
            }
        }
        Coder_Kind::Deflate | Coder_Kind::Deflate64 => {
            if !coder.properties.is_empty() {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            let exp = match to_isize(expected) {
                Some(v) => v,
                None => {
                    codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                    0
                }
            };
            if codec_err.is_none() {
                let opts = deflate_codec_options(options, exp);
                let mut ctx = df_compress::init_context_from_slice(&inputs[0]);
                let result = if coder.kind == Coder_Kind::Deflate64 {
                    df_inflate::decompress_raw64_from_context(&mut ctx, exp, opts)
                } else {
                    df_inflate::decompress_raw_from_context(&mut ctx, exp, opts)
                };
                if let Some(out) = ctx.output.take() {
                    data = out;
                }
                match result {
                    Ok(()) => {
                        if ctx.window_len() != 0 {
                            codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                        }
                    }
                    Err(err) => codec_err = Some(map_deflate_error(err)),
                }
            }
        }
        Coder_Kind::BZip2 => {
            if !coder.properties.is_empty() {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            let exp = match to_isize(expected) {
                Some(v) => v,
                None => {
                    codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                    0
                }
            };
            if codec_err.is_none() {
                let mut ctx = bz_common::init_context_from_slice(&inputs[0]);
                match bz_decompress::decompress_from_context(
                    &mut data,
                    &mut ctx,
                    exp,
                    bzip2_codec_options(options, exp),
                ) {
                    Ok(()) => {
                        if bz_common::window(&ctx).len() != 0 {
                            codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                        }
                    }
                    Err(err) => codec_err = Some(map_bzip2_error(err)),
                }
                bz_common::destroy_context(&mut ctx);
            }
        }
        Coder_Kind::Branch => {
            let arch = branch_arch(coder.id);
            if !coder.properties.is_empty()
                && (coder.properties.len() != 4
                    || (arch != flt_common::Branch_Arch::ARM64
                        && arch != flt_common::Branch_Arch::RISCV))
            {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            let mut start: u32 = 0;
            if coder.properties.len() == 4 {
                start = get_u32(&coder.properties, 0);
            }
            if codec_err.is_none() {
                let mut state = flt_common::Branch_State::default();
                if !flt_branch::branch_init(&mut state, arch, start) {
                    codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                } else {
                    data = inputs[0].clone();
                    let _ = flt_branch::branch_decode(&mut state, &mut data);
                }
            }
        }
        Coder_Kind::Delta => {
            if coder.properties.len() != 1 {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            } else {
                let mut state = flt_common::Delta_State::default();
                if !flt_delta::delta_init(&mut state, coder.properties[0] as isize + 1) {
                    codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                } else {
                    data = inputs[0].clone();
                    flt_delta::delta_decode(&mut state, &mut data);
                }
            }
        }
        Coder_Kind::Swap2 => {
            if !coder.properties.is_empty() {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            } else {
                data = inputs[0].clone();
                let _ = flt_swap::swap2(&mut data);
            }
        }
        Coder_Kind::Swap4 => {
            if !coder.properties.is_empty() {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            } else {
                data = inputs[0].clone();
                let _ = flt_swap::swap4(&mut data);
            }
        }
        Coder_Kind::BCJ2 => {
            if !coder.properties.is_empty() {
                codec_err = Some(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            } else {
                match flt_bcj2::bcj2_decode_to_dynamic(
                    &mut data, &inputs[0], &inputs[1], &inputs[2], &inputs[3],
                ) {
                    Ok(()) => {}
                    Err(err) => codec_err = Some(map_filter_error(err)),
                }
            }
        }
        Coder_Kind::AES => {
            match decode_aes(&inputs[0], &coder.properties, expected, keys, password) {
                Ok(plain) => data = plain,
                Err(err) => codec_err = Some(err),
            }
        }
        Coder_Kind::Unsupported => {
            codec_err = Some(Error::General(General_Error::Unsupported_Method));
        }
    }
    visiting[ci] = false;
    if codec_err.is_none() {
        if coder.kind != Coder_Kind::Copy
            && coder.kind != Coder_Kind::AES
            && data.len() as i64 != expected
        {
            codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
        }
        if coder.kind == Coder_Kind::AES && data.len() as i64 != expected {
            codec_err = Some(Error::SevenZ(SevenZ_Error::Size_Mismatch));
        }
    }
    out.data = data;
    if codec_err.is_some() {
        out.err = codec_err;
    } else if child_err.is_some() {
        out.err = child_err;
    }
    return out;
}

fn exp_placeholder() -> isize {
    return 0;
}

fn decode_aes(
    input: &[u8],
    properties: &[u8],
    expected: i64,
    keys: &mut Key_Cache,
    password: &str,
) -> Result<Vec<u8>, Error> {
    let mut power: i32 = 0;
    let mut salt_size: usize = 0;
    let mut iv_size: usize = 0;
    if properties.len() > 0 {
        let b0 = properties[0];
        power = (b0 & 0x3F) as i32;
        if b0 & 0xC0 == 0 {
            if properties.len() != 1 {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        } else {
            if properties.len() < 2 {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            let b1 = properties[1];
            salt_size = ((b0 >> 7) & 1) as usize + (b1 >> 4) as usize;
            iv_size = ((b0 >> 6) & 1) as usize + (b1 & 0x0F) as usize;
            if properties.len() != 2 + salt_size + iv_size {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        }
    }
    if power > AES_POWER_MAX && power != AES_POWER_RAW {
        return Err(Error::General(General_Error::Limit_Exceeded));
    }
    if input.len() % AES_BLOCK_SIZE != 0 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    if password.is_empty() {
        return Err(Error::General(General_Error::Encrypted));
    }
    let salt: &[u8] = if salt_size > 0 {
        &properties[2..2 + salt_size]
    } else {
        &[]
    };
    let key = match aes_key(keys, password.as_bytes(), power, salt) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut iv = [0u8; AES_BLOCK_SIZE];
    if iv_size > 0 {
        let start = 2 + salt_size;
        let mut i: usize = 0;
        while i < iv_size && i < AES_BLOCK_SIZE {
            iv[i] = properties[start + i];
            i += 1;
        }
    }
    let mut plain = match cbc_decrypt_packed(&key, &mut iv, input) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if expected < 0 || expected as usize > plain.len() {
        return Err(Error::SevenZ(SevenZ_Error::Size_Mismatch));
    }
    plain.truncate(expected as usize);
    return Ok(plain);
}

/// Applies the classic CRC update for a decoded slice.
pub fn crc_of(data: &[u8]) -> u32 {
    return crc32::crc32(data, 0);
}

/// Reads `p` from the store at `offset`, applying journal patches.
pub fn store_read(
    store: &mut crate::format::Store,
    p: &mut [u8],
    offset: i64,
) -> Result<(), Error> {
    if offset < 0 || offset > store.size || p.len() as i64 > store.size - offset {
        return Err(Error::SevenZ(SevenZ_Error::Truncated));
    }
    if store.patches.is_empty() {
        return store_read_raw(store, p, offset);
    }
    let end = offset + p.len() as i64;
    let mut position = offset;
    while position < end {
        let mut covered = false;
        let mut i: usize = 0;
        while i < store.patches.len() {
            let patch_offset = store.patches[i].offset;
            let patch_len = store.patches[i].data.len() as i64;
            let patch_end = patch_offset + patch_len;
            if position >= patch_offset && position < patch_end {
                let mut n = patch_end - position;
                if n > end - position {
                    n = end - position;
                }
                let dst_start = (position - offset) as usize;
                let src_start = (position - patch_offset) as usize;
                let mut k: usize = 0;
                while k < n as usize {
                    p[dst_start + k] = store.patches[i].data[src_start + k];
                    k += 1;
                }
                position += n;
                covered = true;
                break;
            }
            i += 1;
        }
        if covered {
            continue;
        }
        let mut next = end;
        i = 0;
        while i < store.patches.len() {
            let low = store.patches[i].offset;
            if low > position && low < next {
                next = low;
            }
            i += 1;
        }
        let n = next - position;
        let dst_start = (position - offset) as usize;
        match store_read_raw(store, &mut p[dst_start..dst_start + n as usize], position) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        position = next;
    }
    return Ok(());
}

/// Reads directly from memory or the backing stream, ignoring patches.
pub fn store_read_raw(
    store: &mut crate::format::Store,
    p: &mut [u8],
    offset: i64,
) -> Result<(), Error> {
    if offset < 0 || offset > store.size || p.len() as i64 > store.size - offset {
        return Err(Error::SevenZ(SevenZ_Error::Truncated));
    }
    if store.memory {
        let start = offset as usize;
        let mut i: usize = 0;
        while i < p.len() {
            p[i] = store.data[start + i];
            i += 1;
        }
        return Ok(());
    }
    let stream = match store.stream.as_mut() {
        Some(value) => value,
        None => return Err(Error::General(General_Error::Not_Seekable)),
    };
    match io::read_full_at(stream, p, offset) {
        Ok(()) => return Ok(()),
        Err(crate::common::Io_Error::EOF) => {
            return Err(Error::SevenZ(SevenZ_Error::Truncated));
        }
        Err(crate::common::Io_Error::Unexpected_EOF) => {
            return Err(Error::SevenZ(SevenZ_Error::Truncated));
        }
        Err(crate::common::Io_Error::Unsupported) => {
            return Err(Error::General(General_Error::Not_Seekable));
        }
        Err(err) => return Err(Error::Io(err)),
    }
}
