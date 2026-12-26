//! Streaming wrappers for the reversible filters: `Reader` runs a filter over bytes pulled from another reader and `Writer` runs a filter over bytes written to it before forwarding them.

use crate::deps::filters::branch::{branch_decode, branch_encode, branch_init};
use crate::deps::filters::common::{
    memory_limit, Branch_State, Delta_State, Direction, Error, Filter, General_Error, Options,
    Swap_Filter, FILTER_BUFFER_MIN, FILTER_CHUNK_SIZE, READ_STALLS_MAX,
};
use crate::deps::filters::delta::{delta_decode, delta_encode, delta_init};
use crate::deps::filters::io;
use crate::deps::filters::swap::{swap2, swap4};

const CONVERTER_NONE: u8 = 0;
const CONVERTER_BRANCH: u8 = 1;
const CONVERTER_DELTA: u8 = 2;
const CONVERTER_SWAP2: u8 = 3;
const CONVERTER_SWAP4: u8 = 4;

struct Converter {
    kind: u8,
    direction: Direction,
    branch: Branch_State,
    delta: Delta_State,
}

impl Converter {
    fn empty() -> Converter {
        return Converter {
            kind: CONVERTER_NONE,
            direction: Direction::Decode,
            branch: Branch_State::default(),
            delta: Delta_State::default(),
        };
    }
}

fn chunk_size(options: &Options) -> usize {
    if options.chunk_size > 0 {
        return options.chunk_size as usize;
    }
    return FILTER_CHUNK_SIZE;
}

