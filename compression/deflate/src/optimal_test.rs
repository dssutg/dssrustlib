use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::deflate_test::*;
use crate::gzip::*;
use crate::inflate::*;
use crate::optimal::*;
use std::vec::Vec;

struct Progress_Log {
    calls: Vec<Progress>,
    cancel_at: usize,
    last_in: i64,
    monotone: bool,
    total_in: i64,
}

impl Progress_Proc for Progress_Log {
    fn progress(&mut self, progress: &Progress) -> bool {
        self.calls.push(progress.clone());
        self.monotone = self.monotone
            && progress.bytes_in >= self.last_in
            && progress.bytes_in <= progress.total_in;
        self.last_in = progress.bytes_in;
        self.total_in = progress.total_in;
        return self.cancel_at > 0 && self.calls.len() >= self.cancel_at;
    }
}

impl Progress_Log {
    fn new() -> Progress_Log {
        return Progress_Log {
            calls: Vec::new(),
            cancel_at: 0,
            last_in: 0,
            monotone: true,
            total_in: 0,
        };
    }
}

struct Cancel_Progress;

impl Progress_Proc for Cancel_Progress {
    fn progress(&mut self, _progress: &Progress) -> bool {
        return true;
    }
}

#[test]
fn optimal_round_trip() {
    let mut state: u64 = 0xDEAD_BEEF_1234;
    let rle = vec![b'A'; 100_000];
    let noise = lcg_bytes(&mut state, 80_000);
    let mut mixed: Vec<u8> = Vec::with_capacity(180_000);
    let mut i = 0;
    while i < 45_000 {
        mixed.push((i & 3) as u8);
        i += 1;
    }
    let phrase = b"The quick brown fox jumps over the lazy dog. 0123456789 ";
    while mixed.len() < 95_000 {
        mixed.extend_from_slice(phrase);
        mixed.push((lcg_next(&mut state) & 15) as u8);
    }
    while mixed.len() < 135_000 {
        mixed.push((lcg_next(&mut state) >> 24) as u8);
    }
    while mixed.len() < 180_000 {
        let v = ((mixed.len() * 7) & 0x3F) as u8;
        mixed.extend_from_slice(&[v, v, v, v ^ 1]);
    }
    let one = vec![42u8];
    let tiny = b"hello optimal deflate!".to_vec();
    let cases: [(&str, &[u8]); 6] = [
        ("empty", &[]),
        ("one", &one),
        ("tiny", &tiny),
        ("rle", &rle),
        ("noise", &noise),
        ("mixed", &mixed),
    ];
    for case in cases {
        for format in [Format::Raw, Format::Zlib, Format::Gzip] {
            let mut packed = Vec::new();
            let err = match format {
                Format::Raw => compress_raw_optimal(
                    &mut packed,
                    case.1,
                    Optimal_Options {
                        iterations: 5,
                        max_block_splits: 0,
                    },
                    Options::default(),
                ),
                Format::Zlib => compress_zlib_optimal(
                    &mut packed,
                    case.1,
                    Optimal_Options {
                        iterations: 5,
                        max_block_splits: 0,
                    },
                    Options::default(),
                ),
                Format::Gzip => compress_gzip_optimal(
                    &mut packed,
                    case.1,
                    Optimal_Options {
                        iterations: 5,
                        max_block_splits: 0,
                    },
                    Options::default(),
                ),
                Format::Raw64 => unreachable!(),
            };
            assert!(err.is_ok(), "{} {:?}: {:?}", case.0, format, err);
            let mut unpacked = Vec::new();
            let unpack_err = match format {
                Format::Raw => decompress_raw(
                    &mut unpacked,
                    &packed,
                    case.1.len() as isize,
                    Options::default(),
                ),
                Format::Zlib => decompress_zlib(
                    &mut unpacked,
                    &packed,
                    case.1.len() as isize,
                    Options::default(),
                ),
                Format::Gzip => decompress_gzip(
                    &mut unpacked,
                    &packed,
                    case.1.len() as isize,
                    Options::default(),
                ),
                Format::Raw64 => unreachable!(),
            };
            assert!(
                unpack_err.is_ok() && unpacked == case.1,
                "{} {:?}: {:?}",
                case.0,
                format,
                unpack_err
            );
            if case.0 == "mixed" && format == Format::Zlib {
                let mut level10 = Vec::new();
                assert!(compress_zlib(
                    &mut level10,
                    case.1,
                    Deflate_Level::Level_10,
                    Options::default(),
                    Strategy::Default
                )
                .is_ok());
                assert!(
                    packed.len() < level10.len(),
                    "mixed zlib: optimal ({}) should beat Level_10 ({})",
                    packed.len(),
                    level10.len()
                );
            }
        }
    }
    return;
}

