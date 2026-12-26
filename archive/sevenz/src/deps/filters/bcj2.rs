//! The encoder splits x86 code into a main stream (all bytes with converted call/jump targets removed), a call stream, a jump stream and a range-coded flag stream. Both one-shot buffer functions and byte-stream reader/writer state machines are provided.

use crate::deps::filters::common::{
    get_be32, get_le32, put_be32, put_le32, Bcj2_Streams, Error, General_Error, Options,
    BCJ2_BUFFER_MIN, BCJ2_RELAT_LIMIT_MAX, BCJ2_SIDE_BUFFER_SIZE, FILTER_BUFFER_MIN,
    FILTER_CHUNK_SIZE,
};
use crate::deps::filters::io;

const BCJ2_TOP: u32 = 1 << 24;
const READ_STALLS_MAX: u32 = 100;
const BCJ2_PROB_BITS: u32 = 11;
const BCJ2_PROB_INIT: u16 = (1 << BCJ2_PROB_BITS) >> 1;
const BCJ2_MOVE_BITS: u32 = 5;

/// One of BCJ2's four streams, matching the field order of `Bcj2_Streams`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bcj2_Stream {
    /// The main stream.
    Main = 0,
    /// Converted `E8` call targets.
    Call = 1,
    /// Converted `E9`/`0F 8x` jump targets.
    Jump = 2,
    /// Range-coded conversion flags.
    RC = 3,
}

impl Bcj2_Stream {
    /// Converts a raw stream index, returning `None` outside 0..=3.
    pub fn from_u8(value: u8) -> Option<Bcj2_Stream> {
        match value {
            0 => return Some(Bcj2_Stream::Main),
            1 => return Some(Bcj2_Stream::Call),
            2 => return Some(Bcj2_Stream::Jump),
            3 => return Some(Bcj2_Stream::RC),
            _ => return None,
        }
    }
}

fn stream_index(stream: Bcj2_Stream) -> usize {
    match stream {
        Bcj2_Stream::Main => return 0,
        Bcj2_Stream::Call => return 1,
        Bcj2_Stream::Jump => return 2,
        Bcj2_Stream::RC => return 3,
    }
}

fn check_options(options: &Options) -> Result<(), Error> {
    if options.max_output_size < 0
        || options.max_memory < 0
        || options.chunk_size < 0
        || options.progress_interval < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    return Ok(());
}

fn chunk_size(options: &Options) -> usize {
    if options.chunk_size > 0 {
        return options.chunk_size as usize;
    }
    return FILTER_CHUNK_SIZE;
}

fn memory_limit(options: &Options) -> usize {
    if options.max_memory == 0 {
        return crate::deps::filters::common::COMPRESS_MEMORY_MAX;
    }
    return options.max_memory as usize;
}

/// Copies bytes from `src` starting at `start` into `dst` at `dst_off + (k - start)` and returns the index of the first byte that must be converted, or `src.len()` when the whole source is plain data.
fn bcj2_copy_scan(dst: &mut [u8], dst_off: usize, src: &[u8], start: usize, prev: u32) -> usize {
    let mut k = start;
    let mut p = prev;
    while k < src.len() {
        let c = src[k];
        let out_index = dst_off + (k - start);
        if out_index < dst.len() {
            dst[out_index] = c;
        }
        if (c & 0xFE) == 0xE8 || (p == 0x0F && (c & 0xF0) == 0x80) {
            return k;
        }
        p = c as u32;
        k += 1;
    }
    return k;
}

