//!

use crate::common::*;
use crate::compress::*;
use crate::decompress::*;
use crate::xxhash::xxh32;

const LZ4_TEST_TRAILER: [u8; 5] = [b'O', b'd', b'i', b'n', b'!'];

const LZ4_VECTOR_B4_LINKED: &[u8] = include_bytes!("../assets/lz4_vector_b4_linked.bin");
const LZ4_VECTOR_B4_CHECKSUM: &[u8] = include_bytes!("../assets/lz4_vector_b4_checksum.bin");
const LZ4_VECTOR_B4_NOCRC: &[u8] = include_bytes!("../assets/lz4_vector_b4_nocrc.bin");
const LZ4_VECTOR_B5: &[u8] = include_bytes!("../assets/lz4_vector_b5.bin");
const LZ4_VECTOR_B6: &[u8] = include_bytes!("../assets/lz4_vector_b6.bin");
const LZ4_VECTOR_B7_HC: &[u8] = include_bytes!("../assets/lz4_vector_b7_hc.bin");
const LZ4_VECTOR_LEGACY: &[u8] = include_bytes!("../assets/lz4_vector_legacy.bin");
const LZ4_VECTOR_STORED: &[u8] = include_bytes!("../assets/lz4_vector_stored.bin");
const LZ4_VECTOR_DICT: &[u8] = include_bytes!("../assets/lz4_vector_dict.bin");
const LZ4_VECTOR_EMPTY: &[u8] = include_bytes!("../assets/lz4_vector_empty.bin");

struct Progress_Log {
    calls: Vec<Progress>,
    cancel_at: usize,
}

impl Progress_Proc for Progress_Log {
    fn progress(&mut self, progress: &Progress) -> bool {
        self.calls.push(progress.clone());
        return self.cancel_at > 0 && self.calls.len() >= self.cancel_at;
    }
}

fn progress_options<'a>(log: &'a mut Progress_Log, mut options: Options<'a>) -> Options<'a> {
    options.progress = Some(log);
    return options;
}

fn expect_error(result: Result<usize, Error>, want: Error, label: &str) {
    match result {
        Ok(n) => panic!("{}: expected {:?}, got Ok({})", label, want, n),
        Err(err) => {
            assert!(err == want, "{}: got {:?}, want {:?}", label, err, want);
        }
    }
    return;
}

fn expect_void_error(result: Result<(), Error>, want: Error, label: &str) {
    match result {
        Ok(()) => panic!("{}: expected {:?}, got Ok", label, want),
        Err(err) => {
            assert!(err == want, "{}: got {:?}, want {:?}", label, err, want);
        }
    }
    return;
}

struct Lz4_Test_Lcg {
    state: u64,
}

fn lz4_test_lcg_next(g: &mut Lz4_Test_Lcg) -> u32 {
    g.state = g
        .state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    return (g.state >> 32) as u32;
}

fn lz4_test_lcg_text(g: &mut Lz4_Test_Lcg, size: usize) -> Vec<u8> {
    let words: [&[u8]; 8] = [
        b"\x6fdin ",
        b"block ",
        b"frame ",
        b"match ",
        b"literal ",
        b"token ",
        b"offset ",
        b"window\n",
    ];
    let mut data: Vec<u8> = vec![0; size];
    let mut i: usize = 0;
    while i < size {
        let word = words[(lz4_test_lcg_next(g) as usize) % words.len()];
        let mut k: usize = 0;
        while k < word.len() {
            if i == size {
                break;
            }
            data[i] = word[k];
            i += 1;
            k += 1;
        }
    }
    return data;
}

fn lz4_test_lcg_bytes(g: &mut Lz4_Test_Lcg, size: usize) -> Vec<u8> {
    let mut data: Vec<u8> = vec![0; size];
    let mut i: usize = 0;
    while i < size {
        data[i] = (lz4_test_lcg_next(g) >> 24) as u8;
        i += 1;
    }
    return data;
}

fn lz4_test_lcg_repeat(g: &mut Lz4_Test_Lcg, size: usize) -> Vec<u8> {
    let chunk = lz4_test_lcg_bytes(g, 1000);
    let mut data: Vec<u8> = vec![0; size];
    let mut i: usize = 0;
    while i < size {
        let n = if size - i < chunk.len() {
            size - i
        } else {
            chunk.len()
        };
        data[i..i + n].copy_from_slice(&chunk[..n]);
        let mut k: usize = 0;
        while k < 3 {
            let r = (lz4_test_lcg_next(g) as usize) % n;
            data[i + r] = lz4_test_lcg_next(g) as u8;
            k += 1;
        }
        i += 1000;
    }
    return data;
}

struct Lz4_Test_Inputs {
    repeat: Vec<u8>,
    text: Vec<u8>,
    random: Vec<u8>,
    dictionary: Vec<u8>,
}

fn lz4_test_inputs() -> Lz4_Test_Inputs {
    let mut g = Lz4_Test_Lcg { state: 0x4c5a34 };
    let repeat = lz4_test_lcg_repeat(&mut g, 70_000);
    let text = lz4_test_lcg_text(&mut g, 1500);
    let random = lz4_test_lcg_bytes(&mut g, 300);
    let dictionary = lz4_test_lcg_text(&mut g, 3000);
    return Lz4_Test_Inputs {
        repeat,
        text,
        random,
        dictionary,
    };
}

fn lz4_test_unpack_frame(name: &str, packed: &[u8], want: &[u8], dictionary: &[u8], trailer: bool) {
    let mut data: Vec<u8> = Vec::with_capacity(packed.len() + 5);
    data.extend_from_slice(packed);
    if trailer {
        data.extend_from_slice(&LZ4_TEST_TRAILER);
    }
    let mut ctx = init_context_from_slice(&data);
    let mut output: Vec<u8> = Vec::new();
    let result =
        decompress_frame_from_context(&mut output, &mut ctx, -1, Options::default(), dictionary);
    match result {
        Ok(()) => {}
        Err(err) => panic!("{}, memory: decompress_frame returned {:?}", name, err),
    }
    assert!(
        output == want,
        "{}, memory: output differs ({} vs {} bytes)",
        name,
        output.len(),
        want.len()
    );
    if trailer {
        let mut rest: [u8; 5] = [0; 5];
        match read_slice(&mut ctx, &mut rest) {
            Ok(()) => {}
            Err(err) => panic!("{}, memory: trailer read failed: {:?}", name, err),
        }
        assert!(
            rest == LZ4_TEST_TRAILER,
            "{}: bytes after frame were {:?}",
            name,
            rest
        );
    }
    destroy_context(&mut ctx);
    return;
}

#[test]
fn compress_lz4_frame_vectors() {
    let inputs = lz4_test_inputs();
    lz4_test_unpack_frame("B4 linked", LZ4_VECTOR_B4_LINKED, &inputs.repeat, &[], true);
    lz4_test_unpack_frame(
        "B4 checksum",
        LZ4_VECTOR_B4_CHECKSUM,
        &inputs.repeat,
        &[],
        true,
    );
    lz4_test_unpack_frame(
        "B4 no frame crc",
        LZ4_VECTOR_B4_NOCRC,
        &inputs.repeat,
        &[],
        true,
    );
    lz4_test_unpack_frame("B5", LZ4_VECTOR_B5, &inputs.text, &[], true);
    lz4_test_unpack_frame("B6", LZ4_VECTOR_B6, &inputs.text, &[], true);
    lz4_test_unpack_frame("B7 HC", LZ4_VECTOR_B7_HC, &inputs.text, &[], true);
    lz4_test_unpack_frame("stored", LZ4_VECTOR_STORED, &inputs.random, &[], true);
    lz4_test_unpack_frame("empty", LZ4_VECTOR_EMPTY, &[], &[], true);
    lz4_test_unpack_frame(
        "dictionary",
        LZ4_VECTOR_DICT,
        &inputs.text,
        &inputs.dictionary,
        true,
    );
    lz4_test_unpack_frame("legacy", LZ4_VECTOR_LEGACY, &inputs.repeat, &[], false);
    return;
}

#[test]
fn compress_lz4_concatenated_frames() {
    let inputs = lz4_test_inputs();
    let skippable: [u8; 11] = [0x5a, 0x2a, 0x4d, 0x18, 3, 0, 0, 0, b'x', b'y', b'z'];

    let mut packed: Vec<u8> = Vec::new();
    packed.extend_from_slice(LZ4_VECTOR_B5);
    packed.extend_from_slice(&skippable);
    packed.extend_from_slice(LZ4_VECTOR_EMPTY);
    packed.extend_from_slice(LZ4_VECTOR_B4_LINKED);
    packed.extend_from_slice(LZ4_VECTOR_LEGACY);
    packed.extend_from_slice(LZ4_VECTOR_STORED);

    let mut want: Vec<u8> = Vec::new();
    want.extend_from_slice(&inputs.text);
    want.extend_from_slice(&inputs.repeat);
    want.extend_from_slice(&inputs.repeat);
    want.extend_from_slice(&inputs.random);
    lz4_test_unpack_frame("concatenated", &packed, &want, &[], true);

    lz4_test_unpack_frame("skippable only", &skippable, &[], &[], true);

    let mut truncated: Vec<u8> = Vec::new();
    truncated.extend_from_slice(LZ4_VECTOR_B5);
    truncated.extend_from_slice(&skippable[..skippable.len() - 1]);
    let mut ctx = init_context_from_slice(&truncated);
    let mut output: Vec<u8> = Vec::new();
    let result = decompress_frame_from_context(&mut output, &mut ctx, -1, Options::default(), &[]);
    expect_void_error(
        result,
        Error::General(General_Error::Stream_Too_Short),
        "truncated skippable",
    );
    assert!(
        output == inputs.text,
        "truncated skippable frame output differs"
    );
    destroy_context(&mut ctx);
    return;
}

#[test]
fn compress_lz4_block_vectors() {
    struct Vector {
        block: &'static [u8],
        want: &'static str,
    }
    let vectors: [Vector; 6] = [
        Vector {
            block: &[0x00],
            want: "",
        },
        Vector {
            block: &[0x50, b'h', b'e', b'l', b'l', b'o'],
            want: "hello",
        },
        Vector {
            block: &[0x1f, b'a', 1, 0, 1, 0x50, b'b', b'c', b'd', b'e', b'f'],
            want: "aaaaaaaaaaaaaaaaaaaaabcdef",
        },
        Vector {
            block: &[0x10, b'a', 1, 0, 0x00],
            want: "aaaaa",
        },
        Vector {
            block: &[0x30, b'a', b'b', b'c', 3, 0, 0x10, b'x'],
            want: "abcabcax",
        },
        Vector {
            block: &[
                0xf0, 0x00, b'a', b'b', b'c', b'd', b'e', b'f', b'g', b'h', b'i', b'j', b'k', b'l',
                b'm', b'n', b'o',
            ],
            want: "abcdefghijklmno",
        },
    ];
    let mut i: usize = 0;
    while i < vectors.len() {
        let v = &vectors[i];
        let mut output: Vec<u8> = Vec::new();
        let result = decompress_block_from_bytes(
            &mut output,
            v.block,
            v.want.len() as isize,
            Options::default(),
            &[],
        );
        match result {
            Ok(()) => {}
            Err(err) => panic!("{:?}: decompress_block returned {:?}", v.block, err),
        }
        assert!(
            output == v.want.as_bytes(),
            "{:?}: got {:?}, want {:?}",
            v.block,
            String::from_utf8_lossy(&output),
            v.want
        );
        i += 1;
    }
    return;
}

#[test]
fn compress_lz4_block_errors() {
    struct Vector {
        block: &'static [u8],
        capacity: usize,
        want: Error,
    }
    let vectors: [Vector; 11] = [
        Vector {
            block: &[0x10, b'a', 0, 0, 0x00],
            capacity: 64,
            want: Error::LZ4(LZ4_Error::Invalid_Offset),
        },
        Vector {
            block: &[0x10, b'a', 2, 0, 0x00],
            capacity: 64,
            want: Error::LZ4(LZ4_Error::Offset_Out_Of_Range),
        },
        Vector {
            block: &[0x50, b'a', b'b'],
            capacity: 64,
            want: Error::LZ4(LZ4_Error::Literal_Overrun),
        },
        Vector {
            block: &[0xf0, 255, 255],
            capacity: 64,
            want: Error::LZ4(LZ4_Error::Literal_Overrun),
        },
        Vector {
            block: &[0xf0],
            capacity: 64,
            want: Error::General(General_Error::Stream_Too_Short),
        },
        Vector {
            block: &[0x50, b'h', b'e', b'l', b'l', b'o'],
            capacity: 4,
            want: Error::General(General_Error::Output_Too_Short),
        },
        Vector {
            block: &[0x1f, b'a', 1, 0, 1, 0x00],
            capacity: 10,
            want: Error::General(General_Error::Output_Too_Short),
        },
        Vector {
            block: &[0x10],
            capacity: 64,
            want: Error::LZ4(LZ4_Error::Literal_Overrun),
        },
        Vector {
            block: &[0x10, b'a', 1],
            capacity: 64,
            want: Error::General(General_Error::Stream_Too_Short),
        },
        Vector {
            block: &[0x1f, b'a', 1, 0],
            capacity: 64,
            want: Error::General(General_Error::Stream_Too_Short),
        },
        Vector {
            block: &[],
            capacity: 64,
            want: Error::General(General_Error::Stream_Too_Short),
        },
    ];
    let mut i: usize = 0;
    while i < vectors.len() {
        let v = &vectors[i];
        let mut output: Vec<u8> = vec![0; v.capacity];
        let result = decompress_block_to_slice(&mut output, v.block, Options::default(), &[]);
        expect_error(result, v.want, "block error");
        i += 1;
    }
    return;
}

