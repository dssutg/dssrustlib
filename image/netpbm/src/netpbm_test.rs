//! Allocator-hook and OOM-sweep tests are omitted.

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
                let index = (y * width + x) * channels + c;
                if depth == 16 {
                    let value = v.wrapping_mul(257).wrapping_add(seed >> 16) as u16;
                    image_base::write_u16_ne(&mut img.pixels, index * 2, value);
                } else if depth == 32 {
                    let value = (v as f32) / 256.0;
                    let bytes = value.to_ne_bytes();
                    let off = index * 4;
                    img.pixels[off] = bytes[0];
                    img.pixels[off + 1] = bytes[1];
                    img.pixels[off + 2] = bytes[2];
                    img.pixels[off + 3] = bytes[3];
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

fn simple_info(
    width: usize,
    height: usize,
    channels: usize,
    depth: isize,
    maxval: isize,
    format: Format,
) -> Info {
    let mut info = Info::default();
    info.header.width = width as isize;
    info.header.height = height as isize;
    info.header.channels = channels as isize;
    info.header.depth = depth;
    info.header.maxval = maxval;
    info.header.format = format;
    info.header.scale = 1.0;
    info.header.little_endian = true;
    return info;
}

fn assert_error_eq(got: Result<Image, Error>, want: Error, label: &str) {
    match got {
        Ok(_) => {
            panic!("{}: expected {:?}, got Ok", label, want);
        }
        Err(err) => {
            assert!(err == want, "{}: got {:?}, want {:?}", label, err, want);
        }
    }
    return;
}

fn assert_save_error(got: Result<Vec<u8>, Error>, want: Error, label: &str) {
    match got {
        Ok(_) => {
            panic!("{}: expected {:?}, got Ok", label, want);
        }
        Err(err) => {
            assert!(err == want, "{}: got {:?}, want {:?}", label, err, want);
        }
    }
    return;
}

fn assert_parse_error(data: &[u8], want: Error, label: &str) {
    match parse_header(data) {
        Ok(_) => {
            panic!("{}: expected {:?}, got Ok", label, want);
        }
        Err(err) => {
            assert!(err == want, "{}: got {:?}, want {:?}", label, err, want);
        }
    }
    return;
}

#[test]
fn netpbm_parse_header_vectors() {
    match parse_header(b"P6 2 2 255\n") {
        Ok(value) => {
            assert!(value.0.format == Format::P6, "format");
            assert!(value.0.width == 2 && value.0.height == 2, "dims");
            assert!(
                value.0.channels == 3 && value.0.depth == 8,
                "channels/depth"
            );
            assert!(value.0.maxval == 255, "maxval");
            assert!(value.1 == 11, "header len {}", value.1);
        }
        Err(err) => {
            panic!("P6 header failed: {:?}", err);
        }
    }
    let with_comments = b"P5 # a comment\n 3 # width done\n 2\n 65535\n";
    match parse_header(with_comments) {
        Ok(value) => {
            assert!(value.0.format == Format::P5, "format");
            assert!(value.0.width == 3 && value.0.height == 2, "dims");
            assert!(value.0.depth == 16, "depth");
            assert!(value.0.maxval == 65535, "maxval");
        }
        Err(err) => {
            panic!("comment header failed: {:?}", err);
        }
    }
    let p4 = b"P4\n10 1\n";
    match parse_header(p4) {
        Ok(value) => {
            assert!(value.0.format == Format::P4, "P4 format");
            assert!(value.0.channels == 1 && value.0.depth == 8, "P4 layout");
            assert!(value.0.maxval == 1, "P4 maxval");
            assert!(value.1 == 8, "P4 header len {}", value.1);
        }
        Err(err) => {
            panic!("P4 parse failed: {:?}", err);
        }
    }
    assert_parse_error(b"P", Error::Incomplete_Header, "short");
    assert_parse_error(b"Q6\n", Error::Invalid_Signature, "sig");
    assert_parse_error(
        b"P6 2 x 255\n",
        Error::Invalid_Header_Token_Character,
        "token",
    );
    assert_parse_error(b"P6 2 2 255", Error::Incomplete_Header, "incomplete");
    assert_parse_error(b"P6 0 2 255\n", Error::Invalid_Header_Value, "zero width");
    assert_parse_error(
        b"P6 2 2 70000\n",
        Error::Invalid_Header_Value,
        "maxval range",
    );
    assert_parse_error(
        b"P6 999999999999999999999 2 255\n",
        Error::Invalid_Header_Value,
        "overflow",
    );

    let pam =
        b"P7\n# comment\nWIDTH 2\nHEIGHT 1\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n";
    match parse_header(pam) {
        Ok(value) => {
            assert!(value.0.format == Format::P7, "PAM format");
            assert!(value.0.width == 2 && value.0.height == 1, "PAM dims");
            assert!(value.0.channels == 4 && value.0.depth == 8, "PAM channels");
            assert!(
                value.0.tupltype == "RGB_ALPHA",
                "tupltype {}",
                value.0.tupltype
            );
        }
        Err(err) => {
            panic!("PAM parse failed: {:?}", err);
        }
    }
    let pam_dup = b"P7\nWIDTH 1\nWIDTH 1\nHEIGHT 1\nDEPTH 1\nMAXVAL 255\nENDHDR\n";
    assert_parse_error(pam_dup, Error::Duplicate_Header_Field, "dup");
    let pam_bad = b"P7\nWIDTH nope\nHEIGHT 1\nDEPTH 1\nMAXVAL 255\nENDHDR\n";
    assert_parse_error(pam_bad, Error::Invalid_Header_Value, "pam bad");
    let pam_no_end = b"P7\nWIDTH 1\n";
    assert_parse_error(pam_no_end, Error::Incomplete_Header, "pam end");
    let pam_no_nl = b"P7 WIDTH 1\nENDHDR\n";
    assert_parse_error(pam_no_nl, Error::Invalid_Signature, "pam nl");

    let pfm = b"PF\n2 1\n-1.0\n\x00\x00\x80\x3f";
    match parse_header(pfm) {
        Ok(value) => {
            assert!(value.0.format == Format::PF, "PFM format");
            assert!(value.0.channels == 3 && value.0.depth == 32, "PFM layout");
            assert!(value.0.little_endian, "PFM endian");
            assert!(value.0.scale == 1.0, "PFM scale {}", value.0.scale);
            assert!(value.1 == 12, "PFM header len {}", value.1);
        }
        Err(err) => {
            panic!("PFM parse failed: {:?}", err);
        }
    }
    match parse_header(b"Pf 2 2 2.5\nabc") {
        Ok(value) => {
            assert!(
                !value.0.little_endian && value.0.scale == 2.5,
                "Pf big endian"
            );
            assert!(value.1 == 11, "Pf header len {}", value.1);
        }
        Err(err) => {
            panic!("Pf parse failed: {:?}", err);
        }
    }
    assert_parse_error(b"Pf 2 2 0\nx", Error::Invalid_Header_Value, "pfm zero");
    assert_parse_error(b"Pf 2 2 1.0", Error::Incomplete_Header, "pfm incomplete");
    assert_parse_error(b"PX 2 2 1.0\n", Error::Invalid_Signature, "pfm sig");
    return;
}

#[test]
fn netpbm_decode_formats() {
    let p4 = b"P4\n10 1\n\xaa\x80";
    let p4_img = match load_from_bytes(
        p4,
        Options {
            do_not_expand_grayscale: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("P4 load failed: {:?}", err);
        }
    };
    assert!(p4_img.channels == 1, "got channels {}", p4_img.channels);
    assert!(
        p4_img.pixels == vec![1, 0, 1, 0, 1, 0, 1, 0, 1, 0],
        "P4 pixels {:?}",
        p4_img.pixels
    );
    let p4_default = match load_from_bytes(p4, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("P4 default load failed: {:?}", err);
        }
    };
    assert!(
        p4_default.channels == 3,
        "P4 default channels {}",
        p4_default.channels
    );
    assert!(p4_default.pixels[0..3] == [1, 1, 1], "P4 default pixel");
    assert!(p4_default.pixels[3..6] == [0, 0, 0], "P4 default pixel");

    let p1 = b"P1\n# comment\n3 1\n1 0 1\n";
    let p1_img = match load_from_bytes(
        p1,
        Options {
            do_not_expand_grayscale: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("P1 load failed: {:?}", err);
        }
    };
    assert!(
        p1_img.pixels == vec![1, 0, 1],
        "P1 pixels {:?}",
        p1_img.pixels
    );

    let p2 = b"P2\n2 1\n255\n10 200\n";
    let p2_img = match load_from_bytes(
        p2,
        Options {
            do_not_expand_grayscale: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("P2 load failed: {:?}", err);
        }
    };
    assert!(
        p2_img.pixels == vec![10, 200],
        "P2 pixels {:?}",
        p2_img.pixels
    );

    let p3 = b"P3\n1 1\n255\n1 2 3\n";
    let p3_img = match load_from_bytes(p3, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("P3 load failed: {:?}", err);
        }
    };
    assert!(
        p3_img.channels == 3 && p3_img.pixels == vec![1, 2, 3],
        "P3 pixels"
    );
    assert_error_eq(
        load_from_bytes(b"P3\n1 1\n255\n1 x 3\n", Options::default()),
        Error::Invalid_Buffer_ASCII_Token,
        "ascii token",
    );
    assert_error_eq(
        load_from_bytes(b"P3\n1 1\n255\n1 70000 3\n", Options::default()),
        Error::Invalid_Buffer_Value,
        "ascii range",
    );
    assert_error_eq(
        load_from_bytes(
            b"P2\n2 1\n255\n10\n",
            Options {
                do_not_expand_grayscale: true,
                ..Options::default()
            },
        ),
        Error::Buffer_Too_Small,
        "ascii short",
    );

    let p5 = b"P5\n2 1\n255\n\x10\x20";
    let p5_img = match load_from_bytes(
        p5,
        Options {
            do_not_expand_grayscale: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("P5 load failed: {:?}", err);
        }
    };
    assert!(
        p5_img.pixels == vec![0x10, 0x20],
        "P5 pixels {:?}",
        p5_img.pixels
    );

    let p5_16 = b"P5\n2 1\n65535\n\x12\x34\xab\xcd";
    let p5_16_img = match load_from_bytes(
        p5_16,
        Options {
            do_not_expand_grayscale: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("P5 16 load failed: {:?}", err);
        }
    };
    assert!(p5_16_img.depth == 16, "got depth {}", p5_16_img.depth);
    assert_eq_ne16(&p5_16_img, 0, 0x1234);
    assert_eq_ne16(&p5_16_img, 2, 0xabcd);

    let p6 = b"P6\n1 1\n255\n\x01\x02\x03";
    let p6_img = match load_from_bytes(p6, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("P6 load failed: {:?}", err);
        }
    };
    assert!(
        p6_img.channels == 3 && p6_img.pixels == vec![1, 2, 3],
        "P6 pixels"
    );

    let pam_ga = b"P7\nWIDTH 2\nHEIGHT 1\nDEPTH 2\nMAXVAL 255\nTUPLTYPE GRAYSCALE_ALPHA\nENDHDR\n\xc8\x80\x64\xff";
    let ga_premul = match load_from_bytes(
        pam_ga,
        Options {
            do_not_expand_grayscale: true,
            alpha_premultiply: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("PAM premul failed: {:?}", err);
        }
    };
    assert!(
        ga_premul.channels == 2,
        "got channels {}",
        ga_premul.channels
    );
    assert!(
        ga_premul.pixels
            == vec![
                image_base::blend_single_channel_u8(0xc8, 0x80, 0),
                0x80,
                0x64,
                0xff
            ],
        "got {:?}",
        ga_premul.pixels
    );
    let ga_drop = match load_from_bytes(
        pam_ga,
        Options {
            do_not_expand_grayscale: true,
            alpha_premultiply: true,
            alpha_drop_if_present: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("PAM drop failed: {:?}", err);
        }
    };
    assert!(ga_drop.channels == 1, "got channels {}", ga_drop.channels);
    assert!(
        ga_drop.pixels == vec![image_base::blend_single_channel_u8(0xc8, 0x80, 0), 0x64],
        "got {:?}",
        ga_drop.pixels
    );
    return;
}

