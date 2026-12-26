//! Allocator-junk/OOM-sweep and multi-stream-kind tests are omitted; byte-slice contexts cover sequential decoding.

use crate::read_u32_le;
use crate::*;

const BNG_KAT_WIDTH: usize = 16;
const BNG_KAT_HEIGHT: usize = 6;

const BNG_KAT: [u8; 153] = [
    0xFF, 0x0E, 0x38, 0x30, 0x2A, 0x1A, 0x18, 0x01, 0x10, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00,
    0x85, 0x00, 0x00, 0x00, 0xE0, 0x11, 0x20, 0x92, 0x0F, 0x0C, 0x09, 0x20, 0x9E, 0x78, 0x88, 0x88,
    0x88, 0x8E, 0x02, 0xC4, 0x44, 0x44, 0x70, 0xED, 0x3A, 0x74, 0xE9, 0xFE, 0xB3, 0xA7, 0x4E, 0x97,
    0xA2, 0xA6, 0xA4, 0x1A, 0x9F, 0x41, 0x24, 0xC1, 0x24, 0x92, 0x49, 0x24, 0x20, 0x82, 0x08, 0x20,
    0x82, 0x0B, 0x94, 0xF5, 0xFD, 0x06, 0xA6, 0xA4, 0x1A, 0x9F, 0x41, 0x24, 0x12, 0x49, 0x24, 0x92,
    0x4A, 0x08, 0x20, 0x82, 0x28, 0x20, 0xBD, 0x1C, 0xA7, 0xAF, 0xE8, 0x06, 0xA7, 0x44, 0xD4, 0x92,
    0x41, 0x24, 0x92, 0x49, 0x24, 0x84, 0x10, 0x41, 0x04, 0x10, 0x41, 0x72, 0x9E, 0xBF, 0xA2, 0x86,
    0xA7, 0x44, 0xFA, 0x09, 0x30, 0x49, 0x24, 0x92, 0x49, 0x28, 0x20, 0x82, 0x08, 0xA0, 0x82, 0xF4,
    0x72, 0x9E, 0xBF, 0xA2, 0xA6, 0xA4, 0x1A, 0x9F, 0x41, 0x20, 0x92, 0x49, 0x24, 0x92, 0x48, 0x41,
    0x04, 0x10, 0x41, 0x04, 0x17, 0x29, 0xEB, 0xFA, 0x00,
];

fn bng_kat_pixel(x: usize, y: usize) -> RGBA_Pixel {
    return RGBA_Pixel {
        r: (x * 3 + y) as u8,
        g: 128,
        b: if x > 8 { 200 } else { 10 },
        a: if x < 12 { 255 } else { (255 - y * 20) as u8 },
    };
}

fn bng_make_image(width: usize, height: usize, channels: usize, pattern: usize) -> Image {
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
    let mut state: u32 = 0x2545_F491;
    let mut y = 0usize;
    while y < height {
        let mut x = 0usize;
        while x < width {
            let mut c = 0usize;
            while c < channels {
                let v: u8;
                if pattern == 0 {
                    v = (x * (c + 1) + y * (3 - c)) as u8;
                } else if pattern == 1 {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    v = (state >> 24) as u8;
                } else if pattern == 2 {
                    if x == width - 1 && y == height - 1 {
                        v = 77;
                    } else {
                        v = 9;
                    }
                } else if c < 3 {
                    v = ((x / 7 + y / 5) * 40) as u8;
                } else {
                    let denom = if width > 1 { width - 1 } else { 1 };
                    v = ((x * 255) / denom) as u8;
                }
                img.pixels[(y * width + x) * channels + c] = v;
                c += 1;
            }
            x += 1;
        }
        y += 1;
    }
    if channels == 4 {
        let mut i = 0usize;
        while i < img.pixels.len() {
            let a = img.pixels[i + 3] as u32;
            let mut c = 0usize;
            while c < 3 {
                img.pixels[i + c] = (((img.pixels[i + c] as u32) * a + 127) / 255) as u8;
                c += 1;
            }
            i += 4;
        }
    }
    return img;
}

