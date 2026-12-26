use crate::image::{Exif_Byte_Order, GA_Pixel_16, RGBA_Pixel, RGB_Pixel_16};
use crate::*;

const DEFAULT: Options = Options::NONE;
const ALPHA_ADD: Options = Options::NONE.with(Options::alpha_add_if_missing);
const PREMUL_DROP: Options = Options::NONE
    .with(Options::alpha_premultiply)
    .with(Options::alpha_drop_if_present);
const RETURN_METADATA: Options = Options::NONE.with(Options::return_metadata);

struct Test_Chunk<'a> {
    kind: &'a str,
    data: &'a [u8],
}

fn parse_type(kind: &str) -> PNG_Chunk_Type {
    let b = kind.as_bytes();
    return PNG_Chunk_Type::from_bytes([b[0], b[1], b[2], b[3]]);
}

fn png_chunk_bytes(buf: &mut Vec<u8>, kind: &str, data: &[u8], corrupt_crc: bool) {
    let length = data.len() as u32;
    buf.push(((length >> 24) & 0xff) as u8);
    buf.push(((length >> 16) & 0xff) as u8);
    buf.push(((length >> 8) & 0xff) as u8);
    buf.push((length & 0xff) as u8);
    let type_bytes = kind.as_bytes();
    buf.push(type_bytes[0]);
    buf.push(type_bytes[1]);
    buf.push(type_bytes[2]);
    buf.push(type_bytes[3]);
    buf.extend_from_slice(data);
    let mut crc = crate::checksum::crc32(type_bytes, 0);
    crc = crate::checksum::crc32(data, crc);
    if corrupt_crc {
        crc ^= 0xDEAD_BEEF;
    }
    buf.push(((crc >> 24) & 0xff) as u8);
    buf.push(((crc >> 16) & 0xff) as u8);
    buf.push(((crc >> 8) & 0xff) as u8);
    buf.push((crc & 0xff) as u8);
    return;
}

fn compress_zlib_for_test(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let result = crate::deflate::compress_zlib(
        &mut out,
        data,
        Deflate_Level::Default,
        crate::compress::Options::default(),
        Strategy::Default,
    );
    match result {
        Ok(()) => return out,
        Err(err) => panic!("test zlib compression failed: {:?}", err),
    }
}