#[test]
fn compress_lz4_block_round_trip() {
    let inputs = lz4_test_inputs();
    let short: [u8; 13] = [
        b'a', b'b', b'c', b'd', b'a', b'b', b'c', b'd', b'a', b'b', b'c', b'd', b'a',
    ];
    let cases: [(&str, &[u8]); 7] = [
        ("empty", &[]),
        ("one", &short[..1]),
        ("twelve", &short[..12]),
        ("thirteen", &short[..]),
        ("text", &inputs.text),
        ("random", &inputs.random),
        ("repeat", &inputs.repeat),
    ];
    let mut ci: usize = 0;
    while ci < cases.len() {
        let name = cases[ci].0;
        let data = cases[ci].1;
        let mut lvl: i32 = 1;
        while lvl <= 12 {
            let level = level_from_i32(lvl);
            let mut state = LZ4::new();
            let mut packed: Vec<u8> = vec![0; compress_block_bound(data.len() as isize) as usize];
            let n = match compress_block_to_slice(
                Some(&mut state),
                &mut packed,
                data,
                level,
                Options::default(),
                &[],
            ) {
                Ok(n) => n,
                Err(err) => panic!("{}, level {}: compress_block returned {:?}", name, lvl, err),
            };

            let mut dynamic_packed: Vec<u8> = Vec::new();
            match compress_block_to_dynamic(
                &mut dynamic_packed,
                data,
                level,
                Options::default(),
                &[],
            ) {
                Ok(()) => {}
                Err(err) => panic!(
                    "{}, level {}: dynamic compress returned {:?}",
                    name, lvl, err
                ),
            }
            assert!(
                dynamic_packed == packed[..n],
                "{}, level {}: dynamic compress differs",
                name,
                lvl
            );

            let mut output: Vec<u8> = vec![0; data.len()];
            let w =
                match decompress_block_to_slice(&mut output, &packed[..n], Options::default(), &[])
                {
                    Ok(n) => n,
                    Err(err) => panic!("{}, level {}: decompress returned {:?}", name, lvl, err),
                };
            assert!(
                w == data.len() && output == data,
                "{}, level {}: round trip failed",
                name,
                lvl
            );

            let mut input_vec: Vec<u8> = packed[..n].to_vec();
            let mut ctx = init_context_from_slice(&input_vec);
            let mut unpacked: Vec<u8> = Vec::new();
            match decompress_block_from_context(
                &mut unpacked,
                &mut ctx,
                data.len() as isize,
                Options::default(),
                &[],
            ) {
                Ok(()) => {}
                Err(err) => panic!("{}, level {}: context decode returned {:?}", name, lvl, err),
            }
            assert!(
                unpacked == data,
                "{}, level {}: context round trip differs",
                name,
                lvl
            );
            destroy_context(&mut ctx);
            input_vec.clear();
            lvl += 1;
        }
        ci += 1;
    }
    return;
}

#[test]
fn compress_lz4_block_output_too_short() {
    let mut state = LZ4::new();
    let input = b"Hellope, World!";
    let mut output: Vec<u8> = vec![0; compress_block_bound(input.len() as isize) as usize];
    let n = match compress_block_to_slice(
        Some(&mut state),
        &mut output,
        input,
        Level::Default,
        Options::default(),
        &[],
    ) {
        Ok(n) => n,
        Err(err) => panic!("compress failed: {:?}", err),
    };
    let result = compress_block_to_slice(
        Some(&mut state),
        &mut output[..n - 1],
        input,
        Level::Default,
        Options::default(),
        &[],
    );
    expect_error(
        result,
        Error::General(General_Error::Output_Too_Short),
        "block output too short",
    );
    return;
}

#[test]
fn compress_lz4_frame_round_trip() {
    let inputs = lz4_test_inputs();
    let mut data: Vec<u8> = Vec::new();
    while data.len() < 200_000 {
        data.extend_from_slice(&inputs.repeat);
        data.extend_from_slice(&inputs.text);
    }

    let options_list: [Frame_Options; 5] = [
        Frame_Options {
            block_max_size: Block_Max_Size::Max_4MiB,
            flags: DEFAULT_FRAME_FLAGS,
            dictionary_id: None,
        },
        Frame_Options {
            block_max_size: Block_Max_Size::Max_64KiB,
            flags: DEFAULT_FRAME_FLAGS,
            dictionary_id: None,
        },
        Frame_Options {
            block_max_size: Block_Max_Size::Max_64KiB,
            flags: DEFAULT_FRAME_FLAGS
                .with(Frame_Flag::Independent_Blocks)
                .with(Frame_Flag::Block_Checksum),
            dictionary_id: None,
        },
        Frame_Options {
            block_max_size: Block_Max_Size::Max_256KiB,
            flags: Frame_Flags::EMPTY,
            dictionary_id: None,
        },
        Frame_Options {
            block_max_size: Block_Max_Size::Max_1MiB,
            flags: DEFAULT_FRAME_FLAGS.with(Frame_Flag::Block_Checksum),
            dictionary_id: Some(0),
        },
    ];
    let levels: [Level; 4] = [
        Level::Level_1,
        Level::Level_2,
        Level::Level_5,
        Level::Level_10,
    ];
    let inputs_list: [&[u8]; 3] = [&[], &inputs.random, &data];
    let mut oi: usize = 0;
    while oi < options_list.len() {
        let options = options_list[oi];
        let mut li: usize = 0;
        while li < levels.len() {
            let level = levels[li];
            let mut ii: usize = 0;
            while ii < inputs_list.len() {
                let input = inputs_list[ii];
                let mut packed: Vec<u8> = Vec::new();
                match compress_frame_to_dynamic(
                    &mut packed,
                    input,
                    level,
                    options,
                    Options::default(),
                    &[],
                ) {
                    Ok(()) => {}
                    Err(err) => panic!("compress_frame returned {:?}", err),
                }
                if options.dictionary_id.is_some() {
                    let mut output: Vec<u8> = Vec::new();
                    expect_void_error(
                        decompress_frame_from_bytes(
                            &mut output,
                            &packed,
                            -1,
                            Options::default(),
                            &[],
                        ),
                        Error::LZ4(LZ4_Error::Dictionary_Required),
                        "dictionary required",
                    );
                    lz4_test_unpack_frame("frame", &packed, input, &[0], true);
                } else {
                    lz4_test_unpack_frame("frame", &packed, input, &[], true);
                }
                ii += 1;
            }
            li += 1;
        }
        oi += 1;
    }
    return;
}

#[test]
fn compress_lz4_dictionary_round_trip() {
    let inputs = lz4_test_inputs();
    let mut lvl: i32 = 1;
    while lvl <= 12 {
        let level = level_from_i32(lvl);
        let mut state = LZ4::new();
        let bound = compress_block_bound(inputs.text.len() as isize) as usize;
        let mut plain: Vec<u8> = vec![0; bound];
        let mut packed: Vec<u8> = vec![0; bound];
        let plain_n = match compress_block_to_slice(
            Some(&mut state),
            &mut plain,
            &inputs.text,
            level,
            Options::default(),
            &[],
        ) {
            Ok(n) => n,
            Err(err) => panic!("plain compress failed: {:?}", err),
        };
        let n = match compress_block_to_slice(
            Some(&mut state),
            &mut packed,
            &inputs.text,
            level,
            Options::default(),
            &inputs.dictionary,
        ) {
            Ok(n) => n,
            Err(err) => panic!("dictionary compress failed: {:?}", err),
        };
        assert!(
            n < plain_n,
            "level {}: dictionary did not help ({} vs {})",
            lvl,
            n,
            plain_n
        );

        let mut output: Vec<u8> = vec![0; inputs.text.len()];
        let w = match decompress_block_to_slice(
            &mut output,
            &packed[..n],
            Options::default(),
            &inputs.dictionary,
        ) {
            Ok(n) => n,
            Err(err) => panic!("level {}: dictionary decode failed: {:?}", lvl, err),
        };
        assert!(
            w == output.len() && output == inputs.text,
            "level {}: dictionary round trip differs",
            lvl
        );

        let mut without: Vec<u8> = vec![0; inputs.text.len()];
        let result = decompress_block_to_slice(&mut without, &packed[..n], Options::default(), &[]);
        expect_error(
            result,
            Error::LZ4(LZ4_Error::Offset_Out_Of_Range),
            "dictionary missing",
        );
        lvl += 1;
    }

    let mut data: Vec<u8> = Vec::new();
    while data.len() < 150_000 {
        data.extend_from_slice(&inputs.text);
        data.extend_from_slice(&inputs.random);
    }
    let independent_values: [bool; 2] = [false, true];
    let frame_levels: [Level; 3] = [Level::Level_1, Level::Level_4, Level::Level_11];
    let mut ind_i: usize = 0;
    while ind_i < independent_values.len() {
        let independent = independent_values[ind_i];
        let mut li: usize = 0;
        while li < frame_levels.len() {
            let level = frame_levels[li];
            let mut packed: Vec<u8> = Vec::new();
            let mut flags = DEFAULT_FRAME_FLAGS;
            if independent {
                flags = flags.with(Frame_Flag::Independent_Blocks);
            }
            let options = Frame_Options {
                block_max_size: Block_Max_Size::Max_64KiB,
                flags,
                dictionary_id: Some(0x12345678),
            };
            match compress_frame_to_dynamic(
                &mut packed,
                &data,
                level,
                options,
                Options::default(),
                &inputs.dictionary,
            ) {
                Ok(()) => {}
                Err(err) => panic!("dictionary frame compress failed: {:?}", err),
            }
            lz4_test_unpack_frame("dictionary frame", &packed, &data, &inputs.dictionary, true);
            li += 1;
        }
        ind_i += 1;
    }
    return;
}

#[test]
fn compress_lz4_frame_errors() {
    let inputs = lz4_test_inputs();
    struct Corruption {
        offset: usize,
        value: u8,
        want: Error,
    }
    let corruptions: [Corruption; 7] = [
        Corruption {
            offset: 0,
            value: 0x05,
            want: Error::LZ4(LZ4_Error::Invalid_Magic),
        },
        Corruption {
            offset: 4,
            value: 0x24,
            want: Error::LZ4(LZ4_Error::Unsupported_Version),
        },
        Corruption {
            offset: 4,
            value: 0x66,
            want: Error::LZ4(LZ4_Error::Reserved_Bit_Set),
        },
        Corruption {
            offset: 5,
            value: 0x30,
            want: Error::LZ4(LZ4_Error::Invalid_Block_Max_Size),
        },
        Corruption {
            offset: 5,
            value: 0x51,
            want: Error::LZ4(LZ4_Error::Reserved_Bit_Set),
        },
        Corruption {
            offset: 6,
            value: 0x00,
            want: Error::LZ4(LZ4_Error::Header_Checksum_Failed),
        },
        Corruption {
            offset: LZ4_VECTOR_B5.len() - 1,
            value: 0x00,
            want: Error::LZ4(LZ4_Error::Content_Checksum_Failed),
        },
    ];
    let mut ci: usize = 0;
    while ci < corruptions.len() {
        let c = &corruptions[ci];
        let mut corrupt: Vec<u8> = LZ4_VECTOR_B5.to_vec();
        corrupt[c.offset] = c.value;
        let mut output: Vec<u8> = Vec::new();
        let result =
            decompress_frame_from_bytes(&mut output, &corrupt, -1, Options::default(), &[]);
        expect_void_error(result, c.want, "corrupt frame");
        ci += 1;
    }

    let mut checksummed: Vec<u8> = LZ4_VECTOR_B4_CHECKSUM.to_vec();
    let idx = checksummed.len() - 12;
    checksummed[idx] ^= 0x01;
    let mut output: Vec<u8> = Vec::new();
    let result =
        decompress_frame_from_bytes(&mut output, &checksummed, -1, Options::default(), &[]);
    expect_void_error(
        result,
        Error::LZ4(LZ4_Error::Block_Checksum_Failed),
        "block checksum",
    );

    let mut state = LZ4::new();
    let mut sized: Vec<u8> = vec![
        0;
        compress_frame_bound(
            inputs.text.len() as isize,
            &Frame_Options {
                block_max_size: Block_Max_Size::Max_4MiB,
                flags: DEFAULT_FRAME_FLAGS,
                dictionary_id: None,
            }
        ) as usize
    ];
    let n = match compress_frame_to_slice(
        Some(&mut state),
        &mut sized,
        &inputs.text,
        Level::Default,
        Frame_Options {
            block_max_size: Block_Max_Size::Max_4MiB,
            flags: DEFAULT_FRAME_FLAGS,
            dictionary_id: None,
        },
        Options::default(),
        &[],
    ) {
        Ok(n) => n,
        Err(err) => panic!("sized compress failed: {:?}", err),
    };
    sized[6] += 1;
    sized[14] = (xxh32(&sized[4..14]) >> 8) as u8;
    let mut output: Vec<u8> = Vec::new();
    expect_void_error(
        decompress_frame_from_bytes(&mut output, &sized[..n], -1, Options::default(), &[]),
        Error::General(General_Error::Size_Mismatch),
        "content size",
    );

    let mut stored: Vec<u8> = vec![
        0;
        compress_frame_bound(
            inputs.random.len() as isize,
            &Frame_Options {
                block_max_size: Block_Max_Size::Max_4MiB,
                flags: DEFAULT_FRAME_FLAGS,
                dictionary_id: None,
            }
        ) as usize
    ];
    let m = match compress_frame_to_slice(
        Some(&mut state),
        &mut stored,
        &inputs.random,
        Level::Default,
        Frame_Options {
            block_max_size: Block_Max_Size::Max_4MiB,
            flags: DEFAULT_FRAME_FLAGS,
            dictionary_id: None,
        },
        Options::default(),
        &[],
    ) {
        Ok(n) => n,
        Err(err) => panic!("stored compress failed: {:?}", err),
    };
    stored[6] -= 1;
    stored[14] = (xxh32(&stored[4..14]) >> 8) as u8;
    output.clear();
    expect_void_error(
        decompress_frame_from_bytes(&mut output, &stored[..m], -1, Options::default(), &[]),
        Error::General(General_Error::Size_Mismatch),
        "stored past content size",
    );

    let mut oversized: [u8; 14] = [
        0x04, 0x22, 0x4d, 0x18, 0x40, 0x40, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
    ];
    oversized[6] = (xxh32(&oversized[4..6]) >> 8) as u8;
    output.clear();
    expect_void_error(
        decompress_frame_from_bytes(&mut output, &oversized, -1, Options::default(), &[]),
        Error::LZ4(LZ4_Error::Block_Too_Large),
        "oversized block",
    );
    return;
}

