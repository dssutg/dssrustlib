use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::deflate_test::*;
use crate::inflate::*;
use crate::inflate_test::sinks_check;
use std::vec::Vec;

const D64_TEST_LEVELS: [Deflate_Level; 7] = [
    Deflate_Level::Stored,
    Deflate_Level::Level_1,
    Deflate_Level::Level_2,
    Deflate_Level::Level_5,
    Deflate_Level::Level_6,
    Deflate_Level::Level_9,
    Deflate_Level::Level_10,
];

const D64_LENGTH_BASE: [i32; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const D64_LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const D64_DISTANCE_BASE: [i32; 32] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577, 32769, 49153,
];
const D64_DISTANCE_EXTRA: [u32; 32] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13, 14, 14,
];
const D64_PRECODE_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum D64_Format {
    Deflate,
    Deflate64,
}

struct D64_Bits {
    buf: Vec<u8>,
    acc: u64,
    n: u32,
}

impl D64_Bits {
    fn new() -> D64_Bits {
        return D64_Bits {
            buf: Vec::new(),
            acc: 0,
            n: 0,
        };
    }
}

struct D64_Code {
    lit_len: [u8; 288],
    lit_code: [u32; 288],
    dist_len: [u8; 32],
    dist_code: [u32; 32],
}

impl D64_Code {
    fn new() -> D64_Code {
        return D64_Code {
            lit_len: [0; 288],
            lit_code: [0; 288],
            dist_len: [0; 32],
            dist_code: [0; 32],
        };
    }
}

fn d64_put(b: &mut D64_Bits, v: u64, n: u32) {
    if n == 0 {
        return;
    }
    let mask = if n >= 64 { u64::MAX } else { (1u64 << n) - 1 };
    b.acc |= (v & mask) << b.n;
    b.n += n;
    while b.n >= 8 {
        b.buf.push((b.acc & 0xff) as u8);
        b.acc >>= 8;
        b.n -= 8;
    }
    return;
}

fn d64_put_code(b: &mut D64_Bits, code: u32, length: u8) {
    let mut reversed: u64 = 0;
    let mut i = 0u32;
    while i < length as u32 {
        reversed = (reversed << 1) | (((code >> i) & 1) as u64);
        i += 1;
    }
    d64_put(b, reversed, length as u32);
    return;
}

fn d64_align(b: &mut D64_Bits) {
    if b.n > 0 {
        d64_put(b, 0, 8 - b.n);
    }
    return;
}

fn d64_canonical(lengths: &[u8], codes: &mut [u32]) {
    let mut count = [0u32; 16];
    for l in lengths {
        count[*l as usize] += 1;
    }
    count[0] = 0;
    let mut next_code = [0u32; 16];
    let mut code: u32 = 0;
    let mut bits = 1;
    while bits < 16 {
        code = (code + count[bits - 1]) << 1;
        next_code[bits] = code;
        bits += 1;
    }
    let mut i = 0;
    while i < lengths.len() {
        let l = lengths[i] as usize;
        if l != 0 {
            codes[i] = next_code[l];
            next_code[l] += 1;
        }
        i += 1;
    }
    return;
}

fn d64_fixed_code(c: &mut D64_Code) {
    let mut i = 0;
    while i < 288 {
        if i < 144 {
            c.lit_len[i] = 8;
        } else if i < 256 {
            c.lit_len[i] = 9;
        } else if i < 280 {
            c.lit_len[i] = 7;
        } else {
            c.lit_len[i] = 8;
        }
        i += 1;
    }
    i = 0;
    while i < 32 {
        c.dist_len[i] = 5;
        i += 1;
    }
    d64_canonical(&c.lit_len, &mut c.lit_code);
    d64_canonical(&c.dist_len, &mut c.dist_code);
    return;
}

fn d64_put_literal(b: &mut D64_Bits, c: &D64_Code, symbol: usize) {
    d64_put_code(b, c.lit_code[symbol], c.lit_len[symbol]);
    return;
}

fn d64_put_match(
    b: &mut D64_Bits,
    c: &D64_Code,
    length_symbol: usize,
    length_extra: u64,
    distance_symbol: usize,
    distance_extra: u64,
    format: D64_Format,
) {
    d64_put_code(b, c.lit_code[length_symbol], c.lit_len[length_symbol]);
    if format == D64_Format::Deflate64 && length_symbol == 285 {
        d64_put(b, length_extra, 16);
    } else {
        d64_put(b, length_extra, D64_LENGTH_EXTRA[length_symbol - 257]);
    }
    d64_put_code(b, c.dist_code[distance_symbol], c.dist_len[distance_symbol]);
    d64_put(b, distance_extra, D64_DISTANCE_EXTRA[distance_symbol]);
    return;
}

fn d64_put_stored(b: &mut D64_Bits, final_block: bool, data: &[u8]) {
    d64_put(b, if final_block { 1 } else { 0 }, 1);
    d64_put(b, 0, 2);
    d64_align(b);
    d64_put(b, data.len() as u64, 16);
    d64_put(b, (!(data.len() as u16)) as u64, 16);
    for x in data {
        d64_put(b, *x as u64, 8);
    }
    return;
}

