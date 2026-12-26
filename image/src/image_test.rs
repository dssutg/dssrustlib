//! Pixel-view tests check values rather than pointer identity because the safe Rust views return owned vectors.

use crate::*;

fn make_test_image(width: usize, height: usize, channels: usize, depth: isize) -> Image {
    let mut img = Image {
        width: width as isize,
        height: height as isize,
        channels: channels as isize,
        depth: depth,
        pixels: vec![0u8; width * height * channels * (depth as usize) / 8],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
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
                let index = (y * width + x) * channels + c;
                if depth == 16 {
                    let value = v.wrapping_mul(257).wrapping_add(seed >> 16) as u16;
                    write_u16_ne(&mut img.pixels, index * 2, value);
                } else {
                    img.pixels[index] = v as u8;
                }
                c += 1;
            }
            x += 1;
        }
        y += 1;
    }
    return img;
}

#[test]
fn image_pixels_to_image() {
    let rgb = [
        [1u8, 2, 3],
        [4, 5, 6],
        [7, 8, 9],
        [10, 11, 12],
        [13, 14, 15],
        [16, 17, 18],
    ];
    let first = pixels_to_image(&rgb, 3, 2);
    assert!(first.1, "expected rgb pixels_to_image to succeed");
    assert!(first.0.width == 3, "got width {}", first.0.width);
    assert!(first.0.height == 2, "got height {}", first.0.height);
    assert!(first.0.channels == 3, "got channels {}", first.0.channels);
    assert!(first.0.depth == 8, "got depth {}", first.0.depth);
    assert!(
        first.0.pixels.len() == 18,
        "got len {}",
        first.0.pixels.len()
    );

    let ga16 = [[1u16, 2], [3, 4], [5, 6], [7, 8], [9, 10], [11, 12]];
    let second = pixels_to_image(&ga16, 2, 3);
    assert!(second.1, "expected ga16 pixels_to_image to succeed");
    assert!(second.0.channels == 2, "got channels {}", second.0.channels);
    assert!(second.0.depth == 16, "got depth {}", second.0.depth);
    assert!(
        second.0.pixels.len() == 24,
        "got len {}",
        second.0.pixels.len()
    );

    let wrong = pixels_to_image(&rgb, 4, 2);
    assert!(!wrong.1, "mismatched dimensions must fail");
    let negative = pixels_to_image(&rgb, -2, -3);
    assert!(!negative.1, "negative dimensions must fail");
    let empty: [[u8; 3]; 0] = [];
    let huge = pixels_to_image(&empty, 1isize << (8 * std::mem::size_of::<isize>() - 2), 4);
    assert!(!huge.1, "overflowing dimensions must fail");
    return;
}

#[test]
fn image_to_pixel_views() {
    let depth_values = [8isize, 16];
    for depth in &depth_values {
        let mut channels = 1isize;
        while channels <= 4 {
            let img = make_test_image(5, 3, channels as usize, *depth);
            let mut views = [false; 8];
            match to_gray(&img) {
                Some(_) => views[0] = true,
                None => {}
            }
            match to_ga(&img) {
                Some(_) => views[1] = true,
                None => {}
            }
            match to_rgb(&img) {
                Some(_) => views[2] = true,
                None => {}
            }
            match to_rgba(&img) {
                Some(_) => views[3] = true,
                None => {}
            }
            match to_gray16(&img) {
                Some(_) => views[4] = true,
                None => {}
            }
            match to_ga16(&img) {
                Some(_) => views[5] = true,
                None => {}
            }
            match to_rgb16(&img) {
                Some(_) => views[6] = true,
                None => {}
            }
            match to_rgba16(&img) {
                Some(_) => views[7] = true,
                None => {}
            }
            let want = (channels - 1) + if *depth == 16 { 4 } else { 0 };
            let mut i = 0usize;
            while i < 8 {
                assert!(
                    views[i] == (i as isize == want),
                    "{}x{}: view {} ok = {}",
                    channels,
                    depth,
                    i,
                    views[i]
                );
                i += 1;
            }
            channels += 1;
        }
    }

    let img = make_test_image(5, 3, 4, 8);
    let rgba = match to_rgba(&img) {
        Some(value) => value,
        None => {
            panic!("expected rgba view");
        }
    };
    assert!(rgba.len() == 15, "got len {}", rgba.len());
    let p = rgba[7];
    assert!(p.r == img.pixels[28], "got r {}", p.r);
    assert!(p.g == img.pixels[29], "got g {}", p.g);
    assert!(p.b == img.pixels[30], "got b {}", p.b);
    assert!(p.a == img.pixels[31], "got a {}", p.a);

    let mut short = img.clone();
    short.height = 4;
    assert!(
        to_rgba(&short).is_none(),
        "short pixel buffer must be rejected"
    );
    return;
}

