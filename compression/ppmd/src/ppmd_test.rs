use crate::common::{
    decode_properties_7z, decode_properties_zip, encode_properties_7z, encode_properties_zip,
    init_context_from_slice, init_context_from_stream, Error, General_Error, Level, Options,
    PPMd_Error, Properties, Restore_Method, Variant, CUT_OFF_MEM_SIZE_MIN, MEMORY_MAX,
    MEM_SIZE_MAX, MEM_SIZE_MIN, PROPERTIES_ZIP_SIZE, ZIP_MEM_SIZE_MAX,
};
use crate::decoder::{decompress_from_bytes, decompress_from_context};
use crate::encoder::{compress_to_dynamic, compress_to_slice};
use crate::io;
use crate::test_support::*;

struct Context_Unpack {
    output: Vec<u8>,
    bytes_written: i64,
    rest: [u8; 5],
    rest_err: Result<(), io::Error>,
    err: Result<(), Error>,
}

fn unpack_kind(
    kind: Stream_Kind,
    packed: &[u8],
    props: Properties,
    expected: isize,
    options: Options,
) -> Context_Unpack {
    match kind {
        Stream_Kind::Memory => {
            let mut ctx = init_context_from_slice(packed);
            let err = decompress_from_context(&mut ctx, props, expected, options);
            let mut rest = [0u8; 5];
            let rest_err = ctx.read_slice(&mut rest);
            return Context_Unpack {
                output: ctx.output.clone(),
                bytes_written: ctx.bytes_written,
                rest,
                rest_err,
                err,
            };
        }
        Stream_Kind::Bytes_Reader => {
            let mut tr = Trickle_Reader {
                data: packed,
                position: 0,
                chunk: 65_536,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let err = decompress_from_context(&mut ctx, props, expected, options);
            let mut rest = [0u8; 5];
            let rest_err = ctx.read_slice(&mut rest);
            return Context_Unpack {
                output: ctx.output.clone(),
                bytes_written: ctx.bytes_written,
                rest,
                rest_err,
                err,
            };
        }
        Stream_Kind::One_Byte_No_Seek => {
            let mut tr = Trickle_Reader {
                data: packed,
                position: 0,
                chunk: 1,
                seekable: false,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let err = decompress_from_context(&mut ctx, props, expected, options);
            let mut rest = [0u8; 5];
            let rest_err = ctx.read_slice(&mut rest);
            return Context_Unpack {
                output: ctx.output.clone(),
                bytes_written: ctx.bytes_written,
                rest,
                rest_err,
                err,
            };
        }
        Stream_Kind::Odd_Chunks_Seekable => {
            let mut tr = Trickle_Reader {
                data: packed,
                position: 0,
                chunk: 4097,
                seekable: true,
            };
            let mut ctx = init_context_from_stream(&mut tr);
            let err = decompress_from_context(&mut ctx, props, expected, options);
            let mut rest = [0u8; 5];
            let rest_err = ctx.read_slice(&mut rest);
            return Context_Unpack {
                output: ctx.output.clone(),
                bytes_written: ctx.bytes_written,
                rest,
                rest_err,
                err,
            };
        }
    }
}

fn unpack_check(
    label: &str,
    kind: Stream_Kind,
    packed: &[u8],
    props: Properties,
    want: &[u8],
    expected: isize,
) {
    let mut input: Vec<u8> = packed.to_vec();
    input.extend_from_slice(&PPMD_TEST_TRAILER);
    let result = unpack_kind(kind, &input, props, expected, Options::default());
    assert!(
        result.err.is_ok(),
        "{} {} size {}: {:?}",
        label,
        kind as u8,
        expected,
        result.err
    );
    assert!(
        result.output == want,
        "{} {}: output differs {} vs {}",
        label,
        kind as u8,
        result.output.len(),
        want.len()
    );
    assert!(
        result.bytes_written == result.output.len() as i64,
        "bytes_written"
    );
    assert!(
        result.rest_err.is_ok() && result.rest == PPMD_TEST_TRAILER,
        "{} trailer {:?} {:?}",
        label,
        result.rest,
        result.rest_err
    );
    return;
}

fn ppmd_test_unpack(label: &str, packed: &[u8], props: Properties, want: &[u8], expected: isize) {
    let mut ki: usize = 0;
    while ki < KINDS.len() {
        unpack_check(label, KINDS[ki], packed, props, want, expected);
        ki += 1;
    }
    let mut data: Vec<u8> = packed.to_vec();
    data.extend_from_slice(&PPMD_TEST_TRAILER);
    let mut g = Lcg {
        state: 0x1234_5678 ^ (packed.len() as u64),
    };
    let chunk = 1 + (g.next() % 8192) as usize;
    let seekable = (g.next() & 1) == 0;
    let mut tr = Trickle_Reader {
        data: &data,
        position: 0,
        chunk,
        seekable,
    };
    let mut ctx = init_context_from_stream(&mut tr);
    let err = decompress_from_context(&mut ctx, props, expected, Options::default());
    let mut rest = [0u8; 5];
    let rest_err = ctx.read_slice(&mut rest);
    assert!(err.is_ok(), "{} trickle: {:?}", label, err);
    assert!(ctx.output == want, "{} trickle output differs", label);
    assert!(
        rest_err.is_ok() && rest == PPMD_TEST_TRAILER,
        "{} trickle trailer {:?} {:?}",
        label,
        rest,
        rest_err
    );
    return;
}

fn ppmd_test_pack(label: &str, input: &[u8], props: Properties, end_marker: bool, want: &[u8]) {
    let mut packed: Vec<u8> = Vec::new();
    let err = compress_to_dynamic(&mut packed, input, props, end_marker, Options::default());
    assert!(
        err.is_ok() && packed == want,
        "{}: {:?} {} vs {} bytes",
        label,
        err,
        packed.len(),
        want.len()
    );
    return;
}

fn ppmd_test_round_trip(input: &[u8], props: Properties, end_marker: bool) {
    let mut packed: Vec<u8> = Vec::new();
    let err = compress_to_dynamic(&mut packed, input, props, end_marker, Options::default());
    assert!(
        err.is_ok(),
        "{:?} end {} {} bytes: compress {:?}",
        props,
        end_marker,
        input.len(),
        err
    );

    let mut slice: Vec<u8> = Vec::new();
    slice.resize(packed.len(), 0);
    let slice_result = compress_to_slice(&mut slice, input, props, end_marker, Options::default());
    match slice_result {
        Ok(n) => {
            assert!(
                n == packed.len() && slice == packed,
                "{:?} end {}: slice compress differs",
                props,
                end_marker
            );
        }
        Err(err) => panic!("{:?} slice compress {:?}", props, err),
    }
    if !slice.is_empty() {
        let mut short: Vec<u8> = Vec::new();
        short.resize(slice.len() - 1, 0);
        let short_err = compress_to_slice(&mut short, input, props, end_marker, Options::default());
        assert_eq!(
            short_err,
            Err(Error::General(General_Error::Output_Too_Short)),
            "{:?} short slice",
            props
        );
    }

    let mut output: Vec<u8> = Vec::new();
    let err = decompress_from_bytes(
        &mut output,
        &packed,
        props,
        input.len() as isize,
        Options::default(),
    );
    assert!(
        err.is_ok() && output == input,
        "{:?} end {} {} bytes: decompress {:?} {} bytes",
        props,
        end_marker,
        input.len(),
        err,
        output.len()
    );
    if end_marker {
        let err = decompress_from_bytes(&mut output, &packed, props, -1, Options::default());
        assert!(
            err.is_ok() && output == input,
            "{:?} unknown size decompress {:?}",
            props,
            err
        );
    }
    return;
}

#[test]
fn ppmd_vectors() {
    let inputs = ppmd_inputs();
    ppmd_test_unpack(
        "7z",
        PPMD_VECTOR_7Z,
        props_7z(),
        &inputs.text,
        inputs.text.len() as isize,
    );
    ppmd_test_pack("7z", &inputs.text, props_7z(), false, PPMD_VECTOR_7Z);

    struct Zip_Case<'a> {
        name: &'a str,
        body: &'a [u8],
        props: Properties,
    }
    let zips: [Zip_Case; 2] = [
        Zip_Case {
            name: "zip mx5",
            body: PPMD_VECTOR_ZIP5,
            props: props_zip5(),
        },
        Zip_Case {
            name: "zip mx9",
            body: PPMD_VECTOR_ZIP9,
            props: props_zip9(),
        },
    ];
    let mut zi: usize = 0;
    while zi < zips.len() {
        let z = &zips[zi];
        let decoded = decode_properties_zip(z.body);
        assert!(
            decoded.is_ok() && decoded.unwrap() == z.props,
            "{} decode props {:?}",
            z.name,
            decoded
        );
        let encoded = encode_properties_zip(z.props);
        assert!(encoded.is_ok(), "{} encode props {:?}", z.name, encoded);
        if let Ok(bytes) = encoded {
            assert_eq!(
                &bytes[..],
                &z.body[..PROPERTIES_ZIP_SIZE],
                "{} encoded props",
                z.name
            );
        }
        let stream = &z.body[PROPERTIES_ZIP_SIZE..];
        ppmd_test_unpack(
            z.name,
            stream,
            z.props,
            &inputs.text,
            inputs.text.len() as isize,
        );
        ppmd_test_unpack(z.name, stream, z.props, &inputs.text, -1);
        ppmd_test_pack(z.name, &inputs.text, z.props, true, stream);
        zi += 1;
    }

    struct Restore_Case<'a> {
        name: &'a str,
        packed: &'a [u8],
        restore: Restore_Method,
    }
    let restores: [Restore_Case; 2] = [
        Restore_Case {
            name: "restart",
            packed: PPMD_VECTOR_I_RESTART,
            restore: Restore_Method::Restart,
        },
        Restore_Case {
            name: "cut off",
            packed: PPMD_VECTOR_I_CUT_OFF,
            restore: Restore_Method::Cut_Off,
        },
    ];
    let mut ri: usize = 0;
    while ri < restores.len() {
        let r = &restores[ri];
        let props = Properties {
            variant: Variant::I,
            order: 16,
            mem_size: 1 << 16,
            restore: r.restore,
        };
        ppmd_test_unpack(
            r.name,
            r.packed,
            props,
            &inputs.text,
            inputs.text.len() as isize,
        );
        ppmd_test_unpack(r.name, r.packed, props, &inputs.text, -1);
        ppmd_test_pack(r.name, &inputs.text, props, true, r.packed);
        ri += 1;
    }

    let freeze = Properties {
        variant: Variant::I,
        order: 16,
        mem_size: 1 << 16,
        restore: Restore_Method::Freeze,
    };
    let mut output: Vec<u8> = Vec::new();
    let err = decompress_from_bytes(
        &mut output,
        PPMD_VECTOR_I_RESTART,
        freeze,
        -1,
        Options::default(),
    );
    assert_eq!(
        err,
        Err(Error::PPMd(PPMd_Error::Unsupported_Restore_Method))
    );
    assert_eq!(output.len(), 0);
    let mut packed: Vec<u8> = Vec::new();
    let err = compress_to_dynamic(&mut packed, &inputs.text, freeze, false, Options::default());
    assert_eq!(
        err,
        Err(Error::PPMd(PPMd_Error::Unsupported_Restore_Method))
    );
    assert_eq!(packed.len(), 0);
    return;
}