fn png_test_build_fixture(
    width: i32,
    height: i32,
    depth: u8,
    color_type: u8,
    interlace: u8,
    filtered: &[u8],
    pre_idat: &[Test_Chunk<'_>],
    post_idat: &[Test_Chunk<'_>],
) -> Vec<u8> {
    let idat = compress_zlib_for_test(filtered);
    let mut buf = Vec::new();
    buf.extend_from_slice(&PNG_SIGNATURE_BYTES);
    let ihdr = [
        ((width >> 24) & 0xff) as u8,
        ((width >> 16) & 0xff) as u8,
        ((width >> 8) & 0xff) as u8,
        (width & 0xff) as u8,
        ((height >> 24) & 0xff) as u8,
        ((height >> 16) & 0xff) as u8,
        ((height >> 8) & 0xff) as u8,
        (height & 0xff) as u8,
        depth,
        color_type,
        0,
        0,
        interlace,
    ];
    png_chunk_bytes(&mut buf, "IHDR", &ihdr, false);
    let mut i = 0usize;
    while i < pre_idat.len() {
        png_chunk_bytes(&mut buf, pre_idat[i].kind, pre_idat[i].data, false);
        i += 1;
    }
    png_chunk_bytes(&mut buf, "IDAT", &idat, false);
    i = 0;
    while i < post_idat.len() {
        png_chunk_bytes(&mut buf, post_idat[i].kind, post_idat[i].data, false);
        i += 1;
    }
    png_chunk_bytes(&mut buf, "IEND", &[], false);
    return buf;
}

fn png_test_build_fixture_simple(
    width: i32,
    height: i32,
    depth: u8,
    color_type: u8,
    interlace: u8,
    filtered: &[u8],
    pre_idat: &[Test_Chunk<'_>],
) -> Vec<u8> {
    return png_test_build_fixture(
        width,
        height,
        depth,
        color_type,
        interlace,
        filtered,
        pre_idat,
        &[],
    );
}

fn raw_chunk(chunk_type: PNG_Chunk_Type, data: &[u8]) -> Chunk {
    let type_bytes = chunk_type.bytes();
    let mut crc = crate::checksum::crc32(&type_bytes, 0);
    crc = crate::checksum::crc32(data, crc);
    return Chunk {
        header: PNG_Chunk_Header {
            length: data.len() as u32,
            r#type: chunk_type,
        },
        data: data.to_vec(),
        crc,
    };
}

fn make_raw_png(chunks: &[Test_Chunk<'_>], corrupt_last_crc: bool) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(&PNG_SIGNATURE_BYTES);
    let mut i = 0usize;
    while i < chunks.len() {
        png_chunk_bytes(
            &mut buf,
            chunks[i].kind,
            chunks[i].data,
            corrupt_last_crc && i == chunks.len() - 1,
        );
        i += 1;
    }
    return buf;
}

fn png_insert_after_ihdr(src: &[u8], kind: &str, data: &[u8], corrupt_crc: bool) -> Vec<u8> {
    let ihdr_end = 8 + 12 + 13;
    let mut out = Vec::new();
    out.extend_from_slice(&src[..ihdr_end]);
    png_chunk_bytes(&mut out, kind, data, corrupt_crc);
    out.extend_from_slice(&src[ihdr_end..]);
    return out;
}

fn png_chunk_test_image(channels: i32) -> Image {
    let mut img = Image::default();
    img.width = 5;
    img.height = 3;
    img.channels = channels;
    img.depth = 8;
    img.pixels
        .resize((img.width * img.height * channels) as usize, 0);
    let mut i = 0usize;
    while i < img.pixels.len() {
        img.pixels[i] = (i as u32 * 37 + 11) as u8;
        i += 1;
    }
    return img;
}

fn png_build_1x1(color_type: u8, chunks: &[Test_Chunk<'_>]) -> Vec<u8> {
    let raw: &[u8];
    if color_type == 2 {
        raw = &[0, 1, 2, 3];
    } else {
        raw = &[0, 0];
    }
    let mut idat = Vec::new();
    let length = raw.len() as u16;
    idat.push(0x78);
    idat.push(0x01);
    idat.push(0x01);
    idat.push((length & 0xff) as u8);
    idat.push((length >> 8) as u8);
    let nlen = !length;
    idat.push((nlen & 0xff) as u8);
    idat.push((nlen >> 8) as u8);
    idat.extend_from_slice(raw);
    let adler = crate::checksum::adler32(raw, 1);
    idat.push(((adler >> 24) & 0xff) as u8);
    idat.push(((adler >> 16) & 0xff) as u8);
    idat.push(((adler >> 8) & 0xff) as u8);
    idat.push((adler & 0xff) as u8);
    let mut buf = Vec::new();
    buf.extend_from_slice(&PNG_SIGNATURE_BYTES);
    png_chunk_bytes(
        &mut buf,
        "IHDR",
        &[0, 0, 0, 1, 0, 0, 0, 1, 8, color_type, 0, 0, 0],
        false,
    );
    let mut i = 0usize;
    while i < chunks.len() {
        if chunks[i].kind == "IDAT" {
            png_chunk_bytes(&mut buf, "IDAT", &idat, false);
        } else {
            png_chunk_bytes(&mut buf, chunks[i].kind, chunks[i].data, false);
        }
        i += 1;
    }
    return buf;
}

fn png_save_test_image(width: i32, height: i32, channels: i32, depth: i32) -> Image {
    let mut img = Image::default();
    img.width = width;
    img.height = height;
    img.channels = channels;
    img.depth = depth;
    let len = (width * height * channels * depth / 8) as usize;
    img.pixels = vec![0u8; len];
    let mut seed: u32 = 0x9e3779b9;
    let mut y = 0i32;
    while y < height {
        let mut x = 0i32;
        while x < width {
            let mut c = 0i32;
            while c < channels {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let v =
                    ((x * 7 + y * 13 + c * 61 + ((x * y) >> 2)) as u32).wrapping_add(seed >> 29);
                let i = ((y * width + x) * channels + c) as usize;
                if depth == 16 {
                    let current = crate::image::read_u16_sample(&img.pixels, i);
                    let value = current ^ ((v.wrapping_mul(257)).wrapping_add(seed >> 16) as u16);
                    crate::image::write_u16_sample(&mut img.pixels, i, value);
                } else {
                    img.pixels[i] = v as u8;
                }
                c += 1;
            }
            x += 1;
        }
        y += 1;
    }
    return img;
}

fn decode_save_default(img: &Image, options: Options) -> Result<Image, Error> {
    let mut buf = Vec::new();
    let save_result = save_to_buffer(
        &mut buf,
        Some(img),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    );
    match save_result {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return load_from_bytes(&buf, options);
}

#[test]
fn png_ancillary_chunk_bad_crc() {
    let cases: [Test_Chunk<'_>; 5] = [
        Test_Chunk {
            kind: "iCCP",
            data: &[b'x', 0, 0, 0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01],
        },
        Test_Chunk {
            kind: "tEXt",
            data: &[b'k', 0, b'v'],
        },
        Test_Chunk {
            kind: "bKGD",
            data: &[0, 1, 0, 2, 0, 3],
        },
        Test_Chunk {
            kind: "tRNS",
            data: &[0, 1, 0, 2, 0, 3],
        },
        Test_Chunk {
            kind: "tRNS",
            data: &[0, 7],
        },
    ];
    let channels_list = [3i32, 3, 3, 3, 1];
    let mut ci = 0usize;
    while ci < cases.len() {
        let src = png_chunk_test_image(channels_list[ci]);
        let mut encoded = Vec::new();
        let save_result = save_to_buffer(
            &mut encoded,
            Some(&src),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            Save_Options::default(),
        );
        assert!(
            save_result.is_ok(),
            "control save failed: {:?}",
            save_result
        );
        let control = match load_from_bytes(&encoded, DEFAULT) {
            Ok(v) => v,
            Err(err) => panic!("{}: control load error {:?}", cases[ci].kind, err),
        };
        let corrupted = png_insert_after_ihdr(&encoded, cases[ci].kind, cases[ci].data, true);
        let rejected = load_from_bytes(&corrupted, DEFAULT);
        match rejected {
            Ok(_) => panic!("{}: corrupted ancillary accepted", cases[ci].kind),
            Err(err) => assert!(
                err == Error::Checksum_Failed,
                "{}: error {:?}, expected Checksum_Failed",
                cases[ci].kind,
                err
            ),
        }
        let skip_opts = DEFAULT.with(Options::skip_corrupt_ancillary);
        match load_from_bytes(&corrupted, skip_opts) {
            Ok(img) => {
                assert!(
                    img.channels == control.channels,
                    "{}: channels differ",
                    cases[ci].kind
                );
                assert!(
                    img.pixels == control.pixels,
                    "{}: pixels differ",
                    cases[ci].kind
                );
                assert!(
                    img.background.is_none(),
                    "{}: background from discarded chunk",
                    cases[ci].kind
                );
            }
            Err(err) => panic!("{}: unexpected error {:?}", cases[ci].kind, err),
        }
        ci += 1;
    }
    return;
}

#[test]
fn png_critical_chunk_bad_crc_is_rejected() {
    let src = png_chunk_test_image(3);
    let mut encoded = Vec::new();
    let save_result = save_to_buffer(
        &mut encoded,
        Some(&src),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    );
    assert!(
        save_result.is_ok(),
        "control save failed: {:?}",
        save_result
    );
    let corrupted = png_insert_after_ihdr(&encoded, "PLTE", &[1, 2, 3], true);
    match load_from_bytes(&corrupted, DEFAULT) {
        Ok(_) => panic!("expected critical bad CRC to fail"),
        Err(_) => {}
    }
    return;
}

#[test]
fn png_large_rgba_dimensions_accepted() {
    const WIDTH: u32 = 4300;
    const HEIGHT: u32 = 4300;
    let mut buf = Vec::new();
    buf.extend_from_slice(&PNG_SIGNATURE_BYTES);
    let ihdr = [
        ((WIDTH >> 24) & 0xff) as u8,
        ((WIDTH >> 16) & 0xff) as u8,
        ((WIDTH >> 8) & 0xff) as u8,
        (WIDTH & 0xff) as u8,
        ((HEIGHT >> 24) & 0xff) as u8,
        ((HEIGHT >> 16) & 0xff) as u8,
        ((HEIGHT >> 8) & 0xff) as u8,
        (HEIGHT & 0xff) as u8,
        8,
        6,
        0,
        0,
        0,
    ];
    png_chunk_bytes(&mut buf, "IHDR", &ihdr, false);
    png_chunk_bytes(&mut buf, "IEND", &[], false);
    let opts = Options::NONE.with(Options::info);
    match load_from_bytes(&buf, opts) {
        Ok(img) => {
            assert!(img.width == WIDTH as i32, "width mismatch");
            assert!(img.height == HEIGHT as i32, "height mismatch");
            assert!(img.channels == 4, "channels mismatch");
        }
        Err(err) => panic!("large image info load failed: {:?}", err),
    }
    return;
}

#[test]
fn png_chunk_order_and_duplicates() {
    let plte: &[u8] = &[10, 20, 30];
    let gama: &[u8] = &[0, 0, 0xB1, 0x8F];
    let time_data: &[u8] = &[0x07, 0xEA, 11, 7, 12, 0, 0];
    let phys: &[u8] = &[0, 0, 0x0B, 0x13, 0, 0, 0x0B, 0x13, 1];
    struct Case<'a> {
        name: &'static str,
        color_type: u8,
        chunks: Vec<Test_Chunk<'a>>,
        strict: Error,
        ignored: Error,
    }
    let cases = [
        Case {
            name: "unknown ancillary",
            color_type: 0,
            chunks: vec![
                Test_Chunk {
                    kind: "teST",
                    data: &[1],
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::None,
            ignored: Error::None,
        },
        Case {
            name: "unknown critical",
            color_type: 0,
            chunks: vec![
                Test_Chunk {
                    kind: "ABCD",
                    data: &[1],
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Unknown_Critical_Chunk,
            ignored: Error::Unknown_Critical_Chunk,
        },
        Case {
            name: "duplicate PLTE",
            color_type: 3,
            chunks: vec![
                Test_Chunk {
                    kind: "PLTE",
                    data: plte,
                },
                Test_Chunk {
                    kind: "PLTE",
                    data: plte,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Duplicate_Chunk,
            ignored: Error::Duplicate_Chunk,
        },
        Case {
            name: "duplicate tRNS",
            color_type: 0,
            chunks: vec![
                Test_Chunk {
                    kind: "tRNS",
                    data: &[0, 5],
                },
                Test_Chunk {
                    kind: "tRNS",
                    data: &[0, 6],
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Duplicate_Chunk,
            ignored: Error::None,
        },
        Case {
            name: "tRNS before PLTE",
            color_type: 3,
            chunks: vec![
                Test_Chunk {
                    kind: "tRNS",
                    data: &[0x80],
                },
                Test_Chunk {
                    kind: "PLTE",
                    data: plte,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Chunk_Out_Of_Order,
            ignored: Error::None,
        },
        Case {
            name: "bKGD after IDAT",
            color_type: 3,
            chunks: vec![
                Test_Chunk {
                    kind: "PLTE",
                    data: plte,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "bKGD",
                    data: &[0],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Chunk_Out_Of_Order,
            ignored: Error::None,
        },
        Case {
            name: "hIST without PLTE",
            color_type: 0,
            chunks: vec![
                Test_Chunk {
                    kind: "hIST",
                    data: &[0, 1],
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Chunk_Out_Of_Order,
            ignored: Error::None,
        },
        Case {
            name: "gAMA after PLTE",
            color_type: 3,
            chunks: vec![
                Test_Chunk {
                    kind: "PLTE",
                    data: plte,
                },
                Test_Chunk {
                    kind: "gAMA",
                    data: gama,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Chunk_Out_Of_Order,
            ignored: Error::None,
        },
        Case {
            name: "duplicate gAMA",
            color_type: 0,
            chunks: vec![
                Test_Chunk {
                    kind: "gAMA",
                    data: gama,
                },
                Test_Chunk {
                    kind: "gAMA",
                    data: gama,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Duplicate_Chunk,
            ignored: Error::None,
        },
        Case {
            name: "pHYs after IDAT",
            color_type: 0,
            chunks: vec![
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "pHYs",
                    data: phys,
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Chunk_Out_Of_Order,
            ignored: Error::None,
        },
        Case {
            name: "tIME after IDAT",
            color_type: 0,
            chunks: vec![
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "tIME",
                    data: time_data,
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::None,
            ignored: Error::None,
        },
        Case {
            name: "duplicate tIME",
            color_type: 0,
            chunks: vec![
                Test_Chunk {
                    kind: "tIME",
                    data: time_data,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "tIME",
                    data: time_data,
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Duplicate_Chunk,
            ignored: Error::None,
        },
        Case {
            name: "repeated tEXt",
            color_type: 0,
            chunks: vec![
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "tEXt",
                    data: &[b'k', 0, b'v'],
                },
                Test_Chunk {
                    kind: "tEXt",
                    data: &[b'k', 0, b'w'],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::None,
            ignored: Error::None,
        },
        Case {
            name: "RGB tRNS before PLTE",
            color_type: 2,
            chunks: vec![
                Test_Chunk {
                    kind: "tRNS",
                    data: &[0, 1, 0, 2, 0, 3],
                },
                Test_Chunk {
                    kind: "PLTE",
                    data: plte,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::Chunk_Out_Of_Order,
            ignored: Error::None,
        },
        Case {
            name: "palette chunks in order",
            color_type: 3,
            chunks: vec![
                Test_Chunk {
                    kind: "gAMA",
                    data: gama,
                },
                Test_Chunk {
                    kind: "PLTE",
                    data: plte,
                },
                Test_Chunk {
                    kind: "tRNS",
                    data: &[0x80],
                },
                Test_Chunk {
                    kind: "hIST",
                    data: &[0, 1],
                },
                Test_Chunk {
                    kind: "bKGD",
                    data: &[0],
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            strict: Error::None,
            ignored: Error::None,
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let data = png_build_1x1(cases[ci].color_type, &cases[ci].chunks);
        match load_from_bytes(&data, DEFAULT) {
            Ok(_) => assert!(
                cases[ci].strict == Error::None,
                "{}: strict load unexpectedly succeeded",
                cases[ci].name
            ),
            Err(err) => assert!(
                err == cases[ci].strict,
                "{}: strict load returned {:?}, expected {:?}",
                cases[ci].name,
                err,
                cases[ci].strict
            ),
        }
        let lenient = DEFAULT.with(Options::ignore_duplicate_chunks);
        match load_from_bytes(&data, lenient) {
            Ok(_) => assert!(
                cases[ci].ignored == Error::None,
                "{}: lenient load unexpectedly succeeded",
                cases[ci].name
            ),
            Err(err) => assert!(
                err == cases[ci].ignored,
                "{}: lenient load returned {:?}, expected {:?}",
                cases[ci].name,
                err,
                cases[ci].ignored
            ),
        }
        ci += 1;
    }
    return;
}

#[test]
fn png_palette_index_past_plte_is_rejected() {
    let chunks = [
        Test_Chunk {
            kind: "PLTE",
            data: &[10, 20, 30],
        },
        Test_Chunk {
            kind: "tRNS",
            data: &[0x80],
        },
    ];
    let data = png_test_build_fixture_simple(2, 1, 8, 3, 0, &[0, 0, 1], &chunks);
    match load_from_bytes(&data, DEFAULT) {
        Ok(_) => panic!("default accepted palette index past PLTE"),
        Err(err) => assert!(err == Error::Invalid_Palette_Index, "got {:?}", err),
    }
    let opts = DEFAULT.with(Options::do_not_expand_indexed);
    match load_from_bytes(&data, opts) {
        Ok(_) => panic!("no-expand accepted palette index past PLTE"),
        Err(err) => assert!(err == Error::Invalid_Palette_Index, "got {:?}", err),
    }
    return;
}

#[test]
fn png_low_depth_gray_key_is_masked() {
    let chunks = [
        Test_Chunk {
            kind: "tRNS",
            data: &[0, 0xA6],
        },
        Test_Chunk {
            kind: "bKGD",
            data: &[0, 0xF6],
        },
    ];
    let data = png_test_build_fixture_simple(4, 1, 4, 0, 0, &[0, 0x6F, 0x06], &chunks);
    match load_from_bytes(&data, DEFAULT) {
        Ok(img) => {
            assert!(img.channels == 4, "channels mismatch");
            assert!(
                img.pixels
                    == vec![
                        0x66, 0x66, 0x66, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0xFF, 0x66, 0x66,
                        0x66, 0
                    ],
                "pixels differ"
            );
            assert!(
                img.background == Some([0x6666, 0x6666, 0x6666]),
                "background differs: {:?}",
                img.background
            );
        }
        Err(err) => panic!("load failed: {:?}", err),
    }
    return;
}

#[test]
fn png_empty_palette_trns_is_opaque() {
    let chunks = [
        Test_Chunk {
            kind: "PLTE",
            data: &[10, 20, 30, 40, 50, 60],
        },
        Test_Chunk {
            kind: "tRNS",
            data: &[],
        },
    ];
    let data = png_test_build_fixture_simple(2, 1, 8, 3, 0, &[0, 0, 1], &chunks);
    match load_from_bytes(&data, DEFAULT) {
        Ok(img) => {
            assert!(img.channels == 4, "channels mismatch");
            assert!(
                img.pixels == vec![10, 20, 30, 255, 40, 50, 60, 255],
                "pixels differ"
            );
        }
        Err(err) => panic!("load failed: {:?}", err),
    }
    let empty = make_trns_palette(&[]);
    match empty {
        Ok(_) => {}
        Err(err) => panic!("empty tRNS failed: {:?}", err),
    }
    return;
}

#[test]
fn png_itxt_language_tags() {
    let valid = [
        "",
        "en",
        "EN-gb",
        "de-CH-1901",
        "sl-rozaj-biske",
        "zh-min-nan",
        "zh-Hant-TW",
        "es-419",
        "x-private",
        "i-klingon",
        "en-a-bbb-x-a-ccc",
        "sgn-BE-FR",
        "art-lojban",
        "qaa-Qaaa-QM-x-southern",
        "abcde",
    ];
    let invalid = [
        "e",
        "en-",
        "-en",
        "en--us",
        "abcdefghi",
        "x",
        "en-a",
        "1en",
        "en-US-u",
        "i-bogus",
        "en_US",
        "en-a-b",
        "en-US-Latn",
        "de-1901-CH",
        "en-abc-def-ghi-jkl",
    ];
    let mut i = 0usize;
    while i < valid.len() {
        let text = Text {
            keyword: "k".to_string(),
            language: valid[i].to_string(),
            text: "t".to_string(),
            keyword_localized: String::new(),
        };
        match make_itxt(text, false, DEFAULT_LEVEL) {
            Ok(_) => {}
            Err(err) => panic!("{:?} rejected: {:?}", valid[i], err),
        }
        i += 1;
    }
    i = 0;
    while i < invalid.len() {
        let text = Text {
            keyword: "k".to_string(),
            language: invalid[i].to_string(),
            text: "t".to_string(),
            keyword_localized: String::new(),
        };
        match make_itxt(text, false, DEFAULT_LEVEL) {
            Ok(_) => panic!("{:?} accepted", invalid[i]),
            Err(_) => {}
        }
        i += 1;
    }
    let bad_texts: [&[u8]; 4] = [
        &[0xc3, 0x28],
        &[0xed, 0xa0, 0x80],
        &[0xc0, 0xaf],
        &[b'a', 0, b'b'],
    ];
    i = 0;
    while i < bad_texts.len() {
        let s = match String::from_utf8(bad_texts[i].to_vec()) {
            Ok(v) => v,
            Err(_) => {
                i += 1;
                continue;
            }
        };
        let text = Text {
            keyword: "k".to_string(),
            language: String::new(),
            text: s,
            keyword_localized: String::new(),
        };
        match make_itxt(text, true, DEFAULT_LEVEL) {
            Ok(_) => panic!("bad text accepted"),
            Err(_) => {}
        }
        i += 1;
    }
    return;
}

#[test]
fn png_smoke_roundtrip_all_channels_depths() {
    let mut channels = 1i32;
    while channels <= 4 {
        let depths = [8i32, 16i32];
        let mut di = 0usize;
        while di < depths.len() {
            let img = png_save_test_image(7, 5, channels, depths[di]);
            let loaded =
                match decode_save_default(&img, DEFAULT.with(Options::do_not_expand_channels)) {
                    Ok(v) => v,
                    Err(err) => panic!(
                        "roundtrip {}x{}@{} failed: {:?}",
                        channels, 1, depths[di], err
                    ),
                };
            assert!(loaded.width == img.width, "width mismatch");
            assert!(loaded.height == img.height, "height mismatch");
            assert!(loaded.channels == img.channels, "channels mismatch");
            assert!(loaded.depth == img.depth, "depth mismatch");
            assert!(loaded.pixels == img.pixels, "pixels mismatch");
            di += 1;
        }
        channels += 1;
    }
    return;
}

#[test]
fn png_ignored_chunks_are_dropped() {
    let gama: &[u8] = &[0, 0, 0xB1, 0x8F];
    let data = png_build_1x1(
        0,
        &[
            Test_Chunk {
                kind: "gAMA",
                data: gama,
            },
            Test_Chunk {
                kind: "tRNS",
                data: &[0, 5],
            },
            Test_Chunk {
                kind: "tRNS",
                data: &[0, 6],
            },
            Test_Chunk {
                kind: "gAMA",
                data: gama,
            },
            Test_Chunk {
                kind: "IDAT",
                data: &[],
            },
            Test_Chunk {
                kind: "IEND",
                data: &[],
            },
        ],
    );
    let control_data = png_build_1x1(
        0,
        &[
            Test_Chunk {
                kind: "gAMA",
                data: gama,
            },
            Test_Chunk {
                kind: "tRNS",
                data: &[0, 5],
            },
            Test_Chunk {
                kind: "IDAT",
                data: &[],
            },
            Test_Chunk {
                kind: "IEND",
                data: &[],
            },
        ],
    );
    let control = match load_from_bytes(&control_data, DEFAULT) {
        Ok(v) => v,
        Err(err) => panic!("control load failed: {:?}", err),
    };
    let opts = DEFAULT
        .with(Options::ignore_duplicate_chunks)
        .with(Options::return_metadata);
    match load_from_bytes(&data, opts) {
        Ok(img) => {
            assert!(img.channels == control.channels, "channels differ");
            assert!(img.pixels == control.pixels, "pixels differ");
            let info = match &img.metadata {
                Some(v) => v,
                None => panic!("expected PNG metadata"),
            };
            let mut gama_count = 0usize;
            let mut trns_count = 0usize;
            let mut i = 0usize;
            while i < info.chunks.len() {
                if info.chunks[i].header.r#type == PNG_Chunk_Type::gAMA {
                    gama_count += 1;
                }
                if info.chunks[i].header.r#type == PNG_Chunk_Type::tRNS {
                    trns_count += 1;
                }
                i += 1;
            }
            assert!(gama_count == 1, "gAMA count {}", gama_count);
            assert!(trns_count == 1, "tRNS count {}", trns_count);
        }
        Err(err) => panic!("lenient load failed: {:?}", err),
    }
    return;
}

struct Trickle_Reader {
    data: Vec<u8>,
    position: usize,
    chunk: usize,
    seekable: bool,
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
        let left = self.data.len() - self.position;
        if count > left {
            count = left;
        }
        let mut i = 0usize;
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
        let target: i64;
        match whence {
            Seek_From::Start => target = offset,
            Seek_From::Current => target = self.position as i64 + offset,
            Seek_From::End => target = self.data.len() as i64 + offset,
        }
        if target < 0 {
            return (0, IoError::Invalid_Offset);
        }
        let mut pos = target;
        if pos > self.data.len() as i64 {
            pos = self.data.len() as i64;
        }
        self.position = pos as usize;
        return (target, IoError::None);
    }

    fn size(&mut self) -> (i64, IoError) {
        if !self.seekable {
            return (0, IoError::Unsupported);
        }
        return (self.data.len() as i64, IoError::None);
    }

    fn query(&mut self) -> Stream_Mode_Set {
        let mut set = Stream_Mode_Set(0);
        set.insert(Stream_Mode::Read);
        set.insert(Stream_Mode::Query);
        if self.seekable {
            set.insert(Stream_Mode::Seek);
            set.insert(Stream_Mode::Size);
        }
        return set;
    }
}

fn stream_test_context(kind: u8, data: &[u8]) -> Context {
    if kind == 0 {
        return init_context_from_slice(data);
    }
    let mut chunk = 1usize;
    let mut seekable = false;
    if kind == 1 {
        chunk = 1;
        seekable = false;
    } else if kind == 2 {
        chunk = 1;
        seekable = false;
    } else {
        chunk = 4097;
        seekable = true;
    }
    let reader = Trickle_Reader {
        data: data.to_vec(),
        position: 0,
        chunk,
        seekable,
    };
    return init_context_from_stream(Box::new(reader), Vec::new());
}

fn expect_stream_loads(name: &str, data: &[u8], options: Options, want: &Result<Image, Error>) {
    let kinds: [u8; 4] = [0, 1, 2, 3];
    let mut ki = 0usize;
    while ki < kinds.len() {
        let mut ctx = stream_test_context(kinds[ki], data);
        let got = load_from_context(&mut ctx, options);
        destroy_context(&mut ctx);
        match want {
            Ok(want_img) => match got {
                Ok(img) => {
                    assert!(
                        img.width == want_img.width
                            && img.height == want_img.height
                            && img.channels == want_img.channels
                            && img.depth == want_img.depth,
                        "{} kind {}: dimensions differ",
                        name,
                        kinds[ki]
                    );
                    assert!(
                        img.pixels == want_img.pixels,
                        "{} kind {}: pixels differ from memory load",
                        name,
                        kinds[ki]
                    );
                }
                Err(err) => panic!("{} kind {}: load failed: {:?}", name, kinds[ki], err),
            },
            Err(want_err) => match got {
                Ok(_) => panic!(
                    "{} kind {}: load succeeded, expected {:?}",
                    name, kinds[ki], want_err
                ),
                Err(err) => assert!(
                    err == *want_err,
                    "{} kind {}: got {:?}, expected {:?}",
                    name,
                    kinds[ki],
                    err,
                    want_err
                ),
            },
        }
        ki += 1;
    }
}

fn png_test_paeth(left: u8, up: u8, up_left: u8) -> u8 {
    return crate::png_read::filter_paeth(left, up, up_left);
}

fn png_test_filter_rows(
    packed: &[u8],
    row_stride: usize,
    height: usize,
    bpp: usize,
    filter: Row_Filter,
) -> Vec<u8> {
    let mut out = vec![0u8; (row_stride + 1) * height];
    let mut prev = vec![0u8; row_stride];
    let mut y = 0usize;
    while y < height {
        let cur = &packed[y * row_stride..y * row_stride + row_stride];
        let dest_off = y * (row_stride + 1);
        out[dest_off] = filter.value();
        let mut i = 0usize;
        while i < row_stride {
            let left = if i >= bpp { cur[i - bpp] } else { 0 };
            let up = prev[i];
            let up_left = if i >= bpp { prev[i - bpp] } else { 0 };
            let pred: u8;
            if filter == Row_Filter::None {
                pred = 0;
            } else if filter == Row_Filter::Sub {
                pred = left;
            } else if filter == Row_Filter::Up {
                pred = up;
            } else if filter == Row_Filter::Average {
                pred = (((left as u16) + (up as u16)) >> 1) as u8;
            } else {
                pred = png_test_paeth(left, up, up_left);
            }
            out[dest_off + 1 + i] = cur[i].wrapping_sub(pred);
            i += 1;
        }
        prev.copy_from_slice(cur);
        y += 1;
    }
    return out;
}

fn png_test_pack_sub8(samples: &[u8], width: usize, height: usize, depth: usize) -> Vec<u8> {
    let row_stride = (width * depth + 7) >> 3;
    let mut out = vec![0u8; row_stride * height];
    let mask: u8 = (1u8 << depth) - 1;
    let mut y = 0usize;
    while y < height {
        let row_off = y * row_stride;
        let mut x = 0usize;
        while x < width {
            let bit_pos = x * depth;
            let shift = (8 - depth - (bit_pos & 7)) as u32;
            out[row_off + (bit_pos >> 3)] |= (samples[y * width + x] & mask) << shift;
            x += 1;
        }
        y += 1;
    }
    return out;
}

fn png_test_adam7_filtered_sub8(
    samples: &[u8],
    width: usize,
    height: usize,
    depth: usize,
    filter: Row_Filter,
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut pass = 0usize;
    while pass < 7 {
        let pass_width =
            (width + ADAM7_X_SPACING[pass] - 1 - ADAM7_X_ORIG[pass]) / ADAM7_X_SPACING[pass];
        let pass_height =
            (height + ADAM7_Y_SPACING[pass] - 1 - ADAM7_Y_ORIG[pass]) / ADAM7_Y_SPACING[pass];
        if pass_width > 0 && pass_height > 0 {
            let mut pass_samples = vec![0u8; pass_width * pass_height];
            let mut y = 0usize;
            while y < pass_height {
                let mut x = 0usize;
                while x < pass_width {
                    let src_x = x * ADAM7_X_SPACING[pass] + ADAM7_X_ORIG[pass];
                    let src_y = y * ADAM7_Y_SPACING[pass] + ADAM7_Y_ORIG[pass];
                    pass_samples[y * pass_width + x] = samples[src_y * width + src_x];
                    x += 1;
                }
                y += 1;
            }
            let packed = png_test_pack_sub8(&pass_samples, pass_width, pass_height, depth);
            let row_stride = (pass_width * depth + 7) >> 3;
            let filtered = png_test_filter_rows(&packed, row_stride, pass_height, 1, filter);
            out.extend_from_slice(&filtered);
        }
        pass += 1;
    }
    return out;
}

#[test]
fn png_defilter_less_than_8_filters() {
    let mut palette_bytes = [0u8; 16 * 3];
    let mut i = 0usize;
    while i < 16 {
        palette_bytes[i * 3] = (i * 17) as u8;
        palette_bytes[i * 3 + 1] = (255 - i * 15) as u8;
        palette_bytes[i * 3 + 2] = ((i * 53 + 29) & 0xFF) as u8;
        i += 1;
    }
    let widths = [1usize, 2, 3, 5, 7, 9];
    let depths = [1usize, 2, 4];
    let filters = [
        Row_Filter::None,
        Row_Filter::Sub,
        Row_Filter::Up,
        Row_Filter::Average,
        Row_Filter::Paeth,
    ];
    let mut di = 0usize;
    while di < depths.len() {
        let depth = depths[di];
        let max_val = ((1u32 << depth) - 1) as u8;
        let scale = depth_scale_table[depth];
        let mut wi = 0usize;
        while wi < widths.len() {
            let width = widths[wi];
            let heights = [1usize, 2, 3];
            let mut hi = 0usize;
            while hi < heights.len() {
                let height = heights[hi];
                let mut samples = vec![0u8; width * height];
                let mut y = 0usize;
                while y < height {
                    let mut x = 0usize;
                    while x < width {
                        samples[y * width + x] = ((x * 5 + y * 3 + 1) & max_val as usize) as u8;
                        x += 1;
                    }
                    y += 1;
                }
                let packed = png_test_pack_sub8(&samples, width, height, depth);
                let row_stride = (width * depth + 7) >> 3;
                let mut fi = 0usize;
                while fi < filters.len() {
                    let filter = filters[fi];
                    let filtered = png_test_filter_rows(&packed, row_stride, height, 1, filter);
                    let mut backing = vec![0u8; width * height + 16];
                    let mut gi = width * height;
                    while gi < backing.len() {
                        backing[gi] = 0xA5;
                        gi += 1;
                    }
                    let ok: bool;
                    {
                        let mut params = Filter_Params {
                            src: &filtered,
                            dest: &mut backing[..width * height],
                            width: width as i32,
                            height: height as i32,
                            depth: depth as i32,
                            channels: 1,
                            rescale: true,
                        };
                        ok = defilter_less_than_8(&mut params);
                    }
                    assert!(
                        ok,
                        "direct depth={} {}x{} {:?}",
                        depth, width, height, filter
                    );
                    gi = width * height;
                    while gi < backing.len() {
                        assert!(
                            backing[gi] == 0xA5,
                            "depth={} {}x{} {:?}: overran dest guard",
                            depth,
                            width,
                            height,
                            filter
                        );
                        gi += 1;
                    }
                    let mut si = 0usize;
                    while si < samples.len() {
                        let expected = samples[si].wrapping_mul(scale);
                        assert!(
                            backing[si] == expected,
                            "direct depth={} {}x{} {:?} pixel {} got {}, expected {}",
                            depth,
                            width,
                            height,
                            filter,
                            si,
                            backing[si],
                            expected
                        );
                        si += 1;
                    }
                    let interlaces = [0u8, 1];
                    let mut ii = 0usize;
                    while ii < interlaces.len() {
                        let interlace = interlaces[ii];
                        let adam7: Vec<u8>;
                        let idat_raw: &[u8];
                        if interlace == 1 {
                            adam7 = png_test_adam7_filtered_sub8(
                                &samples, width, height, depth, filter,
                            );
                            idat_raw = &adam7;
                        } else {
                            idat_raw = &filtered;
                        }
                        let color_types = [0u8, 3];
                        let mut ci = 0usize;
                        while ci < color_types.len() {
                            let color_type = color_types[ci];
                            let pre_chunks: Vec<Test_Chunk<'_>>;
                            if color_type == 3 {
                                pre_chunks = vec![Test_Chunk {
                                    kind: "PLTE",
                                    data: &palette_bytes[..(1usize << depth) * 3],
                                }];
                            } else {
                                pre_chunks = Vec::new();
                            }
                            let fixture = png_test_build_fixture_simple(
                                width as i32,
                                height as i32,
                                depth as u8,
                                color_type,
                                interlace,
                                idat_raw,
                                &pre_chunks,
                            );
                            match load_from_bytes(&fixture, DEFAULT) {
                                Ok(img) => {
                                    assert!(img.width == width as i32, "width mismatch");
                                    assert!(img.height == height as i32, "height mismatch");
                                    assert!(img.channels == 3, "channels mismatch");
                                    assert!(img.depth == 8, "depth mismatch");
                                    let mut pi = 0usize;
                                    while pi < samples.len() {
                                        let s = samples[pi];
                                        let r: u8;
                                        let g: u8;
                                        let b: u8;
                                        if color_type == 0 {
                                            r = s.wrapping_mul(scale);
                                            g = r;
                                            b = r;
                                        } else {
                                            let idx = s as usize * 3;
                                            r = palette_bytes[idx];
                                            g = palette_bytes[idx + 1];
                                            b = palette_bytes[idx + 2];
                                        }
                                        assert!(
                                            img.pixels[pi * 3] == r
                                                && img.pixels[pi * 3 + 1] == g
                                                && img.pixels[pi * 3 + 2] == b,
                                            "ct={} depth={} {}x{} interlace={} {:?} pixel {}",
                                            color_type,
                                            depth,
                                            width,
                                            height,
                                            interlace,
                                            filter,
                                            pi
                                        );
                                        pi += 1;
                                    }
                                }
                                Err(err) => panic!(
                                    "ct={} depth={} {}x{} interlace={} {:?}: {:?}",
                                    color_type, depth, width, height, interlace, filter, err
                                ),
                            }
                            ci += 1;
                        }
                        ii += 1;
                    }
                    fi += 1;
                }
                hi += 1;
            }
            wi += 1;
        }
        di += 1;
    }
    return;
}

#[test]
fn png_defilter_invalid_params() {
    let mut src = [0u8; 8];
    let mut dest = [0u8; 8];
    let mut empty_src: [u8; 0] = [];
    let mut empty_dest: [u8; 0] = [];
    {
        let mut p = Filter_Params {
            src: &empty_src,
            dest: &mut empty_dest,
            width: 0,
            height: 0,
            depth: 0,
            channels: 0,
            rescale: false,
        };
        assert!(!defilter_8(&mut p), "zero defilter_8");
    }
    {
        let mut p = Filter_Params {
            src: &empty_src,
            dest: &mut empty_dest,
            width: 0,
            height: 0,
            depth: 0,
            channels: 0,
            rescale: false,
        };
        assert!(!defilter_less_than_8(&mut p), "zero defilter_less_than_8");
    }
    {
        let mut p = Filter_Params {
            src: &empty_src,
            dest: &mut empty_dest,
            width: 0,
            height: 0,
            depth: 0,
            channels: 0,
            rescale: false,
        };
        assert!(!defilter_16(&mut p), "zero defilter_16");
    }
    {
        let mut p = Filter_Params {
            src: &src,
            dest: &mut dest,
            width: 2,
            height: 1,
            depth: 3,
            channels: 1,
            rescale: false,
        };
        assert!(!defilter_less_than_8(&mut p), "bad depth");
    }
    {
        let mut p = Filter_Params {
            src: &src,
            dest: &mut dest,
            width: 1,
            height: 1,
            depth: 1,
            channels: 2,
            rescale: false,
        };
        assert!(!defilter_less_than_8(&mut p), "bad channels");
    }
    {
        let mut p = Filter_Params {
            src: &src[..1],
            dest: &mut dest,
            width: 4,
            height: 2,
            depth: 4,
            channels: 1,
            rescale: false,
        };
        assert!(!defilter_less_than_8(&mut p), "short src");
    }
    {
        let mut p = Filter_Params {
            src: &src,
            dest: &mut dest[..2],
            width: 4,
            height: 2,
            depth: 4,
            channels: 1,
            rescale: false,
        };
        assert!(!defilter_less_than_8(&mut p), "short dest");
    }
    {
        let mut p = Filter_Params {
            src: &src[..2],
            dest: &mut dest,
            width: 2,
            height: 2,
            depth: 8,
            channels: 1,
            rescale: false,
        };
        assert!(!defilter_8(&mut p), "short 8");
    }
    {
        let mut p = Filter_Params {
            src: &src[..2],
            dest: &mut dest,
            width: 2,
            height: 1,
            depth: 16,
            channels: 1,
            rescale: false,
        };
        assert!(!defilter_16(&mut p), "short 16");
    }
    let bad_adam7_raw: &[u8] = &[5, 0x00, 0, 0x00, 0, 0x00, 0x00];
    let fixture = png_test_build_fixture_simple(2, 2, 8, 0, 1, bad_adam7_raw, &[]);
    match load_from_bytes(&fixture, DEFAULT) {
        Ok(_) => panic!("bad Adam7 accepted"),
        Err(err) => assert!(err == Error::Unknown_Filter_Method, "got {:?}", err),
    }
    return;
}

fn expect_trns_16_modes(
    name: &str,
    png_bytes: &[u8],
    expected: [RGBA_Pixel_16; 4],
    background: RGB_Pixel_16,
) {
    let _ = name;
    let img = match load_from_bytes(png_bytes, DEFAULT) {
        Ok(v) => v,
        Err(err) => panic!("{}: load failed {:?}", name, err),
    };
    assert!(img.channels == 4, "{}: channels", name);
    assert!(img.depth == 16, "{}: depth", name);
    let pixels = match crate::image::to_rgba16(&img) {
        Some(v) => v,
        None => panic!("{}: not rgba16", name),
    };
    let mut i = 0usize;
    while i < expected.len() {
        assert!(pixels[i] == expected[i], "{}: pixel {} differs", name, i);
        i += 1;
    }
    expect_stream_loads(name, png_bytes, DEFAULT, &Ok(img));

    let blend_opts = DEFAULT.with(Options::blend_background);
    let blend_img = match load_from_bytes(png_bytes, blend_opts) {
        Ok(v) => v,
        Err(err) => panic!("{}: blend load failed {:?}", name, err),
    };
    let blend_pixels = match crate::image::to_rgb16(&blend_img) {
        Some(v) => v,
        None => panic!("{}: blend not rgb16", name),
    };
    assert!(blend_pixels[0] == background, "{}: blend bg differs", name);
    assert!(
        blend_pixels[1] == expected[1][0..3],
        "{}: blend pixel differs",
        name
    );

    let keep_opts = blend_opts.with(Options::alpha_add_if_missing);
    let keep_img = match load_from_bytes(png_bytes, keep_opts) {
        Ok(v) => v,
        Err(err) => panic!("{}: keep load failed {:?}", name, err),
    };
    let keep_pixels = match crate::image::to_rgba16(&keep_img) {
        Some(v) => v,
        None => panic!("{}: keep not rgba16", name),
    };
    assert!(
        keep_pixels[0] == [background[0], background[1], background[2], 0xFFFF],
        "{}: keep bg differs",
        name
    );
    assert!(
        keep_pixels[1] == expected[1],
        "{}: keep pixel differs",
        name
    );

    let premul_opts = DEFAULT
        .with(Options::alpha_premultiply)
        .with(Options::alpha_drop_if_present);
    let premul_img = match load_from_bytes(png_bytes, premul_opts) {
        Ok(v) => v,
        Err(err) => panic!("{}: premul load failed {:?}", name, err),
    };
    let premul_pixels = match crate::image::to_rgb16(&premul_img) {
        Some(v) => v,
        None => panic!("{}: premul not rgb16", name),
    };
    assert!(premul_pixels[0] == [0, 0, 0], "{}: premul bg differs", name);
    assert!(
        premul_pixels[1] == expected[1][0..3],
        "{}: premul pixel differs",
        name
    );
}

#[test]
fn png_trns_16bit_endianness() {
    let gray_pixels = [0x1234u16, 0x3412, 0x00FF, 0xFF00];
    let mut gray_raw = vec![0u8; 1 + 4 * 2];
    gray_raw[0] = 0;
    let mut i = 0usize;
    while i < gray_pixels.len() {
        gray_raw[1 + i * 2] = (gray_pixels[i] >> 8) as u8;
        gray_raw[1 + i * 2 + 1] = (gray_pixels[i] & 0xff) as u8;
        i += 1;
    }
    let gray_chunks = [
        Test_Chunk {
            kind: "tEXt",
            data: &[b'k', 0, b'v'],
        },
        Test_Chunk {
            kind: "tRNS",
            data: &[0x12, 0x34],
        },
        Test_Chunk {
            kind: "bKGD",
            data: &[0x56, 0x78],
        },
    ];
    let gray_png = png_test_build_fixture_simple(4, 1, 16, 0, 0, &gray_raw, &gray_chunks);
    expect_trns_16_modes(
        "gray16_trns",
        &gray_png,
        [
            [0x1234, 0x1234, 0x1234, 0x0000],
            [0x3412, 0x3412, 0x3412, 0xFFFF],
            [0x00FF, 0x00FF, 0x00FF, 0xFFFF],
            [0xFF00, 0xFF00, 0xFF00, 0xFFFF],
        ],
        [0x5678, 0x5678, 0x5678],
    );

    let rgb_pixels = [
        [0x1234u16, 0x5678, 0x9ABC],
        [0x3412, 0x7856, 0xBC9A],
        [0x1234, 0x5678, 0x0000],
        [0xABCD, 0xEF01, 0x2345],
    ];
    let mut rgb_raw = vec![0u8; 1 + 4 * 6];
    rgb_raw[0] = 0;
    let mut pi = 0usize;
    while pi < rgb_pixels.len() {
        let mut c = 0usize;
        while c < 3 {
            let off = 1 + (pi * 3 + c) * 2;
            rgb_raw[off] = (rgb_pixels[pi][c] >> 8) as u8;
            rgb_raw[off + 1] = (rgb_pixels[pi][c] & 0xff) as u8;
            c += 1;
        }
        pi += 1;
    }
    let rgb_chunks = [
        Test_Chunk {
            kind: "tEXt",
            data: &[b'k', 0, b'v'],
        },
        Test_Chunk {
            kind: "tRNS",
            data: &[0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC],
        },
        Test_Chunk {
            kind: "bKGD",
            data: &[0x11, 0x22, 0x33, 0x44, 0x55, 0x66],
        },
    ];
    let rgb_png = png_test_build_fixture_simple(4, 1, 16, 2, 0, &rgb_raw, &rgb_chunks);
    expect_trns_16_modes(
        "rgb16_trns",
        &rgb_png,
        [
            [0x1234, 0x5678, 0x9ABC, 0x0000],
            [0x3412, 0x7856, 0xBC9A, 0xFFFF],
            [0x1234, 0x5678, 0x0000, 0xFFFF],
            [0xABCD, 0xEF01, 0x2345, 0xFFFF],
        ],
        [0x1122, 0x3344, 0x5566],
    );
    return;
}

#[test]
fn png_error_paths_and_nil_img() {
    let ihdr_rgb: &[u8] = &[0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0, 0, 0];
    let ihdr_palette: &[u8] = &[0, 0, 0, 1, 0, 0, 0, 1, 8, 3, 0, 0, 0];
    let bad_sig = b"NOT_A_PNG".to_vec();
    let truncated = make_raw_png(
        &[
            Test_Chunk {
                kind: "IHDR",
                data: ihdr_rgb,
            },
            Test_Chunk {
                kind: "tEXt",
                data: &[b'k', 0, b'v'],
            },
        ],
        false,
    );
    let cases: [(&str, Vec<u8>, Error); 14] = [
        ("bad signature", bad_sig, Error::Invalid_Signature),
        (
            "empty IHDR",
            make_raw_png(
                &[Test_Chunk {
                    kind: "IHDR",
                    data: &[],
                }],
                false,
            ),
            Error::IHDR_Corrupt,
        ),
        (
            "short IHDR",
            make_raw_png(
                &[Test_Chunk {
                    kind: "IHDR",
                    data: &[0, 0, 0, 1, 0],
                }],
                false,
            ),
            Error::IHDR_Corrupt,
        ),
        (
            "IHDR not first",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "tEXt",
                        data: &[b'k', 0, b'v'],
                    },
                    Test_Chunk {
                        kind: "IHDR",
                        data: ihdr_rgb,
                    },
                ],
                false,
            ),
            Error::IHDR_Not_First_Chunk,
        ),
        (
            "invalid PLTE",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: ihdr_rgb,
                    },
                    Test_Chunk {
                        kind: "tEXt",
                        data: &[b'k', 0, b'v'],
                    },
                    Test_Chunk {
                        kind: "PLTE",
                        data: &[1, 2],
                    },
                    Test_Chunk {
                        kind: "IEND",
                        data: &[],
                    },
                ],
                false,
            ),
            Error::PLTE_Invalid_Length,
        ),
        (
            "empty PLTE",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: ihdr_palette,
                    },
                    Test_Chunk {
                        kind: "PLTE",
                        data: &[],
                    },
                    Test_Chunk {
                        kind: "IEND",
                        data: &[],
                    },
                ],
                false,
            ),
            Error::PLTE_Invalid_Length,
        ),
        (
            "IEND with data",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: ihdr_rgb,
                    },
                    Test_Chunk {
                        kind: "IEND",
                        data: &[1],
                    },
                ],
                false,
            ),
            Error::Invalid_Chunk_Length,
        ),
        (
            "data after IEND",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: ihdr_rgb,
                    },
                    Test_Chunk {
                        kind: "IEND",
                        data: &[],
                    },
                    Test_Chunk {
                        kind: "tEXt",
                        data: &[b'k', 0, b'v'],
                    },
                ],
                false,
            ),
            Error::Data_After_IEND,
        ),
        (
            "width past 2^31-1",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: &[0x80, 0, 0, 0, 0, 0, 0, 1, 8, 2, 0, 0, 0],
                    },
                    Test_Chunk {
                        kind: "IEND",
                        data: &[],
                    },
                ],
                false,
            ),
            Error::Invalid_Image_Dimensions,
        ),
        (
            "PLTE past depth",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: &[0, 0, 0, 1, 0, 0, 0, 1, 1, 3, 0, 0, 0],
                    },
                    Test_Chunk {
                        kind: "PLTE",
                        data: &[1, 2, 3, 4, 5, 6, 7, 8, 9],
                    },
                    Test_Chunk {
                        kind: "IEND",
                        data: &[],
                    },
                ],
                false,
            ),
            Error::PLTE_Invalid_Length,
        ),
        (
            "unknown critical",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: ihdr_rgb,
                    },
                    Test_Chunk {
                        kind: "tEXt",
                        data: &[b'k', 0, b'v'],
                    },
                    Test_Chunk {
                        kind: "ABCD",
                        data: &[1],
                    },
                    Test_Chunk {
                        kind: "IEND",
                        data: &[],
                    },
                ],
                false,
            ),
            Error::Unknown_Critical_Chunk,
        ),
        (
            "missing IDAT",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: ihdr_rgb,
                    },
                    Test_Chunk {
                        kind: "tEXt",
                        data: &[b'k', 0, b'v'],
                    },
                    Test_Chunk {
                        kind: "IEND",
                        data: &[],
                    },
                ],
                false,
            ),
            Error::IDAT_Missing,
        ),
        (
            "bad IDAT CRC",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: ihdr_rgb,
                    },
                    Test_Chunk {
                        kind: "tEXt",
                        data: &[b'k', 0, b'v'],
                    },
                    Test_Chunk {
                        kind: "IDAT",
                        data: &[0x78, 0x01],
                    },
                ],
                true,
            ),
            Error::Checksum_Failed,
        ),
        (
            "corrupt zlib IDAT",
            make_raw_png(
                &[
                    Test_Chunk {
                        kind: "IHDR",
                        data: ihdr_rgb,
                    },
                    Test_Chunk {
                        kind: "tEXt",
                        data: &[b'k', 0, b'v'],
                    },
                    Test_Chunk {
                        kind: "IDAT",
                        data: &[0x00, 0x01, 0x02, 0x03],
                    },
                    Test_Chunk {
                        kind: "IEND",
                        data: &[],
                    },
                ],
                false,
            ),
            Error::Unknown_Compression_Method,
        ),
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let kinds = [0u8, 2];
        let mut ki = 0usize;
        while ki < kinds.len() {
            let mut ctx = stream_test_context(kinds[ki], &cases[ci].1);
            let result = load_from_context(&mut ctx, RETURN_METADATA);
            destroy_context(&mut ctx);
            match result {
                Ok(_) => panic!(
                    "{} kind {}: expected {:?}",
                    cases[ci].0, kinds[ki], cases[ci].2
                ),
                Err(err) => assert!(
                    err == cases[ci].2,
                    "{} kind {}: got {:?}, expected {:?}",
                    cases[ci].0,
                    kinds[ki],
                    err,
                    cases[ci].2
                ),
            }
            ki += 1;
        }
        ci += 1;
    }
    let truncated_result = load_from_bytes(&truncated, RETURN_METADATA);
    match truncated_result {
        Ok(_) => panic!("truncated stream accepted"),
        Err(err) => assert!(err == Error::Stream_Too_Short, "got {:?}", err),
    }
    return;
}

