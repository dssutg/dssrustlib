//! Streaming Shrink, Reduce and Implode decoders: a `Reader` that produces decompressed chunks on demand, plus `*_to_writer` helpers that drain a reader into an `io::Writer`.

use crate::pkzip_legacy_codec::common::{
    check_options, declared_size, memory_limit, report_to_sink, Context, Error, General_Error,
    Implode_Options, Options, PKZIP_Legacy_Error, Progress_Sink, CONTEXT_WINDOW_SIZE,
    IMPLODE_DISTANCE_BITS_MAX, IMPLODE_DISTANCE_SYMBOLS, IMPLODE_EXTRA_LENGTH,
    IMPLODE_LENGTH_SYMBOLS, IMPLODE_LITERAL_SYMBOLS, READER_HISTORY, READER_STEP_MAX,
    READER_WINDOW_SIZE, REDUCE_DLE, REDUCE_MIN_MATCH, SHRINK_CONTROL_CODE, SHRINK_FIRST_FREE_CODE,
    SHRINK_MIN_CODE_SIZE, SHRINK_TABLE_SIZE,
};
use crate::pkzip_legacy_codec::expand::{
    expand_read_followers, expand_symbol, Expand, Expand_State,
};
use crate::pkzip_legacy_codec::explode::{explode_decode, explode_read_tree, Implode_Tree};
use crate::pkzip_legacy_codec::io;
use crate::pkzip_legacy_codec::unshrink::{
    unshrink_add, unshrink_init, unshrink_next_free, unshrink_read_code, Unshrink,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reader_Method {
    Shrink,
    Reduce,
    Implode,
}

/// A streaming Shrink, Reduce or Implode decoder; set up by `reader_init_unshrink`, `reader_init_expand` or `reader_init_explode`.
pub struct Reader<'ctx, 'src, 'p> {
    ctx: Option<&'ctx mut Context<'src>>,
    progress: Option<&'p mut dyn Progress_Sink>,
    method: Reader_Method,
    window: Vec<u8>,
    start: usize,
    ready: usize,
    produced: i64,
    size: i64,
    total_in: i64,
    done: bool,
    started: bool,
    /// The sticky error, if any.
    pub err: Option<Error>,
    base: i64,
    pulled: i64,

    shrink: Option<Box<Unshrink>>,
    code_size: u64,
    next_free: usize,
    previous: usize,
    first_byte: u8,

    expand: Option<Box<Expand>>,
    state: Expand_State,
    length_bits: u32,
    length_max: usize,
    distance_mask: usize,
    last: usize,
    v: usize,
    length: usize,

    trees: Option<Box<[Implode_Tree; 3]>>,
    literal_tree: bool,
    distance_bits: u64,
    min_match: usize,
}

impl<'ctx, 'src, 'p> Default for Reader<'ctx, 'src, 'p> {
    fn default() -> Self {
        return Reader {
            ctx: None,
            progress: None,
            method: Reader_Method::Shrink,
            window: Vec::new(),
            start: 0,
            ready: 0,
            produced: 0,
            size: -1,
            total_in: -1,
            done: false,
            started: false,
            err: None,
            base: 0,
            pulled: 0,
            shrink: None,
            code_size: SHRINK_MIN_CODE_SIZE,
            next_free: SHRINK_FIRST_FREE_CODE,
            previous: 0,
            first_byte: 0,
            expand: None,
            state: Expand_State::Literal,
            length_bits: 0,
            length_max: 0,
            distance_mask: 0,
            last: 0,
            v: 0,
            length: 0,
            trees: None,
            literal_tree: false,
            distance_bits: 0,
            min_match: 0,
        };
    }
}

fn empty_implode_options() -> Implode_Options {
    return Implode_Options(0);
}

