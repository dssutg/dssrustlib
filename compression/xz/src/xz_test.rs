// The external XZ corpus assets are not bundled in this worktree; crafted/self-generated vectors cover the format, filters, checks, hostile inputs and streaming paths. Small standard fixtures generated with the system xz utility live in `test_data/`.

#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::common::*;
use crate::compress::*;
use crate::decompress::*;
use crate::lzma::errors::*;
use crate::lzma::io as lzma_io;
use crate::lzma::io::{
    Compress_Options, Input_Stream, Output_Stream, Progress, Progress_Handler, Seek_From,
};
use crate::stream::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static TEST_RAND_STATE: AtomicU64 = AtomicU64::new(0x1234_5678_9ABC_DEF0);

pub fn test_rand_next() -> u32 {
    let mut state = TEST_RAND_STATE.load(Ordering::Relaxed);
    loop {
        let next = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        match TEST_RAND_STATE.compare_exchange(state, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return (next >> 32) as u32,
            Err(actual) => state = actual,
        }
    }
}

pub struct Test_Lcg {
    pub state: u64,
}

impl Test_Lcg {
    pub fn next(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        return (self.state >> 32) as u32;
    }

    pub fn text(&mut self, size: usize) -> Vec<u8> {
        let words = [
            "\x6fdin ", "block ", "frame ", "match ", "literal ", "token ", "offset ", "window\n",
        ];
        let mut data = vec![0u8; size];
        let mut i: usize = 0;
        while i < size {
            let w = words[(self.next() as usize) % words.len()];
            let bytes = w.as_bytes();
            let mut k: usize = 0;
            while k < bytes.len() && i < size {
                data[i] = bytes[k];
                i += 1;
                k += 1;
            }
        }
        return data;
    }

    pub fn bytes(&mut self, size: usize) -> Vec<u8> {
        let mut data = vec![0u8; size];
        let mut i: usize = 0;
        while i < size {
            data[i] = (self.next() >> 24) as u8;
            i += 1;
        }
        return data;
    }

    pub fn repeat(&mut self, size: usize) -> Vec<u8> {
        let chunk = self.bytes(1000);
        let mut data = vec![0u8; size];
        let mut i: usize = 0;
        while i < size {
            let mut n = size - i;
            if n > chunk.len() {
                n = chunk.len();
            }
            let mut k: usize = 0;
            while k < n {
                data[i + k] = chunk[k];
                k += 1;
            }
            let mut m: usize = 0;
            while m < 3 {
                let idx = (self.next() as usize) % n;
                let val = self.next() as u8;
                data[i + idx] = val;
                m += 1;
            }
            i += 1000;
        }
        return data;
    }
}

pub struct Lzma_Test_Inputs {
    pub text: Vec<u8>,
    pub random: Vec<u8>,
    pub repeat: Vec<u8>,
    pub mixed: Vec<u8>,
    pub chunks: Vec<u8>,
}

pub fn lzma_test_inputs() -> Lzma_Test_Inputs {
    let mut g = Test_Lcg { state: 0x4c5a4d41 };
    let text = g.text(20_000);
    let random = g.bytes(4096);
    let repeat = g.repeat(70_000);
    let mut mixed = Vec::new();
    mixed.extend_from_slice(&text);
    mixed.extend_from_slice(&random);
    mixed.extend_from_slice(&repeat);
    let mut chunks = Vec::new();
    chunks.extend_from_slice(&random[..300]);
    chunks.extend_from_slice(&text);
    chunks.extend_from_slice(&random[300..600]);
    chunks.extend_from_slice(&text);
    return Lzma_Test_Inputs {
        text,
        random,
        repeat,
        mixed,
        chunks,
    };
}

pub struct Trickle_Reader {
    pub data: Vec<u8>,
    pub position: usize,
    pub chunk: usize,
    pub seekable: bool,
}

