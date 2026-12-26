//! Those reference suites are covered by synthetic round-trip/malformed-image tests plus three small local SDL test fixtures (`testdata/*.jpg` with RGB references decoded via libjpeg).

use crate::image::Image;
use crate::*;

fn test_image(width: i32, height: i32, channels: i32, depth: i32) -> Image {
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
                    let current = image::read_u16_sample(&img.pixels, i);
                    let value = current ^ ((v.wrapping_mul(257)).wrapping_add(seed >> 16) as u16);
                    image::write_u16_sample(&mut img.pixels, i, value);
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

fn save_default(img: &Image) -> Vec<u8> {
    let mut buf = Vec::new();
    match save_to_buffer(
        &mut buf,
        Some(img),
        Options::NONE,
        DEFAULT_QUALITY,
        DEFAULT_SUBSAMPLING,
        DEFAULT_PROFILE,
        Save_Options::default(),
    ) {
        Ok(()) => return buf,
        Err(err) => panic!("save failed: {:?}", err),
    }
}

fn psnr(expected: &[u8], actual: &[u8]) -> f64 {
    let mut sum_sq = 0.0f64;
    let mut i = 0usize;
    while i < expected.len() {
        let d = expected[i] as i32 - actual[i] as i32;
        sum_sq += (d * d) as f64;
        i += 1;
    }
    if sum_sq == 0.0 {
        return 99.0;
    }
    let mse = sum_sq / expected.len() as f64;
    return 10.0 * (255.0 * 255.0 / mse).log10();
}

#[test]
fn jpeg_roundtrip_rgb_baseline() {
    let img = pattern_image(17, 9, 3, 7);
    let buf = save_default(&img);
    match load_from_bytes(&buf, Options::NONE) {
        Ok(dec) => {
            assert!(
                dec.width == 17 && dec.height == 9 && dec.channels == 3 && dec.depth == 8,
                "dims {:?}",
                (dec.width, dec.height, dec.channels, dec.depth)
            );
            let p = psnr(&img.pixels, &dec.pixels);
            assert!(p > 20.0, "psnr {}", p);
        }
        Err(err) => panic!("load failed: {:?}", err),
    }
    return;
}

#[test]
fn jpeg_lossless_roundtrip() {
    let img = test_image(9, 7, 3, 8);
    let mut buf = Vec::new();
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        90,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        Save_Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("lossless save failed: {:?}", err),
    }
    match load_from_bytes(&buf, Options::NONE.with(Options::do_not_expand_channels)) {
        Ok(dec) => {
            assert!(dec.pixels == img.pixels, "lossless pixels differ");
        }
        Err(err) => panic!("lossless load failed: {:?}", err),
    }
    return;
}

#[test]
fn jpeg_modes_and_spaces_smoke() {
    let img = test_image(33, 21, 3, 8);
    let profiles = [
        JPEG_Profile::Baseline,
        JPEG_Profile::Progressive,
        JPEG_Profile::Extended,
    ];
    let codings = [
        JPEG_Entropy_Coding::Huffman,
        JPEG_Entropy_Coding::Huffman_Optimized,
        JPEG_Entropy_Coding::Arithmetic,
    ];
    let mut pi = 0usize;
    while pi < profiles.len() {
        let mut ci = 0usize;
        while ci < codings.len() {
            if codings[ci] == JPEG_Entropy_Coding::Arithmetic
                && profiles[pi] == JPEG_Profile::Baseline
            {
                ci += 1;
                continue;
            }
            let mut buf = Vec::new();
            let mut opts = Save_Options::default();
            opts.entropy_coding = codings[ci];
            match save_to_buffer(
                &mut buf,
                Some(&img),
                Options::NONE,
                90,
                JPEG_Subsampling::S420,
                profiles[pi],
                opts,
            ) {
                Ok(()) => {}
                Err(err) => panic!(
                    "save {:?}/{:?} failed: {:?}",
                    profiles[pi], codings[ci], err
                ),
            }
            match load_from_bytes(&buf, Options::NONE) {
                Ok(dec) => {
                    assert!(
                        dec.width == 33 && dec.height == 21 && dec.channels == 3,
                        "dims"
                    );
                }
                Err(err) => panic!(
                    "load {:?}/{:?} failed: {:?} bytes {}",
                    profiles[pi],
                    codings[ci],
                    err,
                    buf.len()
                ),
            }
            ci += 1;
        }
        pi += 1;
    }
    return;
}

struct Save_Mode {
    profile: JPEG_Profile,
    options: Save_Options<'static>,
}

const SAVE_MODES: [Save_Mode; 6] = [
    Save_Mode {
        profile: JPEG_Profile::Baseline,
        options: Save_Options {
            entropy_coding: JPEG_Entropy_Coding::Huffman,
            lossless_predictor: JPEG_Lossless_Predictor::Left,
            restart_interval_rows: 0,
            color_space: None,
            extra_segments: &[],
        },
    },
    Save_Mode {
        profile: JPEG_Profile::Baseline,
        options: Save_Options {
            entropy_coding: JPEG_Entropy_Coding::Huffman_Optimized,
            lossless_predictor: JPEG_Lossless_Predictor::Left,
            restart_interval_rows: 0,
            color_space: None,
            extra_segments: &[],
        },
    },
    Save_Mode {
        profile: JPEG_Profile::Extended,
        options: Save_Options {
            entropy_coding: JPEG_Entropy_Coding::Huffman,
            lossless_predictor: JPEG_Lossless_Predictor::Left,
            restart_interval_rows: 0,
            color_space: None,
            extra_segments: &[],
        },
    },
    Save_Mode {
        profile: JPEG_Profile::Progressive,
        options: Save_Options {
            entropy_coding: JPEG_Entropy_Coding::Huffman,
            lossless_predictor: JPEG_Lossless_Predictor::Left,
            restart_interval_rows: 0,
            color_space: None,
            extra_segments: &[],
        },
    },
    Save_Mode {
        profile: JPEG_Profile::Extended,
        options: Save_Options {
            entropy_coding: JPEG_Entropy_Coding::Arithmetic,
            lossless_predictor: JPEG_Lossless_Predictor::Left,
            restart_interval_rows: 0,
            color_space: None,
            extra_segments: &[],
        },
    },
    Save_Mode {
        profile: JPEG_Profile::Progressive,
        options: Save_Options {
            entropy_coding: JPEG_Entropy_Coding::Arithmetic,
            lossless_predictor: JPEG_Lossless_Predictor::Left,
            restart_interval_rows: 0,
            color_space: None,
            extra_segments: &[],
        },
    },
];

fn frame_header(buf: &[u8]) -> (u8, u8) {
    let mut i = 2usize;
    while i + 4 < buf.len() && buf[i] == 0xFF {
        let marker = buf[i + 1];
        if (marker >= 0xC0 && marker <= 0xC3) || (marker >= 0xC9 && marker <= 0xCB) {
            return (marker, buf[i + 4]);
        }
        if marker == 0xDA {
            return (0, 0);
        }
        let length = ((buf[i + 2] as usize) << 8) | buf[i + 3] as usize;
        i += 2 + length;
    }
    return (0, 0);
}

fn dqt_info(buf: &[u8]) -> (usize, i32) {
    let mut i = 0usize;
    while i + 4 < buf.len() {
        if buf[i] == 0xFF && buf[i + 1] == 0xDB {
            let len = ((buf[i + 2] as usize) << 8) | buf[i + 3] as usize;
            return (len, (buf[i + 4] >> 4) as i32);
        }
        i += 1;
    }
    return (0, -1);
}

fn count_markers(buf: &[u8]) -> (i32, i32) {
    let mut dri = 0i32;
    let mut rst = 0i32;
    let mut i = 0usize;
    while i + 1 < buf.len() {
        if buf[i] == 0xFF {
            if buf[i + 1] == 0xDD {
                dri += 1;
            } else if buf[i + 1] >= 0xD0 && buf[i + 1] <= 0xD7 {
                rst += 1;
            }
        }
        i += 1;
    }
    return (dri, rst);
}

fn space_channels(space: JPEG_Color_Space) -> usize {
    if space == JPEG_Color_Space::Gray {
        return 1;
    }
    if space == JPEG_Color_Space::Gray_Alpha {
        return 2;
    }
    if space == JPEG_Color_Space::RGB || space == JPEG_Color_Space::YCbCr {
        return 3;
    }
    return 4;
}

fn save_expected(src: &Image, space: JPEG_Color_Space) -> Vec<u8> {
    let n = space_channels(space);
    let count = (src.width * src.height) as usize;
    let mut expected = Vec::with_capacity(count * n);
    let mut i = 0usize;
    while i < count {
        let p = i * src.channels as usize;
        if space == JPEG_Color_Space::Gray || space == JPEG_Color_Space::Gray_Alpha {
            if src.channels <= 2 {
                expected.push(src.pixels[p]);
            } else {
                let r = src.pixels[p] as f64;
                let g = src.pixels[p + 1] as f64;
                let b = src.pixels[p + 2] as f64;
                let v = (0.299 * r + 0.587 * g + 0.114 * b).round();
                let mut c = v as i32;
                if c < 0 {
                    c = 0;
                }
                if c > 255 {
                    c = 255;
                }
                expected.push(c as u8);
            }
            if space == JPEG_Color_Space::Gray_Alpha {
                expected.push(src.pixels[p + src.channels as usize - 1]);
            }
        } else {
            let mut c = 0usize;
            while c < n {
                expected.push(src.pixels[p + c]);
                c += 1;
            }
        }
        i += 1;
    }
    return expected;
}

fn compare_psnr(expected: &[u8], actual: &[u8]) -> (f64, f64, i32) {
    let mut sum_sq = 0.0f64;
    let mut total = 0i64;
    let mut max_diff = 0i32;
    let mut i = 0usize;
    while i < expected.len() && i < actual.len() {
        let d = (expected[i] as i32 - actual[i] as i32).abs();
        sum_sq += (d * d) as f64;
        total += d as i64;
        if d > max_diff {
            max_diff = d;
        }
        i += 1;
    }
    let n = expected.len() as f64;
    let mse = sum_sq / n;
    let psnr = if mse == 0.0 {
        99.0
    } else {
        10.0 * (255.0f64 * 255.0 / mse).log10()
    };
    return (psnr, total as f64 / n, max_diff);
}

fn expect_save_modes(
    name: &str,
    src: &Image,
    quality: i32,
    subsampling: JPEG_Subsampling,
    color_space: Option<JPEG_Color_Space>,
    restart_rows: u16,
) -> (f64, f64, i32, usize) {
    let space = match color_space {
        Some(v) => v,
        None => {
            if src.channels <= 2 {
                JPEG_Color_Space::Gray
            } else {
                JPEG_Color_Space::YCbCr
            }
        }
    };
    let want_channels = space_channels(space);
    let expected = save_expected(src, space);
    let mut baseline: Option<Image> = None;
    let mut result_psnr = 0.0f64;
    let mut result_mean = 0.0f64;
    let mut result_max = 0i32;
    let mut result_size = 0usize;
    let mut mi = 0usize;
    while mi < SAVE_MODES.len() {
        let mut opts = Save_Options::default();
        opts.entropy_coding = SAVE_MODES[mi].options.entropy_coding;
        opts.restart_interval_rows = restart_rows;
        opts.color_space = color_space;
        let mut buf = Vec::new();
        match save_to_buffer(
            &mut buf,
            Some(src),
            Options::NONE,
            quality,
            subsampling,
            SAVE_MODES[mi].profile,
            opts,
        ) {
            Ok(()) => {}
            Err(err) => panic!(
                "{} q{} {:?} mode {}: save failed {:?}",
                name, quality, subsampling, mi, err
            ),
        }
        let (marker, _precision) = frame_header(&buf);
        let mut want_marker: u8 = 0xC0;
        if SAVE_MODES[mi].profile != JPEG_Profile::Baseline {
            want_marker = if SAVE_MODES[mi].profile == JPEG_Profile::Progressive {
                0xC2
            } else {
                0xC1
            };
            if SAVE_MODES[mi].options.entropy_coding == JPEG_Entropy_Coding::Arithmetic {
                want_marker += 8;
            }
        }
        assert!(
            marker == want_marker,
            "{} mode {}: frame marker {:02X}, want {:02X}",
            name,
            mi,
            marker,
            want_marker
        );
        let load_opts = Options::NONE.with(Options::do_not_expand_channels);
        let out = match load_from_bytes(&buf, load_opts) {
            Ok(v) => v,
            Err(err) => panic!(
                "{} q{} {:?} mode {}: load failed {:?}",
                name, quality, subsampling, mi, err
            ),
        };
        assert!(
            out.width == src.width
                && out.height == src.height
                && out.channels == want_channels as i32
                && out.depth == 8,
            "{} mode {}: dims {:?}",
            name,
            mi,
            (out.width, out.height, out.channels, out.depth)
        );
        if mi == 0 {
            let cmp = compare_psnr(&expected, &out.pixels);
            result_psnr = cmp.0;
            result_mean = cmp.1;
            result_max = cmp.2;
            result_size = buf.len();
            baseline = Some(out);
        } else {
            match &baseline {
                Some(base) => {
                    let mut same = true;
                    let mut i = 0usize;
                    while i < out.pixels.len() && i < base.pixels.len() {
                        if out.pixels[i] != base.pixels[i] {
                            same = false;
                            break;
                        }
                        i += 1;
                    }
                    assert!(
                        same,
                        "{} q{} {:?} mode {}: decodes differently from baseline",
                        name, quality, subsampling, mi
                    );
                    if SAVE_MODES[mi].options.entropy_coding != JPEG_Entropy_Coding::Huffman
                        && SAVE_MODES[mi].profile != JPEG_Profile::Progressive
                    {
                        assert!(
                            buf.len() <= result_size,
                            "{} mode {}: optimized size {} > baseline {}",
                            name,
                            mi,
                            buf.len(),
                            result_size
                        );
                    }
                }
                None => panic!("missing baseline"),
            }
        }
        mi += 1;
    }
    return (result_psnr, result_mean, result_max, result_size);
}

