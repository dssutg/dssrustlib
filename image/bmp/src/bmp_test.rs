//! Allocator hook tests are omitted.

use crate::*;
use crate::{parse_header_bytes, serialize_header, write_u16_le, write_u32_le};

fn make_test_image(width: usize, height: usize, channels: usize) -> Image {
    let mut img = Image {
        width: width as isize,
        height: height as isize,
        channels: channels as isize,
        depth: 8,
        pixels: vec![0u8; width * height * channels],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    let mut seed: u32 = 0x9e3779b9;
    let mut y = 0usize;
    while y < height {
        let mut x = 0usize;
        while x < width {
            let mut c = 0usize;
            while c < channels {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let base = (x * 7 + y * 13 + c * 61 + ((x * y) >> 2)) as u32;
                let v = base.wrapping_add(seed >> 29);
                img.pixels[(y * width + x) * channels + c] = v as u8;
                c += 1;
            }
            x += 1;
        }
        y += 1;
    }
    return img;
}

fn bmp_header_prefix(header: &BMP_Header, length: usize) -> Vec<u8> {
    let bytes = serialize_header(header);
    let mut out = Vec::with_capacity(length);
    out.extend_from_slice(&bytes[0..length]);
    return out;
}

fn header_of(data: &[u8]) -> BMP_Header {
    let mut buffer = [0u8; 138];
    let copy_len = if data.len() < 138 { data.len() } else { 138 };
    buffer[0..copy_len].copy_from_slice(&data[0..copy_len]);
    return parse_header_bytes(&buffer);
}

fn make_test_bmp_rle8() -> Vec<u8> {
    let mut out = Vec::new();
    let palette = [
        RGBA_Pixel {
            r: 30,
            g: 20,
            b: 10,
            a: 0,
        },
        RGBA_Pixel {
            r: 60,
            g: 50,
            b: 40,
            a: 0,
        },
        RGBA_Pixel {
            r: 90,
            g: 80,
            b: 70,
            a: 0,
        },
        RGBA_Pixel {
            r: 120,
            g: 110,
            b: 100,
            a: 0,
        },
    ];
    let rle = [2u8, 1, 0, 2, 1, 1, 1, 2, 0, 1];
    let pixel_offset = (14 + 40 + palette.len() * 4) as u32;
    let mut header = BMP_Header::default();
    header.magic = BMP_Magic::Bitmap;
    header.size = pixel_offset + rle.len() as u32;
    header.pixel_offset = pixel_offset;
    header.info_size = BMP_Version::V3;
    header.width = 4;
    header.height = 2;
    header.planes = 1;
    header.bpp = 8;
    header.compression = BMP_Compression::RLE8;
    header.image_size = rle.len() as u32;
    header.colors_used = 4;
    out.extend_from_slice(&bmp_header_prefix(&header, 54));
    for c in &palette {
        out.push(c.r);
        out.push(c.g);
        out.push(c.b);
        out.push(c.a);
    }
    out.extend_from_slice(&rle);
    return out;
}

fn make_test_bmp_indexed8(top_down: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let palette = [
        RGBA_Pixel {
            r: 30,
            g: 20,
            b: 10,
            a: 0,
        },
        RGBA_Pixel {
            r: 60,
            g: 50,
            b: 40,
            a: 0,
        },
        RGBA_Pixel {
            r: 90,
            g: 80,
            b: 70,
            a: 0,
        },
    ];
    let rows = [0u8, 1, 2, 0, 2, 0, 1, 0];
    let pixel_offset = (14 + 40 + palette.len() * 4) as u32;
    let mut header = BMP_Header::default();
    header.magic = BMP_Magic::Bitmap;
    header.size = pixel_offset + rows.len() as u32;
    header.pixel_offset = pixel_offset;
    header.info_size = BMP_Version::V3;
    header.width = 3;
    header.height = if top_down { -2 } else { 2 };
    header.planes = 1;
    header.bpp = 8;
    header.compression = BMP_Compression::RGB;
    header.image_size = rows.len() as u32;
    header.colors_used = 3;
    out.extend_from_slice(&bmp_header_prefix(&header, 54));
    for c in &palette {
        out.push(c.r);
        out.push(c.g);
        out.push(c.b);
        out.push(c.a);
    }
    out.extend_from_slice(&rows);
    return out;
}

#[test]
fn bmp_options_grayscale_and_indexed_composition() {
    let top_downs = [false, true];
    for top_down in &top_downs {
        let data = make_test_bmp_indexed8(*top_down);
        let img = match load_from_bytes(
            &data,
            Options {
                do_not_expand_indexed: true,
                ..Options::default()
            },
        ) {
            Ok(value) => value,
            Err(err) => {
                panic!("indexed8 top_down={}: {:?}", top_down, err);
            }
        };
        assert!(img.channels == 1, "got channels {}", img.channels);
        let want = if *top_down {
            vec![0u8, 1, 2, 2, 0, 1]
        } else {
            vec![2u8, 0, 1, 0, 1, 2]
        };
        assert!(
            img.pixels == want,
            "top_down={} got {:?}",
            top_down,
            img.pixels
        );
    }
    let rle = make_test_bmp_rle8();
    let rle_img = match load_from_bytes(
        &rle,
        Options {
            do_not_expand_indexed: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("rle8 indexed load failed: {:?}", err);
        }
    };
    assert!(rle_img.channels == 1, "got channels {}", rle_img.channels);
    assert!(
        rle_img.pixels == vec![0u8, 0, 0, 2, 1, 1, 0, 0],
        "rle indexed got {:?}",
        rle_img.pixels
    );
    return;
}

#[test]
fn bmp_options_matrix_and_roundtrip() {
    let rgb = make_test_image(4, 3, 3);
    let rgba = make_test_image(4, 3, 4);
    let mut rgb_data = Vec::new();
    let mut rgba_data = Vec::new();
    assert!(
        save_to_buffer(&mut rgb_data, &rgb, Options::default()) == Ok(()),
        "rgb save"
    );
    assert!(
        save_to_buffer(&mut rgba_data, &rgba, Options::default()) == Ok(()),
        "rgba save"
    );

    let header_rgb = header_of(&rgb_data);
    assert!(header_rgb.magic == BMP_Magic::Bitmap, "magic");
    assert!(header_rgb.info_size == BMP_Version::V3, "V3 header");
    assert!(
        header_rgb.pixel_offset == 54,
        "rgb pixel offset {}",
        header_rgb.pixel_offset
    );
    assert!(header_rgb.bpp == 24, "rgb bpp {}", header_rgb.bpp);
    assert!(
        header_rgb.compression == BMP_Compression::RGB,
        "rgb compression"
    );
    assert!(header_rgb.size as usize == rgb_data.len(), "rgb file size");

    let header_rgba = header_of(&rgba_data);
    assert!(header_rgba.info_size == BMP_Version::V4, "V4 header");
    assert!(
        header_rgba.pixel_offset == 122,
        "rgba pixel offset {}",
        header_rgba.pixel_offset
    );
    assert!(header_rgba.bpp == 32, "rgba bpp {}", header_rgba.bpp);
    assert!(
        header_rgba.compression == BMP_Compression::Bit_Fields,
        "rgba compression"
    );
    assert!(
        header_rgba.masks == [0x00FF0000, 0x0000FF00, 0x000000FF, 0xFF000000],
        "rgba masks {:?}",
        header_rgba.masks
    );
    assert!(
        header_rgba.colorspace == BMP_Logical_Color_Space::sRGB,
        "rgba colorspace"
    );

    let rgb_back = match load_from_bytes(&rgb_data, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("rgb load failed: {:?}", err);
        }
    };
    assert!(rgb_back.width == 4 && rgb_back.height == 3, "rgb dims");
    assert!(rgb_back.channels == 3, "rgb channels {}", rgb_back.channels);
    assert!(rgb_back.pixels == rgb.pixels, "rgb roundtrip pixels differ");

    let rgba_back = match load_from_bytes(&rgba_data, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("rgba load failed: {:?}", err);
        }
    };
    assert!(
        rgba_back.channels == 4,
        "rgba channels {}",
        rgba_back.channels
    );
    assert!(
        rgba_back.pixels == rgba.pixels,
        "rgba roundtrip pixels differ"
    );

    let incompatible = Options {
        alpha_add_if_missing: true,
        alpha_drop_if_present: true,
        ..Options::default()
    };
    match load_from_bytes(&rgb_data, incompatible) {
        Err(err) => {
            assert!(err == Error::Incompatible_Options, "got {:?}", err);
        }
        Ok(_) => {
            panic!("incompatible options must fail");
        }
    }
    let hdr = match load_from_bytes(
        &rgb_data,
        Options {
            return_header: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("header load failed: {:?}", err);
        }
    };
    assert!(
        hdr.metadata != Image_Metadata::None && hdr.pixels.len() > 0,
        "header metadata"
    );
    let hdr_only = match load_from_bytes(
        &rgb_data,
        Options {
            return_header: true,
            do_not_decompress_image: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("header-only load failed: {:?}", err);
        }
    };
    assert!(
        hdr_only.metadata != Image_Metadata::None && hdr_only.pixels.is_empty(),
        "header-only"
    );
    let info = match load_from_bytes(
        &rgb_data,
        Options {
            info: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("info load failed: {:?}", err);
        }
    };
    assert!(
        info.metadata != Image_Metadata::None && info.pixels.is_empty(),
        "info"
    );
    let nodec = match load_from_bytes(
        &rgb_data,
        Options {
            do_not_decompress_image: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("nodec load failed: {:?}", err);
        }
    };
    assert!(
        nodec.metadata == Image_Metadata::None && nodec.pixels.is_empty(),
        "nodec"
    );
    let add = match load_from_bytes(
        &rgb_data,
        Options {
            alpha_add_if_missing: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("alpha add failed: {:?}", err);
        }
    };
    assert!(add.channels == 4, "add channels {}", add.channels);
    let drop = match load_from_bytes(
        &rgba_data,
        Options {
            alpha_drop_if_present: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("alpha drop failed: {:?}", err);
        }
    };
    assert!(drop.channels == 3, "drop channels {}", drop.channels);
    let premul = match load_from_bytes(
        &rgba_data,
        Options {
            alpha_premultiply: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("premultiply load failed: {:?}", err);
        }
    };
    assert!(premul.channels == 4, "premul channels {}", premul.channels);
    let premul_drop = match load_from_bytes(
        &rgba_data,
        Options {
            alpha_premultiply: true,
            alpha_drop_if_present: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("premul drop load failed: {:?}", err);
        }
    };
    assert!(
        premul_drop.channels == 3,
        "premul drop channels {}",
        premul_drop.channels
    );
    return;
}

