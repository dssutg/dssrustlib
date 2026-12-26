use crate::common::*;
use crate::compress::*;
use crate::context_test_helpers::*;
use crate::decompress::*;
use crate::errors::*;
use crate::io::*;

const LZMA_VECTOR_XZ: &[u8] = include_bytes!("../test_data/lzma_vector_xz.lzma");
const LZMA_VECTOR_SDK: &[u8] = include_bytes!("../test_data/lzma_vector_sdk.lzma");
const LZMA_VECTOR_EMPTY: &[u8] = include_bytes!("../test_data/lzma_vector_empty.lzma");
const LZMA_VECTOR_RAW_LC0LP2: &[u8] = include_bytes!("../test_data/lzma_vector_raw_lc0lp2pb0.bin");
const LZMA_VECTOR_LZMA2: &[u8] = include_bytes!("../test_data/lzma_vector_lzma2.bin");
const LZMA_VECTOR_LZMA2_CHUNKS: &[u8] = include_bytes!("../test_data/lzma_vector_lzma2_chunks.bin");
const LZMA_TEST_TRAILER: [u8; 5] = [b'O', b'd', b'i', b'n', b'!'];

pub struct Lzma_Test_Inputs {
    pub text: Vec<u8>,
    pub random: Vec<u8>,
    pub repeat: Vec<u8>,
    pub mixed: Vec<u8>,
    pub chunks: Vec<u8>,
}

pub struct Test_Lcg {
    pub state: u64,
}

impl Test_Lcg {
    pub fn next(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        return (self.state >> 32) as u32;
    }

    pub fn text(&mut self, size: usize) -> Vec<u8> {
        let words = [
            "\x6fdin ", "block ", "frame ", "match ", "literal ", "token ", "offset ", "window\n",
        ];
        let mut data = vec![0u8; size];
        let mut i: usize = 0;
        while i < size {
            let w = words[(self.next() as usize) % words.len()];
            let bytes = w.as_bytes();
            let mut k: usize = 0;
            while k < bytes.len() && i < size {
                data[i] = bytes[k];
                i += 1;
                k += 1;
            }
        }
        return data;
    }

    pub fn bytes(&mut self, size: usize) -> Vec<u8> {
        let mut data = vec![0u8; size];
        let mut i: usize = 0;
        while i < size {
            data[i] = (self.next() >> 24) as u8;
            i += 1;
        }
        return data;
    }

    pub fn repeat(&mut self, size: usize) -> Vec<u8> {
        let chunk = self.bytes(1000);
        let mut data = vec![0u8; size];
        let mut i: usize = 0;
        while i < size {
            let mut n = size - i;
            if n > chunk.len() {
                n = chunk.len();
            }
            let mut k: usize = 0;
            while k < n {
                data[i + k] = chunk[k];
                k += 1;
            }
            let mut m: usize = 0;
            while m < 3 {
                let idx = (self.next() as usize) % n;
                let val = self.next() as u8;
                data[i + idx] = val;
                m += 1;
            }
            i += 1000;
        }
        return data;
    }
}

pub fn lzma_test_inputs() -> Lzma_Test_Inputs {
    let mut g = Test_Lcg { state: 0x4c5a4d41 };
    let text = g.text(20_000);
    let random = g.bytes(4096);
    let repeat = g.repeat(70_000);
    let mut mixed = Vec::new();
    mixed.extend_from_slice(&text);
    mixed.extend_from_slice(&random);
    mixed.extend_from_slice(&repeat);
    let mut chunks = Vec::new();
    chunks.extend_from_slice(&random[..300]);
    chunks.extend_from_slice(&text);
    chunks.extend_from_slice(&random[300..600]);
    chunks.extend_from_slice(&text);
    return Lzma_Test_Inputs {
        text,
        random,
        repeat,
        mixed,
        chunks,
    };
}

pub fn lzma_test_unpack(
    name: &str,
    packed: &[u8],
    want: &[u8],
    format: Lzma_Test_Format,
    props: Properties,
) {
    let mut data = Vec::new();
    data.extend_from_slice(packed);
    data.extend_from_slice(&LZMA_TEST_TRAILER);
    for kind in 0..5usize {
        let mut ctx;
        if kind < 4 {
            let mut input = data.clone();
            ctx = stream_test_context(kind, &mut input);
        } else {
            let chunk = 1 + (test_rand_next() as usize % 8192);
            let seekable = (test_rand_next() % 2) == 0;
            ctx = stream_test_context_trickle(&data, chunk, seekable);
        }
        let mut output: Vec<u8> = Vec::new();
        let err = lzma_test_decode_out(
            &mut ctx,
            &mut output,
            format,
            props,
            -1,
            Compress_Options::default(),
        );
        assert!(
            err.is_ok(),
            "{name}, kind {kind}: decompress returned {err:?}"
        );
        assert!(
            output == want,
            "{name}, kind {kind}: output differs ({} vs {} bytes)",
            output.len(),
            want.len()
        );
        let mut rest = [0u8; 5];
        let rest_err = ctx.read_slice(&mut rest[..]);
        assert!(
            rest_err.is_ok() && rest == LZMA_TEST_TRAILER,
            "{name}, kind {kind}: bytes after the stream were {rest:?}, {rest_err:?}"
        );
    }
    return;
}