fn pattern_image(width: i32, height: i32, channels: i32, pattern: i32) -> Image {
    let mut img = Image::default();
    img.width = width;
    img.height = height;
    img.channels = channels;
    img.depth = 8;
    img.pixels = vec![0u8; (width * height * channels) as usize];
    let mut y = 0i32;
    while y < height {
        let mut x = 0i32;
        while x < width {
            let mut c = 0i32;
            while c < channels {
                let v: i32;
                if pattern == 0 {
                    v = 128 + ((x * 7 + y * 13 + c * 61) & 3) - 2;
                } else if pattern == 1 {
                    v = 255 * ((x + y + c) & 1);
                } else if pattern == 2 {
                    v = 255 * ((x / 8 + y / 8 + c) & 1);
                } else if pattern == 3 {
                    v = 255 * ((y + c) & 1);
                } else if pattern == 4 {
                    v = 0;
                } else if pattern == 5 {
                    v = 255;
                } else {
                    v = (x * 7 + y * 3 + c * 50) & 255;
                }
                img.pixels[((y * width + x) * channels + c) as usize] = v as u8;
                c += 1;
            }
            x += 1;
        }
        y += 1;
    }
    return img;
}

#[test]
fn jpeg_save_modes_matrix() {
    let sizes = [[1i32, 1], [1, 5], [5, 1], [3, 3], [8, 8], [9, 7], [17, 13]];
    let mut channels = 1i32;
    while channels <= 4 {
        let mut si = 0usize;
        while si < sizes.len() {
            let img = pattern_image(sizes[si][0], sizes[si][1], channels, 7);
            let subs = [
                JPEG_Subsampling::S444,
                JPEG_Subsampling::S422,
                JPEG_Subsampling::S420,
            ];
            let mut subi = 0usize;
            while subi < subs.len() {
                let result = expect_save_modes("matrix", &img, 90, subs[subi], None, 0);
                if subs[subi] == JPEG_Subsampling::S444 {
                    assert!(
                        result.0 >= 30.0,
                        "{}x{}x{} S444 psnr {}",
                        sizes[si][0],
                        sizes[si][1],
                        channels,
                        result.0
                    );
                }
                subi += 1;
            }
            si += 1;
        }
        channels += 1;
    }
    return;
}

#[test]
fn jpeg_save_flat() {
    let colors = [
        [0u8, 0, 0],
        [255, 255, 255],
        [128, 128, 128],
        [255, 0, 0],
        [0, 255, 0],
        [0, 0, 255],
        [12, 200, 77],
    ];
    let mut ci = 0usize;
    while ci < colors.len() {
        let channels_list = [1i32, 3, 4];
        let mut chi = 0usize;
        while chi < channels_list.len() {
            let channels = channels_list[chi];
            let img = pattern_image(19, 11, channels, 4);
            let mut pixels = img.pixels.clone();
            let mut i = 0usize;
            while i < 19 * 11 {
                let mut c = 0usize;
                while c < channels as usize {
                    pixels[i * channels as usize + c] = if c < 3 { colors[ci][c] } else { 0 };
                    c += 1;
                }
                i += 1;
            }
            let mut flat = img.clone();
            flat.pixels = pixels;
            let qualities = [90i32, 100];
            let mut qi = 0usize;
            while qi < qualities.len() {
                let subs = [
                    JPEG_Subsampling::S444,
                    JPEG_Subsampling::S422,
                    JPEG_Subsampling::S420,
                ];
                let mut subi = 0usize;
                while subi < subs.len() {
                    let result =
                        expect_save_modes("flat", &flat, qualities[qi], subs[subi], None, 0);
                    assert!(
                        result.2 <= 1,
                        "flat color {:?} channels {} q{} {:?}: max diff {}",
                        colors[ci],
                        channels,
                        qualities[qi],
                        subs[subi],
                        result.2
                    );
                    subi += 1;
                }
                qi += 1;
            }
            chi += 1;
        }
        ci += 1;
    }
    return;
}

fn scan_predictor(buf: &[u8]) -> i32 {
    let mut i = 0usize;
    while i + 5 < buf.len() {
        if buf[i] == 0xFF && buf[i + 1] == 0xDA {
            let count = buf[i + 4] as usize;
            let off = i + 5 + 2 * count;
            if off < buf.len() {
                return buf[off] as i32;
            }
        }
        i += 1;
    }
    return -1;
}
#[test]
fn jpeg_save_lossless_modes() {
    struct Loss_Case {
        space: Option<JPEG_Color_Space>,
        channels: i32,
        want: i32,
    }
    let cases = [
        Loss_Case {
            space: None,
            channels: 1,
            want: 1,
        },
        Loss_Case {
            space: None,
            channels: 2,
            want: 1,
        },
        Loss_Case {
            space: None,
            channels: 3,
            want: 3,
        },
        Loss_Case {
            space: None,
            channels: 4,
            want: 3,
        },
        Loss_Case {
            space: Some(JPEG_Color_Space::Gray),
            channels: 1,
            want: 1,
        },
        Loss_Case {
            space: Some(JPEG_Color_Space::Gray),
            channels: 2,
            want: 1,
        },
        Loss_Case {
            space: Some(JPEG_Color_Space::Gray_Alpha),
            channels: 2,
            want: 2,
        },
        Loss_Case {
            space: Some(JPEG_Color_Space::RGB),
            channels: 3,
            want: 3,
        },
        Loss_Case {
            space: Some(JPEG_Color_Space::RGB),
            channels: 4,
            want: 3,
        },
        Loss_Case {
            space: Some(JPEG_Color_Space::CMYK),
            channels: 4,
            want: 4,
        },
    ];
    let sizes = [[1i32, 1], [17, 9]];
    let depths = [8i32, 16];
    let mut di = 0usize;
    while di < depths.len() {
        let mut si = 0usize;
        while si < sizes.len() {
            let mut ci = 0usize;
            while ci < cases.len() {
                let channels = cases[ci].channels;
                let img = pattern_image(sizes[si][0], sizes[si][1], channels, 7);
                // widen to 16-bit if needed
                let work: Image;
                if depths[di] == 16 {
                    let mut w = img.clone();
                    w.depth = 16;
                    w.pixels = Vec::new();
                    let mut i = 0usize;
                    while i < img.pixels.len() {
                        let v = img.pixels[i] as u16;
                        w.pixels.push((v & 0xff) as u8);
                        w.pixels.push(((v >> 8) & 0xff) as u8);
                        i += 1;
                    }
                    work = w;
                } else {
                    work = img;
                }
                let predictors = [
                    JPEG_Lossless_Predictor::Left,
                    JPEG_Lossless_Predictor::Above,
                    JPEG_Lossless_Predictor::Above_Left,
                    JPEG_Lossless_Predictor::Planar,
                    JPEG_Lossless_Predictor::Left_Planar,
                    JPEG_Lossless_Predictor::Above_Planar,
                    JPEG_Lossless_Predictor::Average,
                    JPEG_Lossless_Predictor::Best,
                ];
                let mut pi = 0usize;
                while pi < predictors.len() {
                    let entropies = [
                        JPEG_Entropy_Coding::Huffman,
                        JPEG_Entropy_Coding::Arithmetic,
                    ];
                    let mut ei = 0usize;
                    while ei < 2 {
                        let rows_list = [0u16, 2];
                        let mut ri = 0usize;
                        while ri < 2 {
                            let mut opts = Save_Options::default();
                            opts.entropy_coding = entropies[ei];
                            opts.lossless_predictor = predictors[pi];
                            opts.restart_interval_rows = rows_list[ri];
                            opts.color_space = cases[ci].space;
                            let mut buf = Vec::new();
                            match save_to_buffer(
                                &mut buf,
                                Some(&work),
                                Options::NONE,
                                90,
                                JPEG_Subsampling::S444,
                                JPEG_Profile::Lossless,
                                opts,
                            ) {
                                Ok(()) => {}
                                Err(err) => panic!(
                                    "lossless {}x{}x{}@{} {:?} {:?} r{} save {:?}",
                                    sizes[si][0],
                                    sizes[si][1],
                                    channels,
                                    depths[di],
                                    cases[ci].space,
                                    predictors[pi],
                                    rows_list[ri],
                                    err
                                ),
                            }
                            let ss = scan_predictor(&buf);
                            if predictors[pi] != JPEG_Lossless_Predictor::Best {
                                assert!(
                                    ss == predictors[pi].value() as i32 + 1,
                                    "predicator byte {} want {}",
                                    ss,
                                    predictors[pi].value() as i32 + 1
                                );
                            } else {
                                assert!(ss >= 1 && ss <= 7, "Best predictor {}", ss);
                                let mut explicit_opts = opts;
                                explicit_opts.lossless_predictor =
                                    JPEG_Lossless_Predictor((ss - 1) as u8);
                                let explicit = save_jpeg_with(
                                    &work,
                                    90,
                                    JPEG_Subsampling::S444,
                                    JPEG_Profile::Lossless,
                                    explicit_opts,
                                );
                                assert!(
                                    explicit == buf,
                                    "Best predictor differs from explicit {}",
                                    ss
                                );
                            }
                            let load_opts = Options::NONE
                                .with(Options::do_not_expand_channels)
                                .with(Options::return_metadata);
                            match load_from_bytes(&buf, load_opts) {
                                Ok(out) => {
                                    assert!(
                                        out.width == work.width
                                            && out.height == work.height
                                            && out.channels == cases[ci].want
                                            && out.depth == depths[di],
                                        "lossless dims {:?}",
                                        (out.width, out.height, out.channels, out.depth)
                                    );
                                    let info = match &out.metadata {
                                        Some(v) => v,
                                        None => panic!("lossless metadata"),
                                    };
                                    let want_frame =
                                        if entropies[ei] == JPEG_Entropy_Coding::Arithmetic {
                                            JPEG_Marker::SOF11
                                        } else {
                                            JPEG_Marker::SOF3
                                        };
                                    assert!(
                                        info.frame_type == want_frame,
                                        "lossless frame {:?}",
                                        info.frame_type
                                    );
                                    let bytes = (work.depth / 8) as usize;
                                    let mut p = 0usize;
                                    while p < (work.width * work.height) as usize {
                                        let mut c = 0usize;
                                        while c < cases[ci].want as usize {
                                            let a = (p * work.channels as usize + c) * bytes;
                                            let b = (p * cases[ci].want as usize + c) * bytes;
                                            assert!(
                                                work.pixels[a] == out.pixels[b],
                                                "lossless pixel byte differs"
                                            );
                                            if bytes == 2 {
                                                assert!(
                                                    work.pixels[a + 1] == out.pixels[b + 1],
                                                    "lossless pixel high byte differs"
                                                );
                                            }
                                            c += 1;
                                        }
                                        p += 1;
                                    }
                                    let markers = count_markers(&buf);
                                    if rows_list[ri] > 0 {
                                        assert!(
                                            markers.1 == (work.height - 1) / rows_list[ri] as i32,
                                            "lossless RST count {}",
                                            markers.1
                                        );
                                    }
                                }
                                Err(err) => {
                                    panic!("lossless load failed: {:?} bytes {}", err, buf.len())
                                }
                            }
                            ri += 1;
                        }
                        ei += 1;
                    }
                    pi += 1;
                }
                ci += 1;
            }
            si += 1;
        }
        di += 1;
    }
    return;
}

