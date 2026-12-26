use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::deflate_test::*;
use crate::gzip::*;
use crate::inflate::*;
use std::vec::Vec;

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

impl Progress_Log {
    fn new() -> Progress_Log {
        return Progress_Log {
            calls: Vec::new(),
            cancel_at: 0,
        };
    }
    fn clear(&mut self) {
        self.calls.clear();
        return;
    }
}

fn progress_options<'a>(log: &'a mut Progress_Log, chunk_size: isize) -> Options<'a> {
    log.clear();
    return Options {
        max_output_size: 0,
        max_memory: 0,
        chunk_size: chunk_size,
        buffer: Vec::new(),
        progress: Some(log),
        progress_interval: 0,
    };
}

fn codec_progress_expect_last(label: &str, calls: &[Progress], bytes_in: i64, bytes_out: i64) {
    assert!(calls.len() > 0, "{}: no calls", label);
    let last = &calls[calls.len() - 1];
    assert!(
        last.bytes_in == bytes_in && last.bytes_out == bytes_out,
        "{}: last call {:?}, want {} in, {} out",
        label,
        last,
        bytes_in,
        bytes_out
    );
    return;
}

#[test]
fn reader_progress_final_fill() {
    let mut log = Progress_Log::new();
    let mut state: u64 = 0xf17a;
    for chunk in [1000isize, 4096] {
        let step = chunk;
        let mut sizes = [0isize; 13];
        let mut k = 1;
        while k <= 4 {
            let mut d = -1;
            while d <= 1 {
                sizes[(3 * k + d - 1) as usize] = step * k as isize + d;
                d += 1;
            }
            k += 1;
        }
        for size in sizes {
            let text = lcg_text(&mut state, size as usize);
            let mut packed = Vec::new();
            assert!(compress_gzip(
                &mut packed,
                &text,
                Deflate_Level::Default,
                Options::default(),
                Strategy::Default
            )
            .is_ok());
            let mut empty = Vec::new();
            assert!(compress_gzip(
                &mut empty,
                &[],
                Deflate_Level::Default,
                Options::default(),
                Strategy::Default
            )
            .is_ok());
            packed.extend_from_slice(&empty);
            for pull in [false, true] {
                let label = format!(
                    "inflate {}, chunk {}, {} bytes",
                    if pull { "pull" } else { "push" },
                    chunk,
                    text.len()
                );
                let mut output = Vec::new();
                let result;
                if !pull {
                    let mut aw = Append_Writer {
                        out: &mut output,
                        fail_at: -1,
                    };
                    let options = progress_options(&mut log, chunk);
                    result = decompress_gzip_to_writer(
                        &mut aw,
                        &mut init_context_from_slice(&packed),
                        -1,
                        options,
                    );
                } else {
                    let mut ctx = init_context_from_slice(&packed);
                    let options = progress_options(&mut log, chunk);
                    let ridge = reader_init(&mut ctx, Format::Gzip, -1, options);
                    let mut r = match ridge {
                        Ok(r) => r,
                        Err(err) => {
                            panic!("{}: reader_init {:?}", label, err);
                        }
                    };
                    let mut buffer = vec![0u8; step as usize];
                    let mut err: Option<Error> = None;
                    let mut idle = 0;
                    loop {
                        let (n, read_err) = reader_read(&mut r, &mut buffer);
                        output.extend_from_slice(&buffer[..n]);
                        match read_err {
                            None => {}
                            Some(value) => match value {
                                Error::Io(io_err) => {
                                    if io_err == IoError::EOF {
                                        break;
                                    }
                                    err = Some(Error::Io(io_err));
                                    break;
                                }
                                Error::General(_) => {
                                    err = Some(value);
                                    break;
                                }
                                Error::Deflate(_) => {
                                    err = Some(value);
                                    break;
                                }
                                Error::ZLIB(_) => {
                                    err = Some(value);
                                    break;
                                }
                                Error::GZIP(_) => {
                                    err = Some(value);
                                    break;
                                }
                            },
                        }
                        if n == 0 {
                            idle += 1;
                            if idle >= 4 {
                                err = Some(Error::Io(IoError::No_Progress));
                                break;
                            }
                        } else {
                            idle = 0;
                        }
                    }
                    reader_destroy(&mut r);
                    drop(r);
                    destroy_context(&mut ctx);
                    result = match err {
                        None => Ok(()),
                        Some(e) => Err(e),
                    };
                }
                assert!(
                    result.is_ok() && output == text,
                    "{}: {:?}, {} of {} bytes",
                    label,
                    result,
                    output.len(),
                    text.len()
                );
                codec_progress_expect_last(
                    &label,
                    &log.calls,
                    packed.len() as i64,
                    text.len() as i64,
                );
            }
        }
    }
    return;
}

#[test]
fn reader_empty_read_before_error() {
    let data = stream_match_data();
    let mut packed = Vec::new();
    assert!(compress_gzip(
        &mut packed,
        &data,
        Deflate_Level::Default,
        Options::default(),
        Strategy::Default
    )
    .is_ok());
    let n = packed.len();
    packed[n - 8] ^= 0x55;
    let mut ctx = init_context_from_slice(&packed);
    let mut r = reader_init(&mut ctx, Format::Gzip, -1, Options::default()).unwrap();
    let mut output = Vec::new();
    let mut held = 0usize;
    let mut buffer = [0u8; 100];
    let final_err: Option<Error>;
    loop {
        let pending = r.flushed < r.written;
        let stored = r.err;
        let (n0, err0) = reader_read(&mut r, &mut []);
        if pending {
            assert_eq!(n0, 0, "inflate: empty read with data waiting gave {}", n0);
            assert!(
                err0.is_none(),
                "inflate: empty read with data waiting gave {:?}",
                err0
            );
            if stored.is_some() {
                held += 1;
            }
        } else {
            assert_eq!(n0, 0, "inflate: empty read gave n {}", n0);
            assert_eq!(
                err0, stored,
                "inflate: empty read gave {:?}, want {:?}",
                err0, stored
            );
        }
        let result = reader_read(&mut r, &mut buffer);
        output.extend_from_slice(&buffer[..result.0]);
        match result.1 {
            None => {}
            Some(e) => {
                final_err = Some(e);
                break;
            }
        }
    }
    assert_eq!(
        final_err,
        Some(Error::GZIP(GZIP_Error::Payload_CRC_Invalid))
    );
    assert_eq!(output, data);
    assert!(
        held > 0,
        "inflate: no empty read while an error waited behind data"
    );
    reader_destroy(&mut r);
    drop(r);
    destroy_context(&mut ctx);
    return;
}