/// Decodes BCJ2's four streams into a caller-sized slice.
/// `output.len()` must equal `main.len() + call.len() + jump.len()`, otherwise `General_Error::Size_Mismatch` is returned.
pub fn bcj2_decode_to_slice(
    output: &mut [u8],
    main: &[u8],
    call: &[u8],
    jump: &[u8],
    rc: &[u8],
) -> Result<(), Error> {
    if output.len() < main.len() {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    let rest = output.len() - main.len();
    if call.len() > rest {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    if jump.len() != rest - call.len() {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    return bcj2_decode_streams(output, main, call, jump, rc);
}

pub(crate) fn check_output_lengths(
    main_len: usize,
    call_len: usize,
    jump_len: usize,
) -> Result<usize, Error> {
    if main_len > isize::MAX as usize {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    if call_len > isize::MAX as usize - main_len {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    if jump_len > isize::MAX as usize - main_len - call_len {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    return Ok(main_len + call_len + jump_len);
}

/// Decodes BCJ2's four streams into a dynamic array.
pub fn bcj2_decode_to_dynamic(
    output: &mut Vec<u8>,
    main: &[u8],
    call: &[u8],
    jump: &[u8],
    rc: &[u8],
) -> Result<(), Error> {
    let total = match check_output_lengths(main.len(), call.len(), jump.len()) {
        Ok(total) => total,
        Err(err) => return Err(err),
    };
    output.clear();
    output.resize(total, 0);
    let result = bcj2_decode_streams(&mut output[..], main, call, jump, rc);
    match result {
        Ok(()) => {
            return Ok(());
        }
        Err(err) => {
            output.clear();
            return Err(err);
        }
    }
}

fn bcj2_shift_low(
    low: &mut u64,
    cache: &mut u8,
    cache_size: &mut u64,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    let low32 = *low as u32;
    let high = (*low >> 32) as u8;
    if low32 < 0xFF00_0000 || high != 0 {
        let mut temp = *cache;
        loop {
            out.push(temp.wrapping_add(high));
            temp = 0xFF;
            *cache_size -= 1;
            if *cache_size == 0 {
                break;
            }
        }
        *cache = (low32 >> 24) as u8;
    }
    *cache_size += 1;
    *low = (low32 << 8) as u64;
    return Ok(());
}

/// Splits x86 code into BCJ2's four streams.
/// `relat_limit` is the largest relative target converted (up to `BCJ2_RELAT_LIMIT_MAX`); `file_size` bounds targets past the end of the file, or -1 when unknown. On error all four output streams are emptied.
pub fn bcj2_encode(
    streams: &mut Bcj2_Streams,
    input: &[u8],
    relat_limit: u32,
    file_size: i64,
) -> Result<(), Error> {
    if relat_limit > BCJ2_RELAT_LIMIT_MAX {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    streams.main.clear();
    streams.main.resize(input.len(), 0);
    streams.call.clear();
    streams.jump.clear();
    streams.rc.clear();
    streams.rc.reserve(input.len() / 64 + 16);
    let result = bcj2_encode_streams(streams, input, relat_limit, file_size);
    match result {
        Ok(()) => return Ok(()),
        Err(err) => {
            streams.main.clear();
            streams.call.clear();
            streams.jump.clear();
            streams.rc.clear();
            return Err(err);
        }
    }
}

fn bcj2_encode_streams(
    streams: &mut Bcj2_Streams,
    input: &[u8],
    relat_limit: u32,
    file_size: i64,
) -> Result<(), Error> {
    let mut probs: [u16; 2 + 256] = [BCJ2_PROB_INIT; 2 + 256];
    let mut low: u64 = 0;
    let mut range: u32 = 0xFFFF_FFFF;
    let mut cache: u8 = 0;
    let mut cache_size: u64 = 1;
    let size_limit: u64 = if file_size < 0 {
        u64::MAX
    } else {
        (file_size as u64).wrapping_sub(1)
    };

    let n = input.len();
    let mut ip: u64 = 0;
    let mut prev: u32 = 0;
    let mut i: usize = 0;
    let mut o: usize = 0;
    loop {
        if range < BCJ2_TOP {
            match bcj2_shift_low(&mut low, &mut cache, &mut cache_size, &mut streams.rc) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            range <<= 8;
        }
        let k;
        {
            let dst = &mut streams.main[..];
            k = bcj2_copy_scan(dst, o, input, i, prev);
        }
        o += k - i;
        ip = ip.wrapping_add((k - i) as u64);
        if k == n {
            break;
        }
        let marker = input[k] as u32;
        let before = if k == i { prev } else { input[k - 1] as u32 };
        prev = marker;
        o += 1;
        ip = ip.wrapping_add(1);
        i = k + 1;

        let mut convert = false;
        let mut relative: u32 = 0;
        if n - i >= 4 {
            relative = get_le32(input, i);
            let first: u64 = if (marker & 0xF0) == 0x80 { 1 } else { 0 };
            let target = ip as i64 + 4 + (relative as i32 as i64);
            let in_file = (target as u64) <= size_limit;
            let in_relative = relative.wrapping_add(relat_limit) >> 1 < relat_limit;
            if ip > first && in_file && in_relative {
                convert = true;
            }
        }

        let index: usize = if marker == 0xE8 {
            2 + before as usize
        } else if marker == 0xE9 {
            1
        } else {
            0
        };
        let ttt = probs[index] as u32;
        let bound = (range >> BCJ2_PROB_BITS) * ttt;
        if !convert {
            range = bound;
            probs[index] = (ttt + (((1u32 << BCJ2_PROB_BITS) - ttt) >> BCJ2_MOVE_BITS)) as u16;
            continue;
        }
        low = low.wrapping_add(bound as u64);
        range -= bound;
        probs[index] = (ttt - (ttt >> BCJ2_MOVE_BITS)) as u16;

        ip = ip.wrapping_add(4);
        let absolute = (ip as u32).wrapping_add(relative);
        if marker == 0xE8 {
            let mut bytes = [0u8; 4];
            bytes[0] = (absolute >> 24) as u8;
            bytes[1] = (absolute >> 16) as u8;
            bytes[2] = (absolute >> 8) as u8;
            bytes[3] = absolute as u8;
            let mut j: usize = 0;
            while j < 4 {
                streams.call.push(bytes[j]);
                j += 1;
            }
        } else {
            let mut bytes = [0u8; 4];
            bytes[0] = (absolute >> 24) as u8;
            bytes[1] = (absolute >> 16) as u8;
            bytes[2] = (absolute >> 8) as u8;
            bytes[3] = absolute as u8;
            let mut j: usize = 0;
            while j < 4 {
                streams.jump.push(bytes[j]);
                j += 1;
            }
        }
        i += 4;
        prev = relative >> 24;
    }
    let mut count: usize = 0;
    while count < 5 {
        match bcj2_shift_low(&mut low, &mut cache, &mut cache_size, &mut streams.rc) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        count += 1;
    }
    streams.main.truncate(o);
    return Ok(());
}

fn bcj2_decode_streams(
    output: &mut [u8],
    main: &[u8],
    call: &[u8],
    jump: &[u8],
    rc: &[u8],
) -> Result<(), Error> {
    if rc.len() < 5 {
        return Err(Error::General(General_Error::Stream_Too_Short));
    }
    if rc[0] != 0 {
        return Err(Error::BCJ2(
            crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
        ));
    }
    let mut code = get_be32(rc, 1);
    if code == 0xFFFF_FFFF {
        return Err(Error::BCJ2(
            crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
        ));
    }
    let mut range: u32 = 0xFFFF_FFFF;
    let mut r: usize = 5;
    let mut probs: [u16; 2 + 256] = [BCJ2_PROB_INIT; 2 + 256];
    let mut ip: u32 = 0;
    let mut prev: u32 = 0;
    let mut o: usize = 0;
    let mut m: usize = 0;
    let mut c: usize = 0;
    let mut j: usize = 0;
    loop {
        if range < BCJ2_TOP {
            if r == rc.len() {
                return Err(Error::General(General_Error::Stream_Too_Short));
            }
            range <<= 8;
            code = (code << 8) | (rc[r] as u32);
            r += 1;
        }
        let k = bcj2_copy_scan(output, o, main, m, prev);
        o += k - m;
        ip = ip.wrapping_add((k - m) as u32);
        if k == main.len() {
            break;
        }
        let marker = main[k] as u32;
        let before = if k == m { prev } else { main[k - 1] as u32 };
        prev = marker;
        o += 1;
        ip = ip.wrapping_add(1);
        m = k + 1;

        let index: usize = if marker == 0xE8 {
            2 + before as usize
        } else if marker == 0xE9 {
            1
        } else {
            0
        };
        let ttt = probs[index] as u32;
        let bound = (range >> BCJ2_PROB_BITS) * ttt;
        if code < bound {
            range = bound;
            probs[index] = (ttt + (((1u32 << BCJ2_PROB_BITS) - ttt) >> BCJ2_MOVE_BITS)) as u16;
            continue;
        }
        range -= bound;
        code -= bound;
        probs[index] = (ttt - (ttt >> BCJ2_MOVE_BITS)) as u16;

        let absolute: u32;
        if marker == 0xE8 {
            if call.len() < c + 4 {
                return Err(Error::BCJ2(
                    crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
                ));
            }
            absolute = get_be32(call, c);
            c += 4;
        } else {
            if jump.len() < j + 4 {
                return Err(Error::BCJ2(
                    crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
                ));
            }
            absolute = get_be32(jump, j);
            j += 4;
        }
        ip = ip.wrapping_add(4);
        let relative = absolute.wrapping_sub(ip);
        if o + 4 > output.len() {
            return Err(Error::BCJ2(
                crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
            ));
        }
        put_le32(output, o, relative);
        o += 4;
        prev = relative >> 24;
    }
    if o != output.len() || c != call.len() || j != jump.len() || r != rc.len() || code != 0 {
        return Err(Error::BCJ2(
            crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
        ));
    }
    return Ok(());
}

struct Bcj2_Input<'a> {
    reader: &'a mut dyn io::Reader,
    buffer: Vec<u8>,
    pos: usize,
    end: usize,
    eof: bool,
}

impl<'a> Bcj2_Input<'a> {
    fn fill(&mut self) -> Result<(), Error> {
        self.pos = 0;
        self.end = 0;
        let mut stalls: u32 = 0;
        while !self.eof {
            let result = self.reader.read(&mut self.buffer[..]);
            let got = result.0;
            match result.1 {
                Ok(()) => {
                    if got > 0 {
                        self.end = got;
                        return Ok(());
                    }
                    stalls += 1;
                    if stalls > READ_STALLS_MAX {
                        return Err(Error::IO(io::Error::No_Progress));
                    }
                }
                Err(err) => {
                    if err == io::Error::EOF {
                        self.end = got;
                        self.eof = true;
                        return Ok(());
                    }
                    return Err(Error::IO(err));
                }
            }
        }
        return Ok(());
    }

    fn read_byte(&mut self, short: Error) -> Result<u8, Error> {
        if self.pos == self.end {
            match self.fill() {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            if self.pos == self.end {
                return Err(short);
            }
        }
        let b = self.buffer[self.pos];
        self.pos += 1;
        return Ok(b);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bcj2_Step {
    Header,
    Normalize,
    Scan,
    Address,
    Output,
    Verify,
    Done,
}

/// Decodes BCJ2's four streams as they are read; set it up with `bcj2_reader_init`.
pub struct Bcj2_Reader<'a> {
    inputs: Vec<Bcj2_Input<'a>>,
    probs: [u16; 2 + 256],
    range_: u32,
    code: u32,
    ip: u32,
    prev: u32,
    marker: u32,
    pending: [u8; 4],
    pending_pos: usize,
    step: Bcj2_Step,
    /// The sticky error, if any.
    pub err: Option<Error>,
}

impl<'a> Default for Bcj2_Reader<'a> {
    fn default() -> Self {
        return Bcj2_Reader {
            inputs: Vec::new(),
            probs: [BCJ2_PROB_INIT; 2 + 256],
            range_: 0,
            code: 0,
            ip: 0,
            prev: 0,
            marker: 0,
            pending: [0; 4],
            pending_pos: 0,
            step: Bcj2_Step::Header,
            err: None,
        };
    }
}

/// Sets up a `Bcj2_Reader` decoding BCJ2's four streams as it reads them.
/// `options.chunk_size` sizes the main stream's buffer and `options.buffer` (at least `BCJ2_BUFFER_MIN` bytes) supplies the total storage size.
pub fn bcj2_reader_init<'a>(
    r: &mut Bcj2_Reader<'a>,
    main: &'a mut dyn io::Reader,
    call: &'a mut dyn io::Reader,
    jump: &'a mut dyn io::Reader,
    rc: &'a mut dyn io::Reader,
    options: Options,
) -> Result<(), Error> {
    r.inputs.clear();
    r.err = None;
    r.probs = [BCJ2_PROB_INIT; 2 + 256];
    r.range_ = 0;
    r.code = 0;
    r.ip = 0;
    r.prev = 0;
    r.marker = 0;
    r.pending = [0; 4];
    r.pending_pos = 0;
    r.step = Bcj2_Step::Header;

    match check_options(&options) {
        Ok(()) => {}
        Err(err) => {
            r.err = Some(err);
            return Err(err);
        }
    }
    let chunk = usize::max(chunk_size(&options), FILTER_BUFFER_MIN);
    let mut side = usize::min(BCJ2_SIDE_BUFFER_SIZE, usize::max(chunk / 8, 8));
    if chunk > isize::MAX as usize - 3 * side {
        let err = Error::General(General_Error::Memory_Limit_Exceeded);
        r.err = Some(err);
        return Err(err);
    }
    let main_size: usize;
    let side_size: usize;
    match options.buffer {
        Some(buffer) => {
            if buffer.len() < BCJ2_BUFFER_MIN {
                let err = Error::General(General_Error::Incompatible_Options);
                r.err = Some(err);
                return Err(err);
            }
            side = usize::min(BCJ2_SIDE_BUFFER_SIZE, buffer.len() / 8);
            main_size = buffer.len() - 3 * side;
            side_size = side;
        }
        None => {
            let total = chunk + 3 * side;
            if total > memory_limit(&options) {
                let err = Error::General(General_Error::Memory_Limit_Exceeded);
                r.err = Some(err);
                return Err(err);
            }
            main_size = chunk;
            side_size = side;
        }
    }
    r.inputs.push(Bcj2_Input {
        reader: main,
        buffer: vec![0; main_size],
        pos: 0,
        end: 0,
        eof: false,
    });
    r.inputs.push(Bcj2_Input {
        reader: call,
        buffer: vec![0; side_size],
        pos: 0,
        end: 0,
        eof: false,
    });
    r.inputs.push(Bcj2_Input {
        reader: jump,
        buffer: vec![0; side_size],
        pos: 0,
        end: 0,
        eof: false,
    });
    r.inputs.push(Bcj2_Input {
        reader: rc,
        buffer: vec![0; side_size],
        pos: 0,
        end: 0,
        eof: false,
    });
    return Ok(());
}

fn store_reader_error(r: &mut Bcj2_Reader, err: Error) {
    if r.err.is_none() {
        r.err = Some(err);
    }
    return;
}

fn bcj2_reader_header(r: &mut Bcj2_Reader) -> Result<(), Error> {
    let mut header = [0u8; 5];
    let mut i: usize = 0;
    while i < 5 {
        let b;
        {
            let input = &mut r.inputs[3];
            match input.read_byte(Error::General(General_Error::Stream_Too_Short)) {
                Ok(value) => b = value,
                Err(err) => return Err(err),
            }
        }
        header[i] = b;
        i += 1;
    }
    if header[0] != 0 {
        return Err(Error::BCJ2(
            crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
        ));
    }
    r.code = get_be32(&header, 1);
    if r.code == 0xFFFF_FFFF {
        return Err(Error::BCJ2(
            crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
        ));
    }
    r.range_ = 0xFFFF_FFFF;
    r.step = Bcj2_Step::Normalize;
    return Ok(());
}

fn bcj2_reader_normalize(r: &mut Bcj2_Reader) -> Result<(), Error> {
    if r.range_ < BCJ2_TOP {
        let b;
        {
            let input = &mut r.inputs[3];
            match input.read_byte(Error::General(General_Error::Stream_Too_Short)) {
                Ok(value) => b = value,
                Err(err) => return Err(err),
            }
        }
        r.range_ <<= 8;
        r.code = (r.code << 8) | (b as u32);
    }
    r.step = Bcj2_Step::Scan;
    return Ok(());
}

fn bcj2_reader_run(r: &mut Bcj2_Reader, dst: &mut [u8]) -> Result<usize, Error> {
    let mut n: usize = 0;
    while n < dst.len() {
        {
            let main = &mut r.inputs[0];
            if main.pos == main.end {
                match main.fill() {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                if main.pos == main.end {
                    r.step = Bcj2_Step::Verify;
                    return Ok(n);
                }
            }
        }
        let lim;
        let k;
        {
            let main = &mut r.inputs[0];
            lim = usize::min(main.end - main.pos, dst.len() - n);
            let src = &main.buffer[main.pos..main.pos + lim];
            k = bcj2_copy_scan(dst, n, src, 0, r.prev);
        }
        if k == lim {
            let main = &mut r.inputs[0];
            r.prev = main.buffer[main.pos + lim - 1] as u32;
            r.ip = r.ip.wrapping_add(lim as u32);
            main.pos += lim;
            n += lim;
            continue;
        }
        let marker;
        let before;
        {
            let main = &mut r.inputs[0];
            marker = main.buffer[main.pos + k] as u32;
            before = if k == 0 {
                r.prev
            } else {
                main.buffer[main.pos + k - 1] as u32
            };
            r.prev = marker;
            r.ip = r.ip.wrapping_add((k + 1) as u32);
            main.pos += k + 1;
            n += k + 1;
        }
        let index: usize = if marker == 0xE8 {
            2 + before as usize
        } else if marker == 0xE9 {
            1
        } else {
            0
        };
        let ttt = r.probs[index] as u32;
        let bound = (r.range_ >> BCJ2_PROB_BITS) * ttt;
        if r.code < bound {
            r.range_ = bound;
            r.probs[index] = (ttt + (((1u32 << BCJ2_PROB_BITS) - ttt) >> BCJ2_MOVE_BITS)) as u16;
        } else {
            r.range_ -= bound;
            r.code -= bound;
            r.probs[index] = (ttt - (ttt >> BCJ2_MOVE_BITS)) as u16;
            let side_index: usize = if marker == 0xE8 { 1 } else { 2 };
            let side = &mut r.inputs[side_index];
            if side.end - side.pos < 4 || dst.len() - n < 4 {
                r.marker = marker;
                r.step = Bcj2_Step::Address;
                return Ok(n);
            }
            let absolute = get_be32(&side.buffer, side.pos);
            side.pos += 4;
            r.ip = r.ip.wrapping_add(4);
            let relative = absolute.wrapping_sub(r.ip);
            put_le32(dst, n, relative);
            n += 4;
            r.prev = relative >> 24;
        }
        if r.range_ < BCJ2_TOP {
            let rc = &mut r.inputs[3];
            if rc.pos == rc.end {
                r.step = Bcj2_Step::Normalize;
                return Ok(n);
            }
            r.range_ <<= 8;
            r.code = (r.code << 8) | (rc.buffer[rc.pos] as u32);
            rc.pos += 1;
        }
    }
    return Ok(n);
}

fn bcj2_reader_address(r: &mut Bcj2_Reader) -> Result<(), Error> {
    let side_index: usize = if r.marker == 0xE8 { 1 } else { 2 };
    let mut bytes = [0u8; 4];
    let mut i: usize = 0;
    while i < 4 {
        let b;
        {
            let side = &mut r.inputs[side_index];
            match side.read_byte(Error::BCJ2(
                crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
            )) {
                Ok(value) => b = value,
                Err(err) => return Err(err),
            }
        }
        bytes[i] = b;
        i += 1;
    }
    r.ip = r.ip.wrapping_add(4);
    let relative = get_be32(&bytes, 0).wrapping_sub(r.ip);
    put_le32(&mut r.pending, 0, relative);
    r.pending_pos = 0;
    r.prev = relative >> 24;
    r.step = Bcj2_Step::Output;
    return Ok(());
}

fn bcj2_reader_verify(r: &mut Bcj2_Reader) -> Result<(), Error> {
    let streams: [Bcj2_Stream; 3] = [Bcj2_Stream::Call, Bcj2_Stream::Jump, Bcj2_Stream::RC];
    let mut index: usize = 0;
    while index < 3 {
        let input_index = stream_index(streams[index]);
        {
            let input = &mut r.inputs[input_index];
            if input.pos == input.end {
                match input.fill() {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            }
            if input.pos < input.end {
                return Err(Error::BCJ2(
                    crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
                ));
            }
        }
        index += 1;
    }
    if r.code != 0 {
        return Err(Error::BCJ2(
            crate::deps::filters::common::BCJ2_Error::Corrupt_Data,
        ));
    }
    r.step = Bcj2_Step::Done;
    return Ok(());
}

/// Reads decoded bytes into `p`.
/// At the end of the main stream the other three streams are checked to be used up. Returns `Err(IO(EOF))` once all data has been read, and any decoding error after the bytes before it have been returned.
pub fn bcj2_reader_read(r: &mut Bcj2_Reader, p: &mut [u8]) -> Result<usize, Error> {
    if let Some(err) = r.err {
        return Err(err);
    }
    let mut n: usize = 0;
    while n < p.len() && r.err.is_none() && r.step != Bcj2_Step::Done {
        match r.step {
            Bcj2_Step::Header => match bcj2_reader_header(r) {
                Ok(()) => {}
                Err(err) => {
                    store_reader_error(r, err);
                }
            },
            Bcj2_Step::Normalize => match bcj2_reader_normalize(r) {
                Ok(()) => {}
                Err(err) => {
                    store_reader_error(r, err);
                }
            },
            Bcj2_Step::Scan => match bcj2_reader_run(r, &mut p[n..]) {
                Ok(got) => {
                    n += got;
                }
                Err(err) => {
                    store_reader_error(r, err);
                }
            },
            Bcj2_Step::Address => match bcj2_reader_address(r) {
                Ok(()) => {}
                Err(err) => {
                    store_reader_error(r, err);
                }
            },
            Bcj2_Step::Output => {
                let avail = 4 - r.pending_pos;
                let want = p.len() - n;
                let copied = usize::min(avail, want);
                let mut i: usize = 0;
                while i < copied {
                    p[n + i] = r.pending[r.pending_pos + i];
                    i += 1;
                }
                r.pending_pos += copied;
                n += copied;
                if r.pending_pos == 4 {
                    r.step = Bcj2_Step::Normalize;
                }
            }
            Bcj2_Step::Verify => match bcj2_reader_verify(r) {
                Ok(()) => {}
                Err(err) => {
                    store_reader_error(r, err);
                }
            },
            Bcj2_Step::Done => {}
        }
    }
    if n > 0 {
        return Ok(n);
    }
    match r.err {
        Some(err) => return Err(err),
        None => {}
    }
    if p.len() > 0 && r.step == Bcj2_Step::Done {
        return Err(Error::IO(io::Error::EOF));
    }
    return Ok(0);
}

/// Frees a `Bcj2_Reader`'s decoder state; the input streams are left open.
pub fn bcj2_reader_destroy(r: &mut Bcj2_Reader) {
    r.inputs.clear();
    r.err = None;
    r.step = Bcj2_Step::Done;
    return;
}

/// Encodes written bytes into BCJ2's four output streams; set it up with `bcj2_writer_init`.
pub struct Bcj2_Writer<'a> {
    outputs: Vec<&'a mut dyn io::Writer>,
    /// Bytes written to each output stream so far, indexed by `Bcj2_Stream`.
    pub written: [i64; 4],
    input: Vec<u8>,
    buffers: [Vec<u8>; 4],
    filled: [usize; 4],
    pending: usize,
    probs: [u16; 2 + 256],
    low: u64,
    range_: u32,
    cache: u8,
    cache_size: u64,
    ip: u64,
    prev: u32,
    size_limit: u64,
    relat_limit: u32,
    scanning: bool,
    finished: bool,
    /// The sticky error, if any.
    pub err: Option<Error>,
}

fn new_empty_writer<'a>(err: Error) -> Bcj2_Writer<'a> {
    return Bcj2_Writer {
        outputs: Vec::new(),
        written: [0; 4],
        input: Vec::new(),
        buffers: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
        filled: [0; 4],
        pending: 0,
        probs: [BCJ2_PROB_INIT; 2 + 256],
        low: 0,
        range_: 0,
        cache: 0,
        cache_size: 0,
        ip: 0,
        prev: 0,
        size_limit: 0,
        relat_limit: 0,
        scanning: false,
        finished: false,
        err: Some(err),
    };
}

impl<'a> Default for Bcj2_Writer<'a> {
    fn default() -> Self {
        return new_empty_writer_without_error();
    }
}

fn new_empty_writer_without_error<'a>() -> Bcj2_Writer<'a> {
    return Bcj2_Writer {
        outputs: Vec::new(),
        written: [0; 4],
        input: Vec::new(),
        buffers: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
        filled: [0; 4],
        pending: 0,
        probs: [BCJ2_PROB_INIT; 2 + 256],
        low: 0,
        range_: 0,
        cache: 0,
        cache_size: 0,
        ip: 0,
        prev: 0,
        size_limit: 0,
        relat_limit: 0,
        scanning: false,
        finished: false,
        err: None,
    };
}

/// Sets up a `Bcj2_Writer` splitting what is written to it into BCJ2's four streams. Outputs are given in `main, call, jump, rc` order.
pub fn bcj2_writer_init<'a>(
    bw: &mut Bcj2_Writer<'a>,
    main: &'a mut dyn io::Writer,
    call: &'a mut dyn io::Writer,
    jump: &'a mut dyn io::Writer,
    rc: &'a mut dyn io::Writer,
    relat_limit: u32,
    file_size: i64,
    options: Options,
) -> Result<(), Error> {
    match check_options(&options) {
        Ok(()) => {}
        Err(err) => {
            *bw = new_empty_writer(err);
            return Err(err);
        }
    }
    if relat_limit > BCJ2_RELAT_LIMIT_MAX {
        let err = Error::General(General_Error::Incompatible_Options);
        *bw = new_empty_writer(err);
        return Err(err);
    }
    let chunk = usize::max(chunk_size(&options), FILTER_BUFFER_MIN);
    let mut side = usize::min(BCJ2_SIDE_BUFFER_SIZE, chunk);
    if chunk > (isize::MAX as usize - 3 * side) / 2 {
        let err = Error::General(General_Error::Memory_Limit_Exceeded);
        *bw = new_empty_writer(err);
        return Err(err);
    }
    let mut staging = chunk;
    let mut side_size = side;
    match options.buffer {
        Some(buffer) => {
            if buffer.len() < BCJ2_BUFFER_MIN {
                let err = Error::General(General_Error::Incompatible_Options);
                *bw = new_empty_writer(err);
                return Err(err);
            }
            side = usize::min(BCJ2_SIDE_BUFFER_SIZE, buffer.len() / 8);
            staging = (buffer.len() - 3 * side) / 2;
            side_size = side;
        }
        None => {
            let total = 2 * chunk + 3 * side;
            if total > memory_limit(&options) {
                let err = Error::General(General_Error::Memory_Limit_Exceeded);
                *bw = new_empty_writer(err);
                return Err(err);
            }
        }
    }
    let mut outputs: Vec<&'a mut dyn io::Writer> = Vec::new();
    outputs.push(main);
    outputs.push(call);
    outputs.push(jump);
    outputs.push(rc);
    let mut buffers: [Vec<u8>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    buffers[0] = vec![0; staging];
    buffers[1] = vec![0; side_size];
    buffers[2] = vec![0; side_size];
    buffers[3] = vec![0; side_size];
    let size_limit = if file_size < 0 {
        u64::MAX
    } else {
        (file_size as u64).wrapping_sub(1)
    };
    *bw = Bcj2_Writer {
        outputs,
        written: [0; 4],
        input: vec![0; staging],
        buffers,
        filled: [0; 4],
        pending: 0,
        probs: [BCJ2_PROB_INIT; 2 + 256],
        low: 0,
        range_: 0xFFFF_FFFF,
        cache: 0,
        cache_size: 1,
        ip: 0,
        prev: 0,
        size_limit,
        relat_limit,
        scanning: false,
        finished: false,
        err: None,
    };
    return Ok(());
}

fn bcj2_flush(bw: &mut Bcj2_Writer, stream: Bcj2_Stream) -> Result<(), Error> {
    let s = stream_index(stream);
    if bw.filled[s] == 0 {
        return Ok(());
    }
    let count = bw.filled[s];
    let result;
    {
        let slice = &bw.buffers[s][..count];
        result = io::write_full(bw.outputs[s], slice);
    }
    bw.written[s] += result.0 as i64;
    bw.filled[s] = 0;
    match result.1 {
        Ok(()) => return Ok(()),
        Err(err) => return Err(Error::IO(err)),
    }
}

fn bcj2_writer_shift_low(bw: &mut Bcj2_Writer) -> Result<(), Error> {
    let low32 = bw.low as u32;
    let high = (bw.low >> 32) as u8;
    if low32 < 0xFF00_0000 || high != 0 {
        let mut temp = bw.cache;
        loop {
            if bw.filled[3] == bw.buffers[3].len() {
                match bcj2_flush(bw, Bcj2_Stream::RC) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            }
            let idx = bw.filled[3];
            bw.buffers[3][idx] = temp.wrapping_add(high);
            bw.filled[3] += 1;
            temp = 0xFF;
            bw.cache_size -= 1;
            if bw.cache_size == 0 {
                break;
            }
        }
        bw.cache = (low32 >> 24) as u8;
    }
    bw.cache_size += 1;
    bw.low = (low32 << 8) as u64;
    return Ok(());
}

fn bcj2_writer_encode_run(
    bw: &mut Bcj2_Writer,
    data: &[u8],
    final_chunk: bool,
) -> Result<usize, Error> {
    let n = data.len();
    let mut i: usize = 0;
    loop {
        if !bw.scanning {
            if bw.range_ < BCJ2_TOP {
                match bcj2_writer_shift_low(bw) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                bw.range_ <<= 8;
            }
            bw.scanning = true;
        }
        let o = bw.filled[0];
        let k;
        {
            let main_buf = &mut bw.buffers[0][..];
            k = bcj2_copy_scan(main_buf, o, data, i, bw.prev);
        }
        if k == n || (!final_chunk && n - k <= 4) {
            let written = k - i;
            if written > 0 {
                bw.filled[0] += written;
                bw.ip = bw.ip.wrapping_add(written as u64);
                bw.prev = data[k - 1] as u32;
            }
            return Ok(k);
        }
        let marker = data[k] as u32;
        let before = if k == i { bw.prev } else { data[k - 1] as u32 };
        bw.prev = marker;
        let skipped = k - i + 1;
        bw.filled[0] += skipped;
        bw.ip = bw.ip.wrapping_add(skipped as u64);
        i = k + 1;
        bw.scanning = false;

        let mut convert = false;
        let mut relative: u32 = 0;
        if n - i >= 4 {
            relative = get_le32(data, i);
            let first: u64 = if (marker & 0xF0) == 0x80 { 1 } else { 0 };
            let target = bw.ip as i64 + 4 + (relative as i32 as i64);
            let in_file = (target as u64) <= bw.size_limit;
            let in_relative = relative.wrapping_add(bw.relat_limit) >> 1 < bw.relat_limit;
            if bw.ip > first && in_file && in_relative {
                convert = true;
            }
        }
        let index: usize = if marker == 0xE8 {
            2 + before as usize
        } else if marker == 0xE9 {
            1
        } else {
            0
        };
        let ttt = bw.probs[index] as u32;
        let bound = (bw.range_ >> BCJ2_PROB_BITS) * ttt;
        if !convert {
            bw.range_ = bound;
            bw.probs[index] = (ttt + (((1u32 << BCJ2_PROB_BITS) - ttt) >> BCJ2_MOVE_BITS)) as u16;
            continue;
        }
        bw.low = bw.low.wrapping_add(bound as u64);
        bw.range_ -= bound;
        bw.probs[index] = (ttt - (ttt >> BCJ2_MOVE_BITS)) as u16;

        bw.ip = bw.ip.wrapping_add(4);
        let absolute = (bw.ip as u32).wrapping_add(relative);
        let target_stream: usize = if marker == 0xE8 { 1 } else { 2 };
        if bw.buffers[target_stream].len() - bw.filled[target_stream] < 4 {
            let stream = if marker == 0xE8 {
                Bcj2_Stream::Call
            } else {
                Bcj2_Stream::Jump
            };
            match bcj2_flush(bw, stream) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        let at = bw.filled[target_stream];
        put_be32(&mut bw.buffers[target_stream], at, absolute);
        bw.filled[target_stream] += 4;
        i += 4;
        bw.prev = relative >> 24;
    }
}

fn bcj2_encode_chunk(bw: &mut Bcj2_Writer, final_chunk: bool) -> Result<(), Error> {
    let data_len = bw.pending;
    let mut data = vec![0u8; data_len];
    let mut k = 0;
    while k < data_len {
        data[k] = bw.input[k];
        k += 1;
    }
    let used = match bcj2_writer_encode_run(bw, &data[..], final_chunk) {
        Ok(used) => used,
        Err(err) => return Err(err),
    };
    match bcj2_flush(bw, Bcj2_Stream::Main) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let remain = data_len - used;
    let mut j = 0;
    while j < remain {
        bw.input[j] = data[used + j];
        j += 1;
    }
    bw.pending = remain;
    return Ok(());
}

/// Encodes `p`, writing to the four outputs as their buffers fill.
pub fn bcj2_writer_write(bw: &mut Bcj2_Writer, p: &[u8]) -> Result<usize, Error> {
    if let Some(err) = bw.err {
        return Err(err);
    }
    if bw.finished {
        return Err(Error::IO(io::Error::Closed));
    }
    let mut n: usize = 0;
    let mut saved_error: Option<Error> = None;
    while n < p.len() {
        let room = bw.input.len() - bw.pending;
        let take = usize::min(room, p.len() - n);
        let mut j: usize = 0;
        while j < take {
            bw.input[bw.pending + j] = p[n + j];
            j += 1;
        }
        bw.pending += take;
        n += take;
        if bw.pending < bw.input.len() {
            break;
        }
        match bcj2_encode_chunk(bw, false) {
            Ok(()) => {}
            Err(err) => {
                saved_error = Some(err);
                break;
            }
        }
    }
    match saved_error {
        Some(err) => {
            bw.err = Some(err);
            return Err(err);
        }
        None => return Ok(n),
    }
}

/// Encodes what is still buffered, ends the rc stream and flushes all four outputs. Later calls do nothing.
pub fn bcj2_writer_finish(bw: &mut Bcj2_Writer) -> Result<(), Error> {
    if let Some(err) = bw.err {
        return Err(err);
    }
    if bw.finished {
        return Ok(());
    }
    let result = bcj2_writer_finish_impl(bw);
    match result {
        Ok(()) => {
            bw.finished = true;
            return Ok(());
        }
        Err(err) => {
            bw.err = Some(err);
            return Err(err);
        }
    }
}

fn bcj2_writer_finish_impl(bw: &mut Bcj2_Writer) -> Result<(), Error> {
    match bcj2_encode_chunk(bw, true) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut i: usize = 0;
    while i < 5 {
        match bcj2_writer_shift_low(bw) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        i += 1;
    }
    let streams: [Bcj2_Stream; 4] = [
        Bcj2_Stream::Main,
        Bcj2_Stream::Call,
        Bcj2_Stream::Jump,
        Bcj2_Stream::RC,
    ];
    let mut s: usize = 0;
    while s < 4 {
        match bcj2_flush(bw, streams[s]) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        s += 1;
    }
    return Ok(());
}

/// Frees a `Bcj2_Writer`'s buffers; call `bcj2_writer_finish` first.
pub fn bcj2_writer_destroy(bw: &mut Bcj2_Writer) {
    bw.outputs.clear();
    bw.input.clear();
    let mut i: usize = 0;
    while i < 4 {
        bw.buffers[i].clear();
        bw.filled[i] = 0;
        i += 1;
    }
    bw.pending = 0;
    bw.err = None;
    bw.finished = false;
    return;
}