#[test]
fn jpeg_save_color_spaces() {
    let spaces = [
        JPEG_Color_Space::Gray,
        JPEG_Color_Space::Gray_Alpha,
        JPEG_Color_Space::YCbCr,
        JPEG_Color_Space::RGB,
        JPEG_Color_Space::CMYK,
        JPEG_Color_Space::YCCK,
    ];
    let mut si = 0usize;
    while si < spaces.len() {
        let space = spaces[si];
        let mut channels = 1i32;
        while channels <= 4 {
            let accepts;
            if space == JPEG_Color_Space::Gray {
                accepts = true;
            } else if space == JPEG_Color_Space::Gray_Alpha {
                accepts = channels == 2 || channels == 4;
            } else if space == JPEG_Color_Space::YCbCr || space == JPEG_Color_Space::RGB {
                accepts = channels >= 3;
            } else {
                accepts = channels == 4;
            }
            let img = pattern_image(19, 13, channels, 7);
            if !accepts {
                let mut buf = Vec::new();
                let mut opts = Save_Options::default();
                opts.color_space = Some(space);
                match save_to_buffer(
                    &mut buf,
                    Some(&img),
                    Options::NONE,
                    90,
                    JPEG_Subsampling::S444,
                    JPEG_Profile::Baseline,
                    opts,
                ) {
                    Err(err) => assert!(
                        err == Error::Invalid_Color_Space,
                        "space {:?} x{}: {:?}",
                        space,
                        channels,
                        err
                    ),
                    Ok(()) => panic!("invalid color space accepted"),
                }
                channels += 1;
                continue;
            }
            let subs = [
                JPEG_Subsampling::S444,
                JPEG_Subsampling::S422,
                JPEG_Subsampling::S420,
            ];
            let mut subi = 0usize;
            while subi < subs.len() {
                let result = expect_save_modes("space", &img, 100, subs[subi], Some(space), 0);
                if subs[subi] == JPEG_Subsampling::S444
                    || (space != JPEG_Color_Space::YCbCr && space != JPEG_Color_Space::YCCK)
                {
                    assert!(
                        result.0 >= 38.0,
                        "space {:?} x{} {:?}: psnr {}",
                        space,
                        channels,
                        subs[subi],
                        result.0
                    );
                }
                subi += 1;
            }
            let mut buf = Vec::new();
            let mut opts = Save_Options::default();
            opts.color_space = Some(space);
            match save_to_buffer(
                &mut buf,
                Some(&img),
                Options::NONE,
                90,
                JPEG_Subsampling::S444,
                JPEG_Profile::Baseline,
                opts,
            ) {
                Ok(()) => {}
                Err(err) => panic!("space save {:?}", err),
            }
            let info_opts = Options::NONE
                .with(Options::return_metadata)
                .with(Options::do_not_decompress_image);
            match load_from_bytes(&buf, info_opts) {
                Ok(out) => {
                    let info = match &out.metadata {
                        Some(v) => v,
                        None => panic!("space metadata"),
                    };
                    assert!(
                        info.color_space == space,
                        "loaded color space {:?} want {:?}",
                        info.color_space,
                        space
                    );
                    let has_jfif = info.jfif_app0.is_some();
                    assert!(
                        has_jfif
                            == (space == JPEG_Color_Space::Gray
                                || space == JPEG_Color_Space::YCbCr),
                        "jfif presence"
                    );
                }
                Err(err) => panic!("space info load {:?}", err),
            }
            channels += 1;
        }
        si += 1;
    }
    return;
}

#[test]
fn jpeg_save_structure_and_restart() {
    let img = pattern_image(33, 21, 3, 7);
    let mut mi = 0usize;
    while mi < SAVE_MODES.len() {
        let mut buf = Vec::new();
        let mut opts = Save_Options::default();
        opts.entropy_coding = SAVE_MODES[mi].options.entropy_coding;
        match save_to_buffer(
            &mut buf,
            Some(&img),
            Options::NONE,
            90,
            JPEG_Subsampling::S420,
            SAVE_MODES[mi].profile,
            opts,
        ) {
            Ok(()) => {}
            Err(err) => panic!("structure save {:?}", err),
        }
        assert!(buf.len() >= 20, "structure too short");
        let head = [
            0xFFu8, 0xD8, 0xFF, 0xE0, 0, 0x10, b'J', b'F', b'I', b'F', 0, 1, 1,
        ];
        let mut hi = 0usize;
        while hi < head.len() {
            assert!(buf[hi] == head[hi], "header byte {}", hi);
            hi += 1;
        }
        assert!(
            buf[buf.len() - 2] == 0xFF && buf[buf.len() - 1] == 0xD9,
            "missing EOI"
        );
        let info_opts = Options::NONE
            .with(Options::return_metadata)
            .with(Options::do_not_decompress_image);
        match load_from_bytes(&buf, info_opts) {
            Ok(out) => {
                let info = match &out.metadata {
                    Some(v) => v,
                    None => panic!("structure metadata"),
                };
                assert!(info.jfif_app0.is_some(), "missing JFIF");
                let want = if SAVE_MODES[mi].profile == JPEG_Profile::Baseline {
                    JPEG_Marker::SOF0
                } else if SAVE_MODES[mi].profile == JPEG_Profile::Progressive {
                    if SAVE_MODES[mi].options.entropy_coding == JPEG_Entropy_Coding::Arithmetic {
                        JPEG_Marker::SOF10
                    } else {
                        JPEG_Marker::SOF2
                    }
                } else if SAVE_MODES[mi].options.entropy_coding == JPEG_Entropy_Coding::Arithmetic {
                    JPEG_Marker::SOF9
                } else {
                    JPEG_Marker::SOF1
                };
                assert!(
                    info.frame_type == want,
                    "frame type {:?} want {:?}",
                    info.frame_type,
                    want
                );
                assert!(info.color_space == JPEG_Color_Space::YCbCr, "color space");
            }
            Err(err) => panic!("structure info load {:?}", err),
        }
        let mut opts = Save_Options::default();
        opts.entropy_coding = SAVE_MODES[mi].options.entropy_coding;
        opts.restart_interval_rows = 1;
        let mut buf = Vec::new();
        match save_to_buffer(
            &mut buf,
            Some(&img),
            Options::NONE,
            90,
            JPEG_Subsampling::S420,
            SAVE_MODES[mi].profile,
            opts,
        ) {
            Ok(()) => {}
            Err(err) => panic!("restart save {:?}", err),
        }
        let markers = count_markers(&buf);
        assert!(markers.0 >= 1, "no DRI");
        assert!(markers.1 >= 1, "no RST");
        mi += 1;
    }
    let wide = pattern_image(9000, 16, 1, 7);
    let mut opts = Save_Options::default();
    opts.restart_interval_rows = 65535;
    let mut buf = Vec::new();
    match save_to_buffer(
        &mut buf,
        Some(&wide),
        Options::NONE,
        90,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        opts,
    ) {
        Ok(()) => {}
        Err(err) => panic!("wide restart save {:?}", err),
    }
    let mut interval = -1i32;
    let mut i = 0usize;
    while i + 5 < buf.len() {
        if buf[i] == 0xFF && buf[i + 1] == 0xDD {
            interval = ((buf[i + 4] as i32) << 8) | buf[i + 5] as i32;
            break;
        }
        i += 1;
    }
    assert!(
        interval == 65535 / 1125 * 1125,
        "restart interval {}",
        interval
    );
    return;
}

#[test]
fn jpeg_coefficients_and_segments_roundtrip() {
    let w = 67i32;
    let h = 53i32;
    let mut pixels = vec![0u8; (w * h * 3) as usize];
    let mut y = 0i32;
    while y < h {
        let mut x = 0i32;
        while x < w {
            let index = ((y * w + x) * 3) as usize;
            pixels[index] = (x * 255 / (w - 1)) as u8;
            pixels[index + 1] = (y * 255 / (h - 1)) as u8;
            pixels[index + 2] = ((x + y) * 255 / (w + h - 2)) as u8;
            x += 1;
        }
        y += 1;
    }
    let mut img = Image::default();
    img.width = w;
    img.height = h;
    img.channels = 3;
    img.depth = 8;
    img.pixels = pixels;
    let com_payload = b"\x6fdin-test".to_vec();
    let exif_payload = vec![b'E', b'x', b'i', b'f', 0, 0, b'M', b'M', 0, 42];
    let extras = [
        JPEG_Segment {
            marker: JPEG_Marker::APP1,
            payload: exif_payload.clone(),
        },
        JPEG_Segment {
            marker: JPEG_Marker::COM,
            payload: com_payload.clone(),
        },
    ];
    let subs = [
        JPEG_Subsampling::S444,
        JPEG_Subsampling::S422,
        JPEG_Subsampling::S420,
    ];
    let src_profiles = [JPEG_Profile::Baseline, JPEG_Profile::Progressive];
    let mut si = 0usize;
    while si < subs.len() {
        let mut pi = 0usize;
        while pi < src_profiles.len() {
            let mut opts = Save_Options::default();
            opts.extra_segments = &extras;
            let mut src_buf = Vec::new();
            match save_to_buffer(
                &mut src_buf,
                Some(&img),
                Options::NONE,
                85,
                subs[si],
                src_profiles[pi],
                opts,
            ) {
                Ok(()) => {}
                Err(err) => panic!("coeff save {:?}", err),
            }
            let reference = match load_from_bytes(&src_buf, Options::NONE) {
                Ok(v) => v,
                Err(err) => panic!("coeff ref load {:?}", err),
            };
            let mut dct = match load_coefficients_from_bytes(&src_buf) {
                Ok(v) => v,
                Err(err) => panic!("coeff load {:?}", err),
            };
            assert!(
                QUANT_LUMA[0] == 16 && QUANT_CHROMA[0] == 17,
                "quant constants"
            );
            let mut has_exif = false;
            let mut has_com = false;
            let mut i = 0usize;
            while i < dct.segments.len() {
                if dct.segments[i].marker == JPEG_Marker::APP1
                    && dct.segments[i].payload == exif_payload
                {
                    has_exif = true;
                }
                if dct.segments[i].marker == JPEG_Marker::COM
                    && dct.segments[i].payload == com_payload
                {
                    has_com = true;
                }
                i += 1;
            }
            assert!(has_exif && has_com, "segments missing");
            let dst_profiles = [JPEG_Profile::Baseline, JPEG_Profile::Progressive];
            let mut dpi = 0usize;
            while dpi < dst_profiles.len() {
                let mut dst_opts = Save_Options::default();
                dst_opts.entropy_coding = JPEG_Entropy_Coding::Huffman_Optimized;
                dst_opts.extra_segments = &extras[..1];
                let mut out_buf = Vec::new();
                match save_coefficients_to_buffer(
                    &mut out_buf,
                    Some(&dct),
                    dst_profiles[dpi],
                    dst_opts,
                ) {
                    Ok(()) => {}
                    Err(err) => panic!("coeff reencode {:?}", err),
                }
                match load_from_bytes(&out_buf, Options::NONE) {
                    Ok(dec) => assert!(
                        reference.pixels == dec.pixels,
                        "coeff decoded pixels differ"
                    ),
                    Err(err) => panic!("coeff reencode load {:?}", err),
                }
                dpi += 1;
            }
            let _ = &mut dct;
            pi += 1;
        }
        si += 1;
    }
    let mut base_buf = Vec::new();
    match save_to_buffer(
        &mut base_buf,
        Some(&img),
        Options::NONE,
        85,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("base save {:?}", err),
    }
    let mut dct = match load_coefficients_from_bytes(&base_buf) {
        Ok(v) => v,
        Err(err) => panic!("base coeff load {:?}", err),
    };
    dct.components[2].quant[0] = dct.components[2].quant[0].wrapping_add(1);
    let dst_profiles = [JPEG_Profile::Baseline, JPEG_Profile::Progressive];
    let mut dpi = 0usize;
    while dpi < dst_profiles.len() {
        let mut opts = Save_Options::default();
        opts.entropy_coding = JPEG_Entropy_Coding::Huffman_Optimized;
        let mut out_buf = Vec::new();
        match save_coefficients_to_buffer(&mut out_buf, Some(&dct), dst_profiles[dpi], opts) {
            Ok(()) => {}
            Err(err) => panic!("quant save {:?}", err),
        }
        match load_coefficients_from_bytes(&out_buf) {
            Ok(reloaded) => {
                let mut i = 0usize;
                while i < 3 {
                    assert!(
                        reloaded.components[i].quant == dct.components[i].quant,
                        "quant roundtrip {}",
                        i
                    );
                    i += 1;
                }
            }
            Err(err) => panic!("quant reload {:?}", err),
        }
        match load_from_bytes(&out_buf, Options::NONE) {
            Ok(dec) => assert!(
                dec.width == w && dec.height == h && dec.channels == 3 && dec.depth == 8,
                "quant dims"
            ),
            Err(err) => panic!("quant decode {:?}", err),
        }
        dpi += 1;
    }
    let bad_marker = [JPEG_Segment {
        marker: JPEG_Marker::SOI,
        payload: com_payload.clone(),
    }];
    let mut bad_marker_opts = Save_Options::default();
    bad_marker_opts.extra_segments = &bad_marker;
    let mut buf = Vec::new();
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        90,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        bad_marker_opts,
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "bad marker {:?}", err),
        Ok(()) => panic!("bad marker accepted"),
    }
    let oversized = vec![0u8; SEGMENT_MAX_SIZE + 1];
    let bad_size = [JPEG_Segment {
        marker: JPEG_Marker::COM,
        payload: oversized,
    }];
    let mut bad_size_opts = Save_Options::default();
    bad_size_opts.extra_segments = &bad_size;
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        90,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        bad_size_opts,
    ) {
        Err(err) => assert!(err == Error::Invalid_Input_Image, "bad size {:?}", err),
        Ok(()) => panic!("bad size accepted"),
    }
    match save_coefficients_to_buffer(
        &mut buf,
        Some(&dct),
        JPEG_Profile::Baseline,
        bad_marker_opts,
    ) {
        Err(err) => assert!(
            err == Error::Unsupported_Option,
            "coeff bad marker {:?}",
            err
        ),
        Ok(()) => panic!("coeff bad marker accepted"),
    }
    match save_coefficients_to_buffer(&mut buf, Some(&dct), JPEG_Profile::Baseline, bad_size_opts) {
        Err(err) => assert!(
            err == Error::Invalid_Input_Image,
            "coeff bad size {:?}",
            err
        ),
        Ok(()) => panic!("coeff bad size accepted"),
    }
    let mut wide_dct = dct.clone();
    wide_dct.components[0].quant[63] = 300;
    match save_coefficients_to_buffer(
        &mut buf,
        Some(&wide_dct),
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "wide baseline {:?}", err),
        Ok(()) => panic!("wide baseline accepted"),
    }
    match save_coefficients_to_buffer(
        &mut buf,
        Some(&wide_dct),
        JPEG_Profile::Extended,
        Save_Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("wide extended {:?}", err),
    }
    let mut zero_dct = dct.clone();
    zero_dct.components[0].quant[0] = 0;
    match save_coefficients_to_buffer(
        &mut buf,
        Some(&zero_dct),
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Input_Image, "zero quant {:?}", err),
        Ok(()) => panic!("zero quant accepted"),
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
    let chunk: usize;
    let seekable: bool;
    if kind == 1 {
        chunk = 8192;
        seekable = true;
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

fn expect_stream_loads_jpeg(
    name: &str,
    data: &[u8],
    options: Options,
    want: &Result<Image, Error>,
) {
    let kinds = [0u8, 1, 2, 3];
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
                        "{} kind {}: dims {:?}",
                        name,
                        kinds[ki],
                        (img.width, img.height, img.channels, img.depth)
                    );
                    assert!(
                        img.pixels == want_img.pixels,
                        "{} kind {}: pixels differ",
                        name,
                        kinds[ki]
                    );
                }
                Err(err) => panic!("{} kind {}: load failed {:?}", name, kinds[ki], err),
            },
            Err(want_err) => match got {
                Ok(_) => panic!(
                    "{} kind {}: expected {:?}, got success",
                    name, kinds[ki], want_err
                ),
                Err(err) => assert!(
                    err == *want_err,
                    "{} kind {}: got {:?}, want {:?}",
                    name,
                    kinds[ki],
                    err,
                    want_err
                ),
            },
        }
        ki += 1;
    }
    return;
}

