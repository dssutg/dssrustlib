//!

use crate::image_base::blend_single_channel_u8;
use crate::*;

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

fn qoi_header(width: u32, height: u32, channels: u8, color_space: u8) -> Vec<u8> {
    let mut data = Vec::with_capacity(14);
    data.push(b'q');
    data.push(b'o');
    data.push(b'i');
    data.push(b'f');
    let w = width.to_be_bytes();
    let h = height.to_be_bytes();
    data.push(w[0]);
    data.push(w[1]);
    data.push(w[2]);
    data.push(w[3]);
    data.push(h[0]);
    data.push(h[1]);
    data.push(h[2]);
    data.push(h[3]);
    data.push(channels);
    data.push(color_space);
    return data;
}

#[test]
fn qoi_roundtrip_and_format() {
    let rgb = make_test_image(7, 5, 3);
    let mut saved = Vec::new();
    match save_to_buffer(&mut saved, &rgb, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("rgb save failed: {:?}", err);
        }
    }
    assert!(&saved[0..4] == b"qoif", "bad magic {:?}", &saved[0..4]);
    assert!(
        saved[4] == 0 && saved[5] == 0 && saved[6] == 0 && saved[7] == 7,
        "bad width bytes"
    );
    assert!(
        saved[8] == 0 && saved[9] == 0 && saved[10] == 0 && saved[11] == 5,
        "bad height bytes"
    );
    assert!(saved[12] == 3, "got channels {}", saved[12]);
    assert!(saved[13] == 0, "got color space {}", saved[13]);
    let trailer = &saved[saved.len() - 8..];
    assert!(
        trailer == &[0, 0, 0, 0, 0, 0, 0, 1],
        "bad trailer {:?}",
        trailer
    );
    let loaded = match load_from_bytes(&saved, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("rgb load failed: {:?}", err);
        }
    };
    assert!(loaded.width == 7 && loaded.height == 5, "wrong dims");
    assert!(
        loaded.channels == 3 && loaded.depth == 8,
        "wrong channels/depth"
    );
    assert!(
        loaded.which == image_base::Which_File_Type::QOI,
        "wrong which"
    );
    assert!(loaded.pixels == rgb.pixels, "rgb roundtrip pixels differ");

    let mut rgba = make_test_image(9, 4, 4);
    for i in 0..(rgba.width * rgba.height) as usize {
        rgba.pixels[i * 4 + 3] = (i * 37 + 11) as u8;
    }
    let mut saved_rgba = Vec::new();
    match save_to_buffer(&mut saved_rgba, &rgba, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("rgba save failed: {:?}", err);
        }
    }
    let loaded_rgba = match load_from_bytes(&saved_rgba, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("rgba load failed: {:?}", err);
        }
    };
    assert!(
        loaded_rgba.channels == 4,
        "got channels {}",
        loaded_rgba.channels
    );
    assert!(
        loaded_rgba.pixels == rgba.pixels,
        "rgba roundtrip pixels differ"
    );

    let mut linear = Vec::new();
    let linear_opts = Options {
        qoi_all_channels_linear: true,
        ..Options::default()
    };
    match save_to_buffer(&mut linear, &rgb, linear_opts) {
        Ok(()) => {}
        Err(err) => {
            panic!("linear save failed: {:?}", err);
        }
    }
    assert!(linear[13] == 1, "got linear color space {}", linear[13]);

    let mut run_image = Image {
        width: 4,
        height: 2,
        channels: 3,
        depth: 8,
        pixels: vec![
            10, 20, 30, 10, 20, 30, 11, 21, 31, 10, 20, 30, 50, 60, 70, 50, 60, 70, 50, 60, 70, 50,
            60, 70,
        ],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    let mut run_saved = Vec::new();
    match save_to_buffer(&mut run_saved, &run_image, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("run save failed: {:?}", err);
        }
    }
    let run_loaded = match load_from_bytes(&run_saved, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("run load failed: {:?}", err);
        }
    };
    assert!(
        run_loaded.pixels == run_image.pixels,
        "run roundtrip differ"
    );
    destroy(&mut run_image);
    assert!(run_image.pixels.is_empty(), "destroy must clear pixels");
    return;
}