#[test]
fn compress_lz4_many_matches() {
    let mut g = Lz4_Test_Lcg { state: 0x6d61 };
    let mut text: [u8; 200] = [0; 200];
    let mut i: usize = 0;
    while i < text.len() {
        text[i] = b'a' + (lz4_test_lcg_next(&mut g) % 26) as u8;
        i += 1;
    }
    let mut data: Vec<u8> = Vec::new();
    let mut k: isize = 80;
    while k >= 4 {
        data.extend_from_slice(&text[..k as usize]);
        data.push(128 + k as u8);
        k -= 1;
    }
    data.extend_from_slice(&text);
    let levels: [Level; 2] = [Level::Level_10, Level::Level_12];
    let mut li: usize = 0;
    while li < levels.len() {
        let mut packed: Vec<u8> = Vec::new();
        match compress_frame_to_dynamic(
            &mut packed,
            &data,
            levels[li],
            Frame_Options {
                block_max_size: Block_Max_Size::Max_4MiB,
                flags: DEFAULT_FRAME_FLAGS,
                dictionary_id: None,
            },
            Options::default(),
            &[],
        ) {
            Ok(()) => {}
            Err(err) => panic!("many matches compress failed: {:?}", err),
        }
        let mut output: Vec<u8> = Vec::new();
        match decompress_frame_from_bytes(&mut output, &packed, -1, Options::default(), &[]) {
            Ok(()) => {}
            Err(err) => panic!("many matches decompress failed: {:?}", err),
        }
        assert!(output == data, "many matches round trip differs");
        li += 1;
    }
    return;
}

#[test]
fn compress_lz4_frame_truncation() {
    let b4_checksum_prefix = &LZ4_VECTOR_B4_CHECKSUM[..200];
    let frames: [&[u8]; 4] = [
        LZ4_VECTOR_B5,
        LZ4_VECTOR_STORED,
        LZ4_VECTOR_EMPTY,
        b4_checksum_prefix,
    ];
    let mut fi: usize = 0;
    while fi < frames.len() {
        let frame = frames[fi];
        let mut cut: usize = 0;
        while cut < frame.len() {
            let mut output: Vec<u8> = Vec::new();
            match decompress_frame_from_bytes(
                &mut output,
                &frame[..cut],
                -1,
                Options::default(),
                &[],
            ) {
                Ok(()) => panic!(
                    "frame of {} bytes cut at {}: decompress_frame succeeded",
                    frame.len(),
                    cut
                ),
                Err(_) => {}
            }
            cut += 1;
        }
        fi += 1;
    }
    return;
}

#[test]
fn compress_lz4_frame_bit_flips() {
    let inputs = lz4_test_inputs();
    let frame = LZ4_VECTOR_B5;
    let mut i: usize = 0;
    while i < frame.len() {
        let mut bit: u32 = 0;
        while bit < 8 {
            let mut corrupt: Vec<u8> = frame.to_vec();
            corrupt[i] ^= 1 << bit;
            let mut output: Vec<u8> = Vec::new();
            let result =
                decompress_frame_from_bytes(&mut output, &corrupt, -1, Options::default(), &[]);
            let ok = match result {
                Ok(()) => output == inputs.text,
                Err(_) => true,
            };
            assert!(ok, "flipped bit {} of byte {}: wrong output", bit, i);
            bit += 1;
        }
        i += 1;
    }
    return;
}

#[test]
fn lz4_expected_size_is_exact() {
    let data: Vec<u8> = vec![0; 1 << 20];
    let mut packed: Vec<u8> = Vec::new();
    let options = Frame_Options {
        block_max_size: Block_Max_Size::Max_4MiB,
        flags: Frame_Flags::EMPTY.with(Frame_Flag::Independent_Blocks),
        dictionary_id: None,
    };
    match compress_frame_to_dynamic(
        &mut packed,
        &data,
        Level::Level_1,
        options,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("compress_frame failed: {:?}", err),
    }
    let expected_values: [isize; 2] = [data.len() as isize, 100];
    let mut ei: usize = 0;
    while ei < expected_values.len() {
        let expected = expected_values[ei];
        let mut output: Vec<u8> = Vec::new();
        let result =
            decompress_frame_from_bytes(&mut output, &packed, expected, Options::default(), &[]);
        if expected == data.len() as isize {
            match result {
                Ok(()) => {}
                Err(err) => panic!("{}: {:?}", ei, err),
            }
            assert_eq!(output.len(), data.len(), "output length");
            assert_eq!(output.capacity(), data.len(), "capacity for exact size");
        } else {
            expect_void_error(
                result,
                Error::General(General_Error::Size_Mismatch),
                "declared 100",
            );
            assert!(
                output.capacity() <= expected as usize,
                "capacity {} for declared {}",
                output.capacity(),
                expected
            );
        }
        ei += 1;
    }
    let mut output: Vec<u8> = Vec::new();
    expect_void_error(
        decompress_frame_from_bytes(&mut output, LZ4_VECTOR_LEGACY, 10, Options::default(), &[]),
        Error::General(General_Error::Size_Mismatch),
        "legacy declared size",
    );
    assert!(
        output.capacity() <= 10,
        "legacy capacity {}",
        output.capacity()
    );
    return;
}

#[test]
fn lz4_max_output_size() {
    let data: Vec<u8> = vec![0; 1 << 20];
    let mut packed: Vec<u8> = Vec::new();
    let options = Frame_Options {
        block_max_size: Block_Max_Size::Max_4MiB,
        flags: Frame_Flags::EMPTY.with(Frame_Flag::Independent_Blocks),
        dictionary_id: None,
    };
    match compress_frame_to_dynamic(
        &mut packed,
        &data,
        Level::Level_1,
        options,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("compress_frame failed: {:?}", err),
    }
    let limits: [isize; 2] = [64 * 1024, data.len() as isize];
    let mut li: usize = 0;
    while li < limits.len() {
        let limit = limits[li];
        let mut output: Vec<u8> = Vec::new();
        let mut opts = Options::default();
        opts.max_output_size = limit;
        let result = decompress_frame_from_bytes(&mut output, &packed, -1, opts, &[]);
        if limit == data.len() as isize {
            match result {
                Ok(()) => {}
                Err(err) => panic!("{:?}", err),
            }
            assert_eq!(output.len(), data.len(), "output length");
        } else {
            expect_void_error(
                result,
                Error::General(General_Error::Output_Too_Short),
                "max output limit",
            );
            assert!(
                output.capacity() <= limit as usize,
                "capacity {} for a maximum of {}",
                output.capacity(),
                limit
            );
        }
        li += 1;
    }
    let mut output: Vec<u8> = Vec::new();
    let mut opts = Options::default();
    opts.max_output_size = data.len() as isize;
    expect_void_error(
        decompress_frame_from_bytes(&mut output, &packed, (2 * data.len()) as isize, opts, &[]),
        Error::General(General_Error::Output_Too_Short),
        "expected over max output",
    );
    assert_eq!(output.capacity(), 0, "output capacity");
    return;
}