fn find_jpeg_segment(data: &[u8], marker: u8) -> i32 {
    let mut i = 2i32;
    while (i as usize) + 4 <= data.len() && data[i as usize] == 0xFF {
        if data[(i + 1) as usize] == marker {
            return i;
        }
        if data[(i + 1) as usize] == 0xDA {
            break;
        }
        let length = ((data[(i + 2) as usize] as i32) << 8) | data[(i + 3) as usize] as i32;
        i += 2 + length;
    }
    return -1;
}

fn save_jpeg_with(
    img: &Image,
    quality: i32,
    subsampling: JPEG_Subsampling,
    profile: JPEG_Profile,
    opts: Save_Options<'_>,
) -> Vec<u8> {
    let mut buf = Vec::new();
    match save_to_buffer(
        &mut buf,
        Some(img),
        Options::NONE,
        quality,
        subsampling,
        profile,
        opts,
    ) {
        Ok(()) => return buf,
        Err(err) => panic!("save failed: {:?}", err),
    }
}

#[test]
fn jpeg_stream_loads_and_dnl() {
    let img = pattern_image(17, 9, 3, 7);
    let orig = save_jpeg_with(
        &img,
        90,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    );
    let want = match load_from_bytes(&orig, Options::NONE) {
        Ok(v) => v,
        Err(err) => panic!("normal load failed {:?}", err),
    };
    expect_stream_loads_jpeg("baseline", &orig, Options::NONE, &Ok(want.clone()));

    let sof = find_jpeg_segment(&orig, 0xC0);
    assert!(sof > 0, "no SOF0");
    let sos = find_jpeg_segment(&orig, 0xDA);
    assert!(sos > 0, "no SOS");
    let insert_at = orig.len() - 2;
    let height = 9u16;
    let mut dnl = Vec::new();
    dnl.extend_from_slice(&orig[..insert_at]);
    dnl.extend_from_slice(&[
        0xFF,
        0xDC,
        0x00,
        0x04,
        (height >> 8) as u8,
        (height & 0xff) as u8,
    ]);
    dnl.extend_from_slice(&orig[insert_at..]);
    let dnl_patched = dnl.clone();
    // patch SOF height to zero
    let mut dnl_zero_height = dnl_patched.clone();
    dnl_zero_height[(sof + 5) as usize] = 0;
    dnl_zero_height[(sof + 6) as usize] = 0;

    match load_from_bytes(&dnl_zero_height, Options::NONE) {
        Ok(dec) => {
            assert!(dec.height == 9, "dnl height {}", dec.height);
            assert!(dec.pixels == want.pixels, "dnl pixels differ");
        }
        Err(err) => panic!("dnl load failed {:?}", err),
    }
    // info option leaves height zero
    let info_opts = Options::NONE.with(Options::info);
    match load_from_bytes(&dnl_zero_height, info_opts) {
        Ok(info_img) => assert!(info_img.height == 0, "dnl info height {}", info_img.height),
        Err(err) => panic!("dnl info failed {:?}", err),
    }
    // non-seekable one-byte stream must fail
    let mut ctx = stream_test_context(2, &dnl_zero_height);
    let got = load_from_context(&mut ctx, Options::NONE);
    destroy_context(&mut ctx);
    match got {
        Err(err) => assert!(
            err == Error::DNL_Requires_Seekable_Stream,
            "dnl nonseekable {:?}",
            err
        ),
        Ok(_) => panic!("dnl nonseekable accepted"),
    }
    // seekable odd chunk stream succeeds
    let mut ctx = stream_test_context(3, &dnl_zero_height);
    let got = load_from_context(&mut ctx, Options::NONE);
    destroy_context(&mut ctx);
    match got {
        Ok(dec) => assert!(
            dec.height == 9 && dec.pixels == want.pixels,
            "dnl seekable differ"
        ),
        Err(err) => panic!("dnl seekable failed {:?}", err),
    }
    // missing DNL marker
    let mut missing = Vec::new();
    missing.extend_from_slice(&orig[..insert_at]);
    missing.extend_from_slice(&orig[insert_at..]);
    let mut missing_zero = missing.clone();
    missing_zero[(sof + 5) as usize] = 0;
    missing_zero[(sof + 6) as usize] = 0;
    match load_from_bytes(&missing_zero, Options::NONE) {
        Err(err) => assert!(err == Error::Missing_DNL_Marker, "missing dnl {:?}", err),
        Ok(_) => panic!("missing dnl accepted"),
    }
    // zero height in DNL
    let mut zero_dnl = dnl_zero_height.clone();
    let marker_at = insert_at;
    zero_dnl[marker_at + 4] = 0;
    zero_dnl[marker_at + 5] = 0;
    match load_from_bytes(&zero_dnl, Options::NONE) {
        Err(err) => assert!(err == Error::Invalid_Image_Dimensions, "zero dnl {:?}", err),
        Ok(_) => panic!("zero dnl accepted"),
    }
    // bad DNL length
    let mut bad_len = dnl_zero_height.clone();
    bad_len[marker_at + 3] = 5;
    match load_from_bytes(&bad_len, Options::NONE) {
        Err(err) => assert!(err == Error::Corrupt, "bad dnl len {:?}", err),
        Ok(_) => panic!("bad dnl len accepted"),
    }
    return;
}

#[test]
fn jpeg_save_wide_synthetic() {
    let channels_list = [1i32, 3, 4];
    let modes = [
        (JPEG_Profile::Extended, JPEG_Entropy_Coding::Huffman),
        (
            JPEG_Profile::Extended,
            JPEG_Entropy_Coding::Huffman_Optimized,
        ),
        (JPEG_Profile::Progressive, JPEG_Entropy_Coding::Huffman),
        (JPEG_Profile::Extended, JPEG_Entropy_Coding::Arithmetic),
        (JPEG_Profile::Progressive, JPEG_Entropy_Coding::Arithmetic),
    ];
    let mut chi = 0usize;
    while chi < channels_list.len() {
        let channels = channels_list[chi];
        let w = 17i32;
        let h = 9i32;
        let mut img = Image::default();
        img.width = w;
        img.height = h;
        img.channels = channels;
        img.depth = 16;
        img.pixels = vec![0u8; (w * h * channels * 2) as usize];
        let count = (w * h * channels) as usize;
        let mut i = 0usize;
        while i < count {
            let x = (i as i32 / channels) % w;
            let y = (i as i32 / channels) / w;
            let c = (i as i32) % channels;
            let sample = ((x * 61 + y * 17 + c * 900) & 4095) << 4;
            image::write_u16_sample(&mut img.pixels, i, sample as u16);
            i += 1;
        }
        let want_channels: usize = if channels <= 2 { 1 } else { 3 };
        let pixels = (w * h) as usize;
        let mut expected = vec![0u16; pixels * want_channels];
        let mut pi = 0usize;
        while pi < pixels {
            let mut c = 0usize;
            while c < want_channels {
                let sample_index = pi * channels as usize + c;
                expected[pi * want_channels + c] =
                    image::read_u16_sample(&img.pixels, sample_index) >> 4;
                c += 1;
            }
            pi += 1;
        }
        let mut mi = 0usize;
        while mi < modes.len() {
            let mut opts = Save_Options::default();
            opts.entropy_coding = modes[mi].1;
            let buf = save_jpeg_with(&img, 90, JPEG_Subsampling::S444, modes[mi].0, opts);
            let (_dqt_len, dqt_precision) = dqt_info(&buf);
            assert!(dqt_precision == 0, "q90 dqt precision {}", dqt_precision);
            let (marker, precision) = frame_header(&buf);
            let mut want_marker = if modes[mi].0 == JPEG_Profile::Progressive {
                0xC2
            } else {
                0xC1
            };
            if modes[mi].1 == JPEG_Entropy_Coding::Arithmetic {
                want_marker += 8;
            }
            assert!(
                marker == want_marker && precision == 12,
                "wide frame {:02X} @{}",
                marker,
                precision
            );
            let load_opts = Options::NONE.with(Options::do_not_expand_channels);
            match load_from_bytes(&buf, load_opts) {
                Ok(dec) => {
                    assert!(
                        dec.width == w
                            && dec.height == h
                            && dec.channels == want_channels as i32
                            && dec.depth == 16,
                        "wide dims {:?}",
                        (dec.width, dec.height, dec.channels, dec.depth)
                    );
                    let mut sum_sq = 0.0f64;
                    let mut worst = 0i32;
                    let mut j = 0usize;
                    let expected_count = expected.len();
                    while j < expected_count {
                        let got = image::read_u16_sample(&dec.pixels, j) as i32;
                        let want = expected[j] as i32;
                        let d = (got - want).abs();
                        if d > worst {
                            worst = d;
                        }
                        sum_sq += (d * d) as f64;
                        j += 1;
                    }
                    let mse = sum_sq / expected_count as f64;
                    let p = if mse == 0.0 {
                        99.0
                    } else {
                        10.0 * (4095.0f64 * 4095.0 / mse).log10()
                    };
                    assert!(
                        p >= 50.0,
                        "wide mode {} channels {} psnr {} worst {}",
                        mi,
                        channels,
                        p,
                        worst
                    );
                    expect_stream_loads_jpeg("wide", &buf, load_opts, &Ok(dec));
                }
                Err(err) => panic!("wide load failed {:?} bytes {}", err, buf.len()),
            }
            mi += 1;
        }
        chi += 1;
    }
    // sample scaling check: 12-bit to 16-bit replication
    let mut img = Image::default();
    img.width = 8;
    img.height = 4;
    img.channels = 1;
    img.depth = 16;
    img.pixels = vec![0u8; 8 * 4 * 2];
    let mut i = 0usize;
    while i < 32 {
        let v = ((i as u32 * 127) & 4095) << 4;
        image::write_u16_sample(&mut img.pixels, i, v as u16);
        i += 1;
    }
    let buf = save_jpeg_with(
        &img,
        100,
        JPEG_Subsampling::S444,
        JPEG_Profile::Extended,
        Save_Options::default(),
    );
    let raw = match load_from_bytes(&buf, Options::NONE.with(Options::do_not_expand_channels)) {
        Ok(v) => v,
        Err(err) => panic!("scaling raw load {:?}", err),
    };
    let scaled = match load_from_bytes(&buf, Options::NONE.with(Options::do_not_expand_grayscale)) {
        Ok(v) => v,
        Err(err) => panic!("scaling scaled load {:?}", err),
    };
    let mut i = 0usize;
    while i < 32 {
        let r = image::read_u16_sample(&raw.pixels, i) as u32;
        let s = image::read_u16_sample(&scaled.pixels, i) as u32;
        let replicated = replicate_bits(r, 12, 16);
        assert!(
            s == replicated,
            "sample scaling {} rather than {}",
            s,
            replicated
        );
        i += 1;
    }
    return;
}

fn replicate_bits(v: u32, from: i32, to: i32) -> u32 {
    let mut out: u32 = 0;
    let mut bits = to;
    while bits > 0 {
        if bits >= from {
            out |= v << ((bits - from) as u32);
            bits -= from;
        } else {
            out |= v >> ((from - bits) as u32);
            bits = 0;
        }
    }
    return out;
}