struct D64_Ref_Reader<'a> {
    data: &'a [u8],
    bit: usize,
}

struct D64_Ref_Huffman {
    count: [i32; 16],
    symbol: [i32; 320],
    codes: i32,
    left: i32,
}

impl D64_Ref_Huffman {
    fn new() -> D64_Ref_Huffman {
        return D64_Ref_Huffman {
            count: [0; 16],
            symbol: [0; 320],
            codes: 0,
            left: 0,
        };
    }
}

fn d64_ref_bits(r: &mut D64_Ref_Reader, n: usize) -> Option<i32> {
    if r.bit + n > r.data.len() * 8 {
        return None;
    }
    let mut v: i32 = 0;
    let mut i = 0;
    while i < n {
        let bit = (r.data[(r.bit + i) >> 3] >> ((r.bit + i) & 7)) & 1;
        v |= (bit as i32) << i;
        i += 1;
    }
    r.bit += n;
    return Some(v);
}

fn d64_ref_build(h: &mut D64_Ref_Huffman, lengths: &[u8]) {
    h.count = [0; 16];
    for l in lengths {
        h.count[*l as usize] += 1;
    }
    h.codes = lengths.len() as i32 - h.count[0];
    h.left = 1;
    let mut length = 1;
    while length <= 15 {
        h.left <<= 1;
        h.left -= h.count[length];
        if h.left < 0 {
            return;
        }
        length += 1;
    }
    let mut offsets = [0i32; 16];
    length = 1;
    while length < 15 {
        offsets[length + 1] = offsets[length] + h.count[length];
        length += 1;
    }
    let mut symbol = 0;
    while symbol < lengths.len() {
        let l = lengths[symbol] as usize;
        if l != 0 {
            h.symbol[offsets[l] as usize] = symbol as i32;
            offsets[l] += 1;
        }
        symbol += 1;
    }
    return;
}

fn d64_ref_usable(h: &D64_Ref_Huffman, allow_empty: bool) -> bool {
    if h.left < 0 {
        return false;
    }
    if h.left == 0 {
        return true;
    }
    if h.codes == 0 {
        return allow_empty;
    }
    return h.codes == 1 && h.count[1] == 1;
}

fn d64_ref_decode(r: &mut D64_Ref_Reader, h: &D64_Ref_Huffman) -> Option<i32> {
    let mut code: i32 = 0;
    let mut first: i32 = 0;
    let mut index: i32 = 0;
    let mut length = 1;
    while length <= 15 {
        let bit = match d64_ref_bits(r, 1) {
            Some(v) => v,
            None => return None,
        };
        code |= bit;
        let count = h.count[length];
        if code - count < first {
            return Some(h.symbol[(index + (code - first)) as usize]);
        }
        index += count;
        first += count;
        first <<= 1;
        code <<= 1;
        length += 1;
    }
    return None;
}

