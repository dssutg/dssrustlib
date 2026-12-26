use crate::bcj2::{
    bcj2_decode_to_dynamic, bcj2_encode, bcj2_reader_destroy, bcj2_reader_init, bcj2_reader_read,
    bcj2_writer_destroy, bcj2_writer_finish, bcj2_writer_init, bcj2_writer_write, Bcj2_Reader,
    Bcj2_Stream, Bcj2_Writer,
};
use crate::branch::{branch_decode, branch_encode, branch_init};
use crate::common::{
    Bcj2_Streams, Branch_Arch, Branch_Filter, Branch_State, Delta_Filter, Delta_State, Direction,
    Error, Filter, General_Error, Options, Swap_Filter, BCJ2_BUFFER_MIN, BCJ2_RELAT_LIMIT_MAX,
    BRANCH_ALIGNMENT, DELTA_DISTANCE_MAX, FILTER_BUFFER_MIN,
};
use crate::delta::{delta_decode, delta_encode, delta_init};
use crate::filters_test::{test_inputs, Lcg, BCJ2_REFERENCES, FILTERS_TEST_PC};
use crate::io::{self, Reader as Io_Reader, Seek_From, Writer as Io_Writer};
use crate::stream::{
    reader_destroy, reader_init, reader_read, writer_destroy, writer_finish, writer_init,
    writer_write, Reader, Writer,
};
use crate::swap::{swap2, swap4};

struct Trickle_Reader<'a> {
    data: &'a [u8],
    position: usize,
    chunk: usize,
    seekable: bool,
}