pub fn lzma_test_decode_out(
    ctx: &mut Context,
    output: &mut Vec<u8>,
    format: Lzma_Test_Format,
    props: Properties,
    expected: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    match format {
        Lzma_Test_Format::Lzma => {
            return decompress_from_context(ctx, output, expected, options);
        }
        Lzma_Test_Format::Raw => {
            return decompress_raw_from_context(ctx, output, props, expected, options);
        }
        Lzma_Test_Format::Lzma2 => {
            return decompress_lzma2_from_context(ctx, output, props.dict_size, expected, options);
        }
    }
}

pub fn lzma_test_decode_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    format: Lzma_Test_Format,
    props: Properties,
    expected: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    match format {
        Lzma_Test_Format::Lzma => return decompress_from_bytes(output, input, expected, options),
        Lzma_Test_Format::Raw => {
            return decompress_raw_from_bytes(output, input, props, expected, options);
        }
        Lzma_Test_Format::Lzma2 => {
            return decompress_lzma2_from_bytes(output, input, props.dict_size, expected, options);
        }
    }
}

#[test]
fn lzma_vectors() {
    let inputs = lzma_test_inputs();
    lzma_test_unpack(
        "xz .lzma",
        LZMA_VECTOR_XZ,
        &inputs.repeat,
        Lzma_Test_Format::Lzma,
        Properties::default(),
    );
    lzma_test_unpack(
        "sdk .lzma",
        LZMA_VECTOR_SDK,
        &inputs.text,
        Lzma_Test_Format::Lzma,
        Properties::default(),
    );
    lzma_test_unpack(
        "empty .lzma",
        LZMA_VECTOR_EMPTY,
        &[],
        Lzma_Test_Format::Lzma,
        Properties::default(),
    );
    let raw_props = Properties {
        lc: 0,
        lp: 2,
        pb: 0,
        dict_size: 8 << 20,
    };
    lzma_test_unpack(
        "raw lc0 lp2 pb0",
        LZMA_VECTOR_RAW_LC0LP2,
        &inputs.text,
        Lzma_Test_Format::Raw,
        raw_props,
    );
    let lzma2_props = Properties {
        lc: 0,
        lp: 0,
        pb: 0,
        dict_size: 64 << 10,
    };
    lzma_test_unpack(
        "lzma2",
        LZMA_VECTOR_LZMA2,
        &inputs.mixed,
        Lzma_Test_Format::Lzma2,
        lzma2_props,
    );
    lzma_test_unpack(
        "lzma2 chunks",
        LZMA_VECTOR_LZMA2_CHUNKS,
        &inputs.chunks,
        Lzma_Test_Format::Lzma2,
        lzma2_props,
    );
    lzma_test_unpack(
        "lzma2 empty",
        &[0],
        &[],
        Lzma_Test_Format::Lzma2,
        lzma2_props,
    );
    let big_props = Properties {
        lc: 0,
        lp: 0,
        pb: 0,
        dict_size: u32::MAX,
    };
    lzma_test_unpack(
        "lzma2 4 GiB dict",
        LZMA_VECTOR_LZMA2,
        &inputs.mixed,
        Lzma_Test_Format::Lzma2,
        big_props,
    );
    let raw3 = Properties {
        lc: 0,
        lp: 2,
        pb: 0,
        dict_size: 3 << 30,
    };
    lzma_test_unpack(
        "raw 3 GiB dict",
        LZMA_VECTOR_RAW_LC0LP2,
        &inputs.text,
        Lzma_Test_Format::Raw,
        raw3,
    );

    let sdk = LZMA_VECTOR_SDK;
    let sdk_raw = &sdk[HEADER_SIZE..];
    let props = decode_properties(sdk).expect("properties");
    let mut output = Vec::new();
    decompress_raw(
        &mut output,
        sdk_raw,
        props,
        inputs.text.len() as i64,
        Compress_Options::default(),
    )
    .expect("raw");
    assert_eq!(output, inputs.text);

    decompress(
        &mut output,
        LZMA_VECTOR_XZ,
        inputs.repeat.len() as i64,
        Compress_Options::default(),
    )
    .expect("lzma");
    assert_eq!(output, inputs.repeat);
    return;
}

const LZMA_REFERENCES: [(&str, Level, usize, u32, usize, u32); 19] = [
    ("text", Level::Level_0, 3241, 0xd4c42903, 3235, 0x84235a1a),
    ("text", Level::Level_1, 2984, 0x81ec898e, 2978, 0x222cc9be),
    ("text", Level::Level_3, 2457, 0x18ea653c, 2451, 0xb9621026),
    ("text", Level::Level_4, 2348, 0x23b24c61, 2342, 0xd48b15f1),
    ("text", Level::Level_6, 2147, 0x85865b47, 2141, 0x916fe62f),
    ("text", Level::Level_9, 2147, 0x85865b47, 2141, 0x916fe62f),
    ("random", Level::Level_0, 4176, 0xaf22c1b8, 4100, 0x28e65fd7),
    ("random", Level::Level_6, 4169, 0xe46cbb3d, 4100, 0x28e65fd7),
    ("repeat", Level::Level_0, 1819, 0xff6b0793, 1813, 0x7c4a6f2d),
    ("repeat", Level::Level_1, 1824, 0xaccb1d74, 1818, 0xad5163f1),
    ("repeat", Level::Level_3, 1795, 0xe37d892d, 1789, 0xaeb04a3d),
    ("repeat", Level::Level_4, 1778, 0xbf928da1, 1772, 0x5b229c29),
    ("repeat", Level::Level_6, 1759, 0x53af1b34, 1753, 0x238e27a6),
    ("mixed", Level::Level_0, 9224, 0x6570d1fe, 9218, 0xa5a05dc9),
    ("mixed", Level::Level_1, 8965, 0xba3178a2, 8959, 0xca22cf42),
    ("mixed", Level::Level_3, 8401, 0x10a42580, 8395, 0xf2b1d81a),
    ("mixed", Level::Level_4, 8255, 0xeb562178, 8249, 0x3cb5045e),
    ("mixed", Level::Level_6, 8035, 0xe07a353e, 8029, 0x8441864e),
    ("mixed", Level::Level_9, 8035, 0xe07a353e, 8029, 0x8441864e),
];