fn d64_ref_inflate(data: &[u8], format: D64_Format, out: &mut Vec<u8>, strict: bool) -> bool {
    let mut r = D64_Ref_Reader { data: data, bit: 0 };
    let distance_symbols: i32 = if format == D64_Format::Deflate64 {
        32
    } else {
        30
    };
    loop {
        let last = match d64_ref_bits(&mut r, 1) {
            Some(v) => v,
            None => return false,
        };
        let btype = match d64_ref_bits(&mut r, 2) {
            Some(v) => v,
            None => return false,
        };
        let mut lit = D64_Ref_Huffman::new();
        let mut dist = D64_Ref_Huffman::new();
        if btype == 0 {
            r.bit = (r.bit + 7) & !7;
            let length = match d64_ref_bits(&mut r, 16) {
                Some(v) => v,
                None => return false,
            };
            let nlength = match d64_ref_bits(&mut r, 16) {
                Some(v) => v,
                None => return false,
            };
            if length != ((!nlength) & 0xffff) || r.bit / 8 + length as usize > data.len() {
                return false;
            }
            let start = r.bit / 8;
            out.extend_from_slice(&data[start..start + length as usize]);
            r.bit += 8 * length as usize;
            if last != 0 {
                return true;
            }
            continue;
        } else if btype == 1 {
            let mut c = D64_Code::new();
            d64_fixed_code(&mut c);
            d64_ref_build(&mut lit, &c.lit_len);
            d64_ref_build(&mut dist, &c.dist_len);
        } else if btype == 2 {
            let hlit = 257
                + match d64_ref_bits(&mut r, 5) {
                    Some(v) => v,
                    None => return false,
                };
            let hdist = 1 + match d64_ref_bits(&mut r, 5) {
                Some(v) => v,
                None => return false,
            };
            let hclen = 4 + match d64_ref_bits(&mut r, 4) {
                Some(v) => v,
                None => return false,
            };
            if hlit > 286 || hdist > distance_symbols {
                return false;
            }
            let mut precode_lengths = [0u8; 19];
            let mut i = 0;
            while i < hclen {
                precode_lengths[D64_PRECODE_ORDER[i as usize]] = match d64_ref_bits(&mut r, 3) {
                    Some(v) => v as u8,
                    None => return false,
                };
                i += 1;
            }
            let mut precode = D64_Ref_Huffman::new();
            d64_ref_build(&mut precode, &precode_lengths);
            if precode.left != 0 {
                return false;
            }
            let mut lengths = [0u8; 320];
            let total = hlit + hdist;
            let mut n: i32 = 0;
            while n < total {
                let symbol = match d64_ref_decode(&mut r, &precode) {
                    Some(v) => v,
                    None => return false,
                };
                let mut value: u8 = 0;
                let repeat: i32;
                if symbol == 16 {
                    if n == 0 {
                        return false;
                    }
                    value = lengths[(n - 1) as usize];
                    repeat = 3 + match d64_ref_bits(&mut r, 2) {
                        Some(v) => v,
                        None => return false,
                    };
                } else if symbol == 17 {
                    repeat = 3 + match d64_ref_bits(&mut r, 3) {
                        Some(v) => v,
                        None => return false,
                    };
                } else if symbol == 18 {
                    repeat = 11
                        + match d64_ref_bits(&mut r, 7) {
                            Some(v) => v,
                            None => return false,
                        };
                } else {
                    lengths[n as usize] = symbol as u8;
                    n += 1;
                    continue;
                }
                if n + repeat > total {
                    return false;
                }
                let mut k = 0;
                while k < repeat {
                    lengths[n as usize] = value;
                    n += 1;
                    k += 1;
                }
            }
            if lengths[256] == 0 {
                return false;
            }
            d64_ref_build(&mut lit, &lengths[..hlit as usize]);
            d64_ref_build(&mut dist, &lengths[hlit as usize..(hlit + hdist) as usize]);
            if !d64_ref_usable(&lit, false) || !d64_ref_usable(&dist, !strict) {
                return false;
            }
        } else {
            return false;
        }
        loop {
            let symbol = match d64_ref_decode(&mut r, &lit) {
                Some(v) => v,
                None => return false,
            };
            if symbol < 256 {
                out.push(symbol as u8);
                continue;
            }
            if symbol == 256 {
                break;
            }
            if symbol >= 286 {
                return false;
            }
            let length: i32;
            if format == D64_Format::Deflate64 && symbol == 285 {
                length = 3 + match d64_ref_bits(&mut r, 16) {
                    Some(v) => v,
                    None => return false,
                };
            } else {
                let extra = D64_LENGTH_EXTRA[(symbol - 257) as usize] as usize;
                length = D64_LENGTH_BASE[(symbol - 257) as usize]
                    + match d64_ref_bits(&mut r, extra) {
                        Some(v) => v,
                        None => return false,
                    };
            }
            let distance_symbol = match d64_ref_decode(&mut r, &dist) {
                Some(v) => v,
                None => return false,
            };
            if distance_symbol >= distance_symbols {
                return false;
            }
            let distance_extra = D64_DISTANCE_EXTRA[distance_symbol as usize] as usize;
            let distance = D64_DISTANCE_BASE[distance_symbol as usize]
                + match d64_ref_bits(&mut r, distance_extra) {
                    Some(v) => v,
                    None => return false,
                };
            if distance > out.len() as i32 {
                return false;
            }
            let mut k = 0;
            while k < length {
                let v = out[out.len() - distance as usize];
                out.push(v);
                k += 1;
            }
        }
        if last != 0 {
            return true;
        }
    }
}

fn unpack_raw_into(
    format: D64_Format,
    kind: Stream_Kind,
    input: &[u8],
    expected: isize,
    limit: isize,
) -> (Result<(), Error>, Vec<u8>) {
    let mut ctx = stream_test_context(kind, input);
    let mut options = Options::default();
    options.max_output_size = limit;
    let result = if format == D64_Format::Deflate {
        decompress_raw_from_context(&mut ctx, expected, options)
    } else {
        decompress_raw64_from_context(&mut ctx, expected, options)
    };
    let out = match ctx.output.take() {
        Some(buffer) => buffer,
        None => Vec::new(),
    };
    destroy_context(&mut ctx);
    return (result, out);
}

fn d64_unpack(
    format: D64_Format,
    kind: Stream_Kind,
    input: &[u8],
    expected: isize,
    limit: isize,
    check_sinks: bool,
) -> (Result<(), Error>, Vec<u8>) {
    if check_sinks {
        let mut options = Options::default();
        options.max_output_size = limit;
        sinks_check(
            "d64",
            if format == D64_Format::Deflate64 {
                Format::Raw64
            } else {
                Format::Raw
            },
            kind,
            input,
            expected,
            options,
        );
    }
    return unpack_raw_into(format, kind, input, expected, limit);
}

