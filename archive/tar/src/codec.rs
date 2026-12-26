//! Adapters to the inlined compression codecs and streaming decoders.

use crate::bzip2_codec;
use crate::common::{Compress_Options, Method};
use crate::deflate_codec;
use crate::error::{
    compress_error, compress_general, Compress_Error, Compress_General_Error, Error,
};
use crate::io::{Seek_From, Stream, Stream_Mode, Stream_Mode_Set};
use crate::lz4_codec;
use crate::xz_codec;
use std::cell::RefCell;
use std::rc::Rc;

/// Shared input state for plain and compressed tar readers.
pub(crate) struct Shared_Input {
    pub data: Option<Vec<u8>>,
    pub pos: usize,
    pub stream: Option<Box<dyn Stream>>,
    pub prefix: Vec<u8>,
    pub prefix_pos: usize,
    pub size: i64,
    pub input_start: i64,
}

impl Shared_Input {
    /// Creates a memory-backed input.
    pub fn from_bytes(data: Vec<u8>) -> Shared_Input {
        let size = data.len() as i64;
        return Shared_Input {
            data: Some(data),
            pos: 0,
            stream: None,
            prefix: Vec::new(),
            prefix_pos: 0,
            size,
            input_start: 0,
        };
    }

    /// Creates a stream-backed input with an already-read prefix.
    pub fn from_stream(
        stream: Box<dyn Stream>,
        prefix: Vec<u8>,
        start: i64,
        size: i64,
    ) -> Shared_Input {
        return Shared_Input {
            data: None,
            pos: 0,
            stream: Some(stream),
            prefix,
            prefix_pos: 0,
            size,
            input_start: start,
        };
    }

    /// Reads up to `p.len()` bytes.
    pub fn read(&mut self, p: &mut [u8]) -> (usize, crate::error::Io_Error) {
        if p.is_empty() {
            return (0, crate::error::Io_Error::None);
        }
        if self.prefix_pos < self.prefix.len() {
            let mut n = self.prefix.len() - self.prefix_pos;
            if n > p.len() {
                n = p.len();
            }
            p[..n].copy_from_slice(&self.prefix[self.prefix_pos..self.prefix_pos + n]);
            self.prefix_pos += n;
            return (n, crate::error::Io_Error::None);
        }
        if let Some(data) = &self.data {
            if self.pos >= data.len() {
                return (0, crate::error::Io_Error::EOF);
            }
            let mut n = data.len() - self.pos;
            if n > p.len() {
                n = p.len();
            }
            p[..n].copy_from_slice(&data[self.pos..self.pos + n]);
            self.pos += n;
            return (n, crate::error::Io_Error::None);
        }
        match self.stream.as_mut() {
            Some(s) => return s.read(p),
            None => return (0, crate::error::Io_Error::EOF),
        }
    }

    /// Seeks the underlying input, when supported.
    pub fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, crate::error::Io_Error) {
        if let Some(data) = &self.data {
            let base = match whence {
                Seek_From::Start => 0,
                Seek_From::Current => self.pos as i64,
                Seek_From::End => data.len() as i64,
            };
            let target = base + offset;
            if target < 0 {
                return (0, crate::error::Io_Error::Invalid_Offset);
            }
            self.pos = target as usize;
            self.prefix_pos = self.prefix.len();
            return (target, crate::error::Io_Error::None);
        }
        match self.stream.as_mut() {
            Some(s) => {
                let res = s.seek(offset, whence);
                if res.1 == crate::error::Io_Error::None {
                    self.prefix_pos = self.prefix.len();
                }
                return res;
            }
            None => return (0, crate::error::Io_Error::Unsupported),
        }
    }

    /// Returns the total input size if known.
    pub fn size(&mut self) -> (i64, crate::error::Io_Error) {
        if self.size >= 0 {
            return (self.size, crate::error::Io_Error::None);
        }
        match self.stream.as_mut() {
            Some(s) => return s.size(),
            None => return (0, crate::error::Io_Error::Unsupported),
        }
    }
}

/// A cloneable adapter implementing every codec input trait.
#[derive(Clone)]
pub(crate) struct Shared_Reader {
    pub shared: Rc<RefCell<Shared_Input>>,
}

