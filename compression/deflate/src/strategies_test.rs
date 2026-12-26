use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::deflate_test::*;
use crate::gzip::*;
use crate::inflate::*;
use crate::writer::*;
use std::vec::Vec;

fn strategy_roundtrip_one(
    name: &str,
    input: &[u8],
    format: Format,
    level: DeflateLevelAlias,
    strategy: Strategy,
) {
    let mut packed = Vec::new();
    let err = match format {
        Format::Raw => compress_raw(&mut packed, input, level, Options::default(), strategy),
        Format::Zlib => compress_zlib(&mut packed, input, level, Options::default(), strategy),
        Format::Gzip => compress_gzip(&mut packed, input, level, Options::default(), strategy),
        Format::Raw64 => compress_raw64(&mut packed, input, level, Options::default(), strategy),
    };
    assert!(
        err.is_ok(),
        "{} {:?} {:?} {:?}: {:?}",
        name,
        format,
        level,
        strategy,
        err
    );
    let bound = match format {
        Format::Raw => compress_raw_bound(input.len() as isize),
        Format::Zlib => compress_zlib_bound(input.len() as isize),
        Format::Gzip => compress_gzip_bound(input.len() as isize),
        Format::Raw64 => compress_raw64_bound(input.len() as isize),
    };
    assert!(
        packed.len() as isize <= bound,
        "{} {:?} {:?} {:?}: {} > {}",
        name,
        format,
        level,
        strategy,
        packed.len(),
        bound
    );
    let mut decoded = Vec::new();
    let derr = match format {
        Format::Raw => decompress_raw(&mut decoded, &packed, -1, Options::default()),
        Format::Zlib => decompress_zlib(&mut decoded, &packed, -1, Options::default()),
        Format::Gzip => decompress_gzip(&mut decoded, &packed, -1, Options::default()),
        Format::Raw64 => decompress_raw64(&mut decoded, &packed, -1, Options::default()),
    };
    assert!(
        derr.is_ok(),
        "{} {:?} {:?} {:?}: {:?}",
        name,
        format,
        level,
        strategy,
        derr
    );
    assert_eq!(
        decoded, input,
        "{} {:?} {:?} {:?}",
        name, format, level, strategy
    );
    return;
}

#[test]
fn deflate_strategies_roundtrip_matrix() {
    let mut rle_long = vec![0u8; 70_000];
    let mut i = 0;
    while i < rle_long.len() {
        rle_long[i] = if i < 66_000 { b'A' } else { b'B' };
        i += 1;
    }
    let mut filtered_data = vec![0u8; 16_384];
    let mut seed: u32 = 0x1234_5678;
    i = 0;
    while i < filtered_data.len() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let v = (seed >> 24) & 0x0F;
        filtered_data[i] = if (i & 3) != 0 { v as u8 } else { 0 };
        i += 1;
    }
    let mut random_data = vec![0u8; 4096];
    i = 0;
    while i < random_data.len() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        random_data[i] = (seed >> 24) as u8;
        i += 1;
    }
    let mut multi_block = vec![0u8; 140_000];
    i = 0;
    while i < multi_block.len() {
        if (i / 1024) % 3 == 0 {
            multi_block[i] = (b'X' + ((i / 400) % 4) as u8) as u8;
        } else {
            multi_block[i] = ((i * 13 + (i >> 5)) & 0x3F) as u8;
        }
        i += 1;
    }
    let inputs: [(&str, &[u8]); 9] = [
        ("empty", &[]),
        ("1B", &[42]),
        ("3B-run", b"AAA"),
        ("4B-run", b"AAAA"),
        ("6B-match", b"abcdefabcdef"),
        ("rle-long", &rle_long),
        ("filtered", &filtered_data),
        ("random", &random_data),
        ("multi", &multi_block),
    ];
    let levels = [
        Deflate_Level::Stored,
        Deflate_Level::Level_1,
        Deflate_Level::Level_5,
        Deflate_Level::Level_6,
        Deflate_Level::Level_9,
        Deflate_Level::Level_10,
    ];
    let strategies = [
        Strategy::Default,
        Strategy::Filtered,
        Strategy::Huffman_Only,
        Strategy::RLE,
        Strategy::Fixed,
    ];
    let formats = [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64];
    for input in inputs {
        for format in formats {
            for level in levels {
                for strategy in strategies {
                    if input.1.len() > 20_000
                        && (level == Deflate_Level::Level_5 || level == Deflate_Level::Level_9)
                    {
                        continue;
                    }
                    strategy_roundtrip_one(input.0, input.1, format, level, strategy);
                }
            }
        }
    }
    return;
}