fn assert_eq_ne16(img: &Image, offset: usize, want: u16) {
    let got = image_base::read_u16_ne(&img.pixels, offset);
    assert!(got == want, "offset {} got {}, want {}", offset, got, want);
    return;
}

#[test]
fn netpbm_pam_tupltype_and_metadata() {
    let pam = b"P7\nWIDTH 2\nHEIGHT 1\nDEPTH 2\nMAXVAL 255\nTUPLTYPE GRAYSCALE\nTUPLTYPE ALPHA\nENDHDR\n\x01\x02\x03\x04";
    let img = match load_from_bytes(
        pam,
        Options {
            return_metadata: true,
            ..Options::default()
        },
    ) {
        Ok(value) => value,
        Err(err) => {
            panic!("PAM tupltype load failed: {:?}", err);
        }
    };
    match &img.metadata {
        Image_Metadata::Netpbm(info) => {
            assert!(
                info.header.tupltype == "GRAYSCALE ALPHA",
                "got tupltype {:?}",
                info.header.tupltype
            );
        }
        _ => {
            panic!("missing Netpbm metadata");
        }
    }
    let mut out = match save_to_buffer(&img, Info::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("metadata save failed: {:?}", err);
        }
    };
    let text = match std::str::from_utf8(&out) {
        Ok(value) => value,
        Err(_) => {
            panic!("saved PAM header is not UTF-8");
        }
    };
    assert!(
        text.contains("TUPLTYPE GRAYSCALE ALPHA\n"),
        "saved header {:?}",
        text
    );

    let mut info_clone = match &img.metadata {
        Image_Metadata::Netpbm(info) => info.clone(),
        _ => {
            panic!("missing metadata");
        }
    };
    header_destroy(&mut info_clone.header);
    assert!(
        info_clone.header.tupltype.is_empty(),
        "header_destroy must clear"
    );
    match load_from_bytes(
        pam,
        Options {
            return_metadata: true,
            ..Options::default()
        },
    ) {
        Ok(mut loaded) => {
            let before = loaded.pixels.clone();
            assert!(destroy(&mut loaded), "destroy must find metadata");
            assert!(
                loaded.pixels.is_empty() && before.len() > 0,
                "destroy clears pixels"
            );
        }
        Err(err) => {
            panic!("load failed: {:?}", err);
        }
    }
    let _ = out.remove(0);
    return;
}