#[test]
fn lz4_content_size_is_a_limit() {
    let mut header: [u8; 19] = [
        0x04, 0x22, 0x4d, 0x18, 0x68, 0x70, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    let size = COMPRESS_OUTPUT_ALLOCATE_MAX as u64;
    let mut i: usize = 0;
    while i < 8 {
        header[6 + i] = (size >> (8 * i as u64)) as u8;
        i += 1;
    }
    header[14] = (xxh32(&header[4..14]) >> 8) as u8;
    let mut output: Vec<u8> = Vec::new();
    expect_void_error(
        decompress_frame_from_bytes(&mut output, &header, -1, Options::default(), &[]),
        Error::General(General_Error::Size_Mismatch),
        "huge content size",
    );
    assert!(
        output.capacity() <= 255 * header.len(),
        "capacity {} for a {} byte frame",
        output.capacity(),
        header.len()
    );

    let data: Vec<u8> = vec![0; 1 << 20];
    let mut packed: Vec<u8> = Vec::new();
    let options = Frame_Options {
        block_max_size: Block_Max_Size::Max_4MiB,
        flags: Frame_Flags::EMPTY
            .with(Frame_Flag::Independent_Blocks)
            .with(Frame_Flag::Content_Size),
        dictionary_id: None,
    };
    match compress_frame_to_dynamic(
        &mut packed,
        &data,
        Level::Level_1,
        options,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("compress_frame failed: {:?}", err),
    }
    let mut p: usize = 0;
    while p < 8 {
        packed[6 + p] = 0;
        p += 1;
    }
    packed[6] = 100;
    packed[14] = (xxh32(&packed[4..14]) >> 8) as u8;
    let mut output2: Vec<u8> = Vec::new();
    expect_void_error(
        decompress_frame_from_bytes(&mut output2, &packed, -1, Options::default(), &[]),
        Error::General(General_Error::Size_Mismatch),
        "content size 100",
    );
    assert!(
        output2.capacity() <= 100,
        "capacity {} for content size 100",
        output2.capacity()
    );
    return;
}

#[test]
fn lz4_block_allocation_bound() {
    let mut output: Vec<u8> = Vec::new();
    let mut opts = Options::default();
    opts.max_output_size = COMPRESS_OUTPUT_ALLOCATE_MAX;
    match decompress_block_from_bytes(&mut output, &[0x10, b'x'], -1, opts, &[]) {
        Ok(()) => {}
        Err(err) => panic!("block allocation bound: {:?}", err),
    }
    assert_eq!(output.len(), 1, "output length");
    assert!(
        output.capacity() <= 255 * 2,
        "capacity {} for a 2 byte block",
        output.capacity()
    );

    let mut declared: Vec<u8> = Vec::new();
    let mut opts2 = Options::default();
    opts2.max_output_size = COMPRESS_OUTPUT_ALLOCATE_MAX;
    expect_void_error(
        decompress_block_from_bytes(
            &mut declared,
            &[0x10, b'x'],
            COMPRESS_OUTPUT_ALLOCATE_MAX,
            opts2,
            &[],
        ),
        Error::General(General_Error::Size_Mismatch),
        "declared huge block",
    );
    assert!(
        declared.capacity() <= 255 * 2,
        "capacity {} for huge declared size",
        declared.capacity()
    );
    return;
}

#[test]
fn lz4_block_declared_over_limit() {
    let block: [u8; 6] = [0x50, b'h', b'e', b'l', b'l', b'o'];
    let mut output: Vec<u8> = Vec::new();
    let mut opts = Options::default();
    opts.max_output_size = 4;
    expect_void_error(
        decompress_block_from_bytes(&mut output, &block, 5, opts, &[]),
        Error::General(General_Error::Output_Too_Short),
        "declared over limit",
    );
    assert_eq!(output.capacity(), 0, "capacity after rejected limit");

    let mut opts2 = Options::default();
    opts2.max_output_size = 4;
    expect_void_error(
        decompress_block_from_bytes(&mut output, &block, -1, opts2, &[]),
        Error::General(General_Error::Output_Too_Short),
        "unknown over limit",
    );

    let mut opts3 = Options::default();
    opts3.max_output_size = 5;
    match decompress_block_from_bytes(&mut output, &block, 5, opts3, &[]) {
        Ok(()) => {}
        Err(err) => panic!("within limit failed: {:?}", err),
    }
    assert!(output == b"hello", "decoded output differs");
    return;
}

#[test]
fn lz4_progress_block() {
    const INTERVAL: isize = 50_000;
    let mut g = Lz4_Test_Lcg { state: 0x1a4b };
    let text = lz4_test_lcg_text(&mut g, 300_000);
    let dictionary = lz4_test_lcg_text(&mut g, 20_000);
    let mut log = Progress_Log {
        calls: Vec::new(),
        cancel_at: 0,
    };
    let mut state = LZ4::new();
    let bound = compress_block_bound(text.len() as isize) as usize;
    let mut packed: Vec<u8> = vec![0; bound];
    let mut plain: Vec<u8> = vec![0; bound];

    let mut li: i32 = 1;
    while li <= 12 {
        let level = level_from_i32(li);
        let dicts: [&[u8]; 2] = [&[], &dictionary];
        let mut di: usize = 0;
        while di < dicts.len() {
            let dict = dicts[di];
            let want = match compress_block_to_slice(
                Some(&mut state),
                &mut plain,
                &text,
                level,
                Options::default(),
                dict,
            ) {
                Ok(n) => n,
                Err(err) => panic!("plain compress failed: {:?}", err),
            };
            log.calls.clear();
            let mut opts = Options::default();
            opts.progress_interval = INTERVAL;
            opts = progress_options(&mut log, opts);
            let n = match compress_block_to_slice(
                Some(&mut state),
                &mut packed,
                &text,
                level,
                opts,
                dict,
            ) {
                Ok(n) => n,
                Err(err) => panic!("progress compress failed: {:?}", err),
            };
            assert!(
                n == want && packed[..n] == plain[..want],
                "level {} dictionary {}: progress compress differs",
                li,
                di
            );
            assert!(
                log.calls.len() >= 4,
                "level {}: {} calls",
                li,
                log.calls.len()
            );
            let mut c: usize = 0;
            let mut prev_out: i64 = 0;
            while c < log.calls.len() {
                let call = &log.calls[c];
                assert!(
                    call.total_in == text.len() as i64 && call.total_out == -1,
                    "totals {:?}",
                    call
                );
                assert!(
                    call.bytes_in >= prev_out && call.bytes_out >= prev_out,
                    "not monotonic"
                );
                c += 1;
            }
            let last = &log.calls[log.calls.len() - 1];
            assert!(
                last.bytes_in == text.len() as i64 && last.bytes_out == n as i64,
                "last call {:?}",
                last
            );
            prev_out = 0;
            c = 0;
            let spacing_end = if log.calls.len() > 0 {
                log.calls.len() - 1
            } else {
                0
            };
            while c < spacing_end {
                let gap = log.calls[c].bytes_in - prev_out;
                assert!(
                    gap >= INTERVAL as i64,
                    "spacing {} after {}",
                    log.calls[c].bytes_in,
                    prev_out
                );
                prev_out = log.calls[c].bytes_in;
                c += 1;
            }
            di += 1;
        }
        li += 1;
    }

    log.calls.clear();
    let mut got: Vec<u8> = Vec::new();
    match compress_block_to_dynamic(&mut got, &text, Level::Level_12, Options::default(), &[]) {
        Ok(()) => {}
        Err(err) => panic!("dynamic block compress failed: {:?}", err),
    }
    assert_eq!(log.calls.len(), 0, "no progress calls expected");

    log.calls.clear();
    log.cancel_at = 2;
    let mut opts = Options::default();
    opts.progress_interval = INTERVAL;
    opts = progress_options(&mut log, opts);
    expect_void_error(
        compress_block_to_dynamic(&mut got, &text, Level::Level_12, opts, &[]),
        Error::General(General_Error::Canceled),
        "block cancel",
    );
    assert_eq!(got.len(), 0, "canceled output not empty");
    assert_eq!(log.calls.len(), 2, "cancel call count");
    log.cancel_at = 0;

    log.calls.clear();
    let mut opts2 = Options::default();
    opts2.progress_interval = INTERVAL;
    opts2 = progress_options(&mut log, opts2);
    let n = match compress_block_to_slice(
        Some(&mut state),
        &mut packed,
        &text,
        Level::Level_1,
        opts2,
        &[],
    ) {
        Ok(n) => n,
        Err(err) => panic!("level1 compress failed: {:?}", err),
    };
    assert!(n > 0, "level1 wrote nothing");
    let want_level1 = n;

    log.calls.clear();
    let mut opts3 = Options::default();
    opts3.max_output_size = want_level1 as isize - 1;
    expect_void_error(
        compress_block_to_dynamic(&mut got, &text, Level::Level_1, opts3, &[]),
        Error::General(General_Error::Output_Too_Short),
        "block output limit",
    );
    let mut opts4 = Options::default();
    opts4.max_output_size = want_level1 as isize;
    match compress_block_to_dynamic(&mut got, &text, Level::Level_1, opts4, &[]) {
        Ok(()) => {}
        Err(err) => panic!("block at limit failed: {:?}", err),
    }
    assert!(got.len() == want_level1, "block at limit length");

    let mut opts5 = Options::default();
    opts5.max_memory = LZ4_STATE_SIZE as isize - 1;
    expect_void_error(
        compress_block_to_dynamic(&mut got, &text, Level::Level_1, opts5, &[]),
        Error::General(General_Error::Memory_Limit_Exceeded),
        "block memory limit",
    );

    // Block decode progress and limits.
    let mut packed_level1: Vec<u8> = vec![0; bound];
    let n = match compress_block_to_slice(
        Some(&mut state),
        &mut packed_level1,
        &text,
        Level::Level_1,
        Options::default(),
        &[],
    ) {
        Ok(n) => n,
        Err(err) => panic!("compress level1 failed: {:?}", err),
    };
    log.calls.clear();
    let mut output: Vec<u8> = Vec::new();
    let mut opts6 = Options::default();
    opts6.progress_interval = INTERVAL;
    opts6 = progress_options(&mut log, opts6);
    match decompress_block_from_bytes(
        &mut output,
        &packed_level1[..n],
        text.len() as isize,
        opts6,
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("block decode progress failed: {:?}", err),
    }
    assert!(output == text, "block decode output differs");
    assert!(
        log.calls.len() >= 4,
        "block decode calls {}",
        log.calls.len()
    );
    let mut prev_out2: i64 = 0;
    let mut call_i: usize = 0;
    while call_i < log.calls.len() {
        let call = &log.calls[call_i];
        assert!(
            call.total_in == n as i64 && call.total_out == text.len() as i64,
            "decode totals {:?}",
            call
        );
        assert!(
            call.bytes_in <= n as i64 && call.bytes_out <= text.len() as i64,
            "decode past end"
        );
        assert!(
            call.bytes_out - prev_out2 >= INTERVAL as i64,
            "decode spacing"
        );
        prev_out2 = call.bytes_out;
        call_i += 1;
    }

    let mut slice: Vec<u8> = vec![0; text.len()];
    match decompress_block_to_slice(&mut slice, &packed_level1[..n], Options::default(), &[]) {
        Ok(w) => assert_eq!(w, text.len(), "slice decode length"),
        Err(err) => panic!("slice decode failed: {:?}", err),
    }
    assert!(slice == text, "slice decode differs");

    let mut output2: Vec<u8> = Vec::new();
    let mut input_vec: Vec<u8> = packed_level1[..n].to_vec();
    let mut ctx = init_context_from_slice(&input_vec);
    match decompress_block_from_context(
        &mut output2,
        &mut ctx,
        text.len() as isize,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("context block decode failed: {:?}", err),
    }
    assert!(output2 == text, "context block decode differs");
    destroy_context(&mut ctx);
    input_vec.clear();

    log.calls.clear();
    log.cancel_at = 2;
    let mut output3: Vec<u8> = Vec::new();
    let mut opts7 = Options::default();
    opts7.progress_interval = INTERVAL;
    opts7 = progress_options(&mut log, opts7);
    expect_void_error(
        decompress_block_from_bytes(
            &mut output3,
            &packed_level1[..n],
            text.len() as isize,
            opts7,
            &[],
        ),
        Error::General(General_Error::Canceled),
        "block decode cancel",
    );
    assert_eq!(log.calls.len(), 2, "decode cancel calls");
    assert!(
        output3.len() as i64 == log.calls[1].bytes_out && output3[..] == text[..output3.len()],
        "decode cancel prefix"
    );
    log.cancel_at = 0;

    let mut opts8 = Options::default();
    opts8.progress_interval = -1;
    expect_void_error(
        decompress_block_from_bytes(
            &mut output3,
            &packed_level1[..n],
            text.len() as isize,
            opts8,
            &[],
        ),
        Error::General(General_Error::Incompatible_Options),
        "block decode bad options",
    );
    let mut opts9 = Options::default();
    opts9.max_output_size = text.len() as isize - 1;
    expect_void_error(
        decompress_block_from_bytes(
            &mut output3,
            &packed_level1[..n],
            text.len() as isize,
            opts9,
            &[],
        ),
        Error::General(General_Error::Output_Too_Short),
        "block decode output limit",
    );
    return;
}

#[test]
fn lz4_progress_frame() {
    const INTERVAL: isize = 100_000;
    let mut g = Lz4_Test_Lcg { state: 0xf4a3 };
    let text = lz4_test_lcg_text(&mut g, 300_000);
    let frame_options = Frame_Options {
        block_max_size: Block_Max_Size::Max_64KiB,
        flags: DEFAULT_FRAME_FLAGS,
        dictionary_id: None,
    };
    let mut packed: Vec<u8> = Vec::new();
    match compress_frame_to_dynamic(
        &mut packed,
        &text,
        Level::Level_1,
        frame_options,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("compress_frame failed: {:?}", err),
    }
    let mut log = Progress_Log {
        calls: Vec::new(),
        cancel_at: 0,
    };
    {
        let mut got: Vec<u8> = Vec::new();
        let mut opts = Options::default();
        opts.progress_interval = INTERVAL;
        opts = progress_options(&mut log, opts);
        match compress_frame_to_dynamic(&mut got, &text, Level::Level_1, frame_options, opts, &[]) {
            Ok(()) => {}
            Err(err) => panic!("progress frame compress failed: {:?}", err),
        }
        assert!(got == packed, "progress frame compress differs");
        assert_eq!(log.calls.len(), 3, "frame encode calls");
        let want_in: [i64; 3] = [2 * 65536, 4 * 65536, text.len() as i64];
        let mut ci: usize = 0;
        while ci < log.calls.len() {
            assert!(
                log.calls[ci].total_in == text.len() as i64 && log.calls[ci].total_out == -1,
                "frame encode totals"
            );
            assert_eq!(
                log.calls[ci].bytes_in, want_in[ci],
                "frame encode call {}",
                ci
            );
            ci += 1;
        }
        let last = &log.calls[log.calls.len() - 1];
        assert!(
            last.bytes_in == text.len() as i64 && last.bytes_out == packed.len() as i64,
            "frame encode last call"
        );

        log.calls.clear();
        match compress_frame_to_dynamic(
            &mut got,
            &text,
            Level::Level_1,
            frame_options,
            progress_options(&mut log, Options::default()),
            &[],
        ) {
            Ok(()) => {}
            Err(err) => panic!("frame compress no interval failed: {:?}", err),
        }
        assert_eq!(log.calls.len(), 1, "one call with default interval");

        log.calls.clear();
        log.cancel_at = 2;
        let mut opts2 = Options::default();
        opts2.progress_interval = INTERVAL;
        expect_void_error(
            compress_frame_to_dynamic(
                &mut got,
                &text,
                Level::Level_1,
                frame_options,
                progress_options(&mut log, opts2),
                &[],
            ),
            Error::General(General_Error::Canceled),
            "frame encode cancel",
        );
        assert_eq!(got.len(), 0, "canceled frame output not empty");
        log.cancel_at = 0;

        let mut opts3 = Options::default();
        opts3.progress_interval = -1;
        expect_void_error(
            compress_frame_to_dynamic(&mut got, &text, Level::Level_1, frame_options, opts3, &[]),
            Error::General(General_Error::Incompatible_Options),
            "frame bad options",
        );
        let mut opts4 = Options::default();
        opts4.max_output_size = packed.len() as isize - 1;
        expect_void_error(
            compress_frame_to_dynamic(&mut got, &text, Level::Level_1, frame_options, opts4, &[]),
            Error::General(General_Error::Output_Too_Short),
            "frame output limit",
        );
        let mut opts5 = Options::default();
        opts5.max_output_size = packed.len() as isize;
        opts5.progress_interval = INTERVAL;
        log.calls.clear();
        match compress_frame_to_dynamic(
            &mut got,
            &text,
            Level::Level_1,
            frame_options,
            progress_options(&mut log, opts5),
            &[],
        ) {
            Ok(()) => {}
            Err(err) => panic!("frame at limit failed: {:?}", err),
        }
        assert!(got == packed, "frame at limit differs");
        assert_eq!(log.calls.len(), 3, "frame at limit calls");
    }

    // Memory frame decode progress.
    log.calls.clear();
    let mut output: Vec<u8> = Vec::new();
    let mut opts = Options::default();
    opts.progress_interval = INTERVAL;
    opts = progress_options(&mut log, opts);
    match decompress_frame_from_bytes(&mut output, &packed, text.len() as isize, opts, &[]) {
        Ok(()) => {}
        Err(err) => panic!("frame decode progress failed: {:?}", err),
    }
    assert!(output == text, "frame decode differs");
    assert_eq!(log.calls.len(), 2, "frame decode calls");
    let want_out: [i64; 2] = [2 * 65536, 4 * 65536];
    let mut ci: usize = 0;
    while ci < log.calls.len() {
        assert_eq!(
            log.calls[ci].bytes_out, want_out[ci],
            "frame decode call {}",
            ci
        );
        assert!(
            log.calls[ci].total_in == packed.len() as i64
                && log.calls[ci].total_out == text.len() as i64,
            "frame decode totals"
        );
        ci += 1;
    }

    log.calls.clear();
    log.cancel_at = 2;
    let mut output2: Vec<u8> = Vec::new();
    let mut opts2 = Options::default();
    opts2.progress_interval = INTERVAL;
    expect_void_error(
        decompress_frame_from_bytes(
            &mut output2,
            &packed,
            text.len() as isize,
            progress_options(&mut log, opts2),
            &[],
        ),
        Error::General(General_Error::Canceled),
        "frame decode cancel",
    );
    assert_eq!(output2.len(), 4 * 65536, "frame cancel prefix");
    log.cancel_at = 0;

    let mut opts3 = Options::default();
    opts3.progress_interval = -1;
    expect_void_error(
        decompress_frame_from_bytes(&mut output2, &packed, text.len() as isize, opts3, &[]),
        Error::General(General_Error::Incompatible_Options),
        "frame decode bad options",
    );

    // Writer progress and reset checks are covered in the streaming tests.
    let mut writer_reader: [u8; 0] = [];
    let _ = &mut writer_reader;
    return;
}

#[test]
fn lz4_output_limit() {
    let mut g = Lz4_Test_Lcg { state: 0x41a7 };
    let text = lz4_test_lcg_text(&mut g, 120_000);
    let random = lz4_test_lcg_bytes(&mut g, 70_000);
    let mut mixed: Vec<u8> = Vec::new();
    mixed.extend_from_slice(&random);
    mixed.extend_from_slice(&text);
    let mut state = LZ4::new();
    let linked = Frame_Options {
        block_max_size: Block_Max_Size::Max_64KiB,
        flags: DEFAULT_FRAME_FLAGS,
        dictionary_id: None,
    };
    let independent = Frame_Options {
        block_max_size: Block_Max_Size::Max_64KiB,
        flags: Frame_Flags::EMPTY
            .with(Frame_Flag::Independent_Blocks)
            .with(Frame_Flag::Block_Checksum)
            .with(Frame_Flag::Content_Checksum),
        dictionary_id: None,
    };
    let inputs: [&[u8]; 5] = [&text, &random, &mixed, &text[..20], &[]];
    let levels: [Level; 4] = [
        Level::Level_1,
        Level::Level_2,
        Level::Level_3,
        Level::Level_10,
    ];
    let mut ii: usize = 0;
    while ii < inputs.len() {
        let input = inputs[ii];
        let mut li: usize = 0;
        while li < levels.len() {
            let level = levels[li];
            codec_limit_lz4(&mut state, "lz4 block", input, level, None, &[]);
            codec_limit_lz4(&mut state, "lz4 linked", input, level, Some(linked), &[]);
            codec_limit_lz4(
                &mut state,
                "lz4 independent",
                input,
                level,
                Some(independent),
                &[],
            );
            li += 1;
        }
        codec_limit_lz4(
            &mut state,
            "lz4 block dict",
            input,
            Level::Level_9,
            None,
            &text[..30_000],
        );
        codec_limit_lz4(
            &mut state,
            "lz4 independent dict",
            input,
            Level::Level_9,
            Some(independent),
            &text[..30_000],
        );
        ii += 1;
    }

    let mut got: Vec<u8> = Vec::new();
    let mut opts = Options::default();
    opts.max_output_size = text.len() as isize - 1;
    match compress_block_to_dynamic(&mut got, &text, Level::Level_12, opts, &[]) {
        Ok(()) => {}
        Err(err) => panic!("block output limit failed: {:?}", err),
    }
    let mut opts2 = Options::default();
    opts2.max_output_size = random.len() as isize - 1;
    expect_void_error(
        compress_block_to_dynamic(&mut got, &random, Level::Level_1, opts2, &[]),
        Error::General(General_Error::Output_Too_Short),
        "block random output limit",
    );
    let mut opts3 = Options::default();
    opts3.max_output_size = text.len() as isize - 1;
    match compress_frame_to_dynamic(&mut got, &text, Level::Level_1, linked, opts3, &[]) {
        Ok(()) => {}
        Err(err) => panic!("frame output limit failed: {:?}", err),
    }
    let mut opts4 = Options::default();
    opts4.max_output_size = random.len() as isize - 1;
    expect_void_error(
        compress_frame_to_dynamic(&mut got, &random, Level::Level_1, linked, opts4, &[]),
        Error::General(General_Error::Output_Too_Short),
        "frame random output limit",
    );
    assert_eq!(got.len(), 0, "failed limit left output");
    return;
}

fn codec_limit_lz4(
    state: &mut LZ4,
    label: &str,
    input: &[u8],
    level: Level,
    frame_options: Option<Frame_Options>,
    dictionary: &[u8],
) {
    let is_frame = frame_options.is_some();
    let frame = match frame_options {
        Some(f) => f,
        None => Frame_Options::default(),
    };
    let mut packed: Vec<u8> = Vec::new();
    let result = pack_dynamic(
        &mut packed,
        input,
        level,
        frame,
        is_frame,
        Options::default(),
        dictionary,
    );
    match result {
        Ok(()) => {}
        Err(err) => panic!("{}: initial compress failed: {:?}", label, err),
    }
    let n = packed.len();
    let steps: [usize; 10] = [1000, 34, 21, 13, 8, 5, 3, 2, 1, 0];
    let mut si: usize = 0;
    while si < steps.len() {
        let step = steps[si];
        if n > step {
            let limit = n - step;
            if limit >= 1 {
                let mut buffer: Vec<u8> = vec![0xa5; n + 64];
                let mut opts = Options::default();
                opts.max_output_size = limit as isize;
                let result = pack_slice(
                    state,
                    &mut buffer,
                    input,
                    level,
                    frame,
                    is_frame,
                    opts,
                    dictionary,
                );
                codec_limit_check(label, &packed, &buffer, limit, result);
            }
        }
        si += 1;
    }
    let mut buffer: Vec<u8> = vec![0xa5; n + 64];
    let result = pack_slice(
        state,
        &mut buffer[..n],
        input,
        level,
        frame,
        is_frame,
        Options::default(),
        dictionary,
    );
    codec_limit_check(label, &packed, &buffer[..n], n, result);
    let mut buffer2: Vec<u8> = vec![0xa5; n - 1];
    let result = pack_slice(
        state,
        &mut buffer2,
        input,
        level,
        frame,
        is_frame,
        Options::default(),
        dictionary,
    );
    codec_limit_check(label, &packed, &buffer2, n - 1, result);

    let mut got: Vec<u8> = Vec::new();
    let mut opts = Options::default();
    opts.max_output_size = n as isize;
    match pack_dynamic(&mut got, input, level, frame, is_frame, opts, dictionary) {
        Ok(()) => {}
        Err(err) => panic!("{}: dynamic at limit failed: {:?}", label, err),
    }
    assert!(got == packed, "{}: dynamic at limit differs", label);
    if n > 1 {
        let mut opts2 = Options::default();
        opts2.max_output_size = n as isize - 1;
        expect_void_error(
            pack_dynamic(&mut got, input, level, frame, is_frame, opts2, dictionary),
            Error::General(General_Error::Output_Too_Short),
            label,
        );
        assert_eq!(got.len(), 0, "{}: dynamic below limit left output", label);
    }
    return;
}

fn pack_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    frame: Frame_Options,
    is_frame: bool,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<(), Error> {
    if is_frame {
        return compress_frame_to_dynamic(output, input, level, frame, options, dictionary);
    }
    return compress_block_to_dynamic(output, input, level, options, dictionary);
}

fn pack_slice(
    state: &mut LZ4,
    output: &mut [u8],
    input: &[u8],
    level: Level,
    frame: Frame_Options,
    is_frame: bool,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<usize, Error> {
    if is_frame {
        return compress_frame_to_slice(
            Some(state),
            output,
            input,
            level,
            frame,
            options,
            dictionary,
        );
    }
    return compress_block_to_slice(Some(state), output, input, level, options, dictionary);
}

fn codec_limit_check(
    label: &str,
    packed: &[u8],
    buffer: &[u8],
    limit: usize,
    result: Result<usize, Error>,
) {
    let n = packed.len();
    if limit < n {
        match result {
            Ok(written) => panic!(
                "{}, limit {} of {}: got Ok({}), want Output_Too_Short",
                label, limit, n, written
            ),
            Err(err) => {
                assert!(
                    err == Error::General(General_Error::Output_Too_Short),
                    "{}, limit {} of {}: got {:?}",
                    label,
                    limit,
                    n,
                    err
                );
            }
        }
    } else {
        match result {
            Ok(written) => {
                assert!(
                    written == n && buffer[..written] == packed[..],
                    "{}, limit {} of {}: output differs",
                    label,
                    limit,
                    n
                );
            }
            Err(err) => panic!(
                "{}, limit {} of {}: unexpected error {:?}",
                label, limit, n, err
            ),
        }
    }
    let mut i = if limit < buffer.len() {
        limit
    } else {
        buffer.len()
    };
    while i < buffer.len() {
        assert!(
            buffer[i] == 0xa5,
            "{}, limit {} of {}: wrote past the limit at {}",
            label,
            limit,
            n,
            i
        );
        i += 1;
    }
    return;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stream_Kind {
    Memory,
    Bytes_Reader,
    One_Byte_No_Seek,
    Odd_Chunks_Seekable,
}

const STREAM_KINDS: [Stream_Kind; 4] = [
    Stream_Kind::Memory,
    Stream_Kind::Bytes_Reader,
    Stream_Kind::One_Byte_No_Seek,
    Stream_Kind::Odd_Chunks_Seekable,
];

fn stream_kind_name(kind: Stream_Kind) -> &'static str {
    return match kind {
        Stream_Kind::Memory => "Memory",
        Stream_Kind::Bytes_Reader => "Bytes_Reader",
        Stream_Kind::One_Byte_No_Seek => "One_Byte_No_Seek",
        Stream_Kind::Odd_Chunks_Seekable => "Odd_Chunks_Seekable",
    };
}

struct Test_Stream<'a> {
    data: &'a [u8],
    pos: usize,
    chunk: usize,
    seekable: bool,
    hiccups: usize,
    pending: usize,
    fail: IO_Error,
}

fn make_test_stream<'a>(data: &'a [u8], kind: Stream_Kind) -> Test_Stream<'a> {
    return match kind {
        Stream_Kind::Memory => Test_Stream {
            data,
            pos: 0,
            chunk: 0,
            seekable: true,
            hiccups: 0,
            pending: 0,
            fail: IO_Error::EOF,
        },
        Stream_Kind::Bytes_Reader => Test_Stream {
            data,
            pos: 0,
            chunk: 0,
            seekable: true,
            hiccups: 0,
            pending: 0,
            fail: IO_Error::EOF,
        },
        Stream_Kind::One_Byte_No_Seek => Test_Stream {
            data,
            pos: 0,
            chunk: 1,
            seekable: false,
            hiccups: 0,
            pending: 0,
            fail: IO_Error::EOF,
        },
        Stream_Kind::Odd_Chunks_Seekable => Test_Stream {
            data,
            pos: 0,
            chunk: 4097,
            seekable: true,
            hiccups: 0,
            pending: 0,
            fail: IO_Error::EOF,
        },
    };
}

