//! Adapters from the zip reader/writer to the inlined compression codecs.

use crate::bzip2_codec;
use crate::deflate_codec;
use crate::error::{
    compress_error, compress_general, Compress_Error, Compress_General_Error, Error,
};
use crate::pkzip_legacy_codec as legacy;
use crate::ppmd_codec;
use crate::xz_codec;

/// Output boundary used while decompressing a member.
pub(crate) trait Decode_Sink {
    /// Receives one decompressed chunk.
    fn write_decoded(&mut self, data: &[u8]) -> Result<(), Error>;
}

/// Adapter implementing all codec output traits over a [`Decode_Sink`].
pub(crate) struct Decode_Out<'a> {
    /// Destination sink.
    pub sink: &'a mut dyn Decode_Sink,
    /// First destination error, preserved across codec error mapping.
    pub error: Option<Error>,
}

impl<'a> Decode_Out<'a> {
    fn emit(&mut self, data: &[u8]) -> Result<(), Error> {
        match self.sink.write_decoded(data) {
            Ok(()) => return Ok(()),
            Err(err) => {
                self.error = Some(err);
                return Err(err);
            }
        }
    }
}

impl<'a> deflate_codec::Stream for Decode_Out<'a> {
    fn read(&mut self, _p: &mut [u8]) -> (usize, deflate_codec::IoError) {
        return (0, deflate_codec::IoError::Unsupported);
    }
    fn write(&mut self, p: &[u8]) -> (usize, deflate_codec::IoError) {
        match self.emit(p) {
            Ok(()) => return (p.len(), deflate_codec::IoError::None),
            Err(_) => return (0, deflate_codec::IoError::Unknown),
        }
    }
    fn seek(
        &mut self,
        _offset: i64,
        _whence: deflate_codec::Seek_From,
    ) -> (i64, deflate_codec::IoError) {
        return (0, deflate_codec::IoError::Unsupported);
    }
    fn size(&mut self) -> (i64, deflate_codec::IoError) {
        return (0, deflate_codec::IoError::Unsupported);
    }
    fn query(&mut self) -> deflate_codec::Stream_Mode_Set {
        let mut set = deflate_codec::Stream_Mode_Set(0);
        set.insert(deflate_codec::Stream_Mode::Write);
        set.insert(deflate_codec::Stream_Mode::Query);
        return set;
    }
}

impl<'a> bzip2_codec::Write_Stream for Decode_Out<'a> {
    fn write(&mut self, data: &[u8]) -> Result<usize, bzip2_codec::IO_Error> {
        match self.emit(data) {
            Ok(()) => return Ok(data.len()),
            Err(_) => return Err(bzip2_codec::IO_Error::Unknown),
        }
    }
}

impl<'a> ppmd_codec::io::Writer for Decode_Out<'a> {
    fn write(&mut self, data: &[u8]) -> (usize, Result<(), ppmd_codec::io::Error>) {
        match self.emit(data) {
            Ok(()) => return (data.len(), Ok(())),
            Err(_) => return (0, Err(ppmd_codec::io::Error::Unknown)),
        }
    }
}

impl<'a> legacy::io::Writer for Decode_Out<'a> {
    fn write(&mut self, data: &[u8]) -> (usize, Result<(), legacy::io::Error>) {
        match self.emit(data) {
            Ok(()) => return (data.len(), Ok(())),
            Err(_) => return (0, Err(legacy::io::Error::Unknown)),
        }
    }
}

impl<'a> xz_codec::lzma::io::Output_Stream for Decode_Out<'a> {
    fn write(&mut self, data: &[u8]) -> Result<usize, xz_codec::lzma::errors::Io_Error> {
        match self.emit(data) {
            Ok(()) => return Ok(data.len()),
            Err(_) => return Err(xz_codec::lzma::errors::Io_Error::Unknown),
        }
    }
}

fn clamp_isize(value: i64) -> isize {
    if value > isize::MAX as i64 {
        return isize::MAX;
    }
    if value < isize::MIN as i64 {
        return isize::MIN;
    }
    return value as isize;
}

