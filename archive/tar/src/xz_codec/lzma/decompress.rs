//! LZMA and LZMA2 decoding.
//! The range coder is kept as a local struct over a borrowed input slice; output and probabilities are ordinary slices/vectors.

use crate::xz_codec::lzma::common::*;
use crate::xz_codec::lzma::errors::{
    general_error, io_error, lzma_error, Error, General_Error, Io_Error, LZMA_Error,
};
use crate::xz_codec::lzma::io::*;

pub(crate) struct Output_Progress {
    pub(crate) options: Compress_Options,
    pub(crate) base_in: i64,
    pub(crate) total_in: i64,
    pub(crate) total_out: i64,
    pub(crate) interval: i64,
    pub(crate) mark: i64,
}

pub(crate) struct Output<'a> {
    pub(crate) buf: &'a mut Vec<u8>,
    pub(crate) written: usize,
    pub(crate) limit: usize,
    pub(crate) base: usize,
    pub(crate) end: usize,
    pub(crate) progress: Option<Output_Progress>,
}

/// Reusable probability tables for `decompress_lzma2_append`.
pub struct LZMA2_Decoder {
    pub(crate) probs: Vec<u16>,
}

impl Default for LZMA2_Decoder {
    fn default() -> Self {
        return LZMA2_Decoder { probs: Vec::new() };
    }
}

/// Sets up an `LZMA2_Decoder`; the first `decompress_lzma2_append` call allocates its tables.
pub fn lzma2_decoder_init(dec: &mut LZMA2_Decoder) {
    dec.probs = Vec::new();
    return;
}

/// Frees an `LZMA2_Decoder`'s tables and clears it.
pub fn lzma2_decoder_destroy(dec: &mut LZMA2_Decoder) {
    dec.probs = Vec::new();
    return;
}

pub(crate) struct Decoder {
    pub(crate) probs: Vec<u16>,
    pub(crate) props: Properties,
    pub(crate) dict_size: u32,
    pub(crate) range_: u32,
    pub(crate) code: u32,
    pub(crate) state: u32,
    pub(crate) reps: [u32; NUM_REPS],
    pub(crate) remain: u32,
    pub(crate) processed: u32,
    pub(crate) check_dict: u32,
    pub(crate) marker: u32,
    pub(crate) consumed: i64,
}

impl Default for Decoder {
    fn default() -> Self {
        return Decoder {
            probs: Vec::new(),
            props: Properties::default(),
            dict_size: 0,
            range_: 0,
            code: 0,
            state: 0,
            reps: [0; NUM_REPS],
            remain: 0,
            processed: 0,
            check_dict: 0,
            marker: 0,
            consumed: 0,
        };
    }
}

struct Rc<'a> {
    range_: u32,
    code: u32,
    src: &'a [u8],
    pos: usize,
    end: usize,
    overrun: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LZMA2_Chunk {
    None,
    Copy,
    LZMA,
}

pub(crate) struct LZMA2_State {
    pub(crate) need_init: u8,
    pub(crate) chunk: LZMA2_Chunk,
    pub(crate) chunk_end: usize,
    pub(crate) packed: i64,
    pub(crate) done: bool,
}

impl Default for LZMA2_State {
    fn default() -> Self {
        return LZMA2_State {
            need_init: 0,
            chunk: LZMA2_Chunk::None,
            chunk_end: 0,
            packed: 0,
            done: false,
        };
    }
}

pub(crate) fn probs_memory(lc_lp: usize) -> usize {
    return (NUM_BASE_PROBS + (LITERAL_CODER_SIZE << lc_lp)) * std::mem::size_of::<u16>();
}

pub(crate) fn progress_total_in(z: &mut Context, options: &Compress_Options) -> i64 {
    if options.progress.is_none() {
        return -1;
    }
    return z.input_size();
}

pub(crate) fn progress_begin(
    options: &Compress_Options,
    total_in: i64,
    base_in: i64,
    total_out: i64,
    start: usize,
) -> Option<Output_Progress> {
    if options.progress.is_none() {
        return None;
    }
    let interval = progress_interval(options);
    let mut mark: i64 = i64::MAX;
    let start_i = start as i64;
    if interval > 0 && interval <= i64::MAX - start_i {
        mark = (start_i / interval + 1) * interval;
    }
    return Some(Output_Progress {
        options: options.clone(),
        base_in,
        total_in,
        total_out,
        interval,
        mark,
    });
}

pub(crate) fn progress_report(d: &mut Decoder, o: &mut Output) -> Result<(), Error> {
    let p = match &mut o.progress {
        Some(p) => p,
        None => return Ok(()),
    };
    let pos = (o.base + o.written) as i64;
    if p.interval > 0 && p.interval <= i64::MAX - pos {
        p.mark = pos + p.interval;
    } else {
        p.mark = i64::MAX;
    }
    return report_progress(
        &p.options,
        p.base_in + d.consumed,
        pos,
        p.total_in,
        p.total_out,
    );
}

pub(crate) fn progress_finish(d: &mut Decoder, o: &mut Output) -> Result<(), Error> {
    let should = match &o.progress {
        Some(p) => ((o.base + o.written) as i64) >= p.mark,
        None => false,
    };
    if should {
        return progress_report(d, o);
    }
    return Ok(());
}

pub(crate) fn output_begin<'a>(
    z: &mut Context,
    output: &'a mut Vec<u8>,
    declared: i64,
    max_output_size: usize,
) -> Output<'a> {
    let limit: usize;
    if declared >= 0 {
        limit = declared as usize;
    } else {
        limit = max_output_size;
    }
    output.clear();
    let input_size = z.input_size();
    let mut bound: i64 = -1;
    if input_size >= 0 && input_size < (i64::MAX / LZMA_EXPANSION_MAX as i64) {
        bound = input_size * LZMA_EXPANSION_MAX as i64;
    }
    let reservation = output_reservation(declared, bound, input_size);
    let mut cap = reservation;
    if cap > limit {
        cap = limit;
    }
    if cap > 0 {
        output.resize(cap, 0);
    }
    return Output {
        buf: output,
        written: 0,
        limit,
        base: 0,
        end: limit,
        progress: None,
    };
}