impl<'a> Read_Stream for Test_Stream<'a> {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, IO_Error> {
        if self.pos >= self.data.len() {
            return Err(self.fail);
        }
        if self.pending < self.hiccups {
            self.pending += 1;
            return Ok(0);
        }
        self.pending = 0;
        let mut limit = self.data.len() - self.pos;
        if self.chunk > 0 && self.chunk < limit {
            limit = self.chunk;
        }
        if p.len() < limit {
            limit = p.len();
        }
        p[..limit].copy_from_slice(&self.data[self.pos..self.pos + limit]);
        self.pos += limit;
        return Ok(limit);
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, IO_Error> {
        if !self.seekable {
            return Err(IO_Error::Unsupported);
        }
        let base: i64 = match whence {
            Seek_From::Start => 0,
            Seek_From::Current => self.pos as i64,
            Seek_From::End => self.data.len() as i64,
        };
        let target = base + offset;
        if target < 0 {
            return Err(IO_Error::Invalid_Offset);
        }
        if target > self.data.len() as i64 {
            self.pos = self.data.len();
        } else {
            self.pos = target as usize;
        }
        return Ok(target);
    }

    fn size(&mut self) -> Result<i64, IO_Error> {
        if !self.seekable {
            return Err(IO_Error::Unsupported);
        }
        return Ok(self.data.len() as i64);
    }
}

struct Append_Writer {
    out: Vec<u8>,
    fail_at: isize,
}

impl Append_Writer {
    fn new(fail_at: isize) -> Append_Writer {
        return Append_Writer {
            out: Vec::new(),
            fail_at,
        };
    }
}

impl Write_Stream for Append_Writer {
    fn write(&mut self, data: &[u8]) -> Result<usize, IO_Error> {
        if self.fail_at >= 0 && self.out.len() + data.len() > self.fail_at as usize {
            let room = if self.fail_at as usize > self.out.len() {
                self.fail_at as usize - self.out.len()
            } else {
                0
            };
            self.out.extend_from_slice(&data[..room]);
            return Err(IO_Error::Short_Write);
        }
        self.out.extend_from_slice(data);
        return Ok(data.len());
    }
}

fn frame_options(
    block: Block_Max_Size,
    flags: Frame_Flags,
    dictionary_id: Option<u32>,
) -> Frame_Options {
    return Frame_Options {
        block_max_size: block,
        flags,
        dictionary_id,
    };
}

fn compress_frame_oneshot(
    input: &[u8],
    level: Level,
    options: Frame_Options,
    input_size: i64,
    dictionary: &[u8],
) -> Vec<u8> {
    let mut frame_options = options;
    if input_size < 0 {
        frame_options.flags = frame_options.flags.without(Frame_Flag::Content_Size);
    }
    let mut output: Vec<u8> = Vec::new();
    match compress_frame_to_dynamic(
        &mut output,
        input,
        level,
        frame_options,
        Options::default(),
        dictionary,
    ) {
        Ok(()) => {}
        Err(err) => panic!("one-shot compress failed: {:?}", err),
    }
    return output;
}

#[test]
fn lz4_option_fixes() {
    let text = b"\x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin! \x4fdin!";
    let mut log = Progress_Log {
        calls: Vec::new(),
        cancel_at: 1,
    };
    let mut output: Vec<u8> = Vec::new();
    expect_void_error(
        compress_block_to_dynamic(
            &mut output,
            text,
            Level::Default,
            progress_options(&mut log, Options::default()),
            &[],
        ),
        Error::General(General_Error::Canceled),
        "block cancel",
    );
    assert_eq!(output.len(), 0, "canceled block output not empty");
    log.cancel_at = 0;

    let mut packed: Vec<u8> = Vec::new();
    match compress_frame_to_dynamic(
        &mut packed,
        text,
        Level::Default,
        frame_options(Block_Max_Size::Max_4MiB, DEFAULT_FRAME_FLAGS, None),
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("frame compress failed: {:?}", err),
    }
    let mut input_vec: Vec<u8> = packed.clone();
    let mut reader_ctx = init_context_from_slice(&input_vec);
    let mut r: Frame_Reader<'_, '_, '_, '_> = Frame_Reader::default();
    let mut opts = Options::default();
    opts.max_output_size = -1;
    expect_void_error(
        frame_reader_init(&mut r, &mut reader_ctx, -1, opts, &[]),
        Error::General(General_Error::Incompatible_Options),
        "frame reader incompatible option",
    );
    frame_reader_destroy(&mut r);
    destroy_context(&mut reader_ctx);
    input_vec.clear();

    let mut buffer: Vec<u8> = vec![0; 5 << 20];
    let mut sink = Append_Writer::new(-1);
    let mut fw: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    let mut opts2 = Options::default();
    opts2.buffer = Some(&mut buffer);
    opts2.max_memory = 1024;
    expect_void_error(
        frame_writer_init(
            &mut fw,
            &mut sink,
            Level::Default,
            frame_options(Block_Max_Size::Max_4MiB, DEFAULT_FRAME_FLAGS, None),
            -1,
            opts2,
            &[],
        ),
        Error::General(General_Error::Memory_Limit_Exceeded),
        "frame writer memory limit",
    );
    frame_writer_destroy(&mut fw);
    return;
}

#[test]
fn lz4_stream_contexts_and_reader() {
    let inputs = lz4_test_inputs();
    let frames: [&[u8]; 4] = [
        LZ4_VECTOR_B5,
        LZ4_VECTOR_STORED,
        LZ4_VECTOR_DICT,
        LZ4_VECTOR_LEGACY,
    ];
    let wants: [&[u8]; 4] = [&inputs.text, &inputs.random, &inputs.text, &inputs.repeat];
    let dicts: [&[u8]; 4] = [&[], &[], &inputs.dictionary, &[]];
    let mut fi: usize = 0;
    while fi < frames.len() {
        let mut ki: usize = 0;
        while ki < STREAM_KINDS.len() {
            let kind = STREAM_KINDS[ki];
            let mut stream = make_test_stream(frames[fi], kind);
            let mut ctx = if kind == Stream_Kind::Memory {
                init_context_from_slice(frames[fi])
            } else {
                init_context_from_stream(&mut stream)
            };
            let mut output: Vec<u8> = Vec::new();
            let result = decompress_frame_from_context(
                &mut output,
                &mut ctx,
                -1,
                Options::default(),
                dicts[fi],
            );
            match result {
                Ok(()) => {}
                Err(err) => panic!(
                    "frame {}, {}: decompress_frame returned {:?}",
                    fi,
                    stream_kind_name(kind),
                    err
                ),
            }
            assert!(
                output == wants[fi],
                "frame {}, {}: output differs",
                fi,
                stream_kind_name(kind)
            );
            destroy_context(&mut ctx);
            ki += 1;
        }
        fi += 1;
    }

    // Reader over each stream kind with random-sized reads and trailing checks.
    let mut packed: Vec<u8> = LZ4_VECTOR_B5.to_vec();
    packed.extend_from_slice(&LZ4_TEST_TRAILER);
    let mut ki: usize = 0;
    while ki < STREAM_KINDS.len() {
        let kind = STREAM_KINDS[ki];
        let mut stream = make_test_stream(&packed, kind);
        let mut ctx = if kind == Stream_Kind::Memory {
            init_context_from_slice(&packed)
        } else {
            init_context_from_stream(&mut stream)
        };
        let mut r: Frame_Reader<'_, '_, '_, '_> = Frame_Reader::default();
        match frame_reader_init(&mut r, &mut ctx, -1, Options::default(), &[]) {
            Ok(()) => {}
            Err(err) => panic!("reader init {}: {:?}", stream_kind_name(kind), err),
        }
        let mut output: Vec<u8> = Vec::new();
        let mut buffer: Vec<u8> = vec![0; 100];
        loop {
            match frame_reader_read(&mut r, &mut buffer) {
                Ok(n) => {
                    assert!(
                        n > 0,
                        "{}: zero-length read without EOF",
                        stream_kind_name(kind)
                    );
                    output.extend_from_slice(&buffer[..n]);
                }
                Err(err) => {
                    assert!(
                        err == Error::IO(IO_Error::EOF),
                        "{}: reader ended with {:?}",
                        stream_kind_name(kind),
                        err
                    );
                    break;
                }
            }
        }
        assert!(
            output == inputs.text,
            "{}: reader output differs",
            stream_kind_name(kind)
        );
        match frame_reader_read(&mut r, &mut buffer) {
            Err(err) => assert!(
                err == Error::IO(IO_Error::EOF),
                "{}: read after EOF gave {:?}",
                stream_kind_name(kind),
                err
            ),
            Ok(n) => panic!("{}: read after EOF gave {}", stream_kind_name(kind), n),
        }
        match frame_reader_read(&mut r, &mut []) {
            Ok(0) => {}
            Ok(n) => panic!(
                "{}: empty read after EOF gave {}",
                stream_kind_name(kind),
                n
            ),
            Err(err) => panic!(
                "{}: empty read after EOF gave {:?}",
                stream_kind_name(kind),
                err
            ),
        }
        frame_reader_destroy(&mut r);
        let mut rest: [u8; 5] = [0; 5];
        match read_slice(&mut ctx, &mut rest) {
            Ok(()) => {}
            Err(err) => panic!("{}: trailer read failed: {:?}", stream_kind_name(kind), err),
        }
        assert!(
            rest == LZ4_TEST_TRAILER,
            "{}: trailer differs",
            stream_kind_name(kind)
        );
        destroy_context(&mut ctx);
        ki += 1;
    }
    return;
}

#[test]
fn lz4_stream_progress_and_writer() {
    let mut g = Lz4_Test_Lcg { state: 0xf4a3 };
    let text = lz4_test_lcg_text(&mut g, 300_000);
    let frame_opts = frame_options(Block_Max_Size::Max_64KiB, DEFAULT_FRAME_FLAGS, None);
    let mut packed: Vec<u8> = Vec::new();
    match compress_frame_to_dynamic(
        &mut packed,
        &text,
        Level::Level_1,
        frame_opts,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("compress_frame failed: {:?}", err),
    }

    let mut log = Progress_Log {
        calls: Vec::new(),
        cancel_at: 0,
    };
    let mut first_calls: Vec<Progress> = Vec::new();
    let mut ki: usize = 0;
    while ki < STREAM_KINDS.len() {
        let kind = STREAM_KINDS[ki];
        let mut stream = make_test_stream(&packed, kind);
        let mut ctx = if kind == Stream_Kind::Memory {
            init_context_from_slice(&packed)
        } else {
            init_context_from_stream(&mut stream)
        };
        let mut output: Vec<u8> = Vec::new();
        let mut opts = Options::default();
        opts.progress_interval = 100_000;
        log.calls.clear();
        let result = decompress_frame_from_context(
            &mut output,
            &mut ctx,
            text.len() as isize,
            progress_options(&mut log, opts),
            &[],
        );
        match result {
            Ok(()) => {}
            Err(err) => panic!("{}: decode failed: {:?}", stream_kind_name(kind), err),
        }
        assert!(output == text, "{}: decode differs", stream_kind_name(kind));
        assert_eq!(log.calls.len(), 2, "{}: call count", stream_kind_name(kind));
        let want_total_in = if kind == Stream_Kind::One_Byte_No_Seek {
            -1
        } else {
            packed.len() as i64
        };
        let want_out: [i64; 2] = [2 * 65536, 4 * 65536];
        let mut ci: usize = 0;
        while ci < log.calls.len() {
            let call = &log.calls[ci];
            assert!(
                call.total_in == want_total_in && call.total_out == text.len() as i64,
                "{}: totals {:?}",
                stream_kind_name(kind),
                call
            );
            assert_eq!(
                call.bytes_out,
                want_out[ci],
                "{}: call {} output",
                stream_kind_name(kind),
                ci
            );
            ci += 1;
        }
        if first_calls.is_empty() {
            first_calls = log.calls.clone();
        } else {
            let mut compare = 0;
            while compare < first_calls.len() && compare < log.calls.len() {
                assert!(
                    first_calls[compare].bytes_in == log.calls[compare].bytes_in
                        && first_calls[compare].bytes_out == log.calls[compare].bytes_out,
                    "{}: progress differs from memory",
                    stream_kind_name(kind)
                );
                compare += 1;
            }
        }
        destroy_context(&mut ctx);
        ki += 1;
    }

    // Writer decode path with progress.
    log.calls.clear();
    let mut first_writer: Vec<Progress> = Vec::new();
    let mut ki2: usize = 0;
    while ki2 < STREAM_KINDS.len() {
        let kind = STREAM_KINDS[ki2];
        let mut stream = make_test_stream(&packed, kind);
        let mut ctx = if kind == Stream_Kind::Memory {
            init_context_from_slice(&packed)
        } else {
            init_context_from_stream(&mut stream)
        };
        let mut aw = Append_Writer::new(-1);
        let mut opts = Options::default();
        opts.chunk_size = 70_000;
        log.calls.clear();
        let result = decompress_frame_to_writer(
            &mut aw,
            &mut ctx,
            -1,
            progress_options(&mut log, opts),
            &[],
        );
        match result {
            Ok(()) => {}
            Err(err) => panic!(
                "{}: writer decode failed: {:?}",
                stream_kind_name(kind),
                err
            ),
        }
        assert!(
            aw.out == text,
            "{}: writer output differs",
            stream_kind_name(kind)
        );
        assert!(
            log.calls.len() >= 2,
            "{}: writer calls {}",
            stream_kind_name(kind),
            log.calls.len()
        );
        let want_total_in = if kind == Stream_Kind::One_Byte_No_Seek {
            -1
        } else {
            packed.len() as i64
        };
        let mut ci: usize = 0;
        while ci < log.calls.len() {
            let call = &log.calls[ci];
            assert!(
                call.total_in == want_total_in && call.total_out == -1,
                "{}: writer totals {:?}",
                stream_kind_name(kind),
                call
            );
            assert!(call.bytes_in <= packed.len() as i64 && call.bytes_out <= text.len() as i64);
            ci += 1;
        }
        let last = &log.calls[log.calls.len() - 1];
        assert!(
            last.bytes_in == packed.len() as i64 && last.bytes_out == text.len() as i64,
            "{}: writer last call {:?}",
            stream_kind_name(kind),
            last
        );
        if first_writer.is_empty() {
            first_writer = log.calls.clone();
        } else {
            let mut compare = 0;
            while compare < first_writer.len() && compare < log.calls.len() {
                assert!(
                    first_writer[compare].bytes_in == log.calls[compare].bytes_in
                        && first_writer[compare].bytes_out == log.calls[compare].bytes_out,
                    "{}: writer progress differs from memory",
                    stream_kind_name(kind)
                );
                compare += 1;
            }
        }
        destroy_context(&mut ctx);
        ki2 += 1;
    }

    // Writer cancel.
    let mut stream = make_test_stream(&packed, Stream_Kind::Memory);
    let mut ctx = init_context_from_slice(&packed);
    let mut aw = Append_Writer::new(-1);
    let mut opts = Options::default();
    opts.chunk_size = 70_000;
    log.calls.clear();
    log.cancel_at = 2;
    expect_void_error(
        decompress_frame_to_writer(&mut aw, &mut ctx, -1, progress_options(&mut log, opts), &[]),
        Error::General(General_Error::Canceled),
        "writer decode cancel",
    );
    assert_eq!(log.calls.len(), 2, "writer cancel calls");
    assert_eq!(
        aw.out.len() as i64,
        log.calls[1].bytes_out,
        "writer cancel prefix"
    );
    log.cancel_at = 0;
    destroy_context(&mut ctx);
    let _ = &mut stream;

    // Frame writer identity with one-shot over several shapes.
    let inputs = lz4_test_inputs();
    let mut data: Vec<u8> = Vec::new();
    while data.len() < 70_000 {
        data.extend_from_slice(&inputs.repeat);
    }
    let sources: [&[u8]; 5] = [&inputs.text, &data, &inputs.random, &[], &[1, 2, 3]];
    let flag_sets: [Frame_Flags; 4] = [
        Frame_Flags::EMPTY,
        DEFAULT_FRAME_FLAGS,
        Frame_Flags::EMPTY
            .with(Frame_Flag::Independent_Blocks)
            .with(Frame_Flag::Block_Checksum),
        DEFAULT_FRAME_FLAGS
            .with(Frame_Flag::Independent_Blocks)
            .with(Frame_Flag::Block_Checksum),
    ];
    let levels: [Level; 6] = [
        Level::Level_1,
        Level::Level_2,
        Level::Level_4,
        Level::Level_10,
        Level::Level_11,
        Level::Level_12,
    ];
    let blocks: [Block_Max_Size; 2] = [Block_Max_Size::Max_64KiB, Block_Max_Size::Max_256KiB];
    let mut si: usize = 0;
    while si < sources.len() {
        let input = sources[si];
        let mut bi: usize = 0;
        while bi < blocks.len() {
            let mut fi: usize = 0;
            while fi < flag_sets.len() {
                let mut li: usize = 0;
                while li < levels.len() {
                    let level = levels[li];
                    if input.len() > 20_000
                        && level != Level::Level_1
                        && level != Level::Level_2
                        && level != Level::Level_10
                    {
                        li += 1;
                        continue;
                    }
                    let flags = flag_sets[fi];
                    let options = frame_options(blocks[bi], flags, None);
                    let input_size: i64 = if flags.has(Frame_Flag::Content_Size) {
                        input.len() as i64
                    } else {
                        -1
                    };
                    let want = compress_frame_oneshot(input, level, options, input_size, &[]);
                    let mut sink = Append_Writer::new(-1);
                    let mut fw: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
                    let mut opts = Options::default();
                    opts.chunk_size = 1;
                    match frame_writer_init(
                        &mut fw,
                        &mut sink,
                        level,
                        options,
                        input_size,
                        opts,
                        &[],
                    ) {
                        Ok(()) => {}
                        Err(err) => panic!("writer init failed: {:?}", err),
                    }
                    let mut pos: usize = 0;
                    while pos < input.len() {
                        let take = if input.len() - pos > 3000 {
                            3000
                        } else {
                            input.len() - pos
                        };
                        match frame_writer_write(&mut fw, &input[pos..pos + take]) {
                            Ok(n) => assert_eq!(n, take, "writer write count"),
                            Err(err) => panic!("writer write failed: {:?}", err),
                        }
                        pos += take;
                    }
                    match frame_writer_finish(&mut fw) {
                        Ok(()) => {}
                        Err(err) => panic!("writer finish failed: {:?}", err),
                    }
                    frame_writer_destroy(&mut fw);
                    assert!(
                        sink.out == want,
                        "writer identity differs: input {} block {} flags {} level {} ({} vs {})",
                        si,
                        bi,
                        fi,
                        li,
                        sink.out.len(),
                        want.len()
                    );
                    li += 1;
                }
                fi += 1;
            }
            bi += 1;
        }
        si += 1;
    }

    // Dictionary writer identity.
    let mut si2: usize = 0;
    while si2 < levels.len() {
        let level = levels[si2];
        let flags = DEFAULT_FRAME_FLAGS.with(Frame_Flag::Independent_Blocks);
        let options = frame_options(Block_Max_Size::Max_64KiB, flags, Some(0xdeadbeef));
        let input = &inputs.text;
        let input_size = input.len() as i64;
        let want = compress_frame_oneshot(input, level, options, input_size, &inputs.dictionary);
        let mut sink = Append_Writer::new(-1);
        let mut fw: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
        let mut opts = Options::default();
        opts.chunk_size = 1;
        match frame_writer_init(
            &mut fw,
            &mut sink,
            level,
            options,
            input_size,
            opts,
            &inputs.dictionary,
        ) {
            Ok(()) => {}
            Err(err) => panic!("dict writer init failed: {:?}", err),
        }
        let mut pos: usize = 0;
        while pos < input.len() {
            let take = if input.len() - pos > 200 {
                200
            } else {
                input.len() - pos
            };
            match frame_writer_write(&mut fw, &input[pos..pos + take]) {
                Ok(n) => assert_eq!(n, take, "dict writer write count"),
                Err(err) => panic!("dict writer write failed: {:?}", err),
            }
            pos += take;
        }
        match frame_writer_finish(&mut fw) {
            Ok(()) => {}
            Err(err) => panic!("dict writer finish failed: {:?}", err),
        }
        frame_writer_destroy(&mut fw);
        assert!(
            sink.out == want,
            "dict writer identity differs at level {}",
            si2
        );
        si2 += 1;
    }
    return;
}

#[test]
fn lz4_writer_reset_and_errors() {
    let mut g = Lz4_Test_Lcg { state: 0x52e };
    let text = lz4_test_lcg_text(&mut g, 80_000);
    let options = frame_options(Block_Max_Size::Max_64KiB, DEFAULT_FRAME_FLAGS, None);
    let want = compress_frame_oneshot(&text, Level::Level_1, options, -1, &[]);

    let mut dummy_sink = Append_Writer::new(-1);
    let mut dummy_sink2 = Append_Writer::new(-1);
    let mut first_sink = Append_Writer::new(-1);
    let mut second_sink = Append_Writer::new(-1);
    let mut fw: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    expect_void_error(
        frame_writer_reset(&mut fw, &mut dummy_sink, -1),
        Error::General(General_Error::Incompatible_Options),
        "reset before init",
    );
    match frame_writer_init(
        &mut fw,
        &mut first_sink,
        Level::Level_1,
        options,
        100,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("init reset writer failed: {:?}", err),
    }
    expect_error(
        frame_writer_write(&mut fw, &text[..101]),
        Error::General(General_Error::Size_Mismatch),
        "too much data",
    );
    expect_void_error(
        frame_writer_reset(&mut fw, &mut dummy_sink2, -2),
        Error::General(General_Error::Incompatible_Options),
        "reset bad input size",
    );
    expect_error(
        frame_writer_write(&mut fw, &text[..1]),
        Error::General(General_Error::Incompatible_Options),
        "sticky reset error",
    );
    match frame_writer_reset(&mut fw, &mut second_sink, -1) {
        Ok(()) => {}
        Err(err) => panic!("reset failed: {:?}", err),
    }
    match frame_writer_write(&mut fw, &text[..5000]) {
        Ok(n) => assert_eq!(n, 5000, "reset writer write count"),
        Err(err) => panic!("reset writer write failed: {:?}", err),
    }
    match frame_writer_finish(&mut fw) {
        Ok(()) => {}
        Err(err) => panic!("reset writer finish failed: {:?}", err),
    }
    frame_writer_destroy(&mut fw);
    let want_reset = compress_frame_oneshot(&text[..5000], Level::Level_1, options, -1, &[]);
    assert!(
        second_sink.out == want_reset,
        "reset writer output differs ({} vs {})",
        second_sink.out.len(),
        want_reset.len()
    );

    // Small reset over multiple sources reusing buffers.
    let sources: [&[u8]; 4] = [&text[..20_000], &text[..13], &[], &text[..5000]];
    let mut sink = Append_Writer::new(-1);
    let mut total_want: Vec<u8> = Vec::new();
    let mut fw2: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    match frame_writer_init(
        &mut fw2,
        &mut sink,
        Level::Level_4,
        options,
        -1,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("init reset multi failed: {:?}", err),
    }
    let mut si: usize = 0;
    while si < sources.len() {
        if si > 0 {
            match frame_writer_reset_same(&mut fw2, -1) {
                Ok(()) => {}
                Err(err) => panic!("reset multi {} failed: {:?}", si, err),
            }
        }
        let input = sources[si];
        let mut pos: usize = 0;
        while pos < input.len() {
            let take = if input.len() - pos > 77 {
                77
            } else {
                input.len() - pos
            };
            match frame_writer_write(&mut fw2, &input[pos..pos + take]) {
                Ok(n) => assert_eq!(n, take, "multi writer write count"),
                Err(err) => panic!("multi writer write failed: {:?}", err),
            }
            pos += take;
        }
        match frame_writer_finish(&mut fw2) {
            Ok(()) => {}
            Err(err) => panic!("multi writer finish failed: {:?}", err),
        }
        let want = compress_frame_oneshot(input, Level::Level_4, options, -1, &[]);
        total_want.extend_from_slice(&want);
        si += 1;
    }
    frame_writer_destroy(&mut fw2);
    assert!(sink.out == total_want, "multi reset output differs");

    // End-of-stream errors.
    let data = &text[..1000];
    let mut sink = Append_Writer::new(-1);
    let mut fw3: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    match frame_writer_init(
        &mut fw3,
        &mut sink,
        Level::Level_1,
        options,
        100,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("init size writer failed: {:?}", err),
    }
    expect_error(
        frame_writer_write(&mut fw3, &text[..101]),
        Error::General(General_Error::Size_Mismatch),
        "too much data",
    );
    expect_void_error(
        frame_writer_finish(&mut fw3),
        Error::General(General_Error::Size_Mismatch),
        "finish after size mismatch",
    );
    frame_writer_destroy(&mut fw3);

    let mut sink = Append_Writer::new(-1);
    let mut fw4: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    match frame_writer_init(
        &mut fw4,
        &mut sink,
        Level::Level_1,
        options,
        100,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("init under writer failed: {:?}", err),
    }
    match frame_writer_write(&mut fw4, &data[..99]) {
        Ok(n) => assert_eq!(n, 99, "under writer write count"),
        Err(err) => panic!("under writer write failed: {:?}", err),
    }
    expect_void_error(
        frame_writer_finish(&mut fw4),
        Error::General(General_Error::Size_Mismatch),
        "finish under input size",
    );
    frame_writer_destroy(&mut fw4);

    let mut sink = Append_Writer::new(-1);
    let mut fw5: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    match frame_writer_init(
        &mut fw5,
        &mut sink,
        Level::Level_1,
        options,
        100,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("init exact writer failed: {:?}", err),
    }
    match frame_writer_write(&mut fw5, &data[..100]) {
        Ok(n) => assert_eq!(n, 100, "exact writer write count"),
        Err(err) => panic!("exact writer write failed: {:?}", err),
    }
    match frame_writer_finish(&mut fw5) {
        Ok(()) => {}
        Err(err) => panic!("exact writer finish failed: {:?}", err),
    }
    match frame_writer_finish(&mut fw5) {
        Ok(()) => {}
        Err(err) => panic!("second finish failed: {:?}", err),
    }
    expect_error(
        frame_writer_write(&mut fw5, &data[..1]),
        Error::IO(IO_Error::Closed),
        "write after finish",
    );
    frame_writer_destroy(&mut fw5);

    // Sink failure at several offsets.
    let mut want_bytes: Vec<u8> = Vec::new();
    let mut full_sink = Append_Writer::new(-1);
    let mut fw_full: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    match frame_writer_init(
        &mut fw_full,
        &mut full_sink,
        Level::Level_1,
        frame_options(Block_Max_Size::Max_64KiB, DEFAULT_FRAME_FLAGS, None),
        -1,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("full writer init failed: {:?}", err),
    }
    match frame_writer_write(&mut fw_full, &text) {
        Ok(n) => assert_eq!(n, text.len(), "full writer write count"),
        Err(err) => panic!("full writer write failed: {:?}", err),
    }
    match frame_writer_finish(&mut fw_full) {
        Ok(()) => {}
        Err(err) => panic!("full writer finish failed: {:?}", err),
    }
    frame_writer_destroy(&mut fw_full);
    want_bytes.extend_from_slice(&full_sink.out);
    let fail_ats: [isize; 5] = [0, 1, 3, 10_000, want_bytes.len() as isize - 1];
    let mut fi: usize = 0;
    while fi < fail_ats.len() {
        let fail_at = fail_ats[fi];
        let mut sink = Append_Writer::new(fail_at);
        let mut fw: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
        match frame_writer_init(
            &mut fw,
            &mut sink,
            Level::Level_1,
            frame_options(Block_Max_Size::Max_64KiB, DEFAULT_FRAME_FLAGS, None),
            -1,
            Options::default(),
            &[],
        ) {
            Ok(()) => {}
            Err(err) => panic!("fail writer init failed: {:?}", err),
        }
        let result = frame_writer_write(&mut fw, &text);
        let mut write_err: Option<Error> = None;
        match result {
            Ok(_) => {}
            Err(err) => write_err = Some(err),
        }
        if write_err.is_none() {
            match frame_writer_finish(&mut fw) {
                Ok(()) => {}
                Err(err) => {
                    write_err = Some(err);
                }
            }
        }
        let err = match write_err {
            Some(err) => err,
            None => panic!("fail at {}: writer succeeded", fail_at),
        };
        assert!(
            err == Error::IO(IO_Error::Short_Write),
            "fail at {}: got {:?}",
            fail_at,
            err
        );
        frame_writer_destroy(&mut fw);
        assert!(
            sink.out.len() as isize == fail_at && sink.out == want_bytes[..fail_at as usize],
            "fail at {}: {} bytes written",
            fail_at,
            sink.out.len()
        );
        fi += 1;
    }

    // Negative options and too-small buffers.
    let mut ni: usize = 0;
    while ni < 3 {
        let mut neg = Options::default();
        if ni == 0 {
            neg.max_memory = -1;
        } else if ni == 1 {
            neg.chunk_size = -1;
        } else {
            neg.max_output_size = -1;
        }
        let mut sink = Append_Writer::new(-1);
        let mut fw: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
        expect_void_error(
            frame_writer_init(&mut fw, &mut sink, Level::Level_1, options, -1, neg, &[]),
            Error::General(General_Error::Incompatible_Options),
            "negative option",
        );
        frame_writer_destroy(&mut fw);
        ni += 1;
    }
    let mut small_buffer: Vec<u8> = vec![0; 1000];
    let mut sink = Append_Writer::new(-1);
    let mut fw: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    let mut opts = Options::default();
    opts.buffer = Some(&mut small_buffer);
    expect_void_error(
        frame_writer_init(&mut fw, &mut sink, Level::Level_1, options, -1, opts, &[]),
        Error::General(General_Error::Incompatible_Options),
        "small options buffer",
    );
    frame_writer_destroy(&mut fw);

    let mut sink_mem = Append_Writer::new(-1);
    let mut sink_size = Append_Writer::new(-1);
    let mut fw: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    let mut opts2 = Options::default();
    opts2.max_memory = 600_000;
    expect_void_error(
        frame_writer_init(
            &mut fw,
            &mut sink_mem,
            Level::Level_1,
            options,
            -1,
            opts2,
            &[],
        ),
        Error::General(General_Error::Memory_Limit_Exceeded),
        "writer memory limit",
    );
    frame_writer_destroy(&mut fw);
    expect_void_error(
        frame_writer_init(
            &mut fw,
            &mut sink_size,
            Level::Level_9,
            options,
            -2,
            Options::default(),
            &[],
        ),
        Error::General(General_Error::Incompatible_Options),
        "writer bad input size",
    );
    frame_writer_destroy(&mut fw);

    // Writer using caller buffer produces identical bytes and leaves its length.
    let mut buffer: Vec<u8> = vec![0; 2 * 65536 + 65536 + 4];
    let mut sink = Append_Writer::new(-1);
    let mut fw: Frame_Writer<'_, '_, '_> = Frame_Writer::default();
    let mut opts3 = Options::default();
    opts3.buffer = Some(&mut buffer);
    match frame_writer_init(
        &mut fw,
        &mut sink,
        Level::Level_1,
        frame_options(Block_Max_Size::Max_64KiB, DEFAULT_FRAME_FLAGS, None),
        text.len() as i64,
        opts3,
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("writer with buffer init failed: {:?}", err),
    }
    match frame_writer_write(&mut fw, &text) {
        Ok(n) => assert_eq!(n, text.len(), "buffer writer write count"),
        Err(err) => panic!("buffer writer write failed: {:?}", err),
    }
    match frame_writer_finish(&mut fw) {
        Ok(()) => {}
        Err(err) => panic!("buffer writer finish failed: {:?}", err),
    }
    frame_writer_destroy(&mut fw);
    assert_eq!(
        buffer.len(),
        2 * 65536 + 65536 + 4,
        "caller buffer length changed"
    );
    let frame_with_size = frame_options(Block_Max_Size::Max_64KiB, DEFAULT_FRAME_FLAGS, None);
    let want_text = compress_frame_oneshot(
        &text,
        Level::Level_1,
        frame_with_size,
        text.len() as i64,
        &[],
    );
    assert!(sink.out == want_text, "buffer writer output differs");
    let _ = &want;
    return;
}

#[test]
fn lz4_reader_and_writer_buffer_options() {
    let inputs = lz4_test_inputs();
    let mut packed: Vec<u8> = Vec::new();
    match compress_frame_to_dynamic(
        &mut packed,
        &inputs.repeat,
        Level::Level_1,
        frame_options(Block_Max_Size::Max_64KiB, DEFAULT_FRAME_FLAGS, None),
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("compress failed: {:?}", err),
    }
    let input_vec = packed.clone();
    let mut ctx = init_context_from_slice(&input_vec);
    let mut buffer: Vec<u8> = vec![0; 1 << 20];
    let mut r: Frame_Reader<'_, '_, '_, '_> = Frame_Reader::default();
    let mut opts = Options::default();
    opts.buffer = Some(&mut buffer);
    match frame_reader_init(&mut r, &mut ctx, -1, opts, &[]) {
        Ok(()) => {}
        Err(err) => panic!("reader buffer init failed: {:?}", err),
    }
    let mut out: [u8; 10] = [0; 10];
    match frame_reader_read(&mut r, &mut out) {
        Ok(_) => {}
        Err(err) => panic!("reader buffer read failed: {:?}", err),
    }
    frame_reader_destroy(&mut r);
    destroy_context(&mut ctx);
    assert_eq!(buffer.len(), 1 << 20, "reader buffer length changed");

    let mut small: Vec<u8> = vec![0; 5000];
    let mut ctx2 = init_context_from_slice(&packed);
    let mut r2: Frame_Reader<'_, '_, '_, '_> = Frame_Reader::default();
    let mut opts2 = Options::default();
    opts2.buffer = Some(&mut small);
    let result = frame_reader_init(&mut r2, &mut ctx2, -1, opts2, &[]);
    match result {
        Ok(()) => {
            let mut out2: [u8; 10] = [0; 10];
            let read_res = frame_reader_read(&mut r2, &mut out2);
            match read_res {
                Err(err) => assert!(
                    err == Error::General(General_Error::Incompatible_Options),
                    "small buffer read error {:?}",
                    err
                ),
                Ok(_) => panic!("small reader buffer accepted"),
            }
        }
        Err(err) => assert!(
            err == Error::General(General_Error::Incompatible_Options),
            "small buffer init error {:?}",
            err
        ),
    }
    frame_reader_destroy(&mut r2);
    destroy_context(&mut ctx2);

    let mut ctx3 = init_context_from_slice(&packed);
    let mut output: Vec<u8> = Vec::new();
    let mut aw = Append_Writer::new(-1);
    let mut opts3 = Options::default();
    opts3.buffer = Some(&mut small);
    let err = decompress_frame_to_writer(&mut aw, &mut ctx3, -1, opts3, &[]);
    expect_void_error(
        err,
        Error::General(General_Error::Incompatible_Options),
        "small writer buffer",
    );
    destroy_context(&mut ctx3);
    let _ = &mut output;
    return;
}

#[test]
fn lz4_frame_reader_options_and_sink_errors() {
    let mut g = Lz4_Test_Lcg { state: 0x5ee1 };
    let data = lz4_test_lcg_text(&mut g, 200_000);
    let mut packed: Vec<u8> = Vec::new();
    match compress_frame_to_dynamic(
        &mut packed,
        &data,
        Level::Level_1,
        frame_options(Block_Max_Size::Max_64KiB, DEFAULT_FRAME_FLAGS, None),
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("compress failed: {:?}", err),
    }

    let memory_limits: [isize; 4] = [64 * 1024, 128 * 1024 - 1, 128 * 1024, 300_000];
    let mut mi: usize = 0;
    while mi < memory_limits.len() {
        let memory = memory_limits[mi];
        let mut aw = Append_Writer::new(-1);
        let mut ctx = init_context_from_slice(&packed);
        let mut opts = Options::default();
        opts.max_memory = memory;
        opts.chunk_size = 4096;
        let result = decompress_frame_to_writer(&mut aw, &mut ctx, -1, opts, &[]);
        if memory < 128 * 1024 {
            expect_void_error(
                result,
                Error::General(General_Error::Memory_Limit_Exceeded),
                "lz4 max memory",
            );
        } else {
            match result {
                Ok(()) => {}
                Err(err) => panic!("lz4 max memory {}: {:?}", memory, err),
            }
            assert!(aw.out == data, "lz4 max memory {}: output differs", memory);
        }
        destroy_context(&mut ctx);
        mi += 1;
    }

    // Small caller buffer is rejected; a sufficiently large one succeeds.
    let sizes: [usize; 3] = [1, 5000, 1 << 20];
    let mut si: usize = 0;
    while si < sizes.len() {
        let size = sizes[si];
        let mut buffer: Vec<u8> = vec![0; size];
        let mut aw = Append_Writer::new(-1);
        let mut ctx = init_context_from_slice(&packed);
        let mut opts = Options::default();
        opts.buffer = Some(&mut buffer);
        let result = decompress_frame_to_writer(&mut aw, &mut ctx, -1, opts, &[]);
        if size == 1 << 20 {
            match result {
                Ok(()) => {}
                Err(err) => panic!("lz4 buffer {}: {:?}", size, err),
            }
            assert!(aw.out == data, "lz4 buffer {} output differs", size);
        } else {
            expect_void_error(
                result,
                Error::General(General_Error::Incompatible_Options),
                "lz4 small buffer",
            );
        }
        destroy_context(&mut ctx);
        buffer.clear();
        si += 1;
    }

    // Expected sizes and output limit cases.
    let expected_values: [isize; 5] = [
        1,
        1000,
        data.len() as isize - 1,
        data.len() as isize,
        data.len() as isize + 1,
    ];
    let mut ei: usize = 0;
    while ei < expected_values.len() {
        let expected = expected_values[ei];
        let mut output: Vec<u8> = Vec::new();
        let result =
            decompress_frame_from_bytes(&mut output, &packed, expected, Options::default(), &[]);
        if expected == data.len() as isize {
            match result {
                Ok(()) => {}
                Err(err) => panic!("expected exact failed: {:?}", err),
            }
            assert!(output == data, "expected exact output differs");
        } else {
            expect_void_error(
                result,
                Error::General(General_Error::Size_Mismatch),
                "expected mismatch",
            );
        }
        ei += 1;
    }

    let limits: [isize; 4] = [1, 70_000, data.len() as isize - 1, data.len() as isize];
    let mut li: usize = 0;
    while li < limits.len() {
        let limit = limits[li];
        let mut aw = Append_Writer::new(-1);
        let mut ctx = init_context_from_slice(&packed);
        let mut opts = Options::default();
        opts.max_output_size = limit;
        let result = decompress_frame_to_writer(&mut aw, &mut ctx, -1, opts, &[]);
        if limit == data.len() as isize {
            match result {
                Ok(()) => {}
                Err(err) => panic!("limit exact failed: {:?}", err),
            }
            assert!(aw.out == data, "limit exact output differs");
        } else {
            expect_void_error(
                result,
                Error::General(General_Error::Output_Too_Short),
                "output limit",
            );
            assert!(aw.out.len() as isize <= limit, "wrote past output limit");
        }
        destroy_context(&mut ctx);
        li += 1;
    }

    // Writer sink failure at several offsets.
    let fail_ats: [isize; 4] = [0, 1, 100_000, data.len() as isize - 1];
    let mut fi: usize = 0;
    while fi < fail_ats.len() {
        let fail_at = fail_ats[fi];
        let mut aw = Append_Writer::new(fail_at);
        let mut ctx = init_context_from_slice(&packed);
        let result = decompress_frame_to_writer(&mut aw, &mut ctx, -1, Options::default(), &[]);
        expect_void_error(
            result,
            Error::IO(IO_Error::Short_Write),
            "writer decode short write",
        );
        assert!(
            aw.out == data[..fail_at as usize],
            "writer fail at {}: {} bytes written",
            fail_at,
            aw.out.len()
        );
        destroy_context(&mut ctx);
        fi += 1;
    }

    // Reader options: expected over max output; negative option.
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut r: Frame_Reader<'_, '_, '_, '_> = Frame_Reader::default();
        let mut opts = Options::default();
        opts.max_output_size = data.len() as isize;
        expect_void_error(
            frame_reader_init(&mut r, &mut ctx, (2 * data.len()) as isize, opts, &[]),
            Error::General(General_Error::Output_Too_Short),
            "reader expected over max",
        );
        frame_reader_destroy(&mut r);
        destroy_context(&mut ctx);
    }
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut r: Frame_Reader<'_, '_, '_, '_> = Frame_Reader::default();
        let mut opts2 = Options::default();
        opts2.max_output_size = -1;
        expect_void_error(
            frame_reader_init(&mut r, &mut ctx, -1, opts2, &[]),
            Error::General(General_Error::Incompatible_Options),
            "reader negative max",
        );
        frame_reader_destroy(&mut r);
        destroy_context(&mut ctx);
    }

    // Reader empty read while an error is waiting behind data.
    let mut corrupt: Vec<u8> = packed.clone();
    let corrupt_len = corrupt.len();
    corrupt[corrupt_len - 2] ^= 0x55;
    let mut ctx = init_context_from_slice(&corrupt);
    let mut r: Frame_Reader<'_, '_, '_, '_> = Frame_Reader::default();
    match frame_reader_init(&mut r, &mut ctx, -1, Options::default(), &[]) {
        Ok(()) => {}
        Err(err) => panic!("reader init failed: {:?}", err),
    }
    let mut output: Vec<u8> = Vec::new();
    let mut buffer: [u8; 100] = [0; 100];
    let mut held: usize = 0;
    loop {
        let waiting = r.flushed < r.written;
        let stored = r.err;
        match frame_reader_read(&mut r, &mut []) {
            Ok(0) => {
                assert!(
                    waiting || stored.is_none(),
                    "empty read succeeded while an error was recorded"
                );
            }
            Ok(n) => panic!("empty read returned {}", n),
            Err(err) => {
                assert!(!waiting, "empty read with data waiting returned an error");
                match stored {
                    Some(want) => {
                        assert!(err == want, "empty read gave {:?}, want {:?}", err, want)
                    }
                    None => panic!("empty read returned unexpected error {:?}", err),
                }
            }
        }
        if waiting {
            assert!(
                r.err.is_some(),
                "empty read while data waiting had no error"
            );
            held += 1;
        }
        match frame_reader_read(&mut r, &mut buffer) {
            Ok(n) => {
                output.extend_from_slice(&buffer[..n]);
            }
            Err(err) => {
                assert!(
                    err == Error::LZ4(LZ4_Error::Content_Checksum_Failed),
                    "corrupt reader final error {:?}",
                    err
                );
                break;
            }
        }
    }
    assert!(held > 0, "no empty read while an error waited behind data");
    assert!(output == data, "corrupt reader output differs");
    frame_reader_destroy(&mut r);
    destroy_context(&mut ctx);

    // Truncation yields an error and a prefix of the output.
    let cuts: [usize; 5] = [0, 1, packed.len() / 3, packed.len() - 2, packed.len() - 1];
    let mut ci: usize = 0;
    while ci < cuts.len() {
        let cut = cuts[ci];
        let mut output: Vec<u8> = Vec::new();
        match decompress_frame_from_bytes(&mut output, &packed[..cut], -1, Options::default(), &[])
        {
            Ok(()) => panic!("truncated frame at {} decoded", cut),
            Err(_) => {}
        }
        assert!(
            output.len() <= data.len() && output == data[..output.len()],
            "truncated frame at {} is not a prefix",
            cut
        );
        ci += 1;
    }
    return;
}