fn map_deflate_general(e: deflate_codec::General_Error) -> Compress_General_Error {
    return match e {
        deflate_codec::General_Error::None => Compress_General_Error::None,
        deflate_codec::General_Error::File_Not_Found => Compress_General_Error::File_Not_Found,
        deflate_codec::General_Error::Cannot_Open_File => Compress_General_Error::Cannot_Open_File,
        deflate_codec::General_Error::File_Too_Short => Compress_General_Error::File_Too_Short,
        deflate_codec::General_Error::Stream_Too_Short => Compress_General_Error::Stream_Too_Short,
        deflate_codec::General_Error::Output_Too_Short => Compress_General_Error::Output_Too_Short,
        deflate_codec::General_Error::Size_Mismatch => Compress_General_Error::Size_Mismatch,
        deflate_codec::General_Error::Unknown_Compression_Method => {
            Compress_General_Error::Unknown_Compression_Method
        }
        deflate_codec::General_Error::Checksum_Failed => Compress_General_Error::Checksum_Failed,
        deflate_codec::General_Error::Incompatible_Options => {
            Compress_General_Error::Incompatible_Options
        }
        deflate_codec::General_Error::Unimplemented => Compress_General_Error::Unimplemented,
        deflate_codec::General_Error::Canceled => Compress_General_Error::Canceled,
        deflate_codec::General_Error::Allocation_Failed => {
            Compress_General_Error::Allocation_Failed
        }
        deflate_codec::General_Error::Memory_Limit_Exceeded => {
            Compress_General_Error::Memory_Limit_Exceeded
        }
    };
}

fn map_bzip2_general(e: bzip2_codec::General_Error) -> Compress_General_Error {
    return match e {
        bzip2_codec::General_Error::File_Not_Found => Compress_General_Error::File_Not_Found,
        bzip2_codec::General_Error::Cannot_Open_File => Compress_General_Error::Cannot_Open_File,
        bzip2_codec::General_Error::File_Too_Short => Compress_General_Error::File_Too_Short,
        bzip2_codec::General_Error::Stream_Too_Short => Compress_General_Error::Stream_Too_Short,
        bzip2_codec::General_Error::Output_Too_Short => Compress_General_Error::Output_Too_Short,
        bzip2_codec::General_Error::Size_Mismatch => Compress_General_Error::Size_Mismatch,
        bzip2_codec::General_Error::Unknown_Compression_Method => {
            Compress_General_Error::Unknown_Compression_Method
        }
        bzip2_codec::General_Error::Checksum_Failed => Compress_General_Error::Checksum_Failed,
        bzip2_codec::General_Error::Incompatible_Options => {
            Compress_General_Error::Incompatible_Options
        }
        bzip2_codec::General_Error::Unimplemented => Compress_General_Error::Unimplemented,
        bzip2_codec::General_Error::Canceled => Compress_General_Error::Canceled,
        bzip2_codec::General_Error::Allocation_Failed => Compress_General_Error::Allocation_Failed,
        bzip2_codec::General_Error::Memory_Limit_Exceeded => {
            Compress_General_Error::Memory_Limit_Exceeded
        }
    };
}

fn map_ppmd_general(e: ppmd_codec::General_Error) -> Compress_General_Error {
    return match e {
        ppmd_codec::General_Error::None => Compress_General_Error::None,
        ppmd_codec::General_Error::File_Not_Found => Compress_General_Error::File_Not_Found,
        ppmd_codec::General_Error::Cannot_Open_File => Compress_General_Error::Cannot_Open_File,
        ppmd_codec::General_Error::File_Too_Short => Compress_General_Error::File_Too_Short,
        ppmd_codec::General_Error::Stream_Too_Short => Compress_General_Error::Stream_Too_Short,
        ppmd_codec::General_Error::Output_Too_Short => Compress_General_Error::Output_Too_Short,
        ppmd_codec::General_Error::Size_Mismatch => Compress_General_Error::Size_Mismatch,
        ppmd_codec::General_Error::Unknown_Compression_Method => {
            Compress_General_Error::Unknown_Compression_Method
        }
        ppmd_codec::General_Error::Checksum_Failed => Compress_General_Error::Checksum_Failed,
        ppmd_codec::General_Error::Incompatible_Options => {
            Compress_General_Error::Incompatible_Options
        }
        ppmd_codec::General_Error::Unimplemented => Compress_General_Error::Unimplemented,
        ppmd_codec::General_Error::Canceled => Compress_General_Error::Canceled,
        ppmd_codec::General_Error::Allocation_Failed => Compress_General_Error::Allocation_Failed,
        ppmd_codec::General_Error::Memory_Limit_Exceeded => {
            Compress_General_Error::Memory_Limit_Exceeded
        }
    };
}

