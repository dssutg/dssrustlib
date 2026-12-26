//! Allocator-hook and OOM-sweep tests are omitted.

use crate::*;
use crate::{write_header, write_u16_le};

fn write_u32_le(bytes: &mut [u8], offset: usize, value: u32) {
    let data = value.to_le_bytes();
    bytes[offset] = data[0];
    bytes[offset + 1] = data[1];
    bytes[offset + 2] = data[2];
    bytes[offset + 3] = data[3];
    return;
}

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

fn make_test_tga_colormapped(color_map_depth: u8, rle: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let id = b"test-id";
    let header = TGA_Header {
        id_length: id.len() as u8,
        color_map_type: 1,
        data_type_code: if rle {
            TGA_Data_Type::Compressed_Color_Mapped
        } else {
            TGA_Data_Type::Uncompressed_Color_Mapped
        },
        color_map_origin: 0,
        color_map_length: 3,
        color_map_depth: color_map_depth,
        origin: [0, 0],
        dimensions: [2, 2],
        bits_per_pixel: 8,
        image_descriptor: 1 << 5,
    };
    out.resize(18, 0);
    write_header(&mut out[0..18], &header);
    out.extend_from_slice(id);
    if color_map_depth == 15 || color_map_depth == 16 {
        let c0: u16 = 31u16 << 10;
        let c1: u16 = 31u16 << 5;
        let c2: u16 = 31u16;
        let vals = [c0, c1, c2];
        for v in &vals {
            let b = v.to_le_bytes();
            out.push(b[0]);
            out.push(b[1]);
        }
    } else if color_map_depth == 24 {
        out.extend_from_slice(&[30, 20, 10, 60, 50, 40, 90, 80, 70]);
    } else if color_map_depth == 32 {
        out.extend_from_slice(&[30, 20, 10, 128, 60, 50, 40, 255, 90, 80, 70, 64]);
    }
    if rle {
        out.extend_from_slice(&[0x81, 0, 0x01, 1, 2]);
    } else {
        out.extend_from_slice(&[0, 0, 1, 2]);
    }
    return out;
}

fn make_test_tga_grayscale() -> Vec<u8> {
    let header = TGA_Header {
        data_type_code: TGA_Data_Type::Uncompressed_Black_White,
        dimensions: [2, 2],
        bits_per_pixel: 8,
        image_descriptor: 1 << 5,
        ..TGA_Header::default()
    };
    let mut out = vec![0u8; 18];
    write_header(&mut out[0..18], &header);
    out.extend_from_slice(&[10, 20, 30, 40]);
    return out;
}

#[test]
fn tga_options_grayscale_and_indexed_composition() {
    let gray_data = make_test_tga_grayscale();
    let expanded = match load_from_bytes(&gray_data, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("grayscale load failed: {:?}", err);
        }
    };
    assert!(expanded.channels == 3, "got channels {}", expanded.channels);
    assert!(
        expanded.pixels == vec![10, 10, 10, 20, 20, 20, 30, 30, 30, 40, 40, 40],
        "got pixels {:?}",
        expanded.pixels
    );

    let keep = match load_from_bytes(
        &gray_data,
        Options {
            do_not_expand_grayscale: true,
            alpha_add_if_missing: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("grayscale keep load failed: {:?}", err);
        }
    };
    assert!(keep.channels == 2, "got channels {}", keep.channels);
    assert!(
        keep.pixels == vec![10, 255, 20, 255, 30, 255, 40, 255],
        "got pixels {:?}",
        keep.pixels
    );

    let depths = [15u8, 16, 24, 32];
    for depth in &depths {
        let rle_values = [false, true];
        for rle in &rle_values {
            let data = make_test_tga_colormapped(*depth, *rle);
            let pal = match load_from_bytes(&data, Options::default()) {
                Ok(value) => value,
                Err(err) => {
                    panic!("tga pal depth={} rle={}: {:?}", depth, rle, err);
                }
            };
            let want_channels = if *depth == 32 { 4 } else { 3 };
            assert!(
                pal.channels == want_channels,
                "depth={} rle={} channels {}",
                depth,
                rle,
                pal.channels
            );
            if *depth == 32 {
                assert!(
                    pal.pixels[0..8] == [10, 20, 30, 128, 10, 20, 30, 128],
                    "got {:?}",
                    &pal.pixels[0..8]
                );
            } else if *depth == 24 {
                assert!(
                    pal.pixels[0..6] == [10, 20, 30, 10, 20, 30],
                    "got {:?}",
                    &pal.pixels[0..6]
                );
            } else {
                assert!(
                    pal.pixels[0..3] == [248, 0, 0],
                    "got {:?}",
                    &pal.pixels[0..3]
                );
            }
            let idx = match load_from_bytes(
                &data,
                Options {
                    do_not_expand_indexed: true,
                    ..Options::default()
                },
            ) {
                Ok(value) => value,
                Err(err) => {
                    panic!("tga idx depth={} rle={}: {:?}", depth, rle, err);
                }
            };
            assert!(idx.channels == 1, "got channels {}", idx.channels);
            assert!(
                idx.pixels == vec![0, 0, 1, 2],
                "depth={} rle={} got {:?}",
                depth,
                rle,
                idx.pixels
            );
        }
    }
    return;
}