#[test]
fn qoi_options_matrix_and_premultiply() {
    let rgb = make_test_image(4, 3, 3);
    let rgba = make_test_image(4, 3, 4);
    let mut qoi_rgb = Vec::new();
    let mut qoi_rgba = Vec::new();
    assert!(
        save_to_buffer(&mut qoi_rgb, &rgb, Options::default()) == Ok(()),
        "rgb save"
    );
    assert!(
        save_to_buffer(&mut qoi_rgba, &rgba, Options::default()) == Ok(()),
        "rgba save"
    );

    let incompatible = Options {
        alpha_add_if_missing: true,
        alpha_drop_if_present: true,
        ..Options::default()
    };
    assert!(
        load_from_bytes(&qoi_rgb, incompatible) == Err(Error::Incompatible_Options),
        "incompatible options must fail"
    );

    let def = match load_from_bytes(&qoi_rgb, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("default load failed: {:?}", err);
        }
    };
    assert!(
        def.metadata == Image_Metadata::None,
        "default metadata must be none"
    );
    assert!(def.pixels.len() > 0, "default must decode pixels");
    assert!(def.channels == 3, "default channels {}", def.channels);

    let hdr = match load_from_bytes(
        &qoi_rgb,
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
    assert!(hdr.pixels.len() > 0, "header load must decode pixels");

    let hdr_only = match load_from_bytes(
        &qoi_rgb,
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
        hdr_only.metadata != Image_Metadata::None,
        "header-only metadata missing"
    );
    assert!(hdr_only.pixels.is_empty(), "header-only must not decode");
    match &hdr_only.metadata {
        Image_Metadata::QOI(info) => {
            assert!(
                info.header.width == 4 && info.header.height == 3,
                "header dims"
            );
        }
        _ => {
            panic!("expected QOI metadata");
        }
    }

    let info = match load_from_bytes(
        &qoi_rgb,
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
        &qoi_rgb,
        Options {
            do_not_decompress_image: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("no-decompress load failed: {:?}", err);
        }
    };
    assert!(
        nodec.metadata == Image_Metadata::None,
        "nodec metadata must be none"
    );
    assert!(nodec.pixels.is_empty(), "nodec must not decode");

    let add = match load_from_bytes(
        &qoi_rgb,
        Options {
            alpha_add_if_missing: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("alpha-add load failed: {:?}", err);
        }
    };
    assert!(add.channels == 4, "alpha-add channels {}", add.channels);
    let drop_src = match load_from_bytes(
        &qoi_rgba,
        Options {
            alpha_drop_if_present: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("alpha-drop load failed: {:?}", err);
        }
    };
    assert!(
        drop_src.channels == 3,
        "alpha-drop channels {}",
        drop_src.channels
    );

    let premul = match load_from_bytes(
        &qoi_rgba,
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
    let pixel_count = (rgba.width * rgba.height) as usize;
    let mut i = 0usize;
    while i < pixel_count {
        let a = rgba.pixels[4 * i + 3];
        let mut c = 0usize;
        while c < 3 {
            let want = blend_single_channel_u8(rgba.pixels[4 * i + c], a, 0);
            assert!(
                premul.pixels[4 * i + c] == want,
                "pixel {} channel {} got {}, want {}",
                i,
                c,
                premul.pixels[4 * i + c],
                want
            );
            c += 1;
        }
        assert!(premul.pixels[4 * i + 3] == a, "alpha changed");
        i += 1;
    }

    let premul_drop = match load_from_bytes(
        &qoi_rgba,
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
    assert!(
        premul_drop.pixels.len() == pixel_count * 3,
        "premul drop length"
    );
    match load_from_bytes(
        &qoi_rgba,
        Options {
            alpha_add_if_missing: true,
            ..Options::default()
        },
    ) {
        Ok(_) => {}
        Err(err) => {
            panic!("rgba alpha add must succeed: {:?}", err);
        }
    }
    match load_from_bytes(
        &qoi_rgb,
        Options {
            alpha_drop_if_present: true,
            ..Options::default()
        },
    ) {
        Ok(_) => {}
        Err(err) => {
            panic!("rgb alpha drop must succeed: {:?}", err);
        }
    }
    return;
}

#[test]
fn qoi_hostile_and_malformed() {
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
    assert!(
        save_to_buffer(&mut out, &bad, Options::default()) == Err(Error::Invalid_Input_Image),
        "bad dimensions must fail save"
    );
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
    assert!(
        save_to_buffer(&mut out, &wrapping, Options::default()) != Ok(()),
        "wrapping dimensions must fail save"
    );
    let oversized = qoi_header(0x10000, 0x10000, 4, 0);
    assert!(
        load_from_bytes(&oversized, Options::default()) == Err(Error::Image_Dimensions_Too_Large),
        "oversized header must fail"
    );
    let mut bad_magic = qoi_header(1, 1, 4, 0);
    bad_magic[0] = b'X';
    assert!(
        load_from_bytes(&bad_magic, Options::default()) == Err(Error::Invalid_Signature),
        "bad magic must fail"
    );
    let bad_channels = qoi_header(1, 1, 2, 0);
    assert!(
        load_from_bytes(&bad_channels, Options::default())
            == Err(Error::Invalid_Number_Of_Channels),
        "bad channels must fail"
    );
    let bad_space = qoi_header(1, 1, 4, 2);
    assert!(
        load_from_bytes(&bad_space, Options::default()) == Err(Error::Invalid_Color_Space),
        "bad color space must fail"
    );
    let zero_dims = qoi_header(0, 1, 4, 0);
    assert!(
        load_from_bytes(&zero_dims, Options::default()) == Err(Error::Invalid_Image_Dimensions),
        "zero dimensions must fail"
    );
    let mut good = Vec::new();
    let img = make_test_image(2, 2, 4);
    match save_to_buffer(&mut good, &img, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("save failed: {:?}", err);
        }
    }
    let no_trailer = &good[0..good.len() - 1];
    assert!(
        load_from_bytes(no_trailer, Options::default()) == Err(Error::Missing_Or_Corrupt_Trailer),
        "missing trailer must fail"
    );
    let mut corrupt_trailer = good.clone();
    let last = corrupt_trailer.len() - 1;
    corrupt_trailer[last] = 2;
    assert!(
        load_from_bytes(&corrupt_trailer, Options::default())
            == Err(Error::Missing_Or_Corrupt_Trailer),
        "corrupt trailer must fail"
    );
    let mut corrupt_run = qoi_header(1, 1, 4, 0);
    corrupt_run.push(0xfd);
    corrupt_run.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1]);
    assert!(
        load_from_bytes(&corrupt_run, Options::default()) == Err(Error::Corrupt),
        "overlong run must fail"
    );
    return;
}

#[test]
fn qoi_hash_and_context() {
    let pixel = RGBA_Pixel {
        r: 10,
        g: 20,
        b: 30,
        a: 40,
    };
    let hash = qoi_hash(pixel) as u16;
    let want = ((10u16 * 3) + (20u16 * 5) + (30u16 * 7) + (40u16 * 11)) & 63;
    assert!(hash == want, "hash got {}, want {}", hash, want);
    let img = make_test_image(3, 2, 4);
    let mut saved = Vec::new();
    match save_to_buffer(&mut saved, &img, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("save failed: {:?}", err);
        }
    }
    let mut stream = Vec::new();
    stream.extend_from_slice(&saved);
    stream.push(0xab);
    stream.push(0xcd);
    let mut ctx = init_context_from_slice(&stream);
    let loaded = match load_from_context(&mut ctx, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("context load failed: {:?}", err);
        }
    };
    assert!(loaded.pixels == img.pixels, "context pixels differ");
    assert!(
        ctx.window.len() == 2,
        "context window len {}",
        ctx.window.len()
    );
    assert!(ctx.offset == saved.len(), "context offset {}", ctx.offset);
    return;
}