#[test]
fn bmp_fixture_variants() {
    let rows = make_test_bmp_indexed8(false);
    let indexed_color = match load_from_bytes(&rows, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("indexed color load failed: {:?}", err);
        }
    };
    assert!(indexed_color.channels == 3, "indexed channels");
    assert!(
        indexed_color.pixels[0..3] == [70, 80, 90],
        "indexed palette swap got {:?}",
        &indexed_color.pixels[0..3]
    );

    let mut rgb16 = Vec::new();
    let mut header = BMP_Header::default();
    header.magic = BMP_Magic::Bitmap;
    header.size = 54 + 4;
    header.pixel_offset = 54;
    header.info_size = BMP_Version::V3;
    header.width = 2;
    header.height = 1;
    header.planes = 1;
    header.bpp = 16;
    header.compression = BMP_Compression::RGB;
    rgb16.extend_from_slice(&bmp_header_prefix(&header, 54));
    rgb16.extend_from_slice(&[0x00, 0x7C, 0x00, 0x00]);
    let rgb16_img = match load_from_bytes(&rgb16, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("rgb16 load failed: {:?}", err);
        }
    };
    assert!(rgb16_img.channels == 3, "rgb16 channels");
    assert!(
        rgb16_img.pixels[0..6] == [255, 0, 0, 0, 0, 0],
        "rgb16 pixels {:?}",
        rgb16_img.pixels
    );

    let mut rgb24 = Vec::new();
    let mut rgb24_header = BMP_Header::default();
    rgb24_header.magic = BMP_Magic::Bitmap;
    rgb24_header.size = 54 + 8;
    rgb24_header.pixel_offset = 54;
    rgb24_header.info_size = BMP_Version::V3;
    rgb24_header.width = 2;
    rgb24_header.height = 1;
    rgb24_header.planes = 1;
    rgb24_header.bpp = 24;
    rgb24_header.compression = BMP_Compression::RGB;
    rgb24.extend_from_slice(&bmp_header_prefix(&rgb24_header, 54));
    rgb24.extend_from_slice(&[1, 2, 3, 4, 5, 6, 0, 0]);
    let rgb24_img = match load_from_bytes(&rgb24, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("rgb24 load failed: {:?}", err);
        }
    };
    assert!(
        rgb24_img.pixels == vec![3, 2, 1, 6, 5, 4],
        "rgb24 pixels {:?}",
        rgb24_img.pixels
    );

    let mut bitfields = Vec::new();
    let mut bf_header = BMP_Header::default();
    bf_header.magic = BMP_Magic::Bitmap;
    bf_header.size = 54 + 12 + 4;
    bf_header.pixel_offset = 54 + 12;
    bf_header.info_size = BMP_Version::V3;
    bf_header.width = 1;
    bf_header.height = 1;
    bf_header.planes = 1;
    bf_header.bpp = 32;
    bf_header.compression = BMP_Compression::Bit_Fields;
    bitfields.extend_from_slice(&bmp_header_prefix(&bf_header, 54));
    bitfields.extend_from_slice(&0x00FF0000u32.to_le_bytes());
    bitfields.extend_from_slice(&0x0000FF00u32.to_le_bytes());
    bitfields.extend_from_slice(&0x000000FFu32.to_le_bytes());
    bitfields.extend_from_slice(&0x00112233u32.to_le_bytes());
    let bf_img = match load_from_bytes(&bitfields, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("bitfields load failed: {:?}", err);
        }
    };
    assert!(bf_img.channels == 3, "bf channels {}", bf_img.channels);
    assert!(
        bf_img.pixels == vec![0x11, 0x22, 0x33],
        "bf pixels {:?}",
        bf_img.pixels
    );

    let mut alpha_bf = Vec::new();
    let mut abf_header = BMP_Header::default();
    abf_header.magic = BMP_Magic::Bitmap;
    abf_header.size = 54 + 16 + 4;
    abf_header.pixel_offset = 54 + 16;
    abf_header.info_size = BMP_Version::V3;
    abf_header.width = 1;
    abf_header.height = 1;
    abf_header.planes = 1;
    abf_header.bpp = 32;
    abf_header.compression = BMP_Compression::Alpha_Bit_Fields;
    alpha_bf.extend_from_slice(&bmp_header_prefix(&abf_header, 54));
    alpha_bf.extend_from_slice(&0x00FF0000u32.to_le_bytes());
    alpha_bf.extend_from_slice(&0x0000FF00u32.to_le_bytes());
    alpha_bf.extend_from_slice(&0x000000FFu32.to_le_bytes());
    alpha_bf.extend_from_slice(&0xFF000000u32.to_le_bytes());
    alpha_bf.extend_from_slice(&0x80112233u32.to_le_bytes());
    let abf_img = match load_from_bytes(&alpha_bf, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("alpha bitfields load failed: {:?}", err);
        }
    };
    assert!(abf_img.channels == 4, "abf channels {}", abf_img.channels);
    assert!(
        abf_img.pixels == vec![0x11, 0x22, 0x33, 0x80],
        "abf pixels {:?}",
        abf_img.pixels
    );

    let mut os2 = Vec::new();
    let mut os2_header = BMP_Header::default();
    os2_header.magic = BMP_Magic::Bitmap;
    os2_header.size = 26 + 9 + 4;
    os2_header.pixel_offset = 26 + 9;
    os2_header.info_size = BMP_Version::OS2_v1;
    os2.extend_from_slice(&bmp_header_prefix(&os2_header, 18));
    let mut os2_body = [0u8; 8];
    os2_body[0..2].copy_from_slice(&2i16.to_le_bytes());
    os2_body[2..4].copy_from_slice(&1i16.to_le_bytes());
    os2_body[4..6].copy_from_slice(&1u16.to_le_bytes());
    os2_body[6..8].copy_from_slice(&8u16.to_le_bytes());
    os2.extend_from_slice(&os2_body);
    os2.extend_from_slice(&[10, 20, 30, 40, 50, 60, 70, 80, 90]);
    os2.extend_from_slice(&[0, 1, 0, 0]);
    let os2_img = match load_from_bytes(&os2, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("os2 load failed: {:?}", err);
        }
    };
    assert!(os2_img.width == 2 && os2_img.height == 1, "os2 dims");
    assert!(
        os2_img.pixels == vec![30, 20, 10, 60, 50, 40],
        "os2 pixels {:?}",
        os2_img.pixels
    );

    let mut rle4 = Vec::new();
    let mut rle4_header = BMP_Header::default();
    rle4_header.magic = BMP_Magic::Bitmap;
    rle4_header.size = 62 + 4;
    rle4_header.pixel_offset = 62;
    rle4_header.info_size = BMP_Version::V3;
    rle4_header.width = 4;
    rle4_header.height = 1;
    rle4_header.planes = 1;
    rle4_header.bpp = 4;
    rle4_header.compression = BMP_Compression::RLE4;
    rle4_header.image_size = 4;
    rle4_header.colors_used = 2;
    rle4.extend_from_slice(&bmp_header_prefix(&rle4_header, 54));
    rle4.extend_from_slice(&[10, 20, 30, 0, 40, 50, 60, 0]);
    rle4.extend_from_slice(&[4, 0x12, 0, 1]);
    let rle4_img = match load_from_bytes(
        &rle4,
        Options {
            do_not_expand_indexed: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("rle4 load failed: {:?}", err);
        }
    };
    assert!(rle4_img.channels == 1, "rle4 channels");
    assert!(
        rle4_img.pixels == vec![1, 2, 1, 2],
        "rle4 pixels {:?}",
        rle4_img.pixels
    );
    return;
}