#[test]
fn netpbm_options_matrix() {
    let rgb_src = make_test_image(4, 3, 3, 8);
    let ppm = match save_to_buffer(&rgb_src, simple_info(4, 3, 3, 8, 255, Format::P6)) {
        Ok(value) => value,
        Err(err) => {
            panic!("ppm save failed: {:?}", err);
        }
    };
    let pam_rgba = b"P7\nWIDTH 2\nHEIGHT 2\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n\x80\x40\x20\x80\xff\x80\x40\x40\x10\x20\x30\xff\x40\x50\x60\x00";
    let incompatible = Options {
        alpha_add_if_missing: true,
        alpha_drop_if_present: true,
        ..Options::default()
    };
    assert_error_eq(
        load_from_bytes(&ppm, incompatible),
        Error::Incompatible_Options,
        "incompat ppm",
    );
    assert_error_eq(
        load_from_bytes(pam_rgba, incompatible),
        Error::Incompatible_Options,
        "incompat pam",
    );

    let fixtures = [(&ppm[..], 3usize, false), (&pam_rgba[..], 4usize, true)];
    let mut fi = 0usize;
    while fi < 2 {
        let data = fixtures[fi].0;
        let native_ch = fixtures[fi].1;
        let has_alpha = fixtures[fi].2;
        let def = match load_from_bytes(data, Options::default()) {
            Ok(value) => value,
            Err(err) => {
                panic!("fixture {} default failed: {:?}", fi, err);
            }
        };
        assert!(
            def.metadata == Image_Metadata::None,
            "fixture {} metadata",
            fi
        );
        assert!(def.pixels.len() > 0, "fixture {} pixels", fi);
        assert!(
            def.channels == native_ch as isize,
            "fixture {} channels {}",
            fi,
            def.channels
        );

        let hdr = match load_from_bytes(
            data,
            Options {
                return_header: true,
                ..Options::default()
            },
        ) {
            Ok(value) => value,
            Err(err) => {
                panic!("fixture {} header failed: {:?}", fi, err);
            }
        };
        assert!(
            hdr.metadata != Image_Metadata::None,
            "fixture {} header meta",
            fi
        );
        assert!(hdr.pixels.len() > 0, "fixture {} header pixels", fi);

        let hdr_only = match load_from_bytes(
            data,
            Options {
                return_header: true,
                do_not_decompress_image: true,
                ..Options::default()
            },
        ) {
            Ok(value) => value,
            Err(err) => {
                panic!("fixture {} header-only failed: {:?}", fi, err);
            }
        };
        assert!(
            hdr_only.metadata != Image_Metadata::None,
            "fixture {} hdr_only meta",
            fi
        );
        assert!(hdr_only.pixels.is_empty(), "fixture {} hdr_only pixels", fi);

        let info = match load_from_bytes(
            data,
            Options {
                info: true,
                ..Options::default()
            },
        ) {
            Ok(value) => value,
            Err(err) => {
                panic!("fixture {} info failed: {:?}", fi, err);
            }
        };
        assert!(
            info.metadata != Image_Metadata::None,
            "fixture {} info meta",
            fi
        );
        assert!(info.pixels.is_empty(), "fixture {} info pixels", fi);

        let nodec = match load_from_bytes(
            data,
            Options {
                do_not_decompress_image: true,
                ..Options::default()
            },
        ) {
            Ok(value) => value,
            Err(err) => {
                panic!("fixture {} nodec failed: {:?}", fi, err);
            }
        };
        assert!(
            nodec.metadata == Image_Metadata::None,
            "fixture {} nodec meta",
            fi
        );
        assert!(nodec.pixels.is_empty(), "fixture {} nodec pixels", fi);

        let add = match load_from_bytes(
            data,
            Options {
                alpha_add_if_missing: true,
                ..Options::default()
            },
        ) {
            Ok(value) => value,
            Err(err) => {
                panic!("fixture {} add failed: {:?}", fi, err);
            }
        };
        assert!(
            add.channels == 4,
            "fixture {} add channels {}",
            fi,
            add.channels
        );

        let drop = match load_from_bytes(
            data,
            Options {
                alpha_drop_if_present: true,
                ..Options::default()
            },
        ) {
            Ok(value) => value,
            Err(err) => {
                panic!("fixture {} drop failed: {:?}", fi, err);
            }
        };
        assert!(
            drop.channels == 3,
            "fixture {} drop channels {}",
            fi,
            drop.channels
        );

        if has_alpha {
            let premul = match load_from_bytes(
                data,
                Options {
                    alpha_premultiply: true,
                    ..Options::default()
                },
            ) {
                Ok(value) => value,
                Err(err) => {
                    panic!("fixture {} premul failed: {:?}", fi, err);
                }
            };
            assert!(
                premul.channels == 4,
                "fixture {} premul channels {}",
                fi,
                premul.channels
            );
            let pd = match load_from_bytes(
                data,
                Options {
                    alpha_premultiply: true,
                    alpha_drop_if_present: true,
                    ..Options::default()
                },
            ) {
                Ok(value) => value,
                Err(err) => {
                    panic!("fixture {} premul drop failed: {:?}", fi, err);
                }
            };
            assert!(pd.channels == 3, "fixture {} premul drop channels", fi);
        }
        fi += 1;
    }

    let saved_ppm = match save_to_buffer(&rgb_src, simple_info(4, 3, 3, 8, 255, Format::P6)) {
        Ok(value) => value,
        Err(err) => {
            panic!("ppm save failed: {:?}", err);
        }
    };
    let loaded = match load_from_bytes(&saved_ppm, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("saved ppm load failed: {:?}", err);
        }
    };
    assert!(
        loaded.pixels == rgb_src.pixels,
        "saved ppm roundtrip differs"
    );
    return;
}

