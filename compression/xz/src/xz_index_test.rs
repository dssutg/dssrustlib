// Corpus-specific row tables are replaced by self-generated fixtures and the crafted hostile table (the external XZ assets are not present in this tree).
#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::common::*;
use crate::compress::*;
use crate::crc::crc32;
use crate::decompress::*;
use crate::index::*;
use crate::lzma::errors::*;
use crate::lzma::io as lzma_io;
use crate::lzma::io::{Compress_Options, Input_Stream};
use crate::xz_hostile_test::*;
use crate::xz_test::*;

fn xz_index_decode_all(input: &[u8]) -> (Vec<u8>, Option<Error>) {
    let mut out = Vec::new();
    let index = match read_index_from_bytes(input) {
        Ok(index) => index,
        Err(err) => return (out, Some(err)),
    };
    let mut block = Vec::new();
    let mut i: i64 = 0;
    while i < index.blocks.len() as i64 {
        let res = decompress_block_from_bytes(
            &mut block,
            input,
            &index,
            i,
            Decode_Flags::default(),
            Compress_Options::default(),
        );
        match res {
            Ok(()) => {}
            Err(err) => {
                let mut idx = index;
                index_destroy(&mut idx);
                return (out, Some(err));
            }
        }
        out.extend_from_slice(&block[..]);
        i += 1;
    }
    let mut idx = index;
    index_destroy(&mut idx);
    return (out, None);
}

fn xz_index_expect_agreement(label: &str, input: &[u8]) -> bool {
    let mut full = Vec::new();
    let full_err = match decompress_from_bytes(
        &mut full,
        input,
        Decode_Flags::default(),
        -1,
        Compress_Options::default(),
    ) {
        Ok(()) => None,
        Err(e) => Some(e),
    };
    let random = xz_index_decode_all(input);
    assert_eq!(
        full_err.is_none(),
        random.1.is_none(),
        "{label} ({} bytes): decode {:?}, index {:?}",
        input.len(),
        full_err,
        random.1
    );
    if full_err.is_none() {
        assert!(
            full == random.0,
            "{label} ({} bytes): index output differs",
            input.len()
        );
    }
    return true;
}

fn xz_index_read_at(
    input: &[u8],
    stream: &mut dyn Input_Stream,
    use_stream: bool,
    index: &Index,
    offset: i64,
    length: i64,
) -> (Vec<u8>, Option<Error>) {
    let mut out = Vec::new();
    let mut block = Vec::new();
    let mut pos = offset;
    while pos < offset + length {
        let found = find_block(index, pos);
        if !found.1 {
            return (out, Some(general_error(General_Error::Stream_Too_Short)));
        }
        let b = found.0;
        let res = if use_stream {
            decompress_block_from_stream(
                &mut block,
                stream,
                index,
                b,
                Decode_Flags::default(),
                Compress_Options::default(),
            )
        } else {
            decompress_block_from_bytes(
                &mut block,
                input,
                index,
                b,
                Decode_Flags::default(),
                Compress_Options::default(),
            )
        };
        match res {
            Ok(()) => {}
            Err(err) => return (out, Some(err)),
        }
        let start = pos - index.blocks[b as usize].uncompressed_offset;
        if start < 0 || start >= block.len() as i64 {
            return (out, Some(xz_error(XZ_Error::Index_Mismatch)));
        }
        let mut n = block.len() as i64 - start;
        let remain = offset + length - pos;
        if n > remain {
            n = remain;
        }
        out.extend_from_slice(&block[start as usize..(start + n) as usize]);
        pos += n;
    }
    return (out, None);
}