impl Input_Stream for Trickle_Reader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        if self.position >= self.data.len() {
            return Err(Io_Error::EOF);
        }
        let mut count = self.chunk;
        if count > buf.len() {
            count = buf.len();
        }
        let left = self.data.len() - self.position;
        if count > left {
            count = left;
        }
        let mut i: usize = 0;
        while i < count {
            buf[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += count;
        return Ok(count);
    }
    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        if !self.seekable {
            return Err(Io_Error::Unsupported);
        }
        let target: i64;
        match whence {
            Seek_From::Start => target = offset,
            Seek_From::Current => target = self.position as i64 + offset,
            Seek_From::End => target = self.data.len() as i64 + offset,
        }
        if target < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        if target as usize > self.data.len() {
            self.position = self.data.len();
        } else {
            self.position = target as usize;
        }
        return Ok(target);
    }
    fn size(&mut self) -> Result<i64, Io_Error> {
        if !self.seekable {
            return Err(Io_Error::Unsupported);
        }
        return Ok(self.data.len() as i64);
    }
}

pub struct Slice_Stream {
    pub data: Vec<u8>,
    pub position: usize,
}

impl Input_Stream for Slice_Stream {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        if self.position >= self.data.len() {
            return Err(Io_Error::EOF);
        }
        let mut count = buf.len();
        let left = self.data.len() - self.position;
        if count > left {
            count = left;
        }
        let mut i: usize = 0;
        while i < count {
            buf[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += count;
        return Ok(count);
    }
    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        let target: i64;
        match whence {
            Seek_From::Start => target = offset,
            Seek_From::Current => target = self.position as i64 + offset,
            Seek_From::End => target = self.data.len() as i64 + offset,
        }
        if target < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        if target as usize > self.data.len() {
            self.position = self.data.len();
        } else {
            self.position = target as usize;
        }
        return Ok(target);
    }
    fn size(&mut self) -> Result<i64, Io_Error> {
        return Ok(self.data.len() as i64);
    }
}

pub struct Stall_Reader {
    pub data: Vec<u8>,
    pub position: i64,
    pub fail: Io_Error,
    pub chunk: usize,
    pub hiccups: usize,
    pub pending: usize,
    pub seekable: bool,
    pub read_at: bool,
}

impl Stall_Reader {
    pub fn new(data: Vec<u8>) -> Stall_Reader {
        return Stall_Reader {
            data,
            position: 0,
            fail: Io_Error::EOF,
            chunk: 0,
            hiccups: 0,
            pending: 0,
            seekable: false,
            read_at: false,
        };
    }
}

impl Input_Stream for Stall_Reader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        if self.position < self.data.len() as i64 {
            if self.pending < self.hiccups {
                self.pending += 1;
                return Ok(0);
            }
            self.pending = 0;
            let mut limit = self.data.len() - self.position as usize;
            if self.chunk > 0 && self.chunk < limit {
                limit = self.chunk;
            }
            if limit > buf.len() {
                limit = buf.len();
            }
            let mut i: usize = 0;
            while i < limit {
                buf[i] = self.data[self.position as usize + i];
                i += 1;
            }
            self.position += limit as i64;
            return Ok(limit);
        }
        return Err(self.fail);
    }
    fn read_at(&mut self, buf: &mut [u8], offset: i64) -> Result<usize, Io_Error> {
        if !self.read_at {
            return Err(Io_Error::Unsupported);
        }
        if offset < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        if offset < self.data.len() as i64 {
            if self.pending < self.hiccups {
                self.pending += 1;
                return Ok(0);
            }
            self.pending = 0;
            let mut limit = self.data.len() - offset as usize;
            if self.chunk > 0 && self.chunk < limit {
                limit = self.chunk;
            }
            if limit > buf.len() {
                limit = buf.len();
            }
            let mut i: usize = 0;
            while i < limit {
                buf[i] = self.data[offset as usize + i];
                i += 1;
            }
            return Ok(limit);
        }
        return Err(self.fail);
    }
    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        if !self.seekable {
            return Err(Io_Error::Unsupported);
        }
        let base: i64;
        match whence {
            Seek_From::Start => base = 0,
            Seek_From::Current => base = self.position,
            Seek_From::End => base = self.data.len() as i64,
        }
        let target = base + offset;
        if target < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        self.position = target;
        return Ok(target);
    }
    fn size(&mut self) -> Result<i64, Io_Error> {
        if !self.seekable {
            return Err(Io_Error::Unsupported);
        }
        return Ok(self.data.len() as i64);
    }
}