fn d64_round_trip(name: &str, data: &[u8], levels: &[Deflate_Level], sizes: bool) {
    for level in levels {
        let mut packed = Vec::new();
        let err = compress_raw64(
            &mut packed,
            data,
            *level,
            Options::default(),
            Strategy::Default,
        );
        assert!(err.is_ok(), "{}, {:?}: {:?}", name, level, err);
        assert!(
            packed.len() as isize <= compress_raw64_bound(data.len() as isize),
            "{}, {:?} over bound",
            name,
            level
        );
        for kind in STREAM_KINDS {
            let (unpack_err, output) = d64_unpack(
                D64_Format::Deflate64,
                kind,
                &packed,
                -1,
                COMPRESS_OUTPUT_ALLOCATE_MAX,
                false,
            );
            assert!(
                unpack_err.is_ok(),
                "{}, {:?}, {:?}: {:?}",
                name,
                level,
                kind,
                unpack_err
            );
            assert_eq!(output, data, "{}, {:?}, {:?}", name, level, kind);
        }
        let mut reference = Vec::new();
        let ok = d64_ref_inflate(&packed, D64_Format::Deflate64, &mut reference, true);
        assert!(
            ok && reference == data,
            "{}, {:?}: reference decoder disagrees",
            name,
            level
        );
        let _ = sizes;
    }
    return;
}

#[test]
fn deflate64_round_trip() {
    let shapes = [0usize, 1, 2, 3];
    let sizes = [0usize, 1, 10, 100, 70_000];
    let levels = [
        Deflate_Level::Stored,
        Deflate_Level::Level_1,
        Deflate_Level::Level_6,
        Deflate_Level::Level_10,
    ];
    for shape in shapes {
        for size in sizes {
            let mut data = Vec::new();
            d64_test_data(shape, size, &mut data);
            let name = format!("shape{}", shape);
            d64_round_trip(&name, &data, &levels, true);
        }
    }
    let mut big = Vec::new();
    d64_test_data(3, 300_000, &mut big);
    d64_round_trip(
        "mixed300k",
        &big,
        &[Deflate_Level::Level_1, Deflate_Level::Level_6],
        true,
    );
    return;
}

#[test]
fn deflate64_far_distances() {
    let mut state: u64 = 0xabc;
    for period in [32768usize, 32769, 40000, 49152, 49153, 65535, 65536] {
        let mut data = vec![0u8; 3 * period];
        let mut i = 0;
        while i < period {
            data[i] = (lcg_next(&mut state) >> 24) as u8;
            i += 1;
        }
        while i < data.len() {
            data[i] = data[i - period];
            i += 1;
        }
        for level in [
            Deflate_Level::Level_1,
            Deflate_Level::Level_6,
            Deflate_Level::Level_10,
        ] {
            let mut packed = Vec::new();
            assert!(compress_raw64(
                &mut packed,
                &data,
                level,
                Options::default(),
                Strategy::Default
            )
            .is_ok());
            let slack = if level == Deflate_Level::Level_1 {
                period / 2
            } else {
                period / 8
            };
            assert!(
                packed.len() < period + slack,
                "period {} {:?}: {} bytes",
                period,
                level,
                packed.len()
            );
            let mut output = Vec::new();
            assert!(decompress_raw64(&mut output, &packed, -1, Options::default()).is_ok());
            assert_eq!(output, data, "period {} {:?}", period, level);
        }
    }
    return;
}

#[test]
fn deflate64_long_matches() {
    let data = vec![0u8; 1 << 20];
    for level in D64_TEST_LEVELS {
        if level == Deflate_Level::Stored {
            continue;
        }
        let mut packed = Vec::new();
        assert!(compress_raw64(
            &mut packed,
            &data,
            level,
            Options::default(),
            Strategy::Default
        )
        .is_ok());
        assert!(
            packed.len() < 400,
            "{:?}: {} bytes for 1 MiB of zeros",
            level,
            packed.len()
        );
        let mut output = Vec::new();
        assert!(decompress_raw64(&mut output, &packed, -1, Options::default()).is_ok());
        assert_eq!(output, data, "{:?}", level);
    }
    return;
}

#[test]
fn deflate64_slice_api() {
    let mut data = Vec::new();
    d64_test_data(3, 200_000, &mut data);
    let mut s = Deflate64::default();
    let bound = compress_raw64_bound(data.len() as isize);
    assert_eq!(bound, compress_raw_bound(data.len() as isize));
    let mut out = vec![0u8; bound as usize];
    let written = compress_raw64_to_slice(
        &mut s,
        &mut out,
        &data,
        Deflate_Level::Level_9,
        Options::default(),
        Strategy::Default,
    )
    .unwrap();
    let mut output = Vec::new();
    assert!(decompress_raw64(&mut output, &out[..written], -1, Options::default()).is_ok());
    assert_eq!(output, data);
    let exact = compress_raw64_to_slice(
        &mut s,
        &mut out[..written],
        &data,
        Deflate_Level::Level_9,
        Options::default(),
        Strategy::Default,
    );
    assert_eq!(exact, Ok(written));
    let short = compress_raw64_to_slice(
        &mut s,
        &mut out[..written - 1],
        &data,
        Deflate_Level::Level_9,
        Options::default(),
        Strategy::Default,
    );
    assert_eq!(short, Err(Error::General(General_Error::Output_Too_Short)));
    return;
}