fn xz_index_random_reads(label: &str, input: &[u8], reads: usize) {
    let mut full = Vec::new();
    assert_eq!(
        decompress_from_bytes(
            &mut full,
            input,
            Decode_Flags::default(),
            -1,
            Compress_Options::default()
        ),
        Ok(()),
        "{label}: decode"
    );
    let index = read_index_from_bytes(input).expect("index");
    assert!(
        index.blocks.len() > 1,
        "{label}: {} blocks",
        index.blocks.len()
    );
    assert_eq!(index.uncompressed_size, full.len() as i64);
    let mut stream = Slice_Stream {
        data: input.to_vec(),
        position: 0,
    };
    let mut k: usize = 0;
    while k < reads {
        let offset = (test_rand_next() as usize % full.len()) as i64;
        let max_len = full.len() as i64 - offset;
        let cap_len = if max_len > 40_000 { 40_000 } else { max_len };
        let length = 1 + (test_rand_next() as i64 % cap_len);
        let got = xz_index_read_at(input, &mut stream, k % 2 == 1, &index, offset, length);
        assert_eq!(
            got.1, None,
            "{label}: read {length} at {offset}: {:?}",
            got.1
        );
        assert!(
            got.0[..] == full[offset as usize..(offset + length) as usize],
            "{label}: read {length} at {offset} differs"
        );
        k += 1;
    }
    let mut bi: usize = 0;
    while bi < index.blocks.len() {
        let b = index.blocks[bi];
        if b.uncompressed_size != 0 {
            let start = b.uncompressed_offset;
            let end = start + b.uncompressed_size;
            let ats = [start, start + b.uncompressed_size / 2, end - 1];
            for at in ats {
                let found = find_block(&index, at);
                assert!(
                    found.1 && found.0 == bi as i64,
                    "{label}: offset {at} in block {bi}, found {}",
                    found.0
                );
            }
            if start >= 3 {
                let got = xz_index_read_at(input, &mut stream, false, &index, start - 3, 6);
                assert_eq!(got.1, None);
                assert!(got.0[..] == full[(start - 3) as usize..(start + 3) as usize]);
            }
        }
        bi += 1;
    }
    assert!(!find_block(&index, full.len() as i64).1);
    assert!(!find_block(&index, -1).1);
    return;
}

#[test]
fn test_xz_find_block() {
    let mut empty_block = Xz_Craft_Block::default();
    empty_block.plain_set = true;
    empty_block.plain = Vec::new();
    empty_block.lzma2 = vec![0x00];
    let mut first = Xz_Craft_Block::default();
    first.plain = b"abcdef".to_vec();
    let mut second = Xz_Craft_Block::default();
    second.plain = b"ghij".to_vec();
    let blocks = vec![
        empty_block.clone(),
        first,
        empty_block.clone(),
        empty_block.clone(),
        second,
        empty_block.clone(),
    ];
    let file = xz_craft(&Xz_Craft {
        stream_flags: [0, 1],
        blocks,
        ..Xz_Craft::default()
    });
    let mut out = Vec::new();
    assert_eq!(
        decompress_from_bytes(
            &mut out,
            &file,
            Decode_Flags::default(),
            -1,
            Compress_Options::default()
        ),
        Ok(())
    );
    assert!(out == b"abcdefghij");
    let index = read_index_from_bytes(&file).expect("index");
    assert_eq!(index.blocks.len(), 6);
    let mut offset: i64 = -2;
    while offset <= 12 {
        let found = find_block(&index, offset);
        if offset < 0 || offset >= 10 {
            assert!(!found.1, "offset {offset}: found block {}", found.0);
        } else if offset < 6 {
            assert!(
                found.1 && found.0 == 1,
                "offset {offset}: block {}, {}",
                found.0,
                found.1
            );
        } else {
            assert!(
                found.1 && found.0 == 4,
                "offset {offset}: block {}, {}",
                found.0,
                found.1
            );
        }
        offset += 1;
    }
    let mut i: i64 = 0;
    while i < index.blocks.len() as i64 {
        assert_eq!(
            decompress_block_from_bytes(
                &mut out,
                &file,
                &index,
                i,
                Decode_Flags::default(),
                Compress_Options::default()
            ),
            Ok(())
        );
        assert_eq!(out.len() as i64, index.blocks[i as usize].uncompressed_size);
        i += 1;
    }
    xz_index_expect_agreement("empty blocks", &file);
    assert_eq!(
        decompress_block_from_bytes(
            &mut out,
            &file,
            &index,
            -1,
            Decode_Flags::default(),
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Incompatible_Options))
    );
    assert_eq!(
        decompress_block_from_bytes(
            &mut out,
            &file,
            &index,
            6,
            Decode_Flags::default(),
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Incompatible_Options))
    );
    assert_eq!(
        decompress_block_from_bytes(
            &mut out,
            &file[..30],
            &index,
            1,
            Decode_Flags::default(),
            Compress_Options::default()
        ),
        Err(general_error(General_Error::Stream_Too_Short))
    );
    let mut idx = index;
    index_destroy(&mut idx);
    return;
}