fn stream_buffer(options: &mut Options, minimum: usize, size: usize) -> Result<Vec<u8>, Error> {
    if options.max_output_size < 0
        || options.max_memory < 0
        || options.chunk_size < 0
        || options.progress_interval < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let mut supplied: Option<Vec<u8>> = None;
    {
        let slot = &mut options.buffer;
        let taken = core::mem::replace(slot, None);
        match taken {
            Some(buffer) => supplied = Some(buffer),
            None => {}
        }
    }
    match supplied {
        Some(buffer) => {
            if buffer.len() < minimum {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            return Ok(buffer);
        }
        None => {
            if size > memory_limit(options) {
                return Err(Error::General(General_Error::Memory_Limit_Exceeded));
            }
            return Ok(vec![0; size]);
        }
    }
}

fn converter_init(filter: Filter, direction: Direction) -> Result<Converter, Error> {
    let mut converter = Converter::empty();
    converter.direction = direction;
    match filter {
        Filter::Branch(branch) => {
            let mut state = Branch_State::default();
            if !branch_init(&mut state, branch.arch, branch.start_offset) {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            converter.branch = state;
            converter.kind = CONVERTER_BRANCH;
        }
        Filter::Delta(delta) => {
            let mut state = Delta_State::default();
            if !delta_init(&mut state, delta.distance) {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            converter.delta = state;
            converter.kind = CONVERTER_DELTA;
        }
        Filter::Swap(swap) => match swap {
            Swap_Filter::Swap2 => {
                converter.kind = CONVERTER_SWAP2;
            }
            Swap_Filter::Swap4 => {
                converter.kind = CONVERTER_SWAP4;
            }
        },
    }
    return Ok(converter);
}

fn convert(converter: &mut Converter, data: &mut [u8]) -> usize {
    match converter.kind {
        CONVERTER_BRANCH => {
            if converter.direction == Direction::Encode {
                return branch_encode(&mut converter.branch, data);
            }
            return branch_decode(&mut converter.branch, data);
        }
        CONVERTER_DELTA => {
            if converter.direction == Direction::Encode {
                delta_encode(&mut converter.delta, data);
            } else {
                delta_decode(&mut converter.delta, data);
            }
            return data.len();
        }
        CONVERTER_SWAP2 => {
            return swap2(data);
        }
        CONVERTER_SWAP4 => {
            return swap4(data);
        }
        CONVERTER_NONE => {
            return 0;
        }
        _ => {
            return 0;
        }
    }
}

/// Runs a `Filter` over what it reads from another reader; set it up with `reader_init`.
pub struct Reader<'a> {
    source: Option<&'a mut dyn io::Reader>,
    converter: Converter,
    buffer: Vec<u8>,
    start: usize,
    ready: usize,
    end: usize,
    eof: bool,
    /// The sticky error, if any.
    pub err: Option<Error>,
}

impl<'a> Default for Reader<'a> {
    fn default() -> Self {
        return Reader {
            source: None,
            converter: Converter::empty(),
            buffer: Vec::new(),
            start: 0,
            ready: 0,
            end: 0,
            eof: false,
            err: None,
        };
    }
}

impl<'a> Reader<'a> {
    fn empty(source: &'a mut dyn io::Reader) -> Reader<'a> {
        return Reader {
            source: Some(source),
            converter: Converter::empty(),
            buffer: Vec::new(),
            start: 0,
            ready: 0,
            end: 0,
            eof: false,
            err: None,
        };
    }
}

/// Sets up a `Reader` that runs `filter` over what it reads from `source`.
pub fn reader_init<'a>(
    r: &mut Reader<'a>,
    source: &'a mut dyn io::Reader,
    filter: Filter,
    direction: Direction,
    options: Options,
) -> Result<(), Error> {
    let mut built = Reader::empty(source);
    let converter = match converter_init(filter, direction) {
        Ok(converter) => converter,
        Err(err) => {
            built.err = Some(err);
            *r = built;
            return Err(err);
        }
    };
    let size = usize::max(chunk_size(&options), FILTER_BUFFER_MIN);
    let mut opts = options;
    let buffer = match stream_buffer(&mut opts, FILTER_BUFFER_MIN, size) {
        Ok(buffer) => buffer,
        Err(err) => {
            built.err = Some(err);
            *r = built;
            return Err(err);
        }
    };
    built.converter = converter;
    built.buffer = buffer;
    *r = built;
    return Ok(());
}

fn reader_fill(r: &mut Reader) -> Result<(), Error> {
    if r.ready > 0 {
        let remaining = r.end - r.ready;
        let mut i: usize = 0;
        while i < remaining {
            r.buffer[i] = r.buffer[r.ready + i];
            i += 1;
        }
        r.end = remaining;
        r.start = 0;
        r.ready = 0;
    }
    let mut stalls: u32 = 0;
    while !r.eof && r.end < r.buffer.len() {
        let got;
        let status;
        {
            let buffer = &mut r.buffer[r.end..];
            let result = match r.source.as_mut() {
                Some(source) => source.read(buffer),
                None => (0, Err(io::Error::Unsupported)),
            };
            got = result.0;
            status = result.1;
        }
        r.end += got;
        match status {
            Ok(()) => {
                if got > 0 {
                    stalls = 0;
                    continue;
                }
                stalls += 1;
                if stalls > READ_STALLS_MAX {
                    return Err(Error::IO(io::Error::No_Progress));
                }
            }
            Err(err) => {
                if err == io::Error::EOF {
                    r.eof = true;
                    break;
                }
                return Err(Error::IO(err));
            }
        }
    }
    r.ready = convert(&mut r.converter, &mut r.buffer[..r.end]);
    if r.eof {
        r.ready = r.end;
    }
    return Ok(());
}

/// Reads filtered bytes into `p`.
/// Returns `Err(IO(EOF))` at the end of input; errors stick in `r.err`.
pub fn reader_read(r: &mut Reader, p: &mut [u8]) -> Result<usize, Error> {
    let mut n: usize = 0;
    while n < p.len() {
        if r.start < r.ready {
            let avail = r.ready - r.start;
            let copied = usize::min(avail, p.len() - n);
            let mut i: usize = 0;
            while i < copied {
                p[n + i] = r.buffer[r.start + i];
                i += 1;
            }
            r.start += copied;
            n += copied;
            continue;
        }
        if r.err.is_some() || (r.eof && r.ready == r.end) {
            break;
        }
        match reader_fill(r) {
            Ok(()) => {}
            Err(err) => {
                r.err = Some(err);
            }
        }
    }
    if n > 0 {
        return Ok(n);
    }
    match r.err {
        Some(err) => return Err(err),
        None => {}
    }
    if p.len() > 0 && r.eof && r.ready == r.end {
        return Err(Error::IO(io::Error::EOF));
    }
    return Ok(0);
}

/// Frees a `Reader`'s buffer; the source is left open.
pub fn reader_destroy(r: &mut Reader) {
    r.buffer.clear();
    r.start = 0;
    r.ready = 0;
    r.end = 0;
    return;
}

/// Runs a `Filter` over what is written to it and forwards the result; set it up with `writer_init`.
pub struct Writer<'a> {
    w: Option<&'a mut dyn io::Writer>,
    converter: Converter,
    buffer: Vec<u8>,
    pending: usize,
    finished: bool,
    /// The sticky error, if any.
    pub err: Option<Error>,
}

impl<'a> Default for Writer<'a> {
    fn default() -> Self {
        return Writer {
            w: None,
            converter: Converter::empty(),
            buffer: Vec::new(),
            pending: 0,
            finished: false,
            err: None,
        };
    }
}

impl<'a> Writer<'a> {
    fn empty(w: &'a mut dyn io::Writer) -> Writer<'a> {
        return Writer {
            w: Some(w),
            converter: Converter::empty(),
            buffer: Vec::new(),
            pending: 0,
            finished: false,
            err: None,
        };
    }
}

/// Sets up a `Writer` that runs `filter` over what is written to it and forwards the result to `w`.
pub fn writer_init<'a>(
    fw: &mut Writer<'a>,
    w: &'a mut dyn io::Writer,
    filter: Filter,
    direction: Direction,
    options: Options,
) -> Result<(), Error> {
    let mut built = Writer::empty(w);
    let converter = match converter_init(filter, direction) {
        Ok(converter) => converter,
        Err(err) => {
            built.err = Some(err);
            *fw = built;
            return Err(err);
        }
    };
    let size = usize::max(chunk_size(&options), FILTER_BUFFER_MIN);
    let mut opts = options;
    let buffer = match stream_buffer(&mut opts, FILTER_BUFFER_MIN, size) {
        Ok(buffer) => buffer,
        Err(err) => {
            built.err = Some(err);
            *fw = built;
            return Err(err);
        }
    };
    built.converter = converter;
    built.buffer = buffer;
    *fw = built;
    return Ok(());
}

/// Filters `p` and forwards the result whenever the internal buffer fills.
pub fn writer_write(fw: &mut Writer, p: &[u8]) -> Result<usize, Error> {
    if let Some(err) = fw.err {
        return Err(err);
    }
    if fw.finished {
        return Err(Error::IO(io::Error::Closed));
    }
    let mut n: usize = 0;
    while n < p.len() {
        let room = fw.buffer.len() - fw.pending;
        let copied = usize::min(room, p.len() - n);
        let mut i: usize = 0;
        while i < copied {
            fw.buffer[fw.pending + i] = p[n + i];
            i += 1;
        }
        fw.pending += copied;
        n += copied;
        if fw.pending < fw.buffer.len() {
            break;
        }
        let done = convert(&mut fw.converter, &mut fw.buffer);
        let result = match fw.w.as_mut() {
            Some(w) => io::write_full(*w, &fw.buffer[..done]),
            None => (0, Err(io::Error::Unsupported)),
        };
        match result.1 {
            Ok(()) => {}
            Err(err) => {
                let error = Error::IO(err);
                fw.err = Some(error);
                return Err(error);
            }
        }
        let remaining = fw.buffer.len() - done;
        let mut k: usize = 0;
        while k < remaining {
            fw.buffer[k] = fw.buffer[done + k];
            k += 1;
        }
        fw.pending = remaining;
    }
    return Ok(n);
}

/// Filters and writes what is still buffered; later calls do nothing.
pub fn writer_finish(fw: &mut Writer) -> Result<(), Error> {
    if let Some(err) = fw.err {
        return Err(err);
    }
    if fw.finished {
        return Ok(());
    }
    let pending = fw.pending;
    let _ = convert(&mut fw.converter, &mut fw.buffer[..pending]);
    let result = match fw.w.as_mut() {
        Some(w) => io::write_full(*w, &fw.buffer[..pending]),
        None => (0, Err(io::Error::Unsupported)),
    };
    match result.1 {
        Ok(()) => {}
        Err(err) => {
            let error = Error::IO(err);
            fw.err = Some(error);
            return Err(error);
        }
    }
    fw.pending = 0;
    fw.finished = true;
    return Ok(());
}

/// Frees a `Writer`'s buffer without writing what it holds; call `writer_finish` first.
pub fn writer_destroy(fw: &mut Writer) {
    fw.buffer.clear();
    fw.pending = 0;
    return;
}