/// Decompresses Shrink (zip method 1) to `w`, a chunk at a time.
pub fn unshrink_to_writer(
    w: &mut dyn io::Writer,
    z: &mut Context,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let mut r = Reader::default();
    match reader_begin(
        &mut r,
        z,
        Reader_Method::Shrink,
        0,
        empty_implode_options(),
        expected_output_size,
        options,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let result = reader_drain(&mut r, w);
    reader_destroy(&mut r);
    return result;
}

/// Decompresses Reduce (zip methods 2 to 5) to `w`, a chunk at a time.
pub fn expand_to_writer(
    w: &mut dyn io::Writer,
    z: &mut Context,
    factor: isize,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let mut r = Reader::default();
    match reader_begin(
        &mut r,
        z,
        Reader_Method::Reduce,
        factor,
        empty_implode_options(),
        expected_output_size,
        options,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let result = reader_drain(&mut r, w);
    reader_destroy(&mut r);
    return result;
}

/// Decompresses Implode (zip method 6) to `w`, a chunk at a time.
pub fn explode_to_writer(
    w: &mut dyn io::Writer,
    z: &mut Context,
    implode_options: Implode_Options,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let mut r = Reader::default();
    match reader_begin(
        &mut r,
        z,
        Reader_Method::Implode,
        0,
        implode_options,
        expected_output_size,
        options,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let result = reader_drain(&mut r, w);
    reader_destroy(&mut r);
    return result;
}

/// Sets up a `Reader` that decompresses Shrink as it is read.
pub fn reader_init_unshrink<'ctx, 'src, 'p>(
    r: &mut Reader<'ctx, 'src, 'p>,
    z: &'ctx mut Context<'src>,
    expected_output_size: isize,
    options: Options<'p>,
) -> Result<(), Error> {
    let result = reader_begin(
        r,
        z,
        Reader_Method::Shrink,
        0,
        empty_implode_options(),
        expected_output_size,
        options,
    );
    match result {
        Ok(()) => {}
        Err(err) => {
            r.err = Some(err);
            return Err(err);
        }
    }
    return Ok(());
}

/// Sets up a `Reader` that decompresses Reduce as it is read.
pub fn reader_init_expand<'ctx, 'src, 'p>(
    r: &mut Reader<'ctx, 'src, 'p>,
    z: &'ctx mut Context<'src>,
    factor: isize,
    expected_output_size: isize,
    options: Options<'p>,
) -> Result<(), Error> {
    let result = reader_begin(
        r,
        z,
        Reader_Method::Reduce,
        factor,
        empty_implode_options(),
        expected_output_size,
        options,
    );
    match result {
        Ok(()) => {}
        Err(err) => {
            r.err = Some(err);
            return Err(err);
        }
    }
    return Ok(());
}

/// Sets up a `Reader` that decompresses Implode as it is read.
pub fn reader_init_explode<'ctx, 'src, 'p>(
    r: &mut Reader<'ctx, 'src, 'p>,
    z: &'ctx mut Context<'src>,
    implode_options: Implode_Options,
    expected_output_size: isize,
    options: Options<'p>,
) -> Result<(), Error> {
    let result = reader_begin(
        r,
        z,
        Reader_Method::Implode,
        0,
        implode_options,
        expected_output_size,
        options,
    );
    match result {
        Ok(()) => {}
        Err(err) => {
            r.err = Some(err);
            return Err(err);
        }
    }
    return Ok(());
}

fn reset_reader(r: &mut Reader) {
    r.ctx = None;
    r.progress = None;
    r.method = Reader_Method::Shrink;
    r.window.clear();
    r.start = 0;
    r.ready = 0;
    r.produced = 0;
    r.size = -1;
    r.total_in = -1;
    r.done = false;
    r.started = false;
    r.err = None;
    r.base = 0;
    r.pulled = 0;
    r.shrink = None;
    r.code_size = SHRINK_MIN_CODE_SIZE;
    r.next_free = SHRINK_FIRST_FREE_CODE;
    r.previous = 0;
    r.first_byte = 0;
    r.expand = None;
    r.state = Expand_State::Literal;
    r.length_bits = 0;
    r.length_max = 0;
    r.distance_mask = 0;
    r.last = 0;
    r.v = 0;
    r.length = 0;
    r.trees = None;
    r.literal_tree = false;
    r.distance_bits = 0;
    r.min_match = 0;
    return;
}