#[test]
fn tga_options_matrix() {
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
    let def = match load_from_bytes(&rgb_data, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("default load failed: {:?}", err);
        }
    };
    assert!(
        def.metadata == Image_Metadata::None,
        "default metadata must be none"
    );
    assert!(def.pixels.len() > 0, "default must decode");
    assert!(def.channels == 3, "got channels {}", def.channels);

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
        hdr.metadata != Image_Metadata::None,
        "header metadata missing"
    );
    assert!(hdr.pixels.len() > 0, "header load must decode");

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
            panic!("header only failed: {:?}", err);
        }
    };
    assert!(
        hdr_only.metadata != Image_Metadata::None,
        "header only metadata missing"
    );
    assert!(hdr_only.pixels.is_empty(), "header only must not decode");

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
        info.metadata != Image_Metadata::None,
        "info metadata missing"
    );
    assert!(info.pixels.is_empty(), "info must not decode");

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
        nodec.metadata == Image_Metadata::None,
        "nodec metadata must be none"
    );
    assert!(nodec.pixels.is_empty(), "nodec must not decode");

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
    assert!(add.channels == 4, "got channels {}", add.channels);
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
    assert!(drop.channels == 3, "got channels {}", drop.channels);
    let premul = match load_from_bytes(
        &rgba_data,
        Options {
            alpha_premultiply: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("premultiply failed: {:?}", err);
        }
    };
    assert!(premul.channels == 4, "got channels {}", premul.channels);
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
            panic!("premul drop failed: {:?}", err);
        }
    };
    assert!(
        premul_drop.channels == 3,
        "got channels {}",
        premul_drop.channels
    );
    return;
}

#[test]
fn tga_roundtrip_and_footer() {
    let mut src = Image {
        width: 3,
        height: 2,
        channels: 3,
        depth: 8,
        pixels: vec![0u8; 18],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    let mut i = 0usize;
    while i < src.pixels.len() {
        src.pixels[i] = (i * 13) as u8;
        i += 1;
    }
    let mut saved = Vec::new();
    match save_to_buffer(&mut saved, &src, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("save failed: {:?}", err);
        }
    }
    let loaded = match load_from_bytes(&saved, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("load failed: {:?}", err);
        }
    };
    assert!(loaded.pixels == src.pixels, "roundtrip pixels differ");
    assert!(loaded.width == 3 && loaded.height == 2, "dims differ");

    let extension_offset = saved.len() as u32;
    let mut extension = TGA_Extension::default();
    extension.extension_size = 495;
    extension.author_name[0] = b'O';
    extension.author_name[1] = b'd';
    extension.author_name[2] = b'i';
    extension.author_name[3] = b'n';
    let extension_bytes = extension_to_bytes(&extension);
    saved.extend_from_slice(&extension_bytes);
    let footer = TGA_Footer {
        extension_area_offset: extension_offset,
        developer_directory_offset: 0,
        signature: *New_TGA_Signature,
    };
    let mut footer_bytes = [0u8; 26];
    write_u32_le(&mut footer_bytes, 0, footer.extension_area_offset);
    write_u32_le(&mut footer_bytes, 4, footer.developer_directory_offset);
    let mut f = 0usize;
    while f < 18 {
        footer_bytes[8 + f] = footer.signature[f];
        f += 1;
    }
    saved.extend_from_slice(&footer_bytes);

    let meta = match load_from_bytes(
        &saved,
        Options {
            return_metadata: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("metadata load failed: {:?}", err);
        }
    };
    assert!(meta.pixels == src.pixels, "metadata load pixels differ");
    match &meta.metadata {
        Image_Metadata::TGA(info) => {
            assert!(info.footer.is_some(), "footer missing");
            assert!(info.extension.is_some(), "extension missing");
            match info.extension {
                Some(ext) => {
                    assert!(&ext.author_name[0..4] == b"\x4fdin", "author differs");
                }
                None => {}
            }
        }
        _ => {
            panic!("expected TGA metadata");
        }
    }
    let no_meta = match load_from_bytes(&saved, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("plain load failed: {:?}", err);
        }
    };
    assert!(
        no_meta.metadata == Image_Metadata::None,
        "default metadata must be none"
    );

    let rgba = make_test_image(5, 3, 4);
    let mut rgba_data = Vec::new();
    match save_to_buffer(&mut rgba_data, &rgba, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("rgba save failed: {:?}", err);
        }
    }
    let rgba_loaded = match load_from_bytes(&rgba_data, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("rgba load failed: {:?}", err);
        }
    };
    assert!(
        rgba_loaded.channels == 4,
        "got channels {}",
        rgba_loaded.channels
    );
    assert!(rgba_loaded.pixels == rgba.pixels, "rgba pixels differ");
    return;
}

