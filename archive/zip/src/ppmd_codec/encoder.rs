//! PPMd encoders (var.H and var.I) and the public compress/writer surface.

use crate::ppmd_codec::common::{
    memory_limit, output_grow_capacity, output_limit, output_reservation, report_progress,
    report_to_sink, Error, General_Error, Options, PPMd_Error, Progress_Sink, Properties, Variant,
    CHUNK_SIZE, MEMORY_MAX,
};
use crate::ppmd_codec::io;
use crate::ppmd_codec::model_common::{
    get_mean, hi_bits_flag_3, see_update, Coder_I, Encoder_H, BIN_SCALE, BOT_I, EXP_ESCAPE,
    INT_BITS, SYM_END, TOP_7Z, TOP_I,
};
use crate::ppmd_codec::model_h::{
    bin_summ_index as h_bin_summ_index, make_esc_freq as h_make_esc_freq, update1 as h_update1,
    update1_0 as h_update1_0, update2 as h_update2, update_bin as h_update_bin, Model_H,
};
use crate::ppmd_codec::model_i::{
    bin_summ_index as i_bin_summ_index, make_esc_freq as i_make_esc_freq, update1 as i_update1,
    update1_0 as i_update1_0, update2 as i_update2, update_bin as i_update_bin, Model_I,
};

enum Target<'a> {
    Slice(&'a mut [u8]),
    Dynamic(&'a mut Vec<u8>),
    Stream {
        buffer: &'a mut [u8],
        writer: &'a mut dyn io::Writer,
    },
}

struct Sink<'a> {
    target: Target<'a>,
    pos: usize,
    cap: usize,
    limit: usize,
    flushed: i64,
    stop: bool,
    full: bool,
    err: Option<Error>,
}