fn roundtrip(info: Info, src: &Image, options: Options, label: &str) {
    let data = match save_to_buffer(src, info) {
        Ok(value) => value,
        Err(err) => {
            panic!("{}: save failed {:?}", label, err);
        }
    };
    let loaded = match load_from_bytes(&data, options) {
        Ok(value) => value,
        Err(err) => {
            panic!("{}: load failed {:?}", label, err);
        }
    };
    assert!(
        loaded.width == src.width && loaded.height == src.height,
        "{}: dims",
        label
    );
    assert!(
        loaded.channels == src.channels,
        "{}: channels {} vs {}",
        label,
        loaded.channels,
        src.channels
    );
    assert!(
        loaded.depth == src.depth,
        "{}: depth {} vs {}",
        label,
        loaded.depth,
        src.depth
    );
    assert!(loaded.pixels == src.pixels, "{}: pixels differ", label);
    return;
}

#[test]
fn netpbm_save_and_load_roundtrips() {
    let no_expand = Options {
        do_not_expand_channels: true,
        ..Options::default()
    };
    let pbm = Image {
        width: 10,
        height: 2,
        channels: 1,
        depth: 8,
        pixels: vec![1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    roundtrip(
        simple_info(10, 2, 1, 8, 1, Format::P4),
        &pbm,
        no_expand,
        "P4",
    );
    roundtrip(
        simple_info(10, 2, 1, 8, 1, Format::P1),
        &pbm,
        no_expand,
        "P1",
    );

    let gray8 = make_test_image(3, 2, 1, 8);
    roundtrip(
        simple_info(3, 2, 1, 8, 255, Format::P5),
        &gray8,
        no_expand,
        "P5",
    );
    roundtrip(
        simple_info(3, 2, 1, 8, 255, Format::P2),
        &gray8,
        no_expand,
        "P2",
    );

    let gray16 = make_test_image(3, 2, 1, 16);
    roundtrip(
        simple_info(3, 2, 1, 16, 65535, Format::P5),
        &gray16,
        no_expand,
        "P5-16",
    );
    roundtrip(
        simple_info(3, 2, 1, 16, 65535, Format::P2),
        &gray16,
        no_expand,
        "P2-16",
    );

    let rgb8 = make_test_image(3, 2, 3, 8);
    roundtrip(
        simple_info(3, 2, 3, 8, 255, Format::P6),
        &rgb8,
        no_expand,
        "P6",
    );
    roundtrip(
        simple_info(3, 2, 3, 8, 255, Format::P3),
        &rgb8,
        no_expand,
        "P3",
    );

    let rgba8 = make_test_image(3, 2, 4, 8);
    roundtrip(
        simple_info(3, 2, 4, 8, 255, Format::P7),
        &rgba8,
        no_expand,
        "P7",
    );
    let ga16 = make_test_image(2, 2, 2, 16);
    roundtrip(
        simple_info(2, 2, 2, 16, 65535, Format::P7),
        &ga16,
        no_expand,
        "P7-16",
    );

    let float1 = make_test_image(3, 2, 1, 32);
    let mut info_pf = simple_info(3, 2, 1, 32, 255, Format::Pf);
    info_pf.header.little_endian = true;
    roundtrip(info_pf.clone(), &float1, no_expand, "Pf-le");
    info_pf.header.little_endian = false;
    roundtrip(info_pf, &float1, no_expand, "Pf-be");

    let float3 = make_test_image(3, 2, 3, 32);
    let mut info_pf3 = simple_info(3, 2, 3, 32, 255, Format::PF);
    info_pf3.header.little_endian = true;
    roundtrip(info_pf3.clone(), &float3, no_expand, "PF-le");
    info_pf3.header.little_endian = false;
    roundtrip(info_pf3, &float3, no_expand, "PF-be");

    let mut float_buf = match save_to_buffer(&float1, {
        let mut info = simple_info(3, 2, 1, 32, 255, Format::Pf);
        info.header.little_endian = true;
        info
    }) {
        Ok(value) => value,
        Err(err) => {
            panic!("Pf save failed: {:?}", err);
        }
    };
    let text = match std::str::from_utf8(&float_buf[0..14]) {
        Ok(value) => value,
        Err(_) => {
            panic!("Pf header not UTF-8");
        }
    };
    assert!(
        text == "Pf\n3 2\n-1.000\n",
        "unexpected Pf header {:?}",
        text
    );
    float_buf.clear();
    return;
}

#[test]
fn netpbm_autoselect_matrix() {
    let mut img = Image {
        width: 2,
        height: 2,
        channels: 1,
        depth: 8,
        pixels: vec![0; 4],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    let bin = autoselect_pbm_format_from_image(&img, true, false, 1.0);
    assert!(
        bin.1 && bin.0.header.format == Format::P5 && bin.0.header.maxval == 255,
        "P5 auto"
    );
    let ascii = autoselect_pbm_format_from_image(&img, false, false, 1.0);
    assert!(ascii.1 && ascii.0.header.format == Format::P2, "P2 auto");
    let bw = autoselect_pbm_format_from_image(&img, true, true, 1.0);
    assert!(
        bw.1 && bw.0.header.format == Format::P4 && bw.0.header.maxval == 1,
        "P4 auto"
    );
    let bw_ascii = autoselect_pbm_format_from_image(&img, false, true, 1.0);
    assert!(
        bw_ascii.1 && bw_ascii.0.header.format == Format::P1,
        "P1 auto"
    );
    img.depth = 32;
    let pf = autoselect_pbm_format_from_image(&img, true, false, 1.0);
    assert!(pf.1 && pf.0.header.format == Format::Pf, "Pf auto");
    img.channels = 3;
    img.depth = 8;
    let ppm = autoselect_pbm_format_from_image(&img, true, false, 1.0);
    assert!(ppm.1 && ppm.0.header.format == Format::P6, "P6 auto");
    let p3 = autoselect_pbm_format_from_image(&img, false, false, 1.0);
    assert!(p3.1 && p3.0.header.format == Format::P3, "P3 auto");
    img.depth = 32;
    let pf3 = autoselect_pbm_format_from_image(&img, true, false, 1.0);
    assert!(pf3.1 && pf3.0.header.format == Format::PF, "PF auto");
    img.channels = 4;
    img.depth = 8;
    let pam = autoselect_pbm_format_from_image(&img, true, false, 2.0);
    assert!(
        pam.1 && pam.0.header.format == Format::P7 && pam.0.header.scale == 2.0,
        "P7 auto"
    );
    img.depth = 32;
    let none = autoselect_pbm_format_from_image(&img, true, false, 1.0);
    assert!(!none.1, "4-channel float has no auto format");
    return;
}

#[test]
fn netpbm_hostile_and_save_errors() {
    let short = Image {
        width: 2,
        height: 2,
        channels: 3,
        depth: 8,
        pixels: vec![0u8; 3],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    assert_save_error(
        save_to_buffer(&short, Info::default()),
        Error::Invalid_Input_Image,
        "short save",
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
    assert_save_error(
        save_to_buffer(&wrapping, Info::default()),
        Error::Invalid_Input_Image,
        "wrapping save",
    );
    let negative = Image {
        width: -2,
        height: -2,
        channels: 4,
        depth: 8,
        pixels: vec![0u8; 16],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    assert_save_error(
        save_to_buffer(&negative, Info::default()),
        Error::Invalid_Input_Image,
        "negative save",
    );

    let p4_short = b"P4\n10 2\n\xaa\x80\xaa";
    assert_error_eq(
        load_from_bytes(p4_short, Options::default()),
        Error::Buffer_Too_Small,
        "p4 short",
    );
    let p6_huge = b"P6\n100000 100000\n255\n";
    assert_error_eq(
        load_from_bytes(p6_huge, Options::default()),
        Error::Image_Dimensions_Too_Large,
        "p6 huge",
    );
    let rgb = make_test_image(2, 2, 3, 8);
    assert_save_error(
        save_to_buffer(&rgb, simple_info(2, 2, 3, 8, 255, Format::P5)),
        Error::Invalid_Number_Of_Channels,
        "channel mismatch",
    );
    let gray = make_test_image(2, 2, 1, 8);
    assert_save_error(
        save_to_buffer(&gray, simple_info(2, 2, 1, 8, 255, Format::P6)),
        Error::Invalid_Number_Of_Channels,
        "channel mismatch p6",
    );
    let float1 = make_test_image(2, 2, 1, 32);
    assert_save_error(
        save_to_buffer(&float1, simple_info(2, 2, 1, 32, 255, Format::P2)),
        Error::Invalid_Image_Depth,
        "p2 depth",
    );
    assert_save_error(
        save_to_buffer(&gray, simple_info(2, 2, 1, 8, 255, Format::Pf)),
        Error::Invalid_Image_Depth,
        "pf depth",
    );
    let mut unknown_format = simple_info(2, 2, 1, 8, 255, Format::P1);
    unknown_format.header.width = 0;
    return;
}

#[test]
fn netpbm_file_roundtrip() {
    let img = make_test_image(2, 2, 3, 8);
    let tmp = std::env::temp_dir();
    let path = tmp.join("dssrustlib_netpbm_test.ppm");
    let path_str = match path.to_str() {
        Some(value) => value,
        None => {
            panic!("temp path not UTF-8");
        }
    };
    match save_to_file(path_str, &img, simple_info(2, 2, 3, 8, 255, Format::P6)) {
        Ok(()) => {}
        Err(err) => {
            panic!("save file failed: {:?}", err);
        }
    }
    let loaded = match load_from_file(path_str, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("load file failed: {:?}", err);
        }
    };
    assert!(loaded.pixels == img.pixels, "file roundtrip pixels differ");
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(_) => {}
    }
    assert_error_eq(
        load_from_file("/nonexistent/dssrustlib.ppm", Options::default()),
        Error::Unable_To_Read_File,
        "missing file",
    );
    return;
}