#[test]
fn ppmd_round_trip() {
    let inputs = ppmd_inputs();
    let one: [u8; 1] = [42];
    let cases: [&[u8]; 6] = [
        &[],
        &one,
        &inputs.text,
        &inputs.random,
        &inputs.repeat,
        &inputs.mixed,
    ];
    let variants: [Variant; 2] = [Variant::H, Variant::I];
    let levels: [Level; 3] = [Level::Level_0, Level::Level_5, Level::Level_9];
    let mut ci: usize = 0;
    while ci < cases.len() {
        let mut vi: usize = 0;
        while vi < variants.len() {
            let mut li: usize = 0;
            while li < levels.len() {
                let props = crate::common::level_properties(
                    variants[vi],
                    levels[li],
                    cases[ci].len() as isize,
                );
                ppmd_test_round_trip(cases[ci], props, false);
                ppmd_test_round_trip(cases[ci], props, true);
                li += 1;
            }
            vi += 1;
        }
        ci += 1;
    }
    let mut g = Lcg { state: 0x98765432 };
    let mut round: usize = 0;
    while round < 8 {
        let start = (g.next() as usize) % inputs.mixed.len();
        let len = (g.next() as usize) % (inputs.mixed.len() - start + 1);
        let input = &inputs.mixed[start..start + len];
        let variant = if (g.next() & 1) == 0 {
            Variant::H
        } else {
            Variant::I
        };
        let level_idx = g.next() % 10;
        let level = match Level::from_i32(level_idx as i32) {
            Some(l) => l,
            None => Level::Level_0,
        };
        let props = crate::common::level_properties(variant, level, len as isize);
        ppmd_test_round_trip(input, props, (g.next() & 1) == 0);
        round += 1;
    }
    let mut skewed: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < 1000 {
        skewed.push(b'a');
        if i % 13 == 0 {
            skewed.push((i / 13 + 1) as u8);
        }
        i += 1;
    }
    let orders: [u8; 2] = [2, 4];
    let mut oi: usize = 0;
    while oi < orders.len() {
        let props = Properties {
            variant: Variant::I,
            order: orders[oi],
            mem_size: 1 << 16,
            restore: Restore_Method::Restart,
        };
        ppmd_test_round_trip(&skewed, props, false);
        oi += 1;
    }
    return;
}