#[test]
fn lzma_compress_matches_reference() {
    let inputs = lzma_test_inputs();
    for entry in LZMA_REFERENCES {
        let name = entry.0;
        let level = entry.1;
        let size = entry.2;
        let crc = entry.3;
        let lzma2_size = entry.4;
        let lzma2_crc = entry.5;
        let input: &[u8] = match name {
            "text" => &inputs.text,
            "random" => &inputs.random,
            "repeat" => &inputs.repeat,
            "mixed" => &inputs.mixed,
            _ => &inputs.mixed,
        };
        let mut packed = Vec::new();
        let res = compress(&mut packed, input, level, Compress_Options::default());
        assert!(res.is_ok(), "{name} {level:?}: compress {res:?}");
        assert!(
            packed.len() == size && crc32(&packed, 0) == crc,
            "{name} {level:?}: {} bytes crc {:x}, want {} bytes crc {:x}",
            packed.len(),
            crc32(&packed, 0),
            size,
            crc
        );
        let mut output = Vec::new();
        let dec = decompress(&mut output, &packed, -1, Compress_Options::default());
        assert!(
            dec.is_ok() && output == input,
            "{name} {level:?}: round trip {dec:?}"
        );

        let options = level_options(level);
        let mut packed2 = Vec::new();
        let props = compress_lzma2(&mut packed2, input, options, Compress_Options::default())
            .expect("lzma2 compress");
        assert!(
            packed2.len() == lzma2_size && crc32(&packed2, 0) == lzma2_crc,
            "{name} {level:?}: lzma2 {} bytes crc {:x}, want {} bytes crc {:x}",
            packed2.len(),
            crc32(&packed2, 0),
            lzma2_size,
            lzma2_crc
        );
        output.clear();
        let dec2 = decompress_lzma2(
            &mut output,
            &packed2,
            props.dict_size,
            -1,
            Compress_Options::default(),
        );
        assert!(
            dec2.is_ok() && output == input,
            "{name} {level:?}: lzma2 round trip {dec2:?}"
        );

        let mut slice = vec![0u8; size];
        let written = compress_to_slice(&mut slice, input, level, Compress_Options::default())
            .expect("slice");
        assert!(
            written == size && slice == packed,
            "{name} {level:?}: exact slice"
        );
        let short = compress_to_slice(
            &mut slice[..size - 1],
            input,
            level,
            Compress_Options::default(),
        );
        assert!(
            short == Err(general_error(General_Error::Output_Too_Short)),
            "{name} {level:?}: short slice {short:?}"
        );
    }
    return;
}

struct Lzma_Trunc_Case {
    name: &'static str,
    packed: &'static [u8],
    format: Lzma_Test_Format,
    props: Properties,
}

#[test]
fn lzma_truncated() {
    let raw_props = Properties {
        lc: 0,
        lp: 2,
        pb: 0,
        dict_size: 8 << 20,
    };
    let lzma2_props = Properties {
        lc: 0,
        lp: 0,
        pb: 0,
        dict_size: 64 << 10,
    };
    let cases = [
        Lzma_Trunc_Case {
            name: "xz .lzma",
            packed: LZMA_VECTOR_XZ,
            format: Lzma_Test_Format::Lzma,
            props: Properties::default(),
        },
        Lzma_Trunc_Case {
            name: "sdk .lzma",
            packed: LZMA_VECTOR_SDK,
            format: Lzma_Test_Format::Lzma,
            props: Properties::default(),
        },
        Lzma_Trunc_Case {
            name: "empty .lzma",
            packed: LZMA_VECTOR_EMPTY,
            format: Lzma_Test_Format::Lzma,
            props: Properties::default(),
        },
        Lzma_Trunc_Case {
            name: "raw lc0 lp2 pb0",
            packed: LZMA_VECTOR_RAW_LC0LP2,
            format: Lzma_Test_Format::Raw,
            props: raw_props,
        },
        Lzma_Trunc_Case {
            name: "lzma2 chunks",
            packed: LZMA_VECTOR_LZMA2_CHUNKS,
            format: Lzma_Test_Format::Lzma2,
            props: lzma2_props,
        },
    ];
    for case in cases {
        let mut n: usize = 0;
        while n < case.packed.len() {
            let mut output = Vec::new();
            let err = lzma_test_decode_bytes(
                &mut output,
                &case.packed[..n],
                case.format,
                case.props,
                -1,
                Compress_Options::default(),
            );
            assert!(
                err.is_err(),
                "{}: {n} of {} bytes decoded without error",
                case.name,
                case.packed.len()
            );
            n += 1;
        }
    }
    return;
}

