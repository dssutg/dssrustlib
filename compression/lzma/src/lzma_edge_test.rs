#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::common::*;
use crate::compress::*;
use crate::context_test_helpers::*;
use crate::decompress::*;
use crate::errors::*;
use crate::io::*;
use crate::lzma_test::Test_Lcg;
use crate::lzma_writer_test::Append_Writer;
use crate::stream::*;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Declared_Codec {
    LZMA,
    LZMA_Raw,
    LZMA2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Declared_Path {
    Bytes,
    Context_Memory,
    Context_Stream,
    Writer_Memory,
    Writer_Stream,
    Reader_Memory,
    Reader_Stream,
}

struct Declared_Stream {
    packed: Vec<u8>,
    props: Properties,
    dict_size: u32,
}

fn declared_encode(codec: Declared_Codec, data: &[u8]) -> Declared_Stream {
    let mut s = Declared_Stream {
        packed: Vec::new(),
        props: Properties::default(),
        dict_size: 0,
    };
    match codec {
        Declared_Codec::LZMA => {
            assert_eq!(
                compress_to_dynamic(
                    &mut s.packed,
                    data,
                    Level::Level_1,
                    Compress_Options::default()
                ),
                Ok(())
            );
        }
        Declared_Codec::LZMA_Raw => {
            let mut options = level_options(Level::Level_1);
            options.end_marker = true;
            match compress_raw_to_dynamic(&mut s.packed, data, options, Compress_Options::default())
            {
                Ok(p) => s.props = p,
                Err(e) => panic!("LZMA raw encode: {e:?}"),
            }
        }
        Declared_Codec::LZMA2 => {
            let options = level_options(Level::Level_1);
            match compress_lzma2_to_dynamic(
                &mut s.packed,
                data,
                options,
                Compress_Options::default(),
            ) {
                Ok(p) => s.dict_size = p.dict_size,
                Err(e) => panic!("LZMA2 encode: {e:?}"),
            }
        }
    }
    return s;
}

fn declared_context(packed: &[u8], stream: bool) -> Context {
    if stream {
        let s = Slice_Stream {
            data: packed.to_vec(),
            position: 0,
        };
        return Context::init_context_from_stream(Box::new(s));
    }
    return Context::init_context_from_slice(packed);
}

fn declared_decode(
    codec: Declared_Codec,
    path: Declared_Path,
    s: &Declared_Stream,
    expected: i64,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    let input = &s.packed[..];
    match path {
        Declared_Path::Bytes => match codec {
            Declared_Codec::LZMA => {
                return decompress_from_bytes(out, input, expected, Compress_Options::default())
            }
            Declared_Codec::LZMA_Raw => {
                return decompress_raw_from_bytes(
                    out,
                    input,
                    s.props,
                    expected,
                    Compress_Options::default(),
                )
            }
            Declared_Codec::LZMA2 => {
                return decompress_lzma2_from_bytes(
                    out,
                    input,
                    s.dict_size,
                    expected,
                    Compress_Options::default(),
                )
            }
        },
        Declared_Path::Context_Memory | Declared_Path::Context_Stream => {
            let stream = path == Declared_Path::Context_Stream;
            let mut ctx = declared_context(input, stream);
            match codec {
                Declared_Codec::LZMA => {
                    return decompress_from_context(
                        &mut ctx,
                        out,
                        expected,
                        Compress_Options::default(),
                    )
                }
                Declared_Codec::LZMA_Raw => {
                    return decompress_raw_from_context(
                        &mut ctx,
                        out,
                        s.props,
                        expected,
                        Compress_Options::default(),
                    )
                }
                Declared_Codec::LZMA2 => {
                    return decompress_lzma2_from_context(
                        &mut ctx,
                        out,
                        s.dict_size,
                        expected,
                        Compress_Options::default(),
                    )
                }
            }
        }
        Declared_Path::Writer_Memory | Declared_Path::Writer_Stream => {
            let stream = path == Declared_Path::Writer_Stream;
            let ctx = declared_context(input, stream);
            let mut aw = Append_Writer {
                out: Vec::new(),
                fail_at: -1,
            };
            let res;
            match codec {
                Declared_Codec::LZMA => {
                    res = decompress_to_writer(&mut aw, ctx, expected, Compress_Options::default())
                }
                Declared_Codec::LZMA_Raw => {
                    res = decompress_raw_to_writer(
                        &mut aw,
                        ctx,
                        s.props,
                        expected,
                        Compress_Options::default(),
                    )
                }
                Declared_Codec::LZMA2 => {
                    res = decompress_lzma2_to_writer(
                        &mut aw,
                        ctx,
                        s.dict_size,
                        expected,
                        Compress_Options::default(),
                    )
                }
            }
            match res {
                Ok(()) => {
                    out.extend_from_slice(&aw.out[..]);
                    return Ok(());
                }
                Err(e) => return Err(e),
            }
        }
        Declared_Path::Reader_Memory | Declared_Path::Reader_Stream => {
            let stream = path == Declared_Path::Reader_Stream;
            let ctx = declared_context(input, stream);
            let mut r = Reader::default();
            let init;
            match codec {
                Declared_Codec::LZMA => {
                    init = reader_init(&mut r, ctx, expected, Compress_Options::default())
                }
                Declared_Codec::LZMA_Raw => {
                    init =
                        reader_init_raw(&mut r, ctx, s.props, expected, Compress_Options::default())
                }
                Declared_Codec::LZMA2 => {
                    init = reader_init_lzma2(
                        &mut r,
                        ctx,
                        s.dict_size,
                        expected,
                        Compress_Options::default(),
                    )
                }
            }
            match init {
                Ok(()) => {}
                Err(e) => {
                    reader_destroy(&mut r);
                    return Err(e);
                }
            }
            let mut buf = [0u8; 4099];
            loop {
                let got = reader_read(&mut r, &mut buf[..]);
                match got {
                    Ok(n) => out.extend_from_slice(&buf[..n]),
                    Err(e) => {
                        reader_destroy(&mut r);
                        if e == io_error(Io_Error::EOF) {
                            return Ok(());
                        }
                        return Err(e);
                    }
                }
            }
        }
    }
}

#[test]
fn lzma_declared_size_is_exact() {
    let mut g = Test_Lcg { state: 0xdec1 };
    let data = g.text(12_000);
    let codecs = [
        Declared_Codec::LZMA,
        Declared_Codec::LZMA_Raw,
        Declared_Codec::LZMA2,
    ];
    let paths = [
        Declared_Path::Bytes,
        Declared_Path::Context_Memory,
        Declared_Path::Context_Stream,
        Declared_Path::Writer_Memory,
        Declared_Path::Writer_Stream,
        Declared_Path::Reader_Memory,
        Declared_Path::Reader_Stream,
    ];
    for codec in codecs {
        let s = declared_encode(codec, &data);
        for path in paths {
            let deltas = [-1i64, 0, 1];
            for delta in deltas {
                let expected = data.len() as i64 + delta;
                let mut out = Vec::new();
                let err = declared_decode(codec, path, &s, expected, &mut out);
                let want;
                if delta == 0 {
                    want = Ok(());
                } else {
                    want = Err(general_error(General_Error::Size_Mismatch));
                }
                assert_eq!(err, want, "{codec:?} {path:?} declared {delta:+}");
                if delta == 0 && err.is_ok() {
                    assert!(
                        out == data,
                        "{codec:?} {path:?} output differs: {} of {}",
                        out.len(),
                        data.len()
                    );
                }
            }
            let mut out = Vec::new();
            let err = declared_decode(codec, path, &s, -1, &mut out);
            assert!(
                err.is_ok() && out == data,
                "{codec:?} {path:?} undeclared: {err:?}, {} of {}",
                out.len(),
                data.len()
            );
        }
    }
    return;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stall_Fail {
    Permission_Denied,
    No_Progress,
    EOF,
}

struct Stall_Reader {
    data: Vec<u8>,
    position: usize,
    fail: Stall_Fail,
    chunk: usize,
    hiccups: usize,
    pending: usize,
}

impl Input_Stream for Stall_Reader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        if self.position >= self.data.len() {
            match self.fail {
                Stall_Fail::Permission_Denied => return Err(Io_Error::Permission_Denied),
                Stall_Fail::No_Progress => return Ok(0),
                Stall_Fail::EOF => return Err(Io_Error::EOF),
            }
        }
        if self.pending < self.hiccups {
            self.pending += 1;
            return Ok(0);
        }
        self.pending = 0;
        let mut limit = self.data.len() - self.position;
        if self.chunk > 0 && self.chunk < limit {
            limit = self.chunk;
        }
        if limit > buf.len() {
            limit = buf.len();
        }
        let mut i: usize = 0;
        while i < limit {
            buf[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += limit;
        return Ok(limit);
    }

    fn seek(&mut self, _offset: i64, _whence: Seek_From) -> Result<i64, Io_Error> {
        return Err(Io_Error::Unsupported);
    }

    fn size(&mut self) -> Result<i64, Io_Error> {
        return Err(Io_Error::Unsupported);
    }
}

fn stall_context(data: &[u8], fail: Stall_Fail) -> Context {
    let r = Stall_Reader {
        data: data.to_vec(),
        position: 0,
        fail,
        chunk: 1000,
        hiccups: 3,
        pending: 0,
    };
    return Context::init_context_from_stream(Box::new(r));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Input_Mode {
    One_Shot,
    Writer,
    Reader,
}

fn input_unpack(
    mode: Input_Mode,
    ctx: Context,
    props: Properties,
    output: &mut Vec<u8>,
) -> Result<(), Error> {
    match mode {
        Input_Mode::One_Shot => {
            let mut c = ctx;
            return decompress_raw_from_context(
                &mut c,
                output,
                props,
                -1,
                Compress_Options::default(),
            );
        }
        Input_Mode::Writer => {
            let err = decompress_raw_to_writer(output, ctx, props, -1, Compress_Options::default());
            return err;
        }
        Input_Mode::Reader => {
            let mut r = Reader::default();
            let init = reader_init_raw(&mut r, ctx, props, -1, Compress_Options::default());
            match init {
                Ok(()) => {}
                Err(e) => {
                    reader_destroy(&mut r);
                    return Err(e);
                }
            }
            let mut buf = [0u8; 4096];
            let mut loops: usize = 0;
            while loops < 1000 {
                let got = reader_read(&mut r, &mut buf[..]);
                match got {
                    Ok(n) => output.extend_from_slice(&buf[..n]),
                    Err(e) => {
                        reader_destroy(&mut r);
                        if e == io_error(Io_Error::EOF) {
                            return Ok(());
                        }
                        return Err(e);
                    }
                }
                loops += 1;
            }
            reader_destroy(&mut r);
            return Err(general_error(General_Error::Canceled));
        }
    }
}

#[test]
fn lzma_decoder_input_errors() {
    let mut g = Test_Lcg { state: 0x1e77 };
    let text = g.text(8_000);
    let mut options = level_options(Level::Level_1);
    options.end_marker = true;
    let mut packed = Vec::new();
    let props =
        match compress_raw_to_dynamic(&mut packed, &text, options, Compress_Options::default()) {
            Ok(p) => p,
            Err(e) => panic!("raw encode: {e:?}"),
        };
    let cuts = [0usize, 1, packed.len() / 3, 2 * packed.len() / 3];
    let fails = [
        Stall_Fail::Permission_Denied,
        Stall_Fail::No_Progress,
        Stall_Fail::EOF,
    ];
    let modes = [Input_Mode::One_Shot, Input_Mode::Writer, Input_Mode::Reader];
    for cut in cuts {
        for fail in fails {
            let want;
            if fail == Stall_Fail::No_Progress {
                want = Err(io_error(Io_Error::No_Progress));
            } else if fail == Stall_Fail::EOF {
                if cut == 0 {
                    continue;
                }
                want = Err(general_error(General_Error::Stream_Too_Short));
            } else {
                want = Err(io_error(Io_Error::Permission_Denied));
            }
            for mode in modes {
                let mut output = Vec::new();
                let ctx = stall_context(&packed[..cut], fail);
                let err = input_unpack(mode, ctx, props, &mut output);
                assert_eq!(
                    err,
                    want,
                    "{mode:?}, cut at {cut} of {}, fail {fail:?}: got {err:?} after {} bytes",
                    packed.len(),
                    output.len()
                );
            }
        }
    }
    return;
}

fn edge_drain(r: &mut Reader, buffer: &mut [u8], output: &mut Vec<u8>) -> Result<(), Error> {
    let mut idle: usize = 0;
    while idle < 4 {
        let got = reader_read(r, buffer);
        match got {
            Ok(n) => {
                output.extend_from_slice(&buffer[..n]);
                if n == 0 {
                    idle += 1;
                } else {
                    idle = 0;
                }
            }
            Err(e) => {
                if e == io_error(Io_Error::EOF) {
                    return Ok(());
                }
                return Err(e);
            }
        }
    }
    return Err(io_error(Io_Error::No_Progress));
}

#[test]
fn lzma_reader_progress_final_fill() {
    let mut g = Test_Lcg { state: 0xf17a };
    let log = Arc::new(Test_Progress_Log::new());
    let chunks = [1000usize, 4096];
    for chunk in chunks {
        let step = if chunk > 1024 { chunk } else { 1024 };
        let base: usize = 4096;
        let sizes: [usize; 13] = [
            base + step - 1,
            base + step,
            base + step + 1,
            base + step * 2 - 1,
            base + step * 2,
            base + step * 2 + 1,
            base + step * 3 - 1,
            base + step * 3,
            base + step * 3 + 1,
            base + step * 4 - 1,
            base + step * 4,
            base + step * 4 + 1,
            base,
        ];
        for si in 0..13 {
            let size = sizes[si];
            let text = g.text(size);
            let mut options = level_options(Level::Level_1);
            options.dict_size = 4096;
            options.end_marker = true;
            let mut packed = Vec::new();
            let props = match compress_raw_to_dynamic(
                &mut packed,
                &text,
                options,
                Compress_Options::default(),
            ) {
                Ok(p) => p,
                Err(e) => panic!("raw encode: {e:?}"),
            };
            let pulls = [false, true];
            for pull in pulls {
                let label = format!(
                    "LZMA {}, chunk {chunk}, {size} bytes",
                    if pull { "pull" } else { "push" }
                );
                let mut output = Vec::new();
                let opts = progress_options(
                    &log,
                    Compress_Options {
                        chunk_size: chunk as i64,
                        ..Compress_Options::default()
                    },
                );
                let err;
                if !pull {
                    let ctx = Context::init_context_from_slice(&packed);
                    err = decompress_raw_to_writer(&mut output, ctx, props, -1, opts);
                } else {
                    let ctx = Context::init_context_from_slice(&packed);
                    let mut r = Reader::default();
                    let init = reader_init_raw(&mut r, ctx, props, -1, opts);
                    match init {
                        Ok(()) => {}
                        Err(e) => {
                            reader_destroy(&mut r);
                            panic!("{label}: init {e:?}");
                        }
                    }
                    let mut buffer = vec![0u8; step];
                    let drain = edge_drain(&mut r, &mut buffer[..], &mut output);
                    reader_destroy(&mut r);
                    err = drain;
                }
                assert!(
                    err.is_ok() && output == text,
                    "{label}: {err:?}, {} of {} bytes",
                    output.len(),
                    text.len()
                );
                let calls = log.calls();
                assert!(calls.len() > 0, "{label}: no progress calls");
                let last = &calls[calls.len() - 1];
                assert_eq!(last.bytes_in, packed.len() as i64, "{label}: bytes_in");
                assert_eq!(last.bytes_out, text.len() as i64, "{label}: bytes_out");
            }
        }
    }
    return;
}