#[test]
fn test_xz_index_randoms_and_options() {
    let mut g = Test_Lcg { state: 0x787a6964 };
    let plain = g.text(160_000);
    let mut file = Vec::new();
    let checks = [Check::None, Check::CRC32, Check::CRC64, Check::SHA256];
    let lengths = [20_000usize, 50_000, 0, 90_000];
    let paddings = [4usize, 0, 12, 8];
    let sizes = [3_000i64, 7_777, 1_000, 16_384];
    let mut offset: usize = 0;
    let mut i: usize = 0;
    while i < checks.len() {
        let part = &plain[offset..offset + lengths[i]];
        offset += lengths[i];
        let options = Options {
            check: Some(checks[i]),
            block_size: sizes[i],
            ..Options::default()
        };
        let mut packed = Vec::new();
        assert_eq!(
            compress_to_dynamic(
                &mut packed,
                part,
                Level::Level_1,
                options,
                Compress_Options::default()
            ),
            Ok(())
        );
        file.extend_from_slice(&packed[..]);
        let mut p: usize = 0;
        while p < paddings[i] {
            file.push(0);
            p += 1;
        }
        i += 1;
    }
    let index = read_index_from_bytes(&file).expect("index");
    assert_eq!(index.streams.len(), 4);
    let mut compressed: i64 = 0;
    i = 0;
    while i < index.streams.len() {
        let s = index.streams[i];
        assert_eq!(s.check_id, checks[i] as u8);
        assert_eq!(s.padding, paddings[i] as i64);
        assert_eq!(s.compressed_offset, compressed);
        assert_eq!(s.uncompressed_size, lengths[i] as i64);
        assert_eq!(s.block_count, (lengths[i] as i64 + sizes[i] - 1) / sizes[i]);
        compressed += s.compressed_size + s.padding;
        i += 1;
    }
    assert_eq!(compressed, file.len() as i64);
    assert_eq!(index.uncompressed_size, offset as i64);
    xz_index_random_reads("encoded", &file, 60);
    xz_index_expect_agreement("encoded", &file);
    xz_index_expect_agreement("concat fixture", CONCAT_PADDING);

    // Block-decode options and progress, following test_xz_decompress_block_options.
    let interval: i64 = 10_000;
    let mut g = Test_Lcg { state: 0x787a4f52 };
    let text = g.text(120_000);
    let mut packed = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut packed,
            &text,
            Level::Level_1,
            Options {
                block_size: 50_000,
                ..Options::default()
            },
            Compress_Options::default()
        ),
        Ok(())
    );
    let index = read_index_from_bytes(&packed).expect("index");
    assert_eq!(index.blocks.len(), 3);
    let need = (1984 + (0x300usize << 4)) * 2;
    let mut bi: usize = 0;
    while bi < index.blocks.len() {
        let info = index.blocks[bi];
        let size = info.uncompressed_size;
        let padded = (info.unpadded_size + 3) & !3;
        let want =
            &text[info.uncompressed_offset as usize..(info.uncompressed_offset + size) as usize];
        for use_stream in [false, true] {
            let mut stream = Slice_Stream {
                data: packed.clone(),
                position: 0,
            };
            {
                let mut out = Vec::new();
                let err = if use_stream {
                    decompress_block_from_stream(
                        &mut out,
                        &mut stream,
                        &index,
                        bi as i64,
                        Decode_Flags::default(),
                        Compress_Options {
                            max_output_size: size - 1,
                            ..Compress_Options::default()
                        },
                    )
                } else {
                    decompress_block_from_bytes(
                        &mut out,
                        &packed,
                        &index,
                        bi as i64,
                        Decode_Flags::default(),
                        Compress_Options {
                            max_output_size: size - 1,
                            ..Compress_Options::default()
                        },
                    )
                };
                assert_eq!(err, Err(general_error(General_Error::Output_Too_Short)));
                assert_eq!(out.capacity(), 0);
            }
            let mut out = Vec::new();
            let err = if use_stream {
                decompress_block_from_stream(
                    &mut out,
                    &mut stream,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    Compress_Options {
                        max_output_size: size,
                        ..Compress_Options::default()
                    },
                )
            } else {
                decompress_block_from_bytes(
                    &mut out,
                    &packed,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    Compress_Options {
                        max_output_size: size,
                        ..Compress_Options::default()
                    },
                )
            };
            assert_eq!(err, Ok(()));
            assert!(out[..] == *want);
            let log = std::sync::Arc::new(Test_Progress_Log::new());
            let opts = progress_options(
                &log,
                Compress_Options {
                    progress_interval: interval,
                    ..Compress_Options::default()
                },
            );
            let err = if use_stream {
                decompress_block_from_stream(
                    &mut out,
                    &mut stream,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    opts,
                )
            } else {
                decompress_block_from_bytes(
                    &mut out,
                    &packed,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    opts,
                )
            };
            assert_eq!(err, Ok(()));
            assert!(out[..] == *want);
            assert_eq!(log.call_count() as i64, size / interval);
            let calls = log.calls();
            let mut ci: usize = 0;
            while ci < calls.len() {
                let c = calls[ci].clone();
                assert_eq!(c.total_in, padded);
                assert_eq!(c.total_out, size);
                assert_eq!(c.bytes_out, (ci as i64 + 1) * interval);
                ci += 1;
            }
            log.set_cancel_at(2);
            let opts = progress_options(
                &log,
                Compress_Options {
                    progress_interval: interval,
                    ..Compress_Options::default()
                },
            );
            let err = if use_stream {
                decompress_block_from_stream(
                    &mut out,
                    &mut stream,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    opts,
                )
            } else {
                decompress_block_from_bytes(
                    &mut out,
                    &packed,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    opts,
                )
            };
            assert_eq!(err, Err(general_error(General_Error::Canceled)));
            assert_eq!(log.call_count(), 2);
            log.set_cancel_at(0);
            let bad_options = [
                Compress_Options {
                    max_output_size: -1,
                    ..Compress_Options::default()
                },
                Compress_Options {
                    max_memory: -1,
                    ..Compress_Options::default()
                },
                Compress_Options {
                    chunk_size: -1,
                    ..Compress_Options::default()
                },
                Compress_Options {
                    progress_interval: -1,
                    ..Compress_Options::default()
                },
            ];
            for bad in bad_options {
                let err = if use_stream {
                    decompress_block_from_stream(
                        &mut out,
                        &mut stream,
                        &index,
                        bi as i64,
                        Decode_Flags::default(),
                        bad,
                    )
                } else {
                    decompress_block_from_bytes(
                        &mut out,
                        &packed,
                        &index,
                        bi as i64,
                        Decode_Flags::default(),
                        bad,
                    )
                };
                assert_eq!(err, Err(general_error(General_Error::Incompatible_Options)));
            }
            let memory = need as i64 + if use_stream { padded } else { 0 };
            let err = if use_stream {
                decompress_block_from_stream(
                    &mut out,
                    &mut stream,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    Compress_Options {
                        max_memory: memory - 1,
                        ..Compress_Options::default()
                    },
                )
            } else {
                decompress_block_from_bytes(
                    &mut out,
                    &packed,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    Compress_Options {
                        max_memory: memory - 1,
                        ..Compress_Options::default()
                    },
                )
            };
            assert_eq!(
                err,
                Err(general_error(General_Error::Memory_Limit_Exceeded))
            );
            let err = if use_stream {
                decompress_block_from_stream(
                    &mut out,
                    &mut stream,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    Compress_Options {
                        max_memory: memory,
                        ..Compress_Options::default()
                    },
                )
            } else {
                decompress_block_from_bytes(
                    &mut out,
                    &packed,
                    &index,
                    bi as i64,
                    Decode_Flags::default(),
                    Compress_Options {
                        max_memory: memory,
                        ..Compress_Options::default()
                    },
                )
            };
            assert_eq!(err, Ok(()));
            assert!(out[..] == *want);
        }
        bi += 1;
    }
    let mut idx = index;
    index_destroy(&mut idx);
    return;
}

