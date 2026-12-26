use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::deflate_test::*;
use crate::gzip::*;
use crate::inflate::*;
use std::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Declared_Codec {
    Deflate,
    Zlib,
    Gzip,
    Deflate64,
}

const DECLARED_CODECS: [Declared_Codec; 4] = [
    Declared_Codec::Deflate,
    Declared_Codec::Zlib,
    Declared_Codec::Gzip,
    Declared_Codec::Deflate64,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Declared_Path {
    Bytes,
    Context_Memory,
    Context_Stream,
    Writer_Memory,
    Writer_Stream,
    Reader_Memory,
    Reader_Stream,
}

const DECLARED_PATHS: [Declared_Path; 7] = [
    Declared_Path::Bytes,
    Declared_Path::Context_Memory,
    Declared_Path::Context_Stream,
    Declared_Path::Writer_Memory,
    Declared_Path::Writer_Stream,
    Declared_Path::Reader_Memory,
    Declared_Path::Reader_Stream,
];

const DECLARED_SIZE_INPUT: usize = 70_000;

fn declared_format(codec: Declared_Codec) -> Format {
    match codec {
        Declared_Codec::Deflate => return Format::Raw,
        Declared_Codec::Zlib => return Format::Zlib,
        Declared_Codec::Gzip => return Format::Gzip,
        Declared_Codec::Deflate64 => return Format::Raw64,
    }
}

fn declared_encode(codec: Declared_Codec, data: &[u8]) -> Vec<u8> {
    let mut packed = Vec::new();
    let err = match codec {
        Declared_Codec::Deflate => compress_raw_to_dynamic(
            &mut packed,
            data,
            Deflate_Level::Default,
            Options::default(),
            Strategy::Default,
        ),
        Declared_Codec::Zlib => compress_zlib_to_dynamic(
            &mut packed,
            data,
            Deflate_Level::Default,
            Options::default(),
            Strategy::Default,
        ),
        Declared_Codec::Gzip => compress_gzip_to_dynamic(
            &mut packed,
            data,
            Deflate_Level::Default,
            Options::default(),
            Strategy::Default,
        ),
        Declared_Codec::Deflate64 => compress_raw64_to_dynamic(
            &mut packed,
            data,
            Deflate_Level::Default,
            Options::default(),
            Strategy::Default,
        ),
    };
    assert!(err.is_ok(), "{:?}: encode failed: {:?}", codec, err);
    return packed;
}

fn declared_decode_bytes(
    codec: Declared_Codec,
    input: &[u8],
    expected: isize,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    match codec {
        Declared_Codec::Deflate => {
            return decompress_raw_from_bytes(out, input, expected, Options::default())
        }
        Declared_Codec::Zlib => {
            return decompress_zlib_from_bytes(out, input, expected, Options::default())
        }
        Declared_Codec::Gzip => {
            return decompress_gzip_from_bytes(out, input, expected, Options::default())
        }
        Declared_Codec::Deflate64 => {
            return decompress_raw64_from_bytes(out, input, expected, Options::default())
        }
    }
}

fn declared_decode(
    codec: Declared_Codec,
    path: Declared_Path,
    input: &[u8],
    expected: isize,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    if path == Declared_Path::Bytes {
        return declared_decode_bytes(codec, input, expected, out);
    }
    let streamed = path == Declared_Path::Context_Stream
        || path == Declared_Path::Writer_Stream
        || path == Declared_Path::Reader_Stream;
    let mut ctx = if streamed {
        let stream =
            Trickle_Reader::new(input, if input.is_empty() { 1 } else { input.len() }, true);
        init_context_from_stream(Box::new(stream), Vec::new())
    } else {
        init_context_from_slice(input)
    };
    let format = declared_format(codec);
    match path {
        Declared_Path::Bytes => unreachable!(),
        Declared_Path::Context_Memory | Declared_Path::Context_Stream => {
            let result = match codec {
                Declared_Codec::Deflate => {
                    decompress_raw_from_context(&mut ctx, expected, Options::default())
                }
                Declared_Codec::Zlib => {
                    decompress_zlib_from_context(&mut ctx, expected, Options::default())
                }
                Declared_Codec::Gzip => {
                    decompress_gzip_from_context(&mut ctx, expected, Options::default())
                }
                Declared_Codec::Deflate64 => {
                    decompress_raw64_from_context(&mut ctx, expected, Options::default())
                }
            };
            if let Some(buf) = ctx.output.take() {
                *out = buf;
            }
            destroy_context(&mut ctx);
            return result;
        }
        Declared_Path::Writer_Memory | Declared_Path::Writer_Stream => {
            let mut buf = Vec::new();
            let result = {
                let mut aw = Append_Writer {
                    out: &mut buf,
                    fail_at: -1,
                };
                match codec {
                    Declared_Codec::Deflate => {
                        decompress_raw_to_writer(&mut aw, &mut ctx, expected, Options::default())
                    }
                    Declared_Codec::Zlib => {
                        decompress_zlib_to_writer(&mut aw, &mut ctx, expected, Options::default())
                    }
                    Declared_Codec::Gzip => {
                        decompress_gzip_to_writer(&mut aw, &mut ctx, expected, Options::default())
                    }
                    Declared_Codec::Deflate64 => {
                        decompress_raw64_to_writer(&mut aw, &mut ctx, expected, Options::default())
                    }
                }
            };
            destroy_context(&mut ctx);
            out.extend_from_slice(&buf);
            return result;
        }
        Declared_Path::Reader_Memory | Declared_Path::Reader_Stream => {
            let r = reader_init(&mut ctx, format, expected, Options::default());
            let mut reader = match r {
                Ok(reader) => reader,
                Err(err) => {
                    destroy_context(&mut ctx);
                    return Err(err);
                }
            };
            let mut buf = [0u8; 4099];
            let mut result: Result<(), Error> = Ok(());
            loop {
                let (n, err) = reader_read(&mut reader, &mut buf);
                out.extend_from_slice(&buf[..n]);
                match err {
                    None => {}
                    Some(value) => match value {
                        Error::Io(io_err) => {
                            if io_err == IoError::EOF {
                                break;
                            }
                            result = Err(Error::Io(io_err));
                            break;
                        }
                        Error::General(_) => {
                            result = Err(value);
                            break;
                        }
                        Error::Deflate(_) => {
                            result = Err(value);
                            break;
                        }
                        Error::ZLIB(_) => {
                            result = Err(value);
                            break;
                        }
                        Error::GZIP(_) => {
                            result = Err(value);
                            break;
                        }
                    },
                }
            }
            reader_destroy(&mut reader);
            drop(reader);
            destroy_context(&mut ctx);
            return result;
        }
    }
}

#[test]
fn declared_size_is_exact() {
    let mut state: u64 = 0xdec1;
    let data = lcg_text(&mut state, DECLARED_SIZE_INPUT);
    for codec in DECLARED_CODECS {
        let packed = declared_encode(codec, &data);
        for path in DECLARED_PATHS {
            for delta in [-1isize, 0, 1] {
                let expected = data.len() as isize + delta;
                let mut out = Vec::new();
                let err = declared_decode(codec, path, &packed, expected, &mut out);
                let want = if delta == 0 {
                    None
                } else {
                    Some(Error::General(General_Error::Size_Mismatch))
                };
                let got = match err {
                    Ok(()) => None,
                    Err(e) => Some(e),
                };
                assert_eq!(
                    got, want,
                    "{:?} {:?} declared {:+}: got {:?}, want {:?}",
                    codec, path, delta, got, want
                );
                if delta == 0 && got.is_none() {
                    assert_eq!(
                        out,
                        data,
                        "{:?} {:?}: output differs ({} of {} bytes)",
                        codec,
                        path,
                        out.len(),
                        data.len()
                    );
                }
            }
            let mut out = Vec::new();
            let err = declared_decode(codec, path, &packed, -1, &mut out);
            assert!(
                err.is_ok() && out == data,
                "{:?} {:?} undeclared: {:?}, {} of {} bytes",
                codec,
                path,
                err,
                out.len(),
                data.len()
            );
        }
    }
    return;
}