fn reader_begin<'ctx, 'src, 'p>(
    r: &mut Reader<'ctx, 'src, 'p>,
    z: &'ctx mut Context<'src>,
    method: Reader_Method,
    factor: isize,
    implode_options: Implode_Options,
    expected_output_size: isize,
    options: Options<'p>,
) -> Result<(), Error> {
    reset_reader(r);
    r.ctx = Some(z);
    r.method = method;
    match check_options(&options) {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(r);
            return Err(err);
        }
    }
    if method == Reader_Method::Reduce && (factor < 1 || factor > 4) {
        let err = Error::General(General_Error::Incompatible_Options);
        reader_destroy(r);
        return Err(err);
    }
    let size = declared_size(expected_output_size);
    if size < 0 {
        let err = Error::General(General_Error::Incompatible_Options);
        reader_destroy(r);
        return Err(err);
    }
    if options.max_output_size > 0 && size > options.max_output_size {
        let err = Error::General(General_Error::Output_Too_Short);
        reader_destroy(r);
        return Err(err);
    }
    r.size = size as i64;
    let memory_cap = memory_limit(&options);
    let mut opt_buffer = options.buffer;
    let progress = options.progress;
    r.base = {
        let ctx = match r.ctx.as_mut() {
            Some(ctx) => ctx,
            None => return Err(Error::General(General_Error::Incompatible_Options)),
        };
        ctx.window_len() as i64 + (ctx.num_bits / 8) as i64
    };
    r.progress = progress;
    if r.progress.is_some() {
        let ctx = match r.ctx.as_mut() {
            Some(ctx) => ctx,
            None => return Err(Error::General(General_Error::Incompatible_Options)),
        };
        r.total_in = ctx.input_size() as i64;
    }
    if size == 0 {
        r.done = true;
        return Ok(());
    }

    let state_size = match method {
        Reader_Method::Shrink => core::mem::size_of::<Unshrink>(),
        Reader_Method::Reduce => core::mem::size_of::<Expand>(),
        Reader_Method::Implode => core::mem::size_of::<[Implode_Tree; 3]>(),
    };
    let mut step: isize = if options.chunk_size > 0 {
        options.chunk_size
    } else {
        (READER_WINDOW_SIZE - READER_HISTORY) as isize
    };
    if step < READER_STEP_MAX as isize {
        step = READER_STEP_MAX as isize;
    }
    let max_step = isize::MAX - READER_HISTORY as isize;
    if step > max_step {
        step = max_step;
    }
    let mut capacity_isize = READER_HISTORY as isize + step;
    if capacity_isize > size {
        capacity_isize = size;
    }
    let mut capacity = capacity_isize as usize;
    let streamed = {
        let ctx = match r.ctx.as_ref() {
            Some(ctx) => ctx,
            None => return Err(Error::General(General_Error::Incompatible_Options)),
        };
        !ctx.is_memory_context()
    };
    let mut memory = state_size;
    if streamed {
        memory += CONTEXT_WINDOW_SIZE;
    }
    match opt_buffer {
        Some(ref mut buffer) => {
            if buffer.len() < capacity && buffer.len() < READER_HISTORY + READER_STEP_MAX {
                let err = Error::General(General_Error::Memory_Limit_Exceeded);
                reader_destroy(r);
                return Err(err);
            }
            if buffer.len() < capacity {
                capacity = buffer.len();
            }
        }
        None => {
            memory += capacity;
        }
    }
    if memory > memory_cap {
        let err = Error::General(General_Error::Memory_Limit_Exceeded);
        reader_destroy(r);
        return Err(err);
    }

    match method {
        Reader_Method::Shrink => {
            let mut s = Box::new(Unshrink::new());
            unshrink_init(&mut s);
            r.shrink = Some(s);
            r.code_size = SHRINK_MIN_CODE_SIZE;
            r.next_free = SHRINK_FIRST_FREE_CODE;
        }
        Reader_Method::Reduce => {
            r.expand = Some(Box::new(Expand::new()));
            r.length_bits = (8 - factor) as u32;
            r.length_max = (1usize << r.length_bits) - 1;
            r.distance_mask = (1usize << factor) - 1;
        }
        Reader_Method::Implode => {
            r.trees = Some(Box::new([
                Implode_Tree::new(),
                Implode_Tree::new(),
                Implode_Tree::new(),
            ]));
            r.literal_tree = implode_options
                .contains(crate::pkzip_legacy_codec::common::Implode_Option::Literal_Tree);
            r.distance_bits = if implode_options
                .contains(crate::pkzip_legacy_codec::common::Implode_Option::Large_Window)
            {
                IMPLODE_DISTANCE_BITS_MAX
            } else {
                IMPLODE_DISTANCE_BITS_MAX - 1
            };
            r.min_match = if r.literal_tree { 3 } else { 2 };
        }
    }

    match opt_buffer {
        Some(buffer) => {
            let mut buffer = buffer;
            buffer.truncate(capacity);
            r.window = buffer;
        }
        None => {
            r.window = vec![0; capacity];
        }
    }
    if let Some(ctx) = r.ctx.as_mut() {
        r.base = ctx.window_len() as i64 + (ctx.num_bits / 8) as i64;
    }
    return Ok(());
}