#[test]
fn test_xz_index_hostile() {
    let short = b"\x4fdin xz".to_vec();
    let long = b"\x4fdin xz, random access".to_vec();
    let mut b1 = Xz_Craft_Block::default();
    b1.plain = short.clone();
    let mut b2 = Xz_Craft_Block::default();
    b2.plain = long.clone();
    let two = vec![b1.clone(), b2.clone()];
    let mut s1 = Xz_Craft_Block::default();
    s1.plain = short.clone();
    s1.uncompressed.mode = Xz_Size_Mode::Correct;
    let mut s2 = Xz_Craft_Block::default();
    s2.plain = long.clone();
    s2.uncompressed.mode = Xz_Size_Mode::Correct;
    let sized = vec![s1, s2];
    let mut c1 = Xz_Craft_Block::default();
    c1.plain = short.clone();
    c1.compressed.mode = Xz_Size_Mode::Correct;
    let mut c2 = Xz_Craft_Block::default();
    c2.plain = long.clone();
    c2.compressed.mode = Xz_Size_Mode::Correct;
    let both = vec![c1, c2];
    let mut bad2 = Xz_Craft_Block::default();
    bad2.plain = long.clone();
    bad2.check_xor = 1;
    let bad_check = vec![b1.clone(), bad2];

    let cases: Vec<(
        &'static str,
        Xz_Craft,
        i64,
        Option<Error>,
        bool,
        Option<Error>,
    )> = vec![
        (
            "valid",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            None,
        ),
        (
            "valid, sizes in headers",
            Xz_Craft {
                stream_flags: [0, 4],
                blocks: both.clone(),
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            None,
        ),
        (
            "valid, reserved check",
            Xz_Craft {
                stream_flags: [0, 2],
                blocks: two.clone(),
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            None,
        ),
        (
            "valid, padding after",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                tail: vec![0; 8],
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            None,
        ),
        (
            "padding before",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                ..Xz_Craft::default()
            },
            4,
            Some(xz_error(XZ_Error::Invalid_Magic)),
            false,
            None,
        ),
        (
            "padding of 3",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                tail: vec![0, 0, 0],
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Padding)),
            false,
            None,
        ),
        (
            "garbage after",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                tail: vec![0, 0, 0, 1],
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Magic)),
            false,
            None,
        ),
        (
            "footer CRC",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                footer_crc_xor: 1,
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Header_Checksum_Failed)),
            false,
            None,
        ),
        (
            "footer magic",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                bad_footer_magic: true,
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Magic)),
            false,
            None,
        ),
        (
            "footer flags",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                footer_flags: Some([0, 4]),
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Footer_Mismatch)),
            false,
            None,
        ),
        (
            "footer reserved",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                footer_flags: Some([1, 1]),
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Reserved_Bit_Set)),
            false,
            None,
        ),
        (
            "backward size + 1",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                backward_delta: 1,
                ..Xz_Craft::default()
            },
            0,
            None,
            true,
            None,
        ),
        (
            "backward size past start",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                backward_delta: 1 << 20,
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Index)),
            false,
            None,
        ),
        (
            "index CRC",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                index_crc_xor: 1,
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Header_Checksum_Failed)),
            false,
            None,
        ),
        (
            "index padding",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                index_padding: 1,
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Index)),
            false,
            None,
        ),
        (
            "index count + 1",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                index_count_delta: 1,
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Index)),
            false,
            None,
        ),
        (
            "index count - 1",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                index_count_delta: -1,
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Index)),
            false,
            None,
        ),
        (
            "index huge count",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                index_count_raw: vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F],
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Index)),
            false,
            None,
        ),
        (
            "unpadded size 4",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                unpadded_value: Some(4),
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Index)),
            false,
            None,
        ),
        (
            "unpadded size past start",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                unpadded_value: Some(1 << 40),
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Index)),
            false,
            None,
        ),
        (
            "header CRC",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                header_crc_xor: 1,
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Header_Checksum_Failed)),
            false,
            None,
        ),
        (
            "header magic",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                bad_magic: true,
                ..Xz_Craft::default()
            },
            0,
            Some(xz_error(XZ_Error::Invalid_Magic)),
            false,
            None,
        ),
        (
            "uncompressed sizes swapped",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                uncompressed_delta: 3,
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            Some(xz_error(XZ_Error::Index_Mismatch)),
        ),
        (
            "uncompressed sizes swapped, sizes in headers",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: sized.clone(),
                uncompressed_delta: 3,
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            Some(xz_error(XZ_Error::Index_Mismatch)),
        ),
        (
            "uncompressed sizes swapped back",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                uncompressed_delta: -3,
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            Some(xz_error(XZ_Error::Index_Mismatch)),
        ),
        (
            "unpadded sizes swapped back by 4",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                unpadded_delta: -4,
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            Some(xz_error(XZ_Error::Index_Mismatch)),
        ),
        (
            "unpadded sizes swapped in padding",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                unpadded_delta: 1,
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            Some(xz_error(XZ_Error::Index_Mismatch)),
        ),
        (
            "unpadded sizes swapped by 4",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                unpadded_delta: 4,
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            Some(xz_error(XZ_Error::Index_Mismatch)),
        ),
        (
            "unpadded sizes swapped, sizes in headers",
            Xz_Craft {
                stream_flags: [0, 4],
                blocks: both.clone(),
                unpadded_delta: 4,
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            Some(xz_error(XZ_Error::Index_Mismatch)),
        ),
        (
            "block check",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: bad_check.clone(),
                ..Xz_Craft::default()
            },
            0,
            None,
            false,
            Some(xz_error(XZ_Error::Block_Checksum_Failed)),
        ),
        (
            "truncated",
            Xz_Craft {
                stream_flags: [0, 1],
                blocks: two.clone(),
                truncate: 40,
                ..Xz_Craft::default()
            },
            0,
            None,
            true,
            None,
        ),
    ];

    for c in cases {
        let crafted = xz_craft(&c.1);
        let mut input = vec![0u8; c.2 as usize];
        input.extend_from_slice(&crafted[..]);
        let index_res = read_index_from_bytes(&input);
        match index_res {
            Ok(index) => {
                if c.4 {
                    panic!("{}: read the index", c.0);
                }
                assert_eq!(None, c.3, "{}: expected error {:?}", c.0, c.3);
                let mut block_err: Option<Error> = None;
                let mut out = Vec::new();
                let mut bi: i64 = 0;
                while bi < index.blocks.len() as i64 {
                    match decompress_block_from_bytes(
                        &mut out,
                        &input,
                        &index,
                        bi,
                        Decode_Flags::default(),
                        Compress_Options::default(),
                    ) {
                        Ok(()) => {}
                        Err(e) => {
                            block_err = Some(e);
                            break;
                        }
                    }
                    bi += 1;
                }
                assert_eq!(
                    block_err, c.5,
                    "{}: block {:?}, want {:?}",
                    c.0, block_err, c.5
                );
                xz_index_expect_agreement(c.0, &input);
                let mut stream = Slice_Stream {
                    data: input.clone(),
                    position: 0,
                };
                let from_stream = read_index_from_stream(&mut stream);
                assert_eq!(from_stream.is_ok(), true, "{}: stream", c.0);
                let mut idx = index;
                index_destroy(&mut idx);
            }
            Err(err) => {
                if c.4 {
                    assert!(true);
                } else {
                    assert_eq!(Some(err), c.3, "{}: {:?}, want {:?}", c.0, err, c.3);
                }
                xz_index_expect_agreement(c.0, &input);
                let mut stream = Slice_Stream {
                    data: input.clone(),
                    position: 0,
                };
                let from_stream = read_index_from_stream(&mut stream);
                match from_stream {
                    Ok(mut idx) => {
                        index_destroy(&mut idx);
                        panic!("{}: stream index decoded, want error {:?}", c.0, err);
                    }
                    Err(stream_err) => {
                        assert_eq!(stream_err, err, "{}: stream mismatch", c.0);
                    }
                }
            }
        }
    }

    let mut padded = xz_craft(&Xz_Craft {
        stream_flags: [0, 1],
        blocks: two,
        ..Xz_Craft::default()
    });
    let footer_at = padded.len() - 12;
    let backward = get_u32_le(&padded[footer_at + 4..footer_at + 8]) as usize;
    let index_at = footer_at - (backward + 1) * 4;
    let inject_at = footer_at - 4;
    let mut j: usize = 0;
    while j < 4 {
        padded.insert(inject_at + j, 0);
        j += 1;
    }
    let footer_at2 = footer_at + 4;
    let crc = crc32(&padded[index_at..footer_at2 - 4], 0);
    padded[footer_at2 - 4] = crc as u8;
    padded[footer_at2 - 3] = (crc >> 8) as u8;
    padded[footer_at2 - 2] = (crc >> 16) as u8;
    padded[footer_at2 - 1] = (crc >> 24) as u8;
    let back2 = (backward + 1) as u32;
    padded[footer_at2 + 4] = back2 as u8;
    padded[footer_at2 + 5] = (back2 >> 8) as u8;
    padded[footer_at2 + 6] = (back2 >> 16) as u8;
    padded[footer_at2 + 7] = (back2 >> 24) as u8;
    let fcrc = crc32(&padded[footer_at2 + 4..footer_at2 + 10], 0);
    padded[footer_at2] = fcrc as u8;
    padded[footer_at2 + 1] = (fcrc >> 8) as u8;
    padded[footer_at2 + 2] = (fcrc >> 16) as u8;
    padded[footer_at2 + 3] = (fcrc >> 24) as u8;
    assert_eq!(
        read_index_from_bytes(&padded).err(),
        Some(xz_error(XZ_Error::Invalid_Index))
    );
    xz_index_expect_agreement("index padding of 4", &padded);
    return;
}

