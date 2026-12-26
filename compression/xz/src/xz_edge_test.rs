#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::common::*;
use crate::compress::*;
use crate::decompress::*;
use crate::lzma::errors::*;
use crate::lzma::io as lzma_io;
use crate::lzma::io::{Compress_Options, Input_Stream, Seek_From};
use crate::stream::*;
use crate::xz_test::*;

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

fn declared_context(packed: &[u8], stream: bool) -> lzma_io::Context {
    if stream {
        let s = Slice_Stream {
            data: packed.to_vec(),
            position: 0,
        };
        return lzma_io::Context::init_context_from_stream(Box::new(s));
    }
    return lzma_io::Context::init_context_from_slice(packed);
}

fn declared_decode(
    path: Declared_Path,
    packed: &[u8],
    expected: i64,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    match path {
        Declared_Path::Bytes => {
            return decompress_from_bytes(
                out,
                packed,
                Decode_Flags::default(),
                expected,
                Compress_Options::default(),
            );
        }
        Declared_Path::Context_Memory | Declared_Path::Context_Stream => {
            let stream = path == Declared_Path::Context_Stream;
            let mut ctx = declared_context(packed, stream);
            return decompress_from_context(
                &mut ctx,
                out,
                Decode_Flags::default(),
                expected,
                Compress_Options::default(),
            );
        }
        Declared_Path::Writer_Memory | Declared_Path::Writer_Stream => {
            let stream = path == Declared_Path::Writer_Stream;
            let ctx = declared_context(packed, stream);
            let mut aw = Append_Writer {
                out: Vec::new(),
                fail_at: -1,
            };
            let res = decompress_to_writer(
                &mut aw,
                ctx,
                Decode_Flags::default(),
                expected,
                Compress_Options::default(),
            );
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
            let ctx = declared_context(packed, stream);
            let mut r = Reader::default();
            let init = reader_init(
                &mut r,
                ctx,
                Decode_Flags::default(),
                expected,
                Compress_Options::default(),
            );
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
fn test_xz_declared_size_is_exact() {
    let mut g = Test_Lcg { state: 0xdec1 };
    let data = g.text(12_000);
    let mut packed = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut packed,
            &data,
            Level::Level_1,
            Options::default(),
            Compress_Options::default()
        ),
        Ok(())
    );
    let paths = [
        Declared_Path::Bytes,
        Declared_Path::Context_Memory,
        Declared_Path::Context_Stream,
        Declared_Path::Writer_Memory,
        Declared_Path::Writer_Stream,
        Declared_Path::Reader_Memory,
        Declared_Path::Reader_Stream,
    ];
    for path in paths {
        let deltas = [-1i64, 0, 1];
        for delta in deltas {
            let expected = data.len() as i64 + delta;
            let mut out = Vec::new();
            let err = declared_decode(path, &packed, expected, &mut out);
            let want;
            if delta == 0 {
                want = Ok(());
            } else {
                want = Err(general_error(General_Error::Size_Mismatch));
            }
            assert_eq!(err, want, "{path:?} declared {delta:+}");
            if delta == 0 && err.is_ok() {
                assert!(
                    out == data,
                    "{path:?} output differs: {} of {}",
                    out.len(),
                    data.len()
                );
            }
        }
        let mut out = Vec::new();
        let err = declared_decode(path, &packed, -1, &mut out);
        assert!(
            err.is_ok() && out == data,
            "{path:?} undeclared: {err:?}, {} of {}",
            out.len(),
            data.len()
        );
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

fn stall_context(data: &[u8], fail: Stall_Fail) -> lzma_io::Context {
    let r = Stall_Reader {
        data: data.to_vec(),
        position: 0,
        fail,
        chunk: 1000,
        hiccups: 3,
        pending: 0,
    };
    return lzma_io::Context::init_context_from_stream(Box::new(r));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Input_Mode {
    One_Shot,
    Writer,
    Reader,
}

fn input_unpack(
    mode: Input_Mode,
    ctx: lzma_io::Context,
    output: &mut Vec<u8>,
) -> Result<(), Error> {
    match mode {
        Input_Mode::One_Shot => {
            let mut c = ctx;
            return decompress_from_context(
                &mut c,
                output,
                Decode_Flags::default(),
                -1,
                Compress_Options::default(),
            );
        }
        Input_Mode::Writer => {
            return decompress_to_writer(
                output,
                ctx,
                Decode_Flags::default(),
                -1,
                Compress_Options::default(),
            );
        }
        Input_Mode::Reader => {
            let mut r = Reader::default();
            let init = reader_init(
                &mut r,
                ctx,
                Decode_Flags::default(),
                -1,
                Compress_Options::default(),
            );
            match init {
                Ok(()) => {}
                Err(e) => {
                    reader_destroy(&mut r);
                    return Err(e);
                }
            }
            let mut buf = [0u8; 4096];
            let mut loops: usize = 0;
            while loops < 2000 {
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
fn test_xz_decoder_input_errors() {
    let mut g = Test_Lcg { state: 0x1e77 };
    let text = g.text(8_000);
    let mut packed = Vec::new();
    assert_eq!(
        compress_to_dynamic(
            &mut packed,
            &text,
            Level::Level_1,
            Options::default(),
            Compress_Options::default()
        ),
        Ok(())
    );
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
                let err = input_unpack(mode, ctx, &mut output);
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