fn map_legacy_general(e: legacy::General_Error) -> Compress_General_Error {
    return match e {
        legacy::General_Error::None => Compress_General_Error::None,
        legacy::General_Error::File_Not_Found => Compress_General_Error::File_Not_Found,
        legacy::General_Error::Cannot_Open_File => Compress_General_Error::Cannot_Open_File,
        legacy::General_Error::File_Too_Short => Compress_General_Error::File_Too_Short,
        legacy::General_Error::Stream_Too_Short => Compress_General_Error::Stream_Too_Short,
        legacy::General_Error::Output_Too_Short => Compress_General_Error::Output_Too_Short,
        legacy::General_Error::Size_Mismatch => Compress_General_Error::Size_Mismatch,
        legacy::General_Error::Unknown_Compression_Method => {
            Compress_General_Error::Unknown_Compression_Method
        }
        legacy::General_Error::Checksum_Failed => Compress_General_Error::Checksum_Failed,
        legacy::General_Error::Incompatible_Options => Compress_General_Error::Incompatible_Options,
        legacy::General_Error::Unimplemented => Compress_General_Error::Unimplemented,
        legacy::General_Error::Canceled => Compress_General_Error::Canceled,
        legacy::General_Error::Allocation_Failed => Compress_General_Error::Allocation_Failed,
        legacy::General_Error::Memory_Limit_Exceeded => {
            Compress_General_Error::Memory_Limit_Exceeded
        }
    };
}

fn map_lzma_general(e: xz_codec::lzma::errors::General_Error) -> Compress_General_Error {
    return match e {
        xz_codec::lzma::errors::General_Error::None => Compress_General_Error::None,
        xz_codec::lzma::errors::General_Error::File_Not_Found => {
            Compress_General_Error::File_Not_Found
        }
        xz_codec::lzma::errors::General_Error::Cannot_Open_File => {
            Compress_General_Error::Cannot_Open_File
        }
        xz_codec::lzma::errors::General_Error::File_Too_Short => {
            Compress_General_Error::File_Too_Short
        }
        xz_codec::lzma::errors::General_Error::Stream_Too_Short => {
            Compress_General_Error::Stream_Too_Short
        }
        xz_codec::lzma::errors::General_Error::Output_Too_Short => {
            Compress_General_Error::Output_Too_Short
        }
        xz_codec::lzma::errors::General_Error::Size_Mismatch => {
            Compress_General_Error::Size_Mismatch
        }
        xz_codec::lzma::errors::General_Error::Unknown_Compression_Method => {
            Compress_General_Error::Unknown_Compression_Method
        }
        xz_codec::lzma::errors::General_Error::Checksum_Failed => {
            Compress_General_Error::Checksum_Failed
        }
        xz_codec::lzma::errors::General_Error::Incompatible_Options => {
            Compress_General_Error::Incompatible_Options
        }
        xz_codec::lzma::errors::General_Error::Unimplemented => {
            Compress_General_Error::Unimplemented
        }
        xz_codec::lzma::errors::General_Error::Canceled => Compress_General_Error::Canceled,
        xz_codec::lzma::errors::General_Error::Allocation_Failed => {
            Compress_General_Error::Allocation_Failed
        }
        xz_codec::lzma::errors::General_Error::Memory_Limit_Exceeded => {
            Compress_General_Error::Memory_Limit_Exceeded
        }
    };
}

pub(crate) fn map_deflate_error(err: deflate_codec::Error) -> Error {
    return match err {
        deflate_codec::Error::General(e) => {
            compress_error(compress_general(map_deflate_general(e)))
        }
        deflate_codec::Error::Io(e) => Error::Io(match e {
            deflate_codec::IoError::No_Progress => crate::error::Io_Error::No_Progress,
            deflate_codec::IoError::Unexpected_EOF => crate::error::Io_Error::Unexpected_EOF,
            deflate_codec::IoError::EOF => crate::error::Io_Error::EOF,
            _ => crate::error::Io_Error::Unknown,
        }),
        _ => Error::Compress(Compress_Error::Codec),
    };
}