#[test]
fn lz4_growth_overshoot_and_floods() {
    let data: Vec<u8> = vec![0; 40 << 20];
    let mut packed: Vec<u8> = Vec::new();
    let options = frame_options(
        Block_Max_Size::Max_4MiB,
        Frame_Flags::EMPTY.with(Frame_Flag::Independent_Blocks),
        None,
    );
    match compress_frame_to_dynamic(
        &mut packed,
        &data,
        Level::Level_1,
        options,
        Options::default(),
        &[],
    ) {
        Ok(()) => {}
        Err(err) => panic!("growth compress failed: {:?}", err),
    }
    let mut output: Vec<u8> = Vec::new();
    match decompress_frame_from_bytes(&mut output, &packed, -1, Options::default(), &[]) {
        Ok(()) => {}
        Err(err) => panic!("growth decompress failed: {:?}", err),
    }
    assert_eq!(output.len(), data.len(), "growth output length");
    assert!(
        output.capacity() - output.len() <= 16 << 20,
        "capacity {} for {} bytes",
        output.capacity(),
        output.len()
    );
    output.clear();
    packed.clear();

    const FLOOD_SIZE: usize = 256 * 1024;
    let mut flood: usize = 0;
    while flood < 3 {
        let mut packed_flood: Vec<u8> = Vec::new();
        let mut want: usize = 0;
        if flood == 0 {
            while packed_flood.len() < FLOOD_SIZE {
                lz4_test_append_frame_header(&mut packed_flood);
                packed_flood.extend_from_slice(&[2, 0, 0, 0, 0x10, b'x', 0, 0, 0, 0]);
                want += 1;
            }
        } else if flood == 1 {
            lz4_test_append_frame_header(&mut packed_flood);
            packed_flood.extend_from_slice(&[0, 0, 0, 0]);
            while packed_flood.len() < FLOOD_SIZE {
                packed_flood.extend_from_slice(&[0x50, 0x2a, 0x4d, 0x18, 0, 0, 0, 0]);
            }
        } else {
            lz4_test_append_frame_header(&mut packed_flood);
            while packed_flood.len() < FLOOD_SIZE {
                packed_flood.extend_from_slice(&[1, 0, 0, 0, 0x00]);
            }
            packed_flood.extend_from_slice(&[0, 0, 0, 0]);
        }
        let mut output_flood: Vec<u8> = Vec::new();
        match decompress_frame_from_bytes(
            &mut output_flood,
            &packed_flood,
            -1,
            Options::default(),
            &[],
        ) {
            Ok(()) => {}
            Err(err) => panic!("flood {}: {:?}", flood, err),
        }
        assert_eq!(output_flood.len(), want, "flood {} output length", flood);
        assert!(
            output_flood.capacity() <= 8 << 20,
            "flood {} capacity {}",
            flood,
            output_flood.capacity()
        );
        flood += 1;
    }
    return;
}

fn lz4_test_append_frame_header(out: &mut Vec<u8>) {
    out.extend_from_slice(&[0x04, 0x22, 0x4d, 0x18, 0x60, 0x70]);
    let checksum = (xxh32(&out[out.len() - 2..]) >> 8) as u8;
    out.push(checksum);
    return;
}