fn extension_to_bytes(ext: &TGA_Extension) -> Vec<u8> {
    let mut out = vec![0u8; 495];
    write_u16_le(&mut out, 0, ext.extension_size);
    let mut i = 0usize;
    while i < 41 {
        out[2 + i] = ext.author_name[i];
        i += 1;
    }
    i = 0;
    while i < 324 {
        out[43 + i] = ext.author_comments[i];
        i += 1;
    }
    write_u16_le(&mut out, 367, ext.datetime.month);
    write_u16_le(&mut out, 369, ext.datetime.day);
    write_u16_le(&mut out, 371, ext.datetime.year);
    write_u16_le(&mut out, 373, ext.datetime.hour);
    write_u16_le(&mut out, 375, ext.datetime.minute);
    write_u16_le(&mut out, 377, ext.datetime.second);
    i = 0;
    while i < 41 {
        out[379 + i] = ext.job_name[i];
        i += 1;
    }
    write_u16_le(&mut out, 420, ext.job_time.hour);
    write_u16_le(&mut out, 422, ext.job_time.minute);
    write_u16_le(&mut out, 424, ext.job_time.second);
    i = 0;
    while i < 41 {
        out[426 + i] = ext.software_id[i];
        i += 1;
    }
    write_u16_le(&mut out, 467, ext.software_version.number);
    out[469] = ext.software_version.letter;
    i = 0;
    while i < 4 {
        out[470 + i] = ext.key_color[i];
        i += 1;
    }
    write_u16_le(&mut out, 474, ext.aspect_ratio[0]);
    write_u16_le(&mut out, 476, ext.aspect_ratio[1]);
    write_u16_le(&mut out, 478, ext.gamma[0]);
    write_u16_le(&mut out, 480, ext.gamma[1]);
    write_u32_le(&mut out, 482, ext.color_correction_offset);
    write_u32_le(&mut out, 486, ext.postage_stamp_offset);
    write_u32_le(&mut out, 490, ext.scanline_offset);
    out[494] = ext.attributes.0;
    return out;
}

#[test]
fn tga_hostile_and_malformed() {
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
    let zero_header = TGA_Header {
        data_type_code: TGA_Data_Type::Uncompressed_RGB,
        dimensions: [0, 4],
        bits_per_pixel: 24,
        ..TGA_Header::default()
    };
    let mut zero_bytes = vec![0u8; 18];
    write_header(&mut zero_bytes[0..18], &zero_header);
    match load_from_bytes(&zero_bytes, Options::default()) {
        Err(err) => {
            assert!(err == Error::Invalid_Image_Dimensions, "got {:?}", err);
        }
        Ok(_) => {
            panic!("zero dimensions must fail");
        }
    }
    let mut oob = make_test_tga_colormapped(24, false);
    let last = oob.len() - 1;
    oob[last] = 200;
    match load_from_bytes(&oob, Options::default()) {
        Err(err) => {
            assert!(err == Error::Corrupt, "got {:?}", err);
        }
        Ok(_) => {
            panic!("out-of-range palette index must fail");
        }
    }
    let mut short_header = vec![0u8; 10];
    short_header[2] = 2;
    match load_from_bytes(&short_header, Options::default()) {
        Err(err) => {
            assert!(err == Error::Short_Buffer, "got {:?}", err);
        }
        Ok(_) => {
            panic!("short header must fail");
        }
    }
    let mut interleaved = make_test_tga_grayscale();
    interleaved[17] |= 1 << 6;
    match load_from_bytes(&interleaved, Options::default()) {
        Err(err) => {
            assert!(err == Error::Unsupported_Format, "got {:?}", err);
        }
        Ok(_) => {
            panic!("interleaved must fail");
        }
    }
    return;
}

#[test]
fn tga_context_roundtrip() {
    let src = make_test_image(3, 2, 4);
    let mut saved = Vec::new();
    match save_to_buffer(&mut saved, &src, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("save failed: {:?}", err);
        }
    }
    let mut stream = Vec::new();
    stream.extend_from_slice(&saved);
    stream.extend_from_slice(&[0xaa, 0xbb]);
    let mut ctx = init_context_from_slice(&stream);
    let loaded = match load_from_context(&mut ctx, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("context load failed: {:?}", err);
        }
    };
    assert!(loaded.pixels == src.pixels, "context pixels differ");
    assert!(
        ctx.window.len() == 2,
        "context window len {}",
        ctx.window.len()
    );
    return;
}