pub struct Append_Writer {
    pub out: Vec<u8>,
    pub fail_at: i64,
}

impl Output_Stream for Append_Writer {
    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        if self.fail_at >= 0 && self.out.len() as i64 + data.len() as i64 > self.fail_at {
            let mut room = self.fail_at - self.out.len() as i64;
            if room < 0 {
                room = 0;
            }
            self.out.extend_from_slice(&data[..room as usize]);
            return Err(Io_Error::Short_Write);
        }
        self.out.extend_from_slice(data);
        return Ok(data.len());
    }
}

pub struct Progress_Log_State {
    pub calls: Vec<Progress>,
    pub cancel_at: usize,
}

pub struct Test_Progress_Log {
    pub state: Mutex<Progress_Log_State>,
}

impl Test_Progress_Log {
    pub fn new() -> Test_Progress_Log {
        return Test_Progress_Log {
            state: Mutex::new(Progress_Log_State {
                calls: Vec::new(),
                cancel_at: 0,
            }),
        };
    }
    pub fn clear(&self) {
        let mut guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        guard.calls.clear();
        return;
    }
    pub fn set_cancel_at(&self, value: usize) {
        let mut guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        guard.cancel_at = value;
        return;
    }
    pub fn call_count(&self) -> usize {
        let guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return 0,
        };
        return guard.calls.len();
    }
    pub fn calls(&self) -> Vec<Progress> {
        let guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return Vec::new(),
        };
        return guard.calls.clone();
    }
}

impl Progress_Handler for Test_Progress_Log {
    fn progress(&self, progress: &Progress) -> bool {
        let mut guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        guard.calls.push(progress.clone());
        return guard.cancel_at > 0 && guard.calls.len() >= guard.cancel_at;
    }
}

pub fn progress_options(log: &Arc<Test_Progress_Log>, base: Compress_Options) -> Compress_Options {
    log.clear();
    let mut opts = base;
    let handler: Arc<dyn Progress_Handler> = log.clone();
    opts.progress = Some(handler);
    return opts;
}

pub enum Stream_Kind {
    Memory,
    Bytes_Reader,
    One_Byte_No_Seek,
    Odd_Chunks_Seekable,
}

pub fn stream_test_context(kind: &Stream_Kind, data: &[u8]) -> lzma_io::Context {
    match kind {
        Stream_Kind::Memory => return lzma_io::Context::init_context_from_slice(data),
        Stream_Kind::Bytes_Reader => {
            let s = Slice_Stream {
                data: data.to_vec(),
                position: 0,
            };
            return lzma_io::Context::init_context_from_stream(Box::new(s));
        }
        Stream_Kind::One_Byte_No_Seek => {
            let s = Trickle_Reader {
                data: data.to_vec(),
                position: 0,
                chunk: 1,
                seekable: false,
            };
            return lzma_io::Context::init_context_from_stream(Box::new(s));
        }
        Stream_Kind::Odd_Chunks_Seekable => {
            let s = Trickle_Reader {
                data: data.to_vec(),
                position: 0,
                chunk: 4097,
                seekable: true,
            };
            return lzma_io::Context::init_context_from_stream(Box::new(s));
        }
    }
}

pub fn stream_kinds() -> [Stream_Kind; 4] {
    return [
        Stream_Kind::Memory,
        Stream_Kind::Bytes_Reader,
        Stream_Kind::One_Byte_No_Seek,
        Stream_Kind::Odd_Chunks_Seekable,
    ];
}