pub(crate) fn output_end(o: &mut Output) {
    let written = o.written;
    o.buf.truncate(written);
    return;
}

pub(crate) fn output_ensure(o: &mut Output, need: usize) -> Result<(), Error> {
    if need <= o.buf.len() {
        return Ok(());
    }
    let new_capacity = output_grow_capacity(o.buf.len(), need, o.limit);
    if new_capacity < need {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    o.buf.resize(new_capacity, 0);
    return Ok(());
}

pub(crate) fn write_remaining(d: &mut Decoder, o: &mut Output, limit: usize) -> Result<(), Error> {
    if d.remain == 0 || o.written >= limit {
        return Ok(());
    }
    let mut n = d.remain as usize;
    let room = limit - o.written;
    if n > room {
        n = room;
    }
    let ensure = output_ensure(o, o.written + n);
    match ensure {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if d.check_dict == 0 && d.dict_size.wrapping_sub(d.processed) <= n as u32 {
        d.check_dict = d.dict_size;
    }
    d.processed = d.processed.wrapping_add(n as u32);
    d.remain = d.remain.wrapping_sub(n as u32);
    let src = o.written - d.reps[0] as usize;
    let mut k: usize = 0;
    while k < n {
        let value = o.buf[src + k];
        o.buf[o.written + k] = value;
        k += 1;
    }
    o.written += n;
    return Ok(());
}

fn rc_normalize<const CHECKED: bool>(rc: &mut Rc<'_>) {
    if rc.range_ < TOP_VALUE {
        rc.range_ <<= 8;
        if CHECKED {
            let b: u32;
            if rc.pos < rc.end {
                b = rc.src[rc.pos] as u32;
            } else {
                rc.overrun = true;
                b = 0;
            }
            rc.code = (rc.code << 8) | b;
        } else if rc.pos < rc.end {
            rc.code = (rc.code << 8) | rc.src[rc.pos] as u32;
        } else {
            rc.overrun = true;
            rc.code = rc.code << 8;
        }
        rc.pos += 1;
    }
    return;
}

fn rc_bit<const CHECKED: bool>(rc: &mut Rc<'_>, probs: &mut [u16], index: usize) -> u32 {
    rc_normalize::<CHECKED>(rc);
    let ttt = probs[index] as u32;
    let bound = (rc.range_ >> NUM_BIT_MODEL_TOTAL_BITS) * ttt;
    if rc.code < bound {
        rc.range_ = bound;
        probs[index] = (ttt + ((BIT_MODEL_TOTAL - ttt) >> NUM_MOVE_BITS)) as u16;
        return 0;
    }
    rc.range_ -= bound;
    rc.code -= bound;
    probs[index] = (ttt - (ttt >> NUM_MOVE_BITS)) as u16;
    return 1;
}

const LZMA_PROB_ONE_TARGET: i32 = ((1 << NUM_MOVE_BITS) - 1) as i32;

fn rc_bit_select<const CHECKED: bool>(rc: &mut Rc<'_>, probs: &mut [u16], index: usize) -> u32 {
    rc_normalize::<CHECKED>(rc);
    let ttt = probs[index] as u32;
    let bound = (rc.range_ >> NUM_BIT_MODEL_TOTAL_BITS) * ttt;
    let one = rc.code >= bound;
    if one {
        rc.range_ -= bound;
        rc.code -= bound;
    } else {
        rc.range_ = bound;
    }
    let target: i32;
    if one {
        target = LZMA_PROB_ONE_TARGET;
    } else {
        target = BIT_MODEL_TOTAL as i32;
    }
    probs[index] = (ttt as i32 + ((target - ttt as i32) >> NUM_MOVE_BITS)) as u16;
    if one {
        return 1;
    }
    return 0;
}

fn rc_literal<const CHECKED: bool>(rc: &mut Rc<'_>, prob: &mut [u16]) -> u32 {
    let mut symbol: u32 = 1;
    let mut current = prob[1] as u32;
    let mut count: u32 = 0;
    while count < 8 {
        let next = symbol << 1;
        let zero = prob[next as usize] as u32;
        let one_p = prob[next as usize + 1] as u32;
        rc_normalize::<CHECKED>(rc);
        let bound = (rc.range_ >> NUM_BIT_MODEL_TOTAL_BITS) * current;
        let one = rc.code >= bound;
        if one {
            rc.range_ -= bound;
            rc.code -= bound;
        } else {
            rc.range_ = bound;
        }
        let target: i32;
        if one {
            target = LZMA_PROB_ONE_TARGET;
        } else {
            target = BIT_MODEL_TOTAL as i32;
        }
        prob[symbol as usize] =
            (current as i32 + ((target - current as i32) >> NUM_MOVE_BITS)) as u16;
        if one {
            symbol = next + 1;
            current = one_p;
        } else {
            symbol = next;
            current = zero;
        }
        count += 1;
    }
    return symbol;
}

fn rc_tree<const CHECKED: bool>(rc: &mut Rc<'_>, probs: &mut [u16], bits: u32) -> u32 {
    let mut symbol: u32 = 1;
    let mut current = probs[1] as u32;
    let mut count: u32 = 0;
    while count < bits - 1 {
        let next = symbol << 1;
        let zero = probs[next as usize] as u32;
        let one_p = probs[next as usize + 1] as u32;
        rc_normalize::<CHECKED>(rc);
        let bound = (rc.range_ >> NUM_BIT_MODEL_TOTAL_BITS) * current;
        let one = rc.code >= bound;
        if one {
            rc.range_ -= bound;
            rc.code -= bound;
        } else {
            rc.range_ = bound;
        }
        let target: i32;
        if one {
            target = LZMA_PROB_ONE_TARGET;
        } else {
            target = BIT_MODEL_TOTAL as i32;
        }
        probs[symbol as usize] =
            (current as i32 + ((target - current as i32) >> NUM_MOVE_BITS)) as u16;
        if one {
            symbol = next + 1;
            current = one_p;
        } else {
            symbol = next;
            current = zero;
        }
        count += 1;
    }
    rc_normalize::<CHECKED>(rc);
    let bound = (rc.range_ >> NUM_BIT_MODEL_TOTAL_BITS) * current;
    let one = rc.code >= bound;
    if one {
        rc.range_ -= bound;
        rc.code -= bound;
    } else {
        rc.range_ = bound;
    }
    let target: i32;
    if one {
        target = LZMA_PROB_ONE_TARGET;
    } else {
        target = BIT_MODEL_TOTAL as i32;
    }
    probs[symbol as usize] = (current as i32 + ((target - current as i32) >> NUM_MOVE_BITS)) as u16;
    let one_num: u32;
    if one {
        one_num = 1;
    } else {
        one_num = 0;
    }
    return (symbol << 1) + one_num - (1u32 << bits);
}

fn decode_len<const CHECKED: bool>(rc: &mut Rc<'_>, probs: &mut [u16], pos_state: usize) -> u32 {
    if rc_bit::<CHECKED>(rc, probs, LEN_CHOICE) == 0 {
        let offset = LEN_LOW + pos_state;
        let sub = &mut probs[offset..];
        return rc_tree::<CHECKED>(rc, sub, LEN_NUM_LOW_BITS);
    }
    if rc_bit::<CHECKED>(rc, probs, LEN_CHOICE2) == 0 {
        let offset = LEN_LOW + pos_state + LEN_NUM_LOW_SYMBOLS;
        let sub = &mut probs[offset..];
        return rc_tree::<CHECKED>(rc, sub, LEN_NUM_LOW_BITS) + LEN_NUM_LOW_SYMBOLS as u32;
    }
    let sub = &mut probs[LEN_HIGH..];
    return rc_tree::<CHECKED>(rc, sub, LEN_NUM_HIGH_BITS) + (LEN_NUM_LOW_SYMBOLS * 2) as u32;
}

fn decode_distance<const CHECKED: bool>(rc: &mut Rc<'_>, probs: &mut [u16], length: u32) -> u32 {
    let mut len_state = length as usize;
    if len_state > NUM_LEN_TO_POS_STATES - 1 {
        len_state = NUM_LEN_TO_POS_STATES - 1;
    }
    let mut distance: u32;
    let slot_offset = POS_SLOT + (len_state << NUM_POS_SLOT_BITS);
    let slot_probs = &mut probs[slot_offset..];
    distance = rc_tree::<CHECKED>(rc, slot_probs, NUM_POS_SLOT_BITS as u32);
    if distance < START_POS_MODEL_INDEX as u32 {
        return distance;
    }
    let pos_slot = distance;
    let num_direct = (distance >> 1) - 1;
    distance = 2 | (distance & 1);
    if pos_slot < END_POS_MODEL_INDEX as u32 {
        distance <<= num_direct;
        let mut m: u32 = 1;
        distance += 1;
        let mut i: u32 = 0;
        while i < num_direct {
            let index = (SPEC_POS + distance as usize) as usize;
            let b = rc_bit_select::<CHECKED>(rc, probs, index);
            distance = distance
                .wrapping_add(m)
                .wrapping_add(m & (0u32.wrapping_sub(b)));
            m += m;
            i += 1;
        }
        return distance.wrapping_sub(m);
    }
    let mut i: u32 = 0;
    while i < num_direct - NUM_ALIGN_BITS {
        rc_normalize::<CHECKED>(rc);
        rc.range_ >>= 1;
        rc.code = rc.code.wrapping_sub(rc.range_);
        let t = 0u32.wrapping_sub(rc.code >> 31);
        distance = (distance << 1).wrapping_add(t.wrapping_add(1));
        rc.code = rc.code.wrapping_add(rc.range_ & t);
        i += 1;
    }
    let mut align_i: usize = 1;
    let idx = ALIGN + align_i;
    align_i += 1 + rc_bit_select::<CHECKED>(rc, probs, idx) as usize;
    let idx = ALIGN + align_i;
    align_i += 2 + 2 * rc_bit_select::<CHECKED>(rc, probs, idx) as usize;
    let idx = ALIGN + align_i;
    align_i += 4 + 4 * rc_bit_select::<CHECKED>(rc, probs, idx) as usize;
    let idx = ALIGN + align_i;
    let b = rc_bit_select::<CHECKED>(rc, probs, idx);
    align_i -= 8 & (b.wrapping_sub(1)) as usize;
    return (distance << NUM_ALIGN_BITS) | align_i as u32;
}

fn decode_real<const CHECKED: bool>(
    d: &mut Decoder,
    rc: &mut Rc<'_>,
    o: &mut Output<'_>,
    limit: usize,
    safe: usize,
) -> Result<bool, Error> {
    let capacity = o.buf.len();
    let state_init = d.state;
    let mut state = state_init;
    let mut rep0 = d.reps[0];
    let mut rep1 = d.reps[1];
    let mut rep2 = d.reps[2];
    let mut rep3 = d.reps[3];
    let pb = d.props.pb as u32;
    let pb_mask = (1u32 << pb).wrapping_sub(1);
    let lc = d.props.lc as u32;
    let lp = d.props.lp as u32;
    let lp_mask = ((0x100u32 << lp).wrapping_sub(0x100u32 >> lc)) as u32;
    let props = d.props;
    let _ = props;
    let mut processed = d.processed;
    let check = d.check_dict;
    let mut pos = o.written;
    let mut length: u32 = 0;
    let mut eos = false;
    let mut err: Option<Error> = None;
    let probs: &mut [u16] = &mut d.probs;
    let out: &mut Vec<u8> = o.buf;
    let dict_size = d.dict_size;

    while pos < limit {
        if CHECKED {
            if rc.overrun {
                break;
            }
        } else if rc.pos >= safe {
            break;
        }

        let pos_state = ((processed & pb_mask) << 4) as usize;
        let is_match_idx = IS_MATCH + pos_state + state as usize;
        if rc_bit::<CHECKED>(rc, probs, is_match_idx) == 0 {
            let mut prob_offset = LITERAL;
            if processed != 0 || check != 0 {
                let offset =
                    3 * (((((processed << 8) + out[pos - 1] as u32) & lp_mask) as usize) << lc);
                prob_offset = LITERAL + offset;
            }
            processed = processed.wrapping_add(1);
            let mut symbol: u32 = 1;
            if state < NUM_LIT_STATES as u32 {
                if state < 4 {
                    state -= state;
                } else {
                    state -= 3;
                }
                let mut lit_probs = &mut probs[prob_offset..];
                symbol = rc_literal::<CHECKED>(rc, &mut lit_probs);
            } else {
                let mut m = (out[pos - rep0 as usize] as u32) << 1;
                let mut offs: u32 = 0x100;
                let mut index = ((offs & m) + offs + 1) as usize;
                if state < 10 {
                    state -= 3;
                } else {
                    state -= 6;
                }
                let mut bit_count: usize = 0;
                while bit_count < 8 {
                    let m2 = m << 1;
                    let om = offs & m;
                    let o0 = offs ^ om;
                    let s0 = symbol << 1;
                    let i0 = ((o0 & m2) + o0 + s0) as usize;
                    let i1 = ((om & m2) + om + s0 + 1) as usize;
                    let di = prob_offset + index;
                    let b = rc_bit_select::<CHECKED>(rc, probs, di);
                    symbol = s0 + b;
                    if b != 0 {
                        offs = om;
                        index = i1;
                    } else {
                        offs = o0;
                        index = i0;
                    }
                    m = m2;
                    bit_count += 1;
                }
            }
            out[pos] = symbol as u8;
            pos += 1;
            continue;
        }

        let len_base: usize;
        if rc_bit::<CHECKED>(rc, probs, IS_REP + state as usize) == 0 {
            state = state.wrapping_add(NUM_STATES as u32);
            len_base = LEN_CODER;
        } else {
            if rc_bit::<CHECKED>(rc, probs, IS_REP_G0 + state as usize) == 0 {
                if rc_bit::<CHECKED>(rc, probs, IS_REP0_LONG + pos_state + state as usize) == 0 {
                    out[pos] = out[pos - rep0 as usize];
                    pos += 1;
                    processed = processed.wrapping_add(1);
                    if state < NUM_LIT_STATES as u32 {
                        state = 9;
                    } else {
                        state = 11;
                    }
                    continue;
                }
            } else {
                let distance: u32;
                if rc_bit::<CHECKED>(rc, probs, IS_REP_G1 + state as usize) == 0 {
                    distance = rep1;
                } else {
                    if rc_bit::<CHECKED>(rc, probs, IS_REP_G2 + state as usize) == 0 {
                        distance = rep2;
                    } else {
                        distance = rep3;
                        rep3 = rep2;
                    }
                    rep2 = rep1;
                }
                rep1 = rep0;
                rep0 = distance;
            }
            if state < NUM_LIT_STATES as u32 {
                state = 8;
            } else {
                state = 11;
            }
            len_base = REP_LEN_CODER;
        }

        let mut len_probs = &mut probs[len_base..];
        length = decode_len::<CHECKED>(rc, &mut len_probs, pos_state);

        if state >= NUM_STATES as u32 {
            let distance = decode_distance::<CHECKED>(rc, probs, length);
            if distance == 0xFFFF_FFFF {
                d.marker = length;
                length = 0;
                state -= NUM_STATES as u32;
                eos = true;
                break;
            }
            rep3 = rep2;
            rep2 = rep1;
            rep1 = rep0;
            rep0 = distance + 1;
            if state < (NUM_STATES + NUM_LIT_STATES) as u32 {
                state = NUM_LIT_STATES as u32;
            } else {
                state = (NUM_LIT_STATES + 3) as u32;
            }
            let bound_check: u32;
            if check == 0 {
                bound_check = processed;
            } else {
                bound_check = check;
            }
            if distance >= bound_check {
                err = Some(lzma_error(LZMA_Error::Invalid_Distance));
                break;
            }
        }

        length = length.wrapping_add(MATCH_MIN_LEN);
        let mut cur = length as usize;
        let room = limit - pos;
        if cur > room {
            cur = room;
        }
        let src = pos - rep0 as usize;
        processed = processed.wrapping_add(cur as u32);
        length -= cur as u32;
        if rep0 >= 8 && pos + cur + 8 <= capacity {
            let mut k: usize = 0;
            while k < cur {
                out[pos + k] = out[src + k];
                k += 1;
            }
        } else {
            let mut k: usize = 0;
            while k < cur {
                out[pos + k] = out[src + k];
                k += 1;
            }
        }
        pos += cur;
        let _ = dict_size;
    }

    rc_normalize::<CHECKED>(rc);
    d.state = state;
    d.reps = [rep0, rep1, rep2, rep3];
    d.processed = processed;
    d.remain = length;
    o.written = pos;
    match err {
        Some(e) => return Err(e),
        None => return Ok(eos),
    }
}

pub(crate) fn decode_segment(
    d: &mut Decoder,
    z: &mut Context,
    o: &mut Output<'_>,
    limit: usize,
    packed: &mut i64,
) -> Result<bool, Error> {
    let memory = z.is_memory_context();
    loop {
        let phys = if limit >= o.base { limit - o.base } else { 0 };
        let mut stop = phys;
        if o.limit < stop {
            stop = o.limit;
        }
        let progress_mark = match &o.progress {
            Some(p) => p.mark,
            None => -1,
        };
        if progress_mark >= 0 {
            let mark_base = progress_mark - o.base as i64;
            if mark_base <= 0 {
                stop = 0;
            } else if (mark_base as usize) < stop {
                stop = mark_base as usize;
            }
        }
        let write_res = write_remaining(d, o, stop);
        match write_res {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if o.written >= phys || o.written >= o.limit {
            return Ok(false);
        }
        if progress_mark >= 0 && (o.base + o.written) as i64 >= progress_mark {
            let report = progress_report(d, o);
            match report {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            let _ = report;
            continue;
        }
        let ensure = output_ensure(o, o.written + 1);
        match ensure {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let mut cur_limit = o.buf.len();
        if phys < cur_limit {
            cur_limit = phys;
        }
        let progress_mark_now = match &o.progress {
            Some(p) => p.mark,
            None => -1,
        };
        if progress_mark_now >= 0 {
            let mark_base = progress_mark_now - o.base as i64;
            if mark_base <= 0 {
                cur_limit = o.written;
            } else if (mark_base as usize) < cur_limit {
                cur_limit = mark_base as usize;
            }
        }
        if d.check_dict == 0 {
            let rem = d.dict_size.wrapping_sub(d.processed) as usize;
            if cur_limit - o.written > rem {
                cur_limit = o.written + rem;
            }
        }

        let mut avail_len = z.window_len();
        if *packed >= 0 && avail_len > *packed as usize {
            avail_len = *packed as usize;
        }
        let mut refill_err: Option<Io_Error> = None;
        if avail_len <= REQUIRED_INPUT_MAX
            && !memory
            && (*packed < 0 || avail_len < *packed as usize)
        {
            let mut need = REQUIRED_INPUT_MAX + 1;
            if *packed >= 0 && (*packed as usize) < need {
                need = *packed as usize;
            }
            let refill = z.refill_window(need);
            match refill {
                Ok(()) => {}
                Err(err) => {
                    refill_err = Some(err);
                }
            }
            avail_len = z.window_len();
            if *packed >= 0 && avail_len > *packed as usize {
                avail_len = *packed as usize;
            }
        }

        let eos: bool;
        let mut rc: Rc<'_>;
        {
            let avail = &z.window_slice()[..avail_len];
            rc = Rc {
                range_: d.range_,
                code: d.code,
                src: avail,
                pos: 0,
                end: avail_len,
                overrun: false,
            };
            let result: Result<bool, Error>;
            if avail_len > REQUIRED_INPUT_MAX {
                result =
                    decode_real::<false>(d, &mut rc, o, cur_limit, avail_len - REQUIRED_INPUT_MAX);
            } else {
                result = decode_real::<true>(d, &mut rc, o, cur_limit, avail_len);
            }
            match result {
                Ok(value) => eos = value,
                Err(err) => {
                    d.range_ = rc.range_;
                    d.code = rc.code;
                    let consumed = if rc.pos < avail_len {
                        rc.pos
                    } else {
                        avail_len
                    };
                    z.consume_window(consumed);
                    d.consumed += consumed as i64;
                    if *packed >= 0 {
                        *packed -= consumed as i64;
                    }
                    if d.check_dict == 0 && d.processed >= d.dict_size {
                        d.check_dict = d.dict_size;
                    }
                    return Err(err);
                }
            }
        }
        d.range_ = rc.range_;
        d.code = rc.code;
        let consumed = if rc.pos < avail_len {
            rc.pos
        } else {
            avail_len
        };
        let overrun = rc.overrun;
        z.consume_window(consumed);
        d.consumed += consumed as i64;
        if *packed >= 0 {
            *packed -= consumed as i64;
        }
        if d.check_dict == 0 && d.processed >= d.dict_size {
            d.check_dict = d.dict_size;
        }
        if overrun {
            match refill_err {
                Some(err) => {
                    if !input_ended(err) {
                        return Err(io_error(err));
                    }
                }
                None => {}
            }
            return Err(general_error(General_Error::Stream_Too_Short));
        }
        if eos {
            return Ok(true);
        }
    }
}

fn decode_end_marker(d: &mut Decoder, z: &mut Context, ignore_code: bool) -> Result<bool, Error> {
    if !z.is_memory_context() {
        let refill = z.refill_window(REQUIRED_INPUT_MAX);
        match refill {
            Ok(()) => {}
            Err(err) => {
                if !input_ended(err) {
                    return Err(io_error(err));
                }
            }
        }
    }
    let len = z.window_len();
    let state = d.state;
    let props = d.props;
    let processed = d.processed;
    let mut rc = Rc {
        range_: d.range_,
        code: d.code,
        src: z.window_slice(),
        pos: 0,
        end: len,
        overrun: false,
    };
    let pos_state = ((processed & ((1u32 << props.pb) - 1)) << 4) as usize;
    let probs: &mut [u16] = &mut d.probs;
    let is_match_idx = IS_MATCH + pos_state + state as usize;
    if rc_bit::<true>(&mut rc, probs, is_match_idx) == 0 {
        return Ok(false);
    }
    if rc_bit::<true>(&mut rc, probs, IS_REP + state as usize) != 0 {
        return Ok(false);
    }
    let mut len_probs = &mut probs[LEN_CODER..];
    let length = decode_len::<true>(&mut rc, &mut len_probs, pos_state);
    let distance = decode_distance::<true>(&mut rc, probs, length);
    rc_normalize::<true>(&mut rc);
    if rc.overrun || distance != 0xFFFF_FFFF || (rc.code != 0 && !ignore_code) {
        return Ok(false);
    }
    let pos = rc.pos;
    z.consume_window(pos);
    d.consumed += pos as i64;
    d.marker = length;
    return Ok(true);
}

pub(crate) fn rc_init(d: &mut Decoder, z: &mut Context) -> Result<(), Error> {
    let mut buf = [0u8; RC_INIT_SIZE];
    let result = z.read_slice(&mut buf[..]);
    match result {
        Ok(()) => {}
        Err(err) => return Err(input_error(err)),
    }
    d.consumed += RC_INIT_SIZE as i64;
    if buf[0] != 0 {
        return Err(lzma_error(LZMA_Error::Corrupt_Range_Coder));
    }
    d.code = ((buf[1] as u32) << 24)
        | ((buf[2] as u32) << 16)
        | ((buf[3] as u32) << 8)
        | (buf[4] as u32);
    d.range_ = 0xFFFF_FFFF;
    if d.check_dict == 0 && d.processed == 0 && d.code >= BAD_REP_CODE {
        return Err(lzma_error(LZMA_Error::Corrupt_Range_Coder));
    }
    return Ok(());
}

pub(crate) fn decoder_init(d: &mut Decoder, props: Properties, lc_lp: usize) -> Result<(), Error> {
    d.props = props;
    d.dict_size = if props.dict_size > DICT_SIZE_MIN {
        props.dict_size
    } else {
        DICT_SIZE_MIN
    };
    let count = NUM_BASE_PROBS + (LITERAL_CODER_SIZE << lc_lp);
    d.probs = Vec::new();
    d.probs.resize(count, 0);
    d.processed = 0;
    d.check_dict = 0;
    d.remain = 0;
    return Ok(());
}

pub(crate) fn decoder_reset_state(d: &mut Decoder) {
    let n = num_probs(d.props.lc, d.props.lp);
    let mut i: usize = 0;
    while i < n && i < d.probs.len() {
        d.probs[i] = PROB_INIT;
        i += 1;
    }
    d.reps = [1, 1, 1, 1];
    d.state = 0;
    d.remain = 0;
    return;
}

pub(crate) fn lzma_finish(
    d: &mut Decoder,
    z: &mut Context,
    o: &mut Output<'_>,
    size: i64,
    eos: bool,
    ignore_code: bool,
) -> Result<(), Error> {
    if eos {
        if d.code != 0 && !ignore_code {
            return Err(lzma_error(LZMA_Error::Corrupt_Range_Coder));
        }
        if size >= 0 && (o.base + o.written) as i64 != size {
            return Err(general_error(General_Error::Size_Mismatch));
        }
        return Ok(());
    }
    let overflow: Error;
    if size >= 0 {
        overflow = general_error(General_Error::Size_Mismatch);
    } else {
        overflow = general_error(General_Error::Output_Too_Short);
    }
    if d.remain != 0 {
        return Err(overflow);
    }
    if size >= 0 && d.code == 0 {
        return Ok(());
    }
    let marker = decode_end_marker(d, z, ignore_code);
    match marker {
        Ok(true) => return Ok(()),
        Ok(false) => return Err(overflow),
        Err(err) => return Err(err),
    }
}

pub(crate) fn lzma2_run(
    d: &mut Decoder,
    z: &mut Context,
    o: &mut Output<'_>,
    size: i64,
) -> Result<(), Error> {
    let mut s = LZMA2_State::default();
    s.need_init = LZMA2_CONTROL_RESET_DICT;
    let fill = lzma2_fill(d, z, o, &mut s, size);
    match fill {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if !s.done {
        if size >= 0 {
            return Err(general_error(General_Error::Size_Mismatch));
        }
        return Err(general_error(General_Error::Output_Too_Short));
    }
    return Ok(());
}

pub(crate) fn lzma2_fill(
    d: &mut Decoder,
    z: &mut Context,
    o: &mut Output<'_>,
    s: &mut LZMA2_State,
    size: i64,
) -> Result<(), Error> {
    let target: usize;
    if size >= 0 {
        target = size as usize;
    } else {
        target = o.end;
    }
    let overflow: Error;
    if size >= 0 {
        overflow = general_error(General_Error::Size_Mismatch);
    } else {
        overflow = general_error(General_Error::Output_Too_Short);
    }
    while !s.done {
        match s.chunk {
            LZMA2_Chunk::Copy => {
                while o.base + o.written < s.chunk_end {
                    if o.written >= o.limit {
                        return Ok(());
                    }
                    let report_needed = match &o.progress {
                        Some(p) => (o.base + o.written) as i64 >= p.mark,
                        None => false,
                    };
                    if report_needed {
                        let report = progress_report(d, o);
                        match report {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    let total = o.base + o.written;
                    let mut n = s.chunk_end - total;
                    let room = o.limit - o.written;
                    if room < n {
                        n = room;
                    }
                    let mark_room = match &o.progress {
                        Some(p) => {
                            let m = p.mark - o.base as i64;
                            if m <= 0 {
                                0
                            } else {
                                m as usize
                            }
                        }
                        None => usize::MAX,
                    };
                    if mark_room > o.written {
                        let diff = mark_room - o.written;
                        if diff < n {
                            n = diff;
                        }
                    } else {
                        n = 0;
                    }
                    if n == 0 {
                        continue;
                    }
                    let ensure = output_ensure(o, o.written + n);
                    match ensure {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    let read_res = z.read_slice(&mut o.buf[o.written..o.written + n]);
                    match read_res {
                        Ok(()) => {}
                        Err(err) => return Err(input_error(err)),
                    }
                    d.consumed += n as i64;
                    if d.check_dict == 0 && d.dict_size.wrapping_sub(d.processed) <= n as u32 {
                        d.check_dict = d.dict_size;
                    }
                    d.processed = d.processed.wrapping_add(n as u32);
                    o.written += n;
                }
                s.chunk = LZMA2_Chunk::None;
            }
            LZMA2_Chunk::LZMA => {
                let mut packed = s.packed;
                let eos = decode_segment(d, z, o, s.chunk_end, &mut packed);
                s.packed = packed;
                let eos_value = match eos {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if !eos_value && o.base + o.written < s.chunk_end && o.written >= o.limit {
                    return Ok(());
                }
                if eos_value
                    || o.base + o.written != s.chunk_end
                    || d.remain != 0
                    || d.code != 0
                    || s.packed != 0
                {
                    return Err(lzma_error(LZMA_Error::Invalid_Chunk));
                }
                s.chunk = LZMA2_Chunk::None;
            }
            LZMA2_Chunk::None => {
                let control_res = z.read_u8();
                let control = match control_res {
                    Ok(value) => value,
                    Err(err) => return Err(input_error(err)),
                };
                d.consumed += 1;
                if control == 0 {
                    if size >= 0 && (o.base + o.written) as i64 != size {
                        return Err(general_error(General_Error::Size_Mismatch));
                    }
                    s.done = true;
                    continue;
                }
                let current = o.base + o.written;
                if control < LZMA2_CONTROL_LZMA {
                    if control == LZMA2_CONTROL_COPY_RESET_DICT {
                        s.need_init = LZMA2_CONTROL_SET_PROPS;
                    } else if control > LZMA2_CONTROL_COPY
                        || s.need_init == LZMA2_CONTROL_RESET_DICT
                    {
                        return Err(lzma_error(LZMA_Error::Invalid_Chunk));
                    }
                    let mut header = [0u8; 2];
                    let read_res = z.read_slice(&mut header[..]);
                    match read_res {
                        Ok(()) => {}
                        Err(err) => return Err(input_error(err)),
                    }
                    d.consumed += 2;
                    let n = (((header[0] as usize) << 8) | header[1] as usize) + 1;
                    if control == LZMA2_CONTROL_COPY_RESET_DICT {
                        d.processed = 0;
                        d.check_dict = 0;
                    }
                    if current > target || n > target - current {
                        return Err(overflow);
                    }
                    s.chunk = LZMA2_Chunk::Copy;
                    s.chunk_end = current + n;
                    continue;
                }
                if control < s.need_init {
                    return Err(lzma_error(LZMA_Error::Invalid_Chunk));
                }
                s.need_init = 0;
                let mut header = [0u8; 4];
                let read_res = z.read_slice(&mut header[..]);
                match read_res {
                    Ok(()) => {}
                    Err(err) => return Err(input_error(err)),
                }
                d.consumed += 4;
                let unpacked = ((((control & 0x1F) as usize) << 16)
                    | ((header[0] as usize) << 8)
                    | header[1] as usize)
                    + 1;
                let packed_len = (((header[2] as usize) << 8) | header[3] as usize) + 1;
                if control >= LZMA2_CONTROL_SET_PROPS {
                    let b_res = z.read_u8();
                    let mut b = match b_res {
                        Ok(value) => value,
                        Err(err) => return Err(input_error(err)),
                    };
                    d.consumed += 1;
                    if b >= 9 * 5 * 5 {
                        return Err(lzma_error(LZMA_Error::Invalid_Properties));
                    }
                    let lc = b % 9;
                    b /= 9;
                    let lp = b % 5;
                    if lc + lp > LZMA2_LCLP_MAX {
                        return Err(lzma_error(LZMA_Error::Invalid_Properties));
                    }
                    d.props.lc = lc;
                    d.props.lp = lp;
                    d.props.pb = b / 5;
                }
                if control >= LZMA2_CONTROL_RESET_DICT {
                    d.processed = 0;
                    d.check_dict = 0;
                }
                if control >= LZMA2_CONTROL_RESET_STATE {
                    decoder_reset_state(d);
                }
                if current > target || unpacked > target - current {
                    return Err(overflow);
                }
                if packed_len < RC_INIT_SIZE {
                    return Err(lzma_error(LZMA_Error::Invalid_Chunk));
                }
                let init_res = rc_init(d, z);
                match init_res {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                s.packed = (packed_len - RC_INIT_SIZE) as i64;
                s.chunk = LZMA2_Chunk::LZMA;
                s.chunk_end = current + unpacked;
            }
        }
    }
    return Ok(());
}

fn decompress_lzma(
    z: &mut Context,
    output: &mut Vec<u8>,
    props: Properties,
    size: i64,
    options: &Compress_Options,
    total_in: i64,
    base_in: i64,
) -> Result<(), Error> {
    let lc_lp = props.lc as usize + props.lp as usize;
    if probs_memory(lc_lp) > memory_limit(options) {
        return Err(general_error(General_Error::Memory_Limit_Exceeded));
    }
    let max_output = output_limit(options);
    let mut o = output_begin(z, output, size, max_output);
    o.progress = progress_begin(options, total_in, base_in, size, 0);
    let mut d = Decoder::default();
    let mut result: Result<(), Error> = Ok(());
    let init_res = rc_init(&mut d, z);
    match init_res {
        Ok(()) => {
            let dec_res = decoder_init(&mut d, props, lc_lp);
            match dec_res {
                Ok(()) => {
                    decoder_reset_state(&mut d);
                    let target: usize;
                    if size >= 0 {
                        target = size as usize;
                    } else {
                        target = o.end;
                    }
                    let mut packed: i64 = -1;
                    let segment = decode_segment(&mut d, z, &mut o, target, &mut packed);
                    match segment {
                        Ok(eos) => {
                            let fin = lzma_finish(&mut d, z, &mut o, size, eos, false);
                            match fin {
                                Ok(()) => {
                                    let prog = progress_finish(&mut d, &mut o);
                                    match prog {
                                        Ok(()) => {}
                                        Err(err) => result = Err(err),
                                    }
                                }
                                Err(err) => result = Err(err),
                            }
                        }
                        Err(err) => result = Err(err),
                    }
                }
                Err(err) => result = Err(err),
            }
        }
        Err(err) => result = Err(err),
    }
    let written = o.written;
    output_end(&mut o);
    drop(o);
    z.bytes_written = written as i64;
    return result;
}

/// Decompresses a `.lzma` file from a byte slice into a dynamic array.
pub fn decompress_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let mut ctx = Context::init_context_from_slice(input);
    return decompress_from_context(&mut ctx, output, expected_output_size, options);
}

/// Decompresses a `.lzma` file from a context into `output`.
pub fn decompress_from_context(
    z: &mut Context,
    output: &mut Vec<u8>,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let check = check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let max_output = output_limit(&options);
    if expected_output_size > max_output as i64 {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    let total_in = progress_total_in(z, &options);
    let mut header = [0u8; HEADER_SIZE];
    let read_res = z.read_slice(&mut header[..]);
    match read_res {
        Ok(()) => {}
        Err(err) => return Err(input_error(err)),
    }
    let props = match decode_properties(&header[..PROPERTIES_SIZE]) {
        Ok(props) => props,
        Err(err) => return Err(err),
    };
    let mut size: u64 = 0;
    let mut i: usize = 0;
    while i < 8 {
        size |= (header[PROPERTIES_SIZE + i] as u64) << (8 * i as u32);
        i += 1;
    }
    let mut declared: i64 = -1;
    if size != UNKNOWN_SIZE {
        if expected_output_size >= 0 && expected_output_size as u64 != size {
            return Err(general_error(General_Error::Size_Mismatch));
        }
        if size > max_output as u64 {
            return Err(general_error(General_Error::Output_Too_Short));
        }
        declared = size as i64;
    } else if expected_output_size >= 0 {
        declared = expected_output_size;
    }
    return decompress_lzma(
        z,
        output,
        props,
        declared,
        &options,
        total_in,
        HEADER_SIZE as i64,
    );
}

/// Decompresses a raw LZMA stream from a byte slice into a dynamic array.
pub fn decompress_raw_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    props: Properties,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let mut ctx = Context::init_context_from_slice(input);
    return decompress_raw_from_context(&mut ctx, output, props, expected_output_size, options);
}

/// Decompresses a raw LZMA stream from a context into `output`.
pub fn decompress_raw_from_context(
    z: &mut Context,
    output: &mut Vec<u8>,
    props: Properties,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let check = check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if !valid_properties(props) {
        return Err(lzma_error(LZMA_Error::Invalid_Properties));
    }
    let expected = declared_size(expected_output_size, -1);
    let max_output = output_limit(&options);
    if expected > max_output as i64 {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    let total_in = progress_total_in(z, &options);
    return decompress_lzma(z, output, props, expected, &options, total_in, 0);
}

/// Decompresses a raw LZMA2 stream from a byte slice into a dynamic array.
pub fn decompress_lzma2_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    dict_size: u32,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let mut ctx = Context::init_context_from_slice(input);
    return decompress_lzma2_from_context(
        &mut ctx,
        output,
        dict_size,
        expected_output_size,
        options,
    );
}

/// Decompresses a raw LZMA2 stream from a context into `output`.
pub fn decompress_lzma2_from_context(
    z: &mut Context,
    output: &mut Vec<u8>,
    dict_size: u32,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let check = check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let expected = declared_size(expected_output_size, -1);
    let max_output = output_limit(&options);
    if expected > max_output as i64 {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    if probs_memory(LZMA2_LCLP_MAX as usize) > memory_limit(&options) {
        return Err(general_error(General_Error::Memory_Limit_Exceeded));
    }
    let total_in = progress_total_in(z, &options);
    let mut d = Decoder::default();
    let props = Properties {
        lc: LZMA2_LCLP_MAX,
        lp: 0,
        pb: 0,
        dict_size,
    };
    let init_res = decoder_init(&mut d, props, LZMA2_LCLP_MAX as usize);
    match init_res {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut o = output_begin(z, output, expected, max_output);
    o.progress = progress_begin(&options, total_in, 0, expected, 0);
    let mut result: Result<(), Error> = Ok(());
    let run = lzma2_run(&mut d, z, &mut o, expected);
    match run {
        Ok(()) => {
            let prog = progress_finish(&mut d, &mut o);
            match prog {
                Ok(()) => {}
                Err(err) => result = Err(err),
            }
        }
        Err(err) => result = Err(err),
    }
    let written = o.written;
    output_end(&mut o);
    drop(o);
    z.bytes_written = written as i64;
    return result;
}

/// Decompresses a raw LZMA2 stream from the start of a byte slice, appending it to a dynamic array.
/// Returns the number of input bytes consumed.
pub fn decompress_lzma2_append(
    dec: &mut LZMA2_Decoder,
    output: &mut Vec<u8>,
    input: &[u8],
    dict_size: u32,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<usize, Error> {
    let check = check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let max_output = output_limit(&options);
    let start = output.len();
    if start > max_output {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    let expected_size = declared_size(expected_output_size, -1);
    if expected_size > (max_output - start) as i64 {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    if dec.probs.is_empty() {
        if probs_memory(LZMA2_LCLP_MAX as usize) > memory_limit(&options) {
            return Err(general_error(General_Error::Memory_Limit_Exceeded));
        }
        let count = NUM_BASE_PROBS + (LITERAL_CODER_SIZE << LZMA2_LCLP_MAX as usize);
        dec.probs.resize(count, 0);
    }
    let probs = std::mem::take(&mut dec.probs);
    let mut d = Decoder::default();
    d.probs = probs;
    d.props = Properties {
        lc: LZMA2_LCLP_MAX,
        lp: 0,
        pb: 0,
        dict_size: 0,
    };
    d.dict_size = if dict_size > DICT_SIZE_MIN {
        dict_size
    } else {
        DICT_SIZE_MIN
    };
    let mut z = Context::init_context_from_slice(input);
    let mut o = Output {
        buf: output,
        written: start,
        limit: max_output,
        base: 0,
        end: max_output,
        progress: None,
    };
    let size: i64;
    if expected_size >= 0 {
        size = start as i64 + expected_size;
    } else {
        size = -1;
    }
    o.progress = progress_begin(&options, input.len() as i64, 0, size, start);
    let mut result: Result<(), Error> = Ok(());
    let run = lzma2_run(&mut d, &mut z, &mut o, size);
    match run {
        Ok(()) => {
            let prog = progress_finish(&mut d, &mut o);
            match prog {
                Ok(()) => {}
                Err(err) => result = Err(err),
            }
        }
        Err(err) => result = Err(err),
    }
    let written = o.written;
    output_end(&mut o);
    drop(o);
    d.probs = std::mem::take(&mut d.probs);
    dec.probs = d.probs;
    let consumed = input.len() - z.window_len();
    let _ = written;
    match result {
        Ok(()) => return Ok(consumed),
        Err(err) => return Err(err),
    }
}

/// Alias of [`decompress_from_bytes`] for dynamic output.
pub fn decompress(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    return decompress_from_bytes(output, input, expected_output_size, options);
}

/// Alias of [`decompress_raw_from_bytes`] for dynamic output.
pub fn decompress_raw(
    output: &mut Vec<u8>,
    input: &[u8],
    props: Properties,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    return decompress_raw_from_bytes(output, input, props, expected_output_size, options);
}

/// Alias of [`decompress_lzma2_from_bytes`] for dynamic output.
pub fn decompress_lzma2(
    output: &mut Vec<u8>,
    input: &[u8],
    dict_size: u32,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    return decompress_lzma2_from_bytes(output, input, dict_size, expected_output_size, options);
}