#[test]
fn ppmd_restore_methods() {
    let inputs = ppmd_inputs();
    let start_off = inputs.text.len() - 8000;
    let input = &inputs.mixed[start_off..start_off + 12_000];
    let mems: [u32; 4] = [MEM_SIZE_MIN, CUT_OFF_MEM_SIZE_MIN, 3001, 1 << 14];
    let mut mi: usize = 0;
    while mi < mems.len() {
        let mem = mems[mi];
        let i_orders: [u8; 3] = [2, 6, 16];
        let mut oi: usize = 0;
        while oi < i_orders.len() {
            let restores: [Restore_Method; 2] = [Restore_Method::Restart, Restore_Method::Cut_Off];
            let mut ri: usize = 0;
            while ri < restores.len() {
                if restores[ri] == Restore_Method::Cut_Off && mem < CUT_OFF_MEM_SIZE_MIN {
                    ri += 1;
                    continue;
                }
                let props = Properties {
                    variant: Variant::I,
                    order: i_orders[oi],
                    mem_size: mem,
                    restore: restores[ri],
                };
                ppmd_test_round_trip(input, props, true);
                ri += 1;
            }
            oi += 1;
        }
        let h_orders: [u8; 4] = [2, 6, 16, 64];
        let mut hi: usize = 0;
        while hi < h_orders.len() {
            let props = Properties {
                variant: Variant::H,
                order: h_orders[hi],
                mem_size: mem,
                restore: Restore_Method::Restart,
            };
            ppmd_test_round_trip(input, props, false);
            hi += 1;
        }
        mi += 1;
    }
    return;
}

struct Ppmd_Reference {
    name: &'static str,
    variant: Variant,
    level: Level,
    size: usize,
    crc: u32,
}