#[test]
fn jpeg_gray_alpha_modes() {
    let img = pattern_image(17, 9, 2, 7);
    let load_opts = Options::NONE.with(Options::do_not_expand_channels);
    let mut ga_save_opts = Save_Options::default();
    ga_save_opts.color_space = Some(JPEG_Color_Space::Gray_Alpha);
    let ga_buf = save_jpeg_with(
        &img,
        100,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        ga_save_opts,
    );
    let raw = match load_from_bytes(&ga_buf, load_opts) {
        Ok(v) => v,
        Err(err) => panic!("gray alpha raw {:?}", err),
    };
    assert!(
        raw.channels == 2 && raw.depth == 8,
        "gray alpha raw dims {:?}",
        (raw.channels, raw.depth)
    );
    let pixels = (raw.width * raw.height) as usize;
    let cases = [
        (Options::NONE, 4i32, 0i32),
        (Options::NONE.with(Options::alpha_drop_if_present), 3, 0),
        (Options::NONE.with(Options::alpha_premultiply), 4, 1),
        (Options::NONE.with(Options::alpha_add_if_missing), 4, 0),
    ];
    let buf = ga_buf.clone();
    let mut ci = 0usize;
    while ci < cases.len() {
        match load_from_bytes(&buf, cases[ci].0) {
            Ok(out) => {
                assert!(
                    out.channels == cases[ci].1 && out.depth == 8,
                    "gray alpha case {} dims",
                    ci
                );
                let mut j = 0usize;
                while j < pixels {
                    let g = raw.pixels[j * 2] as u32;
                    let a = raw.pixels[j * 2 + 1] as u32;
                    let mut want_g = g;
                    if cases[ci].2 == 1 {
                        want_g = (g * a + 127) / 255;
                    }
                    let p = j * cases[ci].1 as usize;
                    assert!(
                        out.pixels[p] as u32 == want_g,
                        "gray alpha case {} pixel {}",
                        ci,
                        j
                    );
                    assert!(
                        out.pixels[p + 1] as u32 == want_g,
                        "gray alpha case {} g {}",
                        ci,
                        j
                    );
                    assert!(
                        out.pixels[p + 2] as u32 == want_g,
                        "gray alpha case {} b {}",
                        ci,
                        j
                    );
                    if cases[ci].1 == 4 {
                        assert!(
                            out.pixels[p + 3] as u32 == a,
                            "gray alpha case {} alpha {}",
                            ci,
                            j
                        );
                    }
                    j += 1;
                }
            }
            Err(err) => panic!("gray alpha case {} load {:?}", ci, err),
        }
        ci += 1;
    }
    return;
}

#[test]
fn jpeg_save_invalid_options() {
    let mut buf = Vec::new();
    let img = pattern_image(4, 4, 3, 7);
    match save_to_buffer(
        &mut buf,
        None,
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Input_Image, "nil img {:?}", err),
        Ok(()) => panic!("nil img accepted"),
    }
    let mut bad = img.clone();
    bad.width = 0;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Image_Dimensions, "width 0 {:?}", err),
        Ok(()) => panic!("width 0 accepted"),
    }
    bad = img.clone();
    bad.height = 0;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Image_Dimensions, "height 0 {:?}", err),
        Ok(()) => panic!("height 0 accepted"),
    }
    bad = img.clone();
    bad.width = 65536;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(
            err == Error::Invalid_Image_Dimensions,
            "width 65536 {:?}",
            err
        ),
        Ok(()) => panic!("width 65536 accepted"),
    }
    bad = img.clone();
    bad.channels = 0;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(
            err == Error::Invalid_Number_Of_Channels,
            "channels 0 {:?}",
            err
        ),
        Ok(()) => panic!("channels 0 accepted"),
    }
    bad = img.clone();
    bad.channels = 5;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(
            err == Error::Invalid_Number_Of_Channels,
            "channels 5 {:?}",
            err
        ),
        Ok(()) => panic!("channels 5 accepted"),
    }
    bad = img.clone();
    bad.depth = 16;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(
            err == Error::Invalid_Image_Depth,
            "depth 16 baseline {:?}",
            err
        ),
        Ok(()) => panic!("depth 16 baseline accepted"),
    }
    bad = img.clone();
    bad.depth = 1;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Image_Depth, "depth 1 {:?}", err),
        Ok(()) => panic!("depth 1 accepted"),
    }
    bad = img.clone();
    bad.width = 5;
    match save_to_buffer(
        &mut buf,
        Some(&bad),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Input_Image, "pixels {:?}", err),
        Ok(()) => panic!("pixels accepted"),
    }
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        0,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "quality 0 {:?}", err),
        Ok(()) => panic!("quality 0 accepted"),
    }
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        101,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "quality 101 {:?}", err),
        Ok(()) => panic!("quality 101 accepted"),
    }
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        75,
        JPEG_Subsampling(3),
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "subsampling 3 {:?}", err),
        Ok(()) => panic!("subsampling 3 accepted"),
    }
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile(9),
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "profile 9 {:?}", err),
        Ok(()) => panic!("profile 9 accepted"),
    }
    let mut opts = Save_Options::default();
    opts.entropy_coding = JPEG_Entropy_Coding(9);
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        opts,
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "entropy 9 {:?}", err),
        Ok(()) => panic!("entropy 9 accepted"),
    }
    let mut opts = Save_Options::default();
    opts.lossless_predictor = JPEG_Lossless_Predictor(9);
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        opts,
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "predictor 9 {:?}", err),
        Ok(()) => panic!("predictor 9 accepted"),
    }
    let mut opts = Save_Options::default();
    opts.color_space = Some(JPEG_Color_Space(9));
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        opts,
    ) {
        Err(err) => assert!(err == Error::Invalid_Color_Space, "color space 9 {:?}", err),
        Ok(()) => panic!("color space 9 accepted"),
    }
    let mut opts = Save_Options::default();
    opts.entropy_coding = JPEG_Entropy_Coding::Arithmetic;
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        opts,
    ) {
        Err(err) => assert!(
            err == Error::Unsupported_Option,
            "arithmetic baseline {:?}",
            err
        ),
        Ok(()) => panic!("arithmetic baseline accepted"),
    }
    let lossless_opts = Save_Options::default();
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        lossless_opts,
    ) {
        Ok(()) => {}
        Err(err) => panic!("lossless valid failed {:?}", err),
    }
    let mut opts = Save_Options::default();
    opts.color_space = Some(JPEG_Color_Space::YCbCr);
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        opts,
    ) {
        Err(err) => assert!(err == Error::Unsupported_Option, "lossless ycbcr {:?}", err),
        Ok(()) => panic!("lossless ycbcr accepted"),
    }
    let mut opts = Save_Options::default();
    opts.color_space = Some(JPEG_Color_Space::Gray);
    match save_to_buffer(
        &mut buf,
        Some(&img),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        opts,
    ) {
        Err(err) => assert!(
            err == Error::Unsupported_Option,
            "lossless gray on rgb {:?}",
            err
        ),
        Ok(()) => panic!("lossless gray on rgb accepted"),
    }
    let wide = pattern_image(4, 4, 4, 7);
    let mut wide16 = wide.clone();
    wide16.depth = 16;
    wide16.pixels = Vec::new();
    let mut i = 0usize;
    while i < wide.pixels.len() {
        wide16.pixels.push(wide.pixels[i]);
        wide16.pixels.push(wide.pixels[i]);
        i += 1;
    }
    match save_to_buffer(
        &mut buf,
        Some(&wide16),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Invalid_Image_Depth, "wide baseline {:?}", err),
        Ok(()) => panic!("wide baseline accepted"),
    }
    match save_to_buffer(
        &mut buf,
        Some(&wide16),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        Save_Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("wide lossless failed {:?}", err),
    }
    let mut opts = Save_Options::default();
    opts.color_space = Some(JPEG_Color_Space::Gray_Alpha);
    match save_to_buffer(
        &mut buf,
        Some(&wide16),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        opts,
    ) {
        Err(err) => assert!(
            err == Error::Unsupported_Option,
            "lossless gray alpha on wide {:?}",
            err
        ),
        Ok(()) => panic!("lossless gray alpha on wide accepted"),
    }
    let mut opts = Save_Options::default();
    opts.color_space = Some(JPEG_Color_Space::YCCK);
    match save_to_buffer(
        &mut buf,
        Some(&wide16),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        opts,
    ) {
        Err(err) => assert!(
            err == Error::Unsupported_Option,
            "lossless ycck on wide {:?}",
            err
        ),
        Ok(()) => panic!("lossless ycck on wide accepted"),
    }
    let mut bad_depth = img.clone();
    bad_depth.depth = 16;
    match save_to_buffer(
        &mut buf,
        Some(&bad_depth),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        Save_Options::default(),
    ) {
        Err(err) => assert!(
            err == Error::Invalid_Input_Image,
            "lossless depth mismatch {:?}",
            err
        ),
        Ok(()) => panic!("lossless depth mismatch accepted"),
    }
    match save_to_buffer(
        &mut buf,
        Some(&bad_depth),
        Options::NONE,
        75,
        JPEG_Subsampling::S444,
        JPEG_Profile::Extended,
        Save_Options::default(),
    ) {
        Err(err) => assert!(
            err == Error::Invalid_Input_Image,
            "extended depth mismatch {:?}",
            err
        ),
        Ok(()) => panic!("extended depth mismatch accepted"),
    }
    return;
}

#[test]
fn jpeg_lossless_error_patches() {
    let img = pattern_image(9, 7, 3, 7);
    let mut opts = Save_Options::default();
    opts.lossless_predictor = JPEG_Lossless_Predictor::Left;
    let base = save_jpeg_with(
        &img,
        90,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        opts,
    );
    let sos = find_jpeg_segment(&base, 0xDA);
    let sof = find_jpeg_segment(&base, 0xC3);
    assert!(sos > 0 && sof > 0, "markers missing");
    let patches = [
        (
            sos as usize,
            2 + 2 + 1 + 2 * 3,
            0u8,
            Error::Invalid_Scan_Parameters,
        ),
        (
            sos as usize,
            2 + 2 + 1 + 2 * 3,
            8,
            Error::Invalid_Scan_Parameters,
        ),
        (
            sos as usize,
            2 + 2 + 1 + 2 * 3 + 1,
            1,
            Error::Invalid_Scan_Parameters,
        ),
        (
            sos as usize,
            2 + 2 + 1 + 2 * 3 + 2,
            0x10,
            Error::Invalid_Scan_Parameters,
        ),
        (
            sos as usize,
            2 + 2 + 1 + 2 * 3 + 2,
            12,
            Error::Invalid_Scan_Parameters,
        ),
        (sof as usize, 2 + 2, 1, Error::Invalid_Frame_Bit_Depth_Combo),
        (
            sof as usize,
            2 + 2,
            17,
            Error::Invalid_Frame_Bit_Depth_Combo,
        ),
        (sof as usize, 2 + 2 + 1, 0x40, Error::Missing_Image_Data),
    ];
    let mut pi = 0usize;
    while pi < patches.len() {
        let mut data = base.clone();
        data[patches[pi].0 + patches[pi].1] = patches[pi].2;
        let result = load_from_bytes(&data, Options::NONE);
        match result {
            Err(err) => assert!(
                err == patches[pi].3,
                "patch {} got {:?} want {:?}",
                pi,
                err,
                patches[pi].3
            ),
            Ok(_) => panic!("patch {} accepted", pi),
        }
        pi += 1;
    }
    let mut wide = Image::default();
    wide.width = 8;
    wide.height = 8;
    wide.channels = 3;
    wide.depth = 16;
    wide.pixels = vec![0u8; 8 * 8 * 3 * 2];
    let mut w = 0usize;
    while w < 8 * 8 * 3 {
        image::write_u16_sample(&mut wide.pixels, w, 0x8000);
        w += 1;
    }
    let ext = save_jpeg_with(
        &wide,
        90,
        JPEG_Subsampling::S444,
        JPEG_Profile::Extended,
        Save_Options::default(),
    );
    let sof1 = find_jpeg_segment(&ext, 0xC1);
    assert!(sof1 > 0, "no SOF1");
    let mut data = ext.clone();
    data[(sof1 + 1) as usize] = 0xC0;
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(
            err == Error::Invalid_Frame_Bit_Depth_Combo,
            "wrong frame patch {:?}",
            err
        ),
        Ok(_) => panic!("wrong frame patch accepted"),
    }
    let mut data = ext.clone();
    data[(sof1 + 4) as usize] = 10;
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(
            err == Error::Invalid_Frame_Bit_Depth_Combo,
            "precision patch {:?}",
            err
        ),
        Ok(_) => panic!("precision patch accepted"),
    }
    let gray = pattern_image(8, 8, 1, 7);
    let gray_buf = save_jpeg_with(
        &gray,
        90,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        Save_Options::default(),
    );
    let gray_sof = find_jpeg_segment(&gray_buf, 0xC3);
    assert!(gray_sof > 0, "gray SOF3 missing");
    let mut data = gray_buf.clone();
    data[(gray_sof + 7) as usize] = 0x40;
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(
            err == Error::Missing_Image_Data,
            "gray width patch {:?}",
            err
        ),
        Ok(_) => panic!("gray width patch accepted"),
    }
    let mut restart_opts = Save_Options::default();
    restart_opts.restart_interval_rows = 1;
    let restart_base = save_jpeg_with(
        &img,
        90,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        restart_opts,
    );
    let dri = find_jpeg_segment(&restart_base, 0xDD);
    assert!(dri > 0, "lossless DRI missing");
    let mut data = restart_base.clone();
    data[(dri + 2 + 2 + 1) as usize] = 30;
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(
            err == Error::Invalid_Scan_Parameters,
            "lossless DRI patch {:?}",
            err
        ),
        Ok(_) => panic!("lossless DRI patch accepted"),
    }
    return;
}

fn leak_segment(buf: &mut Vec<u8>, marker: u8, payload: &[u8]) {
    let length = payload.len() + 2;
    buf.push(0xFF);
    buf.push(marker);
    buf.push(((length >> 8) & 0xFF) as u8);
    buf.push((length & 0xFF) as u8);
    buf.extend_from_slice(payload);
    return;
}