#[test]
fn lzma_limits() {
    let inputs = lzma_test_inputs();
    let mut output = Vec::new();
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            LZMA_VECTOR_SDK,
            -1,
            Compress_Options {
                max_output_size: inputs.text.len() as i64 - 1,
                ..Compress_Options::default()
            }
        ),
        Err(general_error(General_Error::Output_Too_Short))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            LZMA_VECTOR_SDK,
            inputs.text.len() as i64 + 1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Size_Mismatch))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            LZMA_VECTOR_XZ,
            -1,
            Compress_Options {
                max_output_size: inputs.repeat.len() as i64 - 1,
                ..Compress_Options::default()
            }
        ),
        Err(general_error(General_Error::Output_Too_Short))
    );
    assert!(output.len() <= inputs.repeat.len() - 1);
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            LZMA_VECTOR_XZ,
            inputs.repeat.len() as i64,
            Compress_Options {
                max_output_size: inputs.repeat.len() as i64 - 1,
                ..Compress_Options::default()
            }
        ),
        Err(general_error(General_Error::Output_Too_Short))
    );
    assert!(output.len() <= inputs.repeat.len() - 1);
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            LZMA_VECTOR_XZ,
            inputs.repeat.len() as i64 + 1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Size_Mismatch))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            LZMA_VECTOR_XZ,
            inputs.repeat.len() as i64 - 1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Size_Mismatch))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            LZMA_VECTOR_XZ,
            -1,
            Compress_Options {
                max_output_size: inputs.repeat.len() as i64,
                ..Compress_Options::default()
            }
        ),
        Ok(())
    );
    assert!(output == inputs.repeat);
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            LZMA_VECTOR_LZMA2,
            64 << 10,
            -1,
            Compress_Options {
                max_output_size: inputs.mixed.len() as i64 - 1,
                ..Compress_Options::default()
            }
        ),
        Err(general_error(General_Error::Output_Too_Short))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            LZMA_VECTOR_LZMA2,
            64 << 10,
            inputs.mixed.len() as i64 + 1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Size_Mismatch))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            LZMA_VECTOR_LZMA2,
            64 << 10,
            inputs.mixed.len() as i64,
            Compress_Options::default()
        ),
        Ok(())
    );
    assert!(output == inputs.mixed);
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            LZMA_VECTOR_SDK,
            -1,
            Compress_Options {
                max_output_size: -1,
                ..Compress_Options::default()
            }
        ),
        Err(general_error(General_Error::Incompatible_Options))
    );
    return;
}

#[test]
fn lzma_invalid() {
    let mut output = Vec::new();
    let mut header = [0u8; HEADER_SIZE + 5];
    header[0] = 9 * 5 * 5;
    header[4] = 1;
    let mut i: usize = 5;
    while i < 13 {
        header[i] = 0xff;
        i += 1;
    }
    assert_eq!(
        decompress_from_bytes(&mut output, &header, -1, Compress_Options::default()),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    header[0] = 0x5d;
    header[HEADER_SIZE] = 1;
    assert_eq!(
        decompress_from_bytes(&mut output, &header, -1, Compress_Options::default()),
        Err(lzma_error(LZMA_Error::Corrupt_Range_Coder))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            &header[..HEADER_SIZE - 1],
            -1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Stream_Too_Short))
    );
    assert_eq!(
        decompress_raw_from_bytes(
            &mut output,
            &header[HEADER_SIZE..],
            Properties {
                lc: 9,
                lp: 0,
                pb: 0,
                dict_size: 0
            },
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    assert_eq!(
        decompress_raw_from_bytes(
            &mut output,
            &header[HEADER_SIZE..],
            Properties {
                lc: 0,
                lp: 5,
                pb: 0,
                dict_size: 0
            },
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    assert_eq!(
        decompress_raw_from_bytes(
            &mut output,
            &header[HEADER_SIZE..],
            Properties {
                lc: 0,
                lp: 0,
                pb: 5,
                dict_size: 0
            },
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    assert_eq!(
        decode_properties(&header[..4]),
        Err(general_error(General_Error::Stream_Too_Short))
    );
    assert_eq!(
        lzma2_dict_size(LZMA2_DICT_PROP_MAX + 1),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    assert_eq!(lzma2_dict_size(LZMA2_DICT_PROP_MAX), Ok(u32::MAX));
    let mut prop: u8 = 0;
    while prop < LZMA2_DICT_PROP_MAX {
        let size = lzma2_dict_size(prop).expect("size");
        assert_eq!(lzma2_dict_prop(size), prop);
        assert_eq!(lzma2_dict_prop(size - 1), prop);
        prop += 1;
    }
    let props = Properties {
        lc: 1,
        lp: 3,
        pb: 4,
        dict_size: 1 << 20,
    };
    let encoded = encode_properties(props);
    let decoded = decode_properties(&encoded).expect("decode props");
    assert_eq!(decoded, props);

    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &[3, 0, 0, 0],
            1 << 20,
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Chunk))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &[2, 0, 0, b'x', 0],
            1 << 20,
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Chunk))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &[0x80, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0],
            1 << 20,
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Chunk))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &[0xe0, 0, 0, 0, 4, 9 * 5 * 5, 0, 0, 0, 0, 0, 0],
            1 << 20,
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &[0xe0, 0, 0, 0, 4, 13, 0, 0, 0, 0, 0, 0],
            1 << 20,
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &[0xe0, 0, 0, 0, 3, 0x00, 0, 0, 0, 0, 0],
            1 << 20,
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Chunk))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &[1, 0, 0, b'x', 0x80, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0],
            1 << 20,
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Chunk))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &[1, 0, 0, b'x'],
            1 << 20,
            -1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Stream_Too_Short))
    );
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &[1, 0, 0, b'x', 2, 0, 0, b'y', 0],
            1 << 20,
            -1,
            Compress_Options::default()
        ),
        Ok(())
    );
    assert_eq!(output, b"xy");

    let mut pieces = LZMA_VECTOR_LZMA2_CHUNKS.to_vec();
    pieces[3 + 300] = 0x80 | (pieces[3 + 300] & 0x1f);
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &pieces,
            64 << 10,
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Invalid_Chunk))
    );
    return;
}