#[test]
fn bmp_hostile_and_malformed() {
    let bad = Image {
        width: -2,
        height: -2,
        channels: 4,
        depth: 8,
        pixels: vec![0u8; 16],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    let mut out = Vec::new();
    match save_to_buffer(&mut out, &bad, Options::default()) {
        Err(err) => {
            assert!(err == Error::Invalid_Input_Image, "got {:?}", err);
        }
        Ok(()) => {
            panic!("bad dimensions must fail save");
        }
    }
    let wrapping = Image {
        width: (1isize << (8 * std::mem::size_of::<isize>() - 2)) + 1,
        height: 4,
        channels: 3,
        depth: 8,
        pixels: vec![0u8; 12],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    match save_to_buffer(&mut out, &wrapping, Options::default()) {
        Err(_) => {}
        Ok(()) => {
            panic!("wrapping dimensions must fail save");
        }
    }

    let mut min_header = BMP_Header::default();
    min_header.magic = BMP_Magic::Bitmap;
    min_header.size = 54;
    min_header.pixel_offset = 54;
    min_header.info_size = BMP_Version::V3;
    min_header.width = i32::MIN;
    min_header.height = 1;
    min_header.planes = 1;
    min_header.bpp = 24;
    min_header.compression = BMP_Compression::RGB;
    let min_bytes = bmp_header_prefix(&min_header, 54);
    match load_from_bytes(&min_bytes, Options::default()) {
        Err(err) => {
            assert!(err == Error::Image_Dimensions_Too_Large, "got {:?}", err);
        }
        Ok(_) => {
            panic!("i32::MIN width must fail");
        }
    }

    let mut underflow = make_test_bmp_rle8();
    write_u32_le(&mut underflow, 2, 10);
    match load_from_bytes(&underflow, Options::default()) {
        Err(err) => {
            assert!(err == Error::Corrupt, "got {:?}", err);
        }
        Ok(_) => {
            panic!("underflow file size must fail");
        }
    }

    let mut trunc_delta = Vec::new();
    let mut delta_header = BMP_Header::default();
    delta_header.magic = BMP_Magic::Bitmap;
    delta_header.size = 54 + 4 + 2;
    delta_header.pixel_offset = 54 + 4;
    delta_header.info_size = BMP_Version::V3;
    delta_header.width = 2;
    delta_header.height = 2;
    delta_header.planes = 1;
    delta_header.bpp = 8;
    delta_header.compression = BMP_Compression::RLE8;
    delta_header.colors_used = 1;
    trunc_delta.extend_from_slice(&bmp_header_prefix(&delta_header, 54));
    trunc_delta.extend_from_slice(&[0, 0, 0, 0, 0, 2]);
    match load_from_bytes(&trunc_delta, Options::default()) {
        Err(err) => {
            assert!(err == Error::Corrupt, "got {:?}", err);
        }
        Ok(_) => {
            panic!("truncated delta must fail");
        }
    }

    let mut bad_magic = make_test_bmp_indexed8(false);
    bad_magic[0] = b'X';
    match load_from_bytes(&bad_magic, Options::default()) {
        Err(err) => {
            assert!(err == Error::Invalid_Signature, "bad magic got {:?}", err);
        }
        Ok(_) => {
            panic!("bad magic must fail");
        }
    }
    let mut os2_array = make_test_bmp_indexed8(false);
    os2_array[0] = b'B';
    os2_array[1] = b'A';
    match load_from_bytes(&os2_array, Options::default()) {
        Err(err) => {
            assert!(
                err == Error::Unsupported_OS2_File,
                "os2 magic got {:?}",
                err
            );
        }
        Ok(_) => {
            panic!("OS2 array must fail");
        }
    }
    let mut bad_version = make_test_bmp_indexed8(false);
    write_u32_le(&mut bad_version, 14, 200);
    match load_from_bytes(&bad_version, Options::default()) {
        Err(err) => {
            assert!(
                err == Error::Unsupported_BMP_Version,
                "version got {:?}",
                err
            );
        }
        Ok(_) => {
            panic!("unsupported version must fail");
        }
    }
    let mut bad_bpp = make_test_bmp_indexed8(false);
    write_u16_le(&mut bad_bpp, 28, 7);
    match load_from_bytes(&bad_bpp, Options::default()) {
        Err(err) => {
            assert!(err == Error::Unsupported_BPP, "bpp got {:?}", err);
        }
        Ok(_) => {
            panic!("unsupported bpp must fail");
        }
    }
    let mut bad_compression = make_test_bmp_indexed8(false);
    write_u32_le(&mut bad_compression, 30, BMP_Compression::PNG.0);
    match load_from_bytes(&bad_compression, Options::default()) {
        Err(err) => {
            assert!(
                err == Error::Unsupported_Compression,
                "compression got {:?}",
                err
            );
        }
        Ok(_) => {
            panic!("unsupported compression must fail");
        }
    }
    match load_from_bytes(&[b'B', b'M', 0, 0], Options::default()) {
        Err(err) => {
            assert!(err == Error::Short_Buffer, "short got {:?}", err);
        }
        Ok(_) => {
            panic!("short header must fail");
        }
    }

    let mut unhandled = Vec::new();
    let mut unhandled_header = BMP_Header::default();
    unhandled_header.magic = BMP_Magic::Bitmap;
    unhandled_header.size = 62 + 8;
    unhandled_header.pixel_offset = 62 + 8;
    unhandled_header.info_size = BMP_Version::ABBR_48;
    unhandled_header.width = 1;
    unhandled_header.height = 1;
    unhandled_header.planes = 1;
    unhandled_header.bpp = 16;
    unhandled_header.compression = BMP_Compression::Bit_Fields;
    unhandled.extend_from_slice(&bmp_header_prefix(&unhandled_header, 62));
    match load_from_bytes(&unhandled, Options::default()) {
        Err(err) => {
            assert!(err == Error::Bitfield_Version_Unhandled, "got {:?}", err);
        }
        Ok(_) => {
            panic!("unhandled bitfield version must fail");
        }
    }

    let mut sum_exceeds = Vec::new();
    let mut se_header = BMP_Header::default();
    se_header.magic = BMP_Magic::Bitmap;
    se_header.size = 122;
    se_header.pixel_offset = 122;
    se_header.info_size = BMP_Version::V4;
    se_header.width = 1;
    se_header.height = 1;
    se_header.planes = 1;
    se_header.bpp = 16;
    se_header.compression = BMP_Compression::Bit_Fields;
    se_header.masks = [31 << 27, 31 << 22, 31 << 17, 31 << 12];
    sum_exceeds.extend_from_slice(&bmp_header_prefix(&se_header, 122));
    match load_from_bytes(&sum_exceeds, Options::default()) {
        Err(err) => {
            assert!(err == Error::Bitfield_Sum_Exceeds_BPP, "got {:?}", err);
        }
        Ok(_) => {
            panic!("sum exceeds must fail");
        }
    }
    let mut overlapped = Vec::new();
    let mut ov_header = se_header;
    ov_header.bpp = 32;
    ov_header.masks = [0xFF, 0x0F, 0xF0, 0];
    overlapped.extend_from_slice(&bmp_header_prefix(&ov_header, 122));
    match load_from_bytes(&overlapped, Options::default()) {
        Err(err) => {
            assert!(err == Error::Bitfield_Overlapped, "got {:?}", err);
        }
        Ok(_) => {
            panic!("overlap must fail");
        }
    }
    return;
}