#[test]
fn test_xz_read_hiccups() {
    let mut g = Test_Lcg { state: 0x48696363 };
    let text = g.text(300_000);
    let mut packed = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut packed,
            &text,
            Level::Level_1,
            Options {
                block_size: 100_000,
                ..Options::default()
            },
            Compress_Options::default()
        ),
        Ok(())
    );
    for hiccups in [3usize, 100, 101, 9999] {
        let mut r = Stall_Reader::new(packed.clone());
        r.chunk = 4096;
        r.hiccups = hiccups;
        let mut ctx = lzma_io::Context::init_context_from_stream(Box::new(r));
        let mut out = Vec::new();
        let err = decompress_from_context(
            &mut ctx,
            &mut out,
            Decode_Flags::default(),
            -1,
            Compress_Options::default(),
        );
        if hiccups > 100 {
            assert_eq!(
                err,
                Err(io_error(Io_Error::No_Progress)),
                "{hiccups} hiccups: {err:?}"
            );
            continue;
        }
        assert_eq!(err, Ok(()), "{hiccups} hiccups");
        assert!(out == text);
    }
    let known = read_index_from_bytes(&packed).expect("index");
    assert_eq!(known.blocks.len(), 3);
    for read_at in [true, false] {
        for hiccups in [3usize, 100, 101, 9999] {
            let mut r = Stall_Reader::new(packed.clone());
            r.chunk = 4096;
            r.hiccups = hiccups;
            r.seekable = true;
            r.read_at = read_at;
            let idx_res = read_index_from_stream(&mut r);
            if hiccups > 100 {
                assert_eq!(
                    idx_res.err(),
                    Some(io_error(Io_Error::No_Progress)),
                    "read_at {read_at}, {hiccups}"
                );
            } else {
                match idx_res {
                    Ok(idx) => assert_eq!(idx.blocks.len(), 3),
                    Err(e) => panic!("read_at {read_at}, {hiccups}: {e:?}"),
                }
            }
            let mut r2 = Stall_Reader::new(packed.clone());
            r2.chunk = 4096;
            r2.hiccups = hiccups;
            r2.seekable = true;
            r2.read_at = read_at;
            let mut out = Vec::new();
            let err = decompress_block_from_stream(
                &mut out,
                &mut r2,
                &known,
                1,
                Decode_Flags::default(),
                Compress_Options::default(),
            );
            if hiccups > 100 {
                assert_eq!(
                    err,
                    Err(io_error(Io_Error::No_Progress)),
                    "read_at {read_at}, {hiccups}: {err:?}"
                );
                continue;
            }
            assert_eq!(err, Ok(()), "read_at {read_at}, {hiccups}: {err:?}");
            let b = known.blocks[1];
            let want = &text[b.uncompressed_offset as usize
                ..(b.uncompressed_offset + b.uncompressed_size) as usize];
            assert!(out[..] == *want);
        }
    }
    return;
}