pub fn xz_stream_decode(
    input: &[u8],
    flags: Decode_Flags,
    expected: i64,
    options: Compress_Options,
    streamed: bool,
    read_size: i32,
) -> (Vec<u8>, Option<Error>) {
    let ctx = if streamed {
        let s = Slice_Stream {
            data: input.to_vec(),
            position: 0,
        };
        lzma_io::Context::init_context_from_stream(Box::new(s))
    } else {
        lzma_io::Context::init_context_from_slice(input)
    };
    let mut out = Vec::new();
    if read_size == 0 {
        let mut sink = Vec::new();
        let err = decompress_to_writer(&mut sink, ctx, flags, expected, options);
        out.extend_from_slice(&sink[..]);
        return (
            out,
            match err {
                Ok(()) => None,
                Err(e) => Some(e),
            },
        );
    }
    let mut r = Reader::default();
    let init = reader_init(&mut r, ctx, flags, expected, options);
    match init {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(&mut r);
            return (out, Some(err));
        }
    }
    let mut buf = [0u8; 4096];
    loop {
        let size;
        if read_size > 0 {
            size = read_size as usize;
        } else {
            size = 1 + (test_rand_next() as usize % buf.len());
        }
        let res = reader_read(&mut r, &mut buf[..size]);
        match res {
            Ok(n) => out.extend_from_slice(&buf[..n]),
            Err(err) => {
                reader_destroy(&mut r);
                if err == Io_Error::EOF {
                    return (out, None);
                }
                return (out, Some(err));
            }
        }
    }
}

pub fn xz_round_trip(source: &[u8], level: Level, options: Options) {
    let mut packed = Vec::new();
    let r = compress_to_dynamic(
        &mut packed,
        source,
        level,
        options,
        Compress_Options::default(),
    );
    assert_eq!(
        r,
        Ok(()),
        "{} bytes {options:?}: compress {r:?}",
        source.len()
    );
    let bound = compress_bound(source.len() as i64, level, options);
    assert!(
        bound >= packed.len() as i64,
        "{} bytes: bound {bound} < {}",
        source.len(),
        packed.len()
    );
    let mut plain = Vec::new();
    let dec = decompress_from_bytes(
        &mut plain,
        &packed,
        Decode_Flags::default(),
        source.len() as i64,
        Compress_Options::default(),
    );
    assert!(
        dec == Ok(()) && plain == source,
        "{} bytes {options:?}: decode {dec:?}",
        source.len()
    );
    let mut exact = vec![0u8; packed.len()];
    let wr = compress_to_slice(
        &mut exact,
        source,
        level,
        options,
        Compress_Options::default(),
    )
    .expect("slice");
    assert_eq!(wr, packed.len());
    assert!(exact == packed);
    if !packed.is_empty() {
        let short_len = exact.len() - 1;
        let short = compress_to_slice(
            &mut exact[..short_len],
            source,
            level,
            options,
            Compress_Options::default(),
        );
        assert_eq!(short, Err(general_error(General_Error::Output_Too_Short)));
    }
    return;
}

pub const EMPTY_XZ: &[u8] = include_bytes!("../test_data/empty.xz");
pub const TEXT_PLAIN: &[u8] = include_bytes!("../test_data/text_plain.bin");
pub const CODE_PLAIN: &[u8] = include_bytes!("../test_data/code_plain.bin");
pub const TEXT_CRC32: &[u8] = include_bytes!("../test_data/text_crc32.xz");
pub const TEXT_CRC64: &[u8] = include_bytes!("../test_data/text_crc64.xz");
pub const TEXT_SHA256: &[u8] = include_bytes!("../test_data/text_sha256.xz");
pub const TEXT_NONE: &[u8] = include_bytes!("../test_data/text_none.xz");
pub const TEXT_DELTA4: &[u8] = include_bytes!("../test_data/text_delta4.xz");
pub const CONCAT_PADDING: &[u8] = include_bytes!("../test_data/concat_padding.xz");

#[test]
fn test_xz_encode_empty_matches_xz() {
    let mut got = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut got,
            &[],
            Level::Default,
            Options::default(),
            Compress_Options::default()
        ),
        Ok(())
    );
    assert!(got == EMPTY_XZ, "empty stream: {:02x?}", got);
    return;
}

