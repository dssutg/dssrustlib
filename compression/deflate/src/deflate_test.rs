use crate::checksum::crc32;
use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::gzip::*;
use crate::inflate::*;
use crate::writer::*;
use std::vec::Vec;

pub struct Trickle_Reader {
    pub data: Vec<u8>,
    pub position: usize,
    pub chunk: usize,
    pub seekable: bool,
}

impl Trickle_Reader {
    pub fn new(data: &[u8], chunk: usize, seekable: bool) -> Trickle_Reader {
        return Trickle_Reader {
            data: data.to_vec(),
            position: 0,
            chunk: chunk,
            seekable: seekable,
        };
    }
}

impl Stream for Trickle_Reader {
    fn read(&mut self, p: &mut [u8]) -> (usize, IoError) {
        if self.position >= self.data.len() {
            return (0, IoError::EOF);
        }
        let mut count = self.chunk;
        if count > p.len() {
            count = p.len();
        }
        if count > self.data.len() - self.position {
            count = self.data.len() - self.position;
        }
        let mut i = 0;
        while i < count {
            p[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += count;
        return (count, IoError::None);
    }
    fn write(&mut self, _p: &[u8]) -> (usize, IoError) {
        return (0, IoError::Unsupported);
    }
    fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, IoError) {
        if !self.seekable {
            return (0, IoError::Unsupported);
        }
        let base: i64;
        match whence {
            Seek_From::Start => base = 0,
            Seek_From::Current => base = self.position as i64,
            Seek_From::End => base = self.data.len() as i64,
        }
        let target = base + offset;
        if target < 0 {
            return (0, IoError::Invalid_Offset);
        }
        if target > self.data.len() as i64 {
            self.position = self.data.len();
        } else {
            self.position = target as usize;
        }
        return (target, IoError::None);
    }
    fn size(&mut self) -> (i64, IoError) {
        if !self.seekable {
            return (0, IoError::Unsupported);
        }
        return (self.data.len() as i64, IoError::None);
    }
    fn query(&mut self) -> Stream_Mode_Set {
        let mut modes = Stream_Mode_Set(0);
        modes.insert(Stream_Mode::Read);
        if self.seekable {
            modes.insert(Stream_Mode::Seek);
            modes.insert(Stream_Mode::Size);
        }
        modes.insert(Stream_Mode::Query);
        return modes;
    }
}

pub struct Append_Writer<'a> {
    pub out: &'a mut Vec<u8>,
    pub fail_at: i64,
}