pub(crate) fn map_bzip2_error(err: bzip2_codec::Error) -> Error {
    return match err {
        bzip2_codec::Error::General(e) => compress_error(compress_general(map_bzip2_general(e))),
        bzip2_codec::Error::IO(e) => Error::Io(match e {
            bzip2_codec::IO_Error::No_Progress => crate::error::Io_Error::No_Progress,
            bzip2_codec::IO_Error::Unexpected_EOF => crate::error::Io_Error::Unexpected_EOF,
            bzip2_codec::IO_Error::EOF => crate::error::Io_Error::EOF,
            _ => crate::error::Io_Error::Unknown,
        }),
        _ => Error::Compress(Compress_Error::Codec),
    };
}

pub(crate) fn map_ppmd_error(err: ppmd_codec::Error) -> Error {
    return match err {
        ppmd_codec::Error::General(e) => compress_error(compress_general(map_ppmd_general(e))),
        ppmd_codec::Error::IO(e) => Error::Io(match e {
            ppmd_codec::io::Error::No_Progress => crate::error::Io_Error::No_Progress,
            ppmd_codec::io::Error::Unexpected_EOF => crate::error::Io_Error::Unexpected_EOF,
            ppmd_codec::io::Error::EOF => crate::error::Io_Error::EOF,
            _ => crate::error::Io_Error::Unknown,
        }),
        _ => Error::Compress(Compress_Error::Codec),
    };
}

pub(crate) fn map_legacy_error(err: legacy::Error) -> Error {
    return match err {
        legacy::Error::General(e) => compress_error(compress_general(map_legacy_general(e))),
        legacy::Error::IO(e) => Error::Io(match e {
            legacy::io::Error::No_Progress => crate::error::Io_Error::No_Progress,
            legacy::io::Error::Unexpected_EOF => crate::error::Io_Error::Unexpected_EOF,
            legacy::io::Error::EOF => crate::error::Io_Error::EOF,
            _ => crate::error::Io_Error::Unknown,
        }),
        _ => Error::Compress(Compress_Error::Codec),
    };
}

pub(crate) fn map_lzma_error(err: xz_codec::lzma::errors::Error) -> Error {
    return match err {
        xz_codec::lzma::errors::Error::General(e) => {
            compress_error(compress_general(map_lzma_general(e)))
        }
        xz_codec::lzma::errors::Error::Io(e) => Error::Io(match e {
            xz_codec::lzma::errors::Io_Error::No_Progress => crate::error::Io_Error::No_Progress,
            xz_codec::lzma::errors::Io_Error::Unexpected_EOF => {
                crate::error::Io_Error::Unexpected_EOF
            }
            xz_codec::lzma::errors::Io_Error::EOF => crate::error::Io_Error::EOF,
            _ => crate::error::Io_Error::Unknown,
        }),
        _ => Error::Compress(Compress_Error::Codec),
    };
}

pub(crate) fn deflate_options(
    options: &crate::common::Compress_Options,
) -> deflate_codec::Options<'static> {
    return deflate_codec::Options {
        max_output_size: clamp_isize(options.max_output_size),
        max_memory: clamp_isize(options.max_memory),
        chunk_size: clamp_isize(options.chunk_size),
        buffer: Vec::new(),
        progress: None,
        progress_interval: clamp_isize(options.progress_interval),
    };
}

pub(crate) fn bzip2_options(
    options: &crate::common::Compress_Options,
) -> bzip2_codec::Options<'static> {
    return bzip2_codec::Options {
        max_output_size: clamp_isize(options.max_output_size),
        max_memory: clamp_isize(options.max_memory),
        chunk_size: clamp_isize(options.chunk_size),
        buffer: None,
        progress: None,
        progress_interval: clamp_isize(options.progress_interval),
    };
}

