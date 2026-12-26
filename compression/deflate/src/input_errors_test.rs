use crate::common::*;
use crate::compress::*;
use crate::deflate::*;
use crate::deflate_test::*;
use crate::gzip::*;
use crate::inflate::*;
use std::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Input_Codec {
    Gzip,
    Zlib,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Input_Mode {
    One_Shot,
    Writer,
    Reader,
}

const INPUT_MODES: [Input_Mode; 3] = [Input_Mode::One_Shot, Input_Mode::Writer, Input_Mode::Reader];

fn input_codec_pack(codec: Input_Codec, text: &[u8], packed: &mut Vec<u8>) -> Result<(), Error> {
    match codec {
        Input_Codec::Gzip => {
            return compress_gzip(
                packed,
                text,
                Deflate_Level::Default,
                Options::default(),
                Strategy::Default,
            )
        }
        Input_Codec::Zlib => {
            return compress_zlib(
                packed,
                text,
                Deflate_Level::Default,
                Options::default(),
                Strategy::Default,
            )
        }
    }
}

fn input_codec_unpack(
    codec: Input_Codec,
    mode: Input_Mode,
    ctx: &mut Context,
    output: &mut Vec<u8>,
) -> Result<(), Error> {
    match mode {
        Input_Mode::One_Shot => match codec {
            Input_Codec::Gzip => return decompress_gzip_from_context(ctx, -1, Options::default()),
            Input_Codec::Zlib => return decompress_zlib_from_context(ctx, -1, Options::default()),
        },
        Input_Mode::Writer => {
            let mut aw = Append_Writer {
                out: output,
                fail_at: -1,
            };
            match codec {
                Input_Codec::Gzip => {
                    return decompress_gzip_to_writer(&mut aw, ctx, -1, Options::default())
                }
                Input_Codec::Zlib => {
                    return decompress_zlib_to_writer(&mut aw, ctx, -1, Options::default())
                }
            }
        }
        Input_Mode::Reader => {
            let format = if codec == Input_Codec::Gzip {
                Format::Gzip
            } else {
                Format::Zlib
            };
            let mut r = match reader_init(ctx, format, -1, Options::default()) {
                Ok(r) => r,
                Err(err) => return Err(err),
            };
            let mut buffer = vec![0u8; 4096];
            let mut result: Result<(), Error> = Ok(());
            loop {
                let (n, err) = reader_read(&mut r, &mut buffer);
                output.extend_from_slice(&buffer[..n]);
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
            reader_destroy(&mut r);
            return result;
        }
    }
}

#[test]
fn decoder_input_errors() {
    let mut state: u64 = 0x1e77;
    let text = lcg_text(&mut state, 40_000);
    for codec in [Input_Codec::Gzip, Input_Codec::Zlib] {
        let mut packed = Vec::new();
        let pack_err = input_codec_pack(codec, &text, &mut packed);
        assert!(pack_err.is_ok(), "{:?}: {:?}", codec, pack_err);
        let first = packed.len();
        let mut cuts = vec![0usize, 1, first / 3, 2 * first / 3];
        if codec == Input_Codec::Gzip {
            let mut second = Vec::new();
            let second_err = input_codec_pack(codec, &text, &mut second);
            assert!(second_err.is_ok());
            packed.extend_from_slice(&second);
            cuts.push(first);
            cuts.push(first + 1);
            cuts.push(packed.len() - 1);
        }
        for cut in cuts {
            let fails = [IoError::Permission_Denied, IoError::None, IoError::EOF];
            for fail in fails {
                let want: Option<Error>;
                if fail == IoError::None {
                    want = Some(Error::Io(IoError::No_Progress));
                } else if fail == IoError::EOF {
                    if cut == 0 || cut == first || cut == first + 1 {
                        continue;
                    }
                    if codec == Input_Codec::Gzip && cut < 10 {
                        want = Some(Error::General(General_Error::File_Too_Short));
                    } else {
                        want = Some(Error::General(General_Error::Stream_Too_Short));
                    }
                } else {
                    want = Some(Error::Io(fail));
                }
                for mode in INPUT_MODES {
                    let mut output = Vec::new();
                    let reader = Stall_Reader::new(&packed[..cut], fail, 1000, 3);
                    let mut ctx = init_context_from_stream(Box::new(reader), Vec::new());
                    let result = input_codec_unpack(codec, mode, &mut ctx, &mut output);
                    let got = match result {
                        Ok(()) => None,
                        Err(e) => Some(e),
                    };
                    assert_eq!(
                        got,
                        want,
                        "{:?} {:?}, cut at {} of {}, fail {:?}: got {:?} after {} bytes",
                        codec,
                        mode,
                        cut,
                        packed.len(),
                        fail,
                        got,
                        output.len()
                    );
                    destroy_context(&mut ctx);
                }
            }
        }
    }
    return;
}