fn make_test_rgba(width: usize, height: usize) -> Image {
    let mut img = Image {
        width: width as isize,
        height: height as isize,
        channels: 4,
        depth: 8,
        pixels: vec![0u8; width * height * 4],
        background: None,
        metadata: Image_Metadata::None,
        which: image_base::Which_File_Type::Unknown,
    };
    let mut seed: u32 = 0x9e3779b9;
    let mut i = 0usize;
    while i < img.pixels.len() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        img.pixels[i] = (seed >> 24) as u8;
        i += 1;
    }
    return img;
}

#[test]
fn bng_test_known_answer() {
    let img = match load_from_bytes(&BNG_KAT, Default_Options) {
        Ok(value) => value,
        Err(err) => {
            panic!("KAT load failed: {:?}", err);
        }
    };
    assert!(
        img.width == BNG_KAT_WIDTH as isize,
        "got width {}",
        img.width
    );
    assert!(
        img.height == BNG_KAT_HEIGHT as isize,
        "got height {}",
        img.height
    );
    assert!(img.channels == 4, "got channels {}", img.channels);
    assert!(
        img.which == image_base::Which_File_Type::BNG,
        "got which {:?}",
        img.which
    );
    let mut y = 0usize;
    while y < BNG_KAT_HEIGHT {
        let mut x = 0usize;
        while x < BNG_KAT_WIDTH {
            let index = (y * BNG_KAT_WIDTH + x) * 4;
            let got = RGBA_Pixel {
                r: img.pixels[index],
                g: img.pixels[index + 1],
                b: img.pixels[index + 2],
                a: img.pixels[index + 3],
            };
            let want = bng_kat_pixel(x, y);
            assert!(
                got == want,
                "pixel {},{}: {:?}, expected {:?}",
                x,
                y,
                got,
                want
            );
            x += 1;
        }
        y += 1;
    }
    let mut out = Vec::new();
    match save_to_buffer(&mut out, &img, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("KAT save failed: {:?}", err);
        }
    }
    assert!(out == BNG_KAT, "re-encoded KAT differs");
    return;
}

#[test]
fn bng_test_round_trip() {
    let cases = [
        (1usize, 1usize, 4usize, 0usize, true),
        (1, 1, 3, 1, true),
        (1, 37, 4, 3, true),
        (37, 1, 4, 3, false),
        (17, 13, 4, 0, false),
        (17, 13, 3, 0, false),
        (64, 64, 4, 1, true),
        (64, 64, 4, 3, false),
        (9000, 2, 4, 2, false),
        (8193, 3, 3, 2, false),
    ];
    for case in &cases {
        let width = case.0;
        let height = case.1;
        let channels = case.2;
        let pattern = case.3;
        let want_raw = case.4;
        let src = bng_make_image(width, height, channels, pattern);
        let mut out = Vec::new();
        match save_to_buffer(&mut out, &src, Options::default()) {
            Ok(()) => {}
            Err(err) => {
                panic!("save error for {:?}: {:?}", case, err);
            }
        }
        let is_raw = out.len() >= 20 && (out[19] & 0x80) != 0;
        assert!(is_raw == want_raw, "case {:?}: raw body {}", case, is_raw);
        if is_raw {
            assert!(
                out.len() == 20 + 4 * width * height,
                "case {:?}: raw length {}",
                case,
                out.len()
            );
        }
        let option_sets = [
            Default_Options,
            Options {
                alpha_drop_if_present: true,
                ..Default_Options
            },
            Options::default(),
            Options {
                alpha_drop_if_present: true,
                ..Options::default()
            },
        ];
        let option_count = if channels == 4 { 2 } else { 4 };
        let mut oi = 0usize;
        while oi < option_count {
            let options = option_sets[oi];
            let loaded = match load_from_bytes(&out, options) {
                Ok(value) => value,
                Err(err) => {
                    panic!(
                        "case {:?} options {:?}: load error {:?}",
                        case, options, err
                    );
                }
            };
            let want_channels = if options.alpha_drop_if_present { 3 } else { 4 };
            assert!(
                loaded.channels == want_channels as isize,
                "case {:?}: channels {}",
                case,
                loaded.channels
            );
            let mut same = loaded.pixels.len() == want_channels * width * height;
            let mut i = 0usize;
            while same && i < width * height {
                let mut ch = 0usize;
                while ch < want_channels {
                    let expected = if ch < channels {
                        src.pixels[i * channels + ch]
                    } else {
                        255u8
                    };
                    if loaded.pixels[i * want_channels + ch] != expected {
                        same = false;
                    }
                    ch += 1;
                }
                i += 1;
            }
            assert!(same, "case {:?} options {:?}: pixels differ", case, options);
            oi += 1;
        }
    }
    return;
}