const PPMD_REFERENCES: [Ppmd_Reference; 20] = [
    Ppmd_Reference {
        name: "text",
        variant: Variant::H,
        level: Level::Level_0,
        size: 1306,
        crc: 0x7c61b3f6,
    },
    Ppmd_Reference {
        name: "text",
        variant: Variant::H,
        level: Level::Level_5,
        size: 1324,
        crc: 0xc0423905,
    },
    Ppmd_Reference {
        name: "text",
        variant: Variant::H,
        level: Level::Level_9,
        size: 1670,
        crc: 0x5b209f26,
    },
    Ppmd_Reference {
        name: "text",
        variant: Variant::I,
        level: Level::Level_0,
        size: 1298,
        crc: 0x0adabe43,
    },
    Ppmd_Reference {
        name: "text",
        variant: Variant::I,
        level: Level::Level_5,
        size: 1351,
        crc: 0xd4ba660a,
    },
    Ppmd_Reference {
        name: "text",
        variant: Variant::I,
        level: Level::Level_9,
        size: 1402,
        crc: 0x6180b39d,
    },
    Ppmd_Reference {
        name: "random",
        variant: Variant::H,
        level: Level::Level_5,
        size: 4266,
        crc: 0x14f86258,
    },
    Ppmd_Reference {
        name: "random",
        variant: Variant::I,
        level: Level::Level_5,
        size: 4274,
        crc: 0xfda452da,
    },
    Ppmd_Reference {
        name: "repeat",
        variant: Variant::H,
        level: Level::Level_0,
        size: 2065,
        crc: 0x1bad7ef0,
    },
    Ppmd_Reference {
        name: "repeat",
        variant: Variant::H,
        level: Level::Level_5,
        size: 2100,
        crc: 0x4ed2eedc,
    },
    Ppmd_Reference {
        name: "repeat",
        variant: Variant::H,
        level: Level::Level_9,
        size: 2258,
        crc: 0xd87375cc,
    },
    Ppmd_Reference {
        name: "repeat",
        variant: Variant::I,
        level: Level::Level_0,
        size: 2042,
        crc: 0x2e19c9a0,
    },
    Ppmd_Reference {
        name: "repeat",
        variant: Variant::I,
        level: Level::Level_5,
        size: 2082,
        crc: 0xa29266bf,
    },
    Ppmd_Reference {
        name: "repeat",
        variant: Variant::I,
        level: Level::Level_9,
        size: 2105,
        crc: 0xb9a7a2f5,
    },
    Ppmd_Reference {
        name: "mixed",
        variant: Variant::H,
        level: Level::Level_0,
        size: 7682,
        crc: 0x3ee2dd42,
    },
    Ppmd_Reference {
        name: "mixed",
        variant: Variant::H,
        level: Level::Level_5,
        size: 7700,
        crc: 0x7090427a,
    },
    Ppmd_Reference {
        name: "mixed",
        variant: Variant::H,
        level: Level::Level_9,
        size: 8114,
        crc: 0x0794aaf4,
    },
    Ppmd_Reference {
        name: "mixed",
        variant: Variant::I,
        level: Level::Level_0,
        size: 7656,
        crc: 0x4ede987d,
    },
    Ppmd_Reference {
        name: "mixed",
        variant: Variant::I,
        level: Level::Level_5,
        size: 7728,
        crc: 0x288c4fc8,
    },
    Ppmd_Reference {
        name: "mixed",
        variant: Variant::I,
        level: Level::Level_9,
        size: 7806,
        crc: 0x223ce75d,
    },
];

fn input_by_name<'a>(inputs: &'a Ppmd_Inputs, name: &str) -> &'a [u8] {
    match name {
        "text" => return &inputs.text,
        "random" => return &inputs.random,
        "repeat" => return &inputs.repeat,
        "mixed" => return &inputs.mixed,
        _ => return &[],
    }
}

#[test]
fn ppmd_compress_matches_reference() {
    let inputs = ppmd_inputs();
    let mut ri: usize = 0;
    while ri < PPMD_REFERENCES.len() {
        let r = &PPMD_REFERENCES[ri];
        let input = input_by_name(&inputs, r.name);
        let props = crate::common::level_properties(r.variant, r.level, input.len() as isize);
        let mut packed: Vec<u8> = Vec::new();
        let err = compress_to_dynamic(
            &mut packed,
            input,
            props,
            r.variant == Variant::I,
            Options::default(),
        );
        assert!(
            err.is_ok(),
            "{} {:?} {:?}: compress {:?}",
            r.name,
            r.variant,
            r.level,
            err
        );
        assert!(
            packed.len() == r.size && crc32(&packed) == r.crc,
            "{} {:?} {:?}: {} bytes crc {:x}, want {} bytes crc {:x}",
            r.name,
            r.variant,
            r.level,
            packed.len(),
            crc32(&packed),
            r.size,
            r.crc
        );
        let mut output: Vec<u8> = Vec::new();
        let err = decompress_from_bytes(
            &mut output,
            &packed,
            props,
            input.len() as isize,
            Options::default(),
        );
        assert!(
            err.is_ok() && output == input,
            "{} {:?} {:?}: round trip {:?}",
            r.name,
            r.variant,
            r.level,
            err
        );
        ri += 1;
    }
    return;
}