impl Shared_Reader {
    fn read_shared(&mut self, p: &mut [u8]) -> Result<usize, crate::error::Io_Error> {
        let mut guard = match self.shared.try_borrow_mut() {
            Ok(g) => g,
            Err(_) => return Err(crate::error::Io_Error::Unknown),
        };
        let res = guard.read(p);
        if res.1 != crate::error::Io_Error::None {
            return Err(res.1);
        }
        return Ok(res.0);
    }
}

impl deflate_codec::Stream for Shared_Reader {
    fn read(&mut self, p: &mut [u8]) -> (usize, deflate_codec::IoError) {
        match self.read_shared(p) {
            Ok(n) => return (n, deflate_codec::IoError::None),
            Err(e) => return (0, map_io_to_deflate(e)),
        }
    }
    fn write(&mut self, _p: &[u8]) -> (usize, deflate_codec::IoError) {
        return (0, deflate_codec::IoError::Unsupported);
    }
    fn seek(&mut self, _o: i64, _w: deflate_codec::Seek_From) -> (i64, deflate_codec::IoError) {
        return (0, deflate_codec::IoError::Unsupported);
    }
    fn size(&mut self) -> (i64, deflate_codec::IoError) {
        return (0, deflate_codec::IoError::Unsupported);
    }
    fn query(&mut self) -> deflate_codec::Stream_Mode_Set {
        let mut set = deflate_codec::Stream_Mode_Set(0);
        set.insert(deflate_codec::Stream_Mode::Read);
        set.insert(deflate_codec::Stream_Mode::Query);
        return set;
    }
}

impl bzip2_codec::Read_Stream for Shared_Reader {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, bzip2_codec::IO_Error> {
        match self.read_shared(p) {
            Ok(n) => return Ok(n),
            Err(e) => return Err(map_io_to_bzip2(e)),
        }
    }
    fn seek(&mut self, _o: i64, _w: bzip2_codec::Seek_From) -> Result<i64, bzip2_codec::IO_Error> {
        return Err(bzip2_codec::IO_Error::Unsupported);
    }
    fn size(&mut self) -> Result<i64, bzip2_codec::IO_Error> {
        return Err(bzip2_codec::IO_Error::Unsupported);
    }
}

impl lz4_codec::Read_Stream for Shared_Reader {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, lz4_codec::IO_Error> {
        match self.read_shared(p) {
            Ok(n) => return Ok(n),
            Err(e) => return Err(map_io_to_lz4(e)),
        }
    }
    fn seek(&mut self, _o: i64, _w: lz4_codec::Seek_From) -> Result<i64, lz4_codec::IO_Error> {
        return Err(lz4_codec::IO_Error::Unsupported);
    }
    fn size(&mut self) -> Result<i64, lz4_codec::IO_Error> {
        return Err(lz4_codec::IO_Error::Unsupported);
    }
}

impl xz_codec::lzma::io::Input_Stream for Shared_Reader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, xz_codec::lzma::errors::Io_Error> {
        match self.read_shared(buf) {
            Ok(n) => return Ok(n),
            Err(e) => return Err(map_io_to_lzma(e)),
        }
    }
    fn seek(
        &mut self,
        _offset: i64,
        _whence: xz_codec::lzma::io::Seek_From,
    ) -> Result<i64, xz_codec::lzma::errors::Io_Error> {
        return Err(xz_codec::lzma::errors::Io_Error::Unsupported);
    }
    fn size(&mut self) -> Result<i64, xz_codec::lzma::errors::Io_Error> {
        let mut guard = match self.shared.try_borrow_mut() {
            Ok(g) => g,
            Err(_) => return Err(xz_codec::lzma::errors::Io_Error::Unknown),
        };
        let res = guard.size();
        if res.1 != crate::error::Io_Error::None {
            return Err(map_io_to_lzma(res.1));
        }
        return Ok(res.0);
    }
}

fn map_io_to_deflate(e: crate::error::Io_Error) -> deflate_codec::IoError {
    return match e {
        crate::error::Io_Error::EOF => deflate_codec::IoError::EOF,
        crate::error::Io_Error::Unexpected_EOF => deflate_codec::IoError::Unexpected_EOF,
        crate::error::Io_Error::No_Progress => deflate_codec::IoError::No_Progress,
        crate::error::Io_Error::Buffer_Full => deflate_codec::IoError::Buffer_Full,
        crate::error::Io_Error::Short_Buffer => deflate_codec::IoError::Short_Buffer,
        crate::error::Io_Error::Short_Write => deflate_codec::IoError::Short_Write,
        crate::error::Io_Error::Unsupported => deflate_codec::IoError::Unsupported,
        crate::error::Io_Error::Closed => deflate_codec::IoError::Closed,
        _ => deflate_codec::IoError::Unknown,
    };
}