pub(crate) fn ppmd_options(
    options: &crate::common::Compress_Options,
) -> ppmd_codec::Options<'static> {
    return ppmd_codec::Options {
        max_output_size: clamp_isize(options.max_output_size),
        max_memory: clamp_isize(options.max_memory),
        chunk_size: clamp_isize(options.chunk_size),
        buffer: None,
        progress: None,
        progress_interval: clamp_isize(options.progress_interval),
    };
}

pub(crate) fn legacy_options(
    options: &crate::common::Compress_Options,
) -> legacy::Options<'static> {
    return legacy::Options {
        max_output_size: clamp_isize(options.max_output_size),
        max_memory: clamp_isize(options.max_memory),
        chunk_size: clamp_isize(options.chunk_size),
        buffer: None,
        progress: None,
        progress_interval: clamp_isize(options.progress_interval),
    };
}

pub(crate) fn lzma_options(
    options: &crate::common::Compress_Options,
) -> xz_codec::lzma::io::Compress_Options {
    let buffer = if options.chunk_size > 0 { None } else { None };
    return xz_codec::lzma::io::Compress_Options {
        max_output_size: options.max_output_size,
        max_memory: options.max_memory,
        chunk_size: options.chunk_size,
        buffer,
        progress: None,
        progress_interval: options.progress_interval,
    };
}

/// Converts an integer deflate level.
pub(crate) fn deflate_level(level: i32) -> deflate_codec::Deflate_Level {
    return deflate_codec::deflate_level_from_i32(level);
}

/// Converts an integer bzip2 level.
pub(crate) fn bzip2_level(level: i32) -> bzip2_codec::Level {
    if level < 1 {
        return bzip2_codec::Level::Level_1;
    }
    if level > 9 {
        return bzip2_codec::Level::Level_9;
    }
    return bzip2_codec::Level(level);
}

/// Converts an integer LZMA/xz level.
pub(crate) fn lzma_level(level: i32) -> xz_codec::lzma::common::Level {
    return match level {
        0 => xz_codec::lzma::common::Level::Level_0,
        1 => xz_codec::lzma::common::Level::Level_1,
        2 => xz_codec::lzma::common::Level::Level_2,
        3 => xz_codec::lzma::common::Level::Level_3,
        4 => xz_codec::lzma::common::Level::Level_4,
        5 => xz_codec::lzma::common::Level::Level_5,
        6 => xz_codec::lzma::common::Level::Level_6,
        7 => xz_codec::lzma::common::Level::Level_7,
        8 => xz_codec::lzma::common::Level::Level_8,
        _ => xz_codec::lzma::common::Level::Level_9,
    };
}

/// Converts an integer PPMd level.
pub(crate) fn ppmd_level(level: i32) -> ppmd_codec::Level {
    return match level {
        0 => ppmd_codec::Level::Level_0,
        1 => ppmd_codec::Level::Level_1,
        2 => ppmd_codec::Level::Level_2,
        3 => ppmd_codec::Level::Level_3,
        4 => ppmd_codec::Level::Level_4,
        5 => ppmd_codec::Level::Level_5,
        6 => ppmd_codec::Level::Level_6,
        7 => ppmd_codec::Level::Level_7,
        8 => ppmd_codec::Level::Level_8,
        _ => ppmd_codec::Level::Level_9,
    };
}

/// Converts an integer xz level.
pub(crate) fn xz_level(level: i32) -> xz_codec::common::Level {
    return match level {
        0 => xz_codec::common::Level::Level_0,
        1 => xz_codec::common::Level::Level_1,
        2 => xz_codec::common::Level::Level_2,
        3 => xz_codec::common::Level::Level_3,
        4 => xz_codec::common::Level::Level_4,
        5 => xz_codec::common::Level::Level_5,
        6 => xz_codec::common::Level::Level_6,
        7 => xz_codec::common::Level::Level_7,
        8 => xz_codec::common::Level::Level_8,
        _ => xz_codec::common::Level::Level_9,
    };
}

/// Compresses one shot with Deflate or Deflate64.
pub(crate) fn compress_deflate(
    input: &[u8],
    level: i32,
    deflate64: bool,
    options: &crate::common::Compress_Options,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    let opts = deflate_options(options);
    let result = if deflate64 {
        deflate_codec::compress_raw64_to_dynamic(
            out,
            input,
            deflate_level(level),
            opts,
            deflate_codec::Strategy::Default,
        )
    } else {
        deflate_codec::compress_raw_to_dynamic(
            out,
            input,
            deflate_level(level),
            opts,
            deflate_codec::Strategy::Default,
        )
    };
    match result {
        Ok(()) => return Ok(()),
        Err(err) => return Err(map_deflate_error(err)),
    }
}