/// Decompresses into `p`, returning `Err(IO(EOF))` once the stream ends.
pub fn reader_read(r: &mut Reader, p: &mut [u8]) -> Result<usize, Error> {
    let was_done = r.done;
    let mut n: usize = 0;
    while n < p.len() {
        if r.start < r.ready {
            let copied = usize::min(p.len() - n, r.ready - r.start);
            let mut i: usize = 0;
            while i < copied {
                p[n + i] = r.window[r.start + i];
                i += 1;
            }
            r.start += copied;
            n += copied;
        } else if r.done || r.err.is_some() {
            break;
        } else {
            match reader_fill(r) {
                Ok(()) => {}
                Err(err) => {
                    r.err = Some(err);
                }
            }
        }
    }
    if (n > 0 || (r.done && !was_done)) && r.err.is_none() {
        match reader_progress(r) {
            Ok(()) => {}
            Err(err) => {
                r.err = Some(err);
                r.start = r.ready;
            }
        }
    }
    if n > 0 || r.start < r.ready {
        return Ok(n);
    }
    if let Some(err) = r.err {
        return Err(err);
    }
    if p.len() > 0 && r.done {
        return Err(Error::IO(io::Error::EOF));
    }
    return Ok(0);
}

/// Frees a `Reader`'s decoder state and window; its context is left alone.
pub fn reader_destroy(r: &mut Reader) {
    r.shrink = None;
    r.expand = None;
    r.trees = None;
    r.window.clear();
    r.start = 0;
    r.ready = 0;
    r.ctx = None;
    r.progress = None;
    return;
}