fn d64_check_both(
    name: &str,
    stream: &[u8],
    expected_64: &[u8],
    err_64: Option<Error>,
    err_8: Option<Error>,
    check_8: bool,
) {
    for kind in STREAM_KINDS {
        let (err, output) = d64_unpack(
            D64_Format::Deflate64,
            kind,
            stream,
            -1,
            COMPRESS_OUTPUT_ALLOCATE_MAX,
            false,
        );
        let got = match err {
            Ok(()) => None,
            Err(e) => Some(e),
        };
        assert_eq!(
            got, err_64,
            "{}, {:?}: inflate64 returned {:?}, expected {:?}",
            name, kind, got, err_64
        );
        if err_64.is_none() {
            assert_eq!(output, expected_64, "{}, {:?}: output differs", name, kind);
        }
        if check_8 {
            let (err8, _output8) = d64_unpack(
                D64_Format::Deflate,
                kind,
                stream,
                -1,
                COMPRESS_OUTPUT_ALLOCATE_MAX,
                false,
            );
            let got8 = match err8 {
                Ok(()) => None,
                Err(e) => Some(e),
            };
            assert_eq!(
                got8, err_8,
                "{}, {:?}: inflate returned {:?}, expected {:?}",
                name, kind, got8, err_8
            );
        }
    }
    let mut reference = Vec::new();
    let ok = d64_ref_inflate(stream, D64_Format::Deflate64, &mut reference, false);
    assert_eq!(
        ok,
        err_64.is_none(),
        "{}: reference decoder ok {}",
        name,
        ok
    );
    if ok && err_64.is_none() {
        assert_eq!(reference, expected_64, "{}: reference output differs", name);
    }
    return;
}

#[test]
fn deflate64_fixed_far_distances() {
    let mut state: u64 = 0x111;
    let mut prefix = vec![0u8; 65536];
    let mut i = 0;
    while i < prefix.len() {
        prefix[i] = (lcg_next(&mut state) >> 24) as u8;
        i += 1;
    }
    let mut c = D64_Code::new();
    d64_fixed_code(&mut c);
    for distance in [32769usize, 40000, 49152, 49153, 65536] {
        let mut b = D64_Bits::new();
        d64_put_stored(&mut b, false, &prefix[..65535]);
        d64_put_stored(&mut b, false, &prefix[65535..]);
        d64_put(&mut b, 1, 1);
        d64_put(&mut b, 1, 2);
        let symbol = if distance > 49152 { 31 } else { 30 };
        d64_put_match(
            &mut b,
            &c,
            284,
            31,
            symbol,
            (distance - D64_DISTANCE_BASE[symbol] as usize) as u64,
            D64_Format::Deflate64,
        );
        d64_put_literal(&mut b, &c, 256);
        d64_align(&mut b);
        let mut expected = prefix.clone();
        let mut k = 0;
        while k < 258 {
            let v = expected[expected.len() - distance];
            expected.push(v);
            k += 1;
        }
        d64_check_both(
            "fixed far distance",
            &b.buf,
            &expected,
            None,
            Some(Error::Deflate(Deflate_Error::Bad_Huffman_Code)),
            true,
        );
    }
    {
        let mut b = D64_Bits::new();
        d64_put_stored(&mut b, false, &prefix[..40000]);
        d64_put(&mut b, 1, 1);
        d64_put(&mut b, 1, 2);
        d64_put_match(
            &mut b,
            &c,
            257,
            0,
            30,
            (40001 - 32769) as u64,
            D64_Format::Deflate64,
        );
        d64_put_literal(&mut b, &c, 256);
        d64_align(&mut b);
        d64_check_both(
            "distance past the start",
            &b.buf,
            &[],
            Some(Error::Deflate(Deflate_Error::Bad_Distance)),
            Some(Error::Deflate(Deflate_Error::Bad_Huffman_Code)),
            true,
        );
    }
    return;
}

#[test]
fn deflate64_length_285() {
    let mut c = D64_Code::new();
    d64_fixed_code(&mut c);
    for extra in [0u64, 1, 255, 256, 65534, 65535] {
        let mut b = D64_Bits::new();
        d64_put(&mut b, 1, 1);
        d64_put(&mut b, 1, 2);
        d64_put_literal(&mut b, &c, b'a' as usize);
        d64_put_literal(&mut b, &c, b'b' as usize);
        d64_put_match(&mut b, &c, 285, extra, 1, 0, D64_Format::Deflate64);
        d64_put_match(&mut b, &c, 285, extra, 0, 0, D64_Format::Deflate64);
        d64_put_literal(&mut b, &c, 256);
        d64_align(&mut b);
        let mut expected = b"ab".to_vec();
        let mut k = 0;
        while k < 3 + extra as usize {
            let v = expected[expected.len() - 2];
            expected.push(v);
            k += 1;
        }
        k = 0;
        while k < 3 + extra as usize {
            let v = expected[expected.len() - 1];
            expected.push(v);
            k += 1;
        }
        d64_check_both("length 285", &b.buf, &expected, None, None, false);
        let mut output8 = Vec::new();
        if decompress_raw(&mut output8, &b.buf, -1, Options::default()).is_ok() {
            assert!(
                output8 != expected,
                "extra {}: method 8 decoded code 285 like Deflate64",
                extra
            );
        }
    }
    {
        let mut b = D64_Bits::new();
        d64_put(&mut b, 1, 1);
        d64_put(&mut b, 1, 2);
        d64_put_literal(&mut b, &c, b'z' as usize);
        d64_put_match(&mut b, &c, 284, 31, 0, 0, D64_Format::Deflate64);
        d64_put_literal(&mut b, &c, 256);
        d64_align(&mut b);
        let expected = vec![b'z'; 259];
        d64_check_both("length 258 as 284", &b.buf, &expected, None, None, true);
    }
    return;
}