impl<'a> Io_Reader for Trickle_Reader<'a> {
    fn read(&mut self, buf: &mut [u8]) -> (usize, Result<(), io::Error>) {
        if self.position >= self.data.len() {
            return (0, Err(io::Error::EOF));
        }
        let count = usize::min(
            self.chunk,
            usize::min(buf.len(), self.data.len() - self.position),
        );
        let mut i: usize = 0;
        while i < count {
            buf[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += count;
        return (count, Ok(()));
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, io::Error> {
        if !self.seekable {
            return Err(io::Error::Unsupported);
        }
        let base: i64;
        match whence {
            Seek_From::Start => base = 0,
            Seek_From::Current => base = self.position as i64,
            Seek_From::End => base = self.data.len() as i64,
        }
        let target = base + offset;
        if target < 0 {
            return Err(io::Error::Invalid_Offset);
        }
        if target > self.data.len() as i64 {
            self.position = self.data.len();
        } else {
            self.position = target as usize;
        }
        return Ok(target);
    }

    fn size(&mut self) -> Result<i64, io::Error> {
        if !self.seekable {
            return Err(io::Error::Unsupported);
        }
        return Ok(self.data.len() as i64);
    }
}

struct Stall_Reader {
    calls: usize,
    err: Option<io::Error>,
}

impl Io_Reader for Stall_Reader {
    fn read(&mut self, _buf: &mut [u8]) -> (usize, Result<(), io::Error>) {
        self.calls += 1;
        match self.err {
            Some(err) => return (0, Err(err)),
            None => return (0, Ok(())),
        }
    }

    fn seek(&mut self, _offset: i64, _whence: Seek_From) -> Result<i64, io::Error> {
        return Err(io::Error::Unsupported);
    }

    fn size(&mut self) -> Result<i64, io::Error> {
        return Err(io::Error::Unsupported);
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

impl Io_Writer for Append_Writer {
    fn write(&mut self, data: &[u8]) -> (usize, Result<(), io::Error>) {
        if self.fail_at >= 0 && self.out.len() + data.len() > self.fail_at as usize {
            let mut room = 0usize;
            if self.fail_at as usize > self.out.len() {
                room = self.fail_at as usize - self.out.len();
            }
            let mut i: usize = 0;
            while i < room && i < data.len() {
                self.out.push(data[i]);
                i += 1;
            }
            return (i, Err(io::Error::Short_Write));
        }
        let mut i: usize = 0;
        while i < data.len() {
            self.out.push(data[i]);
            i += 1;
        }
        return (data.len(), Ok(()));
    }
}

fn options_with(chunk_size: isize, buffer: Option<Vec<u8>>) -> Options<'static> {
    return Options {
        max_output_size: 0,
        max_memory: 0,
        chunk_size,
        buffer,
        progress: None,
        progress_interval: 0,
    };
}

fn test_configs() -> Vec<Filter> {
    let mut configs: Vec<Filter> = Vec::new();
    let mut arch_index: usize = 0;
    while arch_index < 8 {
        let arch = Branch_Arch::from_u8(arch_index as u8).unwrap();
        configs.push(Filter::Branch(Branch_Filter {
            arch,
            start_offset: FILTERS_TEST_PC,
        }));
        configs.push(Filter::Branch(Branch_Filter {
            arch,
            start_offset: 0u32.wrapping_sub(BRANCH_ALIGNMENT[arch_index] * 16),
        }));
        arch_index += 1;
    }
    let distances: [isize; 6] = [1, 2, 7, 16, 255, 256];
    let mut di: usize = 0;
    while di < distances.len() {
        configs.push(Filter::Delta(Delta_Filter {
            distance: distances[di],
        }));
        di += 1;
    }
    configs.push(Filter::Swap(Swap_Filter::Swap2));
    configs.push(Filter::Swap(Swap_Filter::Swap4));
    return configs;
}

fn one_shot(data: &mut [u8], filter: Filter, direction: Direction) {
    match filter {
        Filter::Branch(branch) => {
            let mut st = Branch_State::default();
            branch_init(&mut st, branch.arch, branch.start_offset);
            if direction == Direction::Encode {
                branch_encode(&mut st, data);
            } else {
                branch_decode(&mut st, data);
            }
        }
        Filter::Delta(delta) => {
            let mut st = Delta_State::default();
            delta_init(&mut st, delta.distance);
            if direction == Direction::Encode {
                delta_encode(&mut st, data);
            } else {
                delta_decode(&mut st, data);
            }
        }
        Filter::Swap(swap) => match swap {
            Swap_Filter::Swap2 => {
                swap2(data);
            }
            Swap_Filter::Swap4 => {
                swap4(data);
            }
        },
    }
    return;
}

fn test_options(scratch: &[u8], minimum: usize, g: &mut Lcg) -> Options<'static> {
    let choice = g.next() % 4;
    match choice {
        0 => {
            return options_with(0, None);
        }
        1 => {
            let extra = (g.next() as usize) % 64;
            return options_with(minimum as isize + extra as isize, None);
        }
        2 => {
            let size = 1 + (g.next() as usize) % 10_000;
            return options_with(size as isize, None);
        }
        _ => {
            let extra = (g.next() as usize) % (scratch.len() - minimum + 1);
            let mut buffer: Vec<u8> = Vec::new();
            buffer.resize(minimum + extra, 0);
            return options_with(0, Some(buffer));
        }
    }
}

fn read_all_reader(r: &mut Reader, g: &mut Lcg, out: &mut Vec<u8>) -> Result<(), Error> {
    let mut buf = [0u8; 3000];
    loop {
        let size = 1 + (g.next() as usize) % 3000;
        let result = reader_read(r, &mut buf[..size]);
        match result {
            Ok(n) => {
                let mut i: usize = 0;
                while i < n {
                    out.push(buf[i]);
                    i += 1;
                }
            }
            Err(err) => match err {
                Error::IO(io_err) => {
                    if io_err == io::Error::EOF {
                        return Ok(());
                    }
                    return Err(err);
                }
                _ => return Err(err),
            },
        }
    }
}

#[test]
fn filters_stream_split() {
    let inputs = test_inputs();
    let mut g = Lcg { state: 0x51525354 };
    let configs = test_configs();
    let scratch = vec![0u8; 4096];
    let mut case_index: usize = 0;
    while case_index < 3 {
        let input: Vec<u8>;
        match case_index {
            0 => input = inputs.mixed.clone(),
            1 => input = inputs.calls[..777].to_vec(),
            _ => input = Vec::new(),
        }
        let mut config_index: usize = 0;
        while config_index < configs.len() {
            let filter = configs[config_index];
            let mut direction_index: usize = 0;
            while direction_index < 2 {
                let direction = if direction_index == 0 {
                    Direction::Decode
                } else {
                    Direction::Encode
                };
                let mut want = input.clone();
                one_shot(&mut want, filter, direction);

                {
                    let mut source = Trickle_Reader {
                        data: &input,
                        position: 0,
                        chunk: 1 + (g.next() as usize) % 5000,
                        seekable: false,
                    };
                    let options = test_options(&scratch, FILTER_BUFFER_MIN, &mut g);
                    let mut r = Reader::default();
                    let result = reader_init(&mut r, &mut source, filter, direction, options);
                    assert!(
                        result.is_ok(),
                        "reader init {:?} {:?}: {:?}",
                        filter,
                        direction,
                        result
                    );
                    let mut got: Vec<u8> = Vec::new();
                    let read_result = read_all_reader(&mut r, &mut g, &mut got);
                    reader_destroy(&mut r);
                    assert!(
                        read_result.is_ok() && got == want,
                        "reader {:?} {:?}: {:?}, {} of {} bytes",
                        filter,
                        direction,
                        read_result,
                        got.len(),
                        want.len()
                    );
                }

                {
                    let mut aw = Append_Writer::new(-1);
                    let options = test_options(&scratch, FILTER_BUFFER_MIN, &mut g);
                    let mut w = Writer::default();
                    let init_result = writer_init(&mut w, &mut aw, filter, direction, options);
                    assert!(
                        init_result.is_ok(),
                        "writer init {:?} {:?}: {:?}",
                        filter,
                        direction,
                        init_result
                    );
                    let mut pos: usize = 0;
                    while pos < input.len() {
                        let step = usize::min(input.len() - pos, 1 + (g.next() as usize) % 3000);
                        let result = writer_write(&mut w, &input[pos..pos + step]);
                        match result {
                            Ok(n) => assert_eq!(n, step, "writer write count"),
                            Err(err) => assert!(false, "writer write error: {:?}", err),
                        }
                        pos += step;
                    }
                    let finish_result = writer_finish(&mut w);
                    assert!(
                        finish_result.is_ok(),
                        "writer finish {:?} {:?}: {:?}",
                        filter,
                        direction,
                        finish_result
                    );
                    let closed = writer_write(&mut w, &input);
                    assert_eq!(
                        closed,
                        Err(Error::IO(io::Error::Closed)),
                        "writer after finish"
                    );
                    writer_destroy(&mut w);
                    drop(w);
                    assert!(
                        aw.out == want,
                        "writer {:?} {:?}: {} of {} bytes",
                        filter,
                        direction,
                        aw.out.len(),
                        want.len()
                    );
                }
                direction_index += 1;
            }
            config_index += 1;
        }
        case_index += 1;
    }
    return;
}

struct Bad_Case {
    filter: Filter,
    direction: Direction,
    options: Options<'static>,
    expected: Error,
}

#[test]
fn filters_stream_options() {
    let data = vec![0u8; 64];
    let small = vec![0u8; FILTER_BUFFER_MIN - 1];
    assert_eq!(Branch_Arch::from_u8(8), None);
    assert_eq!(Swap_Filter::from_u8(2), None);
    assert_eq!(Direction::from_u8(2), None);
    let cases: Vec<Bad_Case> = vec![
        Bad_Case {
            filter: Filter::Branch(Branch_Filter {
                arch: Branch_Arch::ARM,
                start_offset: 2,
            }),
            direction: Direction::Decode,
            options: options_with(0, None),
            expected: Error::General(General_Error::Incompatible_Options),
        },
        Bad_Case {
            filter: Filter::Delta(Delta_Filter { distance: 0 }),
            direction: Direction::Decode,
            options: options_with(0, None),
            expected: Error::General(General_Error::Incompatible_Options),
        },
        Bad_Case {
            filter: Filter::Delta(Delta_Filter { distance: 257 }),
            direction: Direction::Decode,
            options: options_with(0, None),
            expected: Error::General(General_Error::Incompatible_Options),
        },
        Bad_Case {
            filter: Filter::Swap(Swap_Filter::Swap2),
            direction: Direction::Decode,
            options: options_with(-1, None),
            expected: Error::General(General_Error::Incompatible_Options),
        },
        Bad_Case {
            filter: Filter::Swap(Swap_Filter::Swap2),
            direction: Direction::Decode,
            options: options_with(0, Some(small.clone())),
            expected: Error::General(General_Error::Incompatible_Options),
        },
        Bad_Case {
            filter: Filter::Swap(Swap_Filter::Swap2),
            direction: Direction::Decode,
            options: Options {
                max_memory: -1,
                ..options_with(0, None)
            },
            expected: Error::General(General_Error::Incompatible_Options),
        },
        Bad_Case {
            filter: Filter::Swap(Swap_Filter::Swap2),
            direction: Direction::Decode,
            options: Options {
                chunk_size: 1 << 20,
                max_memory: 1 << 10,
                ..options_with(0, None)
            },
            expected: Error::General(General_Error::Memory_Limit_Exceeded),
        },
    ];
    let mut i: usize = 0;
    while i < cases.len() {
        let c = &cases[i];
        {
            let mut source = Trickle_Reader {
                data: &data,
                position: 0,
                chunk: 64,
                seekable: false,
            };
            let mut r = Reader::default();
            let options = Options {
                max_output_size: c.options.max_output_size,
                max_memory: c.options.max_memory,
                chunk_size: c.options.chunk_size,
                buffer: match &c.options.buffer {
                    Some(buf) => Some(buf.clone()),
                    None => None,
                },
                progress: None,
                progress_interval: c.options.progress_interval,
            };
            let result = reader_init(&mut r, &mut source, c.filter, c.direction, options);
            assert_eq!(result, Err(c.expected), "reader {:?}", c.filter);
            assert_eq!(r.err, Some(c.expected), "reader err field");
            reader_destroy(&mut r);
        }
        {
            let mut aw = Append_Writer::new(-1);
            let mut w = Writer::default();
            let options = Options {
                max_output_size: c.options.max_output_size,
                max_memory: c.options.max_memory,
                chunk_size: c.options.chunk_size,
                buffer: match &c.options.buffer {
                    Some(buf) => Some(buf.clone()),
                    None => None,
                },
                progress: None,
                progress_interval: c.options.progress_interval,
            };
            let result = writer_init(&mut w, &mut aw, c.filter, c.direction, options);
            assert_eq!(result, Err(c.expected), "writer {:?}", c.filter);
            let write_result = writer_write(&mut w, &data);
            assert_eq!(
                write_result,
                Err(c.expected),
                "writer write after failed init"
            );
            writer_destroy(&mut w);
        }
        i += 1;
    }

    {
        let mut stall = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut r = Reader::default();
        let result = reader_init(
            &mut r,
            &mut stall,
            Filter::Swap(Swap_Filter::Swap4),
            Direction::Decode,
            options_with(0, None),
        );
        assert_eq!(result, Ok(()));
        let mut buf = [0u8; 8];
        let first = reader_read(&mut r, &mut buf);
        assert_eq!(
            first,
            Err(Error::IO(io::Error::No_Progress)),
            "stalled source"
        );
        let second = reader_read(&mut r, &mut buf);
        assert_eq!(
            second,
            Err(Error::IO(io::Error::No_Progress)),
            "the error sticks"
        );
        reader_destroy(&mut r);
    }
    {
        let mut broken = Stall_Reader {
            calls: 0,
            err: Some(io::Error::Unknown),
        };
        let mut r = Reader::default();
        let result = reader_init(
            &mut r,
            &mut broken,
            Filter::Swap(Swap_Filter::Swap4),
            Direction::Decode,
            options_with(0, None),
        );
        assert_eq!(result, Ok(()));
        let mut buf = [0u8; 8];
        let first = reader_read(&mut r, &mut buf);
        assert_eq!(
            first,
            Err(Error::IO(io::Error::Unknown)),
            "source error passes through"
        );
        reader_destroy(&mut r);
        drop(r);
        assert_eq!(broken.calls, 1);
    }
    {
        let short = [0u8, 1, 2, 3, 4];
        let mut source = Trickle_Reader {
            data: &short,
            position: 0,
            chunk: 64,
            seekable: false,
        };
        let mut r = Reader::default();
        let result = reader_init(
            &mut r,
            &mut source,
            Filter::Swap(Swap_Filter::Swap4),
            Direction::Decode,
            options_with(0, None),
        );
        assert_eq!(result, Ok(()));
        let mut buf = [0u8; 8];
        assert_eq!(reader_read(&mut r, &mut buf[..0]), Ok(0), "empty read");
        assert_eq!(
            reader_read(&mut r, &mut buf),
            Ok(5),
            "short tail passes through"
        );
        assert_eq!(
            reader_read(&mut r, &mut buf),
            Err(Error::IO(io::Error::EOF)),
            "then EOF"
        );
        reader_destroy(&mut r);
    }
    {
        let mut failing = Append_Writer::new(10);
        let mut w = Writer::default();
        let result = writer_init(
            &mut w,
            &mut failing,
            Filter::Swap(Swap_Filter::Swap2),
            Direction::Encode,
            options_with(1, None),
        );
        assert_eq!(result, Ok(()));
        let write_result = writer_write(&mut w, &data);
        assert_eq!(write_result, Err(Error::IO(io::Error::Short_Write)));
        let finish_result = writer_finish(&mut w);
        assert_eq!(finish_result, Err(Error::IO(io::Error::Short_Write)));
        writer_destroy(&mut w);
    }
    return;
}

fn bcj2_stream_decode(
    streams: [&[u8]; 4],
    scratch: &[u8],
    out: &mut Vec<u8>,
    g: &mut Lcg,
) -> Result<(), Error> {
    let mut s0 = Trickle_Reader {
        data: streams[0],
        position: 0,
        chunk: 1 + (g.next() as usize) % 3000,
        seekable: false,
    };
    let mut s1 = Trickle_Reader {
        data: streams[1],
        position: 0,
        chunk: 1 + (g.next() as usize) % 3000,
        seekable: false,
    };
    let mut s2 = Trickle_Reader {
        data: streams[2],
        position: 0,
        chunk: 1 + (g.next() as usize) % 3000,
        seekable: false,
    };
    let mut s3 = Trickle_Reader {
        data: streams[3],
        position: 0,
        chunk: 1 + (g.next() as usize) % 3000,
        seekable: false,
    };
    let options = test_options(scratch, BCJ2_BUFFER_MIN, g);
    let mut r = Bcj2_Reader::default();
    let init_result = bcj2_reader_init(&mut r, &mut s0, &mut s1, &mut s2, &mut s3, options);
    match init_result {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut buf = [0u8; 3000];
    loop {
        let size = 1 + (g.next() as usize) % 3000;
        let result = bcj2_reader_read(&mut r, &mut buf[..size]);
        match result {
            Ok(n) => {
                let mut i: usize = 0;
                while i < n {
                    out.push(buf[i]);
                    i += 1;
                }
            }
            Err(err) => {
                bcj2_reader_destroy(&mut r);
                match err {
                    Error::IO(io_err) => {
                        if io_err == io::Error::EOF {
                            return Ok(());
                        }
                        return Err(err);
                    }
                    _ => return Err(err),
                }
            }
        }
    }
}

#[test]
fn filters_bcj2_stream_split() {
    let inputs = test_inputs();
    let mut g = Lcg { state: 0x61626364 };
    let scratch = vec![0u8; 4096];
    let edge: [u8; 12] = [0xE8, 0x10, 0, 0, 0, 0x0F, 0x85, 0x20, 0, 0, 0, 0xE9];
    let mut cases: Vec<Vec<u8>> = Vec::new();
    cases.push(inputs.mixed.clone());
    cases.push(inputs.calls.clone());
    let mut n: usize = 0;
    while n <= 12 {
        cases.push(edge[..n].to_vec());
        n += 1;
    }
    let mut ci: usize = 0;
    while ci < cases.len() {
        let input = &cases[ci];
        let mut ri: usize = 0;
        while ri < BCJ2_REFERENCES.len() {
            let r = &BCJ2_REFERENCES[ri];
            let mut want = Bcj2_Streams::default();
            let enc_result = bcj2_encode(&mut want, input, r.relat_limit, r.file_size);
            assert!(enc_result.is_ok(), "encode {:?}", enc_result);
            let wants: [&[u8]; 4] = [&want.main, &want.call, &want.jump, &want.rc];
            {
                let mut aw0 = Append_Writer::new(-1);
                let mut aw1 = Append_Writer::new(-1);
                let mut aw2 = Append_Writer::new(-1);
                let mut aw3 = Append_Writer::new(-1);
                let options = test_options(&scratch, BCJ2_BUFFER_MIN, &mut g);
                let mut bw = Bcj2_Writer::default();
                let init_result = bcj2_writer_init(
                    &mut bw,
                    &mut aw0,
                    &mut aw1,
                    &mut aw2,
                    &mut aw3,
                    r.relat_limit,
                    r.file_size,
                    options,
                );
                assert!(init_result.is_ok(), "writer init {:?}", init_result);
                let mut pos: usize = 0;
                while pos < input.len() {
                    let step = usize::min(input.len() - pos, 1 + (g.next() as usize) % 3000);
                    let result = bcj2_writer_write(&mut bw, &input[pos..pos + step]);
                    match result {
                        Ok(written) => assert_eq!(written, step, "writer write count"),
                        Err(err) => assert!(false, "writer write error {:?}", err),
                    }
                    pos += step;
                }
                let finish_result = bcj2_writer_finish(&mut bw);
                assert!(finish_result.is_ok(), "writer finish {:?}", finish_result);
                let closed = bcj2_writer_write(&mut bw, input);
                assert_eq!(
                    closed,
                    Err(Error::IO(io::Error::Closed)),
                    "writer after finish"
                );
                let stream_order: [Bcj2_Stream; 4] = [
                    Bcj2_Stream::Main,
                    Bcj2_Stream::Call,
                    Bcj2_Stream::Jump,
                    Bcj2_Stream::RC,
                ];
                let mut si: usize = 0;
                while si < 4 {
                    let idx = match stream_order[si] {
                        Bcj2_Stream::Main => 0,
                        Bcj2_Stream::Call => 1,
                        Bcj2_Stream::Jump => 2,
                        Bcj2_Stream::RC => 3,
                    };
                    assert_eq!(
                        bw.written[idx],
                        wants[idx].len() as i64,
                        "written count stream {}",
                        idx
                    );
                    si += 1;
                }
                bcj2_writer_destroy(&mut bw);
                drop(bw);
                assert!(
                    aw0.out == wants[0],
                    "stream 0 bytes: {} vs {}",
                    aw0.out.len(),
                    wants[0].len()
                );
                assert!(
                    aw1.out == wants[1],
                    "stream 1 bytes: {} vs {}",
                    aw1.out.len(),
                    wants[1].len()
                );
                assert!(
                    aw2.out == wants[2],
                    "stream 2 bytes: {} vs {}",
                    aw2.out.len(),
                    wants[2].len()
                );
                assert!(
                    aw3.out == wants[3],
                    "stream 3 bytes: {} vs {}",
                    aw3.out.len(),
                    wants[3].len()
                );
            }
            let mut got: Vec<u8> = Vec::new();
            let decode_result = bcj2_stream_decode(
                [&want.main, &want.call, &want.jump, &want.rc],
                &scratch,
                &mut got,
                &mut g,
            );
            assert!(
                decode_result.is_ok() && got == *input,
                "stream decode len {}: {:?}, {} bytes",
                input.len(),
                decode_result,
                got.len()
            );
            ri += 1;
        }
        ci += 1;
    }
    return;
}

struct Stream_Case {
    streams: [Vec<u8>; 4],
    err: Option<Error>,
}

#[test]
fn filters_bcj2_stream_corrupt() {
    let inputs = test_inputs();
    let mut g = Lcg { state: 0x71727374 };
    let scratch = vec![0u8; 4096];
    let mut streams = Bcj2_Streams::default();
    assert!(bcj2_encode(
        &mut streams,
        &inputs.calls[..4000],
        crate::common::BCJ2_RELAT_LIMIT_DEFAULT,
        -1
    )
    .is_ok());
    let originals: [&[u8]; 4] = [&streams.main, &streams.call, &streams.jump, &streams.rc];

    let mut extra1 = streams.call.clone();
    extra1.push(0);
    let mut extra2 = streams.jump.clone();
    extra2.push(0);
    let mut extra3 = streams.rc.clone();
    extra3.push(0);
    let bad_header: [u8; 5] = [1, 0, 0, 0, 0];
    let all_ones: [u8; 5] = [0, 0xFF, 0xFF, 0xFF, 0xFF];
    let corruption_error = Error::BCJ2(crate::common::BCJ2_Error::Corrupt_Data);
    let mut cases: Vec<Stream_Case> = Vec::new();
    cases.push(Stream_Case {
        streams: [
            streams.main.clone(),
            streams.call.clone(),
            streams.jump.clone(),
            streams.rc[..4].to_vec(),
        ],
        err: Some(Error::General(General_Error::Stream_Too_Short)),
    });
    cases.push(Stream_Case {
        streams: [
            streams.main.clone(),
            streams.call.clone(),
            streams.jump.clone(),
            bad_header.to_vec(),
        ],
        err: Some(corruption_error),
    });
    cases.push(Stream_Case {
        streams: [
            streams.main.clone(),
            streams.call.clone(),
            streams.jump.clone(),
            all_ones.to_vec(),
        ],
        err: Some(corruption_error),
    });
    cases.push(Stream_Case {
        streams: [
            streams.main.clone(),
            streams.call[..streams.call.len() - 1].to_vec(),
            streams.jump.clone(),
            streams.rc.clone(),
        ],
        err: Some(corruption_error),
    });
    cases.push(Stream_Case {
        streams: [
            streams.main.clone(),
            streams.call.clone(),
            streams.jump[..streams.jump.len() - 4].to_vec(),
            streams.rc.clone(),
        ],
        err: Some(corruption_error),
    });
    cases.push(Stream_Case {
        streams: [
            streams.main.clone(),
            extra1.clone(),
            streams.jump.clone(),
            streams.rc.clone(),
        ],
        err: Some(corruption_error),
    });
    cases.push(Stream_Case {
        streams: [
            streams.main.clone(),
            streams.call.clone(),
            extra2.clone(),
            streams.rc.clone(),
        ],
        err: Some(corruption_error),
    });
    cases.push(Stream_Case {
        streams: [
            streams.main.clone(),
            streams.call.clone(),
            streams.jump.clone(),
            extra3.clone(),
        ],
        err: Some(corruption_error),
    });
    cases.push(Stream_Case {
        streams: [
            streams.main.clone(),
            streams.call.clone(),
            streams.jump.clone(),
            streams.rc[..streams.rc.len() - 1].to_vec(),
        ],
        err: None,
    });

    let mut ci: usize = 0;
    while ci < cases.len() {
        let c = &cases[ci];
        let slices: [&[u8]; 4] = [&c.streams[0], &c.streams[1], &c.streams[2], &c.streams[3]];
        let want: Option<Error>;
        match c.err {
            Some(err) => {
                want = Some(err);
            }
            None => {
                let mut one_shot: Vec<u8> = Vec::new();
                let result = bcj2_decode_to_dynamic(
                    &mut one_shot,
                    slices[0],
                    slices[1],
                    slices[2],
                    slices[3],
                );
                match result {
                    Ok(()) => {
                        want = None;
                    }
                    Err(err) => {
                        want = Some(err);
                    }
                }
                assert!(want.is_some(), "case {}: one-shot accepts", ci);
            }
        }
        let mut got: Vec<u8> = Vec::new();
        let got_result = bcj2_stream_decode(slices, &scratch, &mut got, &mut g);
        match want {
            Some(want_err) => {
                assert_eq!(
                    got_result,
                    Err(want_err),
                    "case {}: want {:?}",
                    ci,
                    want_err
                );
            }
            None => {
                assert!(
                    got_result.is_ok(),
                    "case {}: streamed accepted {:?}",
                    ci,
                    got_result
                );
            }
        }
        ci += 1;
    }

    let mut round: usize = 0;
    while round < 200 {
        let mut mutated: [Vec<u8>; 4] = [
            streams.main.clone(),
            streams.call.clone(),
            streams.jump.clone(),
            streams.rc.clone(),
        ];
        let which = (g.next() % 4) as usize;
        if (g.next() % 4) == 0 {
            let len = (g.next() as usize) % (mutated[which].len() + 1);
            mutated[which].truncate(len);
        } else if mutated[which].len() > 0 {
            let idx = (g.next() as usize) % mutated[which].len();
            mutated[which][idx] ^= 1u8 << (g.next() % 8);
        }
        let slices: [&[u8]; 4] = [&mutated[0], &mutated[1], &mutated[2], &mutated[3]];
        let mut one_shot: Vec<u8> = Vec::new();
        let one_result =
            bcj2_decode_to_dynamic(&mut one_shot, slices[0], slices[1], slices[2], slices[3]);
        let want_error: Option<Error>;
        match one_result {
            Ok(()) => want_error = None,
            Err(err) => want_error = Some(err),
        }
        let mut got: Vec<u8> = Vec::new();
        let got_result = bcj2_stream_decode(slices, &scratch, &mut got, &mut g);
        match want_error {
            None => match got_result {
                Ok(()) => assert!(got == one_shot, "round {}: output differs", round),
                Err(err) => assert!(false, "round {}: one-shot ok, streamed {:?}", round, err),
            },
            Some(err) => {
                assert_eq!(
                    got_result,
                    Err(err),
                    "round {}: stream {}: one-shot {:?}",
                    round,
                    which,
                    err
                );
            }
        }
        round += 1;
    }
    let _ = originals;
    return;
}

#[test]
fn filters_bcj2_stream_options() {
    let small = vec![0u8; BCJ2_BUFFER_MIN - 1];
    {
        let mut aw0 = Append_Writer::new(-1);
        let mut aw1 = Append_Writer::new(-1);
        let mut aw2 = Append_Writer::new(-1);
        let mut aw3 = Append_Writer::new(-1);
        let mut bw = Bcj2_Writer::default();
        let result = bcj2_writer_init(
            &mut bw,
            &mut aw0,
            &mut aw1,
            &mut aw2,
            &mut aw3,
            BCJ2_RELAT_LIMIT_MAX + 1,
            -1,
            options_with(0, None),
        );
        assert_eq!(
            result,
            Err(Error::General(General_Error::Incompatible_Options))
        );
        bcj2_writer_destroy(&mut bw);
    }
    {
        let mut aw0 = Append_Writer::new(-1);
        let mut aw1 = Append_Writer::new(-1);
        let mut aw2 = Append_Writer::new(-1);
        let mut aw3 = Append_Writer::new(-1);
        let mut bw = Bcj2_Writer::default();
        let result = bcj2_writer_init(
            &mut bw,
            &mut aw0,
            &mut aw1,
            &mut aw2,
            &mut aw3,
            crate::common::BCJ2_RELAT_LIMIT_DEFAULT,
            -1,
            options_with(0, Some(small.clone())),
        );
        assert_eq!(
            result,
            Err(Error::General(General_Error::Incompatible_Options))
        );
        let write_result = bcj2_writer_write(&mut bw, &small);
        assert_eq!(
            write_result,
            Err(Error::General(General_Error::Incompatible_Options))
        );
        assert_eq!(
            bcj2_writer_finish(&mut bw),
            Err(Error::General(General_Error::Incompatible_Options))
        );
        bcj2_writer_destroy(&mut bw);
    }
    {
        let mut aw0 = Append_Writer::new(-1);
        let mut aw1 = Append_Writer::new(-1);
        let mut aw2 = Append_Writer::new(-1);
        let mut aw3 = Append_Writer::new(-1);
        let mut bw = Bcj2_Writer::default();
        let result = bcj2_writer_init(
            &mut bw,
            &mut aw0,
            &mut aw1,
            &mut aw2,
            &mut aw3,
            crate::common::BCJ2_RELAT_LIMIT_DEFAULT,
            -1,
            options_with(-1, None),
        );
        assert_eq!(
            result,
            Err(Error::General(General_Error::Incompatible_Options))
        );
        bcj2_writer_destroy(&mut bw);
    }
    {
        let mut aw0 = Append_Writer::new(-1);
        let mut aw1 = Append_Writer::new(-1);
        let mut aw2 = Append_Writer::new(-1);
        let mut aw3 = Append_Writer::new(-1);
        let mut bw = Bcj2_Writer::default();
        let result = bcj2_writer_init(
            &mut bw,
            &mut aw0,
            &mut aw1,
            &mut aw2,
            &mut aw3,
            crate::common::BCJ2_RELAT_LIMIT_DEFAULT,
            -1,
            Options {
                chunk_size: 1 << 20,
                max_memory: 1 << 10,
                ..options_with(0, None)
            },
        );
        assert_eq!(
            result,
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        );
        bcj2_writer_destroy(&mut bw);
    }
    {
        let mut aw0 = Append_Writer::new(-1);
        let mut aw1 = Append_Writer::new(-1);
        let mut aw2 = Append_Writer::new(-1);
        let mut aw3 = Append_Writer::new(-1);
        let mut bw = Bcj2_Writer::default();
        let result = bcj2_writer_init(
            &mut bw,
            &mut aw0,
            &mut aw1,
            &mut aw2,
            &mut aw3,
            crate::common::BCJ2_RELAT_LIMIT_DEFAULT,
            -1,
            options_with(isize::MAX, None),
        );
        assert_eq!(
            result,
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        );
        bcj2_writer_destroy(&mut bw);
    }
    {
        let mut aw0 = Append_Writer::new(-1);
        let mut aw1 = Append_Writer::new(-1);
        let mut aw2 = Append_Writer::new(-1);
        let mut failing = Append_Writer::new(3);
        let mut bw = Bcj2_Writer::default();
        let result = bcj2_writer_init(
            &mut bw,
            &mut aw0,
            &mut aw1,
            &mut aw2,
            &mut failing,
            crate::common::BCJ2_RELAT_LIMIT_DEFAULT,
            -1,
            options_with(0, None),
        );
        assert_eq!(result, Ok(()));
        let first = bcj2_writer_finish(&mut bw);
        assert_eq!(first, Err(Error::IO(io::Error::Short_Write)));
        let second = bcj2_writer_finish(&mut bw);
        assert_eq!(second, Err(Error::IO(io::Error::Short_Write)));
        bcj2_writer_destroy(&mut bw);
    }
    {
        let mut s0 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut s1 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut s2 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut s3 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut r = Bcj2_Reader::default();
        let result = bcj2_reader_init(
            &mut r,
            &mut s0,
            &mut s1,
            &mut s2,
            &mut s3,
            options_with(0, Some(small.clone())),
        );
        assert_eq!(
            result,
            Err(Error::General(General_Error::Incompatible_Options))
        );
        let mut buf = [0u8; 4];
        let read_result = bcj2_reader_read(&mut r, &mut buf);
        assert_eq!(
            read_result,
            Err(Error::General(General_Error::Incompatible_Options))
        );
        bcj2_reader_destroy(&mut r);
    }
    {
        let mut s0 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut s1 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut s2 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut s3 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut r = Bcj2_Reader::default();
        let result = bcj2_reader_init(
            &mut r,
            &mut s0,
            &mut s1,
            &mut s2,
            &mut s3,
            options_with(isize::MAX, None),
        );
        assert_eq!(
            result,
            Err(Error::General(General_Error::Memory_Limit_Exceeded))
        );
        bcj2_reader_destroy(&mut r);
    }
    {
        let mut stall0 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut stall1 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut stall2 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut stall3 = Stall_Reader {
            calls: 0,
            err: None,
        };
        let mut r = Bcj2_Reader::default();
        let result = bcj2_reader_init(
            &mut r,
            &mut stall0,
            &mut stall1,
            &mut stall2,
            &mut stall3,
            options_with(0, None),
        );
        assert_eq!(result, Ok(()));
        let mut buf = [0u8; 4];
        assert_eq!(
            bcj2_reader_read(&mut r, &mut buf[..0]),
            Ok(0),
            "empty read does nothing"
        );
        let read_result = bcj2_reader_read(&mut r, &mut buf);
        assert_eq!(
            read_result,
            Err(Error::IO(io::Error::No_Progress)),
            "stalled rc stream"
        );
        bcj2_reader_destroy(&mut r);
        drop(r);
        assert_eq!(stall3.calls, 101, "stall call count");
    }
    {
        let mut streams = Bcj2_Streams::default();
        assert!(bcj2_encode(
            &mut streams,
            &[],
            crate::common::BCJ2_RELAT_LIMIT_DEFAULT,
            -1
        )
        .is_ok());
        let mut s0 = Trickle_Reader {
            data: &streams.main,
            position: 0,
            chunk: 1,
            seekable: false,
        };
        let mut s1 = Trickle_Reader {
            data: &streams.call,
            position: 0,
            chunk: 1,
            seekable: false,
        };
        let mut s2 = Trickle_Reader {
            data: &streams.jump,
            position: 0,
            chunk: 1,
            seekable: false,
        };
        let mut s3 = Trickle_Reader {
            data: &streams.rc,
            position: 0,
            chunk: 1,
            seekable: false,
        };
        let mut r = Bcj2_Reader::default();
        let result = bcj2_reader_init(
            &mut r,
            &mut s0,
            &mut s1,
            &mut s2,
            &mut s3,
            options_with(0, None),
        );
        assert_eq!(result, Ok(()));
        let mut buf = [0u8; 4];
        assert_eq!(
            bcj2_reader_read(&mut r, &mut buf),
            Err(Error::IO(io::Error::EOF)),
            "empty streams decode to EOF"
        );
        assert_eq!(
            bcj2_reader_read(&mut r, &mut buf),
            Err(Error::IO(io::Error::EOF)),
            "EOF repeats"
        );
        bcj2_reader_destroy(&mut r);
    }
    let _ = DELTA_DISTANCE_MAX;
    return;
}