#[test]
fn lzma_lclp_rejects_before_allocating() {
    let mut output = Vec::with_capacity(1024);
    let mut stream = [0u8; HEADER_SIZE + 5];
    stream[0] = (4 * 9) + 8;
    stream[4] = 1;
    stream[5] = 0xff;
    stream[6] = 0xff;
    stream[7] = 0xff;
    stream[8] = 0xff;
    stream[9] = 0xff;
    stream[10] = 0xff;
    stream[11] = 0xff;
    stream[12] = 0xff;
    stream[HEADER_SIZE] = 1;
    assert_eq!(
        decompress_from_bytes(&mut output, &stream, -1, Compress_Options::default()),
        Err(lzma_error(LZMA_Error::Corrupt_Range_Coder))
    );
    stream[HEADER_SIZE] = 0;
    let mut i: usize = 1;
    while i < 5 {
        stream[HEADER_SIZE + i] = 0xff;
        i += 1;
    }
    assert_eq!(
        decompress_from_bytes(&mut output, &stream, -1, Compress_Options::default()),
        Err(lzma_error(LZMA_Error::Corrupt_Range_Coder))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            &stream[..HEADER_SIZE],
            -1,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Stream_Too_Short))
    );
    let props = Properties {
        lc: 8,
        lp: 4,
        pb: 0,
        dict_size: 1 << 16,
    };
    assert_eq!(
        decompress_raw_from_bytes(
            &mut output,
            &stream[HEADER_SIZE..],
            props,
            -1,
            Compress_Options::default()
        ),
        Err(lzma_error(LZMA_Error::Corrupt_Range_Coder))
    );
    let mut i: usize = 0;
    while i < 8 {
        stream[PROPERTIES_SIZE + i] = 0;
        i += 1;
    }
    i = 0;
    while i < 5 {
        stream[HEADER_SIZE + i] = 0;
        i += 1;
    }
    assert_eq!(
        decompress_from_bytes(&mut output, &stream, -1, Compress_Options::default()),
        Ok(())
    );
    return;
}