fn map_io_to_bzip2(e: crate::error::Io_Error) -> bzip2_codec::IO_Error {
    return match e {
        crate::error::Io_Error::EOF => bzip2_codec::IO_Error::EOF,
        crate::error::Io_Error::Unexpected_EOF => bzip2_codec::IO_Error::Unexpected_EOF,
        crate::error::Io_Error::No_Progress => bzip2_codec::IO_Error::No_Progress,
        crate::error::Io_Error::Buffer_Full => bzip2_codec::IO_Error::Buffer_Full,
        crate::error::Io_Error::Short_Buffer => bzip2_codec::IO_Error::Short_Buffer,
        crate::error::Io_Error::Unsupported => bzip2_codec::IO_Error::Unsupported,
        _ => bzip2_codec::IO_Error::Unknown,
    };
}

fn map_io_to_lz4(e: crate::error::Io_Error) -> lz4_codec::IO_Error {
    return match e {
        crate::error::Io_Error::EOF => lz4_codec::IO_Error::EOF,
        crate::error::Io_Error::Unexpected_EOF => lz4_codec::IO_Error::Unexpected_EOF,
        crate::error::Io_Error::No_Progress => lz4_codec::IO_Error::No_Progress,
        crate::error::Io_Error::Buffer_Full => lz4_codec::IO_Error::Buffer_Full,
        crate::error::Io_Error::Short_Buffer => lz4_codec::IO_Error::Short_Buffer,
        crate::error::Io_Error::Unsupported => lz4_codec::IO_Error::Unsupported,
        _ => lz4_codec::IO_Error::Unknown,
    };
}