#[test]
fn test_xz_encode_options() {
    let mut out = Vec::new();
    let data = [1u8, 2, 3];
    let bad_check = Options {
        check: Some(Check::Invalid),
        ..Options::default()
    };
    assert_eq!(
        compress_to_dynamic(
            &mut out,
            &data,
            Level::Level_1,
            bad_check,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Incompatible_Options))
    );
    let mut lzma2_filter = Options {
        filter_count: 1,
        ..Options::default()
    };
    lzma2_filter.filters[0] = Filter {
        id: Filter_ID::LZMA2,
        start_offset: 0,
        delta_distance: 0,
    };
    assert_eq!(
        compress_to_dynamic(
            &mut out,
            &data,
            Level::Level_1,
            lzma2_filter,
            Compress_Options::default()
        ),
        Err(xz_error(XZ_Error::Invalid_Filter_Chain))
    );
    let mut misaligned = Options {
        filter_count: 1,
        ..Options::default()
    };
    misaligned.filters[0] = Filter {
        id: Filter_ID::PowerPC,
        start_offset: 2,
        delta_distance: 0,
    };
    assert_eq!(
        compress_to_dynamic(
            &mut out,
            &data,
            Level::Level_1,
            misaligned,
            Compress_Options::default()
        ),
        Err(xz_error(XZ_Error::Invalid_Filter_Chain))
    );
    let mut delta = Options {
        filter_count: 1,
        ..Options::default()
    };
    delta.filters[0] = Filter {
        id: Filter_ID::Delta,
        start_offset: 0,
        delta_distance: 257,
    };
    assert_eq!(
        compress_to_dynamic(
            &mut out,
            &data,
            Level::Level_1,
            delta,
            Compress_Options::default()
        ),
        Err(xz_error(XZ_Error::Invalid_Filter_Chain))
    );
    let too_many = Options {
        filter_count: 4,
        ..Options::default()
    };
    assert_eq!(
        compress_to_dynamic(
            &mut out,
            &data,
            Level::Level_1,
            too_many,
            Compress_Options::default()
        ),
        Err(xz_error(XZ_Error::Invalid_Filter_Chain))
    );
    assert_eq!(
        compress_to_dynamic(
            &mut out,
            &data,
            Level::Level_1,
            Options {
                check: Some(Check::CRC32),
                ..Options::default()
            },
            Compress_Options::default()
        ),
        Ok(())
    );
    assert_eq!(out[7], 0x01);
    let mut default_check = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut default_check,
            &data,
            Level::Default,
            Options::default(),
            Compress_Options::default()
        ),
        Ok(())
    );
    assert_eq!(default_check[7], 0x04);
    return;
}

#[test]
fn test_xz_fixture_decode_and_roundtrip() {
    for kind in stream_kinds() {
        let mut ctx = stream_test_context(&kind, TEXT_CRC32);
        let mut out = Vec::new();
        let res = decompress_from_context(
            &mut ctx,
            &mut out,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
        );
        assert_eq!(res, Ok(()));
        assert!(out == TEXT_PLAIN);
    }
    let fixtures: [(&[u8], &[u8]); 5] = [
        (TEXT_CRC32, TEXT_PLAIN),
        (TEXT_CRC64, TEXT_PLAIN),
        (TEXT_SHA256, TEXT_PLAIN),
        (TEXT_NONE, TEXT_PLAIN),
        (TEXT_DELTA4, TEXT_PLAIN),
    ];
    for f in fixtures {
        let mut out = Vec::new();
        let res = decompress_from_bytes(
            &mut out,
            f.0,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
        );
        assert_eq!(res, Ok(()));
        assert!(out == f.1);
        let (stream_out, stream_err) = xz_stream_decode(
            f.0,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
            true,
            4096,
        );
        assert_eq!(stream_err, None);
        assert!(stream_out == f.1);
    }
    let mut out = Vec::new();
    let res = decompress_from_bytes(
        &mut out,
        &[],
        Decode_Flags::default(),
        -1,
        Compress_Options::default(),
    );
    assert_eq!(res, Err(general_error(General_Error::Stream_Too_Short)));
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            EMPTY_XZ,
            Decode_Flags::default(),
            -1,
            Compress_Options::default()
        ),
        Ok(())
    );
    assert_eq!(out.len(), 0);

    let mut concat_out = Vec::new();
    let mut concat_want = Vec::new();
    concat_want.extend_from_slice(TEXT_PLAIN);
    concat_want.extend_from_slice(CODE_PLAIN);
    let res = decompress_from_bytes(
        &mut concat_out,
        CONCAT_PADDING,
        Decode_Flags::default(),
        -1,
        Compress_Options::default(),
    );
    assert_eq!(res, Ok(()));
    assert!(concat_out == concat_want);
    return;
}