#[test]
fn png_chunk_helpers_malformed() {
    let bad_itxt: [&[u8]; 5] = [
        &[b'k', 0, 2, 0, 0, 0],
        &[b'k', 0, 1, 1, 0, 0],
        &[b'k', 0, 0, 0, b'e', b'n'],
        &[b'k', 0, 0, 0, b'e', b'n', 0, b't'],
        &[b'k', 0, 1, 0, b'e', b'n', 0, b'k', 0, 0x00, 0x01, 0x02],
    ];
    let mut i = 0usize;
    while i < bad_itxt.len() {
        let c = raw_chunk(PNG_Chunk_Type::iTXt, bad_itxt[i]);
        assert!(text(&c).is_none(), "malformed iTXt accepted");
        i += 1;
    }
    let short_chrm = raw_chunk(PNG_Chunk_Type::cHRM, &[1, 2, 3]);
    assert!(chrm(&short_chrm).is_none(), "short cHRM accepted");
    let oversized_plte_data = [0u8; 771];
    let oversized_plte = Chunk {
        header: PNG_Chunk_Header {
            length: 3,
            r#type: PNG_Chunk_Type::PLTE,
        },
        data: oversized_plte_data.to_vec(),
        crc: 0,
    };
    assert!(plte(&oversized_plte).is_none(), "oversized PLTE accepted");
    let oversized_hist_data = [0u8; 514];
    let oversized_hist = Chunk {
        header: PNG_Chunk_Header {
            length: 2,
            r#type: PNG_Chunk_Type::hIST,
        },
        data: oversized_hist_data.to_vec(),
        crc: 0,
    };
    assert!(hist(&oversized_hist).is_none(), "oversized hIST accepted");
    return;
}

fn png_test_build_fixture_owned(
    width: i32,
    height: i32,
    depth: u8,
    color_type: u8,
    interlace: u8,
    filtered: &[u8],
    pre_idat: &[(&str, Vec<u8>)],
    post_idat: &[(&str, Vec<u8>)],
) -> Vec<u8> {
    let mut pre: Vec<Test_Chunk<'_>> = Vec::with_capacity(pre_idat.len());
    let mut i = 0usize;
    while i < pre_idat.len() {
        pre.push(Test_Chunk {
            kind: pre_idat[i].0,
            data: &pre_idat[i].1,
        });
        i += 1;
    }
    let mut post: Vec<Test_Chunk<'_>> = Vec::with_capacity(post_idat.len());
    i = 0;
    while i < post_idat.len() {
        post.push(Test_Chunk {
            kind: post_idat[i].0,
            data: &post_idat[i].1,
        });
        i += 1;
    }
    return png_test_build_fixture(
        width, height, depth, color_type, interlace, filtered, &pre, &post,
    );
}