#[test]
fn image_wrapping_dimensions_rejected() {
    let mut wrapping = Image {
        width: (1isize << (8 * std::mem::size_of::<isize>() - 2)) + 1,
        height: 4,
        channels: 3,
        depth: 8,
        pixels: vec![0u8; 12],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    assert!(!is_valid_image(&wrapping), "wrapping width must be invalid");
    assert!(to_rgb(&wrapping).is_none(), "wrapping width view must fail");
    wrapping.width = 2;
    wrapping.height = 2;
    wrapping.pixels.resize(3, 0);
    assert!(!is_valid_image(&wrapping), "short buffer must be invalid");
    assert!(to_rgb(&wrapping).is_none(), "short buffer view must fail");
    return;
}

#[test]
fn image_blend_partial_alpha() {
    let mut fg = 0usize;
    while fg < 256 {
        let mut a = 0usize;
        while a < 256 {
            let got = blend_single_channel_u8(fg as u8, a as u8, 0) as usize;
            let want = (fg * a + 127) / 255;
            assert!(
                got == want,
                "blend({}, {}, 0) = {}, expected {}",
                fg,
                a,
                got,
                want
            );
            a += 1;
        }
        fg += 1;
    }
    let mut fg = 0usize;
    while fg < 256 {
        let mut bg = 0usize;
        while bg < 256 {
            let mut a = 0usize;
            while a < 256 {
                let got = blend_single_channel_u8(fg as u8, a as u8, bg as u8) as usize;
                let want = (fg * a + bg * (255 - a) + 127) / 255;
                assert!(
                    got == want,
                    "blend({}, {}, {}) = {}, expected {}",
                    fg,
                    a,
                    bg,
                    got,
                    want
                );
                a += 1;
            }
            bg += 7;
        }
        fg += 5;
    }
    let mut fg = 0usize;
    while fg < 65536 {
        let mut bg = 0usize;
        while bg < 65536 {
            let mut a = 0usize;
            while a < 65536 {
                let got = blend_single_channel_u16(fg as u16, a as u16, bg as u16) as i64;
                let want =
                    ((fg as i64) * (a as i64) + (bg as i64) * (65535 - a as i64) + 32767) / 65535;
                assert!(
                    got == want,
                    "blend16({}, {}, {}) = {}, expected {}",
                    fg,
                    a,
                    bg,
                    got,
                    want
                );
                a += 97;
            }
            bg += 5003;
        }
        fg += 4099;
    }
    let px = blend_pixel_rgba_u8(
        RGBA_Pixel {
            r: 200,
            g: 100,
            b: 0,
            a: 7,
        },
        128,
        RGBA_Pixel {
            r: 0,
            g: 100,
            b: 200,
            a: 9,
        },
    );
    assert!(
        px == RGBA_Pixel {
            r: 100,
            g: 100,
            b: 100,
            a: 255
        },
        "got pixel {:?}",
        px
    );
    return;
}

#[test]
fn image_helpers_safety_and_in_place() {
    let incompatible = normalize_options(Options {
        alpha_add_if_missing: true,
        alpha_drop_if_present: true,
        ..Options::default()
    });
    match incompatible {
        Err(err) => {
            assert!(err == Error::Incompatible_Options, "got error {:?}", err);
        }
        Ok(_) => {
            panic!("incompatible options must fail");
        }
    }
    let normalized = match normalize_options(Options {
        info: true,
        return_header: true,
        do_not_expand_channels: true,
        ..Options::default()
    }) {
        Ok(value) => value,
        Err(err) => {
            panic!("normalize failed with {:?}", err);
        }
    };
    assert!(normalized.return_metadata, "return_metadata must be set");
    assert!(
        normalized.do_not_decompress_image,
        "do_not_decompress_image must be set"
    );
    assert!(!normalized.info, "info must be cleared");
    assert!(!normalized.return_header, "return_header must be cleared");
    assert!(
        normalized.do_not_expand_grayscale,
        "grayscale expansion must be disabled"
    );
    assert!(
        normalized.do_not_expand_indexed,
        "indexed expansion must be disabled"
    );
    assert!(
        option_is_set(&normalized, Option::return_metadata),
        "option_is_set must see return_metadata"
    );

    let mut bad = Image {
        width: -2,
        height: -2,
        channels: 4,
        depth: 8,
        pixels: vec![0u8; 16],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    assert!(!is_valid_image(&bad), "negative dims must be invalid");
    assert!(
        !premultiply_alpha(&mut bad),
        "negative dims premultiply must fail"
    );
    assert!(to_rgba(&bad).is_none(), "negative dims view must fail");

    let mut meta_img = make_test_image(3, 2, 4, 8);
    meta_img.which = Which_File_Type::PNG;
    meta_img.metadata = Image_Metadata::PNG(PNG_Info::default());
    let channel_img = return_single_channel(&meta_img, Channel::G);
    let mut ch = match channel_img {
        Some(value) => value,
        None => {
            panic!("expected G channel");
        }
    };
    assert!(
        ch.metadata == Image_Metadata::None,
        "metadata must be dropped"
    );
    assert!(
        ch.which == Which_File_Type::Unknown,
        "which must be Unknown"
    );
    destroy(&mut ch);
    assert!(
        return_single_channel(&meta_img, Channel(0)).is_none(),
        "channel 0 must fail"
    );

    let mut drop_img = make_test_image(4, 3, 4, 8);
    drop_img.background = Some(RGB_Pixel_16 {
        r: 0x2020,
        g: 0x4040,
        b: 0x6060,
    });
    let mut want_rgb = vec![0u8; 12 * 3];
    let mut i = 0usize;
    while i < 12 {
        let r = drop_img.pixels[4 * i];
        let g = drop_img.pixels[4 * i + 1];
        let b = drop_img.pixels[4 * i + 2];
        let a = drop_img.pixels[4 * i + 3];
        want_rgb[i * 3] = blend_single_channel_u8(r, a, 0x20);
        want_rgb[i * 3 + 1] = blend_single_channel_u8(g, a, 0x40);
        want_rgb[i * 3 + 2] = blend_single_channel_u8(b, a, 0x60);
        i += 1;
    }
    let original_ptr = drop_img.pixels.as_ptr();
    let gave_options = Options {
        blend_background: true,
        ..Options::default()
    };
    assert!(
        alpha_drop_if_present(&mut drop_img, gave_options, Alpha_Key::None),
        "alpha drop must succeed"
    );
    assert!(drop_img.channels == 3, "got channels {}", drop_img.channels);
    assert!(
        drop_img.pixels.as_ptr() == original_ptr,
        "pixel buffer must stay in place"
    );
    assert!(drop_img.pixels == want_rgb, "blended pixels differ");

    let mut bg_img = make_test_image(3, 2, 4, 16);
    bg_img.background = Some(RGB_Pixel_16 {
        r: 1000,
        g: 2000,
        b: 3000,
    });
    let src16 = match to_rgba16(&bg_img) {
        Some(value) => value,
        None => {
            panic!("expected rgba16");
        }
    };
    let mut want16 = Vec::with_capacity(src16.len());
    for p in &src16 {
        want16.push(RGBA_Pixel_16 {
            r: blend_single_channel_u16(p.r, p.a, 1000),
            g: blend_single_channel_u16(p.g, p.a, 2000),
            b: blend_single_channel_u16(p.b, p.a, 3000),
            a: 65535,
        });
    }
    assert!(
        blend_background(&mut bg_img, Alpha_Key::None),
        "blend_background must succeed"
    );
    let got16 = match to_rgba16(&bg_img) {
        Some(value) => value,
        None => {
            panic!("expected rgba16 after blend");
        }
    };
    assert!(got16 == want16, "16-bit blended pixels differ");

    let mut key_img = Image {
        width: 2,
        height: 1,
        channels: 3,
        depth: 8,
        pixels: vec![10, 20, 30, 40, 50, 60],
        background: Some(RGB_Pixel_16 {
            r: 0xAAAA,
            g: 0xBBBB,
            b: 0xCCCC,
        }),
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    assert!(
        blend_background(
            &mut key_img,
            Alpha_Key::RGBA_Pixel(RGBA_Pixel {
                r: 10,
                g: 20,
                b: 30,
                a: 0
            })
        ),
        "keyed blend must succeed"
    );
    assert!(
        key_img.pixels == vec![0xAA, 0xBB, 0xCC, 40, 50, 60],
        "keyed pixels differ: {:?}",
        key_img.pixels
    );
    return;
}

#[test]
fn image_will_it_blend() {
    let mut a = 0usize;
    while a <= 255 {
        let r = blend_single_channel_u8(0, a as u8, 255);
        let b = blend_single_channel_u8(255, a as u8, 0);
        assert!(r == 255 - a as u8, "r blend {} got {}", a, r);
        assert!(b == 255 - r, "b blend {} got {}", a, b);
        a += 1;
    }
    let mut a = 0usize;
    while a <= 65535 {
        let r = blend_single_channel_u16(0, a as u16, 65535);
        let b = blend_single_channel_u16(65535, a as u16, 0);
        assert!(r == 65535 - a as u16, "r16 blend {} got {}", a, r);
        assert!(b == 65535 - r, "b16 blend {} got {}", a, b);
        a += 1;
    }
    return;
}

#[test]
fn image_return_single_channel() {
    let depth_values = [8isize, 16];
    for depth in &depth_values {
        let mut channels = 1isize;
        while channels <= 4 {
            let img = make_test_image(5, 3, channels as usize, *depth);
            let bytes_per_channel = (*depth / 8) as usize;
            let channel_values = [Channel::R, Channel::G, Channel::B, Channel::A];
            for channel in &channel_values {
                let mut src = channel.0 as isize - 1;
                if channels == 2 && *channel == Channel::A {
                    src = 1;
                }
                let result = return_single_channel(&img, *channel);
                let want_ok = src < channels;
                match result {
                    Some(res) => {
                        assert!(
                            want_ok,
                            "{}x{} {:?}: unexpected ok",
                            channels, depth, channel
                        );
                        assert!(res.channels == 1, "got channels {}", res.channels);
                        assert!(res.depth == *depth, "got depth {}", res.depth);
                        assert!(
                            res.pixels.len()
                                == img.width as usize * img.height as usize * bytes_per_channel,
                            "got len {}",
                            res.pixels.len()
                        );
                        let pixel_count = img.width as usize * img.height as usize;
                        let mut p = 0usize;
                        while p < pixel_count {
                            let mut b = 0usize;
                            while b < bytes_per_channel {
                                let got = res.pixels[p * bytes_per_channel + b];
                                let want = img.pixels[(p * channels as usize + src as usize)
                                    * bytes_per_channel
                                    + b];
                                assert!(
                                    got == want,
                                    "{}x{} {:?}: pixel {} byte {} is {}, expected {}",
                                    channels,
                                    depth,
                                    channel,
                                    p,
                                    b,
                                    got,
                                    want
                                );
                                b += 1;
                            }
                            p += 1;
                        }
                    }
                    None => {
                        assert!(
                            !want_ok,
                            "{}x{} {:?}: expected ok",
                            channels, depth, channel
                        );
                    }
                }
            }
            channels += 1;
        }
    }
    return;
}

#[test]
fn image_alpha_helpers_and_palette() {
    let mut gray = Image {
        width: 2,
        height: 1,
        channels: 1,
        depth: 8,
        pixels: vec![10, 20],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    assert!(
        alpha_add_if_missing(&mut gray, Alpha_Key::None),
        "alpha add gray failed"
    );
    assert!(
        gray.channels == 2 && gray.pixels == vec![10, 255, 20, 255],
        "got {:?}",
        gray.pixels
    );

    let mut keyed = Image {
        width: 2,
        height: 1,
        channels: 1,
        depth: 8,
        pixels: vec![5, 9],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    assert!(
        alpha_apply_keyed_alpha(&mut keyed, Alpha_Key::GA_Pixel(GA_Pixel { r: 5, g: 7 })),
        "keyed alpha add failed"
    );
    assert!(keyed.pixels == vec![0, 7, 9, 255], "got {:?}", keyed.pixels);

    let mut rgb = Image {
        width: 2,
        height: 1,
        channels: 3,
        depth: 8,
        pixels: vec![1, 2, 3, 4, 5, 6],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    assert!(
        !premultiply_alpha(&mut rgb),
        "rgb without alpha cannot premultiply"
    );
    let mut ga_image = Image {
        width: 1,
        height: 1,
        channels: 2,
        depth: 8,
        pixels: vec![10, 128],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    assert!(expand_grayscale(&mut ga_image), "expand GA failed");
    assert!(
        ga_image.channels == 4 && ga_image.pixels == vec![10, 10, 10, 128],
        "got {:?}",
        ga_image.pixels
    );

    let mut pal_img = Image {
        width: 3,
        height: 1,
        channels: 1,
        depth: 8,
        pixels: vec![0, 1, 2],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    let mut palette = [RGB_Pixel::default(); 256];
    palette[0] = RGB_Pixel { r: 1, g: 2, b: 3 };
    palette[1] = RGB_Pixel { r: 4, g: 5, b: 6 };
    palette[2] = RGB_Pixel { r: 7, g: 8, b: 9 };
    assert!(
        apply_palette_rgb(&mut pal_img, &palette),
        "palette rgb failed"
    );
    assert!(pal_img.channels == 3, "got channels {}", pal_img.channels);
    assert!(
        pal_img.pixels == vec![1, 2, 3, 4, 5, 6, 7, 8, 9],
        "got {:?}",
        pal_img.pixels
    );

    let mut gray2 = Image {
        width: 2,
        height: 1,
        channels: 1,
        depth: 8,
        pixels: vec![10, 20],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    assert!(expand_grayscale(&mut gray2), "expand grayscale failed");
    assert!(gray2.channels == 3, "got channels {}", gray2.channels);
    assert!(
        gray2.pixels == vec![10, 10, 10, 20, 20, 20],
        "got {:?}",
        gray2.pixels
    );

    let mut rgba_pal_img = Image {
        width: 2,
        height: 1,
        channels: 1,
        depth: 8,
        pixels: vec![0, 1],
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    let mut palette_rgba = [RGBA_Pixel::default(); 256];
    palette_rgba[0] = RGBA_Pixel {
        r: 1,
        g: 2,
        b: 3,
        a: 4,
    };
    palette_rgba[1] = RGBA_Pixel {
        r: 5,
        g: 6,
        b: 7,
        a: 8,
    };
    assert!(
        apply_palette_rgba(&mut rgba_pal_img, &palette_rgba),
        "palette rgba failed"
    );
    assert!(
        rgba_pal_img.channels == 4,
        "got channels {}",
        rgba_pal_img.channels
    );
    assert!(
        rgba_pal_img.pixels == vec![1, 2, 3, 4, 5, 6, 7, 8],
        "got {:?}",
        rgba_pal_img.pixels
    );
    return;
}

fn tga_test_header() -> [u8; 18] {
    let mut bytes = [0u8; 18];
    bytes[2] = 2;
    bytes[12] = 2;
    bytes[13] = 0;
    bytes[14] = 2;
    bytes[15] = 0;
    bytes[16] = 24;
    return bytes;
}

#[test]
fn image_which_bytes() {
    let png = [0x89u8, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
    assert!(
        which_bytes(&png) == Which_File_Type::PNG,
        "png detection failed"
    );
    let bmp = [b'B', b'M', 0, 0];
    assert!(
        which_bytes(&bmp) == Which_File_Type::BMP,
        "bmp detection failed"
    );
    let bng = BNG_Magic;
    assert!(
        which_bytes(&bng) == Which_File_Type::BNG,
        "bng detection failed"
    );
    let qoi = b"qoif";
    assert!(
        which_bytes(qoi) == Which_File_Type::QOI,
        "qoi detection failed"
    );
    let gif = b"GIF89a";
    assert!(
        which_bytes(gif) == Which_File_Type::GIF,
        "gif detection failed"
    );
    let ppm = b"P6 2 2 255\n";
    assert!(
        which_bytes(ppm) == Which_File_Type::NetPBM,
        "pnm detection failed"
    );
    let tga = tga_test_header();
    assert!(
        which_bytes(&tga) == Which_File_Type::TGA,
        "tga detection failed"
    );
    let unknown = b"not an image";
    assert!(
        which_bytes(unknown) == Which_File_Type::Unknown,
        "unknown detection failed"
    );
    let jpeg = [0xffu8, 0xd8, 0xff, 0xe0];
    assert!(
        which_bytes(&jpeg) == Which_File_Type::JPEG,
        "jpeg detection failed"
    );
    let webp = b"RIFF\0\0\0\0WEBP";
    assert!(
        which_bytes(webp) == Which_File_Type::WebP,
        "webp detection failed"
    );
    return;
}

fn fake_gif_loader(data: &[u8], _options: Options) -> Result<Image, Error> {
    let mut pixels = Vec::with_capacity(data.len());
    pixels.extend_from_slice(data);
    return Ok(Image {
        width: data.len() as isize,
        height: 1,
        channels: 1,
        depth: 8,
        pixels: pixels,
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::GIF,
    });
}

fn fake_gif_destroy(img: &mut Image) {
    img.pixels.clear();
    return;
}

#[test]
fn image_registry_load_and_destroy() {
    register(
        Which_File_Type::GIF,
        fake_gif_loader,
        fake_gif_destroy,
        None,
    );
    let data = b"GIF89a-payload";
    let img = match load_from_bytes(data, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("load failed: {:?}", err);
        }
    };
    assert!(img.width == data.len() as isize, "got width {}", img.width);
    assert!(
        img.which == Which_File_Type::GIF,
        "got which {:?}",
        img.which
    );
    let mut ctx = init_context_from_slice(data);
    let second = match load_from_context(&mut ctx, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("context load failed: {:?}", err);
        }
    };
    assert!(
        second.width == data.len() as isize,
        "got width {}",
        second.width
    );
    let mut owned = img;
    destroy(&mut owned);
    assert!(owned.pixels.is_empty(), "destroy must clear pixels");
    let mut path_ctx = init_context_from_slice(data);
    match load(Load_Input::Context(&mut path_ctx), Options::default()) {
        Ok(value) => {
            assert!(
                value.pixels.len() == data.len(),
                "load context pixels differ"
            );
        }
        Err(err) => {
            panic!("load enum failed: {:?}", err);
        }
    }
    return;
}