#[test]
fn test_xz_round_trip() {
    let inputs = lzma_test_inputs();
    let sources: [&[u8]; 5] = [&[], &[b'A'], &inputs.text, &inputs.random, &inputs.mixed];
    let chains: [([Filter; 3], i64); 5] = [
        ([Filter::default(); 3], 0),
        (
            [
                Filter {
                    id: Filter_ID::Delta,
                    start_offset: 0,
                    delta_distance: 4,
                },
                Filter::default(),
                Filter::default(),
            ],
            1,
        ),
        (
            [
                Filter {
                    id: Filter_ID::X86,
                    start_offset: 0,
                    delta_distance: 0,
                },
                Filter::default(),
                Filter::default(),
            ],
            1,
        ),
        (
            [
                Filter {
                    id: Filter_ID::PowerPC,
                    start_offset: 4096,
                    delta_distance: 0,
                },
                Filter::default(),
                Filter::default(),
            ],
            1,
        ),
        (
            [
                Filter {
                    id: Filter_ID::Delta,
                    start_offset: 0,
                    delta_distance: 1,
                },
                Filter {
                    id: Filter_ID::X86,
                    start_offset: 0,
                    delta_distance: 0,
                },
                Filter {
                    id: Filter_ID::ARM64,
                    start_offset: 0,
                    delta_distance: 0,
                },
            ],
            3,
        ),
    ];
    let checks = [Check::None, Check::CRC32, Check::CRC64, Check::SHA256];
    for source in sources {
        let block_sizes = [
            -1i64,
            0,
            16 * 1024,
            (source.len() / 2).max(1) as i64,
            (source.len() / 2).max(1) as i64 + 1,
        ];
        for chain in chains {
            for check in checks {
                for block_size in block_sizes {
                    let mut options = Options::default();
                    options.check = Some(check);
                    options.block_size = block_size;
                    options.filter_count = chain.1;
                    options.filters = chain.0;
                    xz_round_trip(source, Level::Level_1, options);
                }
            }
        }
        for level in [Level::Level_0, Level::Level_5, Level::Level_9] {
            xz_round_trip(source, level, Options::default());
        }
    }
    return;
}

pub const CODE_X86: &[u8] = include_bytes!("../test_data/code_x86.xz");
pub const CODE_ARM64: &[u8] = include_bytes!("../test_data/code_arm64.xz");
pub const CODE_PPC_START4: &[u8] = include_bytes!("../test_data/code_ppc_start4.xz");
pub const CODE_CHAIN: &[u8] = include_bytes!("../test_data/code_chain.xz");

fn xz_check_offset(data: &[u8]) -> usize {
    let len = data.len();
    let footer = &data[len - 12..];
    let backward = footer[4] as usize
        | ((footer[5] as usize) << 8)
        | ((footer[6] as usize) << 16)
        | ((footer[7] as usize) << 24);
    let index = (backward + 1) * 4;
    return len - 12 - index - 8;
}