#[test]
fn ppmd_truncated() {
    let inputs = ppmd_inputs();
    struct Case<'a> {
        name: &'a str,
        packed: &'a [u8],
        props: Properties,
        expected: isize,
        full_len: usize,
    }
    let zip5 = PPMD_VECTOR_ZIP5;
    let cases: [Case; 4] = [
        Case {
            name: "7z",
            packed: PPMD_VECTOR_7Z,
            props: props_7z(),
            expected: inputs.text.len() as isize,
            full_len: PPMD_VECTOR_7Z.len(),
        },
        Case {
            name: "zip mx5",
            packed: &zip5[PROPERTIES_ZIP_SIZE..],
            props: props_zip5(),
            expected: inputs.text.len() as isize,
            full_len: zip5.len() - PROPERTIES_ZIP_SIZE,
        },
        Case {
            name: "zip mx5 unsized",
            packed: &zip5[PROPERTIES_ZIP_SIZE..],
            props: props_zip5(),
            expected: -1,
            full_len: zip5.len() - PROPERTIES_ZIP_SIZE,
        },
        Case {
            name: "restart unsized",
            packed: PPMD_VECTOR_I_RESTART,
            props: Properties {
                variant: Variant::I,
                order: 16,
                mem_size: 1 << 16,
                restore: Restore_Method::Restart,
            },
            expected: -1,
            full_len: PPMD_VECTOR_I_RESTART.len(),
        },
    ];
    let mut g = Lcg { state: 0x13579bdf };
    let mut ci: usize = 0;
    while ci < cases.len() {
        let c = &cases[ci];
        let total = 24 + c.packed.len() / 23;
        let mut k: usize = 0;
        while k < total {
            let n: usize;
            if k < 16 {
                n = k;
            } else if k < 24 {
                n = c.full_len - 24 + k;
            } else {
                n = 16 + (g.next() as usize) % (c.full_len - 24);
            }
            let mut output: Vec<u8> = Vec::new();
            let opts = Options {
                max_output_size: inputs.text.len() as isize + 1000,
                ..Options::default()
            };
            let err = decompress_from_bytes(&mut output, &c.packed[..n], c.props, c.expected, opts);
            assert!(
                err.is_err(),
                "{}: {} of {} bytes decoded without error",
                c.name,
                n,
                c.packed.len()
            );
            k += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn ppmd_corrupt() {
    let inputs = ppmd_inputs();
    struct Case<'a> {
        name: &'a str,
        packed: &'a [u8],
        props: Properties,
        expected: isize,
    }
    let cases: [Case; 2] = [
        Case {
            name: "7z",
            packed: PPMD_VECTOR_7Z,
            props: props_7z(),
            expected: inputs.text.len() as isize,
        },
        Case {
            name: "restart unsized",
            packed: PPMD_VECTOR_I_RESTART,
            props: Properties {
                variant: Variant::I,
                order: 16,
                mem_size: 1 << 16,
                restore: Restore_Method::Restart,
            },
            expected: -1,
        },
    ];
    let mut g = Lcg { state: 0xabcdef01 };
    let mut ci: usize = 0;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut data: Vec<u8> = c.packed.to_vec();
        let limit = inputs.text.len() + 1000;
        let edge: usize = 16;
        let edge_masks: [u8; 3] = [0x01, 0x80, 0xFF];
        let interior = c.packed.len() - 2 * edge;
        let mut accepted: usize = 0;
        let mut tried: usize = 0;
        let total = 2 * edge * 3 + (interior / 56) * 3;
        let mut k: usize = 0;
        while k < total {
            data.copy_from_slice(c.packed);
            let idx: usize;
            let mask: u8;
            if k < 2 * edge * 3 {
                if k < edge * 3 {
                    idx = k / 3;
                } else {
                    idx = interior + k / 3;
                }
                mask = edge_masks[k % 3];
            } else {
                idx = edge + (g.next() as usize) % interior;
                mask = (1 + g.next() % 255) as u8;
                if (g.next() & 3) == 0 {
                    let at = edge + (g.next() as usize) % interior;
                    data[at] ^= (1 + g.next() % 255) as u8;
                }
            }
            data[idx] ^= mask;
            let mut output: Vec<u8> = Vec::new();
            let opts = Options {
                max_output_size: limit as isize,
                ..Options::default()
            };
            let err = decompress_from_bytes(&mut output, &data, c.props, c.expected, opts);
            assert!(
                output.len() <= limit,
                "{}: flip {:x} at {} wrote {} bytes",
                c.name,
                mask,
                idx,
                output.len()
            );
            if err.is_ok() {
                accepted += 1;
            }
            tried += 1;
            k += 1;
        }
        assert!(
            accepted < tried / 4,
            "{}: {} of {} corruptions accepted",
            c.name,
            accepted,
            tried
        );
        ci += 1;
    }
    return;
}