#[test]
fn jpeg_metadata_segments() {
    let img = pattern_image(16, 16, 3, 7);
    let mut saved = save_jpeg_with(
        &img,
        80,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    );
    let mut insert_at = 2usize;
    if saved.len() > 6 && saved[2] == 0xFF && saved[3] == 0xE0 {
        let length = ((saved[4] as usize) << 8) | saved[5] as usize;
        insert_at = 4 + length;
    }
    let mut thumbnail = [0u8; 12];
    let mut i = 0usize;
    while i < 12 {
        thumbnail[i] = (i * 19) as u8;
        i += 1;
    }
    let mut jfif = Vec::new();
    jfif.extend_from_slice(b"JFIF\0");
    jfif.extend_from_slice(&[1, 2, 0, 0, 1, 0, 1, 2, 2]);
    jfif.extend_from_slice(&thumbnail);
    let mut jfxx_rgb = Vec::new();
    jfxx_rgb.extend_from_slice(b"JFXX\0");
    jfxx_rgb.extend_from_slice(&[0x13, 2, 1]);
    jfxx_rgb.extend_from_slice(&thumbnail[..6]);
    let jfxx_jpeg = b"JFXX\0\x10\xff\xd8\xff\xd9";
    let exif_le = b"Exif\0\0II\x2a\x00\x08\x00\x00\x00";
    let exif_be = b"Exif\0\0MM\x00\x2a\x00\x00\x00\x08";
    let comment = b"\x4fdin was here";
    let mut data = Vec::new();
    data.extend_from_slice(&saved[..insert_at]);
    leak_segment(&mut data, 0xE0, &jfif);
    leak_segment(&mut data, 0xE0, &jfxx_rgb);
    leak_segment(&mut data, 0xE0, jfxx_jpeg);
    leak_segment(&mut data, 0xE1, exif_le);
    leak_segment(&mut data, 0xE1, exif_be);
    leak_segment(&mut data, 0xFE, comment);
    data.extend_from_slice(&saved[insert_at..]);
    saved = data;
    let opts = Options::NONE.with(Options::return_metadata);
    match load_from_bytes(&saved, opts) {
        Ok(img_out) => {
            let info = match &img_out.metadata {
                Some(v) => v,
                None => panic!("metadata missing"),
            };
            match &info.jfif_app0 {
                Some(jfif_info) => {
                    assert!(jfif_info.thumbnail == thumbnail, "jfif thumbnail");
                }
                None => panic!("jfif missing"),
            }
            match &info.jfxx_app0 {
                Some(jfxx_info) => {
                    assert!(
                        jfxx_info.extension_code == JFXX_Extension_Code::Thumbnail_JPEG,
                        "jfxx ext"
                    );
                    assert!(
                        jfxx_info.thumbnail.len() == 4,
                        "jfxx thumb len {}",
                        jfxx_info.thumbnail.len()
                    );
                }
                None => panic!("jfxx missing"),
            }
            assert!(info.exif.len() == 2, "exif count {}", info.exif.len());
            assert!(
                info.exif[0].byte_order == Exif_Byte_Order::little_endian,
                "exif le"
            );
            assert!(
                info.exif[1].byte_order == Exif_Byte_Order::big_endian,
                "exif be"
            );
            assert!(info.comments.len() == 1, "comments count");
            assert!(
                info.comments[0] == "\x4fdin was here",
                "comment text {:?}",
                info.comments[0]
            );
        }
        Err(err) => panic!("metadata load failed {:?}", err),
    }
    let want = match load_from_bytes(&saved, opts) {
        Ok(v) => v,
        Err(_) => panic!("reload"),
    };
    expect_stream_loads_jpeg("metadata", &saved, opts, &Ok(want));
    return;
}

#[test]
fn jpeg_decode_error_paths() {
    match load_from_bytes(b"NOT_A_JPEG", Options::NONE) {
        Err(err) => assert!(err == Error::Invalid_Signature, "bad sig {:?}", err),
        Ok(_) => panic!("bad signature accepted"),
    }
    let img = pattern_image(16, 16, 3, 7);
    let baseline = save_jpeg_with(
        &img,
        80,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    );
    let dqt = find_jpeg_segment(&baseline, 0xDB);
    let dht = find_jpeg_segment(&baseline, 0xC4);
    assert!(dqt > 0 && dht > 0, "markers");
    let mut data = baseline.clone();
    data[(dqt + 4) as usize] = 0x20;
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(
            err == Error::Invalid_Quantization_Table_Precision,
            "dqt precision {:?}",
            err
        ),
        Ok(_) => panic!("dqt precision accepted"),
    }
    let mut data = baseline.clone();
    data[(dqt + 4) as usize] = 0x04;
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(
            err == Error::Invalid_Quantization_Table_Index,
            "dqt index {:?}",
            err
        ),
        Ok(_) => panic!("dqt index accepted"),
    }
    let mut data = baseline.clone();
    data[(dht + 4) as usize] = 0x20;
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(
            err == Error::Invalid_Huffman_Coefficient_Type,
            "dht class {:?}",
            err
        ),
        Ok(_) => panic!("dht class accepted"),
    }
    let mut data = baseline.clone();
    data[(dht + 4) as usize] = 0x04;
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(
            err == Error::Invalid_Huffman_Table_Index,
            "dht index {:?}",
            err
        ),
        Ok(_) => panic!("dht index accepted"),
    }
    let mut data = vec![0xFF, 0xD8];
    data.extend_from_slice(&baseline);
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(err == Error::Duplicate_SOI_Marker, "dup soi {:?}", err),
        Ok(_) => panic!("dup SOI accepted"),
    }
    match load_from_bytes(&[0xFF, 0xD8, 0xFF, 0xD9], Options::NONE) {
        Err(err) => assert!(err == Error::Missing_Image_Data, "empty jpeg {:?}", err),
        Ok(_) => panic!("empty jpeg accepted"),
    }
    let mut opts = Save_Options::default();
    opts.restart_interval_rows = 1;
    let restart = save_jpeg_with(
        &img,
        80,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        opts,
    );
    let dri = find_jpeg_segment(&restart, 0xDD);
    assert!(dri > 0, "no DRI");
    let mut data = restart.clone();
    data[(dri + 2) as usize] = 0;
    data[(dri + 3) as usize] = 1;
    match load_from_bytes(&data, Options::NONE) {
        Err(err) => assert!(err == Error::Corrupt, "bad DRI {:?}", err),
        Ok(_) => panic!("bad DRI accepted"),
    }
    let mut data = restart.clone();
    data[(dri + 1) as usize] = 0xE0;
    let _ = data;
    return;
}

#[test]
fn jpeg_save_restart_variants() {
    let sizes = [[1i32, 1], [17, 9], [40, 33]];
    let mut si = 0usize;
    while si < sizes.len() {
        let channels_list = [1i32, 2, 4];
        let mut chi = 0usize;
        while chi < channels_list.len() {
            let channels = channels_list[chi];
            let img = pattern_image(sizes[si][0], sizes[si][1], channels, 7);
            let rows_list = [1u16, 2];
            let mut ri = 0usize;
            while ri < rows_list.len() {
                let subs = [
                    JPEG_Subsampling::S444,
                    JPEG_Subsampling::S422,
                    JPEG_Subsampling::S420,
                ];
                let mut subi = 0usize;
                while subi < subs.len() {
                    let _ = expect_save_modes("restart", &img, 90, subs[subi], None, rows_list[ri]);
                    subi += 1;
                }
                if channels == 4 {
                    let _ = expect_save_modes(
                        "restart",
                        &img,
                        90,
                        JPEG_Subsampling::S420,
                        Some(JPEG_Color_Space::YCCK),
                        rows_list[ri],
                    );
                    let _ = expect_save_modes(
                        "restart",
                        &img,
                        90,
                        JPEG_Subsampling::S444,
                        Some(JPEG_Color_Space::CMYK),
                        rows_list[ri],
                    );
                }
                ri += 1;
            }
            chi += 1;
        }
        si += 1;
    }
    return;
}