#[test]
fn lzma_normalize() {
    let mut g = Test_Lcg { state: 0x4e4f524d };
    let text = g.text(384 << 10);
    let repeat = g.repeat(128 << 10);
    let mut input = Vec::new();
    input.extend_from_slice(&text);
    input.extend_from_slice(&repeat);
    let refs: [(Level, usize, u32, usize, u32); 2] = [
        (Level::Level_1, 57533, 0x9371061c, 57549, 0x557c855c),
        (Level::Level_6, 37179, 0x0a08763a, 37186, 0x41fd158b),
    ];
    for r in refs {
        let mut options = level_options(r.0);
        options.dict_size = 64 << 10;
        let mut packed = Vec::new();
        let props =
            compress_raw_to_dynamic(&mut packed, &input, options, Compress_Options::default())
                .expect("raw");
        assert!(
            packed.len() == r.1 && crc32(&packed, 0) == r.2,
            "{:?}: raw {} bytes crc {:x}, want {} crc {:x}",
            r.0,
            packed.len(),
            crc32(&packed, 0),
            r.1,
            r.2
        );
        let mut output = Vec::new();
        decompress_raw_from_bytes(
            &mut output,
            &packed,
            props,
            input.len() as i64,
            Compress_Options::default(),
        )
        .expect("raw decode");
        assert!(output == input);
        let mut packed2 = Vec::new();
        let props2 =
            compress_lzma2_to_dynamic(&mut packed2, &input, options, Compress_Options::default())
                .expect("lzma2");
        assert!(
            packed2.len() == r.3 && crc32(&packed2, 0) == r.4,
            "{:?}: lzma2 {} bytes crc {:x}, want {} crc {:x}",
            r.0,
            packed2.len(),
            crc32(&packed2, 0),
            r.3,
            r.4
        );
        output.clear();
        decompress_lzma2_from_bytes(
            &mut output,
            &packed2,
            props2.dict_size,
            input.len() as i64,
            Compress_Options::default(),
        )
        .expect("lzma2 decode");
        assert!(output == input);
        let kinds = [Lzma_Stream_Kinds_Test::Raw, Lzma_Stream_Kinds_Test::LZMA2];
        for kind in kinds {
            let want: &[u8] = if kind == Lzma_Stream_Kinds_Test::Raw {
                &packed
            } else {
                &packed2
            };
            for size in [input.len() as i64, -1] {
                let mut aw = crate::lzma_writer_test::Append_Writer {
                    out: Vec::new(),
                    fail_at: -1,
                };
                let wkind = if kind == Lzma_Stream_Kinds_Test::Raw {
                    crate::lzma_stream_test::Lzma_Stream_Kind::Raw
                } else {
                    crate::lzma_stream_test::Lzma_Stream_Kind::LZMA2
                };
                let setup = crate::lzma_writer_test::Lzma_Writer_Setup {
                    kind: wkind,
                    level: r.0,
                    options,
                    input_size: size,
                    stream: Compress_Options::default(),
                };
                let res = crate::lzma_writer_test::lzma_writer_pack(
                    &setup,
                    &mut aw,
                    &input,
                    crate::lzma_writer_test::Write_Pattern::Random,
                );
                assert_eq!(
                    res.is_ok(),
                    true,
                    "{:?}: {kind:?} writer size {size}: {:?}",
                    r.0,
                    res
                );
                assert!(
                    aw.out == want,
                    "{:?}: {kind:?} writer size {size}: {} vs {} bytes",
                    r.0,
                    aw.out.len(),
                    want.len()
                );
            }
        }
    }
    return;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lzma_Stream_Kinds_Test {
    Raw,
    LZMA2,
}

#[test]
fn lzma_round_trip() {
    let mut inputs: Vec<Vec<u8>> = Vec::new();
    let sizes = [
        0usize, 1, 2, 3, 4, 5, 15, 16, 17, 272, 273, 274, 275, 1000, 70_000,
    ];
    for n in sizes {
        inputs.push(vec![b'x'; n]);
    }
    let mut mixed = Vec::new();
    let mut i: usize = 0;
    while i < 3000 {
        let mut k: usize = 0;
        while k < i % 300 {
            mixed.push(i as u8);
            k += 1;
        }
        i += 1;
    }
    inputs.push(mixed);
    let mut g = Test_Lcg { state: 0x1234_5678 };
    let n = 100_000 + (test_rand_next() as usize % 100_000);
    inputs.push(g.bytes(n));
    let n = 50_000 + (test_rand_next() as usize % 100_000);
    inputs.push(g.text(n));
    let n = test_rand_next() as usize % 5000;
    inputs.push(g.text(n));

    let mut variants: Vec<(&str, Options)> = Vec::new();
    for level in [
        Level::Level_0,
        Level::Level_2,
        Level::Level_5,
        Level::Level_9,
    ] {
        variants.push(("level", level_options(level)));
    }
    let mut o = level_options(Level::Level_6);
    o.end_marker = true;
    variants.push(("end marker", o));
    let mut o = level_options(Level::Level_6);
    o.dict_size = 4096;
    variants.push(("dict 4k", o));
    let mut o = level_options(Level::Level_1);
    o.dict_size = 4096;
    variants.push(("fast dict 4k", o));
    let match_finders = [
        Match_Finder_Kind::HC4,
        Match_Finder_Kind::HC5,
        Match_Finder_Kind::BT2,
        Match_Finder_Kind::BT3,
        Match_Finder_Kind::BT4,
        Match_Finder_Kind::BT5,
    ];
    for mf in match_finders {
        let mut o = level_options(Level::Level_5);
        o.match_finder = mf;
        variants.push(("normal", o));
        let mut o = level_options(Level::Level_1);
        o.match_finder = mf;
        variants.push(("fast", o));
    }
    let mut o = level_options(Level::Level_6);
    o.lc = 0;
    o.lp = 4;
    o.pb = 4;
    variants.push(("lc0 lp4 pb4", o));

    for input_idx in 0..inputs.len() {
        let input = &inputs[input_idx];
        for var_idx in 0..variants.len() {
            let name = variants[var_idx].0;
            let options = variants[var_idx].1;
            let mut packed = Vec::new();
            let props =
                compress_raw_to_dynamic(&mut packed, input, options, Compress_Options::default());
            let props = match props {
                Ok(p) => p,
                Err(err) => panic!(
                    "input {input_idx} {name} {:?}: compress_raw {err:?}",
                    options.match_finder
                ),
            };
            assert!(
                packed.len() as i64 <= compress_raw_bound(input.len() as i64),
                "input {input_idx} {name}: {} bytes over bound",
                packed.len()
            );
            let mut output = Vec::new();
            let expected = if options.end_marker {
                -1
            } else {
                input.len() as i64
            };
            let dec = decompress_raw_from_bytes(
                &mut output,
                &packed,
                props,
                expected,
                Compress_Options::default(),
            );
            assert!(
                dec == Ok(()) && output == *input,
                "input {input_idx} {name} {:?}: raw round trip {dec:?}",
                options.match_finder
            );
            if options.lc as u32 + options.lp as u32 > LZMA2_LCLP_MAX as u32 {
                continue;
            }
            let mut packed2 = Vec::new();
            let props2 = compress_lzma2_to_dynamic(
                &mut packed2,
                input,
                options,
                Compress_Options::default(),
            )
            .expect("compress_lzma2");
            assert!(
                packed2.len() as i64 <= compress_lzma2_bound(input.len() as i64),
                "input {input_idx} {name}: lzma2 {} bytes over bound",
                packed2.len()
            );
            let mut output2 = Vec::new();
            let dec2 = decompress_lzma2_from_bytes(
                &mut output2,
                &packed2,
                props2.dict_size,
                -1,
                Compress_Options::default(),
            );
            assert!(
                dec2 == Ok(()) && output2 == *input,
                "input {input_idx} {name} {:?}: lzma2 round trip {dec2:?}",
                options.match_finder
            );
        }
    }
    return;
}

#[test]
fn lzma2_chunks() {
    let mut g = Test_Lcg {
        state: test_rand_next() as u64,
    };
    let text = g.text(3 << 20);
    let noise = g.bytes(150_000 + (test_rand_next() as usize % 100_000));
    let split = (1 << 19) + (test_rand_next() as usize % (2 << 20));
    let mut input = Vec::new();
    input.extend_from_slice(&text[..split]);
    input.extend_from_slice(&noise);
    input.extend_from_slice(&text[split..]);
    let options = level_options(Level::Level_1);
    let mut packed = Vec::new();
    let props =
        compress_lzma2_to_dynamic(&mut packed, &input, options, Compress_Options::default())
            .expect("compress");
    let mut copies: usize = 0;
    let mut continued: usize = 0;
    let mut i: usize = 0;
    while i < packed.len() {
        let control = packed[i];
        if control == 0 {
            assert_eq!(i, packed.len() - 1);
            break;
        }
        if control < 0x80 {
            copies += 1;
            let n = ((packed[i + 1] as usize) << 8 | packed[i + 2] as usize) + 1;
            i += 3 + n;
            continue;
        }
        if control < 0xa0 {
            continued += 1;
        }
        let header_extra = if control >= 0xc0 { 1 } else { 0 };
        let packed_len = ((packed[i + 3] as usize) << 8 | packed[i + 4] as usize) + 1;
        i += 5 + header_extra + packed_len;
    }
    assert!(
        copies > 0 && continued > 0,
        "{copies} copy chunks, {continued} continued chunks"
    );
    let mut output = Vec::new();
    assert_eq!(
        decompress_lzma2_from_bytes(
            &mut output,
            &packed,
            props.dict_size,
            -1,
            Compress_Options::default()
        ),
        Ok(())
    );
    assert!(output == input);
    return;
}

#[test]
fn lzma_compress_arguments() {
    let input = b"hello hello hello lzma";
    let mut output = Vec::new();
    let mut o = level_options(Level::Level_6);
    o.lc = 9;
    assert_eq!(
        compress_raw_to_dynamic(&mut output, input, o, Compress_Options::default()),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    let mut o = level_options(Level::Level_6);
    o.lc = 3;
    o.lp = 2;
    assert_eq!(
        compress_lzma2_to_dynamic(&mut output, input, o, Compress_Options::default()),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    assert!(compress_raw_to_dynamic(&mut output, input, o, Compress_Options::default()).is_ok());
    let mut o = level_options(Level::Level_6);
    o.match_finder = Match_Finder_Kind::Invalid;
    assert_eq!(
        compress_raw_to_dynamic(&mut output, input, o, Compress_Options::default()),
        Err(lzma_error(LZMA_Error::Invalid_Properties))
    );
    let mut small = [0u8; HEADER_SIZE - 1];
    assert_eq!(
        compress_to_slice(
            &mut small,
            input,
            Level::Level_6,
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Output_Too_Short))
    );
    assert_eq!(compress_bound(-1), -1);
    assert_eq!(compress_bound(i64::MAX), -1);
    assert_eq!(compress_lzma2_bound(-1), -1);
    assert_eq!(compress_lzma2_bound(i64::MAX), -1);
    let dict_cases: [(u32, u32); 8] = [
        (1 << 20, 1 << 20),
        ((1 << 20) + 1, 3 << 19),
        ((2 << 20) + 1, 3 << 20),
        (5000, 6 << 10),
        (10192446, 12 << 20),
        (3 << 30, 3 << 30),
        ((3 << 30) + 1, u32::MAX),
        (u32::MAX, u32::MAX),
    ];
    for pair in dict_cases {
        let size = lzma2_dict_size(lzma2_dict_prop(pair.0)).expect("size");
        assert_eq!(
            size, pair.1,
            "dict {}: rounded to {}, want {}",
            pair.0, size, pair.1
        );
    }
    assert_eq!(
        compress_to_dynamic(
            &mut output,
            input,
            Level::Level_9,
            Compress_Options::default()
        ),
        Ok(())
    );
    let header = decode_properties(&output).expect("props");
    assert_eq!(header.dict_size, 4096);
    let mut decoded = Vec::new();
    assert_eq!(
        decompress_from_bytes(&mut decoded, &output, -1, Compress_Options::default()),
        Ok(())
    );
    assert!(decoded == input);

    let zeros = vec![0u8; 5000];
    let o9 = level_options(Level::Level_9);
    let props =
        compress_raw_to_dynamic(&mut output, &zeros, o9, Compress_Options::default()).expect("raw");
    assert_eq!(
        props,
        Properties {
            lc: o9.lc,
            lp: o9.lp,
            pb: o9.pb,
            dict_size: 6 << 10
        }
    );
    let mut slice = vec![0u8; compress_bound(zeros.len() as i64) as usize];
    let pair =
        compress_raw_to_slice(&mut slice, &zeros, o9, Compress_Options::default()).expect("slice");
    assert_eq!(pair.1, props);
    let other = compress_lzma2_to_dynamic(&mut output, &zeros, o9, Compress_Options::default())
        .expect("lzma2");
    assert_eq!(other.dict_size, props.dict_size);
    assert_eq!(
        compress_to_dynamic(
            &mut output,
            &zeros,
            Level::Level_9,
            Compress_Options::default()
        ),
        Ok(())
    );
    let header = decode_properties(&output).expect("props");
    assert_eq!(header, props);
    return;
}

#[test]
fn lzma_compress_raw_bound() {
    assert_eq!(compress_raw_bound(-1), -1);
    assert_eq!(compress_raw_bound(i64::MAX), -1);
    let mut g = Test_Lcg { state: 0x4c5a4f52 };
    for n in [0usize, 1, 2, 100, 4096, 70_000, 300_000] {
        assert_eq!(
            compress_raw_bound(n as i64) + HEADER_SIZE as i64,
            compress_bound(n as i64)
        );
        let noise = g.bytes(n);
        let exact_len = compress_raw_bound(n as i64) as usize;
        for level in [Level::Level_0, Level::Level_5] {
            for end_marker in [false, true] {
                let mut o = level_options(level);
                o.end_marker = end_marker;
                let mut packed = Vec::new();
                let res =
                    compress_raw_to_dynamic(&mut packed, &noise, o, Compress_Options::default());
                assert!(
                    res.is_ok() && packed.len() <= exact_len,
                    "{n} bytes, {level:?}, end marker {end_marker}: {res:?}, {} bytes packed",
                    packed.len()
                );
                let mut exact = vec![0u8; exact_len];
                let wr = compress_raw_to_slice(&mut exact, &noise, o, Compress_Options::default())
                    .expect("slice");
                assert!(wr.0 == packed.len());
            }
        }
    }
    return;
}

struct Lzma_Corrupt_Case {
    name: &'static str,
    packed: &'static [u8],
    format: Lzma_Test_Format,
    props: Properties,
    want: Vec<u8>,
}

#[test]
fn lzma_corrupt() {
    let inputs = lzma_test_inputs();
    let raw_props = Properties {
        lc: 0,
        lp: 2,
        pb: 0,
        dict_size: 8 << 20,
    };
    let lzma2_props = Properties {
        lc: 0,
        lp: 0,
        pb: 0,
        dict_size: 64 << 10,
    };
    let cases = [
        Lzma_Corrupt_Case {
            name: "sdk .lzma",
            packed: LZMA_VECTOR_SDK,
            format: Lzma_Test_Format::Lzma,
            props: Properties::default(),
            want: inputs.text.clone(),
        },
        Lzma_Corrupt_Case {
            name: "lzma2 chunks",
            packed: LZMA_VECTOR_LZMA2_CHUNKS,
            format: Lzma_Test_Format::Lzma2,
            props: lzma2_props,
            want: inputs.chunks.clone(),
        },
        Lzma_Corrupt_Case {
            name: "raw lc0 lp2 pb0",
            packed: LZMA_VECTOR_RAW_LC0LP2,
            format: Lzma_Test_Format::Raw,
            props: raw_props,
            want: inputs.text.clone(),
        },
    ];
    for case in cases {
        let limit = case.want.len() as i64 + 1000;
        let masks = [0x01u8, 0x80, 0xff];
        let mut accepted: usize = 0;
        let mut i: usize = 0;
        while i < case.packed.len() {
            let mask_idx = i % masks.len();
            let mut data = case.packed.to_vec();
            data[i] ^= masks[mask_idx];
            let mut output = Vec::new();
            let err = lzma_test_decode_bytes(
                &mut output,
                &data,
                case.format,
                case.props,
                -1,
                Compress_Options {
                    max_output_size: limit,
                    ..Compress_Options::default()
                },
            );
            assert!(
                output.len() as i64 <= limit,
                "{}: flip {:x} at {i} wrote {} bytes",
                case.name,
                masks[mask_idx],
                output.len()
            );
            if err.is_ok() {
                accepted += 1;
            }
            i += 1;
        }
        assert!(
            accepted < case.packed.len(),
            "{}: {accepted} of {} corruptions accepted",
            case.name,
            3 * case.packed.len()
        );

        let mut round: usize = 0;
        while round < 300 {
            let mut mutated = case.packed.to_vec();
            let count = 1 + (test_rand_next() as usize % 4);
            let mut m: usize = 0;
            while m < count {
                let n = mutated.len();
                if n == 0 {
                    break;
                }
                let op = test_rand_next() % 4;
                match op {
                    0 => {
                        let idx = test_rand_next() as usize % n;
                        mutated[idx] ^= 1 << (test_rand_next() % 8);
                    }
                    1 => {
                        let idx = test_rand_next() as usize % n;
                        mutated[idx] = test_rand_next() as u8;
                    }
                    2 => {
                        let new_len = test_rand_next() as usize % n;
                        mutated.truncate(new_len);
                    }
                    _ => {
                        let new_len = test_rand_next() as usize % n;
                        mutated.truncate(new_len);
                        let idx = test_rand_next() as usize % case.packed.len();
                        mutated.extend_from_slice(&case.packed[idx..]);
                    }
                }
                m += 1;
            }
            let kind = 1 + (test_rand_next() as usize % 3);
            let mut outputs: [Vec<u8>; 2] = [Vec::new(), Vec::new()];
            let mut errs: [Result<(), Error>; 2] = [Ok(()), Ok(())];
            let mut k: usize = 0;
            while k < 2 {
                let mut input = mutated.clone();
                let mut ctx = if k == 0 {
                    Context::init_context_from_slice(&input)
                } else {
                    stream_test_context(kind, &mut input)
                };
                errs[k] = lzma_test_decode_out(
                    &mut ctx,
                    &mut outputs[k],
                    case.format,
                    case.props,
                    -1,
                    Compress_Options {
                        max_output_size: limit,
                        ..Compress_Options::default()
                    },
                );
                assert!(
                    outputs[k].len() as i64 <= limit,
                    "{}: random corruption wrote {} bytes",
                    case.name,
                    outputs[k].len()
                );
                k += 1;
            }
            let same = (errs[0].is_ok() == errs[1].is_ok())
                && (errs[0].is_err() || outputs[0] == outputs[1]);
            assert!(
                same,
                "{}: random corruption memory {:?}, kind {kind} {:?}",
                case.name, errs[0], errs[1]
            );
            round += 1;
        }
    }
    return;
}