fn d64_dynamic_header(b: &mut D64_Bits, c: &mut D64_Code, hdist: usize, distance_lengths: &[u8]) {
    let mut lit_len = [0u8; 286];
    let mut i = 0;
    while i < 254 {
        lit_len[i] = 8;
        i += 1;
    }
    lit_len[254] = 9;
    lit_len[255] = 9;
    lit_len[256] = 9;
    lit_len[285] = 9;
    *c = D64_Code::new();
    let mut k = 0;
    while k < 286 {
        c.lit_len[k] = lit_len[k];
        k += 1;
    }
    k = 0;
    while k < hdist {
        c.dist_len[k] = distance_lengths[k];
        k += 1;
    }
    d64_canonical(&c.lit_len, &mut c.lit_code);
    d64_canonical(&c.dist_len[..hdist], &mut c.dist_code[..hdist]);
    let mut pre_len = [0u8; 19];
    for symbol in [0usize, 1, 2, 5, 8, 9, 17, 18] {
        pre_len[symbol] = 3;
    }
    let mut pre_code = [0u32; 19];
    d64_canonical(&pre_len, &mut pre_code);
    d64_put(b, 2, 2);
    d64_put(b, (286 - 257) as u64, 5);
    d64_put(b, (hdist - 1) as u64, 5);
    d64_put(b, (19 - 4) as u64, 4);
    i = 0;
    while i < 19 {
        d64_put(b, pre_len[D64_PRECODE_ORDER[i]] as u64, 3);
        i += 1;
    }
    i = 0;
    while i < 254 {
        d64_put_code(b, pre_code[8], 3);
        i += 1;
    }
    i = 0;
    while i < 3 {
        d64_put_code(b, pre_code[9], 3);
        i += 1;
    }
    d64_put_code(b, pre_code[18], 3);
    d64_put(b, (28 - 11) as u64, 7);
    d64_put_code(b, pre_code[9], 3);
    for l in distance_lengths {
        d64_put_code(b, pre_code[*l as usize], 3);
    }
    return;
}

#[test]
fn deflate64_dynamic_32_distance_codes() {
    let mut state: u64 = 0x222;
    let mut prefix = vec![0u8; 50000];
    let mut i = 0;
    while i < prefix.len() {
        prefix[i] = (lcg_next(&mut state) >> 24) as u8;
        i += 1;
    }
    let distance_lengths = [5u8; 32];
    let mut c = D64_Code::new();
    let mut b = D64_Bits::new();
    d64_put_stored(&mut b, false, &prefix);
    d64_put(&mut b, 1, 1);
    d64_dynamic_header(&mut b, &mut c, 32, &distance_lengths);
    d64_put_match(
        &mut b,
        &c,
        285,
        1000,
        31,
        (50000 - 49153) as u64,
        D64_Format::Deflate64,
    );
    d64_put_literal(&mut b, &c, b'q' as usize);
    d64_put_literal(&mut b, &c, 256);
    d64_align(&mut b);
    let mut expected = prefix.clone();
    let mut k = 0;
    while k < 1003 {
        let v = expected[expected.len() - 50000];
        expected.push(v);
        k += 1;
    }
    expected.push(b'q');
    d64_check_both(
        "HDIST 32",
        &b.buf,
        &expected,
        None,
        Some(Error::Deflate(Deflate_Error::Huffman_Bad_Sizes)),
        true,
    );
    return;
}

#[test]
fn deflate64_single_distance_code() {
    let mut state: u64 = 0x333;
    let mut prefix = vec![0u8; 60000];
    let mut i = 0;
    while i < prefix.len() {
        prefix[i] = (lcg_next(&mut state) >> 24) as u8;
        i += 1;
    }
    let mut distance_lengths = [0u8; 32];
    distance_lengths[31] = 1;
    for bad in [false, true] {
        let mut c = D64_Code::new();
        let mut b = D64_Bits::new();
        d64_put_stored(&mut b, false, &prefix);
        d64_put(&mut b, 1, 1);
        d64_dynamic_header(&mut b, &mut c, 32, &distance_lengths);
        if bad {
            d64_put_code(&mut b, c.lit_code[285], c.lit_len[285]);
            d64_put(&mut b, 0, 16);
            d64_put(&mut b, 1, 1);
        } else {
            d64_put_match(
                &mut b,
                &c,
                285,
                0,
                31,
                (60000 - 49153) as u64,
                D64_Format::Deflate64,
            );
        }
        d64_put_literal(&mut b, &c, 256);
        d64_align(&mut b);
        let mut expected = prefix.clone();
        let mut k = 0;
        while k < 3 {
            let v = expected[expected.len() - 60000];
            expected.push(v);
            k += 1;
        }
        let err64 = if bad {
            Some(Error::Deflate(Deflate_Error::Bad_Huffman_Code))
        } else {
            None
        };
        d64_check_both(
            "single distance code",
            &b.buf,
            &expected,
            err64,
            Some(Error::Deflate(Deflate_Error::Huffman_Bad_Sizes)),
            true,
        );
    }
    return;
}