#[test]
fn png_invalid_ancillary_chunks_are_rejected() {
    let gray_profile_raw: &[u8] = &[
        0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, b'm', b'n', b't', b'r', b'G', b'R', b'A', b'Y', b'X',
        b'Y', b'Z', b' ',
    ];
    let mut gray_profile = b"g\0\0".to_vec();
    gray_profile.extend_from_slice(&compress_zlib_for_test(gray_profile_raw));

    let mut ztxt_nul = b"k\0\0".to_vec();
    ztxt_nul.extend_from_slice(&compress_zlib_for_test(&[b'a', 0, b'b']));
    let mut ztxt_tab = b"k\0\0".to_vec();
    ztxt_tab.extend_from_slice(&compress_zlib_for_test(&[b'a', b'\t', b'b']));
    let mut itxt_bad_utf8 = vec![b'k', 0, 1, 0, 0, 0];
    itxt_bad_utf8.extend_from_slice(&compress_zlib_for_test(&[0xC3, 0x28]));
    let rgb_profile_raw: &[u8] = &[
        0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, b'm', b'n', b't', b'r', b'R', b'G', b'B', b' ', b'X',
        b'Y', b'Z', b' ',
    ];
    let mut rgb_profile = b"p\0\0".to_vec();
    rgb_profile.extend_from_slice(&compress_zlib_for_test(rgb_profile_raw));

    let plte: Vec<u8> = vec![10, 20, 30, 40, 50, 60];
    struct Case {
        color_type: u8,
        chunks: Vec<(&'static str, Vec<u8>)>,
        expected: Error,
    }
    let cases = vec![
        Case {
            color_type: 3,
            chunks: vec![("PLTE", plte.clone()), ("hIST", vec![0, 0, 0, 1])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("sPLT", vec![b'p', 0, 8, 1, 2, 3, 4, 0, 1, 5, 6, 7, 8, 0, 2])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("iTXt", vec![b'k', 0, 0, 0, 0, 0, 0xC3, 0x28])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("iTXt", vec![b'k', 0, 0, 0, 0, 0xFF, 0, b'h'])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("iTXt", vec![b'k', 0, 0, 0, b'e', b' ', 0, 0, b'h'])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("iTXt", itxt_bad_utf8.clone())],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("zTXt", ztxt_nul.clone())],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("zTXt", ztxt_tab.clone())],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("tEXt", vec![b'k', 0, b'a', b'\t', b'b'])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("tEXt", vec![b'k', 0, b'a', b'\r', b'\n'])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("tEXt", vec![b'k', 0, 0xA0])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("gAMA", vec![0, 0, 0, 0])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("sRGB", vec![0]), ("iCCP", rgb_profile.clone())],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("mDCV", vec![0u8; 24])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 3,
            chunks: vec![("PLTE", plte.clone()), ("tRNS", vec![1, 2, 3])],
            expected: Error::TNRS_Invalid_Length,
        },
        Case {
            color_type: 3,
            chunks: vec![("PLTE", plte.clone()), ("bKGD", vec![2])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 3,
            chunks: vec![("PLTE", plte.clone()), ("hIST", vec![0, 1])],
            expected: Error::Invalid_Chunk_Length,
        },
        Case {
            color_type: 3,
            chunks: vec![("sBIT", vec![8, 8, 9]), ("PLTE", plte.clone())],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("tRNS", vec![0, 1])],
            expected: Error::TNRS_Invalid_Length,
        },
        Case {
            color_type: 2,
            chunks: vec![("bKGD", vec![0, 1])],
            expected: Error::BKGD_Invalid_Length,
        },
        Case {
            color_type: 2,
            chunks: vec![("sBIT", vec![8, 8])],
            expected: Error::Invalid_Chunk_Length,
        },
        Case {
            color_type: 2,
            chunks: vec![("gAMA", vec![0, 1, 2])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("gAMA", vec![0x80, 0, 0, 0])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![(
                "cHRM",
                vec![
                    0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0,
                    0, 1, 0x80, 0, 0, 1,
                ],
            )],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("cLLI", vec![0xD6, 0x2B, 0xCB, 0x77, 0, 0, 0, 1])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![(
                "mDCV",
                vec![
                    0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 0, 0, 1, 0xFF, 0, 0, 0,
                ],
            )],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("pHYs", vec![0x80, 0, 0, 0, 0, 0, 0, 1, 1])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("acTL", vec![0, 0, 0, 1, 0x80, 0, 0, 0])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("acTL", vec![0, 0, 0, 1])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("tEXt", vec![1, 0, b'x'])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("iTXt", vec![b'a', 0, 0, 5, 0, 0, b'b'])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("zTXt", vec![b'a', 0, 0, 0x78, 0x9C, 1])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("iCCP", gray_profile.clone())],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![("abcd", vec![1])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            color_type: 2,
            chunks: vec![
                ("sPLT", vec![b'p', 0, 8, 1, 2, 3, 4, 0, 1]),
                ("sPLT", vec![b'p', 0, 8, 5, 6, 7, 8, 0, 1]),
            ],
            expected: Error::Duplicate_Chunk,
        },
        Case {
            color_type: 4,
            chunks: vec![("tRNS", vec![0, 1])],
            expected: Error::TRNS_Encountered_Unexpectedly,
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let filtered_owned: Vec<u8>;
        let filtered: &[u8];
        if cases[ci].color_type == 3 {
            filtered_owned = vec![0, 0, 1];
            filtered = &filtered_owned;
        } else {
            filtered_owned = vec![0, 1, 2, 3, 4, 5, 6];
            filtered = &filtered_owned;
        }
        let data = png_test_build_fixture_owned(
            2,
            1,
            8,
            cases[ci].color_type,
            0,
            filtered,
            &cases[ci].chunks,
            &[],
        );
        let opts_list = [DEFAULT, RETURN_METADATA];
        let mut oi = 0usize;
        while oi < opts_list.len() {
            match load_from_bytes(&data, opts_list[oi]) {
                Ok(_) => panic!(
                    "case {} opts {}: load succeeded, expected {:?}",
                    ci, oi, cases[ci].expected
                ),
                Err(err) => assert!(
                    err == cases[ci].expected,
                    "case {} opts {}: got {:?}, expected {:?}",
                    ci,
                    oi,
                    err,
                    cases[ci].expected
                ),
            }
            oi += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn png_third_edition_colour_chunks() {
    let cicp_ok = [
        ([9u8, 16, 0, 1], [9u8, 16, 0, 1]),
        ([1, 13, 0, 1], [1, 13, 0, 1]),
        ([9, 18, 0, 0], [9, 18, 0, 0]),
    ];
    let mut i = 0usize;
    while i < cicp_ok.len() {
        let chunk = raw_chunk(PNG_Chunk_Type::cICP, &cicp_ok[i].0);
        match cicp(&chunk) {
            Some(got) => assert!(
                got.color_primaries == cicp_ok[i].1[0]
                    && got.transfer_characteristics == cicp_ok[i].1[1]
                    && got.matrix_coefficients == cicp_ok[i].1[2]
                    && got.video_full_range_flag == cicp_ok[i].1[3],
                "cICP fields differ"
            ),
            None => panic!("cICP case {} rejected", i),
        }
        i += 1;
    }
    let bad_cicp = [
        (PNG_Chunk_Type::sRGB, vec![1u8, 13, 0, 1]),
        (PNG_Chunk_Type::cICP, vec![1, 13, 0]),
        (PNG_Chunk_Type::cICP, vec![1, 13, 0, 1, 0]),
        (PNG_Chunk_Type::cICP, vec![1, 13, 1, 1]),
        (PNG_Chunk_Type::cICP, vec![1, 13, 0, 2]),
    ];
    i = 0;
    while i < bad_cicp.len() {
        let chunk = raw_chunk(bad_cicp[i].0, &bad_cicp[i].1);
        assert!(cicp(&chunk).is_none(), "bad cICP case {} accepted", i);
        i += 1;
    }
    let mdcv_raw = mDCV_Raw {
        r: CIE_1931_16_Raw { x: 34000, y: 16000 },
        g: CIE_1931_16_Raw { x: 13250, y: 34500 },
        b: CIE_1931_16_Raw { x: 7500, y: 3000 },
        w: CIE_1931_16_Raw { x: 15635, y: 16450 },
        max_luminance: 10_000_000,
        min_luminance: 50,
    };
    let mdcv_bytes = crate::png_common::mdcv_raw_to_bytes(mdcv_raw);
    let mdcv_chunk = raw_chunk(PNG_Chunk_Type::mDCV, &mdcv_bytes);
    match mdcv(&mdcv_chunk) {
        Some(got) => {
            assert!(got.r.x == 34000.0 / 50000.0, "r.x");
            assert!(got.r.y == 16000.0 / 50000.0, "r.y");
            assert!(got.g.x == 13250.0 / 50000.0, "g.x");
            assert!(got.g.y == 34500.0 / 50000.0, "g.y");
            assert!(got.b.x == 7500.0 / 50000.0, "b.x");
            assert!(got.b.y == 3000.0 / 50000.0, "b.y");
            assert!(got.w.x == 15635.0 / 50000.0, "w.x");
            assert!(got.w.y == 16450.0 / 50000.0, "w.y");
            assert!(got.max_luminance == 1000.0, "max luminance");
            assert!(got.min_luminance == 50.0 / 10000.0, "min luminance");
        }
        None => panic!("mDCV rejected"),
    }
    assert!(
        mdcv(&raw_chunk(PNG_Chunk_Type::cHRM, &mdcv_bytes)).is_none(),
        "mDCV type check"
    );
    assert!(
        mdcv(&raw_chunk(PNG_Chunk_Type::mDCV, &mdcv_bytes[..23])).is_none(),
        "mDCV length check"
    );
    let clli_raw = cLLI_Raw {
        max_content_light_level: 10_000_000,
        max_frame_average_light_level: 4_000_000,
    };
    let clli_bytes = crate::png_common::clli_raw_to_bytes(clli_raw);
    let clli_chunk = raw_chunk(PNG_Chunk_Type::cLLI, &clli_bytes);
    match clli(&clli_chunk) {
        Some(got) => {
            assert!(got.max_content_light_level == 1000.0, "clli max content");
            assert!(
                got.max_frame_average_light_level == 400.0,
                "clli max frame average"
            );
        }
        None => panic!("cLLI rejected"),
    }
    assert!(
        clli(&raw_chunk(PNG_Chunk_Type::gAMA, &clli_bytes)).is_none(),
        "cLLI type check"
    );
    assert!(
        clli(&raw_chunk(PNG_Chunk_Type::cLLI, &clli_bytes[..7])).is_none(),
        "cLLI length check"
    );

    let plte: &[u8] = &[10, 20, 30];
    let cicp: &[u8] = &[9, 16, 0, 1];
    let exif: &[u8] = &[b'I', b'I', 42, 0, 8, 0, 0, 0];
    let dsig: &[u8] = &[0x30, 0x03, 0x02, 0x01, 0x01];
    struct Place_Case<'a> {
        name: &'static str,
        color_type: u8,
        chunks: Vec<Test_Chunk<'a>>,
        want: Error,
    }
    let place_cases = [
        Place_Case {
            name: "cICP/mDCV/cLLI before PLTE",
            color_type: 3,
            chunks: vec![
                Test_Chunk {
                    kind: "cICP",
                    data: cicp,
                },
                Test_Chunk {
                    kind: "mDCV",
                    data: &mdcv_bytes,
                },
                Test_Chunk {
                    kind: "cLLI",
                    data: &clli_bytes,
                },
                Test_Chunk {
                    kind: "PLTE",
                    data: plte,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::None,
        },
        Place_Case {
            name: "cICP after PLTE",
            color_type: 3,
            chunks: vec![
                Test_Chunk {
                    kind: "PLTE",
                    data: plte,
                },
                Test_Chunk {
                    kind: "cICP",
                    data: cicp,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::Chunk_Out_Of_Order,
        },
        Place_Case {
            name: "mDCV after IDAT",
            color_type: 2,
            chunks: vec![
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "mDCV",
                    data: &mdcv_bytes,
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::Chunk_Out_Of_Order,
        },
        Place_Case {
            name: "cLLI after IDAT",
            color_type: 2,
            chunks: vec![
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "cLLI",
                    data: &clli_bytes,
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::Chunk_Out_Of_Order,
        },
        Place_Case {
            name: "duplicate cICP",
            color_type: 2,
            chunks: vec![
                Test_Chunk {
                    kind: "cICP",
                    data: cicp,
                },
                Test_Chunk {
                    kind: "cICP",
                    data: cicp,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::Duplicate_Chunk,
        },
        Place_Case {
            name: "eXIf before IDAT",
            color_type: 2,
            chunks: vec![
                Test_Chunk {
                    kind: "eXIf",
                    data: exif,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::None,
        },
        Place_Case {
            name: "eXIf after IDAT",
            color_type: 2,
            chunks: vec![
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "eXIf",
                    data: exif,
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::Chunk_Out_Of_Order,
        },
        Place_Case {
            name: "duplicate eXIf",
            color_type: 2,
            chunks: vec![
                Test_Chunk {
                    kind: "eXIf",
                    data: exif,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "eXIf",
                    data: exif,
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::Duplicate_Chunk,
        },
        Place_Case {
            name: "paired dSIG chunks",
            color_type: 2,
            chunks: vec![
                Test_Chunk {
                    kind: "dSIG",
                    data: dsig,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "dSIG",
                    data: dsig,
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::None,
        },
        Place_Case {
            name: "stacked dSIG chunks",
            color_type: 2,
            chunks: vec![
                Test_Chunk {
                    kind: "dSIG",
                    data: dsig,
                },
                Test_Chunk {
                    kind: "dSIG",
                    data: dsig,
                },
                Test_Chunk {
                    kind: "IDAT",
                    data: &[],
                },
                Test_Chunk {
                    kind: "dSIG",
                    data: dsig,
                },
                Test_Chunk {
                    kind: "dSIG",
                    data: dsig,
                },
                Test_Chunk {
                    kind: "IEND",
                    data: &[],
                },
            ],
            want: Error::None,
        },
    ];
    let mut ci = 0usize;
    while ci < place_cases.len() {
        let data = png_build_1x1(place_cases[ci].color_type, &place_cases[ci].chunks);
        match load_from_bytes(&data, RETURN_METADATA) {
            Ok(img) => {
                assert!(
                    place_cases[ci].want == Error::None,
                    "{}: got success, expected {:?}",
                    place_cases[ci].name,
                    place_cases[ci].want
                );
                if place_cases[ci].name == "paired dSIG chunks" {
                    let info = match &img.metadata {
                        Some(v) => v,
                        None => panic!("paired dSIG: no metadata"),
                    };
                    assert!(info.chunks.len() == 2, "dSIG chunk count");
                    assert!(
                        info.chunks[0].header.r#type == PNG_Chunk_Type::dSIG,
                        "dSIG first"
                    );
                    assert!(
                        info.chunks[1].header.r#type == PNG_Chunk_Type::dSIG,
                        "dSIG second"
                    );
                    assert!(
                        info.pre_idat_chunk_count == 1,
                        "pre_idat_chunk_count {}",
                        info.pre_idat_chunk_count
                    );
                }
            }
            Err(err) => assert!(
                err == place_cases[ci].want,
                "{}: got {:?}, expected {:?}",
                place_cases[ci].name,
                err,
                place_cases[ci].want
            ),
        }
        ci += 1;
    }
    return;
}

#[test]
fn png_chunk_helpers_type_and_length_guards() {
    let bad_len_text = Chunk {
        header: PNG_Chunk_Header {
            length: 99,
            r#type: PNG_Chunk_Type::tEXt,
        },
        data: vec![b'k', 0, b'v'],
        crc: 0,
    };
    assert!(text(&bad_len_text).is_none(), "bad length tEXt accepted");
    assert!(
        iccp(&raw_chunk(PNG_Chunk_Type::tEXt, &[b'a', 0, 0])).is_none(),
        "wrong type iCCP accepted"
    );
    assert!(
        sbit(&raw_chunk(PNG_Chunk_Type::tEXt, &[8, 8, 8])).is_none(),
        "wrong type sBIT accepted"
    );
    let chrm_dummy = [0u8; 32];
    assert!(
        chrm(&raw_chunk(PNG_Chunk_Type::tEXt, &chrm_dummy)).is_none(),
        "wrong type cHRM accepted"
    );
    assert!(
        exif(&raw_chunk(PNG_Chunk_Type::tEXt, &[b'I', b'I', 42, 0])).is_none(),
        "wrong type eXIf accepted"
    );
    assert!(
        splt(&raw_chunk(PNG_Chunk_Type::sPLT, &[0, 8])).is_none(),
        "empty sPLT accepted"
    );
    let splt8_data: &[u8] = &[
        b'p', b'8', 0, 8, 10, 20, 30, 255, 0x01, 0x2C, 40, 50, 60, 128, 0x00, 0x0A,
    ];
    match splt(&raw_chunk(PNG_Chunk_Type::sPLT, splt8_data)) {
        Some(s8) => {
            assert!(s8.name == "p8", "s8 name");
            assert!(s8.depth == 8, "s8 depth");
            assert!(s8.used == 2, "s8 used");
            match s8.entries {
                sPLT_Entries::List_8(entries) => {
                    assert!(entries.len() == 2, "s8 entries len");
                    assert!(entries[0].color == [10, 20, 30, 255], "s8 color 0");
                    assert!(entries[0].frequency == 300, "s8 freq 0");
                    assert!(entries[1].color == [40, 50, 60, 128], "s8 color 1");
                    assert!(entries[1].frequency == 10, "s8 freq 1");
                }
                _ => panic!("s8 entries not 8-bit"),
            }
        }
        None => panic!("valid sPLT8 rejected"),
    }
    let splt16_data: &[u8] = &[
        b'p', b'1', b'6', 0, 16, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xFF, 0xFF, 0x03, 0xE8, 0x00,
        0x10, 0x00, 0x20, 0x00, 0x30, 0x80, 0x00, 0x00, 0x05,
    ];
    match splt(&raw_chunk(PNG_Chunk_Type::sPLT, splt16_data)) {
        Some(s16) => {
            assert!(s16.name == "p16", "s16 name");
            assert!(s16.depth == 16, "s16 depth");
            assert!(s16.used == 2, "s16 used");
            match s16.entries {
                sPLT_Entries::List_16(entries) => {
                    assert!(entries.len() == 2, "s16 entries len");
                    assert!(
                        entries[0].color == [0x1234, 0x5678, 0x9ABC, 0xFFFF],
                        "s16 color 0"
                    );
                    assert!(entries[0].frequency == 1000, "s16 freq 0");
                    assert!(
                        entries[1].color == [0x0010, 0x0020, 0x0030, 0x8000],
                        "s16 color 1"
                    );
                    assert!(entries[1].frequency == 5, "s16 freq 1");
                }
                _ => panic!("s16 entries not 16-bit"),
            }
        }
        None => panic!("valid sPLT16 rejected"),
    }
    return;
}

fn save_roundtrip_image(
    img: &Image,
    level: Deflate_Level,
    filter: Filter_Strategy,
) -> Result<Image, Error> {
    let mut buf = Vec::new();
    let save_result = save_to_buffer(
        &mut buf,
        Some(img),
        DEFAULT,
        level,
        filter,
        Save_Options::default(),
    );
    match save_result {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let loaded = load_from_bytes(&buf, DEFAULT.with(Options::do_not_expand_channels));
    match loaded {
        Ok(out) => {
            assert!(out.width == img.width, "roundtrip width");
            assert!(out.height == img.height, "roundtrip height");
            assert!(out.channels == img.channels, "roundtrip channels");
            assert!(out.depth == img.depth, "roundtrip depth");
            assert!(out.pixels == img.pixels, "roundtrip pixels");
            let want = Ok(out.clone());
            expect_stream_loads(
                "png_save",
                &buf,
                DEFAULT.with(Options::do_not_expand_channels),
                &want,
            );
            return Ok(out);
        }
        Err(err) => return Err(err),
    }
}

#[test]
fn png_save_matrix() {
    let levels = [
        Deflate_Level::Stored,
        Deflate_Level::Level_1,
        Deflate_Level::Default,
        Deflate_Level::Best,
    ];
    let widths = [1i32, 2, 3, 17];
    let filters = [
        Filter_Strategy::None,
        Filter_Strategy::Sub,
        Filter_Strategy::Up,
        Filter_Strategy::Average,
        Filter_Strategy::Paeth,
        Filter_Strategy::Adaptive,
    ];
    let mut channels = 1i32;
    while channels <= 4 {
        let depths = [8i32, 16];
        let mut di = 0usize;
        while di < depths.len() {
            let mut wi = 0usize;
            while wi < widths.len() {
                let img = png_save_test_image(widths[wi], 13, channels, depths[di]);
                let mut fi = 0usize;
                while fi < filters.len() {
                    let mut li = 0usize;
                    while li < levels.len() {
                        match save_roundtrip_image(&img, levels[li], filters[fi]) {
                            Ok(_) => {}
                            Err(err) => panic!(
                                "{}x13x{}@{} {:?} {:?}: save/load failed {:?}",
                                widths[wi], channels, depths[di], levels[li], filters[fi], err
                            ),
                        }
                        li += 1;
                    }
                    fi += 1;
                }
                wi += 1;
            }
            di += 1;
        }
        channels += 1;
    }
    return;
}

#[test]
fn png_save_invalid() {
    let mut buf = Vec::new();
    let img = png_save_test_image(4, 4, 3, 8);
    match save_to_buffer(
        &mut buf,
        None,
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Input_Image, "nil img: {:?}", err),
        Ok(()) => panic!("nil img accepted"),
    }
    let mut bad = img.clone();
    bad.width = 0;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Image_Dimensions, "width 0: {:?}", err),
        Ok(()) => panic!("width 0 accepted"),
    }
    bad = img.clone();
    bad.height = 0;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Err(err) => assert!(
            err == Error::Invalid_Image_Dimensions,
            "height 0: {:?}",
            err
        ),
        Ok(()) => panic!("height 0 accepted"),
    }
    bad = img.clone();
    bad.channels = 0;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Err(err) => assert!(
            err == Error::Invalid_Number_Of_Channels,
            "channels 0: {:?}",
            err
        ),
        Ok(()) => panic!("channels 0 accepted"),
    }
    bad = img.clone();
    bad.channels = 5;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Err(err) => assert!(
            err == Error::Invalid_Number_Of_Channels,
            "channels 5: {:?}",
            err
        ),
        Ok(()) => panic!("channels 5 accepted"),
    }
    bad = img.clone();
    bad.depth = 1;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Image_Depth, "depth 1: {:?}", err),
        Ok(()) => panic!("depth 1 accepted"),
    }
    bad = img.clone();
    bad.depth = 32;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Image_Depth, "depth 32: {:?}", err),
        Ok(()) => panic!("depth 32 accepted"),
    }
    bad = img.clone();
    bad.width = 5;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Input_Image, "pixel count: {:?}", err),
        Ok(()) => panic!("pixel count accepted"),
    }
    match save_to_buffer(
        &mut buf,
        Some(&img),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy(6),
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "filter 6: {:?}", err),
        Ok(()) => panic!("invalid filter accepted"),
    }
    return;
}

#[test]
fn png_save_adam7_all_modes() {
    let dims = [[1i32, 1], [1, 5], [5, 1], [2, 2], [3, 3], [7, 9], [17, 13]];
    let filters = [
        Filter_Strategy::None,
        Filter_Strategy::Sub,
        Filter_Strategy::Up,
        Filter_Strategy::Average,
        Filter_Strategy::Paeth,
        Filter_Strategy::Adaptive,
    ];
    let mut channels = 1i32;
    while channels <= 4 {
        let depths = [8i32, 16];
        let mut di = 0usize;
        while di < depths.len() {
            let mut dim_i = 0usize;
            while dim_i < dims.len() {
                let img = png_save_test_image(dims[dim_i][0], dims[dim_i][1], channels, depths[di]);
                let mut fi = 0usize;
                while fi < filters.len() {
                    let mut opts = Save_Options::default();
                    opts.interlace = PNG_Interlace_Method::Adam7;
                    let mut buf = Vec::new();
                    match save_to_buffer(
                        &mut buf,
                        Some(&img),
                        DEFAULT,
                        Deflate_Level::Default,
                        filters[fi],
                        opts,
                    ) {
                        Ok(()) => {}
                        Err(err) => panic!(
                            "adam7 {}x{}x{}@{} {:?}: {:?}",
                            dims[dim_i][0], dims[dim_i][1], channels, depths[di], filters[fi], err
                        ),
                    }
                    let load_opts = DEFAULT
                        .with(Options::do_not_expand_channels)
                        .with(Options::return_metadata);
                    match load_from_bytes(&buf, load_opts) {
                        Ok(out) => {
                            let info = match &out.metadata {
                                Some(v) => v,
                                None => panic!("adam7: missing metadata"),
                            };
                            assert!(
                                info.header.interlace_method == PNG_Interlace_Method::Adam7,
                                "adam7 header interlace"
                            );
                            assert!(out.pixels == img.pixels, "adam7 pixels");
                            let want = Ok(out.clone());
                            expect_stream_loads(
                                "png_save_adam7",
                                &buf,
                                DEFAULT.with(Options::do_not_expand_channels),
                                &want,
                            );
                        }
                        Err(err) => panic!("adam7 load failed: {:?}", err),
                    }
                    fi += 1;
                }
                dim_i += 1;
            }
            di += 1;
        }
        channels += 1;
    }
    return;
}

#[test]
fn png_save_strategies() {
    let rgba = png_save_test_image(19, 13, 4, 8);
    let strategies = [
        Strategy::Default,
        Strategy::Filtered,
        Strategy::Huffman_Only,
        Strategy::RLE,
        Strategy::Fixed,
    ];
    let interlaces = [PNG_Interlace_Method::None, PNG_Interlace_Method::Adam7];
    let mut si = 0usize;
    while si < strategies.len() {
        let mut ii = 0usize;
        while ii < interlaces.len() {
            let mut opts = Save_Options::default();
            opts.strategy = strategies[si];
            opts.interlace = interlaces[ii];
            let mut buf = Vec::new();
            match save_to_buffer(
                &mut buf,
                Some(&rgba),
                DEFAULT,
                Deflate_Level::Level_6,
                Filter_Strategy::Adaptive,
                opts,
            ) {
                Ok(()) => {}
                Err(err) => panic!(
                    "strategy {:?} interlace {:?}: {:?}",
                    strategies[si], interlaces[ii], err
                ),
            }
            match load_from_bytes(&buf, DEFAULT) {
                Ok(out) => assert!(out.pixels == rgba.pixels, "strategy pixels"),
                Err(err) => panic!("strategy load failed: {:?}", err),
            }
            ii += 1;
        }
        si += 1;
    }
    return;
}

#[test]
fn png_save_conflicts_and_builder_validation() {
    let incompat = Error::Incompatible_Options;
    let mut buf = Vec::new();
    let g8 = png_save_test_image(4, 4, 1, 8);
    let g16 = png_save_test_image(4, 4, 1, 16);
    let ga8 = png_save_test_image(4, 4, 2, 8);
    let rgb8 = png_save_test_image(4, 4, 3, 8);
    let rgba = png_save_test_image(4, 4, 4, 8);
    let mut opts = Save_Options::default();
    opts.interlace = PNG_Interlace_Method(9);
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "bad interlace {:?}", err),
        Ok(()) => panic!("bad interlace accepted"),
    }
    opts = Save_Options::default();
    opts.strategy = Strategy(9);
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == incompat, "bad strategy {:?}", err),
        Ok(()) => panic!("bad strategy accepted"),
    }
    let mut bit_depth_cases: [(&Image, u8); 5] =
        [(&rgb8, 4), (&ga8, 4), (&rgba, 4), (&g16, 4), (&g8, 3)];
    let mut bi = 0usize;
    while bi < bit_depth_cases.len() {
        let mut opts = Save_Options::default();
        opts.bit_depth = bit_depth_cases[bi].1;
        match save_to_buffer(
            &mut buf,
            Some(bit_depth_cases[bi].0),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts,
        ) {
            Err(err) => assert!(err == incompat, "bit depth case {}: {:?}", bi, err),
            Ok(()) => panic!("bit depth case {} accepted", bi),
        }
        bi += 1;
    }
    let plte5 = match make_plte(&[[1, 2, 3], [4, 5, 6], [7, 8, 9], [10, 11, 12], [13, 14, 15]]) {
        Ok(v) => v,
        Err(err) => panic!("plte5 failed {:?}", err),
    };
    let chunks = [plte5.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &chunks;
    match save_to_buffer(
        &mut buf,
        Some(&ga8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == incompat, "ga8 plte {:?}", err),
        Ok(()) => panic!("ga8 plte accepted"),
    }
    match save_to_buffer(
        &mut buf,
        Some(&g16),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == incompat, "g16 plte {:?}", err),
        Ok(()) => panic!("g16 plte accepted"),
    }
    let dup_plte = [plte5.clone(), plte5.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &dup_plte;
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == incompat, "dup plte {:?}", err),
        Ok(()) => panic!("dup plte accepted"),
    }
    let mut opts = Save_Options::default();
    opts.bit_depth = 2;
    opts.chunks = &chunks;
    match save_to_buffer(
        &mut buf,
        Some(&g8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == incompat, "g8 bit2 plte {:?}", err),
        Ok(()) => panic!("g8 bit2 plte accepted"),
    }
    let mut pal_oob = Image::default();
    pal_oob.width = 2;
    pal_oob.height = 2;
    pal_oob.channels = 1;
    pal_oob.depth = 8;
    pal_oob.pixels = vec![5, 1, 1, 1];
    let mut opts = Save_Options::default();
    opts.bit_depth = 4;
    opts.chunks = &chunks;
    match save_to_buffer(
        &mut buf,
        Some(&pal_oob),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == incompat, "pal oob {:?}", err),
        Ok(()) => panic!("pal oob accepted"),
    }
    let trns_g = match make_trns_gray(16) {
        Ok(v) => v,
        Err(_) => panic!("trns_g"),
    };
    let trns_rgb = match make_trns_rgb([0, 0, 256]) {
        Ok(v) => v,
        Err(_) => panic!("trns_rgb"),
    };
    let trns_pal = match make_trns_palette(&[0, 1, 2, 3, 4, 5]) {
        Ok(v) => v,
        Err(_) => panic!("trns_pal"),
    };
    let trns_g_arr = [trns_g.clone()];
    let trns_rgb_arr = [trns_rgb.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &trns_g_arr;
    match save_to_buffer(
        &mut buf,
        Some(&ga8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("ga8 trns_g"),
    }
    let mut opts = Save_Options::default();
    opts.chunks = &trns_rgb_arr;
    match save_to_buffer(
        &mut buf,
        Some(&rgba),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("rgba trns_rgb"),
    }
    let mut opts = Save_Options::default();
    opts.bit_depth = 4;
    opts.chunks = &trns_g_arr;
    match save_to_buffer(
        &mut buf,
        Some(&g8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("g8 bit4 trns_g"),
    }
    let mut opts = Save_Options::default();
    opts.chunks = &trns_rgb_arr;
    match save_to_buffer(
        &mut buf,
        Some(&g8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("g8 trns_rgb"),
    }
    let mut opts = Save_Options::default();
    opts.chunks = &trns_g_arr;
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("rgb8 trns_g"),
    }
    let mut opts = Save_Options::default();
    opts.chunks = &trns_rgb_arr;
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("rgb8 trns_rgb"),
    }
    let mut pal_ok = Image::default();
    pal_ok.width = 2;
    pal_ok.height = 2;
    pal_ok.channels = 1;
    pal_ok.depth = 8;
    pal_ok.pixels = vec![0, 1, 2, 1];
    let pal_ok_chunks = [plte5.clone(), trns_pal.clone()];
    let mut opts = Save_Options::default();
    opts.bit_depth = 4;
    opts.chunks = &pal_ok_chunks;
    match save_to_buffer(
        &mut buf,
        Some(&pal_ok),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat, "pal_ok chunks {:?}", e),
        Ok(()) => panic!("pal_ok trns_pal accepted"),
    }
    let bkgd_pal_oob = match make_bkgd_palette(5) {
        Ok(v) => v,
        Err(_) => panic!("bkgd_pal"),
    };
    let bkgd_g_oob = match make_bkgd_gray(16) {
        Ok(v) => v,
        Err(_) => panic!("bkgd_g"),
    };
    let bkgd_rgb_oob = match make_bkgd_rgb([0, 256, 0]) {
        Ok(v) => v,
        Err(_) => panic!("bkgd_rgb"),
    };
    let b1 = [plte5.clone(), bkgd_pal_oob.clone()];
    let mut opts = Save_Options::default();
    opts.bit_depth = 4;
    opts.chunks = &b1;
    match save_to_buffer(
        &mut buf,
        Some(&pal_ok),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("pal bkgd pal oob"),
    }
    let b2 = [plte5.clone(), bkgd_g_oob.clone()];
    let mut opts = Save_Options::default();
    opts.bit_depth = 4;
    opts.chunks = &b2;
    match save_to_buffer(
        &mut buf,
        Some(&pal_ok),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("pal bkgd g oob"),
    }
    let b3 = [bkgd_g_oob.clone()];
    let mut opts = Save_Options::default();
    opts.bit_depth = 4;
    opts.chunks = &b3;
    match save_to_buffer(
        &mut buf,
        Some(&g8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("g8 bkgd g oob"),
    }
    let b4 = [bkgd_rgb_oob.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &b4;
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("rgb8 bkgd rgb oob"),
    }

    let sbit1 = match make_sbit(&[8]) {
        Ok(v) => v,
        Err(_) => panic!("sbit1"),
    };
    let sbit3 = match make_sbit(&[8, 9, 8]) {
        Ok(v) => v,
        Err(_) => panic!("sbit3"),
    };
    let hist3 = match make_hist(&[1, 2, 3]) {
        Ok(v) => v,
        Err(_) => panic!("hist3"),
    };
    let gama = match make_gamma(0.45455) {
        Ok(v) => v,
        Err(_) => panic!("gama"),
    };
    let s1 = [sbit1.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &s1;
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("rgb8 sbit1"),
    }
    let s3 = [sbit3.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &s3;
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("rgb8 sbit3"),
    }
    let mut opts = Save_Options::default();
    opts.bit_depth = 4;
    opts.chunks = &s1;
    match save_to_buffer(
        &mut buf,
        Some(&g8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("g8 bit4 sbit1"),
    }
    let h3 = [hist3.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &h3;
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("rgb8 hist3"),
    }
    let ph = [plte5.clone(), hist3.clone()];
    let mut opts = Save_Options::default();
    opts.bit_depth = 4;
    opts.chunks = &ph;
    match save_to_buffer(
        &mut buf,
        Some(&pal_ok),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("pal_ok hist3"),
    }
    let g2 = [gama.clone(), gama.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &g2;
    match save_to_buffer(
        &mut buf,
        Some(&rgb8),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("rgb8 dup gama"),
    }

    let bad_chunks_types = [
        PNG_Chunk_Type::IHDR,
        PNG_Chunk_Type::IDAT,
        PNG_Chunk_Type::IEND,
        PNG_Chunk_Type::CgBI,
        PNG_Chunk_Type(0),
        PNG_Chunk_Type::from_bytes([b't', b'1', b's', b't']),
        PNG_Chunk_Type::PLTE,
    ];
    let bad_chunks_data: [&[u8]; 7] = [&[0], &[0], &[], &[0], &[0], &[0], &[1, 2]];
    let mut bci = 0usize;
    while bci < bad_chunks_types.len() {
        let bc = raw_chunk(bad_chunks_types[bci], bad_chunks_data[bci]);
        let arr = [bc];
        let mut opts = Save_Options::default();
        opts.chunks = &arr;
        match save_to_buffer(
            &mut buf,
            Some(&rgb8),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts,
        ) {
            Err(e) => assert!(e == incompat, "bad chunk {} accepted {:?}", bci, e),
            Ok(()) => panic!("bad chunk {} accepted", bci),
        }
        bci += 1;
    }
    assert!(
        make_chunk(PNG_Chunk_Type(0), &[]).is_err(),
        "make_chunk type0"
    );
    assert!(make_plte(&[]).is_err(), "make_plte empty");
    assert!(make_sbit(&[]).is_err(), "make_sbit empty");
    assert!(make_sbit(&[0]).is_err(), "make_sbit zero");
    assert!(make_sbit(&[17]).is_err(), "make_sbit 17");
    assert!(make_gamma(0.0).is_err(), "gamma 0");
    assert!(make_gamma(-1.0).is_err(), "gamma -1");
    assert!(make_gamma(1e-9).is_err(), "gamma tiny");
    assert!(make_gamma(f32::NAN).is_err(), "gamma nan");
    assert!(make_gamma(f32::INFINITY).is_err(), "gamma inf");
    let mut c = cHRM::default();
    c.w.x = -0.1;
    c.w.y = 0.3;
    assert!(make_chrm(c).is_err(), "chrm neg");
    assert!(make_srgb(sRGB_Rendering_Intent(9)).is_err(), "srgb 9");
    assert!(
        make_cicp(cICP {
            color_primaries: 1,
            transfer_characteristics: 13,
            matrix_coefficients: 1,
            video_full_range_flag: 1
        })
        .is_err(),
        "cicp matrix"
    );
    assert!(
        make_cicp(cICP {
            color_primaries: 1,
            transfer_characteristics: 13,
            matrix_coefficients: 0,
            video_full_range_flag: 2
        })
        .is_err(),
        "cicp flag"
    );
    let mut md = mDCV::default();
    md.r.x = 2.0;
    md.r.y = 0.3;
    assert!(make_mdcv(md).is_err(), "mdcv range");
    assert!(
        make_clli(cLLI {
            max_content_light_level: -1.0,
            max_frame_average_light_level: 0.0
        })
        .is_err(),
        "clli neg"
    );
    assert!(
        make_clli(cLLI {
            max_content_light_level: 300000.0,
            max_frame_average_light_level: 0.0
        })
        .is_err(),
        "clli big"
    );
    assert!(make_gamma(30000.0).is_err(), "gamma huge");
    let mut unit_bad = pHYs::default();
    unit_bad.unit = pHYs_Unit(9);
    assert!(make_phys(unit_bad).is_err(), "phys unit");
    let mut phys_big = pHYs::default();
    phys_big.ppu_x = 0x8000_0000;
    phys_big.ppu_y = 1;
    assert!(make_phys(phys_big).is_err(), "phys huge");
    assert!(
        make_time_raw(tIME {
            year: 2026,
            month: 0,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0
        })
        .is_err(),
        "time month 0"
    );
    assert!(
        make_time_raw(tIME {
            year: 2026,
            month: 12,
            day: 32,
            hour: 0,
            minute: 0,
            second: 0
        })
        .is_err(),
        "time day 32"
    );
    assert!(
        make_time_raw(tIME {
            year: 2026,
            month: 12,
            day: 16,
            hour: 24,
            minute: 0,
            second: 0
        })
        .is_err(),
        "time hour 24"
    );
    assert!(
        make_time_raw(tIME {
            year: 2026,
            month: 12,
            day: 16,
            hour: 0,
            minute: 0,
            second: 61
        })
        .is_err(),
        "time second 61"
    );
    assert!(make_exif(&[b'M', b'M', 0]).is_err(), "exif short");
    assert!(make_exif(&[b'X', b'Y', 0, 42]).is_err(), "exif bad");
    assert!(
        make_iccp("bad  name", &[1], DEFAULT_LEVEL).is_err(),
        "iccp bad name"
    );
    assert!(
        make_iccp("valid", &[], DEFAULT_LEVEL).is_err(),
        "iccp nil profile"
    );
    assert!(make_text("", "v").is_err(), "text empty");
    assert!(make_text(" lead", "v").is_err(), "text lead space");
    assert!(make_text("trail ", "v").is_err(), "text trail space");
    assert!(make_text("double  space", "v").is_err(), "text dbl space");
    assert!(make_text("ctrl\x1fchar", "v").is_err(), "text ctrl");
    assert!(make_text("k", "has\0nul").is_err(), "text nul");
    assert!(
        make_ztxt("k", "has\0nul", DEFAULT_LEVEL).is_err(),
        "ztxt nul"
    );
    assert!(make_text("k", "tab\tchar").is_err(), "text tab");
    assert!(make_text("k", "crlf\r\n").is_err(), "text crlf");
    assert!(make_text("k", "nbsp\u{a0}").is_err(), "text nbsp");
    assert!(
        make_ztxt("k", "tab\tchar", DEFAULT_LEVEL).is_err(),
        "ztxt tab"
    );
    let bad_lang = Text {
        keyword: "k".to_string(),
        language: "e\0n".to_string(),
        text: "v".to_string(),
        keyword_localized: String::new(),
    };
    assert!(
        make_itxt(bad_lang, false, DEFAULT_LEVEL).is_err(),
        "itxt lang nul"
    );
    assert!(make_hist(&[]).is_err(), "hist empty");
    assert!(
        make_splt(sPLT {
            name: "p".to_string(),
            depth: 8,
            entries: sPLT_Entries::default(),
            used: 0
        })
        .is_err(),
        "splt empty"
    );
    let sp = sPLT {
        name: "p".to_string(),
        depth: 16,
        entries: sPLT_Entries::list_8(vec![sPLT_Entry_8 {
            color: [1, 2, 3, 4],
            frequency: 1,
        }]),
        used: 0,
    };
    assert!(make_splt(sp).is_err(), "splt depth mismatch");
    return;
}

#[test]
fn png_save_chunk_builders_and_ordering() {
    let entries = [
        PLTE_Entry::from([10, 20, 30]),
        [40, 50, 60],
        [200, 150, 100],
        [255, 255, 255],
    ];
    let alphas = [0u8, 128, 255];
    let mut img = Image::default();
    img.width = 6;
    img.height = 5;
    img.channels = 1;
    img.depth = 8;
    img.pixels = vec![0u8; 30];
    let mut i = 0usize;
    while i < 30 {
        img.pixels[i] = (i % entries.len()) as u8;
        i += 1;
    }
    let c_plte = make_plte(&entries).expect("plte");
    let c_trns = make_trns_palette(&alphas).expect("trns");
    let c_bkgd = make_bkgd_palette(2).expect("bkgd");
    let c_hist = make_hist(&[100, 200, 300, 400]).expect("hist");
    let c_sbit = make_sbit(&[8, 8, 8]).expect("sbit");
    let c_gama = make_gamma(0.45455).expect("gama");
    let mut chrm_value = cHRM::default();
    chrm_value.w = CIE_1931 {
        x: 0.3127,
        y: 0.3290,
    };
    chrm_value.r = CIE_1931 {
        x: 0.6400,
        y: 0.3300,
    };
    chrm_value.g = CIE_1931 {
        x: 0.3000,
        y: 0.6000,
    };
    chrm_value.b = CIE_1931 {
        x: 0.1500,
        y: 0.0600,
    };
    let c_chrm = make_chrm(chrm_value).expect("chrm");
    let iccp_payload: &[u8] = &[
        0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, b'm', b'n', b't', b'r', b'R', b'G', b'B', b' ', b'X',
        b'Y', b'Z', b' ',
    ];
    let c_iccp = make_iccp("Test Profile", iccp_payload, DEFAULT_LEVEL).expect("iccp");
    let c_cicp = make_cicp(cICP {
        color_primaries: 1,
        transfer_characteristics: 13,
        matrix_coefficients: 0,
        video_full_range_flag: 1,
    })
    .expect("cicp");
    let mdcv_val = mDCV {
        r: CIE_1931 {
            x: 0.6800,
            y: 0.3200,
        },
        g: CIE_1931 {
            x: 0.2650,
            y: 0.6900,
        },
        b: CIE_1931 {
            x: 0.1500,
            y: 0.0600,
        },
        w: CIE_1931 {
            x: 0.3127,
            y: 0.3290,
        },
        max_luminance: 1000.0,
        min_luminance: 0.0050,
    };
    let c_mdcv = make_mdcv(mdcv_val).expect("mdcv");
    let c_clli = make_clli(cLLI {
        max_content_light_level: 1000.0,
        max_frame_average_light_level: 400.0,
    })
    .expect("clli");
    let mut phys_val = pHYs::default();
    phys_val.ppu_x = 2835;
    phys_val.ppu_y = 2835;
    phys_val.unit = pHYs_Unit::Meter;
    let c_phys = make_phys(phys_val).expect("phys");
    let t_val = match datetime_to_time(2026, 12, 16, 10, 30, 45) {
        Some(v) => v,
        None => panic!("time conversion"),
    };
    let c_time = make_time_core(t_val).expect("time");
    let exif_be: &[u8] = &[b'M', b'M', 0, 42, 0, 0, 0, 8];
    let c_exif = make_exif(exif_be).expect("exif");
    let c_text = make_text("Author", "\x4fdin Test").expect("text");
    let c_ztxt = make_ztxt(
        "Comment",
        "Compressed comment payload repeated repeated repeated",
        DEFAULT_LEVEL,
    )
    .expect("ztxt");
    let txt1 = Text {
        keyword: "Description".to_string(),
        language: "en-US".to_string(),
        keyword_localized: "Description".to_string(),
        text: "Hello UTF-8 é".to_string(),
    };
    let c_itxt1 = make_itxt(txt1, false, DEFAULT_LEVEL).expect("itxt1");
    let txt2 = Text {
        keyword: "Title".to_string(),
        language: "ja".to_string(),
        keyword_localized: "タイトル".to_string(),
        text: "Compressed UTF-8 日本語".to_string(),
    };
    let c_itxt2 = make_itxt(txt2, true, DEFAULT_LEVEL).expect("itxt2");
    let splt8_entries = [
        sPLT_Entry_8 {
            color: [4, 5, 6, 128],
            frequency: 20,
        },
        sPLT_Entry_8 {
            color: [1, 2, 3, 255],
            frequency: 10,
        },
    ];
    let splt16_entries = [sPLT_Entry_16 {
        color: [1000, 2000, 3000, 65535],
        frequency: 5,
    }];
    let c_splt1 = make_splt(sPLT {
        name: "pal8".to_string(),
        depth: 8,
        entries: sPLT_Entries::list_8(splt8_entries.to_vec()),
        used: 0,
    })
    .expect("splt1");
    let c_splt2 = make_splt(sPLT {
        name: "pal16".to_string(),
        depth: 16,
        entries: sPLT_Entries::list_16(splt16_entries.to_vec()),
        used: 0,
    })
    .expect("splt2");
    let custom_type = PNG_Chunk_Type::from_bytes([b't', b'E', b'S', b't']);
    let c_cust = make_chunk(custom_type, &[1, 2, 3, 4]).expect("cust");
    let scrambled = [
        c_cust.clone(),
        c_itxt2.clone(),
        c_itxt1.clone(),
        c_ztxt.clone(),
        c_text.clone(),
        c_exif.clone(),
        c_time.clone(),
        c_splt2.clone(),
        c_splt1.clone(),
        c_phys.clone(),
        c_trns.clone(),
        c_hist.clone(),
        c_bkgd.clone(),
        c_plte.clone(),
        c_sbit.clone(),
        c_clli.clone(),
        c_mdcv.clone(),
        c_cicp.clone(),
        c_iccp.clone(),
        c_chrm.clone(),
        c_gama.clone(),
    ];
    let mut opts = Save_Options::default();
    opts.bit_depth = 2;
    opts.chunks = &scrambled;
    let mut encoded = Vec::new();
    match save_to_buffer(
        &mut encoded,
        Some(&img),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Ok(()) => {}
        Err(err) => panic!("chunk save failed: {:?}", err),
    }
    let load_opts = DEFAULT
        .with(Options::do_not_expand_channels)
        .with(Options::return_metadata);
    let loaded = match load_from_bytes(&encoded, load_opts) {
        Ok(v) => v,
        Err(err) => panic!("chunk load failed: {:?}", err),
    };
    assert!(loaded.pixels == img.pixels, "chunk save pixels differ");
    assert!(
        loaded.background == Some([200 * 0x0101, 150 * 0x0101, 100 * 0x0101]),
        "background differs: {:?}",
        loaded.background
    );
    let info = match &loaded.metadata {
        Some(v) => v,
        None => panic!("missing metadata"),
    };
    assert!(info.header.bit_depth == 2, "bit depth");
    assert!(info.chunks.len() == scrambled.len(), "chunk count");
    assert!(
        info.pre_idat_chunk_count == 15,
        "pre idat count {}",
        info.pre_idat_chunk_count
    );
    let ci_opt = color_info(Some(info));
    let ci = match ci_opt {
        Some(v) => v,
        None => panic!("color_info failed"),
    };
    match &ci.space {
        Some(Color_Space::CICP(v)) => assert!(v.color_primaries == 1, "cicp"),
        _ => panic!("expected CICP color space"),
    }
    assert!(ci.mdcv.is_some() && ci.clli.is_some(), "mdcv/clli");
    let mut text_count = 0usize;
    let mut splt_count = 0usize;
    let mut ci_idx = 0usize;
    while ci_idx < info.chunks.len() {
        let c = &info.chunks[ci_idx];
        let t = c.header.r#type;
        if t == PNG_Chunk_Type::PLTE {
            let p = match plte(c) {
                Some(v) => v,
                None => panic!("plte decode"),
            };
            assert!(p.used == 4 && p.entries[2] == entries[2], "plte content");
        } else if t == PNG_Chunk_Type::hIST {
            let h = match hist(c) {
                Some(v) => v,
                None => panic!("hist decode"),
            };
            assert!(h.used == 4 && h.entries[3] == 400, "hist content");
        } else if t == PNG_Chunk_Type::sBIT {
            let sb = match sbit(c) {
                Some(v) => v,
                None => panic!("sbit decode"),
            };
            assert!(sb == [8, 8, 8, 0], "sbit content");
        } else if t == PNG_Chunk_Type::gAMA {
            let g = match gamma(c) {
                Some(v) => v,
                None => panic!("gamma decode"),
            };
            assert!((g - 0.45455).abs() < 1e-5, "gamma content");
        } else if t == PNG_Chunk_Type::cHRM {
            let ch = match chrm(c) {
                Some(v) => v,
                None => panic!("chrm decode"),
            };
            assert!(
                (ch.w.x - 0.3127).abs() < 1e-5 && (ch.b.y - 0.0600).abs() < 1e-5,
                "chrm content"
            );
        } else if t == PNG_Chunk_Type::iCCP {
            let ic = match iccp(c) {
                Some(v) => v,
                None => panic!("iccp decode"),
            };
            assert!(
                ic.name == "Test Profile" && ic.profile == iccp_payload,
                "iccp content"
            );
        } else if t == PNG_Chunk_Type::cICP {
            let cp = match cicp(c) {
                Some(v) => v,
                None => panic!("cicp decode"),
            };
            assert!(
                cp.color_primaries == 1 && cp.transfer_characteristics == 13,
                "cicp content"
            );
        } else if t == PNG_Chunk_Type::mDCV {
            let md = match mdcv(c) {
                Some(v) => v,
                None => panic!("mdcv decode"),
            };
            assert!(
                (md.max_luminance - 1000.0).abs() < 1e-4
                    && (md.min_luminance - 0.0050).abs() < 1e-4,
                "mdcv content"
            );
        } else if t == PNG_Chunk_Type::cLLI {
            let cl = match clli(c) {
                Some(v) => v,
                None => panic!("clli decode"),
            };
            assert!(
                (cl.max_content_light_level - 1000.0).abs() < 1e-4
                    && (cl.max_frame_average_light_level - 400.0).abs() < 1e-4,
                "clli content"
            );
        } else if t == PNG_Chunk_Type::pHYs {
            let ph = match phys(c) {
                Some(v) => v,
                None => panic!("phys decode"),
            };
            assert!(
                ph.ppu_x == 2835 && ph.unit == pHYs_Unit::Meter,
                "phys content"
            );
        } else if t == PNG_Chunk_Type::tIME {
            let tm = match core_time(c) {
                Some(v) => v,
                None => panic!("time decode"),
            };
            assert!(tm == t_val, "time content");
        } else if t == PNG_Chunk_Type::eXIf {
            let ex = match exif(c) {
                Some(v) => v,
                None => panic!("exif decode"),
            };
            assert!(
                ex.byte_order == Exif_Byte_Order::big_endian && ex.data == exif_be,
                "exif content"
            );
        } else if t == PNG_Chunk_Type::tEXt
            || t == PNG_Chunk_Type::zTXt
            || t == PNG_Chunk_Type::iTXt
        {
            assert!(text(c).is_some(), "text decode");
            text_count += 1;
        } else if t == PNG_Chunk_Type::sPLT {
            assert!(splt(c).is_some(), "splt decode");
            splt_count += 1;
        }
        ci_idx += 1;
    }
    assert!(text_count == 4, "text count {}", text_count);
    assert!(splt_count == 2, "splt count {}", splt_count);
    let mut reencoded = Vec::new();
    let mut re_opts = Save_Options::default();
    re_opts.bit_depth = info.header.bit_depth;
    re_opts.chunks = &info.chunks;
    match save_to_buffer(
        &mut reencoded,
        Some(&loaded),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        re_opts,
    ) {
        Ok(()) => {}
        Err(err) => panic!("reencode failed: {:?}", err),
    }
    match load_from_bytes(&reencoded, load_opts) {
        Ok(reloaded) => {
            assert!(reloaded.pixels == img.pixels, "reloaded pixels");
            let reinfo = match &reloaded.metadata {
                Some(v) => v,
                None => panic!("missing re metadata"),
            };
            assert!(reinfo.chunks.len() == info.chunks.len(), "re chunk count");
        }
        Err(err) => panic!("reload failed: {:?}", err),
    }
    let rgb = png_save_test_image(4, 4, 3, 8);
    let c_srgb = make_srgb(sRGB_Rendering_Intent::Relative_colorimetric).expect("srgb");
    let c_exif_le = make_exif(&[b'I', b'I', 42, 0, 8, 0, 0, 0]).expect("exif le");
    let c_bkgd_rgb = make_bkgd_rgb([10, 20, 30]).expect("bkgd rgb");
    let rgb_chunks = [c_exif_le, c_bkgd_rgb, c_srgb];
    let mut rgb_opts = Save_Options::default();
    rgb_opts.chunks = &rgb_chunks;
    let mut rgb_buf = Vec::new();
    match save_to_buffer(
        &mut rgb_buf,
        Some(&rgb),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        rgb_opts,
    ) {
        Ok(()) => {}
        Err(err) => panic!("rgb chunks save failed: {:?}", err),
    }
    match load_from_bytes(&rgb_buf, RETURN_METADATA) {
        Ok(rgb_out) => {
            let rinfo = match &rgb_out.metadata {
                Some(v) => v,
                None => panic!("rgb meta"),
            };
            let rci = match color_info(Some(rinfo)) {
                Some(v) => v,
                None => panic!("rci failed"),
            };
            match &rci.space {
                Some(Color_Space::SRGB(v)) => assert!(
                    v.intent == sRGB_Rendering_Intent::Relative_colorimetric,
                    "srgb intent"
                ),
                _ => panic!("expected sRGB"),
            }
            assert!(
                rgb_out.background == Some([10 * 0x0101, 20 * 0x0101, 30 * 0x0101]),
                "rgb bkgd"
            );
        }
        Err(err) => panic!("rgb load failed: {:?}", err),
    }
    return;
}

#[test]
fn png_save_rejects_conflicting_chunks() {
    let mut img = Image::default();
    img.width = 2;
    img.height = 1;
    img.channels = 1;
    img.depth = 8;
    img.pixels = vec![0, 1];
    let plte = match make_plte(&[[1, 2, 3], [4, 5, 6]]) {
        Ok(v) => v,
        Err(_) => panic!("plte"),
    };
    let hist = match make_hist(&[0, 3]) {
        Ok(v) => v,
        Err(_) => panic!("hist"),
    };
    let mdcv_c = match make_mdcv(mDCV {
        max_luminance: 1000.0,
        ..mDCV::default()
    }) {
        Ok(v) => v,
        Err(_) => panic!("mdcv"),
    };
    let cicp_c = match make_cicp(cICP {
        color_primaries: 1,
        transfer_characteristics: 13,
        matrix_coefficients: 0,
        video_full_range_flag: 1,
    }) {
        Ok(v) => v,
        Err(_) => panic!("cicp"),
    };
    let srgb_c = match make_srgb(sRGB_Rendering_Intent::Perceptual) {
        Ok(v) => v,
        Err(_) => panic!("srgb"),
    };
    let iccp_c = match make_iccp(
        "p",
        &[
            0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, b'm', b'n', b't', b'r', b'R', b'G', b'B', b' ',
            b'X', b'Y', b'Z', b' ',
        ],
        DEFAULT_LEVEL,
    ) {
        Ok(v) => v,
        Err(_) => panic!("iccp"),
    };
    let mut rgb = Image::default();
    rgb.width = 1;
    rgb.height = 1;
    rgb.channels = 3;
    rgb.depth = 8;
    rgb.pixels = vec![1, 2, 3];
    let mut buf = Vec::new();
    let a = [plte.clone(), hist.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &a;
    match save_to_buffer(
        &mut buf,
        Some(&img),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(
            err == Error::Incompatible_Options,
            "plte/hist on gray {:?}",
            err
        ),
        Ok(()) => panic!("plte/hist on gray accepted"),
    }
    let b = [mdcv_c.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &b;
    match save_to_buffer(
        &mut buf,
        Some(&rgb),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == Error::Incompatible_Options, "mdcv alone {:?}", err),
        Ok(()) => panic!("mdcv alone accepted"),
    }
    let c = [mdcv_c.clone(), cicp_c.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &c;
    match save_to_buffer(
        &mut buf,
        Some(&rgb),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Ok(()) => {}
        Err(err) => panic!("mdcv+cicp failed: {:?}", err),
    }
    let d = [srgb_c.clone(), iccp_c.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &d;
    match save_to_buffer(
        &mut buf,
        Some(&rgb),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == Error::Incompatible_Options, "srgb+iccp {:?}", err),
        Ok(()) => panic!("srgb+iccp accepted"),
    }
    let e = [iccp_c.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &e;
    match save_to_buffer(
        &mut buf,
        Some(&rgb),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Ok(()) => {}
        Err(err) => panic!("iccp failed: {:?}", err),
    }
    let _ = (mdcv_c, cicp_c, srgb_c, iccp_c);
    return;
}

#[test]
fn png_animation_chunks_are_validated() {
    fn actl(frames: u8) -> Vec<u8> {
        return vec![0, 0, 0, frames, 0, 0, 0, 0];
    }
    fn fctl(seq: u8, width: u8, height: u8, x: u8, dispose: u8, blend: u8) -> Vec<u8> {
        return vec![
            0, 0, 0, seq, 0, 0, 0, width, 0, 0, 0, height, 0, 0, 0, x, 0, 0, 0, 0, 0, 1, 0, 10,
            dispose, blend,
        ];
    }
    fn fdat(seq: u8) -> Vec<u8> {
        return vec![0, 0, 0, seq, 0x78, 0x9C];
    }
    struct Case {
        pre: Vec<(&'static str, Vec<u8>)>,
        post: Vec<(&'static str, Vec<u8>)>,
        expected: Error,
    }
    let cases = vec![
        Case {
            pre: vec![("acTL", actl(2)), ("fcTL", fctl(0, 2, 1, 0, 0, 0))],
            post: vec![
                ("fcTL", fctl(1, 1, 1, 1, 0, 0)),
                ("fdAT", fdat(2)),
                ("fdAT", fdat(3)),
            ],
            expected: Error::None,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", fctl(0, 2, 1, 0, 0, 0)), ("fdAT", fdat(1))],
            expected: Error::None,
        },
        Case {
            pre: vec![("acTL", actl(0))],
            post: vec![("fcTL", fctl(0, 2, 1, 0, 0, 0)), ("fdAT", fdat(1))],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(2))],
            post: vec![("fcTL", fctl(0, 2, 1, 0, 0, 0)), ("fdAT", fdat(1))],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(1)), ("fcTL", fctl(0, 2, 1, 0, 0, 0))],
            post: vec![("fcTL", fctl(1, 1, 1, 1, 0, 0)), ("fdAT", fdat(2))],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", fctl(0, 2, 1, 0, 0, 0)), ("fdAT", fdat(2))],
            expected: Error::Chunk_Out_Of_Order,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", fctl(1, 2, 1, 0, 0, 0)), ("fdAT", fdat(2))],
            expected: Error::Chunk_Out_Of_Order,
        },
        Case {
            pre: vec![],
            post: vec![("fcTL", fctl(0, 2, 1, 0, 0, 0)), ("fdAT", fdat(1))],
            expected: Error::Chunk_Out_Of_Order,
        },
        Case {
            pre: vec![
                ("acTL", actl(1)),
                ("fcTL", fctl(0, 2, 1, 0, 0, 0)),
                ("fdAT", fdat(1)),
            ],
            post: vec![],
            expected: Error::Chunk_Out_Of_Order,
        },
        Case {
            pre: vec![("acTL", actl(1)), ("fcTL", fctl(0, 2, 1, 0, 0, 0))],
            post: vec![("fdAT", fdat(1))],
            expected: Error::Chunk_Out_Of_Order,
        },
        Case {
            pre: vec![
                ("acTL", actl(2)),
                ("fcTL", fctl(0, 2, 1, 0, 0, 0)),
                ("fcTL", fctl(1, 2, 1, 0, 0, 0)),
            ],
            post: vec![],
            expected: Error::Duplicate_Chunk,
        },
        Case {
            pre: vec![("acTL", actl(1)), ("fcTL", fctl(0, 1, 1, 0, 0, 0))],
            post: vec![],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", fctl(0, 2, 1, 1, 0, 0)), ("fdAT", fdat(1))],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(2))],
            post: vec![
                ("fcTL", fctl(0, 1, 1, 0, 0, 0)),
                ("fcTL", fctl(1, 1, 1, 0, 0, 0)),
                ("fdAT", fdat(2)),
            ],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", fctl(0, 2, 1, 0, 0, 0))],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", fctl(0, 0, 1, 0, 0, 0)), ("fdAT", fdat(1))],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", fctl(0, 2, 1, 0, 3, 0)), ("fdAT", fdat(1))],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", fctl(0, 2, 1, 0, 0, 2)), ("fdAT", fdat(1))],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", fctl(0, 2, 1, 0, 0, 0)), ("fdAT", vec![0, 0])],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![("acTL", actl(1))],
            post: vec![("fcTL", vec![0, 0, 0, 0]), ("fdAT", fdat(1))],
            expected: Error::Invalid_Chunk_Data,
        },
        Case {
            pre: vec![],
            post: vec![
                ("acTL", actl(1)),
                ("fcTL", fctl(0, 2, 1, 0, 0, 0)),
                ("fdAT", fdat(1)),
            ],
            expected: Error::Chunk_Out_Of_Order,
        },
    ];
    let filtered: &[u8] = &[0, 1, 2, 3, 4, 5, 6];
    let mut ci = 0usize;
    while ci < cases.len() {
        let data =
            png_test_build_fixture_owned(2, 1, 8, 2, 0, filtered, &cases[ci].pre, &cases[ci].post);
        let opts_list = [DEFAULT, RETURN_METADATA];
        let mut oi = 0usize;
        while oi < opts_list.len() {
            let result = load_from_bytes(&data, opts_list[oi]);
            if cases[ci].expected == Error::None {
                match result {
                    Ok(_) => {}
                    Err(err) => panic!("case {} opts {}: unexpected {:?}", ci, oi, err),
                }
            } else {
                match result {
                    Ok(_) => panic!(
                        "case {} opts {}: expected {:?} but succeeded",
                        ci, oi, cases[ci].expected
                    ),
                    Err(err) => assert!(
                        err == cases[ci].expected,
                        "case {} opts {}: got {:?}, expected {:?}",
                        ci,
                        oi,
                        err,
                        cases[ci].expected
                    ),
                }
            }
            oi += 1;
        }
        let mut pre: Vec<Chunk> = Vec::new();
        let mut post: Vec<Chunk> = Vec::new();
        let mut i = 0usize;
        while i < cases[ci].pre.len() {
            pre.push(raw_chunk(
                parse_type(cases[ci].pre[i].0),
                &cases[ci].pre[i].1,
            ));
            i += 1;
        }
        i = 0;
        while i < cases[ci].post.len() {
            post.push(raw_chunk(
                parse_type(cases[ci].post[i].0),
                &cases[ci].post[i].1,
            ));
            i += 1;
        }
        let idat = compress_zlib_for_test(filtered);
        let header = make_ihdr(2, 1, 3, 8, false, PNG_Interlace_Method::None);
        let mut assembled = Vec::new();
        let assemble_result = assemble(&mut assembled, header, &idat, &pre, &post);
        if cases[ci].expected == Error::None {
            assert!(
                assemble_result.is_ok(),
                "case {} assemble failed: {:?}",
                ci,
                assemble_result
            );
        } else {
            assert!(
                assemble_result.is_err(),
                "case {} assemble unexpectedly succeeded",
                ci
            );
        }
        if cases[ci].pre.len() == 1 {
            let mut save_post: Vec<Chunk> = Vec::new();
            i = 0;
            while i < post.len() {
                save_post.push(post[i].clone());
                i += 1;
            }
            save_post.push(pre[0].clone());
            let mut src = Image::default();
            src.width = 2;
            src.height = 1;
            src.channels = 3;
            src.depth = 8;
            src.pixels = filtered[1..].to_vec();
            let mut saved = Vec::new();
            let mut opts = Save_Options::default();
            opts.chunks = &save_post;
            let save_result = save_to_buffer(
                &mut saved,
                Some(&src),
                DEFAULT,
                Deflate_Level::Default,
                Filter_Strategy::Adaptive,
                opts,
            );
            if cases[ci].expected == Error::None {
                assert!(
                    save_result.is_ok(),
                    "case {} save failed: {:?}",
                    ci,
                    save_result
                );
            } else {
                assert!(
                    save_result.is_err(),
                    "case {} save unexpectedly succeeded",
                    ci
                );
            }
        }
        ci += 1;
    }
    return;
}

