use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::deflate_test::*;
use crate::gzip::*;
use crate::inflate::*;
use crate::writer::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::vec::Vec;

struct Shared_Writer {
    pub out: Rc<RefCell<Vec<u8>>>,
    pub fail_at: i64,
}

impl Stream for Shared_Writer {
    fn read(&mut self, _p: &mut [u8]) -> (usize, IoError) {
        return (0, IoError::Unsupported);
    }
    fn write(&mut self, p: &[u8]) -> (usize, IoError) {
        let mut out = self.out.borrow_mut();
        if self.fail_at >= 0 && out.len() as i64 + p.len() as i64 > self.fail_at {
            let mut room = self.fail_at - out.len() as i64;
            if room < 0 {
                room = 0;
            }
            let mut i = 0;
            while i < room as usize && i < p.len() {
                out.push(p[i]);
                i += 1;
            }
            return (room as usize, IoError::Short_Write);
        }
        out.extend_from_slice(p);
        return (p.len(), IoError::None);
    }
    fn seek(&mut self, _offset: i64, _whence: Seek_From) -> (i64, IoError) {
        return (0, IoError::Unsupported);
    }
    fn size(&mut self) -> (i64, IoError) {
        return (0, IoError::Unsupported);
    }
    fn query(&mut self) -> Stream_Mode_Set {
        let mut modes = Stream_Mode_Set(0);
        modes.insert(Stream_Mode::Write);
        modes.insert(Stream_Mode::Query);
        return modes;
    }
}

fn shared_out(w: &Shared_Writer) -> Vec<u8> {
    return w.out.borrow().clone();
}

fn shared_out_rc(out: &Rc<RefCell<Vec<u8>>>) -> Vec<u8> {
    return out.borrow().clone();
}

const DEFLATE_WRITER_FORMATS: [Format; 4] =
    [Format::Raw, Format::Zlib, Format::Gzip, Format::Raw64];
const DEFLATE_WRITER_SYNC: [u8; 4] = [0x00, 0x00, 0xff, 0xff];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Write_Pattern {
    Whole,
    Bytes,
    Random,
    Edges,
}

fn writer_unpack(format: Format, input: &[u8], output: &mut Vec<u8>) -> Result<(), Error> {
    match format {
        Format::Raw => return decompress_raw(output, input, -1, Options::default()),
        Format::Zlib => return decompress_zlib(output, input, -1, Options::default()),
        Format::Gzip => return decompress_gzip(output, input, -1, Options::default()),
        Format::Raw64 => return decompress_raw64(output, input, -1, Options::default()),
    }
}

fn writer_oneshot(
    format: Format,
    data: &[u8],
    level: Deflate_Level,
    output: &mut Vec<u8>,
) -> Result<(), Error> {
    match format {
        Format::Raw => {
            return compress_raw(output, data, level, Options::default(), Strategy::Default)
        }
        Format::Zlib => {
            return compress_zlib(output, data, level, Options::default(), Strategy::Default)
        }
        Format::Gzip => {
            return compress_gzip(output, data, level, Options::default(), Strategy::Default)
        }
        Format::Raw64 => {
            return compress_raw64(output, data, level, Options::default(), Strategy::Default)
        }
    }
}

fn deflate_writer_synced(packed: &[u8]) -> bool {
    if packed.len() < 4 {
        return false;
    }
    let start = packed.len() - 4;
    return packed[start..] == DEFLATE_WRITER_SYNC;
}

fn writer_size(pattern: Write_Pattern, n: usize, state: &mut u64) -> usize {
    let edges = [
        65535usize, 65539, 65540, 65541, 1, 0, 4, 5, 131070, 32768, 65536, 3, 196605,
    ];
    match pattern {
        Write_Pattern::Whole => return n,
        Write_Pattern::Bytes => return 1,
        Write_Pattern::Edges => return edges[(lcg_next(state) as usize) % edges.len()],
        Write_Pattern::Random => {
            let choice = lcg_next(state) % 4;
            if choice == 0 {
                return (lcg_next(state) % 8) as usize;
            }
            if choice == 1 {
                return (lcg_next(state) % 300) as usize;
            }
            return (lcg_next(state) % 200_000) as usize;
        }
    }
}