impl<'a> Sink<'a> {
    fn new_slice(data: &'a mut [u8], limit: usize) -> Sink<'a> {
        return Sink {
            target: Target::Slice(data),
            pos: 0,
            cap: limit,
            limit,
            flushed: 0,
            stop: false,
            full: false,
            err: None,
        };
    }

    fn new_dynamic(data: &'a mut Vec<u8>, limit: usize) -> Sink<'a> {
        let cap = data.len();
        return Sink {
            target: Target::Dynamic(data),
            pos: 0,
            cap,
            limit,
            flushed: 0,
            stop: false,
            full: false,
            err: None,
        };
    }

    fn grow(&mut self) -> bool {
        match &mut self.target {
            Target::Slice(_) => {
                self.full = true;
                self.stop = true;
                return false;
            }
            Target::Dynamic(data) => {
                if self.full || self.pos >= self.limit {
                    self.full = true;
                    self.stop = true;
                    return false;
                }
                let capacity = output_grow_capacity(self.cap, self.pos + 1, self.limit);
                data.resize(capacity, 0);
                self.cap = data.len();
                return true;
            }
            Target::Stream { buffer, writer } => {
                if self.err.is_some() {
                    return false;
                }
                let result = io::write_full(&mut **writer, &buffer[..self.pos]);
                match result.1 {
                    Ok(()) => {}
                    Err(err) => {
                        self.err = Some(Error::IO(err));
                        self.stop = true;
                        return false;
                    }
                }
                self.flushed += self.pos as i64;
                self.pos = 0;
                self.stop = true;
                return self.cap > 0;
            }
        }
    }

    fn byte(&mut self, b: u8) {
        if self.pos < self.cap || self.grow() {
            match &mut self.target {
                Target::Slice(data) => {
                    data[self.pos] = b;
                }
                Target::Dynamic(data) => {
                    if self.pos >= data.len() {
                        data.resize(self.pos + 1, 0);
                    }
                    data[self.pos] = b;
                }
                Target::Stream { buffer, .. } => {
                    buffer[self.pos] = b;
                }
            }
            self.pos += 1;
        }
        return;
    }

    fn flush_stream(&mut self) -> Result<(), Error> {
        if self.pos == 0 {
            return Ok(());
        }
        match &mut self.target {
            Target::Stream { buffer, writer } => {
                let result = io::write_full(&mut **writer, &buffer[..self.pos]);
                match result.1 {
                    Ok(()) => {}
                    Err(err) => return Err(Error::IO(err)),
                }
                self.flushed += self.pos as i64;
                self.pos = 0;
                return Ok(());
            }
            Target::Slice(_) => return Ok(()),
            Target::Dynamic(_) => return Ok(()),
        }
    }
}

#[inline(always)]
fn h_shift_low(rc: &mut Encoder_H, w: &mut Sink) {
    if (rc.low as u32) < 0xFF00_0000 || (rc.low >> 32) != 0 {
        let mut temp = rc.cache;
        let high = (rc.low >> 32) as u8;
        loop {
            w.byte(temp.wrapping_add(high));
            temp = 0xFF;
            rc.cache_size -= 1;
            if rc.cache_size == 0 {
                break;
            }
        }
        rc.cache = ((rc.low as u32) >> 24) as u8;
    }
    rc.cache_size += 1;
    rc.low = ((rc.low as u32) << 8) as u64;
    return;
}

#[inline(always)]
fn h_enc_norm_1(rc: &mut Encoder_H, w: &mut Sink) {
    if rc.range_ < TOP_7Z {
        rc.range_ <<= 8;
        h_shift_low(rc, w);
    }
    return;
}

#[inline(always)]
fn h_enc_norm(rc: &mut Encoder_H, w: &mut Sink) {
    if rc.range_ < TOP_7Z {
        rc.range_ <<= 8;
        h_shift_low(rc, w);
        if rc.range_ < TOP_7Z {
            rc.range_ <<= 8;
            h_shift_low(rc, w);
        }
    }
    return;
}

#[inline(always)]
fn h_rc_encode(rc: &mut Encoder_H, start: u32, size: u32) {
    rc.low = rc.low.wrapping_add((start as u64) * (rc.range_ as u64));
    rc.range_ *= size;
    return;
}

#[inline(always)]
fn h_encode_symbol(p: &mut Model_H, rc: &mut Encoder_H, w: &mut Sink, symbol: i32) {
    let mut char_mask = [0xFFu8; 256];
    let mut mc = p.min_context;
    if p.num_stats(mc) != 1 {
        let s_off = p.stats(mc);
        rc.range_ /= p.summ_freq(mc);
        if p.sa.get_state(s_off).symbol as i32 == symbol {
            let freq = p.sa.get_state(s_off).freq as u32;
            h_rc_encode(rc, 0, freq);
            h_enc_norm(rc, w);
            p.found_state = s_off;
            h_update1_0(p);
            return;
        }
        p.prev_success = 0;
        let mut sum = p.sa.get_state(s_off).freq as u32;
        let n = p.num_stats(mc) as usize;
        let mut k: usize = 1;
        while k < n {
            let off = s_off + k * 6;
            if p.sa.get_state(off).symbol as i32 == symbol {
                let freq = p.sa.get_state(off).freq as u32;
                h_rc_encode(rc, sum, freq);
                h_enc_norm(rc, w);
                p.found_state = off;
                h_update1(p);
                return;
            }
            sum += p.sa.get_state(off).freq as u32;
            k += 1;
        }
        h_rc_encode(rc, sum, p.summ_freq(mc) - sum);
        let fs_sym = p.sa.get_state(p.found_state).symbol;
        p.hi_bits_flag = hi_bits_flag_3(fs_sym);
        p.mask_all(&mut char_mask, s_off, n);
    } else {
        let (row, col) = h_bin_summ_index(p);
        let prob = p.bin_summ[row][col];
        let s_off = Model_H::one_state(mc);
        let mut pr = prob as u32;
        let bound = (rc.range_ >> 14) * pr;
        pr -= get_mean(pr);
        if p.sa.get_state(s_off).symbol as i32 == symbol {
            p.bin_summ[row][col] = (pr + (1 << INT_BITS)) as u16;
            rc.range_ = bound;
            h_enc_norm_1(rc, w);
            h_update_bin(p, s_off);
            return;
        }
        p.bin_summ[row][col] = pr as u16;
        p.init_esc = EXP_ESCAPE[(pr >> 10) as usize] as u32;
        rc.low = rc.low.wrapping_add(bound as u64);
        rc.range_ -= bound;
        let sym = p.sa.get_state(s_off).symbol;
        for i in 0..256 {
            char_mask[i] = 0xFF;
        }
        char_mask[sym as usize] = 0;
        p.prev_success = 0;
    }

    loop {
        h_enc_norm(rc, w);
        mc = p.min_context;
        let num_masked = p.num_stats(mc);
        loop {
            p.order_fall += 1;
            if p.suffix(mc) == 0 {
                return;
            }
            mc = p.suffix(mc);
            if p.num_stats(mc) != num_masked {
                break;
            }
        }
        p.min_context = mc;
        let esc = h_make_esc_freq(p, num_masked);
        let see_ref = esc.0;
        let esc_freq = esc.1;
        let s_off = p.stats(mc);
        let n = p.num_stats(mc) as usize;
        let mut sum: u32 = 0;
        let mut k: usize = 0;
        while k < n {
            let off = s_off + k * 6;
            let cur = p.sa.get_state(off).symbol;
            if cur as i32 == symbol {
                let low = sum;
                let freq = p.sa.get_state(off).freq as u32;
                let mut see = p.get_see(see_ref);
                see_update(&mut see);
                p.set_see(see_ref, see);
                p.found_state = off;
                sum += esc_freq;
                let mut j = k;
                while j < n {
                    let joff = s_off + j * 6;
                    let jsym = p.sa.get_state(joff).symbol;
                    sum += (p.sa.get_state(joff).freq as u32) & (char_mask[jsym as usize] as u32);
                    j += 1;
                }
                rc.range_ /= sum;
                h_rc_encode(rc, low, freq);
                h_enc_norm(rc, w);
                h_update2(p);
                return;
            }
            sum += (p.sa.get_state(off).freq as u32) & (char_mask[cur as usize] as u32);
            k += 1;
        }
        let total = sum + esc_freq;
        let mut see = p.get_see(see_ref);
        see.summ = (see.summ as u32 + total) as u16;
        p.set_see(see_ref, see);
        rc.range_ /= total;
        h_rc_encode(rc, sum, esc_freq);
        p.mask_all(&mut char_mask, s_off, n);
    }
}

#[inline(always)]
fn i_enc_norm(rc: &mut Coder_I, w: &mut Sink) {
    loop {
        if (rc.low ^ rc.low.wrapping_add(rc.range_)) >= TOP_I {
            if rc.range_ >= BOT_I {
                break;
            }
            rc.range_ = (0u32.wrapping_sub(rc.low)) & (BOT_I - 1);
        }
        w.byte((rc.low >> 24) as u8);
        rc.range_ <<= 8;
        rc.low <<= 8;
    }
    return;
}

#[inline(always)]
fn i_rc_encode(rc: &mut Coder_I, start: u32, size: u32, total: u32) {
    rc.range_ /= total;
    rc.low = rc.low.wrapping_add(start.wrapping_mul(rc.range_));
    rc.range_ *= size;
    return;
}

#[inline(always)]
fn i_encode_symbol(p: &mut Model_I, rc: &mut Coder_I, w: &mut Sink, symbol: i32) {
    let mut char_mask = [0xFFu8; 256];
    let mut mc = p.min_context;
    if p.num_stats(mc) != 0 {
        let s_off = p.stats(mc);
        let summ_freq = u32::min(p.summ_freq(mc), rc.range_);
        if p.sa.get_state(s_off).symbol as i32 == symbol {
            let freq = p.sa.get_state(s_off).freq as u32;
            i_rc_encode(rc, 0, freq, summ_freq);
            i_enc_norm(rc, w);
            p.found_state = s_off;
            i_update1_0(p);
            return;
        }
        p.prev_success = 0;
        let mut sum = p.sa.get_state(s_off).freq as u32;
        let n = p.num_stats(mc) as usize + 1;
        let mut k: usize = 1;
        while k < n {
            let off = s_off + k * 6;
            if p.sa.get_state(off).symbol as i32 == symbol {
                let freq = p.sa.get_state(off).freq as u32;
                i_rc_encode(rc, sum, freq, summ_freq);
                i_enc_norm(rc, w);
                p.found_state = off;
                i_update1(p);
                return;
            }
            sum += p.sa.get_state(off).freq as u32;
            k += 1;
        }
        i_rc_encode(rc, sum, summ_freq.wrapping_sub(sum), summ_freq);
        p.mask_all(&mut char_mask, s_off, n);
    } else {
        let s_off = Model_I::one_state(mc);
        let (row, col) = i_bin_summ_index(p);
        let prob = p.bin_summ[row][col];
        let mut pr = prob as u32;
        let bound = (rc.range_ >> 14) * pr;
        pr -= get_mean(pr);
        if p.sa.get_state(s_off).symbol as i32 == symbol {
            p.bin_summ[row][col] = (pr + (1 << INT_BITS)) as u16;
            rc.range_ = bound;
            i_enc_norm(rc, w);
            i_update_bin(p, s_off);
            return;
        }
        p.bin_summ[row][col] = pr as u16;
        p.init_esc = EXP_ESCAPE[(pr >> 10) as usize] as u32;
        rc.low = rc.low.wrapping_add(bound);
        rc.range_ = (rc.range_ & !(BIN_SCALE - 1)).wrapping_sub(bound);
        let sym = p.sa.get_state(s_off).symbol;
        for i in 0..256 {
            char_mask[i] = 0xFF;
        }
        char_mask[sym as usize] = 0;
        p.prev_success = 0;
    }

    loop {
        i_enc_norm(rc, w);
        mc = p.min_context;
        let num_masked = p.num_stats(mc);
        loop {
            p.order_fall += 1;
            if p.suffix(mc) == 0 {
                return;
            }
            mc = p.suffix(mc);
            if p.num_stats(mc) != num_masked {
                break;
            }
        }
        p.min_context = mc;
        let esc = i_make_esc_freq(p, num_masked);
        let see_ref = esc.0;
        let esc_freq = esc.1;
        let s_off = p.stats(mc);
        let n = p.num_stats(mc) as usize + 1;
        let mut sum: u32 = 0;
        let mut k: usize = 0;
        while k < n {
            let off = s_off + k * 6;
            let cur = p.sa.get_state(off).symbol;
            if cur as i32 == symbol {
                let low = sum;
                let freq = p.sa.get_state(off).freq as u32;
                let mut see = p.get_see(see_ref);
                see_update(&mut see);
                p.set_see(see_ref, see);
                p.found_state = off;
                sum += esc_freq;
                let mut j = k;
                while j < n {
                    let joff = s_off + j * 6;
                    let jsym = p.sa.get_state(joff).symbol;
                    sum += (p.sa.get_state(joff).freq as u32) & (char_mask[jsym as usize] as u32);
                    j += 1;
                }
                sum = u32::min(sum, rc.range_);
                i_rc_encode(rc, low, freq, sum);
                i_enc_norm(rc, w);
                i_update2(p);
                return;
            }
            sum += (p.sa.get_state(off).freq as u32) & (char_mask[cur as usize] as u32);
            k += 1;
        }
        let mut total = sum.wrapping_add(esc_freq);
        let mut see = p.get_see(see_ref);
        see.summ = (see.summ as u32 + total) as u16;
        p.set_see(see_ref, see);
        total = u32::min(total, rc.range_);
        i_rc_encode(rc, sum, total.wrapping_sub(sum), total);
        p.mask_all(&mut char_mask, s_off, n);
    }
}

fn encode_input_h(m: &mut Model_H, rc: &mut Encoder_H, w: &mut Sink, input: &[u8]) -> usize {
    let mut r = *rc;
    let mut result: usize = input.len();
    let mut i: usize = 0;
    while i < input.len() {
        h_encode_symbol(m, &mut r, w, input[i] as i32);
        if w.stop {
            result = i + 1;
            break;
        }
        i += 1;
    }
    *rc = r;
    return result;
}

fn encode_input_i(m: &mut Model_I, rc: &mut Coder_I, w: &mut Sink, input: &[u8]) -> usize {
    let mut r = *rc;
    let mut result: usize = input.len();
    let mut i: usize = 0;
    while i < input.len() {
        i_encode_symbol(m, &mut r, w, input[i] as i32);
        if w.stop {
            result = i + 1;
            break;
        }
        i += 1;
    }
    *rc = r;
    return result;
}

fn encode_end_h(m: &mut Model_H, rc: &mut Encoder_H, w: &mut Sink, end_marker: bool) {
    if end_marker {
        h_encode_symbol(m, rc, w, SYM_END);
    }
    let mut i: usize = 0;
    while i < 5 {
        h_shift_low(rc, w);
        i += 1;
    }
    return;
}

fn encode_end_i(m: &mut Model_I, rc: &mut Coder_I, w: &mut Sink, end_marker: bool) {
    if end_marker {
        i_encode_symbol(m, rc, w, SYM_END);
    }
    let mut i: usize = 0;
    while i < 4 {
        w.byte((rc.low >> 24) as u8);
        rc.low <<= 8;
        i += 1;
    }
    return;
}

fn encode_all_h(
    m: &mut Model_H,
    rc: &mut Encoder_H,
    w: &mut Sink,
    input: &[u8],
    end_marker: bool,
    options: &mut Options,
) -> Result<(), Error> {
    let mut step = input.len();
    if options.progress.is_some() {
        let interval = crate::ppmd_codec::common::progress_interval(options);
        if interval < step {
            step = interval;
        }
    }
    let mut done: usize = 0;
    while done < input.len() {
        let take = usize::min(step, input.len() - done);
        done += encode_input_h(m, rc, w, &input[done..done + take]);
        if w.stop {
            return Ok(());
        }
        match report_progress(options, done as i64, w.pos as i64, input.len() as i64, -1) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    encode_end_h(m, rc, w, end_marker);
    return Ok(());
}

fn encode_all_i(
    m: &mut Model_I,
    rc: &mut Coder_I,
    w: &mut Sink,
    input: &[u8],
    end_marker: bool,
    options: &mut Options,
) -> Result<(), Error> {
    let mut step = input.len();
    if options.progress.is_some() {
        let interval = crate::ppmd_codec::common::progress_interval(options);
        if interval < step {
            step = interval;
        }
    }
    let mut done: usize = 0;
    while done < input.len() {
        let take = usize::min(step, input.len() - done);
        done += encode_input_i(m, rc, w, &input[done..done + take]);
        if w.stop {
            return Ok(());
        }
        match report_progress(options, done as i64, w.pos as i64, input.len() as i64, -1) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    encode_end_i(m, rc, w, end_marker);
    return Ok(());
}

fn encode_with_options(
    w: &mut Sink,
    input: &[u8],
    props: Properties,
    end_marker: bool,
    options: &mut Options,
) -> Result<(), Error> {
    if options.max_output_size < 0 || options.max_memory < 0 || options.progress_interval < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let order_max = if props.variant == Variant::H {
        crate::ppmd_codec::common::H_ORDER_MAX
    } else {
        crate::ppmd_codec::common::I_ORDER_MAX
    };
    if props.order < crate::ppmd_codec::common::ORDER_MIN || props.order > order_max {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    if props.mem_size < crate::ppmd_codec::common::MEM_SIZE_MIN
        || props.mem_size > crate::ppmd_codec::common::MEM_SIZE_MAX
    {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    if props.variant == Variant::H
        && props.restore != crate::ppmd_codec::common::Restore_Method::Restart
    {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    if props.variant == Variant::I {
        match props.restore {
            crate::ppmd_codec::common::Restore_Method::Freeze => {
                return Err(Error::PPMd(PPMd_Error::Unsupported_Restore_Method));
            }
            crate::ppmd_codec::common::Restore_Method::Cut_Off => {
                if props.mem_size < crate::ppmd_codec::common::CUT_OFF_MEM_SIZE_MIN {
                    return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
                }
            }
            crate::ppmd_codec::common::Restore_Method::Restart => {}
        }
    }
    if props.mem_size as u64 > u64::min(memory_limit(options) as u64, MEMORY_MAX as u64) {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    match props.variant {
        Variant::H => {
            let mut m = match Model_H::new(props) {
                Ok(m) => m,
                Err(err) => return Err(err),
            };
            let mut rc = Encoder_H {
                low: 0,
                range_: 0xFFFF_FFFF,
                cache: 0,
                cache_size: 1,
            };
            match encode_all_h(&mut m, &mut rc, w, input, end_marker, options) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        Variant::I => {
            let mut m = match Model_I::new(props) {
                Ok(m) => m,
                Err(err) => return Err(err),
            };
            let mut rc = Coder_I {
                low: 0,
                range_: 0xFFFF_FFFF,
                code: 0,
            };
            match encode_all_i(&mut m, &mut rc, w, input, end_marker, options) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    if let Some(err) = w.err {
        return Err(err);
    }
    if w.full {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    return Ok(());
}

/// Compresses a byte slice into a fixed buffer, returning the bytes written.
pub fn compress_to_slice(
    output: &mut [u8],
    input: &[u8],
    props: Properties,
    end_marker: bool,
    options: Options,
) -> Result<usize, Error> {
    let mut limit = output.len();
    if options.max_output_size > 0 && (options.max_output_size as usize) < limit {
        limit = options.max_output_size as usize;
    }
    let mut sink = Sink::new_slice(output, limit);
    let mut opts = options;
    match encode_with_options(&mut sink, input, props, end_marker, &mut opts) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return Ok(sink.pos);
}

/// Compresses a byte slice into a dynamic array, replacing its contents.
pub fn compress_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    props: Properties,
    end_marker: bool,
    options: Options,
) -> Result<(), Error> {
    if options.max_output_size < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let limit = output_limit(&options);
    let reservation = usize::min(
        output_reservation(input.len() as isize / 2 + 64, -1, input.len() as isize),
        limit,
    );
    output.clear();
    output.resize(reservation, 0);
    let mut sink = Sink::new_dynamic(output, limit);
    let mut opts = options;
    let result = encode_with_options(&mut sink, input, props, end_marker, &mut opts);
    match result {
        Err(err) => {
            output.clear();
            return Err(err);
        }
        Ok(()) => {}
    }
    let written = sink.pos;
    drop(sink);
    output.truncate(written);
    return Ok(());
}

/// A streaming PPMd encoder; set it up with `writer_init`.
pub struct Writer<'a, 'p> {
    pub(crate) model_h: Option<Box<Model_H>>,
    pub(crate) model_i: Option<Box<Model_I>>,
    rc_h: Encoder_H,
    rc_i: Coder_I,
    pub(crate) window: Vec<u8>,
    writer: Option<&'a mut dyn io::Writer>,
    sink_pos: usize,
    sink_flushed: i64,
    sink_err: Option<Error>,
    progress: Option<&'p mut dyn Progress_Sink>,
    total_in: i64,
    end_marker: bool,
    finished: bool,
    /// The sticky error, if any.
    pub err: Option<Error>,
}

impl<'a, 'p> Default for Writer<'a, 'p> {
    fn default() -> Self {
        return Writer {
            model_h: None,
            model_i: None,
            rc_h: Encoder_H::default(),
            rc_i: Coder_I::default(),
            window: Vec::new(),
            writer: None,
            sink_pos: 0,
            sink_flushed: 0,
            sink_err: None,
            progress: None,
            total_in: 0,
            end_marker: false,
            finished: false,
            err: None,
        };
    }
}

fn check_props_basic(props: Properties) -> Result<(), Error> {
    let order_max = if props.variant == Variant::H {
        crate::ppmd_codec::common::H_ORDER_MAX
    } else {
        crate::ppmd_codec::common::I_ORDER_MAX
    };
    if props.order < crate::ppmd_codec::common::ORDER_MIN || props.order > order_max {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    if props.mem_size < crate::ppmd_codec::common::MEM_SIZE_MIN
        || props.mem_size > crate::ppmd_codec::common::MEM_SIZE_MAX
    {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    if props.variant == Variant::H
        && props.restore != crate::ppmd_codec::common::Restore_Method::Restart
    {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    if props.variant == Variant::I {
        match props.restore {
            crate::ppmd_codec::common::Restore_Method::Freeze => {
                return Err(Error::PPMd(PPMd_Error::Unsupported_Restore_Method));
            }
            crate::ppmd_codec::common::Restore_Method::Cut_Off => {
                if props.mem_size < crate::ppmd_codec::common::CUT_OFF_MEM_SIZE_MIN {
                    return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
                }
            }
            crate::ppmd_codec::common::Restore_Method::Restart => {}
        }
    }
    return Ok(());
}

/// Sets up a `Writer` that compresses to `w`.
pub fn writer_init<'a, 'p>(
    pw: &mut Writer<'a, 'p>,
    w: &'a mut dyn io::Writer,
    props: Properties,
    end_marker: bool,
    options: Options<'p>,
) -> Result<(), Error> {
    *pw = Writer::default();
    if options.max_output_size < 0
        || options.max_memory < 0
        || options.chunk_size < 0
        || options.progress_interval < 0
    {
        let err = Error::General(General_Error::Incompatible_Options);
        *pw = Writer::default();
        pw.err = Some(err);
        return Err(err);
    }
    match &options.buffer {
        Some(buffer) => {
            if buffer.len() == 0 {
                let err = Error::General(General_Error::Incompatible_Options);
                *pw = Writer::default();
                pw.err = Some(err);
                return Err(err);
            }
        }
        None => {}
    }
    if let Err(err) = check_props_basic(props) {
        *pw = Writer::default();
        pw.err = Some(err);
        return Err(err);
    }
    let window_size: usize = if options.buffer.is_some() {
        0
    } else if options.chunk_size > 0 {
        options.chunk_size as usize
    } else {
        CHUNK_SIZE
    };
    if props.mem_size as u64 > MEMORY_MAX as u64
        || props.mem_size as u64 + window_size as u64 > memory_limit(&options) as u64
    {
        let err = Error::General(General_Error::Memory_Limit_Exceeded);
        *pw = Writer::default();
        pw.err = Some(err);
        return Err(err);
    }
    let window: Vec<u8>;
    match options.buffer {
        Some(buffer) => {
            window = buffer;
        }
        None => {
            window = vec![0; window_size];
        }
    }
    let mut model_h: Option<Box<Model_H>> = None;
    let mut model_i: Option<Box<Model_I>> = None;
    match props.variant {
        Variant::H => match Model_H::new(props) {
            Ok(m) => model_h = Some(Box::new(m)),
            Err(err) => {
                *pw = Writer::default();
                pw.err = Some(err);
                return Err(err);
            }
        },
        Variant::I => match Model_I::new(props) {
            Ok(m) => model_i = Some(Box::new(m)),
            Err(err) => {
                *pw = Writer::default();
                pw.err = Some(err);
                return Err(err);
            }
        },
    }
    *pw = Writer {
        model_h,
        model_i,
        rc_h: Encoder_H {
            low: 0,
            range_: 0xFFFF_FFFF,
            cache: 0,
            cache_size: 1,
        },
        rc_i: Coder_I {
            low: 0,
            range_: 0xFFFF_FFFF,
            code: 0,
        },
        window,
        writer: Some(w),
        sink_pos: 0,
        sink_flushed: 0,
        sink_err: None,
        progress: options.progress,
        total_in: 0,
        end_marker,
        finished: false,
        err: None,
    };
    return Ok(());
}

fn writer_report_progress(
    progress: &mut Option<&mut dyn Progress_Sink>,
    total_in: i64,
    flushed: i64,
) -> Result<(), Error> {
    match progress {
        Some(sink) => return report_to_sink(*sink, total_in, flushed, -1, -1),
        None => return Ok(()),
    }
}

/// Compresses more data into a streaming `Writer`.
pub fn writer_write(pw: &mut Writer, p: &[u8]) -> Result<usize, Error> {
    if let Some(err) = pw.err {
        return Err(err);
    }
    if pw.finished {
        return Err(Error::IO(io::Error::Closed));
    }
    let mut window = core::mem::take(&mut pw.window);
    let writer_ref = match pw.writer.take() {
        Some(w) => w,
        None => {
            pw.window = window;
            return Err(Error::General(General_Error::Incompatible_Options));
        }
    };
    let mut result: Result<usize, Error> = Ok(0);
    let mut n: usize = 0;
    let sink_pos: usize;
    let sink_flushed: i64;
    let sink_err: Option<Error>;
    {
        let window_cap = window.len();
        let mut sink = Sink {
            target: Target::Stream {
                buffer: &mut window[..],
                writer: &mut *writer_ref,
            },
            pos: pw.sink_pos,
            cap: window_cap,
            limit: window_cap,
            flushed: pw.sink_flushed,
            stop: false,
            full: false,
            err: pw.sink_err,
        };
        loop {
            if n >= p.len() {
                break;
            }
            let done;
            if pw.model_h.is_some() {
                let m = match pw.model_h.as_mut() {
                    Some(m) => m,
                    None => break,
                };
                done = encode_input_h(m, &mut pw.rc_h, &mut sink, &p[n..]);
            } else {
                let m = match pw.model_i.as_mut() {
                    Some(m) => m,
                    None => break,
                };
                done = encode_input_i(m, &mut pw.rc_i, &mut sink, &p[n..]);
            }
            n += done;
            pw.total_in += done as i64;
            if sink.stop {
                sink.stop = false;
                if let Some(err) = sink.err {
                    result = Err(err);
                    break;
                }
                match writer_report_progress(&mut pw.progress, pw.total_in, sink.flushed) {
                    Ok(()) => {}
                    Err(err) => {
                        result = Err(err);
                        break;
                    }
                }
            }
        }
        sink_pos = sink.pos;
        sink_flushed = sink.flushed;
        sink_err = sink.err;
        result = match result {
            Err(err) => Err(err),
            Ok(_) => Ok(n),
        };
    }
    pw.window = window;
    pw.writer = Some(writer_ref);
    pw.sink_pos = sink_pos;
    pw.sink_flushed = sink_flushed;
    pw.sink_err = sink_err;
    match result {
        Err(err) => {
            pw.err = Some(err);
            return Err(err);
        }
        Ok(written) => return Ok(written),
    }
}

/// Ends the stream, writing the end marker if requested and flushing the buffered output to the writer.
pub fn writer_finish(pw: &mut Writer) -> Result<(), Error> {
    if let Some(err) = pw.err {
        return Err(err);
    }
    if pw.finished {
        return Ok(());
    }
    let mut window = core::mem::take(&mut pw.window);
    let writer_ref = match pw.writer.take() {
        Some(w) => w,
        None => {
            pw.window = window;
            let err = Error::General(General_Error::Incompatible_Options);
            pw.err = Some(err);
            return Err(err);
        }
    };
    let mut result: Result<(), Error> = Ok(());
    let sink_pos: usize;
    let sink_flushed: i64;
    let sink_err: Option<Error>;
    {
        let window_cap = window.len();
        let mut sink = Sink {
            target: Target::Stream {
                buffer: &mut window[..],
                writer: &mut *writer_ref,
            },
            pos: pw.sink_pos,
            cap: window_cap,
            limit: window_cap,
            flushed: pw.sink_flushed,
            stop: false,
            full: false,
            err: pw.sink_err,
        };
        if pw.model_h.is_some() {
            let m = match pw.model_h.as_mut() {
                Some(m) => m,
                None => return Err(Error::General(General_Error::Incompatible_Options)),
            };
            encode_end_h(m, &mut pw.rc_h, &mut sink, pw.end_marker);
        } else if pw.model_i.is_some() {
            let m = match pw.model_i.as_mut() {
                Some(m) => m,
                None => return Err(Error::General(General_Error::Incompatible_Options)),
            };
            encode_end_i(m, &mut pw.rc_i, &mut sink, pw.end_marker);
        }
        sink.stop = false;
        if let Some(err) = sink.err {
            result = Err(err);
        } else {
            match sink.flush_stream() {
                Ok(()) => {}
                Err(err) => result = Err(err),
            }
        }
        sink_pos = sink.pos;
        sink_flushed = sink.flushed;
        sink_err = sink.err;
    }
    pw.window = window;
    pw.writer = Some(writer_ref);
    pw.sink_pos = sink_pos;
    pw.sink_flushed = sink_flushed;
    pw.sink_err = sink_err;
    match result {
        Err(err) => {
            pw.err = Some(err);
            return Err(err);
        }
        Ok(()) => {}
    }
    pw.finished = true;
    match writer_report_progress(&mut pw.progress, pw.total_in, pw.sink_flushed) {
        Ok(()) => return Ok(()),
        Err(err) => {
            pw.err = Some(err);
            return Err(err);
        }
    }
}

/// Frees a `Writer`'s model and buffer without finishing the stream.
pub fn writer_destroy(pw: &mut Writer) {
    pw.model_h = None;
    pw.model_i = None;
    pw.window.clear();
    pw.writer = None;
    pw.sink_pos = 0;
    pw.sink_err = None;
    return;
}