/// Compresses one shot with BZip2.
pub(crate) fn compress_bzip2(
    input: &[u8],
    level: i32,
    options: &crate::common::Compress_Options,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    let opts = bzip2_options(options);
    match bzip2_codec::compress_to_dynamic(out, input, bzip2_level(level), opts) {
        Ok(()) => return Ok(()),
        Err(err) => return Err(map_bzip2_error(err)),
    }
}

/// Compresses one shot with LZMA, returning its five properties bytes.
pub(crate) fn compress_lzma(
    input: &[u8],
    level: i32,
    options: &crate::common::Compress_Options,
    out: &mut Vec<u8>,
) -> Result<[u8; 5], Error> {
    let mut lzma_opts = xz_codec::lzma::common::level_options(lzma_level(level));
    lzma_opts.end_marker = true;
    let props = match xz_codec::lzma::compress::compress_raw_to_dynamic(
        out,
        input,
        lzma_opts,
        lzma_options(options),
    ) {
        Ok(props) => props,
        Err(err) => return Err(map_lzma_error(err)),
    };
    return Ok(xz_codec::lzma::common::encode_properties(props));
}

/// Compresses one shot with XZ.
pub(crate) fn compress_xz(
    input: &[u8],
    level: i32,
    options: &crate::common::Compress_Options,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    match xz_codec::compress::compress_to_dynamic(
        out,
        input,
        xz_level(level),
        xz_codec::common::Options::default(),
        lzma_options(options),
    ) {
        Ok(()) => return Ok(()),
        Err(err) => return Err(map_lzma_error(err)),
    }
}

/// Compresses one shot with PPMd variant I, returning its two properties bytes.
pub(crate) fn compress_ppmd(
    input: &[u8],
    level: i32,
    options: &crate::common::Compress_Options,
    out: &mut Vec<u8>,
) -> Result<[u8; 2], Error> {
    let props = ppmd_codec::level_properties(
        ppmd_codec::Variant::I,
        ppmd_level(level),
        input.len() as isize,
    );
    let encoded = match ppmd_codec::encode_properties_zip(props) {
        Ok(v) => v,
        Err(err) => return Err(map_ppmd_error(err)),
    };
    match ppmd_codec::compress_to_dynamic(out, input, props, true, ppmd_options(options)) {
        Ok(()) => return Ok(encoded),
        Err(err) => return Err(map_ppmd_error(err)),
    }
}

/// Decodes raw Deflate or Deflate64 into `sink`.
pub(crate) fn decompress_deflate(
    input: &[u8],
    deflate64: bool,
    expected: i64,
    options: &crate::common::Compress_Options,
    sink: &mut dyn Decode_Sink,
) -> Result<usize, Error> {
    let mut out = Decode_Out { sink, error: None };
    let context = deflate_codec::compress::init_context_from_slice(input);
    let opts = deflate_options(options);
    let result = if deflate64 {
        deflate_codec::decompress_raw64_to_writer_unread(
            &mut out,
            context,
            clamp_isize(expected),
            opts,
        )
    } else {
        deflate_codec::decompress_raw_to_writer_unread(
            &mut out,
            context,
            clamp_isize(expected),
            opts,
        )
    };
    match out.error {
        Some(err) => return Err(err),
        None => {}
    }
    match result {
        Ok(n) => return Ok(n),
        Err(err) => return Err(map_deflate_error(err)),
    }
}

/// Decodes BZip2 into `sink`.
pub(crate) fn decompress_bzip2(
    input: &[u8],
    expected: i64,
    options: &crate::common::Compress_Options,
    sink: &mut dyn Decode_Sink,
) -> Result<usize, Error> {
    let mut out = Decode_Out { sink, error: None };
    let context = bzip2_codec::init_context_from_slice(input);
    let result = bzip2_codec::decompress_to_writer(
        &mut out,
        context,
        clamp_isize(expected),
        bzip2_options(options),
    );
    match out.error {
        Some(err) => return Err(err),
        None => {}
    }
    match result {
        Ok(n) => return Ok(n),
        Err(err) => return Err(map_bzip2_error(err)),
    }
}