#[test]
fn png_color_info_precedence() {
    assert!(color_info(None).is_none(), "nil info accepted");
    let profile_bytes: &[u8] = &[
        0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, b'm', b'n', b't', b'r', b'R', b'G', b'B', b' ', b'X',
        b'Y', b'Z', b' ',
    ];
    let zprofile = compress_zlib_for_test(profile_bytes);
    let mut iccp_data = b"DisplayP3".to_vec();
    iccp_data.push(0);
    iccp_data.push(0);
    iccp_data.extend_from_slice(&zprofile);
    let cicp_ok: &[u8] = &[9, 16, 0, 1];
    let cicp_bad: &[u8] = &[9, 16, 1, 1];
    let srgb: &[u8] = &[0];
    let gama: &[u8] = &[0, 0, 0xB1, 0x8F];
    let chrm_val = cHRM {
        w: CIE_1931 {
            x: 0.3127,
            y: 0.3290,
        },
        r: CIE_1931 {
            x: 0.6400,
            y: 0.3300,
        },
        g: CIE_1931 {
            x: 0.3000,
            y: 0.6000,
        },
        b: CIE_1931 {
            x: 0.1500,
            y: 0.0600,
        },
    };
    let chrm_raw = crate::png_common::chrm_raw_to_bytes(cHRM_Raw {
        w: CIE_1931_Raw { x: 31270, y: 32900 },
        r: CIE_1931_Raw { x: 64000, y: 33000 },
        g: CIE_1931_Raw { x: 30000, y: 60000 },
        b: CIE_1931_Raw { x: 15000, y: 6000 },
    });
    let _ = chrm_val;
    let mdcv_bytes = crate::png_common::mdcv_raw_to_bytes(mDCV_Raw {
        r: CIE_1931_16_Raw { x: 34000, y: 16000 },
        g: CIE_1931_16_Raw { x: 13250, y: 34500 },
        b: CIE_1931_16_Raw { x: 7500, y: 3000 },
        w: CIE_1931_16_Raw { x: 15635, y: 16450 },
        max_luminance: 10_000_000,
        min_luminance: 50,
    });
    let clli_bytes = crate::png_common::clli_raw_to_bytes(cLLI_Raw {
        max_content_light_level: 5_000_000,
        max_frame_average_light_level: 2_000_000,
    });

    let data = png_build_1x1(
        2,
        &[
            Test_Chunk {
                kind: "cICP",
                data: cicp_ok,
            },
            Test_Chunk {
                kind: "iCCP",
                data: &iccp_data,
            },
            Test_Chunk {
                kind: "cHRM",
                data: &chrm_raw,
            },
            Test_Chunk {
                kind: "gAMA",
                data: gama,
            },
            Test_Chunk {
                kind: "mDCV",
                data: &mdcv_bytes,
            },
            Test_Chunk {
                kind: "cLLI",
                data: &clli_bytes,
            },
            Test_Chunk {
                kind: "IDAT",
                data: &[],
            },
            Test_Chunk {
                kind: "IEND",
                data: &[],
            },
        ],
    );
    match load_from_bytes(&data, RETURN_METADATA) {
        Ok(img) => {
            let info = match &img.metadata {
                Some(v) => v,
                None => panic!("missing metadata"),
            };
            let ci = match color_info(Some(info)) {
                Some(v) => v,
                None => panic!("color_info failed"),
            };
            match &ci.space {
                Some(Color_Space::CICP(v)) => {
                    assert!(
                        v.color_primaries == 9
                            && v.transfer_characteristics == 16
                            && v.matrix_coefficients == 0
                            && v.video_full_range_flag == 1,
                        "cicp values"
                    );
                }
                _ => panic!("expected CICP"),
            }
            assert!(
                ci.mdcv.is_some() && ci.clli.is_some(),
                "hdr metadata missing"
            );
        }
        Err(err) => panic!("precedence load failed: {:?}", err),
    }

    let bad_data = png_build_1x1(
        2,
        &[
            Test_Chunk {
                kind: "cICP",
                data: cicp_bad,
            },
            Test_Chunk {
                kind: "iCCP",
                data: &iccp_data,
            },
            Test_Chunk {
                kind: "IDAT",
                data: &[],
            },
            Test_Chunk {
                kind: "IEND",
                data: &[],
            },
        ],
    );
    match load_from_bytes(&bad_data, RETURN_METADATA) {
        Err(err) => assert!(err == Error::Invalid_Chunk_Data, "bad cICP load {:?}", err),
        Ok(_) => panic!("bad cICP load accepted"),
    }
    let chunks_manual = vec![
        raw_chunk(PNG_Chunk_Type::cICP, cicp_bad),
        raw_chunk(PNG_Chunk_Type::iCCP, &iccp_data),
        raw_chunk(PNG_Chunk_Type::sRGB, srgb),
    ];
    let manual_info = PNG_Info {
        header: PNG_IHDR::default(),
        chunks: chunks_manual,
        pre_idat_chunk_count: 0,
        idat_size: 0,
        idat_chunk_count: 0,
    };
    match color_info(Some(&manual_info)) {
        Some(ci) => match &ci.space {
            Some(Color_Space::ICCP(v)) => {
                assert!(
                    v.name == "DisplayP3" && v.profile == profile_bytes,
                    "iccp fallback"
                );
            }
            _ => panic!("expected ICCP fallback"),
        },
        None => panic!("manual color_info failed"),
    }

    let srgb_data = png_build_1x1(
        2,
        &[
            Test_Chunk {
                kind: "sRGB",
                data: srgb,
            },
            Test_Chunk {
                kind: "cHRM",
                data: &chrm_raw,
            },
            Test_Chunk {
                kind: "gAMA",
                data: gama,
            },
            Test_Chunk {
                kind: "IDAT",
                data: &[],
            },
            Test_Chunk {
                kind: "IEND",
                data: &[],
            },
        ],
    );
    match load_from_bytes(&srgb_data, RETURN_METADATA) {
        Ok(img) => {
            let info = match &img.metadata {
                Some(v) => v,
                None => panic!("meta"),
            };
            let ci = match color_info(Some(info)) {
                Some(v) => v,
                None => panic!("ci"),
            };
            match &ci.space {
                Some(Color_Space::SRGB(v)) => {
                    assert!(v.intent == sRGB_Rendering_Intent::Perceptual, "srgb intent")
                }
                _ => panic!("expected sRGB"),
            }
        }
        Err(err) => panic!("srgb load failed: {:?}", err),
    }
    let both_data = png_build_1x1(
        2,
        &[
            Test_Chunk {
                kind: "cHRM",
                data: &chrm_raw,
            },
            Test_Chunk {
                kind: "gAMA",
                data: gama,
            },
            Test_Chunk {
                kind: "IDAT",
                data: &[],
            },
            Test_Chunk {
                kind: "IEND",
                data: &[],
            },
        ],
    );
    match load_from_bytes(&both_data, RETURN_METADATA) {
        Ok(img) => {
            let info = match &img.metadata {
                Some(v) => v,
                None => panic!("meta"),
            };
            let ci = match color_info(Some(info)) {
                Some(v) => v,
                None => panic!("ci"),
            };
            match &ci.space {
                Some(Color_Space::Color_Chromaticity_Gamma(v)) => {
                    assert!(v.chrm.is_some() && v.gamma.is_some(), "chrm+gamma");
                }
                _ => panic!("expected chrm+gamma"),
            }
        }
        Err(err) => panic!("chrm+gamma load failed: {:?}", err),
    }
    let gama_only_data = png_build_1x1(
        2,
        &[
            Test_Chunk {
                kind: "gAMA",
                data: gama,
            },
            Test_Chunk {
                kind: "IDAT",
                data: &[],
            },
            Test_Chunk {
                kind: "IEND",
                data: &[],
            },
        ],
    );
    match load_from_bytes(&gama_only_data, RETURN_METADATA) {
        Ok(img) => {
            let info = match &img.metadata {
                Some(v) => v,
                None => panic!("meta"),
            };
            let ci = match color_info(Some(info)) {
                Some(v) => v,
                None => panic!("ci"),
            };
            match &ci.space {
                Some(Color_Space::Color_Chromaticity_Gamma(v)) => {
                    assert!(v.chrm.is_none() && v.gamma.is_some(), "gamma only");
                }
                _ => panic!("expected gamma only"),
            }
        }
        Err(err) => panic!("gamma only load failed: {:?}", err),
    }
    let mdcv_only_data = png_build_1x1(
        2,
        &[
            Test_Chunk {
                kind: "mDCV",
                data: &mdcv_bytes,
            },
            Test_Chunk {
                kind: "IDAT",
                data: &[],
            },
            Test_Chunk {
                kind: "IEND",
                data: &[],
            },
        ],
    );
    match load_from_bytes(&mdcv_only_data, RETURN_METADATA) {
        Err(err) => assert!(
            err == Error::Invalid_Chunk_Data,
            "mdcv alone load {:?}",
            err
        ),
        Ok(_) => panic!("mdcv alone load accepted"),
    }
    let mdcv_only_info = PNG_Info {
        header: PNG_IHDR::default(),
        chunks: vec![raw_chunk(PNG_Chunk_Type::mDCV, &mdcv_bytes)],
        pre_idat_chunk_count: 0,
        idat_size: 0,
        idat_chunk_count: 0,
    };
    match color_info(Some(&mdcv_only_info)) {
        Some(ci) => assert!(
            ci.space.is_none() && ci.mdcv.is_some(),
            "mdcv only color_info"
        ),
        None => panic!("mdcv only color_info returned none"),
    }
    let no_color_data = png_build_1x1(
        2,
        &[
            Test_Chunk {
                kind: "IDAT",
                data: &[],
            },
            Test_Chunk {
                kind: "IEND",
                data: &[],
            },
        ],
    );
    match load_from_bytes(&no_color_data, RETURN_METADATA) {
        Ok(img) => {
            let info = match &img.metadata {
                Some(v) => v,
                None => panic!("meta"),
            };
            assert!(
                color_info(Some(info)).is_none(),
                "color_info should be none"
            );
        }
        Err(err) => panic!("no color load failed: {:?}", err),
    }
    return;
}