#[test]
fn ppmd_limits() {
    let inputs = ppmd_inputs();
    let mut output: Vec<u8> = Vec::new();
    let zip5 = PPMD_VECTOR_ZIP5;
    let stream = &zip5[PROPERTIES_ZIP_SIZE..];
    let size = inputs.text.len() as isize;
    let opts = Options {
        max_output_size: size - 1,
        ..Options::default()
    };
    assert_eq!(
        decompress_from_bytes(&mut output, PPMD_VECTOR_7Z, props_7z(), size, opts),
        Err(Error::General(General_Error::Output_Too_Short))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            PPMD_VECTOR_7Z,
            props_7z(),
            size - 1,
            Options::default()
        ),
        Err(Error::General(General_Error::Size_Mismatch))
    );

    let opts = Options {
        max_output_size: size - 1,
        ..Options::default()
    };
    assert_eq!(
        decompress_from_bytes(&mut output, stream, props_zip5(), -1, opts),
        Err(Error::General(General_Error::Output_Too_Short))
    );
    assert!(output.len() <= (size - 1) as usize);
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            stream,
            props_zip5(),
            size + 1,
            Options::default()
        ),
        Err(Error::General(General_Error::Size_Mismatch))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            stream,
            props_zip5(),
            size - 1,
            Options::default()
        ),
        Err(Error::General(General_Error::Size_Mismatch))
    );
    let opts = Options {
        max_output_size: size,
        ..Options::default()
    };
    assert_eq!(
        decompress_from_bytes(&mut output, stream, props_zip5(), -1, opts),
        Ok(())
    );
    assert!(output == inputs.text);
    let opts = Options {
        max_output_size: -1,
        ..Options::default()
    };
    assert_eq!(
        decompress_from_bytes(&mut output, stream, props_zip5(), -1, opts),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut packed: Vec<u8> = Vec::new();
    let opts = Options {
        max_output_size: -1,
        ..Options::default()
    };
    assert_eq!(
        compress_to_dynamic(&mut packed, &inputs.text, props_zip5(), false, opts),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    return;
}

#[test]
fn ppmd_runtime_memory_limit() {
    let inputs = ppmd_inputs();
    let zip5 = PPMD_VECTOR_ZIP5;
    let stream = &zip5[PROPERTIES_ZIP_SIZE..];
    let props = props_zip5();
    let huge = decode_properties_7z(&[6, 0xdb, 0xff, 0xff, 0xff]);
    assert!(huge.is_ok());
    let huge_props = match huge {
        Ok(p) => p,
        Err(_) => return,
    };

    struct Limit_Case<'a> {
        props: Properties,
        packed: &'a [u8],
        limit: isize,
    }
    let refused: [Limit_Case; 3] = [
        Limit_Case {
            props,
            packed: stream,
            limit: 1,
        },
        Limit_Case {
            props,
            packed: stream,
            limit: props.mem_size as isize - 1,
        },
        Limit_Case {
            props: huge_props,
            packed: PPMD_VECTOR_7Z,
            limit: 64 << 20,
        },
    ];
    let mut ri: usize = 0;
    while ri < refused.len() {
        let c = &refused[ri];
        let mut output: Vec<u8> = Vec::new();
        let opts = Options {
            max_memory: c.limit,
            ..Options::default()
        };
        let err = decompress_from_bytes(
            &mut output,
            c.packed,
            c.props,
            inputs.text.len() as isize,
            opts,
        );
        assert_eq!(
            err,
            Err(Error::General(General_Error::Memory_Limit_Exceeded)),
            "mem {} limit {}",
            c.props.mem_size,
            c.limit
        );
        assert_eq!(output.len(), 0);
        ri += 1;
    }
    let limits: [isize; 3] = [props.mem_size as isize, 0, 1 << 30];
    let mut li: usize = 0;
    while li < limits.len() {
        let mut output: Vec<u8> = Vec::new();
        let opts = Options {
            max_memory: limits[li],
            ..Options::default()
        };
        let err =
            decompress_from_bytes(&mut output, stream, props, inputs.text.len() as isize, opts);
        assert!(
            err.is_ok() && output == inputs.text,
            "max_memory {}: {:?}",
            limits[li],
            err
        );
        li += 1;
    }
    let mut output: Vec<u8> = Vec::new();
    let opts = Options {
        max_memory: -1,
        ..Options::default()
    };
    assert_eq!(
        decompress_from_bytes(&mut output, stream, props, inputs.text.len() as isize, opts),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    return;
}

#[test]
fn ppmd_memory_limit() {
    if MEMORY_MAX as u64 >= MEM_SIZE_MAX as u64 {
        return;
    }
    let mut output: Vec<u8> = Vec::new();
    let mut packed: Vec<u8> = Vec::new();
    let input: [u8; 3] = [1, 2, 3];
    let mems: [u32; 3] = [MEMORY_MAX as u32 + 1, 1 << 31, MEM_SIZE_MAX];
    let mut mi: usize = 0;
    while mi < mems.len() {
        let mem = mems[mi];
        let props_list: [Properties; 2] = [
            Properties {
                variant: Variant::H,
                order: 6,
                mem_size: mem,
                restore: Restore_Method::Restart,
            },
            Properties {
                variant: Variant::I,
                order: 6,
                mem_size: mem,
                restore: Restore_Method::Cut_Off,
            },
        ];
        let mut pi: usize = 0;
        while pi < props_list.len() {
            assert_eq!(
                decompress_from_bytes(
                    &mut output,
                    PPMD_VECTOR_7Z,
                    props_list[pi],
                    100,
                    Options::default()
                ),
                Err(Error::General(General_Error::Memory_Limit_Exceeded))
            );
            assert_eq!(
                compress_to_dynamic(
                    &mut packed,
                    &input,
                    props_list[pi],
                    false,
                    Options::default()
                ),
                Err(Error::General(General_Error::Memory_Limit_Exceeded))
            );
            pi += 1;
        }
        mi += 1;
    }
    let decoded = decode_properties_7z(&[6, 0xdb, 0xff, 0xff, 0xff]);
    assert!(decoded.is_ok());
    if let Ok(props) = decoded {
        assert_eq!(props.mem_size, MEM_SIZE_MAX);
        assert_eq!(
            decompress_from_bytes(&mut output, PPMD_VECTOR_7Z, props, 100, Options::default()),
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        );
    }
    return;
}

#[test]
fn ppmd_invalid() {
    let mut output: Vec<u8> = Vec::new();
    let mut packed: Vec<u8> = Vec::new();
    let input: [u8; 3] = [1, 2, 3];
    assert_eq!(Restore_Method::from_u8(3), None);
    let invalid: [Properties; 8] = [
        Properties {
            variant: Variant::H,
            order: 1,
            mem_size: 1 << 20,
            restore: Restore_Method::Restart,
        },
        Properties {
            variant: Variant::H,
            order: 65,
            mem_size: 1 << 20,
            restore: Restore_Method::Restart,
        },
        Properties {
            variant: Variant::I,
            order: 17,
            mem_size: 1 << 20,
            restore: Restore_Method::Restart,
        },
        Properties {
            variant: Variant::H,
            order: 6,
            mem_size: MEM_SIZE_MIN - 1,
            restore: Restore_Method::Restart,
        },
        Properties {
            variant: Variant::I,
            order: 6,
            mem_size: MEM_SIZE_MAX + 1,
            restore: Restore_Method::Restart,
        },
        Properties {
            variant: Variant::H,
            order: 6,
            mem_size: 1 << 20,
            restore: Restore_Method::Cut_Off,
        },
        Properties {
            variant: Variant::H,
            order: 6,
            mem_size: 1 << 20,
            restore: Restore_Method::Freeze,
        },
        Properties {
            variant: Variant::I,
            order: 6,
            mem_size: CUT_OFF_MEM_SIZE_MIN - 1,
            restore: Restore_Method::Cut_Off,
        },
    ];
    let mut ii: usize = 0;
    while ii < invalid.len() {
        let expected =
            if invalid[ii].restore == Restore_Method::Freeze && invalid[ii].variant == Variant::I {
                Error::PPMd(PPMd_Error::Invalid_Properties)
            } else if invalid[ii].variant == Variant::H
                && invalid[ii].restore == Restore_Method::Cut_Off
            {
                Error::PPMd(PPMd_Error::Invalid_Properties)
            } else {
                Error::PPMd(PPMd_Error::Invalid_Properties)
            };
        assert_eq!(
            decompress_from_bytes(
                &mut output,
                PPMD_VECTOR_7Z,
                invalid[ii],
                100,
                Options::default()
            ),
            Err(expected),
            "invalid {}",
            ii
        );
        assert_eq!(
            compress_to_dynamic(&mut packed, &input, invalid[ii], false, Options::default()),
            Err(expected),
            "invalid compress {}",
            ii
        );
        ii += 1;
    }

    let h = Properties {
        variant: Variant::H,
        order: 6,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    };
    let i = Properties {
        variant: Variant::I,
        order: 6,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    };
    assert_eq!(
        decompress_from_bytes(&mut output, &[1, 0, 0, 0, 0], h, 10, Options::default()),
        Err(Error::PPMd(PPMd_Error::Corrupt_Data))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            &[0, 0xff, 0xff, 0xff, 0xff],
            h,
            10,
            Options::default()
        ),
        Err(Error::PPMd(PPMd_Error::Corrupt_Data))
    );
    assert_eq!(
        decompress_from_bytes(
            &mut output,
            &[0xff, 0xff, 0xff, 0xff],
            i,
            10,
            Options::default()
        ),
        Err(Error::PPMd(PPMd_Error::Corrupt_Data))
    );
    let mut escape: Vec<u8> = PPMD_VECTOR_7Z.to_vec();
    escape[8] ^= 0xe0;
    let opts = Options {
        max_output_size: 200_000,
        ..Options::default()
    };
    assert_eq!(
        decompress_from_bytes(&mut output, &escape, props_7z(), -1, opts),
        Err(Error::PPMd(PPMd_Error::Corrupt_Data))
    );
    assert_eq!(
        decompress_from_bytes(&mut output, &[0, 0, 0], h, 10, Options::default()),
        Err(Error::General(General_Error::Stream_Too_Short))
    );
    assert_eq!(
        decompress_from_bytes(&mut output, &[], i, 10, Options::default()),
        Err(Error::General(General_Error::Stream_Too_Short))
    );
    assert_eq!(
        decompress_from_bytes(&mut output, &[], i, 0, Options::default()),
        Err(Error::General(General_Error::Stream_Too_Short))
    );
    return;
}