///
#[test]
fn jpeg_reference_fixtures() {
    struct Ref_Case {
        name: &'static str,
        jpg: &'static [u8],
        raw: &'static [u8],
        width: usize,
        height: usize,
    }
    let cases = [
        Ref_Case {
            name: "sample",
            jpg: include_bytes!("../testdata/sample.jpg"),
            raw: include_bytes!("../testdata/sample.ref.rgb"),
            width: 23,
            height: 42,
        },
        Ref_Case {
            name: "testimg",
            jpg: include_bytes!("../testdata/testimg.jpg"),
            raw: include_bytes!("../testdata/testimg.ref.rgb"),
            width: 227,
            height: 149,
        },
        Ref_Case {
            name: "testprog",
            jpg: include_bytes!("../testdata/testprog.jpg"),
            raw: include_bytes!("../testdata/testprog.ref.rgb"),
            width: 227,
            height: 149,
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let img = match load_from_bytes(c.jpg, Options::NONE) {
            Ok(v) => v,
            Err(err) => panic!("{} load failed {:?}", c.name, err),
        };
        assert!(
            img.width == c.width as i32
                && img.height == c.height as i32
                && img.channels == 3
                && img.depth == 8,
            "{} dims {:?}",
            c.name,
            (img.width, img.height, img.channels, img.depth)
        );
        let mut max_difference = 0i32;
        let mut total = 0i64;
        let pixels = c.width * c.height;
        let mut i = 0usize;
        while i < pixels {
            let mut ch = 0usize;
            while ch < 3 {
                let a = img.pixels[i * 3 + ch] as i32;
                let b = c.raw[i * 3 + ch] as i32;
                let d = (a - b).abs();
                if d > max_difference {
                    max_difference = d;
                }
                total += d as i64;
                ch += 1;
            }
            i += 1;
        }
        let mean = total as f64 / (pixels * 3) as f64;
        assert!(
            max_difference <= 3,
            "{} max difference {}",
            c.name,
            max_difference
        );
        assert!(mean <= 0.25, "{} mean difference {}", c.name, mean);
        ci += 1;
    }
    return;
}

fn raw_rgb_image(width: i32, height: i32, channels: i32) -> Image {
    return pattern_image(width, height, channels, 7);
}

fn wide_rgb_image(width: i32, height: i32, channels: i32) -> Image {
    let mut img = Image::default();
    img.width = width;
    img.height = height;
    img.channels = channels;
    img.depth = 16;
    img.pixels = vec![0u8; (width * height * channels * 2) as usize];
    let count = (width * height * channels) as usize;
    let mut i = 0usize;
    while i < count {
        let x = (i as i32 / channels) % width;
        let y = (i as i32 / channels) / width;
        let c = (i as i32) % channels;
        let sample = ((x * 61 + y * 17 + c * 900) & 4095) << 4;
        image::write_u16_sample(&mut img.pixels, i, sample as u16);
        i += 1;
    }
    return img;
}

#[test]
fn jpeg_options_matrix_and_helpers() {
    let src = raw_rgb_image(4, 3, 3);
    let jpg = save_jpeg_with(
        &src,
        75,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    );

    let bad = Options::NONE
        .with(Options::alpha_add_if_missing)
        .with(Options::alpha_drop_if_present);
    match load_from_bytes(&jpg, bad) {
        Err(err) => assert!(
            err == Error::Incompatible_Options,
            "incompatible options {:?}",
            err
        ),
        Ok(_) => panic!("incompatible options accepted"),
    }
    let norm = match image::normalize_options(Options::NONE.with(Options::info)) {
        Ok(v) => v,
        Err(err) => panic!("normalize info {:?}", err),
    };
    assert!(
        norm.contains(Options::return_metadata) && norm.contains(Options::do_not_decompress_image),
        "normalize info flags"
    );
    assert!(!norm.contains(Options::info), "normalize info cleared");
    let norm2 = match image::normalize_options(Options::NONE.with(Options::do_not_expand_channels))
    {
        Ok(v) => v,
        Err(err) => panic!("normalize expand {:?}", err),
    };
    assert!(
        norm2.contains(Options::do_not_expand_grayscale)
            && norm2.contains(Options::do_not_expand_indexed),
        "normalize expand flags"
    );
    let norm3 = match image::normalize_options(
        Options::NONE
            .with(Options::return_header)
            .with(Options::return_metadata),
    ) {
        Ok(v) => v,
        Err(err) => panic!("normalize header {:?}", err),
    };
    assert!(
        !norm3.contains(Options::return_header),
        "normalize header removed"
    );

    let c = match load_from_bytes(&jpg, Options::NONE) {
        Ok(v) => v,
        Err(err) => panic!("default load {:?}", err),
    };
    assert!(c.which == Which_File_Type::JPEG, "which file type");
    assert!(
        c.width == 4 && c.height == 3 && c.channels == 3 && c.depth == 8,
        "default dims"
    );
    assert!(c.metadata.is_none(), "default metadata should be nil");
    assert!(!c.pixels.is_empty(), "default pixels empty");

    let hdr = match load_from_bytes(&jpg, Options::NONE.with(Options::return_header)) {
        Ok(v) => v,
        Err(err) => panic!("return_header load {:?}", err),
    };
    assert!(
        hdr.metadata.is_some() && !hdr.pixels.is_empty(),
        "return_header"
    );
    let hdr_only = match load_from_bytes(
        &jpg,
        Options::NONE
            .with(Options::return_header)
            .with(Options::do_not_decompress_image),
    ) {
        Ok(v) => v,
        Err(err) => panic!("header nodec load {:?}", err),
    };
    assert!(
        hdr_only.metadata.is_some() && hdr_only.pixels.is_empty(),
        "return_header+no_decomp"
    );

    let info = match load_from_bytes(&jpg, Options::NONE.with(Options::info)) {
        Ok(v) => v,
        Err(err) => panic!("info load {:?}", err),
    };
    assert!(info.metadata.is_some() && info.pixels.is_empty(), "info");
    assert!(
        info.width == 4 && info.height == 3 && info.channels == 3,
        "info dims {:?}",
        (info.width, info.height, info.channels)
    );
    let nodec = match load_from_bytes(&jpg, Options::NONE.with(Options::do_not_decompress_image)) {
        Ok(v) => v,
        Err(err) => panic!("no_decomp load {:?}", err),
    };
    assert!(
        nodec.metadata.is_none() && nodec.pixels.is_empty(),
        "no_decomp"
    );

    let add = match load_from_bytes(&jpg, Options::NONE.with(Options::alpha_add_if_missing)) {
        Ok(v) => v,
        Err(err) => panic!("alpha_add load {:?}", err),
    };
    assert!(
        add.channels == 4 && add.pixels.len() == 4 * 3 * 4,
        "alpha_add dims"
    );
    let mut i = 0usize;
    while i < 4 * 3 {
        assert!(add.pixels[i * 4 + 3] == 255, "added alpha {}", i);
        i += 1;
    }
    let drop = match load_from_bytes(&jpg, Options::NONE.with(Options::alpha_drop_if_present)) {
        Ok(v) => v,
        Err(err) => panic!("alpha_drop load {:?}", err),
    };
    assert!(drop.channels == 3, "alpha_drop channels");
    let premul = match load_from_bytes(&jpg, Options::NONE.with(Options::alpha_premultiply)) {
        Ok(v) => v,
        Err(err) => panic!("premul load {:?}", err),
    };
    assert!(premul.channels == 3, "premul channels");
    let premul_drop = match load_from_bytes(
        &jpg,
        Options::NONE
            .with(Options::alpha_premultiply)
            .with(Options::alpha_drop_if_present),
    ) {
        Ok(v) => v,
        Err(err) => panic!("premul drop load {:?}", err),
    };
    assert!(premul_drop.channels == 3, "premul drop channels");

    let grayscale = raw_rgb_image(5, 3, 1);
    let gray_jpg = save_jpeg_with(
        &grayscale,
        100,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        Save_Options::default(),
    );
    let gray_exp = match load_from_bytes(&gray_jpg, Options::NONE) {
        Ok(v) => v,
        Err(err) => panic!("gray expand load {:?}", err),
    };
    assert!(gray_exp.channels == 3, "gray expanded channels");
    let mut p = 0usize;
    while p < 15 {
        assert!(
            gray_exp.pixels[p * 3] == grayscale.pixels[p],
            "gray expand r {}",
            p
        );
        assert!(
            gray_exp.pixels[p * 3 + 1] == grayscale.pixels[p],
            "gray expand g {}",
            p
        );
        assert!(
            gray_exp.pixels[p * 3 + 2] == grayscale.pixels[p],
            "gray expand b {}",
            p
        );
        p += 1;
    }
    let gray_raw = match load_from_bytes(
        &gray_jpg,
        Options::NONE.with(Options::do_not_expand_grayscale),
    ) {
        Ok(v) => v,
        Err(err) => panic!("gray raw load {:?}", err),
    };
    assert!(
        gray_raw.channels == 1 && gray_raw.pixels == grayscale.pixels,
        "gray raw"
    );
    let gray_alpha = match load_from_bytes(
        &gray_jpg,
        Options::NONE
            .with(Options::do_not_expand_grayscale)
            .with(Options::alpha_add_if_missing),
    ) {
        Ok(v) => v,
        Err(err) => panic!("gray alpha add load {:?}", err),
    };
    assert!(
        gray_alpha.channels == 2 && gray_alpha.pixels.len() == 30,
        "gray alpha channels"
    );
    p = 0;
    while p < 15 {
        assert!(
            gray_alpha.pixels[p * 2] == grayscale.pixels[p],
            "gray alpha gray {}",
            p
        );
        assert!(
            gray_alpha.pixels[p * 2 + 1] == 255,
            "gray alpha alpha {}",
            p
        );
        p += 1;
    }

    assert!(
        image::dimensions_too_large(-1, 1),
        "negative width too large"
    );
    assert!(
        image::dimensions_too_large(1, -1),
        "negative height too large"
    );
    assert!(
        !image::dimensions_too_large(8192, 8192),
        "max dimensions accepted"
    );
    assert!(
        image::dimensions_too_large(8192, 8193),
        "max dimensions rejected"
    );
    assert!(
        image::compute_buffer_size(3, 2, 4, 16, 0) == 48,
        "buffer size 16 bit"
    );
    assert!(
        image::compute_buffer_size(3, 2, 4, 8, 2) == 28,
        "buffer size extra row"
    );
    assert!(
        image::blend_single_u8(255, 128, 0) == 128,
        "blend u8 midpoint"
    );
    assert!(
        image::blend_single_u16(65535, 32768, 0) == 32768,
        "blend u16 midpoint"
    );
    let mut bytes = [0u8; 4];
    image::write_u16_sample(&mut bytes, 1, 0x1234);
    assert!(
        image::read_u16_sample(&bytes, 1) == 0x1234,
        "u16 sample roundtrip"
    );
    return;
}

#[test]
fn jpeg_color_space_metadata_modes() {
    struct Space_Case {
        space: JPEG_Color_Space,
        channels: i32,
    }
    let cases = [
        Space_Case {
            space: JPEG_Color_Space::Gray,
            channels: 1,
        },
        Space_Case {
            space: JPEG_Color_Space::Gray_Alpha,
            channels: 2,
        },
        Space_Case {
            space: JPEG_Color_Space::YCbCr,
            channels: 3,
        },
        Space_Case {
            space: JPEG_Color_Space::RGB,
            channels: 3,
        },
        Space_Case {
            space: JPEG_Color_Space::CMYK,
            channels: 4,
        },
        Space_Case {
            space: JPEG_Color_Space::YCCK,
            channels: 4,
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let img = raw_rgb_image(17, 9, cases[ci].channels);
        let mut save_opts = Save_Options::default();
        save_opts.color_space = Some(cases[ci].space);
        let jpg = save_jpeg_with(
            &img,
            75,
            JPEG_Subsampling::S444,
            JPEG_Profile::Baseline,
            save_opts,
        );
        let default = match load_from_bytes(&jpg, Options::NONE) {
            Ok(v) => v,
            Err(err) => panic!("space {:?} default load {:?}", cases[ci].space, err),
        };
        let implicit =
            cases[ci].space == JPEG_Color_Space::CMYK || cases[ci].space == JPEG_Color_Space::YCCK;
        if implicit {
            match &default.metadata {
                Some(info) => assert!(
                    info.color_space == cases[ci].space,
                    "implicit metadata space {:?}",
                    info.color_space
                ),
                None => panic!("space {:?}: implicit metadata missing", cases[ci].space),
            }
        } else {
            assert!(
                default.metadata.is_none(),
                "space {:?}: unexpected metadata",
                cases[ci].space
            );
        }
        let opt_list = [
            Options::NONE.with(Options::return_metadata),
            Options::NONE.with(Options::info),
        ];
        let mut oi = 0usize;
        while oi < opt_list.len() {
            let loaded = match load_from_bytes(&jpg, opt_list[oi]) {
                Ok(v) => v,
                Err(err) => panic!("space {:?} opt {} load {:?}", cases[ci].space, oi, err),
            };
            match &loaded.metadata {
                Some(info) => assert!(
                    info.color_space == cases[ci].space,
                    "space {:?} opt {} color space {:?}",
                    cases[ci].space,
                    oi,
                    info.color_space
                ),
                None => panic!("space {:?} opt {} metadata missing", cases[ci].space, oi),
            }
            if opt_list[oi].contains(Options::info) {
                assert!(
                    loaded.width == 17
                        && loaded.height == 9
                        && loaded.channels == cases[ci].channels,
                    "space {:?} info dims {:?}",
                    cases[ci].space,
                    (loaded.width, loaded.height, loaded.channels)
                );
                assert!(
                    loaded.pixels.is_empty(),
                    "space {:?} info pixels",
                    cases[ci].space
                );
                match &loaded.metadata {
                    Some(info) => assert!(
                        info.frame_type == JPEG_Marker::SOF0,
                        "space {:?} info frame {:?}",
                        cases[ci].space,
                        info.frame_type
                    ),
                    None => panic!("space info metadata"),
                }
            } else {
                assert!(
                    !loaded.pixels.is_empty(),
                    "space {:?} return_metadata pixels",
                    cases[ci].space
                );
            }
            oi += 1;
        }
        ci += 1;
    }

    // RGB component identifiers resolve RGB even when APP14 is removed.
    let rgb_src = raw_rgb_image(17, 9, 3);
    let mut rgb_opts = Save_Options::default();
    rgb_opts.color_space = Some(JPEG_Color_Space::RGB);
    let rgb_jpg = save_jpeg_with(
        &rgb_src,
        100,
        JPEG_Subsampling::S444,
        JPEG_Profile::Baseline,
        rgb_opts,
    );
    let app14 = find_jpeg_segment(&rgb_jpg, 0xEE);
    assert!(app14 > 0, "RGB encoder APP14 missing");
    let mut stripped = Vec::new();
    let mut i = 2usize;
    let mut removed = 0i32;
    while i + 4 <= rgb_jpg.len() && rgb_jpg[i] == 0xFF && rgb_jpg[i + 1] != 0xDA {
        let length = ((rgb_jpg[i + 2] as usize) << 8) | rgb_jpg[i + 3] as usize;
        if i + 2 + length > rgb_jpg.len() {
            break;
        }
        if rgb_jpg[i + 1] == 0xEE {
            removed += 1;
        } else {
            stripped.extend_from_slice(&rgb_jpg[i..i + 2 + length]);
        }
        i += 2 + length;
    }
    if i < rgb_jpg.len() {
        stripped.extend_from_slice(&rgb_jpg[i..]);
    }
    let mut fixed = Vec::with_capacity(rgb_jpg.len());
    fixed.extend_from_slice(&rgb_jpg[..2]);
    fixed.extend_from_slice(&stripped);
    assert!(removed == 1, "app14 removed count {}", removed);
    let meta_opts = Options::NONE.with(Options::return_metadata);
    let loaded_rgb = match load_from_bytes(&fixed, meta_opts) {
        Ok(v) => v,
        Err(err) => panic!("rgb-no-adobe load {:?}", err),
    };
    match &loaded_rgb.metadata {
        Some(info) => assert!(
            info.color_space == JPEG_Color_Space::RGB,
            "rgb-no-adobe space {:?}",
            info.color_space
        ),
        None => panic!("rgb-no-adobe metadata missing"),
    }
    return;
}

#[test]
fn jpeg_gray_alpha_wide_modes() {
    let mut src = wide_rgb_image(17, 9, 2);
    // Use full 16-bit lossless samples so alpha values exercise 16-bit blending.
    let pixels = (src.width * src.height) as usize;
    let mut i = 0usize;
    while i < pixels {
        let g = ((i as u32 * 733) & 0xFFFF) as u16;
        let a = ((i as u32 * 411 + 9000) & 0xFFFF) as u16;
        image::write_u16_sample(&mut src.pixels, i * 2, g);
        image::write_u16_sample(&mut src.pixels, i * 2 + 1, a);
        i += 1;
    }
    let mut opts = Save_Options::default();
    opts.color_space = Some(JPEG_Color_Space::Gray_Alpha);
    opts.entropy_coding = JPEG_Entropy_Coding::Huffman;
    opts.lossless_predictor = JPEG_Lossless_Predictor::Left;
    let jpg = save_jpeg_with(
        &src,
        100,
        JPEG_Subsampling::S444,
        JPEG_Profile::Lossless,
        opts,
    );
    let cases = [
        (Options::NONE, 4i32, false, false),
        (
            Options::NONE.with(Options::do_not_expand_grayscale),
            2,
            false,
            false,
        ),
        (
            Options::NONE.with(Options::alpha_drop_if_present),
            3,
            false,
            false,
        ),
        (
            Options::NONE.with(Options::alpha_premultiply),
            4,
            true,
            false,
        ),
        (
            Options::NONE
                .with(Options::alpha_premultiply)
                .with(Options::alpha_drop_if_present),
            3,
            true,
            false,
        ),
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let out = match load_from_bytes(&jpg, cases[ci].0) {
            Ok(v) => v,
            Err(err) => panic!("ga wide case {} load {:?}", ci, err),
        };
        assert!(
            out.channels == cases[ci].1 && out.depth == 16,
            "ga wide case {} dims {:?}",
            ci,
            (out.channels, out.depth)
        );
        let ch = out.channels as usize;
        let mut p = 0usize;
        while p < pixels {
            let g = image::read_u16_sample(&src.pixels, p * 2) as u32;
            let a = image::read_u16_sample(&src.pixels, p * 2 + 1) as u32;
            let want_g = if cases[ci].2 {
                image::blend_single_u16(g as u16, a as u16, 0) as u32
            } else {
                g
            };
            let base = p * ch;
            if ch == 2 {
                assert!(
                    image::read_u16_sample(&out.pixels, base) as u32 == want_g,
                    "ga wide case {} gray {}",
                    ci,
                    p
                );
                assert!(
                    image::read_u16_sample(&out.pixels, base + 1) as u32 == a,
                    "ga wide case {} alpha {}",
                    ci,
                    p
                );
            } else {
                assert!(
                    image::read_u16_sample(&out.pixels, base) as u32 == want_g,
                    "ga wide case {} red {}",
                    ci,
                    p
                );
                assert!(
                    image::read_u16_sample(&out.pixels, base + 1) as u32 == want_g,
                    "ga wide case {} green {}",
                    ci,
                    p
                );
                assert!(
                    image::read_u16_sample(&out.pixels, base + 2) as u32 == want_g,
                    "ga wide case {} blue {}",
                    ci,
                    p
                );
                if ch == 4 {
                    assert!(
                        image::read_u16_sample(&out.pixels, base + 3) as u32 == a,
                        "ga wide case {} alpha {}",
                        ci,
                        p
                    );
                }
            }
            p += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn jpeg_file_api_and_save_inputs() {
    let src = raw_rgb_image(17, 9, 3);
    let temp = std::env::temp_dir();
    let temp_dir = match temp.to_str() {
        Some(v) => v,
        None => "/tmp",
    };
    let path = format!("{}/jpeg_file_api_{}.jpg", temp_dir, std::process::id());
    match save_to_file(
        &path,
        Some(&src),
        Options::NONE,
        90,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("save_to_file failed {:?}", err),
    }
    let from_file = match load_from_file(&path, Options::NONE) {
        Ok(v) => v,
        Err(err) => panic!("load_from_file failed {:?}", err),
    };
    assert!(
        from_file.width == 17 && from_file.height == 9 && from_file.channels == 3,
        "file dims"
    );
    let from_loader = match load(Load_Input::File(&path), Options::NONE) {
        Ok(v) => v,
        Err(err) => panic!("load File failed {:?}", err),
    };
    assert!(from_loader.pixels == from_file.pixels, "load File pixels");

    let path2 = format!(
        "/tmp/opencode/jpeg_file_api_save_{}.jpg",
        std::process::id()
    );
    match save(
        Save_Input::File(&path2),
        Some(&src),
        Options::NONE,
        90,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("save File failed {:?}", err),
    }
    let from_path2 = match load(Load_Input::File(&path2), Options::NONE) {
        Ok(v) => v,
        Err(err) => panic!("load File2 failed {:?}", err),
    };
    assert!(from_path2.pixels == from_file.pixels, "save File pixels");

    let mut buf = Vec::new();
    match save(
        Save_Input::Buffer(&mut buf),
        Some(&src),
        Options::NONE,
        90,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("save Buffer failed {:?}", err),
    }
    let from_buf = match load(Load_Input::Bytes(&buf), Options::NONE) {
        Ok(v) => v,
        Err(err) => panic!("load Bytes failed {:?}", err),
    };
    assert!(from_buf.pixels == from_file.pixels, "save Buffer pixels");

    let missing = format!("{}/jpeg_file_missing_{}.jpg", temp_dir, std::process::id());
    match load_from_file(&missing, Options::NONE) {
        Err(err) => assert!(err == Error::Unable_To_Read_File, "missing load {:?}", err),
        Ok(_) => panic!("missing file loaded"),
    }
    let bad_dir = format!(
        "{}/no_such_jpeg_dir_{}/out.jpg",
        temp_dir,
        std::process::id()
    );
    match save_to_file(
        &bad_dir,
        Some(&src),
        Options::NONE,
        90,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    ) {
        Err(err) => assert!(err == Error::Unable_To_Write_File, "bad dir save {:?}", err),
        Ok(()) => panic!("bad dir save succeeded"),
    }

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(&path2);
    return;
}

#[test]
fn jpeg_save_extremes_and_strips() {
    let patterns = [1i32, 2, 3, 0];
    let qualities = [1i32, 50, 100];
    let channels_list = [1i32, 3];
    let mut pi = 0usize;
    while pi < patterns.len() {
        let mut chi = 0usize;
        while chi < channels_list.len() {
            let img = pattern_image(64, 48, channels_list[chi], patterns[pi]);
            let mut qi = 0usize;
            while qi < qualities.len() {
                let subs = [
                    JPEG_Subsampling::S444,
                    JPEG_Subsampling::S422,
                    JPEG_Subsampling::S420,
                ];
                let mut si = 0usize;
                while si < subs.len() {
                    let result =
                        expect_save_modes("extreme", &img, qualities[qi], subs[si], None, 0);
                    if qualities[qi] == 100
                        && (subs[si] == JPEG_Subsampling::S444 || channels_list[chi] == 1)
                    {
                        assert!(
                            result.0 >= 30.0,
                            "extreme pattern {} x{} q100 {:?} psnr {}",
                            patterns[pi],
                            channels_list[chi],
                            subs[si],
                            result.0
                        );
                    }
                    si += 1;
                }
                qi += 1;
            }
            chi += 1;
        }
        pi += 1;
    }

    let strip_sizes = [[1i32, 1], [1, 1000], [1000, 1], [3, 517], [517, 3]];
    let mut si = 0usize;
    while si < strip_sizes.len() {
        let mut chi = 0usize;
        while chi < 2 {
            let img = pattern_image(
                strip_sizes[si][0],
                strip_sizes[si][1],
                channels_list[chi],
                7,
            );
            let subs = [
                JPEG_Subsampling::S444,
                JPEG_Subsampling::S422,
                JPEG_Subsampling::S420,
            ];
            let mut subi = 0usize;
            while subi < subs.len() {
                let _ = expect_save_modes("strip", &img, 90, subs[subi], None, 0);
                subi += 1;
            }
            chi += 1;
        }
        si += 1;
    }
    return;
}

#[test]
fn jpeg_save_eobrun_large() {
    let img = pattern_image(2056, 1024, 1, 0);
    let cases = [
        (
            JPEG_Profile::Baseline,
            JPEG_Entropy_Coding::Huffman_Optimized,
            100i32,
        ),
        (
            JPEG_Profile::Progressive,
            JPEG_Entropy_Coding::Huffman,
            75i32,
        ),
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let mut opts = Save_Options::default();
        opts.entropy_coding = cases[ci].1;
        let mut buf = Vec::new();
        match save_to_buffer(
            &mut buf,
            Some(&img),
            Options::NONE,
            cases[ci].2,
            JPEG_Subsampling::S444,
            cases[ci].0,
            opts,
        ) {
            Ok(()) => {}
            Err(err) => panic!("eobrun case {} save {:?}", ci, err),
        }
        match load_from_bytes(&buf, Options::NONE.with(Options::do_not_expand_grayscale)) {
            Ok(dec) => {
                assert!(
                    dec.width == 2056 && dec.height == 1024 && dec.channels == 1 && dec.depth == 8,
                    "eobrun dims {:?}",
                    (dec.width, dec.height, dec.channels, dec.depth)
                );
                let mut max_diff = 0i32;
                let mut i = 0usize;
                while i < dec.pixels.len() {
                    let d = (dec.pixels[i] as i32 - img.pixels[i] as i32).abs();
                    if d > max_diff {
                        max_diff = d;
                    }
                    i += 1;
                }
                assert!(max_diff <= 2, "eobrun case {} reconstructed max diff {} exceeds lossless-like tolerance for flat low-noise image", ci, max_diff);
            }
            Err(err) => panic!("eobrun case {} load {:?}", ci, err),
        }
        ci += 1;
    }
    return;
}

fn next_random(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    return *state;
}

#[test]
fn jpeg_save_deterministic_fuzz() {
    let mut state: u32 = 0x1234_5678;
    let mut round = 0usize;
    while round < 30 {
        let width = 1 + (next_random(&mut state) % 40) as i32;
        let height = 1 + (next_random(&mut state) % 40) as i32;
        let channels = 1 + (next_random(&mut state) % 4) as i32;
        let quality = 1 + (next_random(&mut state) % 100) as i32;
        let subs_index = next_random(&mut state) % 3;
        let subs: JPEG_Subsampling;
        if subs_index == 0 {
            subs = JPEG_Subsampling::S444;
        } else if subs_index == 1 {
            subs = JPEG_Subsampling::S422;
        } else {
            subs = JPEG_Subsampling::S420;
        }
        let pattern = (next_random(&mut state) % 7) as i32;
        let restart_rows = (next_random(&mut state) % 3) as u16;
        let img = pattern_image(width, height, channels, pattern);
        let _ = expect_save_modes("fuzz", &img, quality, subs, None, restart_rows);

        let pred_value = (next_random(&mut state) % 8) as u8;
        let mut lossless_opts = Save_Options::default();
        lossless_opts.lossless_predictor = JPEG_Lossless_Predictor(pred_value);
        if next_random(&mut state) % 2 == 0 {
            lossless_opts.entropy_coding = JPEG_Entropy_Coding::Huffman;
        } else {
            lossless_opts.entropy_coding = JPEG_Entropy_Coding::Arithmetic;
        }
        lossless_opts.restart_interval_rows = (next_random(&mut state) % 3) as u16;
        let mut lossless_buf = Vec::new();
        match save_to_buffer(
            &mut lossless_buf,
            Some(&img),
            Options::NONE,
            90,
            JPEG_Subsampling::S444,
            JPEG_Profile::Lossless,
            lossless_opts,
        ) {
            Ok(()) => {}
            Err(err) => panic!("fuzz lossless round {} save {:?}", round, err),
        }
        let want_channels = if channels <= 2 { 1 } else { 3 };
        match load_from_bytes(
            &lossless_buf,
            Options::NONE
                .with(Options::do_not_expand_channels)
                .with(Options::return_metadata),
        ) {
            Ok(dec) => {
                assert!(
                    dec.width == width
                        && dec.height == height
                        && dec.channels == want_channels
                        && dec.depth == 8,
                    "fuzz lossless dims round {} {:?}",
                    round,
                    (dec.width, dec.height, dec.channels, dec.depth)
                );
                match &dec.metadata {
                    Some(info) => {
                        let want_frame =
                            if lossless_opts.entropy_coding == JPEG_Entropy_Coding::Arithmetic {
                                JPEG_Marker::SOF11
                            } else {
                                JPEG_Marker::SOF3
                            };
                        assert!(
                            info.frame_type == want_frame,
                            "fuzz lossless frame round {}",
                            round
                        );
                    }
                    None => panic!("fuzz lossless metadata missing round {}", round),
                }
                let mut p = 0usize;
                while p < (width * height) as usize {
                    let mut c = 0usize;
                    while c < want_channels as usize {
                        assert!(
                            img.pixels[p * channels as usize + c]
                                == dec.pixels[p * want_channels as usize + c],
                            "fuzz lossless pixels round {} p {} c {}",
                            round,
                            p,
                            c
                        );
                        c += 1;
                    }
                    p += 1;
                }
            }
            Err(err) => panic!("fuzz lossless round {} load {:?}", round, err),
        }

        let wide = wide_rgb_image(width, height, channels);
        let mut wide_opts = Save_Options::default();
        let wide_entropy = next_random(&mut state) % 3;
        if wide_entropy == 0 {
            wide_opts.entropy_coding = JPEG_Entropy_Coding::Huffman;
        } else if wide_entropy == 1 {
            wide_opts.entropy_coding = JPEG_Entropy_Coding::Huffman_Optimized;
        } else {
            wide_opts.entropy_coding = JPEG_Entropy_Coding::Arithmetic;
        }
        let wide_profile = if next_random(&mut state) % 2 == 0 {
            JPEG_Profile::Extended
        } else {
            JPEG_Profile::Progressive
        };
        let wide_buf = save_jpeg_with(&wide, quality, subs, wide_profile, wide_opts);
        match load_from_bytes(
            &wide_buf,
            Options::NONE.with(Options::do_not_expand_channels),
        ) {
            Ok(dec) => {
                let want_channels = if channels <= 2 { 1 } else { 3 };
                assert!(
                    dec.width == width
                        && dec.height == height
                        && dec.channels == want_channels
                        && dec.depth == 16,
                    "fuzz wide dims round {} {:?}",
                    round,
                    (dec.width, dec.height, dec.channels, dec.depth)
                );
            }
            Err(err) => panic!("fuzz wide round {} load {:?}", round, err),
        }
        round += 1;
    }
    return;
}

#[test]
fn jpeg_coefficients_stream_context() {
    let img = raw_rgb_image(17, 9, 3);
    let jpg = save_jpeg_with(
        &img,
        85,
        JPEG_Subsampling::S420,
        JPEG_Profile::Baseline,
        Save_Options::default(),
    );
    let want = match load_coefficients_from_bytes(&jpg) {
        Ok(v) => v,
        Err(err) => panic!("coeff bytes load {:?}", err),
    };
    let kinds = [0u8, 1, 2, 3];
    let mut ki = 0usize;
    while ki < kinds.len() {
        let mut ctx = stream_test_context(kinds[ki], &jpg);
        let got = load_coefficients_from_context(&mut ctx);
        destroy_context(&mut ctx);
        match got {
            Ok(dct) => {
                assert!(
                    dct.width == want.width
                        && dct.height == want.height
                        && dct.precision == want.precision,
                    "coeff stream dims kind {}",
                    kinds[ki]
                );
                assert!(
                    dct.component_count == want.component_count
                        && dct.color_space == want.color_space,
                    "coeff stream components kind {}",
                    kinds[ki]
                );
                let mut ci = 0usize;
                while ci < dct.component_count as usize {
                    assert!(
                        dct.components[ci].coefficients == want.components[ci].coefficients,
                        "coeff stream data kind {} component {}",
                        kinds[ki],
                        ci
                    );
                    ci += 1;
                }
                assert!(
                    dct.segments.len() == want.segments.len(),
                    "coeff stream segments kind {}",
                    kinds[ki]
                );
            }
            Err(err) => panic!("coeff stream kind {} load {:?}", kinds[ki], err),
        }
        ki += 1;
    }
    return;
}