#[test]
fn test_xz_index_truncated_and_mutated() {
    let mut g = Test_Lcg { state: 0x1d8e4a07 };
    let plain = g.text(6_000);
    let mut file = Vec::new();
    let checks = [Check::CRC32, Check::None];
    let mut i: usize = 0;
    while i < checks.len() {
        let mut packed = Vec::new();
        assert_eq!(
            compress_to_dynamic(
                &mut packed,
                &plain[i * 1000..],
                Level::Level_1,
                Options {
                    check: Some(checks[i]),
                    block_size: 700,
                    ..Options::default()
                },
                Compress_Options::default()
            ),
            Ok(())
        );
        file.extend_from_slice(&packed[..]);
        file.extend_from_slice(&[0, 0, 0, 0]);
        i += 1;
    }
    let index = read_index_from_bytes(&file).expect("index");
    assert!(index.blocks.len() > 10, "{} blocks", index.blocks.len());
    let mut idx = index;
    index_destroy(&mut idx);

    let mut n: usize = 0;
    while n < file.len() {
        xz_index_expect_agreement("prefix", &file[..n]);
        xz_index_expect_agreement("suffix", &file[n + 1..]);
        n += 1;
    }
    let mut mutated = vec![0u8; file.len()];
    let rounds: usize = 300;
    let mut round: usize = 0;
    while round < rounds {
        mutated.copy_from_slice(&file[..]);
        let flips = 1 + round % 3;
        let mut f: usize = 0;
        while f < flips {
            let at = (test_rand_next() as usize) % mutated.len();
            mutated[at] ^= 1 + (test_rand_next() as u8 % 255);
            f += 1;
        }
        xz_index_expect_agreement("mutation", &mutated);
        round += 1;
    }
    return;
}