#[test]
fn bng_test_straight_alpha() {
    let src = bng_make_image(31, 9, 4, 1);
    let mut out = Vec::new();
    match save_to_buffer(&mut out, &src, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("save failed: {:?}", err);
        }
    }
    let straight = match load_from_bytes(&out, Options::default()) {
        Ok(value) => value,
        Err(err) => {
            panic!("straight load failed: {:?}", err);
        }
    };
    let premultiplied = match load_from_bytes(&out, Default_Options) {
        Ok(value) => value,
        Err(err) => {
            panic!("premultiplied load failed: {:?}", err);
        }
    };
    let mut i = 0usize;
    while i < src.pixels.len() {
        let a = src.pixels[i + 3] as u32;
        assert!(straight.pixels[i + 3] == src.pixels[i + 3], "alpha differs");
        let mut c = 0usize;
        while c < 3 {
            let expected = src.pixels[i + c];
            assert!(
                premultiplied.pixels[i + c] == expected,
                "byte {}: {}, expected {}",
                i + c,
                premultiplied.pixels[i + c],
                expected
            );
            let again = (((straight.pixels[i + c] as u32) * a + 127) / 255) as u8;
            assert!(
                again == expected,
                "byte {}: straight {} does not premultiply back to {}",
                i + c,
                straight.pixels[i + c],
                expected
            );
            c += 1;
        }
        i += 4;
    }
    return;
}

#[test]
fn bng_test_back_to_back() {
    let mut stream = Vec::new();
    stream.extend_from_slice(&BNG_KAT);
    stream.extend_from_slice(&BNG_KAT);
    stream.push(0xAB);
    stream.push(0xCD);
    let mut ctx = init_context_from_slice(&stream);
    let mut count = 0usize;
    while count < 2 {
        let img = match load_from_context(&mut ctx, Default_Options) {
            Ok(value) => value,
            Err(err) => {
                panic!("context load failed: {:?}", err);
            }
        };
        assert!(
            img.width == BNG_KAT_WIDTH as isize,
            "got width {}",
            img.width
        );
        count += 1;
    }
    assert!(ctx.window.len() == 2, "window len {}", ctx.window.len());
    return;
}

#[test]
fn bng_test_info() {
    let img = match load_from_bytes(
        &BNG_KAT,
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
        img.pixels.is_empty(),
        "info pixels len {}",
        img.pixels.len()
    );
    match &img.metadata {
        Image_Metadata::BNG(info) => {
            assert!(
                info.header.stream_byte_count == (BNG_KAT.len() - 20) as u32,
                "stream_byte_count {}",
                info.header.stream_byte_count
            );
        }
        _ => {
            panic!("missing BNG_Info");
        }
    }
    return;
}