fn reader_fill(r: &mut Reader) -> Result<(), Error> {
    if r.done {
        return Ok(());
    }
    let remaining = r.size - r.produced;
    let min_needed = i64::min(READER_STEP_MAX as i64, remaining);
    if ((r.window.len() - r.ready) as i64) < min_needed {
        let keep: usize;
        if r.method == Reader_Method::Shrink {
            keep = 0;
        } else {
            keep = usize::min(r.ready, READER_HISTORY);
        }
        if keep > 0 {
            r.window.copy_within(r.ready - keep..r.ready, 0);
        }
        r.start = keep;
        r.ready = keep;
    }
    let mut end: isize = r.window.len() as isize - READER_STEP_MAX as isize;
    if (r.window.len() - r.ready) as i64 >= remaining {
        end = r.window.len() as isize;
    }
    let fill_result = match r.method {
        Reader_Method::Shrink => unshrink_fill(r, end),
        Reader_Method::Reduce => expand_fill(r, end),
        Reader_Method::Implode => explode_fill(r, end),
    };
    match fill_result {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if r.produced == r.size {
        r.done = true;
        reader_hand_back(r);
    }
    return Ok(());
}

fn reader_hand_back(r: &mut Reader) {
    let left: usize;
    {
        let ctx = match r.ctx.as_mut() {
            Some(ctx) => ctx,
            None => return,
        };
        left = (ctx.num_bits / 8) as usize;
        ctx.code_buffer = 0;
        ctx.num_bits = 0;
        ctx.rewind(left);
    }
    return;
}

fn reader_drain(r: &mut Reader, w: &mut dyn io::Writer) -> Result<(), Error> {
    while !r.done {
        let fill_result = reader_fill(r);
        let produced = r.ready > r.start;
        if produced {
            let result = io::write_full(w, &r.window[r.start..r.ready]);
            match result.1 {
                Ok(()) => {}
                Err(err) => return Err(Error::IO(err)),
            }
            r.start = r.ready;
        }
        match fill_result {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if produced || r.done {
            match reader_progress(r) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    return Ok(());
}

fn reader_progress(r: &mut Reader) -> Result<(), Error> {
    if r.progress.is_none() {
        return Ok(());
    }
    let consumed: i64;
    {
        let ctx = match r.ctx.as_ref() {
            Some(ctx) => ctx,
            None => return Ok(()),
        };
        consumed = r.base + r.pulled - ctx.window_len() as i64 - (ctx.num_bits / 8) as i64;
    }
    let bytes_out = r.produced - (r.ready - r.start) as i64;
    let total_in = r.total_in;
    let size = r.size;
    match r.progress.as_mut() {
        Some(sink) => {
            return report_to_sink(*sink, consumed, bytes_out, total_in, size);
        }
        None => return Ok(()),
    }
}

fn copy_match_window(window: &mut [u8], at: usize, distance: usize, length: usize, base: i64) {
    let from = at as isize - distance as isize;
    let mut i: usize = 0;
    if distance as i64 > at as i64 + base {
        let zeros = distance as i64 - at as i64 - base;
        if zeros < length as i64 {
            i = zeros as usize;
        } else {
            i = length;
        }
        let mut k: usize = 0;
        while k < i {
            window[at + k] = 0;
            k += 1;
        }
    }
    if distance >= length - i {
        let mut k: usize = 0;
        while k < length - i {
            let src = (from + (i + k) as isize) as usize;
            window[at + i + k] = window[src];
            k += 1;
        }
    } else {
        let mut k = i;
        while k < length {
            let src = (from + k as isize) as usize;
            window[at + k] = window[src];
            k += 1;
        }
    }
    return;
}

fn unshrink_fill(r: &mut Reader, end: isize) -> Result<(), Error> {
    let mut result: Result<(), Error> = Ok(());
    let started = r.started;
    if !started {
        r.started = true;
        let z = match r.ctx.as_mut() {
            Some(ctx) => ctx,
            None => return Err(Error::General(General_Error::Incompatible_Options)),
        };
        let read = {
            let s = match r.shrink.as_mut() {
                Some(s) => s,
                None => return Err(Error::General(General_Error::Incompatible_Options)),
            };
            unshrink_read_code(z, &mut r.pulled, s, &mut r.code_size, &mut r.next_free)
        };
        let first = match read {
            Ok(pair) => pair,
            Err(err) => return Err(err),
        };
        if !first.1 {
            return Err(Error::General(General_Error::Stream_Too_Short));
        }
        if first.0 > 255 {
            return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_First_Code));
        }
        r.previous = first.0;
        r.first_byte = first.0 as u8;
        let byte = first.0 as u8;
        r.window[r.ready] = byte;
        r.ready += 1;
        r.produced += 1;
    }

    let ready = r.ready;
    let start_ready = ready;
    let produced = r.produced;
    let size = r.size;
    let window_len = r.window.len();
    let room = i64::min(size - produced, window_len as i64);
    let out_end_isize = ready as isize + room as isize;
    let mut stop = if end + 1 < out_end_isize {
        end + 1
    } else {
        out_end_isize
    };
    if stop < 0 {
        stop = 0;
    }
    let mut new_ready = ready;
    let mut code_size = r.code_size;
    let mut next_free = r.next_free;
    let mut previous = r.previous;
    let mut first_byte = r.first_byte;

    'outer: while (new_ready as isize) < stop {
        let out_end = out_end_isize as usize;
        let code_result;
        {
            let z = match r.ctx.as_mut() {
                Some(ctx) => ctx,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            let s = match r.shrink.as_mut() {
                Some(s) => s,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            code_result = unshrink_read_code(z, &mut r.pulled, s, &mut code_size, &mut next_free);
        }
        let code = match code_result {
            Ok(pair) => {
                if !pair.1 {
                    result = Err(Error::General(General_Error::Stream_Too_Short));
                    break 'outer;
                }
                pair.0
            }
            Err(err) => {
                result = Err(err);
                break 'outer;
            }
        };
        let s = match r.shrink.as_mut() {
            Some(s) => s,
            None => {
                result = Err(Error::General(General_Error::Incompatible_Options));
                break 'outer;
            }
        };
        let mut sp = s.stack.len();
        let mut current = code;
        let mut substituted = false;
        loop {
            if current <= 255 {
                break;
            }
            if current == SHRINK_CONTROL_CODE {
                result = Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code));
                break 'outer;
            }
            if !s.used[current] {
                if current != next_free || substituted || sp <= 1 {
                    result = Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code));
                    break 'outer;
                }
                substituted = true;
                sp -= 1;
                s.stack[sp] = first_byte;
                current = previous;
                continue;
            }
            if sp <= 1 || s.parent[current] as usize == current {
                result = Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code));
                break 'outer;
            }
            sp -= 1;
            s.stack[sp] = s.value[current];
            current = s.parent[current] as usize;
        }
        sp -= 1;
        s.stack[sp] = current as u8;
        first_byte = current as u8;
        if next_free < SHRINK_TABLE_SIZE {
            unshrink_add(s, next_free, previous, first_byte);
            next_free = unshrink_next_free(s, next_free + 1);
        }
        previous = code;
        let n = s.stack.len() - sp;
        if new_ready + n > out_end {
            result = Err(Error::General(General_Error::Size_Mismatch));
            break 'outer;
        }
        let mut k: usize = 0;
        while k < n {
            r.window[new_ready + k] = s.stack[sp + k];
            k += 1;
        }
        new_ready += n;
    }

    r.produced += (new_ready - start_ready) as i64;
    r.ready = new_ready;
    r.code_size = code_size;
    r.next_free = next_free;
    r.previous = previous;
    r.first_byte = first_byte;
    return result;
}