#[test]
fn deflate_strategies_writer_and_slice() {
    let mut data = vec![0u8; 80_000];
    let mut i = 0;
    while i < data.len() {
        if i % 200 < 50 {
            data[i] = b'Z';
        } else {
            data[i] = ((i * 7) & 0x1F) as u8;
        }
        i += 1;
    }
    let strategies = [
        Strategy::Default,
        Strategy::Filtered,
        Strategy::Huffman_Only,
        Strategy::RLE,
        Strategy::Fixed,
    ];
    let formats = [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64];
    for strategy in strategies {
        for format in formats {
            let mut sink = Vec::new();
            let mut aw = Append_Writer {
                out: &mut sink,
                fail_at: -1,
            };
            let init = writer_init(
                &mut aw,
                format,
                Deflate_Level::Level_6,
                Options::default(),
                strategy,
            );
            let mut dw = match init {
                Ok(w) => w,
                Err(err) => {
                    panic!("writer_init {:?} {:?}: {:?}", format, strategy, err);
                }
            };
            let mut pos = 0;
            while pos < data.len() {
                let mut chunk = 17_777;
                if chunk > data.len() - pos {
                    chunk = data.len() - pos;
                }
                let n = match writer_write(&mut dw, &data[pos..pos + chunk]) {
                    Ok(n) => n,
                    Err(err) => panic!("writer_write {:?} {:?}: {:?}", format, strategy, err),
                };
                assert_eq!(n, chunk);
                pos += chunk;
                if pos == 17_777 {
                    assert!(writer_flush(&mut dw).is_ok());
                }
            }
            assert!(writer_finish(&mut dw).is_ok());
            writer_destroy(&mut dw);
            let mut decoded = Vec::new();
            let err = match format {
                Format::Raw => decompress_raw(&mut decoded, &sink, -1, Options::default()),
                Format::Zlib => decompress_zlib(&mut decoded, &sink, -1, Options::default()),
                Format::Gzip => decompress_gzip(&mut decoded, &sink, -1, Options::default()),
                Format::Raw64 => decompress_raw64(&mut decoded, &sink, -1, Options::default()),
            };
            assert!(
                err.is_ok(),
                "writer roundtrip {:?} {:?}: {:?}",
                format,
                strategy,
                err
            );
            assert_eq!(decoded, data);
        }
        let mut s = Deflate::default();
        let mut s64 = Deflate64::default();
        let mut ref_out = Vec::new();
        assert!(compress_raw(
            &mut ref_out,
            &data[..1024],
            Deflate_Level::Level_6,
            Options::default(),
            strategy
        )
        .is_ok());
        let mut exact = vec![0u8; ref_out.len()];
        let res = compress_raw_to_slice(
            &mut s,
            &mut exact,
            &data[..1024],
            Deflate_Level::Level_6,
            Options::default(),
            strategy,
        );
        match res {
            Ok(written) => {
                assert_eq!(written, ref_out.len());
                assert_eq!(&exact[..written], &ref_out[..]);
            }
            Err(err) => panic!("exact slice {:?}: {:?}", strategy, err),
        }
        if ref_out.len() > 1 {
            let res2 = compress_raw_to_slice(
                &mut s,
                &mut exact[..ref_out.len() - 1],
                &data[..1024],
                Deflate_Level::Level_6,
                Options::default(),
                strategy,
            );
            assert_eq!(
                res2,
                Err(Error::General(General_Error::Output_Too_Short)),
                "{:?}",
                strategy
            );
        }
        let mut ref64 = Vec::new();
        assert!(compress_raw64(
            &mut ref64,
            &data[..1024],
            Deflate_Level::Level_6,
            Options::default(),
            strategy
        )
        .is_ok());
        let mut exact64 = vec![0u8; ref64.len()];
        let res64 = compress_raw64_to_slice(
            &mut s64,
            &mut exact64,
            &data[..1024],
            Deflate_Level::Level_6,
            Options::default(),
            strategy,
        );
        match res64 {
            Ok(written) => {
                assert_eq!(written, ref64.len());
                assert_eq!(&exact64[..written], &ref64[..]);
            }
            Err(err) => panic!("exact slice64 {:?}: {:?}", strategy, err),
        }
    }
    return;
}