#[test]
fn bng_test_invalid() {
    struct Case {
        offset: usize,
        value: u8,
        length: isize,
        expected: std::option::Option<Error>,
    }
    let cases = [
        Case {
            offset: 0,
            value: 0x00,
            length: -1,
            expected: Some(Error::Invalid_Signature),
        },
        Case {
            offset: 7,
            value: 0x02,
            length: -1,
            expected: Some(Error::Unsupported_Version),
        },
        Case {
            offset: 8,
            value: 0x00,
            length: -1,
            expected: Some(Error::Invalid_Image_Dimensions),
        },
        Case {
            offset: 15,
            value: 0x40,
            length: -1,
            expected: Some(Error::Image_Dimensions_Too_Large),
        },
        Case {
            offset: 19,
            value: 0x80,
            length: -1,
            expected: Some(Error::Invalid_Raw_Body_Length),
        },
        Case {
            offset: 16,
            value: 0x86,
            length: -1,
            expected: Some(Error::Body_Length_Exceeds_Input),
        },
        Case {
            offset: 0,
            value: 0xFF,
            length: 19,
            expected: None,
        },
    ];
    for case in &cases {
        let mut data = BNG_KAT.to_vec();
        if case.offset == 8 {
            data[8] = 0;
            data[9] = 0;
            data[10] = 0;
            data[11] = 0;
        } else {
            data[case.offset] = case.value;
        }
        let input: &[u8] = if case.length >= 0 {
            &data[0..case.length as usize]
        } else {
            &data[..]
        };
        let result = load_from_bytes(input, Default_Options);
        match result {
            Ok(_) => match case.expected {
                Some(_) => {
                    panic!("offset {}: expected error", case.offset);
                }
                None => {}
            },
            Err(err) => match case.expected {
                Some(want) => {
                    assert!(err == want, "offset {}: got {:?}", case.offset, err);
                }
                None => {}
            },
        }
    }
    let mut truncated = vec![0u8; 21];
    truncated[0..20].copy_from_slice(&BNG_KAT[0..20]);
    truncated[12] = 100;
    truncated[16] = 1;
    match load_from_bytes(&truncated, Default_Options) {
        Err(err) => {
            assert!(err == Error::Body_Ends_Too_Early, "got {:?}", err);
        }
        Ok(_) => {
            panic!("truncated load must fail");
        }
    }
    return;
}

fn bng_corruption_inputs() -> [Vec<u8>; 3] {
    let mut inputs = [Vec::new(), Vec::new(), Vec::new()];
    inputs[0] = BNG_KAT.to_vec();
    let patterns = [3usize, 1usize];
    let mut p = 0usize;
    while p < 2 {
        let src = bng_make_image(37, 23, 4, patterns[p]);
        let mut out = Vec::new();
        match save_to_buffer(&mut out, &src, Options::default()) {
            Ok(()) => {}
            Err(err) => {
                panic!("save failed: {:?}", err);
            }
        }
        inputs[p + 1] = out;
        p += 1;
    }
    let raw1 = read_u32_le(&inputs[1], 16) & BNG_Raw_Flag;
    assert!(raw1 == 0, "pattern 3 should produce a coded body");
    let raw2 = read_u32_le(&inputs[2], 16) & BNG_Raw_Flag;
    assert!(raw2 != 0, "pattern 1 should produce a raw body");
    return inputs;
}

#[test]
fn bng_test_truncated() {
    let inputs = bng_corruption_inputs();
    let mut input_index = 0usize;
    while input_index < 3 {
        let data = &inputs[input_index];
        let mut n = 0usize;
        while n < data.len() {
            let result = load_from_bytes(&data[0..n], Default_Options);
            match result {
                Err(_) => {}
                Ok(_) => {
                    panic!(
                        "input {}, truncated to {} of {} bytes loaded without error",
                        input_index,
                        n,
                        data.len()
                    );
                }
            }
            n += 1;
        }
        input_index += 1;
    }
    return;
}