/// Decodes PPMd variant I into `sink`; `input` excludes the two properties bytes.
pub(crate) fn decompress_ppmd(
    input: &[u8],
    props: ppmd_codec::Properties,
    expected: i64,
    options: &crate::common::Compress_Options,
    sink: &mut dyn Decode_Sink,
) -> Result<usize, Error> {
    let mut out = Decode_Out { sink, error: None };
    let mut context = ppmd_codec::init_context_from_slice(input);
    let result = ppmd_codec::decompress_to_writer(
        &mut out,
        &mut context,
        props,
        clamp_isize(expected),
        ppmd_options(options),
    );
    match out.error {
        Some(err) => return Err(err),
        None => {}
    }
    match result {
        Ok(()) => return Ok(context.unread_len()),
        Err(err) => return Err(map_ppmd_error(err)),
    }
}

/// Decodes raw LZMA into `sink`; `input` excludes the 4-byte header and properties.
pub(crate) fn decompress_lzma(
    input: &[u8],
    props: xz_codec::lzma::common::Properties,
    expected: i64,
    options: &crate::common::Compress_Options,
    sink: &mut dyn Decode_Sink,
) -> Result<usize, Error> {
    let mut out = Decode_Out { sink, error: None };
    let context = xz_codec::lzma::io::Context::init_context_from_slice(input);
    let result = xz_codec::lzma::stream::decompress_raw_to_writer_unread(
        &mut out,
        context,
        props,
        expected,
        lzma_options(options),
    );
    match out.error {
        Some(err) => return Err(err),
        None => {}
    }
    match result {
        Ok(n) => return Ok(n),
        Err(err) => return Err(map_lzma_error(err)),
    }
}

/// Decodes XZ into `sink`.
pub(crate) fn decompress_xz(
    input: &[u8],
    expected: i64,
    options: &crate::common::Compress_Options,
    sink: &mut dyn Decode_Sink,
) -> Result<usize, Error> {
    let mut out = Decode_Out { sink, error: None };
    let context = xz_codec::lzma::io::Context::init_context_from_slice(input);
    let result = xz_codec::stream::decompress_to_writer_unread(
        &mut out,
        context,
        xz_codec::common::Decode_Flags::default(),
        expected,
        lzma_options(options),
    );
    match out.error {
        Some(err) => return Err(err),
        None => {}
    }
    match result {
        Ok(n) => return Ok(n),
        Err(err) => return Err(map_lzma_error(err)),
    }
}

/// Result of applying the legacy PKZIP decoders.
pub(crate) enum Legacy_Method {
    /// Shrink (method 1).
    Shrink,
    /// Reduce (methods 2-5), with factor 1-4.
    Reduce(i32),
    /// Implode (method 6), with options.
    Implode(legacy::Implode_Options),
}

/// Decodes a legacy PKZIP member into `sink`.
pub(crate) fn decompress_legacy(
    input: &[u8],
    method: Legacy_Method,
    expected: i64,
    options: &crate::common::Compress_Options,
    sink: &mut dyn Decode_Sink,
) -> Result<usize, Error> {
    let mut out = Decode_Out { sink, error: None };
    let mut context = legacy::init_context_from_slice(input);
    let opts = legacy_options(options);
    let result = match method {
        Legacy_Method::Shrink => {
            legacy::stream::unshrink_to_writer(&mut out, &mut context, clamp_isize(expected), opts)
        }
        Legacy_Method::Reduce(factor) => legacy::stream::expand_to_writer(
            &mut out,
            &mut context,
            factor as isize,
            clamp_isize(expected),
            opts,
        ),
        Legacy_Method::Implode(implode_options) => legacy::stream::explode_to_writer(
            &mut out,
            &mut context,
            implode_options,
            clamp_isize(expected),
            opts,
        ),
    };
    match out.error {
        Some(err) => return Err(err),
        None => {}
    }
    match result {
        Ok(()) => return Ok(context.unread_len()),
        Err(err) => return Err(map_legacy_error(err)),
    }
}