#[test]
fn ppmd_properties() {
    let p7 = decode_properties_7z(&[6, 0, 0, 0, 1]);
    assert!(p7.is_ok());
    let props7 = match p7 {
        Ok(p) => p,
        Err(_) => return,
    };
    assert_eq!(
        props7,
        Properties {
            variant: Variant::H,
            order: 6,
            mem_size: 1 << 24,
            restore: Restore_Method::Restart
        }
    );
    let e7 = encode_properties_7z(props7);
    assert_eq!(e7, Ok([6u8, 0, 0, 0, 1]));
    assert_eq!(
        decode_properties_7z(&[6, 0, 0, 0]),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );
    assert_eq!(
        decode_properties_7z(&[1, 0, 0, 0, 1]),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );
    assert_eq!(
        decode_properties_7z(&[6, 0, 4, 0, 0]),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );
    assert_eq!(
        encode_properties_7z(props_zip5()),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );

    let pz = decode_properties_zip(&[0x07, 0x20]);
    assert_eq!(pz, Err(Error::PPMd(PPMd_Error::Unsupported_Restore_Method)));
    let freeze_props = Properties {
        variant: Variant::I,
        order: 8,
        mem_size: 1 << 20,
        restore: Restore_Method::Freeze,
    };
    assert_eq!(
        encode_properties_zip(freeze_props),
        Err(Error::PPMd(PPMd_Error::Unsupported_Restore_Method))
    );
    let pz = decode_properties_zip(&[0xff, 0x1f]);
    assert!(pz.is_ok());
    let props_zip = match pz {
        Ok(p) => p,
        Err(_) => return,
    };
    assert_eq!(
        props_zip,
        Properties {
            variant: Variant::I,
            order: 16,
            mem_size: ZIP_MEM_SIZE_MAX,
            restore: Restore_Method::Cut_Off
        }
    );
    assert_eq!(encode_properties_zip(props_zip), Ok([0xffu8, 0x1f]));
    assert_eq!(
        decode_properties_zip(&[0x07]),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );
    assert_eq!(
        decode_properties_zip(&[0x00, 0x00]),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );
    assert_eq!(
        decode_properties_zip(&[0x07, 0x30]),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );
    let bad_mem = Properties {
        variant: Variant::I,
        order: 8,
        mem_size: 3 << 19,
        restore: Restore_Method::Restart,
    };
    assert_eq!(
        encode_properties_zip(bad_mem),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );
    let too_big = Properties {
        variant: Variant::I,
        order: 8,
        mem_size: 512 << 20,
        restore: Restore_Method::Restart,
    };
    assert_eq!(
        encode_properties_zip(too_big),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );
    assert_eq!(
        encode_properties_zip(props_7z()),
        Err(Error::PPMd(PPMd_Error::Invalid_Properties))
    );

    assert_eq!(
        crate::common::level_properties(Variant::H, Level::Default, -1),
        Properties {
            variant: Variant::H,
            order: 6,
            mem_size: 1 << 24,
            restore: Restore_Method::Restart
        }
    );
    assert_eq!(
        crate::common::level_properties(Variant::I, Level::Default, -1),
        Properties {
            variant: Variant::I,
            order: 8,
            mem_size: 1 << 24,
            restore: Restore_Method::Restart
        }
    );
    assert_eq!(
        crate::common::level_properties(Variant::H, Level::Fastest, -1),
        Properties {
            variant: Variant::H,
            order: 3,
            mem_size: 1 << 19,
            restore: Restore_Method::Restart
        }
    );
    assert_eq!(
        crate::common::level_properties(Variant::I, Level::Fastest, -1),
        Properties {
            variant: Variant::I,
            order: 3,
            mem_size: 1 << 20,
            restore: Restore_Method::Restart
        }
    );
    assert_eq!(
        crate::common::level_properties(Variant::H, Level::Best, -1),
        Properties {
            variant: Variant::H,
            order: 32,
            mem_size: 1 << 28,
            restore: Restore_Method::Restart
        }
    );
    assert_eq!(
        crate::common::level_properties(Variant::I, Level::Best, -1),
        Properties {
            variant: Variant::I,
            order: 12,
            mem_size: 1 << 28,
            restore: Restore_Method::Cut_Off
        }
    );
    assert_eq!(
        crate::common::level_properties(Variant::H, Level::Default, 1000).mem_size,
        1 << 16
    );
    assert_eq!(
        crate::common::level_properties(Variant::I, Level::Default, 1000).mem_size,
        1 << 20
    );
    assert_eq!(
        crate::common::level_properties(Variant::H, Level::Default, 100_000).mem_size,
        1 << 21
    );
    assert_eq!(
        crate::common::level_properties(Variant::H, Level::Fastest, 1 << 30).mem_size,
        1 << 19
    );
    return;
}

#[test]
fn ppmd_reader_init_bad_input() {
    use crate::decoder::{reader_destroy, reader_init, Reader};
    let input_h = [1u8, 0, 0, 0, 0];
    let mut ctx = init_context_from_slice(&input_h);
    let mut r: Reader = Reader::default();
    let props_h = Properties {
        variant: Variant::H,
        order: 6,
        mem_size: 1 << 16,
        restore: Restore_Method::Restart,
    };
    let err = reader_init(&mut r, &mut ctx, props_h, -1, Options::default());
    assert_eq!(err, Err(Error::PPMd(PPMd_Error::Corrupt_Data)));
    reader_destroy(&mut r);
    drop(r);

    let input_i = [0xFFu8, 0xFF, 0xFF, 0xFF];
    let mut ctx = init_context_from_slice(&input_i);
    let mut r: Reader = Reader::default();
    let props_i = Properties {
        variant: Variant::I,
        order: 6,
        mem_size: 1 << 16,
        restore: Restore_Method::Restart,
    };
    let err = reader_init(&mut r, &mut ctx, props_i, -1, Options::default());
    assert_eq!(err, Err(Error::PPMd(PPMd_Error::Corrupt_Data)));
    reader_destroy(&mut r);
    return;
}