#[test]
fn deflate64_truncated() {
    let mut data = Vec::new();
    d64_test_data(3, 150_000, &mut data);
    let mut packed = Vec::new();
    assert!(compress_raw64(
        &mut packed,
        &data,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    let step = if packed.len() / 97 > 1 {
        packed.len() / 97
    } else {
        1
    };
    let mut n = 0;
    while n < packed.len() {
        for kind in [Stream_Kind::Memory, Stream_Kind::Bytes_Reader] {
            let (err, _output) = d64_unpack(
                D64_Format::Deflate64,
                kind,
                &packed[..n],
                -1,
                COMPRESS_OUTPUT_ALLOCATE_MAX,
                false,
            );
            assert!(
                err.is_err(),
                "{} bytes of {}, {:?}: truncated stream accepted",
                n,
                packed.len(),
                kind
            );
        }
        n += step;
    }
    return;
}

#[test]
fn deflate_truncated_end_code() {
    let mut c = D64_Code::new();
    d64_fixed_code(&mut c);
    let mut b = D64_Bits::new();
    d64_put(&mut b, 1, 1);
    d64_put(&mut b, 1, 2);
    d64_put_literal(&mut b, &c, b'a' as usize);
    let mut k = 0;
    while k < 400 {
        d64_put_match(&mut b, &c, 285, 0, 0, 0, D64_Format::Deflate);
        k += 1;
    }
    let kept = b.buf.len() + if b.n > 0 { 1 } else { 0 };
    d64_put_literal(&mut b, &c, 256);
    d64_align(&mut b);
    assert!(kept < b.buf.len(), "the end code fits in the kept bytes");
    for kind in [Stream_Kind::Memory, Stream_Kind::Bytes_Reader] {
        let (err, _output) = d64_unpack(
            D64_Format::Deflate,
            kind,
            &b.buf[..kept],
            -1,
            COMPRESS_OUTPUT_ALLOCATE_MAX,
            false,
        );
        assert_eq!(
            err,
            Err(Error::General(General_Error::Stream_Too_Short)),
            "{:?}",
            kind
        );
    }
    return;
}

#[test]
fn deflate_repeat_first_length() {
    let mut b = D64_Bits::new();
    d64_put(&mut b, 1, 1);
    d64_put(&mut b, 2, 2);
    d64_put(&mut b, 0, 5 + 5 + 4);
    d64_put(&mut b, 1, 3);
    d64_put(&mut b, 1, 3);
    d64_put(&mut b, 0, 3 + 3);
    d64_put(&mut b, 0, 1 + 2);
    d64_align(&mut b);
    b.buf.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
    for format in [D64_Format::Deflate, D64_Format::Deflate64] {
        for kind in [Stream_Kind::Memory, Stream_Kind::Bytes_Reader] {
            let (err, _output) = d64_unpack(
                format,
                kind,
                &b.buf,
                -1,
                COMPRESS_OUTPUT_ALLOCATE_MAX,
                false,
            );
            assert_eq!(
                err,
                Err(Error::Deflate(Deflate_Error::Huffman_Bad_Code_Lengths)),
                "{:?}, {:?}",
                format,
                kind
            );
        }
    }
    return;
}

#[test]
fn deflate_truncated_stored() {
    let stored = [0x01u8, 100, 0, (!100u8), 0xff, b'a'];
    for format in [D64_Format::Deflate, D64_Format::Deflate64] {
        for kind in STREAM_KINDS {
            let (err, _output) = d64_unpack(
                format,
                kind,
                &stored,
                -1,
                COMPRESS_OUTPUT_ALLOCATE_MAX,
                false,
            );
            assert_eq!(
                err,
                Err(Error::General(General_Error::Stream_Too_Short)),
                "{:?}, {:?}",
                format,
                kind
            );
        }
    }
    return;
}

#[test]
fn deflate64_limits() {
    let data = vec![0u8; 1 << 20];
    let mut packed = Vec::new();
    assert!(compress_raw64(
        &mut packed,
        &data,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    for kind in STREAM_KINDS {
        for expected in [data.len() as isize, 100, 65537] {
            let (err, output) = d64_unpack(
                D64_Format::Deflate64,
                kind,
                &packed,
                expected,
                COMPRESS_OUTPUT_ALLOCATE_MAX,
                false,
            );
            if expected == data.len() as isize {
                assert!(err.is_ok(), "{:?}: {:?}", kind, err);
                assert_eq!(output.len(), data.len());
                if kind == Stream_Kind::Memory {
                    assert_eq!(output.capacity(), data.len());
                }
            } else {
                assert_eq!(
                    err,
                    Err(Error::General(General_Error::Size_Mismatch)),
                    "{:?}, expected {}",
                    kind,
                    expected
                );
                assert!(output.capacity() <= expected as usize);
            }
        }
        for limit in [64 * 1024isize, 64 * 1024 + 1] {
            let (err, output) = d64_unpack(D64_Format::Deflate64, kind, &packed, -1, limit, false);
            assert_eq!(
                err,
                Err(Error::General(General_Error::Output_Too_Short)),
                "{:?}, limit {}: {:?}",
                kind,
                limit,
                err
            );
            assert!(output.capacity() <= limit as usize);
        }
    }
    let (err64, output64) = d64_unpack(
        D64_Format::Deflate64,
        Stream_Kind::Memory,
        &packed,
        -1,
        -1,
        false,
    );
    let (err8, output8) = d64_unpack(
        D64_Format::Deflate,
        Stream_Kind::Memory,
        &packed,
        -1,
        -1,
        false,
    );
    let _ = (output64, output8);
    assert!(
        err64 == err8 && err64.is_err(),
        "negative limit gave {:?} and {:?}",
        err64,
        err8
    );
    return;
}

#[test]
fn deflate64_7zip_vector_generated() {
    let mut data = Vec::new();
    let mut x: u64 = 0x0123456789abcdef;
    let mut k = 0;
    while k < 50_000 {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let r = (x >> 56) as u8;
        data.push(if r < 40 { b' ' } else { b'a' + r % 26 });
        k += 1;
    }
    k = 0;
    while k < 50_000 {
        let v = data[k];
        data.push(v);
        k += 1;
    }
    k = 0;
    while k < 70_000 {
        data.push(0);
        k += 1;
    }
    let start = data.len();
    k = 0;
    while k < 40_000 {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        data.push((x >> 56) as u8);
        k += 1;
    }
    k = 0;
    while k < 40_000 {
        let v = data[start + k];
        data.push(v);
        k += 1;
    }
    let mut packed = Vec::new();
    assert!(compress_raw64(
        &mut packed,
        &data,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    for kind in STREAM_KINDS {
        let (err, output) = d64_unpack(
            D64_Format::Deflate64,
            kind,
            &packed,
            -1,
            COMPRESS_OUTPUT_ALLOCATE_MAX,
            false,
        );
        assert!(err.is_ok(), "{:?}: {:?}", kind, err);
        assert_eq!(output, data, "{:?}", kind);
    }
    let mut reference = Vec::new();
    assert!(d64_ref_inflate(
        &packed,
        D64_Format::Deflate64,
        &mut reference,
        true
    ));
    assert_eq!(reference, data);
    return;
}

#[test]
fn deflate64_expansion_reservation() {
    let mut c = D64_Code::new();
    d64_fixed_code(&mut c);
    let mut b = D64_Bits::new();
    d64_put(&mut b, 1, 1);
    d64_put(&mut b, 1, 2);
    d64_put_literal(&mut b, &c, b'x' as usize);
    let matches = 200usize;
    let mut i = 0;
    while i < matches {
        d64_put_match(&mut b, &c, 285, 65535, 0, 0, D64_Format::Deflate64);
        i += 1;
    }
    d64_put_literal(&mut b, &c, 256);
    d64_align(&mut b);
    let size = 1 + matches * 65538;
    assert!(
        size <= 29128 * b.buf.len(),
        "{} bytes from {} exceeds the expansion bound",
        size,
        b.buf.len()
    );
    let mut out = Vec::new();
    let err = decompress_raw64(&mut out, &b.buf, size as isize, Options::default());
    assert!(err.is_ok(), "exact hint: {:?}", err);
    assert_eq!(out.len(), size);
    assert_eq!(out.capacity(), size);
    let mut out2 = Vec::new();
    let err2 = decompress_raw64(&mut out2, &b.buf, (1 << 28) as isize, Options::default());
    assert_eq!(err2, Err(Error::General(General_Error::Size_Mismatch)));
    return;
}

#[test]
fn deflate64_fuzz_differential() {
    let mut state: u64 = 0x5eed_1234;
    let iterations = 12;
    let mut iter = 0;
    while iter < iterations {
        let size = (lcg_next(&mut state) % 40_000) as usize;
        let mut data = Vec::new();
        d64_test_data((lcg_next(&mut state) % 4) as usize, size, &mut data);
        let level = deflate_level_from_i32((lcg_next(&mut state) % 11) as i32);
        let mut packed = Vec::new();
        assert!(compress_raw64(
            &mut packed,
            &data,
            level,
            Options::default(),
            Strategy::Default
        )
        .is_ok());
        let mut reference = Vec::new();
        assert!(d64_ref_inflate(
            &packed,
            D64_Format::Deflate64,
            &mut reference,
            true
        ));
        assert_eq!(reference, data);
        let mut m = 0;
        while m < 3 {
            let mut mutated = packed.clone();
            d64_mutate(&mut mutated);
            let mut ref_out = Vec::new();
            let ok = d64_ref_inflate(&mutated, D64_Format::Deflate64, &mut ref_out, false);
            let (err, out) = d64_unpack(
                D64_Format::Deflate64,
                STREAM_KINDS[(lcg_next(&mut state) % 4) as usize],
                &mutated,
                -1,
                COMPRESS_OUTPUT_ALLOCATE_MAX,
                false,
            );
            assert_eq!(
                ok,
                err.is_ok(),
                "differential acceptance mismatch on iteration {}",
                iter
            );
            if ok {
                assert_eq!(
                    out, ref_out,
                    "differential output mismatch on iteration {}",
                    iter
                );
            }
            m += 1;
        }
        iter += 1;
    }
    return;
}