fn map_io_to_lzma(e: crate::error::Io_Error) -> xz_codec::lzma::errors::Io_Error {
    return match e {
        crate::error::Io_Error::EOF => xz_codec::lzma::errors::Io_Error::EOF,
        crate::error::Io_Error::Unexpected_EOF => xz_codec::lzma::errors::Io_Error::Unexpected_EOF,
        crate::error::Io_Error::No_Progress => xz_codec::lzma::errors::Io_Error::No_Progress,
        crate::error::Io_Error::Buffer_Full => xz_codec::lzma::errors::Io_Error::Buffer_Full,
        crate::error::Io_Error::Short_Buffer => xz_codec::lzma::errors::Io_Error::Short_Buffer,
        crate::error::Io_Error::Short_Write => xz_codec::lzma::errors::Io_Error::Short_Write,
        crate::error::Io_Error::Unsupported => xz_codec::lzma::errors::Io_Error::Unsupported,
        crate::error::Io_Error::Closed => xz_codec::lzma::errors::Io_Error::Closed,
        _ => xz_codec::lzma::errors::Io_Error::Unknown,
    };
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

fn map_lz4_general(e: lz4_codec::General_Error) -> Compress_General_Error {
    return match e {
        lz4_codec::General_Error::File_Not_Found => Compress_General_Error::File_Not_Found,
        lz4_codec::General_Error::Cannot_Open_File => Compress_General_Error::Cannot_Open_File,
        lz4_codec::General_Error::File_Too_Short => Compress_General_Error::File_Too_Short,
        lz4_codec::General_Error::Stream_Too_Short => Compress_General_Error::Stream_Too_Short,
        lz4_codec::General_Error::Output_Too_Short => Compress_General_Error::Output_Too_Short,
        lz4_codec::General_Error::Size_Mismatch => Compress_General_Error::Size_Mismatch,
        lz4_codec::General_Error::Unknown_Compression_Method => {
            Compress_General_Error::Unknown_Compression_Method
        }
        lz4_codec::General_Error::Checksum_Failed => Compress_General_Error::Checksum_Failed,
        lz4_codec::General_Error::Incompatible_Options => {
            Compress_General_Error::Incompatible_Options
        }
        lz4_codec::General_Error::Unimplemented => Compress_General_Error::Unimplemented,
        lz4_codec::General_Error::Canceled => Compress_General_Error::Canceled,
        lz4_codec::General_Error::Allocation_Failed => Compress_General_Error::Allocation_Failed,
        lz4_codec::General_Error::Memory_Limit_Exceeded => {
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

fn map_deflate_error(err: deflate_codec::Error) -> Error {
    return match err {
        deflate_codec::Error::General(e) => {
            compress_error(compress_general(map_deflate_general(e)))
        }
        deflate_codec::Error::Io(e) => Error::Io(match e {
            deflate_codec::IoError::EOF => crate::error::Io_Error::EOF,
            deflate_codec::IoError::Unexpected_EOF => crate::error::Io_Error::Unexpected_EOF,
            deflate_codec::IoError::No_Progress => crate::error::Io_Error::No_Progress,
            _ => crate::error::Io_Error::Unknown,
        }),
        _ => Error::Compress(Compress_Error::Codec),
    };
}

fn map_bzip2_error(err: bzip2_codec::Error) -> Error {
    return match err {
        bzip2_codec::Error::General(e) => compress_error(compress_general(map_bzip2_general(e))),
        bzip2_codec::Error::IO(e) => Error::Io(match e {
            bzip2_codec::IO_Error::EOF => crate::error::Io_Error::EOF,
            bzip2_codec::IO_Error::Unexpected_EOF => crate::error::Io_Error::Unexpected_EOF,
            bzip2_codec::IO_Error::No_Progress => crate::error::Io_Error::No_Progress,
            _ => crate::error::Io_Error::Unknown,
        }),
        _ => Error::Compress(Compress_Error::Codec),
    };
}

fn map_lz4_error(err: lz4_codec::Error) -> Error {
    return match err {
        lz4_codec::Error::General(e) => compress_error(compress_general(map_lz4_general(e))),
        lz4_codec::Error::IO(e) => Error::Io(match e {
            lz4_codec::IO_Error::EOF => crate::error::Io_Error::EOF,
            lz4_codec::IO_Error::Unexpected_EOF => crate::error::Io_Error::Unexpected_EOF,
            lz4_codec::IO_Error::No_Progress => crate::error::Io_Error::No_Progress,
            _ => crate::error::Io_Error::Unknown,
        }),
        _ => Error::Compress(Compress_Error::Codec),
    };
}

fn map_lzma_error(err: xz_codec::lzma::errors::Error) -> Error {
    return match err {
        xz_codec::lzma::errors::Error::General(e) => {
            compress_error(compress_general(map_lzma_general(e)))
        }
        xz_codec::lzma::errors::Error::Io(e) => Error::Io(match e {
            xz_codec::lzma::errors::Io_Error::EOF => crate::error::Io_Error::EOF,
            xz_codec::lzma::errors::Io_Error::Unexpected_EOF => {
                crate::error::Io_Error::Unexpected_EOF
            }
            xz_codec::lzma::errors::Io_Error::No_Progress => crate::error::Io_Error::No_Progress,
            _ => crate::error::Io_Error::Unknown,
        }),
        _ => Error::Compress(Compress_Error::Codec),
    };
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

pub(crate) fn lz4_options(
    options: &crate::common::Compress_Options,
) -> lz4_codec::Options<'static> {
    return lz4_codec::Options {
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
    return xz_codec::lzma::io::Compress_Options {
        max_output_size: options.max_output_size,
        max_memory: options.max_memory,
        chunk_size: options.chunk_size,
        buffer: None,
        progress: None,
        progress_interval: options.progress_interval,
    };
}

pub(crate) fn deflate_level(level: i32) -> deflate_codec::Deflate_Level {
    return deflate_codec::deflate_level_from_i32(level);
}

pub(crate) fn bzip2_level(level: i32) -> bzip2_codec::Level {
    if level < 1 {
        return bzip2_codec::Level::Level_1;
    }
    if level > 9 {
        return bzip2_codec::Level::Level_9;
    }
    return bzip2_codec::Level(level);
}

pub(crate) fn lz4_level(level: i32) -> lz4_codec::Level {
    return lz4_codec::level_from_i32(level);
}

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

/// A persistent streaming decoder for a compressed tar archive.
pub(crate) enum Tar_Decoder {
    Deflate(deflate_codec::inflate::Reader<'static>),
    Bzip2(bzip2_codec::decompress::Reader<'static, 'static>),
    Lz4(lz4_codec::decompress::Frame_Reader<'static, 'static, 'static>),
    Lzma(xz_codec::lzma::stream::Reader),
    Xz(xz_codec::stream::Reader),
}

impl Tar_Decoder {
    /// Creates a decoder for `method` reading from `shared`.
    pub fn new(
        method: Method,
        shared: Rc<RefCell<Shared_Input>>,
        options: &Compress_Options,
    ) -> Result<Tar_Decoder, Error> {
        let reader = Shared_Reader { shared };
        return match method {
            Method::Deflate => {
                let ctx =
                    deflate_codec::compress::init_context_from_stream(Box::new(reader), Vec::new());
                let r = deflate_codec::inflate::reader_init(
                    ctx,
                    deflate_codec::Format::Gzip,
                    -1,
                    deflate_options(options),
                );
                match r {
                    Ok(reader) => Ok(Tar_Decoder::Deflate(reader)),
                    Err(err) => Err(map_deflate_error(err)),
                }
            }
            Method::BZip2 => {
                let ctx = bzip2_codec::init_context_from_owned_stream(Box::new(reader));
                let mut r: bzip2_codec::decompress::Reader<'static, 'static> =
                    bzip2_codec::decompress::Reader::default();
                let opts: bzip2_codec::Options<'static> = bzip2_options(options);
                match bzip2_codec::decompress::reader_init(&mut r, ctx, -1, opts) {
                    Ok(()) => Ok(Tar_Decoder::Bzip2(r)),
                    Err(err) => Err(map_bzip2_error(err)),
                }
            }
            Method::LZ4 => {
                let ctx = lz4_codec::init_context_from_owned_stream(Box::new(reader));
                let mut r: lz4_codec::decompress::Frame_Reader<'static, 'static, 'static> =
                    lz4_codec::decompress::Frame_Reader::default();
                let opts: lz4_codec::Options<'static> = lz4_options(options);
                match lz4_codec::decompress::frame_reader_init(&mut r, ctx, -1, opts, &[]) {
                    Ok(()) => Ok(Tar_Decoder::Lz4(r)),
                    Err(err) => Err(map_lz4_error(err)),
                }
            }
            Method::LZMA => {
                let ctx = xz_codec::lzma::io::Context::init_context_from_stream(Box::new(reader));
                let mut r = xz_codec::lzma::stream::Reader::default();
                match xz_codec::lzma::stream::reader_init(&mut r, ctx, -1, lzma_options(options)) {
                    Ok(()) => Ok(Tar_Decoder::Lzma(r)),
                    Err(err) => Err(map_lzma_error(err)),
                }
            }
            Method::Lzip => {
                let ctx = xz_codec::lzma::io::Context::init_context_from_stream(Box::new(reader));
                let mut r = xz_codec::lzma::stream::Reader::default();
                match xz_codec::lzma::stream::reader_init_lzip(
                    &mut r,
                    ctx,
                    -1,
                    lzma_options(options),
                ) {
                    Ok(()) => Ok(Tar_Decoder::Lzma(r)),
                    Err(err) => Err(map_lzma_error(err)),
                }
            }
            Method::XZ => {
                let ctx = xz_codec::lzma::io::Context::init_context_from_stream(Box::new(reader));
                let mut r = xz_codec::stream::Reader::default();
                match xz_codec::stream::reader_init(
                    &mut r,
                    ctx,
                    xz_codec::common::Decode_Flags::default(),
                    -1,
                    lzma_options(options),
                ) {
                    Ok(()) => Ok(Tar_Decoder::Xz(r)),
                    Err(err) => Err(map_lzma_error(err)),
                }
            }
            _ => Err(Error::General(
                crate::error::General_Error::Unsupported_Method,
            )),
        };
    }

    /// Reads decompressed bytes.
    pub fn read(&mut self, p: &mut [u8]) -> Result<usize, Error> {
        match self {
            Tar_Decoder::Deflate(r) => {
                let res = deflate_codec::inflate::reader_read(r, p);
                if res.0 > 0 {
                    return Ok(res.0);
                }
                match res.1 {
                    None => return Ok(0),
                    Some(err) => return Err(map_deflate_error(err)),
                }
            }
            Tar_Decoder::Bzip2(r) => {
                return match bzip2_codec::decompress::reader_read(r, p) {
                    Ok(n) => Ok(n),
                    Err(err) => Err(map_bzip2_error(err)),
                };
            }
            Tar_Decoder::Lz4(r) => {
                return match lz4_codec::decompress::frame_reader_read(r, p) {
                    Ok(n) => Ok(n),
                    Err(err) => Err(map_lz4_error(err)),
                };
            }
            Tar_Decoder::Lzma(r) => {
                return match xz_codec::lzma::stream::reader_read(r, p) {
                    Ok(n) => Ok(n),
                    Err(err) => Err(map_lzma_error(err)),
                };
            }
            Tar_Decoder::Xz(r) => {
                return match xz_codec::stream::reader_read(r, p) {
                    Ok(n) => Ok(n),
                    Err(err) => Err(map_lzma_error(err)),
                };
            }
        }
    }

    /// Releases decoder state.
    pub fn destroy(&mut self) {
        match self {
            Tar_Decoder::Deflate(r) => deflate_codec::inflate::reader_destroy(r),
            Tar_Decoder::Bzip2(r) => bzip2_codec::decompress::reader_destroy(r),
            Tar_Decoder::Lz4(r) => lz4_codec::decompress::frame_reader_destroy(r),
            Tar_Decoder::Lzma(r) => xz_codec::lzma::stream::reader_destroy(r),
            Tar_Decoder::Xz(r) => xz_codec::stream::reader_destroy(r),
        }
        return;
    }
}

struct Null_Out;

impl deflate_codec::Stream for Null_Out {
    fn read(&mut self, _p: &mut [u8]) -> (usize, deflate_codec::IoError) {
        return (0, deflate_codec::IoError::Unsupported);
    }
    fn write(&mut self, p: &[u8]) -> (usize, deflate_codec::IoError) {
        return (p.len(), deflate_codec::IoError::None);
    }
    fn seek(&mut self, _o: i64, _w: deflate_codec::Seek_From) -> (i64, deflate_codec::IoError) {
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

impl bzip2_codec::Write_Stream for Null_Out {
    fn write(&mut self, data: &[u8]) -> Result<usize, bzip2_codec::IO_Error> {
        return Ok(data.len());
    }
}

impl lz4_codec::Write_Stream for Null_Out {
    fn write(&mut self, data: &[u8]) -> Result<usize, lz4_codec::IO_Error> {
        return Ok(data.len());
    }
}

impl xz_codec::lzma::io::Output_Stream for Null_Out {
    fn write(&mut self, data: &[u8]) -> Result<usize, xz_codec::lzma::errors::Io_Error> {
        return Ok(data.len());
    }
}

/// Validates encoder options by initializing and destroying a real writer.
pub(crate) fn validate_writer(
    method: Method,
    level: i32,
    options: &Compress_Options,
) -> Result<(), Error> {
    match method {
        Method::Unknown | Method::Store => return Ok(()),
        Method::Deflate => {
            let mut sink = Null_Out;
            let w = deflate_codec::writer_init(
                &mut sink,
                deflate_codec::Format::Gzip,
                deflate_level(level),
                deflate_options(options),
                deflate_codec::Strategy::Default,
            );
            match w {
                Ok(mut writer) => {
                    deflate_codec::writer_destroy(&mut writer);
                    return Ok(());
                }
                Err(err) => return Err(map_deflate_error(err)),
            }
        }
        Method::BZip2 => {
            let mut sink = Null_Out;
            let mut writer = bzip2_codec::Writer::default();
            let res = bzip2_codec::writer_init(
                &mut writer,
                &mut sink,
                bzip2_level(level),
                bzip2_options(options),
            );
            bzip2_codec::writer_destroy(&mut writer);
            match res {
                Ok(()) => return Ok(()),
                Err(err) => return Err(map_bzip2_error(err)),
            }
        }
        Method::LZ4 => {
            let mut sink = Null_Out;
            let mut writer = lz4_codec::Frame_Writer::default();
            let opts = lz4_codec::Frame_Options {
                flags: lz4_codec::DEFAULT_FRAME_FLAGS,
                ..lz4_codec::Frame_Options::default()
            };
            let res = lz4_codec::frame_writer_init(
                &mut writer,
                &mut sink,
                lz4_level(level),
                opts,
                -1,
                lz4_options(options),
                &[],
            );
            lz4_codec::frame_writer_destroy(&mut writer);
            match res {
                Ok(()) => return Ok(()),
                Err(err) => return Err(map_lz4_error(err)),
            }
        }
        Method::LZMA | Method::Lzip => {
            let mut sink = Null_Out;
            if method == Method::LZMA {
                let mut writer = xz_codec::lzma::stream::Writer::default();
                let res = xz_codec::lzma::stream::writer_init(
                    &mut writer,
                    &mut sink,
                    lzma_level(level),
                    -1,
                    lzma_options(options),
                );
                xz_codec::lzma::stream::writer_destroy(&mut writer);
                match res {
                    Ok(()) => return Ok(()),
                    Err(err) => return Err(map_lzma_error(err)),
                }
            } else {
                let mut writer = xz_codec::lzma::stream::Writer::default();
                let res = xz_codec::lzma::stream::writer_init_lzip(
                    &mut writer,
                    &mut sink,
                    lzma_level(level),
                    -1,
                    lzma_options(options),
                );
                xz_codec::lzma::stream::writer_destroy(&mut writer);
                match res {
                    Ok(()) => return Ok(()),
                    Err(err) => return Err(map_lzma_error(err)),
                }
            }
        }
        Method::XZ => {
            let mut sink = Null_Out;
            let mut writer = xz_codec::stream::Writer::default();
            let res = xz_codec::stream::writer_init(
                &mut writer,
                &mut sink,
                xz_level(level),
                xz_codec::common::Options::default(),
                lzma_options(options),
            );
            xz_codec::stream::writer_destroy(&mut writer);
            match res {
                Ok(()) => return Ok(()),
                Err(err) => return Err(map_lzma_error(err)),
            }
        }
        _ => {
            return Err(Error::General(
                crate::error::General_Error::Unsupported_Method,
            ))
        }
    }
}

/// Compresses uncompressed tar bytes for the chosen archive compression.
pub(crate) fn compress_tar(
    method: Method,
    input: &[u8],
    level: i32,
    options: &Compress_Options,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    match method {
        Method::Unknown | Method::Store => {
            out.clear();
            out.extend_from_slice(input);
            return Ok(());
        }
        Method::Deflate => {
            match deflate_codec::compress_gzip_to_dynamic(
                out,
                input,
                deflate_level(level),
                deflate_options(options),
                deflate_codec::Strategy::Default,
            ) {
                Ok(()) => Ok(()),
                Err(err) => Err(map_deflate_error(err)),
            }
        }
        Method::BZip2 => match bzip2_codec::compress_to_dynamic(
            out,
            input,
            bzip2_level(level),
            bzip2_options(options),
        ) {
            Ok(()) => Ok(()),
            Err(err) => Err(map_bzip2_error(err)),
        },
        Method::LZ4 => {
            let frame_options = lz4_codec::Frame_Options {
                flags: lz4_codec::DEFAULT_FRAME_FLAGS,
                ..lz4_codec::Frame_Options::default()
            };
            match lz4_codec::compress_frame_to_dynamic(
                out,
                input,
                lz4_level(level),
                frame_options,
                lz4_options(options),
                &[],
            ) {
                Ok(()) => Ok(()),
                Err(err) => Err(map_lz4_error(err)),
            }
        }
        Method::LZMA => match xz_codec::lzma::compress::compress_to_dynamic(
            out,
            input,
            lzma_level(level),
            lzma_options(options),
        ) {
            Ok(()) => Ok(()),
            Err(err) => Err(map_lzma_error(err)),
        },
        Method::Lzip => match xz_codec::lzma::lzip::compress_lzip_to_dynamic(
            out,
            input,
            lzma_level(level),
            lzma_options(options),
        ) {
            Ok(()) => Ok(()),
            Err(err) => Err(map_lzma_error(err)),
        },
        Method::XZ => match xz_codec::compress::compress_to_dynamic(
            out,
            input,
            xz_level(level),
            xz_codec::common::Options::default(),
            lzma_options(options),
        ) {
            Ok(()) => Ok(()),
            Err(err) => Err(map_lzma_error(err)),
        },
        _ => Err(Error::General(
            crate::error::General_Error::Unsupported_Method,
        )),
    }
}