#[test]
fn test_xz_fixture_branch_filters() {
    let fixtures: [&[u8]; 4] = [CODE_X86, CODE_ARM64, CODE_PPC_START4, CODE_CHAIN];
    let mut fi: usize = 0;
    while fi < fixtures.len() {
        for kind in stream_kinds() {
            let mut ctx = stream_test_context(&kind, fixtures[fi]);
            let mut out = Vec::new();
            let res = decompress_from_context(
                &mut ctx,
                &mut out,
                Decode_Flags::default(),
                -1,
                Compress_Options::default(),
            );
            assert_eq!(res, Ok(()), "filter fixture {fi}");
            assert!(
                out == CODE_PLAIN,
                "filter fixture {fi}: {} bytes",
                out.len()
            );
        }
        fi += 1;
    }
    return;
}

#[test]
fn test_xz_limits_and_truncated() {
    let full = TEXT_PLAIN.len() as i64;
    let mut out = Vec::new();
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            TEXT_CRC64,
            Decode_Flags::default(),
            -1,
            Compress_Options {
                max_output_size: full,
                ..Compress_Options::default()
            }
        ),
        Ok(())
    );
    assert_eq!(out.len() as i64, full);
    assert!(out == TEXT_PLAIN);
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            TEXT_CRC64,
            Decode_Flags::default(),
            -1,
            Compress_Options {
                max_output_size: full - 1,
                ..Compress_Options::default()
            }
        ),
        Err(general_error(General_Error::Output_Too_Short))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            TEXT_CRC64,
            Decode_Flags::default(),
            full + 1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Size_Mismatch))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            TEXT_CRC64,
            Decode_Flags::default(),
            full - 1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Size_Mismatch))
    );

    let mut multi = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut multi,
            TEXT_PLAIN,
            Level::Level_1,
            Options {
                block_size: 1000,
                ..Options::default()
            },
            Compress_Options::default()
        ),
        Ok(())
    );
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            &multi,
            Decode_Flags::default(),
            -1,
            Compress_Options {
                max_output_size: full - 1000,
                ..Compress_Options::default()
            }
        ),
        Err(general_error(General_Error::Output_Too_Short))
    );

    let check_at = xz_check_offset(TEXT_CRC64);
    assert!(check_at < TEXT_CRC64.len());
    let mut corrupt = TEXT_CRC64.to_vec();
    corrupt[check_at] ^= 0x01;
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            &corrupt,
            Decode_Flags::default(),
            -1,
            Compress_Options::default()
        ),
        Err(xz_error(XZ_Error::Block_Checksum_Failed))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            &corrupt,
            Decode_Flags::Ignore_Check,
            -1,
            Compress_Options::default()
        ),
        Ok(())
    );
    assert!(out == TEXT_PLAIN);

    let truncate_cases: [&[u8]; 3] = [TEXT_CRC64, TEXT_SHA256, CODE_CHAIN];
    let mut ci: usize = 0;
    while ci < truncate_cases.len() {
        let data = truncate_cases[ci];
        let step = if data.len() < 4096 { 1 } else { 61 };
        let mut n: usize = 0;
        while n < data.len() {
            let err = decompress_from_bytes(
                &mut out,
                &data[..n],
                Decode_Flags::default(),
                -1,
                Compress_Options::default(),
            );
            assert!(err.is_err(), "case {ci} cut at {n}: decoded");
            n += step;
        }
        ci += 1;
    }
    return;
}

#[test]
fn test_xz_validates_before_allocating() {
    let bad_cases: [&[u8]; 4] = [
        b"not an xz file at all",
        &[
            0xFD, b'7', b'z', b'X', b'Z', 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00,
        ],
        &[
            0xFD, b'7', b'z', b'X', b'Z', 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
        ],
        &[
            0xFD, b'7', b'z', b'X', b'Z', 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x01,
        ],
    ];
    let mut out = Vec::new();
    let mut i: usize = 0;
    while i < bad_cases.len() {
        let err = decompress_from_bytes(
            &mut out,
            bad_cases[i],
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
        );
        assert!(err.is_err(), "invalid case {i}: decoded");
        i += 1;
    }
    return;
}