fn writer_pack(
    format: Format,
    data: &[u8],
    level: Deflate_Level,
    pattern: Write_Pattern,
    chunk_size: isize,
    flushes: bool,
    state: &mut u64,
) -> Result<Vec<u8>, Error> {
    let mut output = Vec::new();
    let mut aw = Append_Writer {
        out: &mut output,
        fail_at: -1,
    };
    let mut options = Options::default();
    options.chunk_size = chunk_size;
    let mut dw = match writer_init(&mut aw, format, level, options, Strategy::Default) {
        Ok(w) => w,
        Err(err) => return Err(err),
    };
    let mut rest = data;
    while rest.len() > 0 {
        let mut k = writer_size(pattern, rest.len(), state);
        if k > rest.len() {
            k = rest.len();
        }
        let n = match writer_write(&mut dw, &rest[..k]) {
            Ok(n) => n,
            Err(err) => return Err(err),
        };
        if n != k {
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        rest = &rest[k..];
        if flushes && lcg_next(state) % 4 == 0 {
            match writer_flush(&mut dw) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    let result = writer_finish(&mut dw);
    writer_destroy(&mut dw);
    match result {
        Ok(()) => return Ok(output),
        Err(err) => return Err(err),
    }
}

fn writer_check(
    label: &str,
    format: Format,
    data: &[u8],
    level: Deflate_Level,
    pattern: Write_Pattern,
    chunk_size: isize,
) {
    let mut want = Vec::new();
    assert!(writer_oneshot(format, data, level, &mut want).is_ok());
    let mut state: u64 = 0x1234_5678 ^ (data.len() as u64) ^ ((level as u64) << 8);
    let got = match writer_pack(format, data, level, pattern, chunk_size, false, &mut state) {
        Ok(got) => got,
        Err(err) => panic!(
            "{} {:?} {} bytes {:?} level {:?} chunk {}: {:?}",
            label,
            format,
            data.len(),
            pattern,
            level,
            chunk_size,
            err
        ),
    };
    assert_eq!(
        got,
        want,
        "{} {:?} {} bytes {:?} level {:?} chunk {}",
        label,
        format,
        data.len(),
        pattern,
        level,
        chunk_size
    );
    return;
}

#[test]
fn deflate_writer_round_trip_and_identity() {
    let match_data = stream_match_data();
    let mut state: u64 = 0xdef1;
    let text = lcg_text(&mut state, 5000);
    let random = lcg_bytes(&mut state, 3000);
    let runs = codec_runs_data(5000);
    let small_inputs: Vec<Vec<u8>> = vec![
        Vec::new(),
        vec![7],
        b"Hellope, World!\n".to_vec(),
        match_data[..1000].to_vec(),
        text,
        random,
        runs,
    ];
    let mut input_index = 0;
    while input_index < small_inputs.len() {
        let input = &small_inputs[input_index];
        for format in DEFLATE_WRITER_FORMATS {
            let framed = format == Format::Zlib || format == Format::Gzip;
            let mut l = 0;
            while l <= 10 {
                let level = deflate_level_from_i32(l as i32);
                if framed
                    && level != Deflate_Level::Stored
                    && level != Deflate_Level::Level_1
                    && level != Deflate_Level::Level_6
                    && level != Deflate_Level::Level_10
                {
                    l += 1;
                    continue;
                }
                writer_check("identity", format, input, level, Write_Pattern::Random, 0);
                writer_check("identity", format, input, level, Write_Pattern::Edges, 1);
                writer_check("identity", format, input, level, Write_Pattern::Bytes, 0);
                if input.len() < 1000 {
                    writer_check("identity", format, input, level, Write_Pattern::Whole, 0);
                }
                l += 1;
            }
        }
        input_index += 1;
    }
    let edge_lengths = [4usize, 65534, 65535, 65536, 65539, 65541];
    for n in edge_lengths {
        let input = &match_data[..n];
        for format in [Format::Raw, Format::Zlib] {
            for level in [
                Deflate_Level::Stored,
                Deflate_Level::Level_1,
                Deflate_Level::Level_6,
            ] {
                writer_check(
                    "identity edge",
                    format,
                    input,
                    level,
                    Write_Pattern::Random,
                    1,
                );
                writer_check(
                    "identity edge",
                    format,
                    input,
                    level,
                    Write_Pattern::Edges,
                    1,
                );
            }
        }
    }
    return;
}

#[test]
fn deflate_writer_flush_round_trip() {
    let match_data = stream_match_data();
    let mut state: u64 = 0xf105;
    let text = lcg_text(&mut state, 60_000);
    let inputs: [&[u8]; 4] = [&[], &[1, 2, 3], &match_data, &text];
    let levels = [
        Deflate_Level::Stored,
        Deflate_Level::Level_1,
        Deflate_Level::Level_2,
        Deflate_Level::Level_6,
        Deflate_Level::Level_9,
        Deflate_Level::Level_10,
    ];
    for input in inputs {
        for format in DEFLATE_WRITER_FORMATS {
            for level in levels {
                for chunk in [0isize, 1] {
                    let mut state2: u64 = 0x4a4a ^ (input.len() as u64) ^ (chunk as u64);
                    let packed = match writer_pack(
                        format,
                        input,
                        level,
                        Write_Pattern::Random,
                        chunk,
                        true,
                        &mut state2,
                    ) {
                        Ok(p) => p,
                        Err(err) => panic!(
                            "{:?} level {:?} {} bytes: {:?}",
                            format,
                            level,
                            input.len(),
                            err
                        ),
                    };
                    let mut output = Vec::new();
                    let unpack_err = writer_unpack(format, &packed, &mut output);
                    assert!(
                        unpack_err.is_ok() && output == input,
                        "{:?} level {:?} {} bytes: {:?}",
                        format,
                        level,
                        input.len(),
                        unpack_err
                    );
                }
            }
        }
    }
    for format in DEFLATE_WRITER_FORMATS {
        let out = Rc::new(RefCell::new(Vec::new()));
        let mut aw = Shared_Writer {
            out: out.clone(),
            fail_at: -1,
        };
        let mut dw = writer_init(
            &mut aw,
            format,
            Deflate_Level::Default,
            Options::default(),
            Strategy::Default,
        )
        .unwrap();
        assert!(writer_flush(&mut dw).is_ok());
        let packed_now = shared_out_rc(&out);
        assert!(
            deflate_writer_synced(&packed_now),
            "{:?}: empty flush gave {:?}",
            format,
            packed_now
        );
        assert!(writer_write(&mut dw, &match_data[..1000]).is_ok());
        assert!(writer_flush(&mut dw).is_ok());
        let packed_now = shared_out_rc(&out);
        assert!(
            deflate_writer_synced(&packed_now),
            "{:?}: flush did not end on a sync marker",
            format
        );
        assert!(writer_write(&mut dw, &match_data[1000..]).is_ok());
        assert!(writer_flush(&mut dw).is_ok());
        assert!(writer_finish(&mut dw).is_ok());
        writer_destroy(&mut dw);
        drop(dw);
        drop(aw);
        let packed = shared_out(&Shared_Writer {
            out: out.clone(),
            fail_at: -1,
        });
        if false {
            let _ = &packed_now;
        }
        let mut output = Vec::new();
        let unpack_err = writer_unpack(format, &packed, &mut output);
        assert!(
            unpack_err.is_ok() && output == match_data,
            "{:?}: {:?}",
            format,
            unpack_err
        );
    }
    return;
}

#[test]
fn deflate_writer_failures() {
    let data = stream_match_data();
    for format in DEFLATE_WRITER_FORMATS {
        let mut want = Vec::new();
        assert!(writer_oneshot(format, &data, Deflate_Level::Level_1, &mut want).is_ok());
        let fail_points = [0isize, 1, 3, 10_000, want.len() as isize - 1];
        for fail_at in fail_points {
            let out = Rc::new(RefCell::new(Vec::new()));
            let result = {
                let mut aw = Shared_Writer {
                    out: out.clone(),
                    fail_at: fail_at as i64,
                };
                let mut dw = match writer_init(
                    &mut aw,
                    format,
                    Deflate_Level::Level_1,
                    Options::default(),
                    Strategy::Default,
                ) {
                    Ok(w) => w,
                    Err(err) => {
                        panic!("{:?}: {:?}", format, err);
                    }
                };
                let mut rest = &data[..];
                let mut result: Result<(), Error> = Ok(());
                while rest.len() > 0 {
                    let k = if rest.len() > 1 { 1 } else { rest.len() };
                    match writer_write(&mut dw, &rest[..k]) {
                        Ok(_) => rest = &rest[k..],
                        Err(err) => {
                            result = Err(err);
                            break;
                        }
                    }
                }
                if result.is_ok() {
                    result = writer_finish(&mut dw);
                }
                writer_destroy(&mut dw);
                result
            };
            let output = shared_out(&Shared_Writer {
                out: out.clone(),
                fail_at: -1,
            });
            assert_eq!(
                result,
                Err(Error::Io(IoError::Short_Write)),
                "{:?}, fail at {}: {:?}",
                format,
                fail_at,
                result
            );
            assert_eq!(
                &output[..],
                &want[..fail_at as usize],
                "{:?}, fail at {}",
                format,
                fail_at
            );
        }
        let invalid_options: [Options; 3] = [
            Options {
                max_memory: -1,
                ..Options::default()
            },
            Options {
                chunk_size: -1,
                ..Options::default()
            },
            Options {
                max_output_size: -1,
                ..Options::default()
            },
        ];
        for options in invalid_options {
            let mut sink = Vec::new();
            let mut aw = Append_Writer {
                out: &mut sink,
                fail_at: -1,
            };
            let result = writer_init(
                &mut aw,
                format,
                Deflate_Level::Level_1,
                options,
                Strategy::Default,
            );
            assert!(
                is_general_error(&result, General_Error::Incompatible_Options),
                "{:?}",
                format
            );
        }
        {
            let mut sink = Vec::new();
            let mut aw = Append_Writer {
                out: &mut sink,
                fail_at: -1,
            };
            let mut options = Options::default();
            options.max_memory = 500_000;
            let result = writer_init(
                &mut aw,
                format,
                Deflate_Level::Level_1,
                options,
                Strategy::Default,
            );
            assert!(
                is_general_error(&result, General_Error::Memory_Limit_Exceeded),
                "{:?}",
                format
            );
        }
        {
            let mut sink = Vec::new();
            let mut aw = Append_Writer {
                out: &mut sink,
                fail_at: -1,
            };
            let mut dw = writer_init(
                &mut aw,
                format,
                Deflate_Level::Level_6,
                Options::default(),
                Strategy::Default,
            )
            .unwrap();
            assert!(writer_write(&mut dw, &data[..100]).is_ok());
            assert!(writer_finish(&mut dw).is_ok());
            assert!(writer_finish(&mut dw).is_ok());
            let write_after = writer_write(&mut dw, &data[..1]);
            assert_eq!(write_after, Err(Error::Io(IoError::Closed)), "{:?}", format);
            assert_eq!(
                writer_flush(&mut dw),
                Err(Error::Io(IoError::Closed)),
                "{:?}",
                format
            );
            writer_destroy(&mut dw);
        }
    }
    return;
}

#[test]
fn deflate_writer_buffer() {
    let mut state: u64 = 0xb0f;
    let text = lcg_text(&mut state, 120_000);
    for format in DEFLATE_WRITER_FORMATS {
        let history = if format == Format::Raw64 {
            DEFLATE64_WINDOW_SIZE as usize
        } else {
            DEFLATE_WINDOW_SIZE as usize
        };
        let size = 2 * history + DEFLATE_BLOCK_MAX as usize + DEFLATE_LOOKAHEAD as usize;
        for level in [
            Deflate_Level::Stored,
            Deflate_Level::Level_1,
            Deflate_Level::Level_6,
            Deflate_Level::Level_10,
        ] {
            let mut want = Vec::new();
            assert!(writer_oneshot(format, &text, level, &mut want).is_ok());
            let mut output = Vec::new();
            let mut aw = Append_Writer {
                out: &mut output,
                fail_at: -1,
            };
            let mut options = Options::default();
            options.buffer = vec![0u8; size];
            let mut dw = writer_init(&mut aw, format, level, options, Strategy::Default).unwrap();
            assert_eq!(dw.window.len(), size);
            let mut rest = &text[..];
            let mut rng: u64 = 0x9999 ^ (size as u64);
            while rest.len() > 0 {
                let mut k = 1 + (lcg_next(&mut rng) as usize % 100_000);
                if k > rest.len() {
                    k = rest.len();
                }
                assert!(writer_write(&mut dw, &rest[..k]).is_ok());
                rest = &rest[k..];
            }
            assert!(writer_finish(&mut dw).is_ok());
            writer_destroy(&mut dw);
            assert_eq!(output, want, "{:?} level {:?}", format, level);
        }
    }
    return;
}

#[test]
fn deflate_writer_as_stream() {
    let data = stream_match_data();
    for format in DEFLATE_WRITER_FORMATS {
        let mut want = Vec::new();
        assert!(writer_oneshot(format, &data, Deflate_Level::Level_5, &mut want).is_ok());
        let out = Rc::new(RefCell::new(Vec::new()));
        let mut aw = Shared_Writer {
            out: out.clone(),
            fail_at: -1,
        };
        let mut dw = writer_init(
            &mut aw,
            format,
            Deflate_Level::Level_5,
            Options::default(),
            Strategy::Default,
        )
        .unwrap();
        {
            let mut stream = writer_to_stream(&mut dw);
            assert!(stream.query().contains(Stream_Mode::Write));
            assert!(stream.query().contains(Stream_Mode::Flush));
            assert!(stream.query().contains(Stream_Mode::Close));
            assert!(stream.query().contains(Stream_Mode::Destroy));
            let mut rest = &data[..];
            let mut rng: u64 = 0x5555;
            while rest.len() > 0 {
                let mut k = 1 + (lcg_next(&mut rng) as usize % 50_000);
                if k > rest.len() {
                    k = rest.len();
                }
                let (n, err) = Stream::write(&mut stream, &rest[..k]);
                assert_eq!(n, k);
                assert_eq!(err, IoError::None);
                rest = &rest[k..];
            }
            assert_eq!(stream.close(), IoError::None);
            stream.destroy();
        }
        let output = shared_out_rc(&out);
        assert_eq!(output, want, "{:?}", format);
        drop(dw);
        drop(aw);

        let flushed = Rc::new(RefCell::new(Vec::new()));
        let mut fw = Shared_Writer {
            out: flushed.clone(),
            fail_at: -1,
        };
        let mut dw = writer_init(
            &mut fw,
            format,
            Deflate_Level::Level_5,
            Options::default(),
            Strategy::Default,
        )
        .unwrap();
        {
            let mut stream = writer_to_stream(&mut dw);
            let (n, err) = Stream::write(&mut stream, &data[..5000]);
            assert_eq!(err, IoError::None);
            assert_eq!(n, 5000);
            assert_eq!(stream.flush(), IoError::None);
            let flushed_now = shared_out_rc(&flushed);
            assert!(
                deflate_writer_synced(&flushed_now),
                "{:?}: stream flush did not end on a sync marker",
                format
            );
            assert_eq!(stream.write(&data[5000..]).1, IoError::None);
            assert_eq!(stream.close(), IoError::None);
            stream.destroy();
        }
        let flushed_bytes = shared_out_rc(&flushed);
        drop(dw);
        drop(fw);
        let mut unpacked = Vec::new();
        let unpack_err = writer_unpack(format, &flushed_bytes, &mut unpacked);
        assert!(
            unpack_err.is_ok() && unpacked == data,
            "{:?}: {:?}",
            format,
            unpack_err
        );
    }
    return;
}