#[test]
fn png_info_stream_stats() {
    let raw: &[u8] = &[0, 10, 20, 30, 40, 50, 60];
    let zbuf = compress_zlib_for_test(raw);
    let split = zbuf.len() / 2;
    let mut buf = Vec::new();
    buf.extend_from_slice(&PNG_SIGNATURE_BYTES);
    png_chunk_bytes(
        &mut buf,
        "IHDR",
        &[0, 0, 0, 2, 0, 0, 0, 1, 8, 2, 0, 0, 0],
        false,
    );
    png_chunk_bytes(&mut buf, "gAMA", &[0, 0, 0xB1, 0x8F], false);
    png_chunk_bytes(&mut buf, "cICP", &[1, 13, 0, 1], false);
    png_chunk_bytes(&mut buf, "IDAT", &zbuf[..split], false);
    png_chunk_bytes(&mut buf, "IDAT", &zbuf[split..], false);
    png_chunk_bytes(&mut buf, "tEXt", &[b'k', 0, b'v'], false);
    png_chunk_bytes(&mut buf, "tIME", &[0x07, 0xEA, 12, 19, 10, 0, 0], false);
    png_chunk_bytes(&mut buf, "IEND", &[], false);
    let opts_list = [
        Options::NONE.with(Options::return_metadata),
        Options::NONE.with(Options::info),
    ];
    let kinds = [0u8, 2];
    let mut oi = 0usize;
    while oi < opts_list.len() {
        let mut ki = 0usize;
        while ki < kinds.len() {
            let mut ctx = stream_test_context(kinds[ki], &buf);
            let result = load_from_context(&mut ctx, opts_list[oi]);
            destroy_context(&mut ctx);
            match result {
                Ok(img) => {
                    let info = match &img.metadata {
                        Some(v) => v,
                        None => panic!("missing metadata"),
                    };
                    assert!(
                        info.pre_idat_chunk_count == 2,
                        "pre idat count {}",
                        info.pre_idat_chunk_count
                    );
                    assert!(
                        info.idat_chunk_count == 2,
                        "idat chunk count {}",
                        info.idat_chunk_count
                    );
                    assert!(info.idat_size == zbuf.len() as u64, "idat size");
                    assert!(info.chunks.len() == 4, "chunks len {}", info.chunks.len());
                }
                Err(err) => panic!("stream stats opts {} kind {}: {:?}", oi, kinds[ki], err),
            }
            ki += 1;
        }
        oi += 1;
    }
    return;
}

#[test]
fn png_decomposed_save_pipeline() {
    let depths = [8i32, 16];
    let mut di = 0usize;
    while di < depths.len() {
        let src = png_save_test_image(7, 5, 4, depths[di]);
        let flen = match filtered_size(7, 5, 4, depths[di], PNG_Interlace_Method::None) {
            Some(v) => v,
            None => panic!("filtered_size failed"),
        };
        let mut filtered = vec![0u8; flen];
        match filter_image(
            &mut filtered,
            &src,
            Filter_Strategy::Adaptive,
            0,
            false,
            PNG_Interlace_Method::None,
        ) {
            Ok(()) => {}
            Err(err) => panic!("filter_image failed: {:?}", err),
        }
        let bound = crate::deflate::compress_zlib_bound(flen as isize);
        let mut idat = vec![0u8; bound as usize];
        let mut state = Deflate::default();
        let written = match crate::deflate::compress_zlib_to_slice(
            &mut state,
            &mut idat,
            &filtered,
            Deflate_Level::Default,
            crate::compress::Options::default(),
            Strategy::Default,
        ) {
            Ok(v) => v,
            Err(err) => panic!("compress failed: {:?}", err),
        };
        let cicp_data: &[u8] = &[1, 13, 0, 1];
        let text_data: &[u8] = &[b'a', 0, b'b'];
        let plte_data: &[u8] = &[1, 2, 3];
        let pre = [
            raw_chunk(PNG_Chunk_Type::tEXt, text_data),
            raw_chunk(PNG_Chunk_Type::PLTE, plte_data),
            raw_chunk(PNG_Chunk_Type::cICP, cicp_data),
        ];
        let post = [raw_chunk(PNG_Chunk_Type::tEXt, text_data)];
        let header = make_ihdr(7, 5, 4, depths[di], false, PNG_Interlace_Method::None);
        let mut assembled = Vec::new();
        match assemble(&mut assembled, header, &idat[..written], &pre, &post) {
            Ok(()) => {}
            Err(err) => panic!("assemble failed: {:?}", err),
        }
        match load_from_bytes(&assembled, RETURN_METADATA) {
            Ok(loaded) => {
                assert!(loaded.pixels == src.pixels, "pipeline pixels differ");
                let info = match &loaded.metadata {
                    Some(v) => v,
                    None => panic!("metadata missing"),
                };
                assert!(
                    info.pre_idat_chunk_count == 3,
                    "pre count {}",
                    info.pre_idat_chunk_count
                );
                assert!(info.idat_chunk_count == 1, "idat count");
                assert!(info.idat_size == written as u64, "idat size");
                assert!(info.chunks.len() == 4, "chunk count {}", info.chunks.len());
                assert!(
                    info.chunks[0].header.r#type == PNG_Chunk_Type::cICP,
                    "chunk 0"
                );
                assert!(
                    info.chunks[1].header.r#type == PNG_Chunk_Type::PLTE,
                    "chunk 1"
                );
                assert!(
                    info.chunks[2].header.r#type == PNG_Chunk_Type::tEXt,
                    "chunk 2"
                );
                assert!(
                    info.chunks[3].header.r#type == PNG_Chunk_Type::tEXt,
                    "chunk 3"
                );
            }
            Err(err) => panic!("pipeline load failed: {:?}", err),
        }
        di += 1;
    }
    let incompat = Error::Incompatible_Options;
    let gama_data: &[u8] = &[0, 0, 0xB1, 0x8F];
    let trns_data: &[u8] = &[0, 1, 0, 2, 0, 3];
    let plte_data: &[u8] = &[1, 2, 3];
    let hist_data: &[u8] = &[0, 1, 0, 2];
    let gama = raw_chunk(PNG_Chunk_Type::gAMA, gama_data);
    let trns = raw_chunk(PNG_Chunk_Type::tRNS, trns_data);
    let plte = raw_chunk(PNG_Chunk_Type::PLTE, plte_data);
    let hist = raw_chunk(PNG_Chunk_Type::hIST, hist_data);
    let idat_chunk = raw_chunk(PNG_Chunk_Type::IDAT, &[]);
    let rgb = make_ihdr(1, 1, 3, 8, false, PNG_Interlace_Method::None);
    let rgba = make_ihdr(1, 1, 4, 8, false, PNG_Interlace_Method::None);
    let gray = make_ihdr(1, 1, 1, 8, false, PNG_Interlace_Method::None);
    let palette = make_ihdr(1, 1, 1, 8, true, PNG_Interlace_Method::None);
    let mut assembled = Vec::new();
    let trns_plte = [trns.clone(), plte.clone()];
    match assemble(&mut assembled, rgb, &[], &trns_plte, &[]) {
        Ok(()) => {}
        Err(err) => panic!("assemble trns/plte failed {:?}", err),
    }
    let gama_a = [gama.clone()];
    match assemble(&mut assembled, rgb, &[], &[], &gama_a) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("gama post"),
    }
    let gama_pre = [gama.clone()];
    match assemble(&mut assembled, rgb, &[], &[], &gama_pre) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("gama post2"),
    }
    let plte_post = [plte.clone()];
    match assemble(&mut assembled, rgb, &[], &[], &plte_post) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("plte post"),
    }
    let gama2 = [gama.clone(), gama.clone()];
    match assemble(&mut assembled, rgb, &[], &gama2, &[]) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("dup gama"),
    }
    let idat_arr = [idat_chunk.clone()];
    match assemble(&mut assembled, rgb, &[], &idat_arr, &[]) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("idat pre"),
    }
    let trns_arr = [trns.clone()];
    match assemble(&mut assembled, rgba, &[], &trns_arr, &[]) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("rgba trns"),
    }
    match assemble(&mut assembled, gray, &[], &plte_post, &[]) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("gray plte"),
    }
    match assemble(&mut assembled, palette, &[], &[], &[]) {
        Err(e) => assert!(e == incompat),
        Ok(()) => panic!("palette no plte"),
    }
    let plte_hist = [plte.clone(), hist.clone()];
    match assemble(&mut assembled, palette, &[], &plte_hist, &[]) {
        Err(e) => assert!(e == incompat, "palette hist {:?}", e),
        Ok(()) => panic!("palette hist"),
    }
    let cur: &[u8] = &[10, 20, 30, 40, 50, 60];
    let prev: &[u8] = &[5, 10, 15, 20, 25, 30];
    let costs = match filter_row_costs(cur, prev, 3) {
        Some(v) => v,
        None => panic!("filter_row_costs failed"),
    };
    let chosen = filter_choose(cur, prev, 3);
    let mut f = 0usize;
    while f < 5 {
        assert!(
            costs[chosen.0 as usize] <= costs[f],
            "chosen cost not minimal"
        );
        f += 1;
    }
    let mut row_out = [0u8; 7];
    assert!(
        filter_row(&mut row_out, cur, prev, 3, chosen),
        "filter_row failed"
    );
    assert!(row_out[0] == chosen.0, "filter byte");
    assert!(
        filtered_size(0, 5, 3, 8, PNG_Interlace_Method::None).is_none(),
        "zeros"
    );
    assert!(
        filtered_size(5, 5, 3, 4, PNG_Interlace_Method::None).is_none(),
        "bad depth"
    );
    assert!(filter_row_costs(cur, &prev[..2], 3).is_none(), "bad costs");
    assert!(
        !filter_row(&mut row_out[..6], cur, prev, 3, Row_Filter::Sub),
        "short dest"
    );
    let bad_filter = Row_Filter(9);
    assert!(
        !filter_row(&mut row_out, cur, prev, 3, bad_filter),
        "bad filter"
    );
    let mut row_out7 = [0u8; 7];
    assert!(
        !finish_chunk(&mut row_out7, 0, 1, PNG_Chunk_Type::IEND),
        "finish short"
    );
    let mut row_out7b = [0u8; 7];
    assert!(
        write_chunk(&mut row_out7b, 0, PNG_Chunk_Type::IEND, &[]) == 0,
        "write short"
    );
    assert!(
        assemble(
            &mut Vec::new(),
            make_ihdr(1, 1, 3, 8, false, PNG_Interlace_Method::None),
            &[],
            &[],
            &[]
        )
        .is_ok(),
        "empty assemble"
    );
    let dummy = png_save_test_image(2, 2, 3, 8);
    let mut short_filtered = [0u8; 4];
    match filter_image(
        &mut short_filtered,
        &dummy,
        Filter_Strategy::None,
        0,
        false,
        PNG_Interlace_Method::None,
    ) {
        Err(e) => assert!(e == Error::Invalid_Output, "short filtered {:?}", e),
        Ok(()) => panic!("short filtered accepted"),
    }
    match filter_scanlines(
        &mut short_filtered,
        &dummy.pixels,
        2,
        2,
        3,
        Filter_Strategy::None,
    ) {
        Err(e) => assert!(e == Error::Invalid_Output, "short scanlines {:?}", e),
        Ok(()) => panic!("short scanlines accepted"),
    }
    match filter_scanlines(
        &mut short_filtered,
        &dummy.pixels,
        0,
        2,
        3,
        Filter_Strategy::None,
    ) {
        Err(e) => assert!(e == Error::Invalid_Input_Image, "zero width {:?}", e),
        Ok(()) => panic!("zero width accepted"),
    }
    let _ = gama_data;
    return;
}