fn expand_fill(r: &mut Reader, end: isize) -> Result<(), Error> {
    let mut result: Result<(), Error> = Ok(());
    if !r.started {
        r.started = true;
        let z = match r.ctx.as_mut() {
            Some(ctx) => ctx,
            None => return Err(Error::General(General_Error::Incompatible_Options)),
        };
        let e = match r.expand.as_mut() {
            Some(e) => e,
            None => return Err(Error::General(General_Error::Incompatible_Options)),
        };
        match expand_read_followers(z, &mut r.pulled, e) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }

    let ready = r.ready;
    let start_ready = ready;
    let produced = r.produced;
    let size = r.size;
    let base = produced - ready as i64;
    let window_len = r.window.len();
    let room = i64::min(size - produced, window_len as i64);
    let out_end_isize = ready as isize + room as isize;
    let mut stop = if end + 1 < out_end_isize {
        end + 1
    } else {
        out_end_isize
    };
    if stop < 0 {
        stop = 0;
    }
    let mut new_ready = ready;
    let length_bits = r.length_bits;
    let length_max = r.length_max;
    let distance_mask = r.distance_mask;
    let mut state = r.state;
    let mut last = r.last;
    let mut v = r.v;
    let mut length = r.length;

    'outer: while (new_ready as isize) < stop {
        let out_end = out_end_isize as usize;
        let symbol_result;
        {
            let z = match r.ctx.as_mut() {
                Some(ctx) => ctx,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            let e = match r.expand.as_ref() {
                Some(e) => e,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            symbol_result = expand_symbol(z, &mut r.pulled, e, last);
        }
        let symbol = match symbol_result {
            Ok(pair) => {
                if !pair.1 {
                    result = Err(Error::General(General_Error::Stream_Too_Short));
                    break 'outer;
                }
                pair.0
            }
            Err(err) => {
                result = Err(err);
                break 'outer;
            }
        };
        match state {
            Expand_State::Literal => {
                if symbol == REDUCE_DLE as usize {
                    state = Expand_State::DLE;
                } else {
                    r.window[new_ready] = symbol as u8;
                    new_ready += 1;
                }
            }
            Expand_State::DLE => {
                if symbol == 0 {
                    r.window[new_ready] = REDUCE_DLE;
                    new_ready += 1;
                    state = Expand_State::Literal;
                } else {
                    v = symbol;
                    length = v & length_max;
                    if length == length_max {
                        state = Expand_State::Length;
                    } else {
                        state = Expand_State::Distance;
                    }
                }
            }
            Expand_State::Length => {
                length += symbol;
                state = Expand_State::Distance;
            }
            Expand_State::Distance => {
                let high = (v >> length_bits) & distance_mask;
                let distance = (high << 8) + symbol + 1;
                let n = length + REDUCE_MIN_MATCH;
                if new_ready + n > out_end {
                    result = Err(Error::General(General_Error::Size_Mismatch));
                    break 'outer;
                }
                copy_match_window(&mut r.window, new_ready, distance, n, base);
                new_ready += n;
                state = Expand_State::Literal;
            }
        }
        last = symbol;
    }

    r.produced += (new_ready - start_ready) as i64;
    r.ready = new_ready;
    r.state = state;
    r.last = last;
    r.v = v;
    r.length = length;
    return result;
}

fn explode_fill(r: &mut Reader, end: isize) -> Result<(), Error> {
    let mut result: Result<(), Error> = Ok(());
    if !r.started {
        r.started = true;
        let z = match r.ctx.as_mut() {
            Some(ctx) => ctx,
            None => return Err(Error::General(General_Error::Incompatible_Options)),
        };
        let trees = match r.trees.as_mut() {
            Some(trees) => trees,
            None => return Err(Error::General(General_Error::Incompatible_Options)),
        };
        if r.literal_tree {
            match explode_read_tree(z, &mut r.pulled, &mut trees[0], IMPLODE_LITERAL_SYMBOLS) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        match explode_read_tree(z, &mut r.pulled, &mut trees[1], IMPLODE_LENGTH_SYMBOLS) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        match explode_read_tree(z, &mut r.pulled, &mut trees[2], IMPLODE_DISTANCE_SYMBOLS) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }

    let ready = r.ready;
    let start_ready = ready;
    let produced = r.produced;
    let size = r.size;
    let base = produced - ready as i64;
    let window_len = r.window.len();
    let room = i64::min(size - produced, window_len as i64);
    let out_end_isize = ready as isize + room as isize;
    let mut stop = if end + 1 < out_end_isize {
        end + 1
    } else {
        out_end_isize
    };
    if stop < 0 {
        stop = 0;
    }
    let mut new_ready = ready;
    let literal_tree = r.literal_tree;
    let distance_bits = r.distance_bits;
    let min_match = r.min_match;

    'outer: while (new_ready as isize) < stop {
        let out_end = out_end_isize as usize;
        let flag_result;
        {
            let z = match r.ctx.as_mut() {
                Some(ctx) => ctx,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            flag_result = crate::pkzip_legacy_codec::bits::read_bits(z, &mut r.pulled, 1);
        }
        let flag = match flag_result {
            Ok(pair) => {
                if !pair.1 {
                    result = Err(Error::General(General_Error::Stream_Too_Short));
                    break 'outer;
                }
                pair.0
            }
            Err(err) => {
                result = Err(err);
                break 'outer;
            }
        };
        if flag == 1 {
            let symbol: usize;
            if literal_tree {
                let symbol_result;
                {
                    let z = match r.ctx.as_mut() {
                        Some(ctx) => ctx,
                        None => {
                            result = Err(Error::General(General_Error::Incompatible_Options));
                            break 'outer;
                        }
                    };
                    let trees = match r.trees.as_ref() {
                        Some(trees) => trees,
                        None => {
                            result = Err(Error::General(General_Error::Incompatible_Options));
                            break 'outer;
                        }
                    };
                    symbol_result = explode_decode(z, &mut r.pulled, &trees[0]);
                }
                match symbol_result {
                    Ok(pair) => {
                        if !pair.1 {
                            result = Err(Error::General(General_Error::Stream_Too_Short));
                            break 'outer;
                        }
                        symbol = pair.0;
                    }
                    Err(err) => {
                        result = Err(err);
                        break 'outer;
                    }
                }
            } else {
                let symbol_result;
                {
                    let z = match r.ctx.as_mut() {
                        Some(ctx) => ctx,
                        None => {
                            result = Err(Error::General(General_Error::Incompatible_Options));
                            break 'outer;
                        }
                    };
                    symbol_result = crate::pkzip_legacy_codec::bits::read_bits(z, &mut r.pulled, 8);
                }
                match symbol_result {
                    Ok(pair) => {
                        if !pair.1 {
                            result = Err(Error::General(General_Error::Stream_Too_Short));
                            break 'outer;
                        }
                        symbol = pair.0 as usize;
                    }
                    Err(err) => {
                        result = Err(err);
                        break 'outer;
                    }
                }
            }
            r.window[new_ready] = symbol as u8;
            new_ready += 1;
            continue;
        }

        let low_result;
        {
            let z = match r.ctx.as_mut() {
                Some(ctx) => ctx,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            low_result =
                crate::pkzip_legacy_codec::bits::read_bits(z, &mut r.pulled, distance_bits);
        }
        let low = match low_result {
            Ok(pair) => {
                if !pair.1 {
                    result = Err(Error::General(General_Error::Stream_Too_Short));
                    break 'outer;
                }
                pair.0 as usize
            }
            Err(err) => {
                result = Err(err);
                break 'outer;
            }
        };
        let high_result;
        {
            let z = match r.ctx.as_mut() {
                Some(ctx) => ctx,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            let trees = match r.trees.as_ref() {
                Some(trees) => trees,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            high_result = explode_decode(z, &mut r.pulled, &trees[2]);
        }
        let high = match high_result {
            Ok(pair) => {
                if !pair.1 {
                    result = Err(Error::General(General_Error::Stream_Too_Short));
                    break 'outer;
                }
                pair.0
            }
            Err(err) => {
                result = Err(err);
                break 'outer;
            }
        };
        let length_result;
        {
            let z = match r.ctx.as_mut() {
                Some(ctx) => ctx,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            let trees = match r.trees.as_ref() {
                Some(trees) => trees,
                None => {
                    result = Err(Error::General(General_Error::Incompatible_Options));
                    break 'outer;
                }
            };
            length_result = explode_decode(z, &mut r.pulled, &trees[1]);
        }
        let length = match length_result {
            Ok(pair) => {
                if !pair.1 {
                    result = Err(Error::General(General_Error::Stream_Too_Short));
                    break 'outer;
                }
                pair.0
            }
            Err(err) => {
                result = Err(err);
                break 'outer;
            }
        };
        let mut extra: usize = 0;
        if length == IMPLODE_EXTRA_LENGTH {
            let extra_result;
            {
                let z = match r.ctx.as_mut() {
                    Some(ctx) => ctx,
                    None => {
                        result = Err(Error::General(General_Error::Incompatible_Options));
                        break 'outer;
                    }
                };
                extra_result = crate::pkzip_legacy_codec::bits::read_bits(z, &mut r.pulled, 8);
            }
            match extra_result {
                Ok(pair) => {
                    if !pair.1 {
                        result = Err(Error::General(General_Error::Stream_Too_Short));
                        break 'outer;
                    }
                    extra = pair.0 as usize;
                }
                Err(err) => {
                    result = Err(err);
                    break 'outer;
                }
            }
        }
        let n = length + extra + min_match;
        if new_ready + n > out_end {
            result = Err(Error::General(General_Error::Size_Mismatch));
            break 'outer;
        }
        let distance = (high << distance_bits) + low + 1;
        copy_match_window(&mut r.window, new_ready, distance, n, base);
        new_ready += n;
    }

    r.produced += (new_ready - start_ready) as i64;
    r.ready = new_ready;
    return result;
}