#[test]
fn deflate_strategies_behavior() {
    let runs = vec![b'A'; 10_000];
    let mut pairs = vec![0u8; 10_000];
    let mut i = 0;
    while i < pairs.len() {
        pairs[i] = if (i & 1) == 0 { b'A' } else { b'B' };
        i += 1;
    }
    let mut def_runs = Vec::new();
    let mut huff_runs = Vec::new();
    let mut rle_runs = Vec::new();
    let mut fix_runs = Vec::new();
    let mut def_pairs = Vec::new();
    let mut rle_pairs = Vec::new();
    assert!(compress_raw(
        &mut def_runs,
        &runs,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    assert!(compress_raw(
        &mut huff_runs,
        &runs,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Huffman_Only
    )
    .is_ok());
    assert!(compress_raw(
        &mut rle_runs,
        &runs,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::RLE
    )
    .is_ok());
    assert!(compress_raw(
        &mut fix_runs,
        &runs,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Fixed
    )
    .is_ok());
    assert!(compress_raw(
        &mut def_pairs,
        &pairs,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    assert!(compress_raw(
        &mut rle_pairs,
        &pairs,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::RLE
    )
    .is_ok());
    assert!(
        rle_runs.len() < 100,
        "RLE on 10k run was {} bytes",
        rle_runs.len()
    );
    assert!(
        huff_runs.len() > 1000 && huff_runs.len() < 2000,
        "Huffman_Only on 10k run was {} bytes",
        huff_runs.len()
    );
    assert!(
        def_pairs.len() < 100,
        "Default on 10k AB pairs was {} bytes",
        def_pairs.len()
    );
    assert!(
        rle_pairs.len() > 1000,
        "RLE on 10k AB pairs was {} bytes",
        rle_pairs.len()
    );
    assert_eq!((fix_runs[0] >> 1) & 3, 1);
    let mut fix_l10 = Vec::new();
    assert!(compress_raw(
        &mut fix_l10,
        &runs,
        Deflate_Level::Level_10,
        Options::default(),
        Strategy::Fixed
    )
    .is_ok());
    assert_eq!((fix_l10[0] >> 1) & 3, 1);
    for strategy in [
        Strategy::Default,
        Strategy::Filtered,
        Strategy::Huffman_Only,
        Strategy::RLE,
        Strategy::Fixed,
    ] {
        let mut stored = Vec::new();
        assert!(compress_raw(
            &mut stored,
            &runs[..64],
            Deflate_Level::Stored,
            Options::default(),
            strategy
        )
        .is_ok());
        assert_eq!((stored[0] >> 1) & 3, 0);
    }
    let mut short_match_data = Vec::new();
    i = 0;
    while i < 200 {
        short_match_data.extend_from_slice(&[10, 20, 30, 40, (i + 50) as u8]);
        i += 1;
    }
    let mut def_sm = Vec::new();
    let mut filt_sm = Vec::new();
    let mut huff_sm = Vec::new();
    assert!(compress_raw(
        &mut def_sm,
        &short_match_data,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    assert!(compress_raw(
        &mut filt_sm,
        &short_match_data,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Filtered
    )
    .is_ok());
    assert!(compress_raw(
        &mut huff_sm,
        &short_match_data,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Huffman_Only
    )
    .is_ok());
    assert_eq!(filt_sm, huff_sm);
    assert!(def_sm.len() < filt_sm.len());
    let mut long_match_data = Vec::new();
    i = 0;
    while i < 200 {
        long_match_data.extend_from_slice(&[10, 20, 30, 40, 50, 60, (i + 70) as u8]);
        i += 1;
    }
    let mut filt_lm = Vec::new();
    let mut huff_lm = Vec::new();
    assert!(compress_raw(
        &mut filt_lm,
        &long_match_data,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Filtered
    )
    .is_ok());
    assert!(compress_raw(
        &mut huff_lm,
        &long_match_data,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Huffman_Only
    )
    .is_ok());
    assert!(
        filt_lm.len() < huff_lm.len(),
        "Filtered {} vs Huffman_Only {}",
        filt_lm.len(),
        huff_lm.len()
    );
    let mut def_implicit = Vec::new();
    assert!(compress_raw(
        &mut def_implicit,
        &short_match_data,
        Deflate_Level::Level_6,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    assert_eq!(def_implicit, def_sm);

    let bad = Strategy(99);
    let mut out = Vec::new();
    assert_eq!(
        compress_raw(
            &mut out,
            &runs[..16],
            Deflate_Level::Default,
            Options::default(),
            bad
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        compress_zlib(
            &mut out,
            &runs[..16],
            Deflate_Level::Default,
            Options::default(),
            bad
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        compress_gzip(
            &mut out,
            &runs[..16],
            Deflate_Level::Default,
            Options::default(),
            bad
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        compress_raw64(
            &mut out,
            &runs[..16],
            Deflate_Level::Default,
            Options::default(),
            bad
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut s = Deflate::default();
    let mut s64 = Deflate64::default();
    let mut buf = [0u8; 128];
    assert_eq!(
        compress_raw_to_slice(
            &mut s,
            &mut buf,
            &runs[..16],
            Deflate_Level::Default,
            Options::default(),
            bad
        )
        .unwrap_err(),
        Error::General(General_Error::Incompatible_Options)
    );
    assert_eq!(
        compress_zlib_to_slice(
            &mut s,
            &mut buf,
            &runs[..16],
            Deflate_Level::Default,
            Options::default(),
            bad
        )
        .unwrap_err(),
        Error::General(General_Error::Incompatible_Options)
    );
    assert_eq!(
        compress_gzip_to_slice(
            &mut s,
            &mut buf,
            &runs[..16],
            Deflate_Level::Default,
            Options::default(),
            bad
        )
        .unwrap_err(),
        Error::General(General_Error::Incompatible_Options)
    );
    assert_eq!(
        compress_raw64_to_slice(
            &mut s64,
            &mut buf,
            &runs[..16],
            Deflate_Level::Default,
            Options::default(),
            bad
        )
        .unwrap_err(),
        Error::General(General_Error::Incompatible_Options)
    );
    let mut sink = Vec::new();
    let mut aw = Append_Writer {
        out: &mut sink,
        fail_at: -1,
    };
    let init = writer_init(
        &mut aw,
        Format::Raw,
        Deflate_Level::Default,
        Options::default(),
        bad,
    );
    assert!(is_general_error(&init, General_Error::Incompatible_Options));
    return;
}

use crate::common::Deflate_Level as DeflateLevelAlias;