#[test]
fn png_canonical_16bit_background() {
    struct Case {
        depth: u8,
        color_type: u8,
        raw: Vec<u8>,
        bkgd: Vec<u8>,
        want_bg: RGB_Pixel_16,
    }
    let cases = vec![
        Case {
            depth: 1,
            color_type: 0,
            raw: vec![0, 0x80],
            bkgd: vec![0, 1],
            want_bg: [0xFFFF, 0xFFFF, 0xFFFF],
        },
        Case {
            depth: 2,
            color_type: 0,
            raw: vec![0, 0x40],
            bkgd: vec![0, 1],
            want_bg: [0x5555, 0x5555, 0x5555],
        },
        Case {
            depth: 2,
            color_type: 0,
            raw: vec![0, 0x80],
            bkgd: vec![0, 2],
            want_bg: [0xAAAA, 0xAAAA, 0xAAAA],
        },
        Case {
            depth: 4,
            color_type: 0,
            raw: vec![0, 0xA0],
            bkgd: vec![0, 0x0A],
            want_bg: [0xAAAA, 0xAAAA, 0xAAAA],
        },
        Case {
            depth: 8,
            color_type: 0,
            raw: vec![0, 0x12],
            bkgd: vec![0, 0x12],
            want_bg: [0x1212, 0x1212, 0x1212],
        },
        Case {
            depth: 16,
            color_type: 0,
            raw: vec![0, 0x12, 0x34],
            bkgd: vec![0x12, 0x34],
            want_bg: [0x1234, 0x1234, 0x1234],
        },
        Case {
            depth: 8,
            color_type: 2,
            raw: vec![0, 0x10, 0x20, 0x30],
            bkgd: vec![0, 0x10, 0, 0x20, 0, 0x30],
            want_bg: [0x1010, 0x2020, 0x3030],
        },
        Case {
            depth: 16,
            color_type: 2,
            raw: vec![0, 0x10, 0x11, 0x20, 0x22, 0x30, 0x33],
            bkgd: vec![0x10, 0x11, 0x20, 0x22, 0x30, 0x33],
            want_bg: [0x1011, 0x2022, 0x3033],
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let chunks = [Test_Chunk {
            kind: "bKGD",
            data: &cases[ci].bkgd,
        }];
        let data = png_test_build_fixture_simple(
            1,
            1,
            cases[ci].depth,
            cases[ci].color_type,
            0,
            &cases[ci].raw,
            &chunks,
        );
        match load_from_bytes(&data, DEFAULT) {
            Ok(img) => {
                assert!(
                    img.background == Some(cases[ci].want_bg),
                    "case {} bg {:?}",
                    ci,
                    img.background
                );
            }
            Err(err) => panic!("case {} load failed {:?}", ci, err),
        }
        ci += 1;
    }
    let pal_raw: &[u8] = &[0, 0];
    let pal_chunks = [
        Test_Chunk {
            kind: "PLTE",
            data: &[0x12, 0x34, 0x56],
        },
        Test_Chunk {
            kind: "bKGD",
            data: &[0],
        },
    ];
    let pal_png = png_test_build_fixture_simple(1, 1, 8, 3, 0, pal_raw, &pal_chunks);
    match load_from_bytes(&pal_png, DEFAULT) {
        Ok(img) => assert!(
            img.background == Some([0x1212, 0x3434, 0x5656]),
            "pal bg {:?}",
            img.background
        ),
        Err(err) => panic!("pal bg load failed {:?}", err),
    }
    return;
}

#[test]
fn png_save_low_bit_and_paletted() {
    let widths = [1i32, 2, 3, 5, 7, 8, 9, 17];
    let heights = [1i32, 2, 7];
    let interlaces = [PNG_Interlace_Method::None, PNG_Interlace_Method::Adam7];
    let bit_depths = [1u8, 2, 4, 8];
    let mut bdi = 0usize;
    while bdi < bit_depths.len() {
        let bit_depth = bit_depths[bdi];
        let mut max_entries: usize = (1usize << bit_depth) as usize;
        if max_entries > 19 {
            max_entries = 19;
        }
        let mut entries: Vec<PLTE_Entry> = Vec::with_capacity(max_entries);
        let mut alphas: Vec<u8> = Vec::with_capacity(max_entries);
        let mut i = 0usize;
        while i < max_entries {
            entries.push([
                ((i * 37 + 11) & 0xFF) as u8,
                ((i * 73 + 29) & 0xFF) as u8,
                ((i * 109 + 53) & 0xFF) as u8,
            ]);
            let alpha: u8;
            if i == 0 {
                alpha = 0;
            } else if i == max_entries - 1 {
                alpha = 255;
            } else {
                alpha = ((i * 41) & 0xFF) as u8;
            }
            alphas.push(alpha);
            i += 1;
        }
        let plte_chunk = match make_plte(&entries) {
            Ok(v) => v,
            Err(err) => panic!("plte failed {:?}", err),
        };
        let mut trns_len = max_entries - 1;
        if trns_len < 1 {
            trns_len = 1;
        }
        let trns_chunk = match make_trns_palette(&alphas[..trns_len]) {
            Ok(v) => v,
            Err(err) => panic!("trns failed {:?}", err),
        };
        let with_trns_options = [false, true];
        let mut twi = 0usize;
        while twi < with_trns_options.len() {
            let with_trns = with_trns_options[twi];
            let chunks: Vec<Chunk>;
            if with_trns {
                chunks = vec![trns_chunk.clone(), plte_chunk.clone()];
            } else {
                chunks = vec![plte_chunk.clone()];
            }
            let mut wi = 0usize;
            while wi < widths.len() {
                let mut hi = 0usize;
                while hi < heights.len() {
                    let w = widths[wi];
                    let h = heights[hi];
                    let mut img = Image::default();
                    img.width = w;
                    img.height = h;
                    img.channels = 1;
                    img.depth = 8;
                    img.pixels = vec![0u8; (w * h) as usize];
                    let mut y = 0i32;
                    while y < h {
                        let mut x = 0i32;
                        while x < w {
                            img.pixels[(y * w + x) as usize] =
                                ((x * 5 + y * 3) % max_entries as i32) as u8;
                            x += 1;
                        }
                        y += 1;
                    }
                    let mut ii = 0usize;
                    while ii < interlaces.len() {
                        let mut opts = Save_Options::default();
                        opts.interlace = interlaces[ii];
                        opts.bit_depth = bit_depth;
                        opts.chunks = &chunks;
                        let mut buf = Vec::new();
                        let save_result = save_to_buffer(
                            &mut buf,
                            Some(&img),
                            DEFAULT,
                            Deflate_Level::Default,
                            Filter_Strategy::Adaptive,
                            opts,
                        );
                        if let Err(err) = save_result {
                            panic!(
                                "paletted b={} {}x{} trns={} interlace={:?}: {:?}",
                                bit_depth, w, h, with_trns, interlaces[ii], err
                            );
                        }
                        let raw_opts = DEFAULT
                            .with(Options::do_not_expand_channels)
                            .with(Options::return_metadata);
                        match load_from_bytes(&buf, raw_opts) {
                            Ok(raw_out) => {
                                let info = match &raw_out.metadata {
                                    Some(v) => v,
                                    None => panic!("raw metadata"),
                                };
                                assert!(info.header.bit_depth == bit_depth, "raw bit_depth");
                                assert!(
                                    info.header.color_type
                                        == PNG_Color_Type::Paletted.union(PNG_Color_Type::Color),
                                    "raw color_type {:?}",
                                    info.header.color_type
                                );
                                assert!(
                                    info.header.interlace_method == interlaces[ii],
                                    "raw interlace"
                                );
                                assert!(raw_out.pixels == img.pixels, "raw pixels");
                            }
                            Err(err) => {
                                panic!("paletted raw load b={} {}x{}: {:?}", bit_depth, w, h, err)
                            }
                        }
                        match load_from_bytes(&buf, DEFAULT) {
                            Ok(exp_out) => {
                                let want_ch = if with_trns { 4 } else { 3 };
                                assert!(
                                    exp_out.channels == want_ch,
                                    "expanded channels {} want {}",
                                    exp_out.channels,
                                    want_ch
                                );
                                let mut pi = 0usize;
                                while pi < (w * h) as usize {
                                    let idx = img.pixels[pi] as usize;
                                    let c = entries[idx];
                                    if with_trns {
                                        let a: u8 = if idx < trns_chunk.data.len() {
                                            alphas[idx]
                                        } else {
                                            255
                                        };
                                        assert!(exp_out.pixels[pi * 4] == c[0], "exp r");
                                        assert!(exp_out.pixels[pi * 4 + 1] == c[1], "exp g");
                                        assert!(exp_out.pixels[pi * 4 + 2] == c[2], "exp b");
                                        assert!(exp_out.pixels[pi * 4 + 3] == a, "exp a");
                                    } else {
                                        assert!(exp_out.pixels[pi * 3] == c[0], "exp r");
                                        assert!(exp_out.pixels[pi * 3 + 1] == c[1], "exp g");
                                        assert!(exp_out.pixels[pi * 3 + 2] == c[2], "exp b");
                                    }
                                    pi += 1;
                                }
                            }
                            Err(err) => panic!(
                                "paletted expanded load b={} {}x{}: {:?}",
                                bit_depth, w, h, err
                            ),
                        }
                        ii += 1;
                    }
                    hi += 1;
                }
                wi += 1;
            }
            twi += 1;
        }
        bdi += 1;
    }
    let scale_table = [0u8, 0xFF, 0x55, 0, 0x11];
    let low_depths = [1u8, 2, 4];
    let mut di = 0usize;
    while di < low_depths.len() {
        let bit_depth = low_depths[di];
        let levels = 1i32 << bit_depth;
        let scale = scale_table[bit_depth as usize];
        let key = (levels - 1) as u16;
        let trns_g = match make_trns_gray(key) {
            Ok(v) => v,
            Err(_) => panic!("trns_g"),
        };
        let mut wi = 0usize;
        while wi < widths.len() {
            let mut hi = 0usize;
            while hi < heights.len() {
                let w = widths[wi];
                let h = heights[hi];
                let mut img = Image::default();
                img.width = w;
                img.height = h;
                img.channels = 1;
                img.depth = 8;
                img.pixels = vec![0u8; (w * h) as usize];
                let mut y = 0i32;
                while y < h {
                    let mut x = 0i32;
                    while x < w {
                        let sample = ((x * 3 + y * 5) % levels) as u8;
                        img.pixels[(y * w + x) as usize] = sample.wrapping_mul(scale);
                        x += 1;
                    }
                    y += 1;
                }
                let mut ii = 0usize;
                while ii < interlaces.len() {
                    let with_trns_opts = [false, true];
                    let mut wti = 0usize;
                    while wti < with_trns_opts.len() {
                        let with_trns = with_trns_opts[wti];
                        let chunk_arr = [trns_g.clone()];
                        let mut opts = Save_Options::default();
                        opts.interlace = interlaces[ii];
                        opts.bit_depth = bit_depth;
                        if with_trns {
                            opts.chunks = &chunk_arr;
                        }
                        let mut buf = Vec::new();
                        if let Err(err) = save_to_buffer(
                            &mut buf,
                            Some(&img),
                            DEFAULT,
                            Deflate_Level::Default,
                            Filter_Strategy::Adaptive,
                            opts,
                        ) {
                            panic!(
                                "gray b={} {}x{} trns={} interlace={:?}: {:?}",
                                bit_depth, w, h, with_trns, interlaces[ii], err
                            );
                        }
                        let load_opts = DEFAULT
                            .with(Options::do_not_expand_grayscale)
                            .with(Options::return_metadata);
                        match load_from_bytes(&buf, load_opts) {
                            Ok(out) => {
                                let info = match &out.metadata {
                                    Some(v) => v,
                                    None => panic!("gray metadata"),
                                };
                                assert!(info.header.bit_depth == bit_depth, "gray bit_depth");
                                assert!(
                                    info.header.color_type == PNG_Color_Type::EMPTY,
                                    "gray color_type"
                                );
                                assert!(
                                    info.header.interlace_method == interlaces[ii],
                                    "gray interlace"
                                );
                                if !with_trns {
                                    assert!(out.channels == 1, "gray channels");
                                    assert!(out.pixels == img.pixels, "gray pixels");
                                } else {
                                    assert!(out.channels == 2, "gray+trns channels");
                                    let key_scaled = key as u8 * scale;
                                    let mut pi = 0usize;
                                    while pi < (w * h) as usize {
                                        let want_a: u8 =
                                            if img.pixels[pi] == key_scaled { 0 } else { 255 };
                                        assert!(
                                            out.pixels[pi * 2] == img.pixels[pi],
                                            "gray+trns gray"
                                        );
                                        assert!(
                                            out.pixels[pi * 2 + 1] == want_a,
                                            "gray+trns alpha"
                                        );
                                        pi += 1;
                                    }
                                }
                            }
                            Err(err) => panic!("gray load b={} {}x{}: {:?}", bit_depth, w, h, err),
                        }
                        wti += 1;
                    }
                    ii += 1;
                }
                hi += 1;
            }
            wi += 1;
        }
        di += 1;
    }
    let depths = [8i32, 16];
    let mut dti = 0usize;
    while dti < depths.len() {
        let depth = depths[dti];
        let mut gray = png_save_test_image(9, 7, 1, depth);
        let g_key: u16 = if depth == 8 { 0x0042 } else { 0x4219 };
        if depth == 8 {
            gray.pixels[0] = g_key as u8;
            gray.pixels[17] = g_key as u8;
        } else {
            crate::image::write_u16_sample(&mut gray.pixels, 0, g_key);
            crate::image::write_u16_sample(&mut gray.pixels, 17, g_key);
        }
        let trns_g = match make_trns_gray(g_key) {
            Ok(v) => v,
            Err(_) => panic!("trns_g"),
        };
        let mut rgb = png_save_test_image(9, 7, 3, depth);
        let rgb_key: [u16; 3] = if depth == 8 {
            [0x12, 0x34, 0x56]
        } else {
            [0x1234, 0x5678, 0x9ABC]
        };
        if depth == 8 {
            rgb.pixels[0] = rgb_key[0] as u8;
            rgb.pixels[1] = rgb_key[1] as u8;
            rgb.pixels[2] = rgb_key[2] as u8;
        } else {
            crate::image::write_u16_sample(&mut rgb.pixels, 0, rgb_key[0]);
            crate::image::write_u16_sample(&mut rgb.pixels, 1, rgb_key[1]);
            crate::image::write_u16_sample(&mut rgb.pixels, 2, rgb_key[2]);
        }
        let trns_rgb = match make_trns_rgb(rgb_key) {
            Ok(v) => v,
            Err(_) => panic!("trns_rgb"),
        };
        let mut ii = 0usize;
        while ii < interlaces.len() {
            let g_arr = [trns_g.clone()];
            let mut g_opts = Save_Options::default();
            g_opts.interlace = interlaces[ii];
            g_opts.chunks = &g_arr;
            let mut g_buf = Vec::new();
            if let Err(err) = save_to_buffer(
                &mut g_buf,
                Some(&gray),
                DEFAULT,
                Deflate_Level::Default,
                Filter_Strategy::Adaptive,
                g_opts,
            ) {
                panic!("gray trns save {:?}", err);
            }
            match load_from_bytes(&g_buf, DEFAULT.with(Options::do_not_expand_grayscale)) {
                Ok(g_out) => {
                    assert!(g_out.channels == 2, "gray trns channels");
                    assert!(g_out.depth == depth, "gray trns depth");
                    if depth == 8 {
                        assert!(g_out.pixels[1] == 0, "gray trns alpha0");
                        assert!(g_out.pixels[17 * 2 + 1] == 0, "gray trns alpha17");
                    } else {
                        let a0 = crate::image::read_u16_sample(&g_out.pixels, 1);
                        let a17 = crate::image::read_u16_sample(&g_out.pixels, 17 * 2 + 1);
                        assert!(a0 == 0, "ga16 alpha0 {}", a0);
                        assert!(a17 == 0, "ga16 alpha17 {}", a17);
                    }
                }
                Err(err) => panic!("gray trns load {:?}", err),
            }
            let r_arr = [trns_rgb.clone()];
            let mut r_opts = Save_Options::default();
            r_opts.interlace = interlaces[ii];
            r_opts.chunks = &r_arr;
            let mut r_buf = Vec::new();
            if let Err(err) = save_to_buffer(
                &mut r_buf,
                Some(&rgb),
                DEFAULT,
                Deflate_Level::Default,
                Filter_Strategy::Adaptive,
                r_opts,
            ) {
                panic!("rgb trns save {:?}", err);
            }
            match load_from_bytes(&r_buf, DEFAULT) {
                Ok(r_out) => {
                    assert!(r_out.channels == 4, "rgb trns channels");
                    assert!(r_out.depth == depth, "rgb trns depth");
                    if depth == 8 {
                        assert!(r_out.pixels[3] == 0, "rgb trns alpha0");
                    } else {
                        let a0 = crate::image::read_u16_sample(&r_out.pixels, 3);
                        assert!(a0 == 0, "rgba16 alpha0 {}", a0);
                    }
                }
                Err(err) => panic!("rgb trns load {:?}", err),
            }
            ii += 1;
        }
        dti += 1;
    }
    return;
}

#[derive(Clone)]
struct Raw_Chunk {
    kind: PNG_Chunk_Type,
    data: Vec<u8>,
}

fn raw_reader_accepts(c: &Raw_Chunk) -> bool {
    let chunk = raw_chunk(c.kind, &c.data);
    if c.kind == PNG_Chunk_Type::gAMA {
        return gamma(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::cHRM {
        return chrm(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::mDCV {
        return mdcv(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::cLLI {
        return clli(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::sRGB {
        return srgb(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::pHYs {
        return phys(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::cICP {
        return cicp(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::eXIf {
        return exif(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::tIME {
        return time(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::PLTE {
        return plte(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::hIST {
        return hist(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::sBIT {
        return sbit(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::tEXt
        || c.kind == PNG_Chunk_Type::zTXt
        || c.kind == PNG_Chunk_Type::iTXt
    {
        return text(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::iCCP {
        return iccp(&chunk).is_some();
    } else if c.kind == PNG_Chunk_Type::sPLT {
        return splt(&chunk).is_some();
    }
    return true;
}

fn raw_loads_ok(data: &[u8]) -> bool {
    return load_from_bytes(data, RETURN_METADATA).is_ok();
}

#[test]
fn png_save_rejects_malformed_ancillary_chunks() {
    let incompat = Error::Incompatible_Options;
    let header = make_ihdr(2, 2, 3, 8, false, PNG_Interlace_Method::None);
    let img = png_save_test_image(2, 2, 3, 8);
    let mut buf = Vec::new();
    let bad = vec![
        Raw_Chunk {
            kind: PNG_Chunk_Type::gAMA,
            data: vec![0, 0, 0xB1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::gAMA,
            data: vec![0, 0, 0, 0],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::tEXt,
            data: vec![b'a', 0, b'b', b'\t'],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::cHRM,
            data: vec![1, 2, 3],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::mDCV,
            data: vec![1, 2, 3],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::cLLI,
            data: vec![1, 2, 3],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sRGB,
            data: vec![4],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sRGB,
            data: vec![0, 0],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::pHYs,
            data: vec![0, 0, 0, 1, 0, 0, 0, 1, 2],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::pHYs,
            data: vec![0, 0, 0, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::cICP,
            data: vec![1, 13, 1, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::eXIf,
            data: vec![b'I', b'I', 0, 42],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::tIME,
            data: vec![0x07, 0xEA, 12, 32, 0, 0, 0],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::tIME,
            data: vec![0x07, 0xEA, 12],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::tEXt,
            data: vec![b'a', 0x1E, 0, b'b'],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::tEXt,
            data: vec![b' ', b'a', 0, b'b'],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::tEXt,
            data: vec![b'a', 0, b'b', 0, b'c'],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::tEXt,
            data: vec![b'a', b'b'],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::zTXt,
            data: vec![b'a', 0, 1, 0x78],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::iCCP,
            data: vec![0, 0, 0x78],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::iCCP,
            data: vec![b'a', 0, 0],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::iTXt,
            data: vec![b'a', 0, 2, 0, 0, 0],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::iTXt,
            data: vec![b'a', 0, 0, 0, 0],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::iTXt,
            data: vec![b'a', 0, 0, 0, 0, 0, b'b', 0],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sPLT,
            data: vec![b'a', 0, 4, 1, 2, 3, 4, 0, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sPLT,
            data: vec![b'a', 0, 8, 1, 2, 3, 4, 0],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sPLT,
            data: vec![0x16, 0, 8, 1, 2, 3, 4, 0, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::PLTE,
            data: vec![],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::PLTE,
            data: vec![1, 2, 3, 4],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::hIST,
            data: vec![],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::hIST,
            data: vec![0, 1, 2],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sBIT,
            data: vec![0, 8, 8],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sBIT,
            data: vec![17, 8, 8],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sBIT,
            data: vec![8, 8, 8, 8, 8],
        },
    ];
    let mut bi = 0usize;
    while bi < bad.len() {
        let c = &bad[bi];
        match make_chunk(c.kind, &c.data) {
            Err(err) => assert!(err == incompat, "make_chunk bad {}: {:?}", bi, err),
            Ok(_) => panic!("make_chunk accepted bad {}", bi),
        }
        let arr = [raw_chunk(c.kind, &c.data)];
        let mut opts = Save_Options::default();
        opts.chunks = &arr;
        match save_to_buffer(
            &mut buf,
            Some(&img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts,
        ) {
            Err(err) => assert!(err == incompat, "save accepted bad {}: {:?}", bi, err),
            Ok(()) => panic!("save accepted bad {}", bi),
        }
        match assemble(&mut buf, header, &[], &arr, &[]) {
            Err(err) => assert!(err == incompat, "assemble accepted bad {}: {:?}", bi, err),
            Ok(()) => panic!("assemble accepted bad {}", bi),
        }
        assert!(!raw_reader_accepts(c), "reader accepted bad {}", bi);
        bi += 1;
    }
    let corrupt = vec![
        Raw_Chunk {
            kind: PNG_Chunk_Type::zTXt,
            data: vec![b'a', 0, 0, 0x78, 0x9C, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::iTXt,
            data: vec![b'a', 0, 1, 0, 0, 0, 0x78, 0x9C, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::iCCP,
            data: vec![b'a', 0, 0, 0x78, 0x9C, 1],
        },
    ];
    let mut ci = 0usize;
    while ci < corrupt.len() {
        assert!(
            !raw_reader_accepts(&corrupt[ci]),
            "reader accepted corrupt {}",
            ci
        );
        ci += 1;
    }
    let good = vec![
        Raw_Chunk {
            kind: PNG_Chunk_Type::gAMA,
            data: vec![0, 0, 0xB1, 0x8F],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::pHYs,
            data: vec![0, 0, 0, 1, 0, 0, 0, 1, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::eXIf,
            data: vec![b'M', b'M', 0, 42],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::tIME,
            data: vec![0x07, 0xEA, 12, 31, 23, 59, 60],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::tEXt,
            data: vec![b'a', b' ', b'b', 0, b'c', 0x0A],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::zTXt,
            data: vec![b'a', 0, 0, 0x78, 0x9C, 0x03, 0, 0, 0, 0, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::iTXt,
            data: vec![
                b'a', 0, 1, 0, b'e', b'n', 0, 0, 0x78, 0x9C, 0x03, 0, 0, 0, 0, 1,
            ],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::iTXt,
            data: vec![b'a', 0, 0, 0, 0, 0, b'b'],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sPLT,
            data: vec![b'a', 0, 8, 1, 2, 3, 4, 0, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::sPLT,
            data: vec![b'b', 0, 16, 0, 1, 0, 2, 0, 3, 0, 4, 0, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::from_bytes([b'a', b'b', b'C', b'd']),
            data: vec![1],
        },
    ];
    let mut good_chunks: Vec<Chunk> = Vec::new();
    let mut gi = 0usize;
    while gi < good.len() {
        let c = &good[gi];
        match make_chunk(c.kind, &c.data) {
            Ok(_) => {}
            Err(err) => panic!("make_chunk good {} failed {:?}", gi, err),
        }
        assert!(raw_reader_accepts(c), "reader rejected good {}", gi);
        good_chunks.push(raw_chunk(c.kind, &c.data));
        gi += 1;
    }
    let mut opts = Save_Options::default();
    opts.chunks = &good_chunks;
    match save_to_buffer(
        &mut buf,
        Some(&img),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Ok(()) => {}
        Err(err) => panic!("save good chunks failed {:?}", err),
    }
    assert!(raw_loads_ok(&buf), "good chunks save did not load");
    match assemble(&mut buf, header, &[], &good_chunks, &[]) {
        Ok(()) => {}
        Err(err) => panic!("assemble good chunks failed {:?}", err),
    }
    let reserved = PNG_Chunk_Type::from_bytes([b'a', b'b', b'c', b'd']);
    match make_chunk(reserved, &[1]) {
        Err(err) => assert!(err == incompat, "reserved make_chunk {:?}", err),
        Ok(_) => panic!("reserved chunk accepted"),
    }
    let reserved_arr = [raw_chunk(reserved, &[1])];
    let mut opts = Save_Options::default();
    opts.chunks = &reserved_arr;
    match save_to_buffer(
        &mut buf,
        Some(&img),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == incompat, "reserved save {:?}", err),
        Ok(()) => panic!("reserved save accepted"),
    }
    let critical = [
        Raw_Chunk {
            kind: PNG_Chunk_Type::IHDR,
            data: vec![0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::IDAT,
            data: vec![0x78, 0x9C, 0x03, 0, 0, 0, 0, 1],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::IEND,
            data: vec![],
        },
        Raw_Chunk {
            kind: PNG_Chunk_Type::from_bytes([b'A', b'B', b'C', b'D']),
            data: vec![1],
        },
    ];
    let mut cri = 0usize;
    while cri < critical.len() {
        match make_chunk(critical[cri].kind, &critical[cri].data) {
            Err(err) => assert!(err == incompat, "critical make_chunk {:?}", err),
            Ok(_) => panic!("critical chunk accepted"),
        }
        let arr = [raw_chunk(critical[cri].kind, &critical[cri].data)];
        match assemble(&mut buf, header, &[], &arr, &[]) {
            Err(err) => assert!(err == incompat, "critical assemble {:?}", err),
            Ok(()) => panic!("critical assemble accepted"),
        }
        cri += 1;
    }
    match assemble(&mut buf, header, &[], &reserved_arr, &[]) {
        Err(err) => assert!(err == incompat, "reserved assemble {:?}", err),
        Ok(()) => panic!("reserved assemble accepted"),
    }
    struct Bad_Header {
        header: PNG_IHDR,
        err: Error,
    }
    let bad_headers = [
        Bad_Header {
            header: make_ihdr(2, 2, 1, 16, true, PNG_Interlace_Method::None),
            err: Error::Invalid_Color_Bit_Depth_Combo,
        },
        Bad_Header {
            header: make_ihdr(0, 2, 3, 8, false, PNG_Interlace_Method::None),
            err: Error::Invalid_Image_Dimensions,
        },
        Bad_Header {
            header: make_ihdr(2, 2, 3, 4, false, PNG_Interlace_Method::None),
            err: Error::Invalid_Color_Bit_Depth_Combo,
        },
        Bad_Header {
            header: PNG_IHDR {
                width: 2,
                height: 2,
                bit_depth: 8,
                color_type: PNG_Color_Type(1),
                compression_method: 0,
                filter_method: 0,
                interlace_method: PNG_Interlace_Method::None,
            },
            err: Error::Unknown_Color_Type,
        },
        Bad_Header {
            header: PNG_IHDR {
                width: 2,
                height: 2,
                bit_depth: 8,
                color_type: PNG_Color_Type::Color,
                compression_method: 0,
                filter_method: 1,
                interlace_method: PNG_Interlace_Method::None,
            },
            err: Error::Unknown_Filter_Method,
        },
    ];
    let mut hi = 0usize;
    while hi < bad_headers.len() {
        match assemble(&mut buf, bad_headers[hi].header, &[], &[], &[]) {
            Err(err) => assert!(
                err == bad_headers[hi].err,
                "bad header {} got {:?}",
                hi,
                err
            ),
            Ok(()) => panic!("bad header {} accepted", hi),
        }
        hi += 1;
    }
    assert!(
        !raw_reader_accepts(&Raw_Chunk {
            kind: PNG_Chunk_Type::iTXt,
            data: vec![b'a', 0, 1, 1, 0, 0, 0x78, 0x9C, 0x03, 0, 0, 0, 0, 1]
        }),
        "iTXt reserved compression method accepted"
    );
    match core_time(&raw_chunk(
        PNG_Chunk_Type::tIME,
        &[0x07, 0xEA, 12, 31, 23, 59, 60],
    )) {
        Some(leap) => {
            let clock = time_to_datetime(leap);
            assert!(clock.5 == 59, "leap second expected 59 got {}", clock.5);
        }
        None => panic!("leap time rejected"),
    }
    let ignored_method = Raw_Chunk {
        kind: PNG_Chunk_Type::iTXt,
        data: vec![b'a', 0, 0, 5, 0, 0, b'b'],
    };
    assert!(
        make_chunk(ignored_method.kind, &ignored_method.data).is_err(),
        "ignored method make_chunk"
    );
    assert!(
        !raw_reader_accepts(&ignored_method),
        "ignored method reader"
    );
    let same_name = [
        raw_chunk(PNG_Chunk_Type::sPLT, &good[8].data.clone()),
        raw_chunk(PNG_Chunk_Type::sPLT, &good[8].data.clone()),
    ];
    let mut opts = Save_Options::default();
    opts.chunks = &same_name;
    assert!(
        save_to_buffer(
            &mut buf,
            Some(&img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts
        )
        .is_err(),
        "same splt name save"
    );
    assert!(
        assemble(&mut buf, header, &[], &same_name, &[]).is_err(),
        "same splt name assemble"
    );
    let rgb_profile_raw: &[u8] = &[
        0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, b'm', b'n', b't', b'r', b'R', b'G', b'B', b' ', b'X',
        b'Y', b'Z', b' ',
    ];
    let gray_profile_raw: &[u8] = &[
        0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, b'm', b'n', b't', b'r', b'G', b'R', b'A', b'Y', b'X',
        b'Y', b'Z', b' ',
    ];
    let rgb_iccp = match make_iccp("rgb", rgb_profile_raw, DEFAULT_LEVEL) {
        Ok(v) => v,
        Err(_) => panic!("rgb iccp"),
    };
    let gray_iccp = match make_iccp("gray", gray_profile_raw, DEFAULT_LEVEL) {
        Ok(v) => v,
        Err(_) => panic!("gray iccp"),
    };
    let r_arr = [rgb_iccp.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &r_arr;
    assert!(
        save_to_buffer(
            &mut buf,
            Some(&img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts
        )
        .is_ok(),
        "rgb iccp save"
    );
    assert!(raw_loads_ok(&buf), "rgb iccp load");
    let g_arr = [gray_iccp.clone()];
    let mut opts = Save_Options::default();
    opts.chunks = &g_arr;
    match save_to_buffer(
        &mut buf,
        Some(&img),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == incompat, "gray iccp on rgb {:?}", err),
        Ok(()) => panic!("gray iccp on rgb accepted"),
    }
    let gray_img = png_save_test_image(2, 2, 1, 8);
    let mut opts = Save_Options::default();
    opts.chunks = &g_arr;
    assert!(
        save_to_buffer(
            &mut buf,
            Some(&gray_img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts
        )
        .is_ok(),
        "gray iccp on gray save"
    );
    assert!(raw_loads_ok(&buf), "gray iccp on gray load");
    let mut opts = Save_Options::default();
    opts.chunks = &r_arr;
    assert!(
        save_to_buffer(
            &mut buf,
            Some(&gray_img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts
        )
        .is_err(),
        "rgb iccp on gray"
    );
    let cmyk_profile: &[u8] = &[
        0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, b'p', b'r', b't', b'r', b'C', b'M', b'Y', b'K', b'L',
        b'a', b'b', b' ',
    ];
    assert!(
        make_iccp("cmyk", cmyk_profile, DEFAULT_LEVEL).is_err(),
        "cmyk profile"
    );
    assert!(
        make_iccp("short", &rgb_profile_raw[..19], DEFAULT_LEVEL).is_err(),
        "short profile"
    );
    let mut cmyk_data = b"cmyk".to_vec();
    cmyk_data.push(0);
    cmyk_data.push(0);
    cmyk_data.extend_from_slice(&compress_zlib_for_test(cmyk_profile));
    let cmyk_iccp = Raw_Chunk {
        kind: PNG_Chunk_Type::iCCP,
        data: cmyk_data,
    };
    assert!(!raw_reader_accepts(&cmyk_iccp), "cmyk iccp accepted");
    let c_arr = [raw_chunk(cmyk_iccp.kind, &cmyk_iccp.data)];
    let mut opts = Save_Options::default();
    opts.chunks = &c_arr;
    assert!(
        save_to_buffer(
            &mut buf,
            Some(&img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts
        )
        .is_err(),
        "cmyk iccp save"
    );
    let pal_header = make_ihdr(2, 2, 1, 8, true, PNG_Interlace_Method::None);
    let plte_pal = [raw_chunk(PNG_Chunk_Type::PLTE, &[1, 2, 3])];
    let mut both = vec![rgb_iccp.clone()];
    both.push(plte_pal[0].clone());
    assert!(
        assemble(&mut buf, pal_header, &[], &both, &[]).is_ok(),
        "pal rgb iccp assemble"
    );
    let mut both2 = vec![gray_iccp.clone()];
    both2.push(plte_pal[0].clone());
    match assemble(&mut buf, pal_header, &[], &both2, &[]) {
        Err(err) => assert!(err == incompat, "pal gray iccp assemble {:?}", err),
        Ok(()) => panic!("pal gray iccp assemble accepted"),
    }
    let bad_iccp = [raw_chunk(
        PNG_Chunk_Type::iCCP,
        &[b'a', 0, 0, 0x78, 0x9C, 1],
    )];
    match assemble(&mut buf, header, &[], &bad_iccp, &[]) {
        Err(err) => assert!(err == incompat, "bad iccp assemble {:?}", err),
        Ok(()) => panic!("bad iccp assemble accepted"),
    }
    let too_long = Error::Invalid_Chunk_Length;
    let mut oversized = vec![b'a'; MAX_CHUNK_SIZE + 1];
    oversized[16] = b'R';
    oversized[17] = b'G';
    oversized[18] = b'B';
    oversized[19] = b' ';
    match make_chunk(PNG_Chunk_Type::tEXt, &oversized) {
        Err(err) => assert!(err == too_long, "make long text {:?}", err),
        Ok(_) => panic!("long text accepted"),
    }
    let long_arr = [raw_chunk(PNG_Chunk_Type::tEXt, &oversized)];
    let mut opts = Save_Options::default();
    opts.chunks = &long_arr;
    match save_to_buffer(
        &mut buf,
        Some(&img),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        opts,
    ) {
        Err(err) => assert!(err == too_long, "save long text {:?}", err),
        Ok(()) => panic!("save long text accepted"),
    }
    match assemble(&mut buf, header, &[], &long_arr, &[]) {
        Err(err) => assert!(err == too_long, "assemble long text {:?}", err),
        Ok(()) => panic!("assemble long text accepted"),
    }
    let oversized_text = match std::str::from_utf8(&oversized) {
        Ok(v) => v,
        Err(_) => panic!("oversized utf8"),
    };
    assert!(
        make_iccp("long", &oversized, DEFAULT_LEVEL).is_err(),
        "long iccp"
    );
    match make_ztxt("long", oversized_text, DEFAULT_LEVEL) {
        Err(err) => assert!(err == too_long, "long ztxt {:?}", err),
        Ok(_) => panic!("long ztxt accepted"),
    }
    let long_itxt = Text {
        keyword: "long".to_string(),
        language: String::new(),
        keyword_localized: String::new(),
        text: oversized_text.to_string(),
    };
    match make_itxt(long_itxt, true, DEFAULT_LEVEL) {
        Err(err) => assert!(err == too_long, "long itxt {:?}", err),
        Ok(_) => panic!("long itxt accepted"),
    }
    let fit_iccp = match make_iccp("fit", &oversized[..MAX_CHUNK_SIZE], DEFAULT_LEVEL) {
        Ok(v) => v,
        Err(err) => panic!("fit iccp failed {:?}", err),
    };
    let fit_raw = Raw_Chunk {
        kind: PNG_Chunk_Type::iCCP,
        data: fit_iccp.data.clone(),
    };
    assert!(raw_reader_accepts(&fit_raw), "fit iccp reader");
    let fit_arr = [fit_iccp];
    let mut opts = Save_Options::default();
    opts.chunks = &fit_arr;
    assert!(
        save_to_buffer(
            &mut buf,
            Some(&img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts
        )
        .is_ok(),
        "fit iccp save"
    );
    assert!(raw_loads_ok(&buf), "fit iccp load");
    let packed = compress_zlib_for_test(&oversized);
    let mut bomb = b"bomb".to_vec();
    bomb.push(0);
    bomb.push(0);
    bomb.extend_from_slice(&packed);
    assert!(
        !raw_reader_accepts(&Raw_Chunk {
            kind: PNG_Chunk_Type::iCCP,
            data: bomb.clone()
        }),
        "iccp bomb"
    );
    assert!(
        !raw_reader_accepts(&Raw_Chunk {
            kind: PNG_Chunk_Type::zTXt,
            data: bomb.clone()
        }),
        "ztxt bomb"
    );
    let bomb_arr = [raw_chunk(PNG_Chunk_Type::iCCP, &bomb)];
    let mut opts = Save_Options::default();
    opts.chunks = &bomb_arr;
    assert!(
        save_to_buffer(
            &mut buf,
            Some(&img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts
        )
        .is_err(),
        "iccp bomb save"
    );
    let mut itxt_bomb = b"bomb".to_vec();
    itxt_bomb.extend_from_slice(&[0, 1, 0, 0, 0]);
    itxt_bomb.extend_from_slice(&packed);
    assert!(
        !raw_reader_accepts(&Raw_Chunk {
            kind: PNG_Chunk_Type::iTXt,
            data: itxt_bomb
        }),
        "itxt bomb"
    );
    let mut splt = vec![0u8; 3 + 65536 * 6];
    splt[0] = b'p';
    splt[2] = 8;
    let splt_max = &splt[..3 + 65535 * 6];
    let max_chunk = match make_chunk(PNG_Chunk_Type::sPLT, splt_max) {
        Ok(v) => v,
        Err(err) => panic!("splt max failed {:?}", err),
    };
    match make_chunk(PNG_Chunk_Type::sPLT, &splt) {
        Err(err) => assert!(err == incompat, "splt over {:?}", err),
        Ok(_) => panic!("splt over accepted"),
    }
    let max_raw = Raw_Chunk {
        kind: PNG_Chunk_Type::sPLT,
        data: max_chunk.data.clone(),
    };
    assert!(raw_reader_accepts(&max_raw), "splt max reader");
    assert!(
        !raw_reader_accepts(&Raw_Chunk {
            kind: PNG_Chunk_Type::sPLT,
            data: splt.clone()
        }),
        "splt over reader"
    );
    let max_arr = [max_chunk];
    let mut opts = Save_Options::default();
    opts.chunks = &max_arr;
    assert!(
        save_to_buffer(
            &mut buf,
            Some(&img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts
        )
        .is_ok(),
        "splt max save"
    );
    assert!(raw_loads_ok(&buf), "splt max load");
    let over_arr = [raw_chunk(PNG_Chunk_Type::sPLT, &splt)];
    let mut opts = Save_Options::default();
    opts.chunks = &over_arr;
    assert!(
        save_to_buffer(
            &mut buf,
            Some(&img),
            DEFAULT,
            Deflate_Level::Default,
            Filter_Strategy::Adaptive,
            opts
        )
        .is_err(),
        "splt over save"
    );
    let _ = (&mut buf, &header, &img);
    return;
}

#[test]
fn png_idot_ancillary_and_cgbi_rejected() {
    let src = png_save_test_image(4, 4, 4, 8);
    let flen = match filtered_size(4, 4, 4, 8, PNG_Interlace_Method::None) {
        Some(v) => v,
        None => panic!("filtered_size"),
    };
    let mut filtered = vec![0u8; flen];
    match filter_image(
        &mut filtered,
        &src,
        Filter_Strategy::Adaptive,
        0,
        false,
        PNG_Interlace_Method::None,
    ) {
        Ok(()) => {}
        Err(err) => panic!("filter_image {:?}", err),
    }
    let idat = compress_zlib_for_test(&filtered);
    let idot_payload: &[u8] = &[
        0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 40, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0, 0,
    ];
    let idot_chunk = match make_chunk(PNG_Chunk_Type::iDOT, idot_payload) {
        Ok(v) => v,
        Err(err) => panic!("make iDOT {:?}", err),
    };
    let header = make_ihdr(
        src.width,
        src.height,
        src.channels,
        src.depth,
        false,
        PNG_Interlace_Method::None,
    );
    let idot_arr = [idot_chunk];
    let mut with_idot = Vec::new();
    match assemble(&mut with_idot, header, &idat, &idot_arr, &[]) {
        Ok(()) => {}
        Err(err) => panic!("assemble iDOT {:?}", err),
    }
    match load_from_bytes(&with_idot, RETURN_METADATA) {
        Ok(loaded) => {
            assert!(loaded.pixels == src.pixels, "iDOT pixels differ");
            let info = match &loaded.metadata {
                Some(v) => v,
                None => panic!("iDOT metadata"),
            };
            assert!(info.chunks.len() == 1, "iDOT chunk count");
            assert!(
                info.chunks[0].header.r#type == PNG_Chunk_Type::iDOT,
                "iDOT type"
            );
        }
        Err(err) => panic!("iDOT load failed {:?}", err),
    }
    let mut cgbi_buf = vec![0u8; 8 + chunk_encoded_size(4)];
    cgbi_buf[..8].copy_from_slice(&PNG_SIGNATURE_BYTES);
    let next = write_chunk(&mut cgbi_buf, 8, PNG_Chunk_Type::CgBI, &[0x30, 0, 0x20, 2]);
    assert!(next == 8 + chunk_encoded_size(4), "write CgBI");
    match load_from_bytes(&cgbi_buf, DEFAULT) {
        Err(err) => assert!(
            err == Error::Image_Does_Not_Adhere_to_Spec,
            "CgBI error {:?}",
            err
        ),
        Ok(_) => panic!("CgBI accepted"),
    }
    return;
}

#[test]
fn png_deflate_regression() {
    let regression_1 = include_bytes!("../testdata/deflate_regression_1.png");
    let regression_2 = include_bytes!("../testdata/deflate_regression_2.png");
    let data_list: [&[u8]; 2] = [regression_1, regression_2];
    let names = ["deflate regression 1", "deflate regression 2"];
    let mut di = 0usize;
    while di < data_list.len() {
        let data = data_list[di];
        let want = match load_from_bytes(data, DEFAULT) {
            Ok(v) => v,
            Err(err) => panic!("{} load failed {:?}", names[di], err),
        };
        assert!(
            want.width == 128 && want.height == 128,
            "{} dims",
            names[di]
        );
        expect_stream_loads(names[di], data, DEFAULT, &Ok(want));
        let mut n = 0usize;
        while n < data.len() {
            let kinds = [0u8, 2];
            let mut ki = 0usize;
            while ki < kinds.len() {
                let mut ctx = stream_test_context(kinds[ki], &data[..n]);
                let result = load_from_context(&mut ctx, DEFAULT);
                destroy_context(&mut ctx);
                assert!(
                    result.is_err(),
                    "{}, kind {}: truncated to {} of {} loaded without error",
                    names[di],
                    kinds[ki],
                    n,
                    data.len()
                );
                ki += 1;
            }
            n += 1;
        }
        di += 1;
    }
    return;
}

struct Png_Case {
    options: Options,
    dims: [i32; 4],
    hash: u32,
}

fn png_fixture_bytes(name: &str) -> &'static [u8] {
    if name == "basn0g01" {
        return include_bytes!("../testdata/pngsuite/basn0g01.png");
    } else if name == "basn0g02" {
        return include_bytes!("../testdata/pngsuite/basn0g02.png");
    } else if name == "basn0g04" {
        return include_bytes!("../testdata/pngsuite/basn0g04.png");
    } else if name == "basn0g08" {
        return include_bytes!("../testdata/pngsuite/basn0g08.png");
    } else if name == "basn0g16" {
        return include_bytes!("../testdata/pngsuite/basn0g16.png");
    } else if name == "basn2c08" {
        return include_bytes!("../testdata/pngsuite/basn2c08.png");
    } else if name == "basn2c16" {
        return include_bytes!("../testdata/pngsuite/basn2c16.png");
    } else if name == "basn3p01" {
        return include_bytes!("../testdata/pngsuite/basn3p01.png");
    } else if name == "basn3p02" {
        return include_bytes!("../testdata/pngsuite/basn3p02.png");
    } else if name == "basn3p04" {
        return include_bytes!("../testdata/pngsuite/basn3p04.png");
    } else if name == "basn3p08" {
        return include_bytes!("../testdata/pngsuite/basn3p08.png");
    } else if name == "basn4a08" {
        return include_bytes!("../testdata/pngsuite/basn4a08.png");
    } else if name == "basn4a16" {
        return include_bytes!("../testdata/pngsuite/basn4a16.png");
    } else if name == "basn6a08" {
        return include_bytes!("../testdata/pngsuite/basn6a08.png");
    } else if name == "basn6a16" {
        return include_bytes!("../testdata/pngsuite/basn6a16.png");
    } else if name == "basi0g08" {
        return include_bytes!("../testdata/pngsuite/basi0g08.png");
    } else if name == "basi0g16" {
        return include_bytes!("../testdata/pngsuite/basi0g16.png");
    } else if name == "basi2c08" {
        return include_bytes!("../testdata/pngsuite/basi2c08.png");
    } else if name == "basi2c16" {
        return include_bytes!("../testdata/pngsuite/basi2c16.png");
    } else if name == "basi3p08" {
        return include_bytes!("../testdata/pngsuite/basi3p08.png");
    } else if name == "basi4a08" {
        return include_bytes!("../testdata/pngsuite/basi4a08.png");
    } else if name == "basi4a16" {
        return include_bytes!("../testdata/pngsuite/basi4a16.png");
    } else if name == "basi6a08" {
        return include_bytes!("../testdata/pngsuite/basi6a08.png");
    } else if name == "basi6a16" {
        return include_bytes!("../testdata/pngsuite/basi6a16.png");
    } else if name == "logo-slim" {
        return include_bytes!("../testdata/logo-slim.png");
    }
    return &[];
}

fn run_png_fixture(name: &str, cases: &[Png_Case]) {
    let data = png_fixture_bytes(name);
    assert!(!data.is_empty(), "missing fixture {}", name);
    let mut ci = 0usize;
    while ci < cases.len() {
        let result = load_from_bytes(data, cases[ci].options);
        let img = match result {
            Ok(v) => v,
            Err(err) => panic!("{} case {} failed to load: {:?}", name, ci, err),
        };
        let dims = [img.width, img.height, img.channels, img.depth];
        assert!(
            dims == cases[ci].dims,
            "{} case {} has {:?}, expected {:?}",
            name,
            ci,
            dims,
            cases[ci].dims
        );
        let hash = crate::checksum::crc32(&img.pixels, 0);
        assert!(
            hash == cases[ci].hash,
            "{} case {} hash is {:08x}, expected {:08x}",
            name,
            ci,
            hash,
            cases[ci].hash
        );
        expect_stream_loads(name, data, cases[ci].options, &Ok(img.clone()));
        if img.channels >= 1 && img.channels <= 4 && (img.depth == 8 || img.depth == 16) {
            let mut buf = Vec::new();
            let save_result = save_to_buffer(
                &mut buf,
                Some(&img),
                DEFAULT,
                Deflate_Level::Default,
                Filter_Strategy::Adaptive,
                Save_Options::default(),
            );
            match save_result {
                Ok(()) => {}
                Err(err) => panic!("{} case {} save failed: {:?}", name, ci, err),
            }
            let load_opts = DEFAULT.with(Options::do_not_expand_channels);
            match load_from_bytes(&buf, load_opts) {
                Ok(rt) => {
                    let rt_dims = [rt.width, rt.height, rt.channels, rt.depth];
                    assert!(
                        rt_dims == dims,
                        "{} case {} roundtrip dims {:?}",
                        name,
                        ci,
                        rt_dims
                    );
                    let rt_hash = crate::checksum::crc32(&rt.pixels, 0);
                    assert!(
                        rt_hash == hash,
                        "{} case {} roundtrip hash {:08x}",
                        name,
                        ci,
                        rt_hash
                    );
                    expect_stream_loads(name, &buf, load_opts, &Ok(rt));
                }
                Err(err) => panic!("{} case {} roundtrip load failed: {:?}", name, ci, err),
            }
        }
        ci += 1;
    }
}

#[test]
fn png_test_basic_fixtures() {
    let names = [
        "basn0g01", "basn0g02", "basn0g04", "basn0g08", "basn0g16", "basn2c08", "basn2c16",
        "basn3p01", "basn3p02", "basn3p04", "basn3p08", "basn4a08", "basn4a16", "basn6a08",
        "basn6a16",
    ];
    let hashes = [
        0x1d8b1934u32,
        0xcce2e274,
        0xe6edc27d,
        0x7e0a8ab4,
        0xd6ae7df7,
        0x7855b9bf,
        0x8ec6de79,
        0x31ec284b,
        0x279a463a,
        0x3a9e038e,
        0xff6e2940,
        0x905d5b60,
        0x3000e35c,
        0xa74df32c,
        0x087be531,
    ];
    let alpha_hashes = [
        0x0da28714u32,
        0x2e3fe285,
        0x8d0f641b,
        0xc395683c,
        0xa9dab1bf,
        0x2fb54036,
        0x0a7ebae6,
        0x4d8431a4,
        0xe4dbb6bc,
        0x671f880f,
        0x39528682,
        0,
        0,
        0,
        0,
    ];
    let premul_hashes = [
        0u32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xfdb1b3f5, 0x90e1c25c, 0xb585bf58, 0x992892fe,
    ];
    let mut i = 0usize;
    while i < names.len() {
        let depths = [8i32, 8, 8, 8, 16, 8, 16, 8, 8, 8, 8, 8, 16, 8, 16];
        let channels = if i < 11 { 3 } else { 4 };
        let default_case = Png_Case {
            options: DEFAULT,
            dims: [32, 32, channels, depths[i]],
            hash: hashes[i],
        };
        if i >= 11 {
            let second = Png_Case {
                options: PREMUL_DROP,
                dims: [32, 32, 3, depths[i]],
                hash: premul_hashes[i],
            };
            run_png_fixture(names[i], &[default_case, second]);
        } else {
            let second = Png_Case {
                options: ALPHA_ADD,
                dims: [32, 32, 4, depths[i]],
                hash: alpha_hashes[i],
            };
            run_png_fixture(names[i], &[default_case, second]);
        }
        i += 1;
    }
    run_png_fixture(
        "logo-slim",
        &[Png_Case {
            options: DEFAULT,
            dims: [500, 260, 4, 8],
            hash: 0x3e754e4e,
        }],
    );
    return;
}

#[test]
fn png_test_interlaced_fixtures() {
    let names = [
        "basi0g08", "basi0g16", "basi2c08", "basi2c16", "basi3p08", "basi4a08", "basi4a16",
        "basi6a08", "basi6a16",
    ];
    let hashes = [
        0x7e0a8ab4u32,
        0xd6ae7df7,
        0x7855b9bf,
        0x8ec6de79,
        0xff6e2940,
        0x905d5b60,
        0x3000e35c,
        0xa74df32c,
        0x087be531,
    ];
    let alpha_hashes = [
        0xc395683cu32,
        0xa9dab1bf,
        0x2fb54036,
        0x0a7ebae6,
        0x39528682,
        0,
        0,
        0,
        0,
    ];
    let premul_hashes = [
        0u32, 0, 0, 0, 0, 0xfdb1b3f5, 0x90e1c25c, 0xb585bf58, 0x992892fe,
    ];
    let mut i = 0usize;
    while i < names.len() {
        let depths = [8i32, 16, 8, 16, 8, 8, 16, 8, 16];
        let channels = if i < 5 { 3 } else { 4 };
        let default_case = Png_Case {
            options: DEFAULT,
            dims: [32, 32, channels, depths[i]],
            hash: hashes[i],
        };
        if i >= 5 {
            let second = Png_Case {
                options: PREMUL_DROP,
                dims: [32, 32, 3, depths[i]],
                hash: premul_hashes[i],
            };
            run_png_fixture(names[i], &[default_case, second]);
        } else {
            let second = Png_Case {
                options: ALPHA_ADD,
                dims: [32, 32, 4, depths[i]],
                hash: alpha_hashes[i],
            };
            run_png_fixture(names[i], &[default_case, second]);
        }
        i += 1;
    }
    return;
}

#[test]
fn png_options_composition() {
    let rgb_src = png_save_test_image(4, 3, 3, 8);
    let rgba_src = png_save_test_image(4, 3, 4, 8);
    let mut png_rgba = Vec::new();
    match save_to_buffer(
        &mut png_rgba,
        Some(&rgba_src),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("rgba save {:?}", err),
    }
    let mut png_rgb = Vec::new();
    match save_to_buffer(
        &mut png_rgb,
        Some(&rgb_src),
        DEFAULT,
        Deflate_Level::Default,
        Filter_Strategy::Adaptive,
        Save_Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("rgb save {:?}", err),
    }
    let both = DEFAULT
        .with(Options::alpha_add_if_missing)
        .with(Options::alpha_drop_if_present);
    match load_from_bytes(&png_rgba, both) {
        Err(err) => assert!(
            err == Error::Incompatible_Options,
            "incompatible opts {:?}",
            err
        ),
        Ok(_) => panic!("incompatible options accepted"),
    }
    match load_from_bytes(&png_rgba, DEFAULT) {
        Ok(img) => {
            assert!(img.metadata.is_none(), "default metadata should be none");
            assert!(!img.pixels.is_empty(), "default pixels");
            assert!(img.channels == 4, "default channels");
        }
        Err(err) => panic!("default load {:?}", err),
    }
    match load_from_bytes(&png_rgba, DEFAULT.with(Options::return_header)) {
        Ok(img) => {
            assert!(img.metadata.is_some(), "header metadata");
            assert!(!img.pixels.is_empty(), "header pixels");
        }
        Err(err) => panic!("header load {:?}", err),
    }
    match load_from_bytes(
        &png_rgba,
        DEFAULT
            .with(Options::return_header)
            .with(Options::do_not_decompress_image),
    ) {
        Ok(img) => {
            assert!(img.metadata.is_some(), "header only metadata");
            assert!(img.pixels.is_empty(), "header only pixels");
        }
        Err(err) => panic!("header only load {:?}", err),
    }
    match load_from_bytes(&png_rgba, DEFAULT.with(Options::info)) {
        Ok(img) => {
            assert!(img.metadata.is_some(), "info metadata");
            assert!(img.pixels.is_empty(), "info pixels");
        }
        Err(err) => panic!("info load {:?}", err),
    }
    match load_from_bytes(&png_rgba, DEFAULT.with(Options::do_not_decompress_image)) {
        Ok(img) => {
            assert!(img.metadata.is_none(), "no decomp metadata");
            assert!(img.pixels.is_empty(), "no decomp pixels");
        }
        Err(err) => panic!("no decomp load {:?}", err),
    }
    match load_from_bytes(&png_rgba, DEFAULT.with(Options::alpha_add_if_missing)) {
        Ok(img) => assert!(img.channels == 4, "alpha add"),
        Err(err) => panic!("alpha add {:?}", err),
    }
    match load_from_bytes(&png_rgba, DEFAULT.with(Options::alpha_drop_if_present)) {
        Ok(img) => assert!(img.channels == 3, "alpha drop"),
        Err(err) => panic!("alpha drop {:?}", err),
    }
    match load_from_bytes(&png_rgba, DEFAULT.with(Options::alpha_premultiply)) {
        Ok(img) => assert!(img.channels == 4, "premul"),
        Err(err) => panic!("premul {:?}", err),
    }
    match load_from_bytes(&png_rgba, PREMUL_DROP) {
        Ok(img) => assert!(img.channels == 3, "premul+drop"),
        Err(err) => panic!("premul+drop {:?}", err),
    }
    match load_from_bytes(&png_rgb, DEFAULT.with(Options::alpha_add_if_missing)) {
        Ok(img) => assert!(img.channels == 4, "rgb alpha add"),
        Err(err) => panic!("rgb alpha add {:?}", err),
    }
    match load_from_bytes(&png_rgb, DEFAULT.with(Options::alpha_drop_if_present)) {
        Ok(img) => assert!(img.channels == 3, "rgb alpha drop"),
        Err(err) => panic!("rgb alpha drop {:?}", err),
    }
    let ga_png_raw: &[u8] = &[0, 200, 128, 100, 255];
    let ga_png = png_test_build_fixture_simple(2, 1, 8, 4, 0, ga_png_raw, &[]);
    let ga_opts = DEFAULT
        .with(Options::do_not_expand_grayscale)
        .with(Options::alpha_premultiply)
        .with(Options::alpha_drop_if_present);
    match load_from_bytes(&ga_png, ga_opts) {
        Ok(img) => {
            assert!(img.channels == 1, "ga drop channels");
            let expected = [crate::image::blend_single_u8(200, 128, 0), 100];
            assert!(img.pixels == expected, "ga drop pixels {:?}", img.pixels);
        }
        Err(err) => panic!("ga drop load {:?}", err),
    }
    return;
}