#[test]
fn optimal_options_and_errors() {
    let mut sample = vec![0u8; 40_000];
    let mut i = 0;
    while i < sample.len() {
        sample[i] = ((i * 13 + i / 257) & 0xFF) as u8;
        i += 1;
    }
    let mut out = Vec::new();
    assert_eq!(
        compress_raw_optimal(
            &mut out,
            &sample,
            Optimal_Options::default(),
            Options::default()
        ),
        Ok(())
    );
    out.clear();
    assert_eq!(
        compress_raw_optimal(
            &mut out,
            &sample,
            Optimal_Options {
                iterations: -1,
                max_block_splits: 0
            },
            Options::default()
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        compress_raw_optimal(
            &mut out,
            &sample,
            Optimal_Options {
                iterations: 0,
                max_block_splits: -1
            },
            Options::default()
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut bad_options = Options::default();
    bad_options.max_output_size = -1;
    assert_eq!(
        compress_zlib_optimal(&mut out, &sample, Optimal_Options::default(), bad_options),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut bad_memory = Options::default();
    bad_memory.max_memory = -1;
    assert_eq!(
        compress_gzip_optimal(&mut out, &sample, Optimal_Options::default(), bad_memory),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut too_small = Options::default();
    too_small.max_output_size = 4;
    assert_eq!(
        compress_zlib_optimal(
            &mut out,
            &sample,
            Optimal_Options {
                iterations: 2,
                max_block_splits: 0
            },
            too_small
        ),
        Err(Error::General(General_Error::Output_Too_Short))
    );
    assert_eq!(out.len(), 0);
    let mut small_memory = Options::default();
    small_memory.max_memory = 1024;
    assert_eq!(
        compress_zlib_optimal(
            &mut out,
            &sample,
            Optimal_Options {
                iterations: 2,
                max_block_splits: 0
            },
            small_memory
        ),
        Err(Error::General(General_Error::Memory_Limit_Exceeded))
    );
    assert_eq!(out.len(), 0);
    let mut cancel = Cancel_Progress;
    let mut cancel_options = Options::default();
    cancel_options.progress = Some(&mut cancel);
    assert_eq!(
        compress_raw_optimal(
            &mut out,
            &sample,
            Optimal_Options {
                iterations: 2,
                max_block_splits: 0
            },
            cancel_options
        ),
        Err(Error::General(General_Error::Canceled))
    );
    return;
}

#[test]
fn optimal_progress() {
    let mut sample = vec![0u8; 40_000];
    let mut i = 0;
    while i < sample.len() {
        sample[i] = ((i * 13 + i / 257) & 0xFF) as u8;
        i += 1;
    }
    let mut plain = Vec::new();
    assert!(compress_zlib_optimal(
        &mut plain,
        &sample,
        Optimal_Options {
            iterations: 5,
            max_block_splits: 0
        },
        Options::default()
    )
    .is_ok());
    let mut log = Progress_Log::new();
    let mut logged = Vec::new();
    {
        let mut options = Options::default();
        options.progress = Some(&mut log);
        options.progress_interval = 4096;
        assert!(compress_zlib_optimal(
            &mut logged,
            &sample,
            Optimal_Options {
                iterations: 5,
                max_block_splits: 0
            },
            options
        )
        .is_ok());
    }
    assert_eq!(plain, logged);
    assert!(log.monotone);
    assert!(log.calls.len() > 10, "calls {}", log.calls.len());
    assert_eq!(log.last_in, sample.len() as i64);
    assert_eq!(log.total_in, sample.len() as i64);
    let total_calls = log.calls.len();
    let mut cancel_at = 1;
    while cancel_at <= total_calls {
        let mut cancel_log = Progress_Log::new();
        cancel_log.cancel_at = cancel_at;
        let mut out = Vec::new();
        let mut options = Options::default();
        options.progress = Some(&mut cancel_log);
        options.progress_interval = 4096;
        let err = compress_zlib_optimal(
            &mut out,
            &sample,
            Optimal_Options {
                iterations: 5,
                max_block_splits: 0,
            },
            options,
        );
        assert_eq!(
            err,
            Err(Error::General(General_Error::Canceled)),
            "cancel at {}",
            cancel_at
        );
        assert_eq!(out.len(), 0, "cancel at {}", cancel_at);
        cancel_at += 1;
    }
    return;
}