impl<'a> Stream for Append_Writer<'a> {
    fn read(&mut self, _p: &mut [u8]) -> (usize, IoError) {
        return (0, IoError::Unsupported);
    }
    fn write(&mut self, p: &[u8]) -> (usize, IoError) {
        if self.fail_at >= 0 && self.out.len() as i64 + p.len() as i64 > self.fail_at {
            let mut room = self.fail_at - self.out.len() as i64;
            if room < 0 {
                room = 0;
            }
            let mut i = 0;
            while i < room as usize && i < p.len() {
                self.out.push(p[i]);
                i += 1;
            }
            return (room as usize, IoError::Short_Write);
        }
        self.out.extend_from_slice(p);
        return (p.len(), IoError::None);
    }
    fn seek(&mut self, _offset: i64, _whence: Seek_From) -> (i64, IoError) {
        return (0, IoError::Unsupported);
    }
    fn size(&mut self) -> (i64, IoError) {
        return (0, IoError::Unsupported);
    }
    fn query(&mut self) -> Stream_Mode_Set {
        let mut modes = Stream_Mode_Set(0);
        modes.insert(Stream_Mode::Write);
        modes.insert(Stream_Mode::Query);
        return modes;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stream_Kind {
    Memory,
    Bytes_Reader,
    One_Byte_No_Seek,
    Odd_Chunks_Seekable,
}

pub const STREAM_KINDS: [Stream_Kind; 4] = [
    Stream_Kind::Memory,
    Stream_Kind::Bytes_Reader,
    Stream_Kind::One_Byte_No_Seek,
    Stream_Kind::Odd_Chunks_Seekable,
];

pub fn stream_test_data() -> Vec<u8> {
    let mut data = vec![0u8; 200_000];
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut i = 0;
    while i < data.len() {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        data[i] = (x >> 32) as u8;
        i += 1;
    }
    return data;
}

pub fn stream_match_data() -> Vec<u8> {
    let mut data = stream_test_data();
    let distance: usize = 777;
    let mut i = distance;
    while i < data.len() {
        if (i / 1000) % 3 != 0 {
            data[i] = data[i - distance];
        }
        i += 1;
    }
    return data;
}

pub fn stream_test_context(kind: Stream_Kind, data: &[u8]) -> Context {
    match kind {
        Stream_Kind::Memory => return init_context_from_slice(data),
        Stream_Kind::Bytes_Reader => {
            let stream =
                Trickle_Reader::new(data, if data.is_empty() { 1 } else { data.len() }, true);
            return init_context_from_stream(Box::new(stream), Vec::new());
        }
        Stream_Kind::One_Byte_No_Seek => {
            let stream = Trickle_Reader::new(data, 1, false);
            return init_context_from_stream(Box::new(stream), Vec::new());
        }
        Stream_Kind::Odd_Chunks_Seekable => {
            let stream = Trickle_Reader::new(data, 4097, true);
            return init_context_from_stream(Box::new(stream), Vec::new());
        }
    }
}

pub fn lcg_next(state: &mut u64) -> u32 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    return (*state >> 32) as u32;
}

pub fn lcg_text(state: &mut u64, size: usize) -> Vec<u8> {
    let words = [
        "\x6fdin ", "block ", "frame ", "match ", "literal ", "token ", "offset ", "window\n",
    ];
    let mut data = vec![0u8; size];
    let mut i = 0;
    while i < size {
        let index = (lcg_next(state) as usize) % words.len();
        let bytes = words[index].as_bytes();
        let mut j = 0;
        while j < bytes.len() && i < size {
            data[i] = bytes[j];
            i += 1;
            j += 1;
        }
    }
    return data;
}

pub fn lcg_bytes(state: &mut u64, size: usize) -> Vec<u8> {
    let mut data = vec![0u8; size];
    let mut i = 0;
    while i < size {
        data[i] = (lcg_next(state) >> 24) as u8;
        i += 1;
    }
    return data;
}

pub fn codec_runs_data(size: usize) -> Vec<u8> {
    let mut data = vec![0u8; size];
    let mut x: u32 = 5;
    let mut i = 0;
    while i < size {
        x = x.wrapping_mul(1103515245).wrapping_add(12345);
        let mut run = 1 + ((x >> 16) % 600) as usize;
        if x & 0x8000_0000 != 0 {
            run = 1 + ((x >> 20) % 6) as usize;
        }
        let b = (x >> 8) as u8;
        let mut k = 0;
        while k < run && i + k < size {
            data[i + k] = b;
            k += 1;
        }
        i += run;
    }
    return data;
}

pub fn deflate_test_pack(
    format: Format,
    input: &[u8],
    output: &mut Vec<u8>,
    level: Deflate_Level,
) -> Result<(), Error> {
    match format {
        Format::Raw => {
            return compress_raw(output, input, level, Options::default(), Strategy::Default)
        }
        Format::Zlib => {
            return compress_zlib(output, input, level, Options::default(), Strategy::Default)
        }
        Format::Gzip => {
            return compress_gzip(output, input, level, Options::default(), Strategy::Default)
        }
        Format::Raw64 => {
            return compress_raw64(output, input, level, Options::default(), Strategy::Default)
        }
    }
}

pub fn deflate_test_unpack(
    format: Format,
    ctx: &mut Context,
    expected: isize,
) -> Result<(), Error> {
    match format {
        Format::Raw => return decompress_raw_from_context(ctx, expected, Options::default()),
        Format::Zlib => return decompress_zlib_from_context(ctx, expected, Options::default()),
        Format::Gzip => return decompress_gzip_from_context(ctx, expected, Options::default()),
        Format::Raw64 => return decompress_raw64_from_context(ctx, expected, Options::default()),
    }
}

pub const DEFLATE_TEST_LEVELS: [Deflate_Level; 7] = [
    Deflate_Level::Stored,
    Deflate_Level::Level_1,
    Deflate_Level::Level_2,
    Deflate_Level::Level_5,
    Deflate_Level::Level_6,
    Deflate_Level::Level_9,
    Deflate_Level::Level_10,
];

pub const DEFLATE_TEST_TRAILER: [u8; 5] = [b'O', b'd', b'i', b'n', b'!'];

#[test]
fn compress_deflate_round_trip_small() {
    let trailer = DEFLATE_TEST_TRAILER;
    for format in [Format::Raw, Format::Zlib, Format::Gzip] {
        for level in DEFLATE_TEST_LEVELS {
            for data in [Vec::new(), b"Hellope, World!\n".to_vec()] {
                let mut packed = Vec::new();
                let err = deflate_test_pack(format, &data, &mut packed, level);
                assert!(err.is_ok(), "{:?} {:?}: {:?}", format, level, err);
                let mut full = packed.clone();
                full.extend_from_slice(&trailer);
                for kind in STREAM_KINDS {
                    let mut ctx = stream_test_context(kind, &full);
                    let unpack_err = deflate_test_unpack(format, &mut ctx, -1);
                    assert!(
                        unpack_err.is_ok(),
                        "{:?} {:?} {:?}: {:?}",
                        format,
                        level,
                        kind,
                        unpack_err
                    );
                    assert_eq!(
                        ctx.output_bytes(),
                        &data[..],
                        "{:?} {:?} {:?}",
                        format,
                        level,
                        kind
                    );
                    let mut rest = [0u8; 5];
                    let rest_err = read_slice(&mut ctx, &mut rest);
                    assert_eq!(rest_err, IoError::None);
                    assert_eq!(rest, trailer);
                    destroy_context(&mut ctx);
                }
            }
        }
    }
    return;
}

#[test]
fn compress_deflate_round_trip_random() {
    let data = stream_test_data();
    let data = &data[..70_000];
    for format in [Format::Raw, Format::Zlib, Format::Gzip] {
        for level in DEFLATE_TEST_LEVELS {
            let mut packed = Vec::new();
            let err = deflate_test_pack(format, data, &mut packed, level);
            assert!(err.is_ok(), "{:?} {:?}: {:?}", format, level, err);
            for kind in STREAM_KINDS {
                let mut ctx = stream_test_context(kind, &packed);
                let unpack_err = deflate_test_unpack(format, &mut ctx, -1);
                assert!(
                    unpack_err.is_ok(),
                    "{:?} {:?} {:?}: {:?}",
                    format,
                    level,
                    kind,
                    unpack_err
                );
                assert_eq!(
                    ctx.output_bytes(),
                    data,
                    "{:?} {:?} {:?}",
                    format,
                    level,
                    kind
                );
                destroy_context(&mut ctx);
            }
        }
    }
    return;
}

#[test]
fn compress_deflate_round_trip_matches() {
    let data = stream_match_data();
    for format in [Format::Raw, Format::Zlib, Format::Gzip] {
        for level in DEFLATE_TEST_LEVELS {
            let mut packed = Vec::new();
            let err = deflate_test_pack(format, &data, &mut packed, level);
            assert!(err.is_ok(), "{:?} {:?}: {:?}", format, level, err);
            for kind in [Stream_Kind::Memory, Stream_Kind::Odd_Chunks_Seekable] {
                let mut ctx = stream_test_context(kind, &packed);
                let unpack_err = deflate_test_unpack(format, &mut ctx, -1);
                assert!(
                    unpack_err.is_ok(),
                    "{:?} {:?} {:?}: {:?}",
                    format,
                    level,
                    kind,
                    unpack_err
                );
                assert_eq!(
                    ctx.output_bytes(),
                    &data[..],
                    "{:?} {:?} {:?}",
                    format,
                    level,
                    kind
                );
                destroy_context(&mut ctx);
            }
        }
    }
    return;
}

#[test]
fn compress_deflate_output_too_short() {
    let input = b"Hellope, World!\n";
    let mut packed = Vec::new();
    assert!(compress_raw(
        &mut packed,
        input,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    let mut output = vec![0u8; packed.len()];
    let mut s = Deflate::default();
    let result = compress_raw_to_slice(
        &mut s,
        &mut output,
        input,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default,
    );
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), packed.len());
    assert_eq!(&output[..], &packed[..]);
    let result2 = compress_raw_to_slice(
        &mut s,
        &mut output[..packed.len() - 1],
        input,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default,
    );
    assert_eq!(
        result2,
        Err(Error::General(General_Error::Output_Too_Short))
    );
    return;
}

#[test]
fn compress_gzip_multiple_members() {
    let data = stream_match_data();
    let first = &data[..12_345];
    let second = &data[12_345..100_000];
    let mut packed = Vec::new();
    let parts = [first, &[][..], second];
    let mut i = 0;
    while i < parts.len() {
        let level = if i == 0 {
            Deflate_Level::Level_1
        } else {
            Deflate_Level::Level_9
        };
        let mut member = Vec::new();
        let err = compress_gzip(
            &mut member,
            parts[i],
            level,
            Options::default(),
            Strategy::Default,
        );
        assert!(err.is_ok(), "member {}: {:?}", i, err);
        packed.extend_from_slice(&member);
        i += 1;
    }
    let mut full = packed.clone();
    full.extend_from_slice(&DEFLATE_TEST_TRAILER);
    for kind in STREAM_KINDS {
        let mut ctx = stream_test_context(kind, &full);
        let err = decompress_gzip_from_context(&mut ctx, -1, Options::default());
        assert!(err.is_ok(), "{:?}: {:?}", kind, err);
        assert_eq!(ctx.output_bytes(), &data[..100_000], "{:?}", kind);
        let mut rest = [0u8; 5];
        assert_eq!(read_slice(&mut ctx, &mut rest), IoError::None);
        assert_eq!(rest, DEFLATE_TEST_TRAILER);
        destroy_context(&mut ctx);
    }
    return;
}

#[test]
fn compress_gzip_bad_trailer() {
    let input = b"Hellope, World!\n";
    let mut packed = Vec::new();
    assert!(compress_gzip(
        &mut packed,
        input,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    let corruptions: [(usize, Error); 5] = [
        (
            packed.len() - 8,
            Error::GZIP(GZIP_Error::Payload_CRC_Invalid),
        ),
        (
            packed.len() - 4,
            Error::GZIP(GZIP_Error::Payload_Length_Invalid),
        ),
        (0, Error::GZIP(GZIP_Error::Invalid_GZIP_Signature)),
        (2, Error::General(General_Error::Unknown_Compression_Method)),
        (3, Error::GZIP(GZIP_Error::Reserved_Flag_Set)),
    ];
    for item in corruptions {
        let offset = item.0;
        let want = item.1;
        let mut raw = packed.clone();
        raw[offset] ^= 0x55;
        let mut output = Vec::new();
        let err = decompress_gzip(&mut output, &raw, -1, Options::default());
        assert_eq!(err, Err(want), "corrupt byte {}", offset);
    }
    let mut long = Vec::with_capacity(1000);
    let mut li = 0;
    while li < 1000 {
        long.push(li as u8);
        li += 1;
    }
    let mut stored = Vec::new();
    assert!(compress_gzip(
        &mut stored,
        &long,
        Deflate_Level::Stored,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    let n = stored.len();
    stored[n - 4] = 1;
    stored[n - 3] = 0;
    stored[n - 2] = 0;
    stored[n - 1] = 0;
    let mut output = Vec::new();
    assert_eq!(
        decompress_gzip(&mut output, &stored, -1, Options::default()),
        Err(Error::GZIP(GZIP_Error::Payload_Length_Invalid))
    );
    return;
}

#[test]
fn compress_gzip_header_crc() {
    let mut packed: Vec<u8> = vec![
        0x1f, 0x8b, 0x08, 0x1e, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x07, 0x00, 0x4f, 0x64, 0x03,
        0x00, 0x78, 0x79, 0x7a, 0x6e, 0x61, 0x6d, 0x65, 0x2e, 0x74, 0x78, 0x74, 0x00, 0x48, 0x65,
        0x6c, 0x6c, 0x6f, 0x70, 0x65, 0x21, 0x00, 0x1f, 0x1c, 0xf3, 0x48, 0xcd, 0xc9, 0xc9, 0x2f,
        0x48, 0xd5, 0x51, 0x70, 0xf3, 0x70, 0x0e, 0x72, 0x56, 0x04, 0x00, 0x11, 0x81, 0x1d, 0xe1,
        0x0f, 0x00, 0x00, 0x00,
    ];
    let expected = b"Hellope, FHCRC!";
    for kind in STREAM_KINDS {
        let mut ctx = stream_test_context(kind, &packed);
        let err = decompress_gzip_from_context(&mut ctx, -1, Options::default());
        assert!(err.is_ok(), "{:?}: {:?}", kind, err);
        assert_eq!(ctx.output_bytes(), expected, "{:?}", kind);
        destroy_context(&mut ctx);
    }
    for offset in [4usize, 9, 12, 17, 22, 30, 37, 38] {
        packed[offset] ^= 0x55;
        let mut output = Vec::new();
        let err = decompress_gzip(&mut output, &packed, -1, Options::default());
        assert_eq!(
            err,
            Err(Error::GZIP(GZIP_Error::Header_CRC_Invalid)),
            "corrupt byte {}",
            offset
        );
        packed[offset] ^= 0x55;
    }
    let mut unchecked = Vec::new();
    unchecked.extend_from_slice(&packed[..37]);
    unchecked.extend_from_slice(&packed[39..]);
    unchecked[3] &= !0x02;
    for offset in [4usize, 12, 17, 22, 30] {
        unchecked[offset] ^= 0x55;
        let mut output = Vec::new();
        let err = decompress_gzip(&mut output, &unchecked, -1, Options::default());
        assert!(err.is_ok(), "unchecked corrupt {}: {:?}", offset, err);
        assert_eq!(output.as_slice(), expected);
        unchecked[offset] ^= 0x55;
    }
    return;
}

#[test]
fn compress_gzip_header_max_extra() {
    let match_data = stream_match_data();
    let data = &match_data[..10_000];
    let mut body = Vec::new();
    assert!(compress_raw(
        &mut body,
        data,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    for checked in [false, true] {
        let mut packed = Vec::new();
        let flags: u8 = 0x04 | 0x08 | if checked { 0x02 } else { 0 };
        packed.extend_from_slice(&[0x1f, 0x8b, 0x08, flags, 0, 0, 0, 0, 0, 0xff]);
        packed.extend_from_slice(&[0xff, 0xff, b'O', b'd', 0xfb, 0xff]);
        let mut i = 0;
        while i < 65531 {
            packed.push((i * 7) as u8);
            i += 1;
        }
        packed.extend_from_slice(b"big-extra.bin\x00");
        if checked {
            let crc = crc32(&packed, 0);
            packed.push((crc & 0xff) as u8);
            packed.push(((crc >> 8) & 0xff) as u8);
        }
        packed.extend_from_slice(&body);
        let crc = crc32(data, 0);
        packed.push((crc & 0xff) as u8);
        packed.push(((crc >> 8) & 0xff) as u8);
        packed.push(((crc >> 16) & 0xff) as u8);
        packed.push(((crc >> 24) & 0xff) as u8);
        let size = data.len() as u32;
        packed.push((size & 0xff) as u8);
        packed.push(((size >> 8) & 0xff) as u8);
        packed.push(((size >> 16) & 0xff) as u8);
        packed.push(((size >> 24) & 0xff) as u8);
        for kind in [Stream_Kind::Memory, Stream_Kind::Bytes_Reader] {
            let mut ctx = stream_test_context(kind, &packed);
            let err = decompress_gzip_from_context(&mut ctx, -1, Options::default());
            assert!(err.is_ok(), "{} {:?}: {:?}", checked, kind, err);
            assert_eq!(ctx.output_bytes(), data, "{} {:?}", checked, kind);
            destroy_context(&mut ctx);
        }
        packed[40_000] ^= 0x55;
        let mut output = Vec::new();
        let err = decompress_gzip(&mut output, &packed, -1, Options::default());
        if checked {
            assert_eq!(err, Err(Error::GZIP(GZIP_Error::Header_CRC_Invalid)));
        } else {
            assert!(err.is_ok());
        }
    }
    return;
}

#[test]
fn zlib_demo_vector() {
    let zlib_demo: [u8; 245] = [
        120, 156, 101, 144, 77, 110, 131, 48, 16, 133, 215, 204, 41, 158, 44, 69, 73, 32, 148, 182,
        75, 35, 14, 208, 125, 47, 96, 185, 195, 143, 130, 13, 50, 38, 81, 84, 101, 213, 75, 116,
        215, 43, 246, 8, 53, 82, 126, 8, 181, 188, 152, 153, 111, 222, 147, 159, 123, 165, 247,
        170, 98, 24, 213, 88, 162, 198, 244, 157, 243, 16, 186, 115, 44, 75, 227, 5, 77, 115, 72,
        137, 222, 117, 122, 179, 197, 39, 69, 161, 170, 156, 50, 144, 5, 68, 130, 4, 49, 126, 127,
        190, 191, 144, 34, 19, 57, 69, 74, 235, 209, 140, 173, 242, 157, 155, 54, 158, 115, 162,
        168, 12, 181, 239, 246, 108, 17, 188, 174, 242, 224, 20, 13, 199, 198, 235, 250, 194, 166,
        129, 86, 3, 99, 157, 172, 37, 230, 62, 73, 129, 151, 252, 70, 211, 5, 77, 31, 104, 188,
        160, 113, 129, 215, 59, 205, 22, 52, 123, 160, 83, 142, 255, 242, 89, 123, 93, 149, 200,
        50, 188, 85, 54, 252, 18, 248, 192, 238, 228, 235, 198, 86, 224, 118, 224, 176, 113, 166,
        112, 67, 106, 227, 159, 122, 215, 88, 95, 110, 196, 123, 205, 183, 224, 98, 53, 8, 104,
        213, 234, 201, 147, 7, 248, 192, 14, 170, 29, 25, 171, 15, 18, 59, 138, 112, 63, 23, 205,
        110, 254, 136, 109, 78, 231, 63, 234, 138, 133, 204,
    ];
    let mut buf = Vec::new();
    let err = decompress_zlib(&mut buf, &zlib_demo, -1, Options::default());
    assert!(err.is_ok(), "zlib demo failed: {:?}", err);
    assert_eq!(buf.len(), 438);
    assert_eq!(&buf[68..71], &[240, 159, 152]);
    return;
}

#[test]
fn gzip_demo_vector() {
    let test: [u8; 63] = [
        0x1f, 0x8b, 0x08, 0x1c, 0xcb, 0x3b, 0x3a, 0x5a, 0x02, 0x03, 0x07, 0x00, 0x61, 0x62, 0x03,
        0x00, 0x63, 0x64, 0x65, 0x66, 0x69, 0x6c, 0x65, 0x6e, 0x61, 0x6d, 0x65, 0x00, 0x54, 0x68,
        0x69, 0x73, 0x20, 0x69, 0x73, 0x20, 0x61, 0x20, 0x63, 0x6f, 0x6d, 0x6d, 0x65, 0x6e, 0x74,
        0x00, 0x2b, 0x48, 0xac, 0xcc, 0xc9, 0x4f, 0x4c, 0x01, 0x00, 0x15, 0x6a, 0x2c, 0x42, 0x07,
        0x00, 0x00, 0x00,
    ];
    let mut buf = Vec::new();
    let err = decompress_gzip(&mut buf, &test, -1, Options::default());
    assert!(err.is_ok(), "gzip demo failed: {:?}", err);
    assert_eq!(buf, b"payload");
    return;
}

#[test]
fn literal_only_blocks() {
    struct De_Bruijn {
        k: usize,
        n: usize,
        a: [usize; 8],
        sequence: Vec<u8>,
    }
    fn step(d: &mut De_Bruijn, t: usize, p: usize) {
        if t > d.n {
            if d.n % p == 0 {
                let mut i = 1;
                while i <= p {
                    d.sequence.push((b'a' as usize + d.a[i]) as u8);
                    i += 1;
                }
            }
            return;
        }
        d.a[t] = d.a[t - p];
        step(d, t + 1, p);
        let mut j = d.a[t - p] + 1;
        while j < d.k {
            d.a[t] = j;
            step(d, t + 1, t);
            j += 1;
        }
    }
    for k in [4usize, 8, 16] {
        let mut d = De_Bruijn {
            k: k,
            n: 3,
            a: [0; 8],
            sequence: Vec::new(),
        };
        step(&mut d, 1, 1);
        d.sequence.push(d.sequence[0]);
        d.sequence.push(d.sequence[1]);
        let mut level_num = 1;
        while level_num <= 10 {
            let level = deflate_level_from_i32(level_num);
            for format in 0..2 {
                let mut packed = Vec::new();
                let err = if format == 0 {
                    compress_raw(
                        &mut packed,
                        &d.sequence,
                        level,
                        Options::default(),
                        Strategy::Default,
                    )
                } else {
                    compress_raw64(
                        &mut packed,
                        &d.sequence,
                        level,
                        Options::default(),
                        Strategy::Default,
                    )
                };
                assert!(
                    err.is_ok(),
                    "k={} {:?} format {}: {:?}",
                    k,
                    level,
                    format,
                    err
                );
                if packed.len() >= 2 {
                    let header = (packed[0] as u32) | ((packed[1] as u32) << 8);
                    let block_type = (header >> 1) & 3;
                    let distances = ((header >> 8) & 31) + 1;
                    assert_eq!(block_type, 2, "k={} {:?} format {}", k, level, format);
                    assert!(distances >= 2, "k={} {:?} format {}", k, level, format);
                }
                let mut unpacked = Vec::new();
                let unpack_err = if format == 0 {
                    decompress_raw(
                        &mut unpacked,
                        &packed,
                        d.sequence.len() as isize,
                        Options::default(),
                    )
                } else {
                    decompress_raw64(
                        &mut unpacked,
                        &packed,
                        d.sequence.len() as isize,
                        Options::default(),
                    )
                };
                assert!(
                    unpack_err.is_ok(),
                    "k={} {:?} format {}: {:?}",
                    k,
                    level,
                    format,
                    unpack_err
                );
                assert_eq!(unpacked, d.sequence);
            }
            level_num += 1;
        }
    }
    return;
}

pub struct Fixed_Writer<'a> {
    pub out: &'a mut Vec<u8>,
    pub bits: u64,
    pub count: u32,
}

impl<'a> Fixed_Writer<'a> {
    pub fn new(out: &'a mut Vec<u8>) -> Fixed_Writer<'a> {
        return Fixed_Writer {
            out: out,
            bits: 0,
            count: 0,
        };
    }
}

pub fn fixed_put(w: &mut Fixed_Writer, value: u32, count: u32) {
    w.bits |= (value as u64) << w.count;
    w.count += count;
    while w.count >= 8 {
        w.out.push((w.bits & 0xff) as u8);
        w.bits >>= 8;
        w.count -= 8;
    }
    return;
}

pub fn fixed_put_code(w: &mut Fixed_Writer, code: u32, count: u32) {
    let mut reversed: u32 = 0;
    let mut i = 0;
    while i < count {
        reversed |= ((code >> i) & 1) << (count - 1 - i);
        i += 1;
    }
    fixed_put(w, reversed, count);
    return;
}

pub fn fixed_put_symbol(w: &mut Fixed_Writer, symbol: u32) {
    if symbol <= 143 {
        fixed_put_code(w, 0x30 + symbol, 8);
    } else if symbol <= 255 {
        fixed_put_code(w, 0x190 + symbol - 144, 9);
    } else if symbol <= 279 {
        fixed_put_code(w, symbol - 256, 7);
    } else {
        fixed_put_code(w, 0xc0 + symbol - 280, 8);
    }
    return;
}

pub const FIXED_LENGTH_BASE: [u32; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
pub const FIXED_LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
pub const FIXED_DISTANCE_BASE: [u32; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
pub const FIXED_DISTANCE_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

pub fn fixed_put_match(w: &mut Fixed_Writer, length: u32, distance: u32) {
    let mut l: usize = 28;
    while FIXED_LENGTH_BASE[l] > length {
        l -= 1;
    }
    fixed_put_symbol(w, 257 + l as u32);
    fixed_put(w, length - FIXED_LENGTH_BASE[l], FIXED_LENGTH_EXTRA[l]);
    let mut d: usize = 29;
    while FIXED_DISTANCE_BASE[d] > distance {
        d -= 1;
    }
    fixed_put_code(w, d as u32, 5);
    fixed_put(
        w,
        distance - FIXED_DISTANCE_BASE[d],
        FIXED_DISTANCE_EXTRA[d],
    );
    return;
}

pub fn fixed_zlib_pack(data: &[u8], out: &mut Vec<u8>, stored_tail: &[u8]) {
    out.push(0x78);
    out.push(0x01);
    {
        let mut w = Fixed_Writer::new(out);
        fixed_put(&mut w, if stored_tail.len() > 0 { 0b010 } else { 0b011 }, 3);
        let mut i = 0;
        while i < data.len() {
            let mut length = 0;
            if i >= 777 {
                while length < 258
                    && i + length < data.len()
                    && data[i + length] == data[i + length - 777]
                {
                    length += 1;
                }
            }
            if length >= 3 {
                fixed_put_match(&mut w, length as u32, 777);
                i += length;
            } else {
                fixed_put_symbol(&mut w, data[i] as u32);
                i += 1;
            }
        }
        fixed_put_symbol(&mut w, 256);
        if stored_tail.len() > 0 {
            fixed_put(&mut w, 0b001, 3);
            let pad = (8 - (w.count & 7)) & 7;
            fixed_put(&mut w, 0, pad);
            let n = stored_tail.len() as u16;
            let inv = !n;
            w.out.push((n & 0xff) as u8);
            w.out.push((n >> 8) as u8);
            w.out.push((inv & 0xff) as u8);
            w.out.push((inv >> 8) as u8);
        } else {
            fixed_put(&mut w, 0, 7);
        }
    }
    if stored_tail.len() > 0 {
        out.extend_from_slice(stored_tail);
    }
    let mut adler = crate::checksum::adler32(data, 1);
    if stored_tail.len() > 0 {
        adler = crate::checksum::adler32(stored_tail, adler);
    }
    out.push(((adler >> 24) & 0xff) as u8);
    out.push(((adler >> 16) & 0xff) as u8);
    out.push(((adler >> 8) & 0xff) as u8);
    out.push((adler & 0xff) as u8);
    return;
}

pub fn d64_test_data(kind: usize, size: usize, data: &mut Vec<u8>) {
    let mut state: u64 = 0x1234_5678_9abc_def0 ^ ((kind as u64) << 32) ^ (size as u64);
    match kind {
        0 => {
            while data.len() < size {
                data.push((lcg_next(&mut state) >> 24) as u8);
            }
        }
        1 => {
            data.resize(size, 0);
        }
        2 => {
            let mut period = 1 + (lcg_next(&mut state) as usize % 70000);
            if period == 0 {
                period = 1;
            }
            let mut i = 0;
            while i < size {
                if i < period {
                    data.push((lcg_next(&mut state) >> 24) as u8);
                } else {
                    let v = data[i - period];
                    data.push(v);
                }
                i += 1;
            }
        }
        _ => {
            while data.len() < size {
                let choice = lcg_next(&mut state) % 4;
                if choice == 0 {
                    let count = lcg_next(&mut state) % 2000;
                    let mut k = 0;
                    while k < count {
                        data.push(b'a' + (lcg_next(&mut state) % 6) as u8);
                        k += 1;
                    }
                } else if choice == 1 {
                    let count = lcg_next(&mut state) % 80000;
                    let mut k = 0;
                    while k < count {
                        data.push(0);
                        k += 1;
                    }
                } else if data.len() > 0 {
                    let maxd = if data.len() < 65536 {
                        data.len()
                    } else {
                        65536
                    };
                    let distance = 1 + (lcg_next(&mut state) as usize % maxd);
                    let count = lcg_next(&mut state) % 70000;
                    let mut k = 0;
                    while k < count {
                        let v = data[data.len() - distance];
                        data.push(v);
                        k += 1;
                    }
                }
            }
            data.truncate(size);
        }
    }
    return;
}

pub fn d64_mutate(data: &mut Vec<u8>) {
    if data.is_empty() {
        return;
    }
    let mut state: u64 = 0xfeed_face_cafe_beef ^ (data.len() as u64);
    let count = 1 + lcg_next(&mut state) % 4;
    let mut m = 0;
    while m < count {
        let choice = lcg_next(&mut state) % 4;
        if choice == 0 {
            let i = lcg_next(&mut state) as usize % data.len();
            data[i] ^= 1 << (lcg_next(&mut state) % 8);
        } else if choice == 1 {
            let i = lcg_next(&mut state) as usize % data.len();
            data[i] = (lcg_next(&mut state) >> 24) as u8;
        } else if choice == 2 {
            let new_len = lcg_next(&mut state) as usize % (data.len() + 1);
            data.truncate(new_len);
            if data.is_empty() {
                return;
            }
        } else {
            let i = lcg_next(&mut state) as usize % data.len();
            let mut n = 1 + lcg_next(&mut state) as usize % 16;
            if n > data.len() - i {
                n = data.len() - i;
            }
            let mut j = 0;
            while j < n {
                data[i + j] = if lcg_next(&mut state) % 2 == 0 {
                    0xff
                } else {
                    0
                };
                j += 1;
            }
        }
        m += 1;
    }
    return;
}

pub struct Stall_Reader {
    pub data: Vec<u8>,
    pub position: usize,
    pub fail: IoError,
    pub chunk: usize,
    pub hiccups: usize,
    pub pending: usize,
    pub seekable: bool,
}

impl Stall_Reader {
    pub fn new(data: &[u8], fail: IoError, chunk: usize, hiccups: usize) -> Stall_Reader {
        return Stall_Reader {
            data: data.to_vec(),
            position: 0,
            fail: fail,
            chunk: chunk,
            hiccups: hiccups,
            pending: 0,
            seekable: false,
        };
    }
}

impl Stream for Stall_Reader {
    fn read(&mut self, p: &mut [u8]) -> (usize, IoError) {
        if self.position < self.data.len() {
            if self.pending < self.hiccups {
                self.pending += 1;
                return (0, IoError::None);
            }
            self.pending = 0;
            let mut limit = self.data.len() - self.position;
            if self.chunk > 0 && limit > self.chunk {
                limit = self.chunk;
            }
            if limit > p.len() {
                limit = p.len();
            }
            let mut i = 0;
            while i < limit {
                p[i] = self.data[self.position + i];
                i += 1;
            }
            self.position += limit;
            return (limit, IoError::None);
        }
        return (0, self.fail);
    }
    fn write(&mut self, _p: &[u8]) -> (usize, IoError) {
        return (0, IoError::Unsupported);
    }
    fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, IoError) {
        if !self.seekable {
            return (0, IoError::Unsupported);
        }
        let base: i64;
        match whence {
            Seek_From::Start => base = 0,
            Seek_From::Current => base = self.position as i64,
            Seek_From::End => base = self.data.len() as i64,
        }
        let target = base + offset;
        if target < 0 {
            return (0, IoError::Invalid_Offset);
        }
        if target > self.data.len() as i64 {
            self.position = self.data.len();
        } else {
            self.position = target as usize;
        }
        return (target, IoError::None);
    }
    fn size(&mut self) -> (i64, IoError) {
        if !self.seekable {
            return (0, IoError::Unsupported);
        }
        return (self.data.len() as i64, IoError::None);
    }
    fn query(&mut self) -> Stream_Mode_Set {
        let mut modes = Stream_Mode_Set(0);
        modes.insert(Stream_Mode::Read);
        modes.insert(Stream_Mode::Query);
        if self.seekable {
            modes.insert(Stream_Mode::Seek);
            modes.insert(Stream_Mode::Size);
        }
        return modes;
    }
}

#[test]
fn zlib_header_level() {
    let text = b"\x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin!";
    let cases: [(Deflate_Level, u8); 7] = [
        (Deflate_Level::Stored, 0),
        (Deflate_Level::Level_1, 0),
        (Deflate_Level::Level_2, 1),
        (Deflate_Level::Level_5, 1),
        (Deflate_Level::Level_6, 2),
        (Deflate_Level::Level_7, 3),
        (Deflate_Level::Level_10, 3),
    ];
    for item in cases {
        let level = item.0;
        let flevel = item.1;
        let mut packed = Vec::new();
        assert!(compress_zlib(
            &mut packed,
            text,
            level,
            Options::default(),
            Strategy::Default
        )
        .is_ok());
        let sink = {
            let mut sink = Vec::new();
            let result = {
                let mut aw = Append_Writer {
                    out: &mut sink,
                    fail_at: -1,
                };
                let init = writer_init(
                    &mut aw,
                    Format::Zlib,
                    level,
                    Options::default(),
                    Strategy::Default,
                );
                match init {
                    Ok(mut dw) => {
                        let w = writer_write(&mut dw, text);
                        let f = writer_finish(&mut dw);
                        writer_destroy(&mut dw);
                        match w {
                            Ok(_) => f,
                            Err(err) => Err(err),
                        }
                    }
                    Err(err) => Err(err),
                }
            };
            assert!(result.is_ok(), "{:?}: {:?}", level, result);
            sink
        };
        for out in [&packed, &sink] {
            let header = ((out[0] as u16) << 8) | out[1] as u16;
            assert!(out.len() > 2, "{:?}: too short", level);
            assert_eq!(out[0], 0x78, "{:?}", level);
            assert_eq!(out[1] >> 6, flevel, "{:?}", level);
            assert_eq!(header % 31, 0, "{:?}", level);
            let mut unpacked = Vec::new();
            let err = decompress_zlib(&mut unpacked, out, -1, Options::default());
            assert!(err.is_ok() && unpacked == text, "{:?}: {:?}", level, err);
        }
    }
    return;
}

pub fn is_general_error<T>(result: &Result<T, Error>, want: General_Error) -> bool {
    match result {
        Ok(_) => return false,
        Err(value) => match value {
            Error::General(general) => return *general == want,
            Error::Deflate(_) => return false,
            Error::ZLIB(_) => return false,
            Error::GZIP(_) => return false,
            Error::Io(_) => return false,
        },
    }
}