#[test]
fn bng_test_bit_flips() {
    let inputs = bng_corruption_inputs();
    let option_sets = [
        Default_Options,
        Options::default(),
        Options {
            alpha_drop_if_present: true,
            ..Options::default()
        },
    ];
    let mut input_index = 0usize;
    while input_index < 2 {
        let data = &inputs[input_index];
        let width = read_u32_le(data, 8) as isize;
        let height = read_u32_le(data, 12) as isize;
        let mut bit = 8 * 20;
        while bit < 8 * data.len() {
            let mut flipped = data.clone();
            flipped[bit >> 3] ^= (1u8) << ((bit & 7) as u32);
            let mut oi = 0usize;
            while oi < 3 {
                let options = option_sets[oi];
                match load_from_bytes(&flipped, options) {
                    Ok(img) => {
                        assert!(
                            img.width == width
                                && img.height == height
                                && img.pixels.len() == (img.channels * width * height) as usize,
                            "input {}, bit {}, {:?}: loaded {}x{} with {} bytes",
                            input_index,
                            bit,
                            options,
                            img.width,
                            img.height,
                            img.pixels.len()
                        );
                    }
                    Err(_) => {}
                }
                oi += 1;
            }
            bit += 1;
        }
        input_index += 1;
    }
    return;
}

struct Bng_Bit_Builder {
    body: Vec<u8>,
    acc: u8,
    count: u32,
    codes: [u32; TOKEN_COUNT],
}

fn bng_builder_init(b: &mut Bng_Bit_Builder) {
    let mut code: u32 = 0;
    let mut length: u8 = 1;
    while length <= MAX_CODE_LENGTH as u8 {
        let mut token = 0usize;
        while token < TOKEN_COUNT {
            if CODE_LENGTHS[token] == length {
                b.codes[token] = code;
                code += 1;
            }
            token += 1;
        }
        code <<= 1;
        length += 1;
    }
    return;
}

fn bng_put_bits(b: &mut Bng_Bit_Builder, value: u32, length: u32) {
    let mut i = length as i32 - 1;
    while i >= 0 {
        b.acc = (b.acc << 1) | (((value >> (i as u32)) & 1) as u8);
        b.count += 1;
        if b.count == 8 {
            b.body.push(b.acc);
            b.acc = 0;
            b.count = 0;
        }
        i -= 1;
    }
    return;
}

fn bng_put_token(b: &mut Bng_Bit_Builder, token: usize, mantissa: u32) {
    bng_put_bits(b, b.codes[token], CODE_LENGTHS[token] as u32);
    if token >= 127 && token < TOKEN_EOL {
        bng_put_bits(b, mantissa, (6 + (token - 127) / 2) as u32);
    } else if token > TOKEN_EOL {
        bng_put_bits(b, mantissa, (token - TOKEN_EOL) as u32);
    }
    return;
}

fn bng_build_file(b: &mut Bng_Bit_Builder, width: usize, height: usize) -> Vec<u8> {
    if b.count > 0 {
        b.body.push(b.acc << (8 - b.count));
        b.acc = 0;
        b.count = 0;
    }
    let mut file = Vec::with_capacity(20 + b.body.len());
    file.extend_from_slice(&BNG_Magic);
    file.push(BNG_Version);
    let values = [width as u32, height as u32, b.body.len() as u32];
    for v in &values {
        let bytes = v.to_le_bytes();
        file.push(bytes[0]);
        file.push(bytes[1]);
        file.push(bytes[2]);
        file.push(bytes[3]);
    }
    file.extend_from_slice(&b.body);
    return file;
}

fn bng_expect_gray_row(file: &[u8], luma: &[u8], name: &str) {
    let img = match load_from_bytes(file, Default_Options) {
        Ok(value) => value,
        Err(err) => {
            panic!("{}: load error {:?}", name, err);
        }
    };
    assert!(
        img.width == luma.len() as isize && img.height == 1,
        "{}: size {}x{}",
        name,
        img.width,
        img.height
    );
    if img.width != luma.len() as isize {
        return;
    }
    let mut x = 0usize;
    while x < luma.len() {
        let pixel = RGBA_Pixel {
            r: img.pixels[4 * x],
            g: img.pixels[4 * x + 1],
            b: img.pixels[4 * x + 2],
            a: img.pixels[4 * x + 3],
        };
        let want = RGBA_Pixel {
            r: luma[x],
            g: luma[x],
            b: luma[x],
            a: 0,
        };
        assert!(
            pixel == want,
            "{}: pixel {} is {:?}, expected {:?}",
            name,
            x,
            pixel,
            want
        );
        x += 1;
    }
    return;
}

#[test]
fn bng_test_token_129() {
    let mut b = Bng_Bit_Builder {
        body: Vec::new(),
        acc: 0,
        count: 0,
        codes: [0; TOKEN_COUNT],
    };
    bng_builder_init(&mut b);
    bng_put_token(&mut b, 129, 0);
    bng_put_token(&mut b, 129, 127);
    let mut i = 0usize;
    while i < 3 {
        bng_put_token(&mut b, TOKEN_EOL, 0);
        i += 1;
    }
    let file = bng_build_file(&mut b, 2, 1);
    bng_expect_gray_row(&file, &[128, 127], "token 129");
    return;
}

#[test]
fn bng_test_long_zero_runs() {
    let runs = [(140usize, 5u32), (141, 1000), (142, 0), (143, 4095)];
    let mut luma = Vec::new();
    let mut b = Bng_Bit_Builder {
        body: Vec::new(),
        acc: 0,
        count: 0,
        codes: [0; TOKEN_COUNT],
    };
    bng_builder_init(&mut b);
    let mut level: u8 = 0;
    let mut ri = 0usize;
    while ri < runs.len() {
        let token = runs[ri].0;
        let mantissa = runs[ri].1;
        let length = (1usize << (token - TOKEN_EOL)) + mantissa as usize;
        bng_put_token(&mut b, token, mantissa);
        let mut n = 0usize;
        while n < length {
            luma.push(level);
            n += 1;
        }
        bng_put_token(&mut b, 1, 0);
        level += 1;
        luma.push(level);
        ri += 1;
    }
    let mut i = 0usize;
    while i < 3 {
        bng_put_token(&mut b, TOKEN_EOL, 0);
        i += 1;
    }
    let file = bng_build_file(&mut b, luma.len(), 1);
    bng_expect_gray_row(&file, &luma, "long runs");

    let mut clamp = Bng_Bit_Builder {
        body: Vec::new(),
        acc: 0,
        count: 0,
        codes: [0; TOKEN_COUNT],
    };
    bng_builder_init(&mut clamp);
    bng_put_token(&mut clamp, 143, 0);
    i = 0;
    while i < 3 {
        bng_put_token(&mut clamp, TOKEN_EOL, 0);
        i += 1;
    }
    let clamped = bng_build_file(&mut clamp, 600, 1);
    let zeros = vec![0u8; 600];
    bng_expect_gray_row(&clamped, &zeros, "run clamped to row end");
    return;
}

#[test]
fn bng_test_options_matrix() {
    let rgba = make_test_rgba(4, 3);
    let mut data = Vec::new();
    match save_to_buffer(&mut data, &rgba, Options::default()) {
        Ok(()) => {}
        Err(err) => {
            panic!("save failed: {:?}", err);
        }
    }
    let incompatible = Options {
        alpha_add_if_missing: true,
        alpha_drop_if_present: true,
        ..Options::default()
    };
    match load_from_bytes(&data, incompatible) {
        Err(err) => {
            assert!(err == Error::Incompatible_Options, "got {:?}", err);
        }
        Ok(_) => {
            panic!("incompatible options must fail");
        }
    }
    let def = match load_from_bytes(&data, Options::default()) {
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
    assert!(def.channels == 4, "got channels {}", def.channels);

    let hdr = match load_from_bytes(
        &data,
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
        &data,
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

    let info = match load_from_bytes(
        &data,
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
        &data,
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
        &data,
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
        &data,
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
        &data,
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
        &data,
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
