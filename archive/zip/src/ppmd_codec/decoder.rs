//! PPMd decoders (var.H and var.I) and the public decompress/reader surface.

use crate::ppmd_codec::common::{
    check_properties, memory_limit, output_grow_capacity, output_limit, output_reservation,
    progress_interval, report_progress, report_to_sink, Error, General_Error, Input_State, Options,
    PPMd_Error, Progress_Sink, Properties, Variant, CHUNK_SIZE, MEMORY_MAX,
};
use crate::ppmd_codec::io;
use crate::ppmd_codec::model_common::{
    get_mean, hi_bits_flag_3, see_update, Coder_I, Decoder_H, BIN_SCALE, BOT_I, EXP_ESCAPE,
    INT_BITS, SYM_END, SYM_ERROR, TOP_7Z, TOP_I,
};
use crate::ppmd_codec::model_h::{
    bin_summ_index as h_bin_summ_index, make_esc_freq as h_make_esc_freq, update1 as h_update1,
    update1_0 as h_update1_0, update2 as h_update2, update_bin as h_update_bin, Model_H,
};
use crate::ppmd_codec::model_i::{
    bin_summ_index as i_bin_summ_index, make_esc_freq as i_make_esc_freq, update1 as i_update1,
    update1_0 as i_update1_0, update2 as i_update2, update_bin as i_update_bin, Model_I,
};

struct Input<'a, 'b> {
    state: Option<&'a mut Input_State<'b>>,
    consumed: i64,
    overrun: bool,
    input_err: Option<io::Error>,
}

impl<'a, 'b> Default for Input<'a, 'b> {
    fn default() -> Self {
        return Input {
            state: None,
            consumed: 0,
            overrun: false,
            input_err: None,
        };
    }
}

impl<'a, 'b> Input<'a, 'b> {
    fn new(state: &'a mut Input_State<'b>) -> Input<'a, 'b> {
        return Input {
            state: Some(state),
            consumed: 0,
            overrun: false,
            input_err: None,
        };
    }

    fn byte(&mut self) -> u8 {
        if self.overrun {
            return 0;
        }
        let state = match self.state.as_mut() {
            Some(state) => state,
            None => {
                self.overrun = true;
                return 0;
            }
        };
        if state.window_len() == 0 {
            let mut failed = false;
            match state.refill_window(1) {
                Ok(()) => {}
                Err(err) => {
                    if err == io::Error::EOF
                        || err == io::Error::Unexpected_EOF
                        || err == io::Error::Short_Buffer
                    {
                        failed = true;
                    } else {
                        self.input_err = Some(err);
                        failed = true;
                    }
                }
            }
            if failed || state.window_len() == 0 {
                self.overrun = true;
                return 0;
            }
        }
        let b = state.window()[0];
        state.consume(1);
        self.consumed += 1;
        return b;
    }

    fn overrun_error(&self) -> Error {
        match self.input_err {
            Some(err) => return Error::IO(err),
            None => return Error::General(General_Error::Stream_Too_Short),
        }
    }
}

pub(crate) struct Decoder<'a, 'b> {
    pub(crate) model_h: Option<Box<Model_H>>,
    pub(crate) model_i: Option<Box<Model_I>>,
    rc_h: Decoder_H,
    rc_i: Coder_I,
    input: Input<'a, 'b>,
    size: i64,
    limit: i64,
    written: i64,
    done: bool,
}

impl<'a, 'b> Default for Decoder<'a, 'b> {
    fn default() -> Self {
        return Decoder {
            model_h: None,
            model_i: None,
            rc_h: Decoder_H::default(),
            rc_i: Coder_I::default(),
            input: Input::default(),
            size: -1,
            limit: i64::MAX,
            written: 0,
            done: false,
        };
    }
}

fn rc_start(input: &mut Input, code: &mut u32) -> Result<(), Error> {
    let mut c: u32 = 0;
    let mut i: usize = 0;
    while i < 4 {
        c = (c << 8) | (input.byte() as u32);
        i += 1;
    }
    *code = c;
    if input.overrun {
        return Err(input.overrun_error());
    }
    if c == 0xFFFF_FFFF {
        return Err(Error::PPMd(PPMd_Error::Corrupt_Data));
    }
    return Ok(());
}

fn decoder_start(d: &mut Decoder) -> Result<(), Error> {
    if d.model_h.is_some() {
        let first = d.input.byte();
        if first != 0 {
            if d.input.overrun {
                return Err(d.input.overrun_error());
            }
            return Err(Error::PPMd(PPMd_Error::Corrupt_Data));
        }
        d.rc_h.range_ = 0xFFFF_FFFF;
        match rc_start(&mut d.input, &mut d.rc_h.code) {
            Ok(()) => return Ok(()),
            Err(err) => return Err(err),
        }
    }
    d.rc_i.range_ = 0xFFFF_FFFF;
    return rc_start(&mut d.input, &mut d.rc_i.code);
}

#[inline(always)]
fn h_rc_norm_1(rc: &mut Decoder_H, input: &mut Input) {
    if rc.range_ < TOP_7Z {
        rc.code = (rc.code << 8) | (input.byte() as u32);
        rc.range_ <<= 8;
    }
    return;
}

#[inline(always)]
fn h_rc_norm(rc: &mut Decoder_H, input: &mut Input) {
    if rc.range_ < TOP_7Z {
        rc.code = (rc.code << 8) | (input.byte() as u32);
        rc.range_ <<= 8;
        if rc.range_ < TOP_7Z {
            rc.code = (rc.code << 8) | (input.byte() as u32);
            rc.range_ <<= 8;
        }
    }
    return;
}

#[inline(always)]
fn h_rc_decode(rc: &mut Decoder_H, start: u32, size: u32) {
    rc.code = rc.code.wrapping_sub(start.wrapping_mul(rc.range_));
    rc.range_ *= size;
    return;
}

#[inline(always)]
fn h_decode_symbol(p: &mut Model_H, rc: &mut Decoder_H, input: &mut Input) -> i32 {
    let mut char_mask = [0xFFu8; 256];
    let mut mc = p.min_context;
    if p.num_stats(mc) != 1 {
        let s_off = p.stats(mc);
        let summ_freq = p.summ_freq(mc);
        rc.range_ /= summ_freq;
        let count0 = rc.code / rc.range_;
        let hi_cnt0 = count0;
        let mut count = count0.wrapping_sub(p.sa.get_state(s_off).freq as u32);
        if (count as i32) < 0 {
            let freq = p.sa.get_state(s_off).freq as u32;
            h_rc_decode(rc, 0, freq);
            h_rc_norm(rc, input);
            p.found_state = s_off;
            let sym = p.sa.get_state(s_off).symbol;
            h_update1_0(p);
            return sym as i32;
        }
        p.prev_success = 0;
        let n = p.num_stats(mc) as usize;
        let mut k: usize = 1;
        while k < n {
            let off = s_off + k * 6;
            let f = p.sa.get_state(off).freq as u32;
            count = count.wrapping_sub(f);
            if (count as i32) < 0 {
                let start = hi_cnt0.wrapping_sub(count).wrapping_sub(f);
                h_rc_decode(rc, start, f);
                h_rc_norm(rc, input);
                p.found_state = off;
                let sym = p.sa.get_state(off).symbol;
                h_update1(p);
                return sym as i32;
            }
            k += 1;
        }
        if hi_cnt0 >= summ_freq {
            return SYM_ERROR;
        }
        let hi_cnt = hi_cnt0.wrapping_sub(count);
        h_rc_decode(rc, hi_cnt, summ_freq.wrapping_sub(hi_cnt));
        let fs_sym = p.sa.get_state(p.found_state).symbol;
        p.hi_bits_flag = hi_bits_flag_3(fs_sym);
        for i in 0..256 {
            char_mask[i] = 0xFF;
        }
        p.mask_all(&mut char_mask, s_off, n);
    } else {
        let s_off = Model_H::one_state(mc);
        let idx = h_bin_summ_index(p);
        let prob = p.bin_summ[idx.0][idx.1];
        let mut pr = prob as u32;
        let size0 = (rc.range_ >> 14) * pr;
        pr -= get_mean(pr);
        if rc.code < size0 {
            p.bin_summ[idx.0][idx.1] = (pr + (1 << INT_BITS)) as u16;
            rc.range_ = size0;
            h_rc_norm_1(rc, input);
            let sym = p.sa.get_state(s_off).symbol;
            h_update_bin(p, s_off);
            return sym as i32;
        }
        p.bin_summ[idx.0][idx.1] = pr as u16;
        p.init_esc = EXP_ESCAPE[(pr >> 10) as usize] as u32;
        rc.code = rc.code.wrapping_sub(size0);
        rc.range_ = rc.range_.wrapping_sub(size0);
        let sym = p.sa.get_state(s_off).symbol;
        for i in 0..256 {
            char_mask[i] = 0xFF;
        }
        char_mask[sym as usize] = 0;
        p.prev_success = 0;
    }

    loop {
        h_rc_norm(rc, input);
        mc = p.min_context;
        let mut num_masked = p.num_stats(mc);
        loop {
            p.order_fall += 1;
            if p.suffix(mc) == 0 {
                return SYM_END;
            }
            mc = p.suffix(mc);
            if p.num_stats(mc) != num_masked {
                break;
            }
        }
        let s_off = p.stats(mc);
        let n = p.num_stats(mc) as usize;
        let mut hi_cnt: u32 = 0;
        let mut k: usize = 0;
        while k < n {
            let sym = p.sa.get_state(s_off + k * 6).symbol;
            hi_cnt = hi_cnt.wrapping_add(
                (p.sa.get_state(s_off + k * 6).freq as u32) & (char_mask[sym as usize] as u32),
            );
            k += 1;
        }
        p.min_context = mc;
        let esc = h_make_esc_freq(p, num_masked);
        let see_ref = esc.0;
        let freq_sum = esc.1.wrapping_add(hi_cnt);
        rc.range_ /= freq_sum;
        let mut count = rc.code / rc.range_;
        if count < hi_cnt {
            let hi_cnt0 = count;
            let mut k2: usize = 0;
            loop {
                let sym = p.sa.get_state(s_off + k2 * 6).symbol;
                count = count.wrapping_sub(
                    (p.sa.get_state(s_off + k2 * 6).freq as u32) & (char_mask[sym as usize] as u32),
                );
                k2 += 1;
                if (count as i32) < 0 {
                    break;
                }
            }
            k2 -= 1;
            let off = s_off + k2 * 6;
            let f = p.sa.get_state(off).freq as u32;
            let start = hi_cnt0.wrapping_sub(count).wrapping_sub(f);
            h_rc_decode(rc, start, f);
            h_rc_norm(rc, input);
            let mut see = p.get_see(see_ref);
            see_update(&mut see);
            p.set_see(see_ref, see);
            p.found_state = off;
            let sym = p.sa.get_state(off).symbol;
            h_update2(p);
            return sym as i32;
        }
        if count >= freq_sum {
            return SYM_ERROR;
        }
        h_rc_decode(rc, hi_cnt, freq_sum.wrapping_sub(hi_cnt));
        let mut see = p.get_see(see_ref);
        see.summ = (see.summ as u32 + freq_sum) as u16;
        p.set_see(see_ref, see);
        p.mask_all(&mut char_mask, s_off, n);
        let _ = &mut num_masked;
    }
}

#[inline(always)]
fn i_rc_norm(rc: &mut Coder_I, input: &mut Input) {
    loop {
        if (rc.low ^ rc.low.wrapping_add(rc.range_)) >= TOP_I {
            if rc.range_ >= BOT_I {
                break;
            }
            rc.range_ = (0u32.wrapping_sub(rc.low)) & (BOT_I - 1);
        }
        rc.code = (rc.code << 8) | (input.byte() as u32);
        rc.range_ <<= 8;
        rc.low <<= 8;
    }
    return;
}

#[inline(always)]
fn i_rc_decode(rc: &mut Coder_I, start: u32, size: u32) {
    let st = start.wrapping_mul(rc.range_);
    rc.low = rc.low.wrapping_add(st);
    rc.code = rc.code.wrapping_sub(st);
    rc.range_ *= size;
    return;
}

#[inline(always)]
fn i_decode_symbol(p: &mut Model_I, rc: &mut Coder_I, input: &mut Input) -> i32 {
    let mut char_mask = [0xFFu8; 256];
    let mut mc = p.min_context;
    if p.num_stats(mc) != 0 {
        let s_off = p.stats(mc);
        let summ_freq = u32::min(p.summ_freq(mc), rc.range_);
        rc.range_ /= summ_freq;
        let count0 = rc.code / rc.range_;
        let hi_cnt0 = count0;
        let mut count = count0.wrapping_sub(p.sa.get_state(s_off).freq as u32);
        if (count as i32) < 0 {
            let freq = p.sa.get_state(s_off).freq as u32;
            i_rc_decode(rc, 0, freq);
            i_rc_norm(rc, input);
            p.found_state = s_off;
            let sym = p.sa.get_state(s_off).symbol;
            i_update1_0(p);
            return sym as i32;
        }
        p.prev_success = 0;
        let n = p.num_stats(mc) as usize + 1;
        let mut k: usize = 1;
        while k < n {
            let off = s_off + k * 6;
            let f = p.sa.get_state(off).freq as u32;
            count = count.wrapping_sub(f);
            if (count as i32) < 0 {
                let start = hi_cnt0.wrapping_sub(count).wrapping_sub(f);
                i_rc_decode(rc, start, f);
                i_rc_norm(rc, input);
                p.found_state = off;
                let sym = p.sa.get_state(off).symbol;
                i_update1(p);
                return sym as i32;
            }
            k += 1;
        }
        if hi_cnt0 >= summ_freq {
            return SYM_ERROR;
        }
        let hi_cnt = hi_cnt0.wrapping_sub(count);
        i_rc_decode(rc, hi_cnt, summ_freq.wrapping_sub(hi_cnt));
        p.mask_all(&mut char_mask, s_off, n);
    } else {
        let s_off = Model_I::one_state(mc);
        let idx = i_bin_summ_index(p);
        let prob = p.bin_summ[idx.0][idx.1];
        let mut pr = prob as u32;
        let size0 = (rc.range_ >> 14) * pr;
        pr -= get_mean(pr);
        if rc.code < size0 {
            p.bin_summ[idx.0][idx.1] = (pr + (1 << INT_BITS)) as u16;
            rc.range_ = size0;
            i_rc_norm(rc, input);
            let sym = p.sa.get_state(s_off).symbol;
            i_update_bin(p, s_off);
            return sym as i32;
        }
        p.bin_summ[idx.0][idx.1] = pr as u16;
        p.init_esc = EXP_ESCAPE[(pr >> 10) as usize] as u32;
        rc.low = rc.low.wrapping_add(size0);
        rc.code = rc.code.wrapping_sub(size0);
        rc.range_ = (rc.range_ & !(BIN_SCALE - 1)).wrapping_sub(size0);
        let sym = p.sa.get_state(s_off).symbol;
        for i in 0..256 {
            char_mask[i] = 0xFF;
        }
        char_mask[sym as usize] = 0;
        p.prev_success = 0;
    }

    loop {
        i_rc_norm(rc, input);
        mc = p.min_context;
        let mut num_masked = p.num_stats(mc);
        loop {
            p.order_fall += 1;
            if p.suffix(mc) == 0 {
                return SYM_END;
            }
            mc = p.suffix(mc);
            if p.num_stats(mc) != num_masked {
                break;
            }
        }
        let s_off = p.stats(mc);
        let n = p.num_stats(mc) as usize + 1;
        let mut hi_cnt: u32 = 0;
        let mut k: usize = 0;
        while k < n {
            let sym = p.sa.get_state(s_off + k * 6).symbol;
            hi_cnt = hi_cnt.wrapping_add(
                (p.sa.get_state(s_off + k * 6).freq as u32) & (char_mask[sym as usize] as u32),
            );
            k += 1;
        }
        p.min_context = mc;
        let esc = i_make_esc_freq(p, num_masked);
        let see_ref = esc.0;
        let freq_sum = esc.1.wrapping_add(hi_cnt);
        let freq_sum2 = u32::min(freq_sum, rc.range_);
        rc.range_ /= freq_sum2;
        let mut count = rc.code / rc.range_;
        if count < hi_cnt {
            let hi_cnt0 = count;
            let mut k2: usize = 0;
            loop {
                let sym = p.sa.get_state(s_off + k2 * 6).symbol;
                count = count.wrapping_sub(
                    (p.sa.get_state(s_off + k2 * 6).freq as u32) & (char_mask[sym as usize] as u32),
                );
                k2 += 1;
                if (count as i32) < 0 {
                    break;
                }
            }
            k2 -= 1;
            let off = s_off + k2 * 6;
            let f = p.sa.get_state(off).freq as u32;
            let start = hi_cnt0.wrapping_sub(count).wrapping_sub(f);
            i_rc_decode(rc, start, f);
            i_rc_norm(rc, input);
            let mut see = p.get_see(see_ref);
            see_update(&mut see);
            p.set_see(see_ref, see);
            p.found_state = off;
            let sym = p.sa.get_state(off).symbol;
            i_update2(p);
            return sym as i32;
        }
        if count >= freq_sum2 {
            return SYM_ERROR;
        }
        i_rc_decode(rc, hi_cnt, freq_sum2.wrapping_sub(hi_cnt));
        let mut see = p.get_see(see_ref);
        see.summ = (see.summ as u32 + freq_sum) as u16;
        p.set_see(see_ref, see);
        p.mask_all(&mut char_mask, s_off, n);
        let _ = &mut num_masked;
    }
}

fn decode_end_h(d: &mut Decoder, sym_in: i32) -> Result<(), Error> {
    d.done = true;
    let mut sym = sym_in;
    if sym >= 0 && d.size < 0 {
        let m = match d.model_h.as_mut() {
            Some(m) => m,
            None => return Err(Error::PPMd(PPMd_Error::Corrupt_Data)),
        };
        sym = h_decode_symbol(m, &mut d.rc_h, &mut d.input);
        if sym >= 0 {
            if let Some(err) = d.input.input_err {
                return Err(Error::IO(err));
            }
            return Err(Error::General(General_Error::Output_Too_Short));
        }
    }
    if sym >= 0 && d.rc_h.code != 0 {
        let m = match d.model_h.as_mut() {
            Some(m) => m,
            None => return Err(Error::PPMd(PPMd_Error::Corrupt_Data)),
        };
        sym = h_decode_symbol(m, &mut d.rc_h, &mut d.input);
        if sym != SYM_END {
            if d.input.overrun {
                return Err(d.input.overrun_error());
            }
            if sym >= 0 {
                return Err(Error::General(General_Error::Size_Mismatch));
            }
            return Err(Error::PPMd(PPMd_Error::Corrupt_Data));
        }
    }
    if d.input.overrun {
        return Err(d.input.overrun_error());
    }
    if sym == SYM_ERROR {
        return Err(Error::PPMd(PPMd_Error::Corrupt_Data));
    }
    if sym == SYM_END && d.size >= 0 && d.written != d.size {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    if d.rc_h.code != 0 {
        return Err(Error::PPMd(PPMd_Error::Corrupt_Data));
    }
    return Ok(());
}

fn decode_end_i(d: &mut Decoder, sym_in: i32) -> Result<(), Error> {
    d.done = true;
    let mut sym = sym_in;
    if sym >= 0 && d.size < 0 {
        let m = match d.model_i.as_mut() {
            Some(m) => m,
            None => return Err(Error::PPMd(PPMd_Error::Corrupt_Data)),
        };
        sym = i_decode_symbol(m, &mut d.rc_i, &mut d.input);
        if sym >= 0 {
            if let Some(err) = d.input.input_err {
                return Err(Error::IO(err));
            }
            return Err(Error::General(General_Error::Output_Too_Short));
        }
    }
    if sym >= 0 && d.rc_i.code != 0 {
        let m = match d.model_i.as_mut() {
            Some(m) => m,
            None => return Err(Error::PPMd(PPMd_Error::Corrupt_Data)),
        };
        sym = i_decode_symbol(m, &mut d.rc_i, &mut d.input);
        if sym != SYM_END {
            if d.input.overrun {
                return Err(d.input.overrun_error());
            }
            if sym >= 0 {
                return Err(Error::General(General_Error::Size_Mismatch));
            }
            return Err(Error::PPMd(PPMd_Error::Corrupt_Data));
        }
    }
    if d.input.overrun {
        return Err(d.input.overrun_error());
    }
    if sym == SYM_ERROR {
        return Err(Error::PPMd(PPMd_Error::Corrupt_Data));
    }
    if sym == SYM_END && d.size >= 0 && d.written != d.size {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    if d.rc_i.code != 0 {
        return Err(Error::PPMd(PPMd_Error::Corrupt_Data));
    }
    return Ok(());
}

fn decode_into_h(d: &mut Decoder, out: &mut [u8]) -> (usize, Result<(), Error>) {
    if d.done {
        return (0, Ok(()));
    }
    let left = (if d.size >= 0 { d.size } else { d.limit }) - d.written;
    let mut room_i = out.len() as i64;
    if left < room_i {
        room_i = left;
    }
    if room_i < 0 {
        room_i = 0;
    }
    let room = room_i as usize;
    let mut n: usize = 0;
    while n < room {
        let sym = {
            let m = match d.model_h.as_mut() {
                Some(m) => m,
                None => return (n, Err(Error::PPMd(PPMd_Error::Corrupt_Data))),
            };
            h_decode_symbol(m, &mut d.rc_h, &mut d.input)
        };
        if sym < 0 {
            d.written += n as i64;
            return (n, decode_end_h(d, sym));
        }
        if d.input.overrun {
            d.written += n as i64;
            d.done = true;
            return (n, Err(d.input.overrun_error()));
        }
        out[n] = sym as u8;
        n += 1;
    }
    d.written += n as i64;
    if n as i64 == left {
        return (n, decode_end_h(d, 0));
    }
    return (n, Ok(()));
}

fn decode_into_i(d: &mut Decoder, out: &mut [u8]) -> (usize, Result<(), Error>) {
    if d.done {
        return (0, Ok(()));
    }
    let left = (if d.size >= 0 { d.size } else { d.limit }) - d.written;
    let mut room_i = out.len() as i64;
    if left < room_i {
        room_i = left;
    }
    if room_i < 0 {
        room_i = 0;
    }
    let room = room_i as usize;
    let mut n: usize = 0;
    while n < room {
        let sym = {
            let m = match d.model_i.as_mut() {
                Some(m) => m,
                None => return (n, Err(Error::PPMd(PPMd_Error::Corrupt_Data))),
            };
            i_decode_symbol(m, &mut d.rc_i, &mut d.input)
        };
        if sym < 0 {
            d.written += n as i64;
            return (n, decode_end_i(d, sym));
        }
        if d.input.overrun {
            d.written += n as i64;
            d.done = true;
            return (n, Err(d.input.overrun_error()));
        }
        out[n] = sym as u8;
        n += 1;
    }
    d.written += n as i64;
    if n as i64 == left {
        return (n, decode_end_i(d, 0));
    }
    return (n, Ok(()));
}

fn decoder_fill(d: &mut Decoder, out: &mut [u8]) -> (usize, Result<(), Error>) {
    if d.model_h.is_some() {
        return decode_into_h(d, out);
    }
    return decode_into_i(d, out);
}

struct Output<'a> {
    buf: &'a mut Vec<u8>,
    written: usize,
    limit: usize,
}

fn output_grow(o: &mut Output) -> Result<(), Error> {
    if o.written >= o.limit {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let capacity = output_grow_capacity(o.buf.len(), o.written + 1, o.limit);
    o.buf.resize(capacity, 0);
    return Ok(());
}

struct Decode_Result {
    written: usize,
    result: Result<(), Error>,
}

fn decode_core(
    input: &mut Input_State,
    output: &mut Vec<u8>,
    props: Properties,
    declared: isize,
    limit: usize,
    options: &mut Options,
    total_in: i64,
) -> Decode_Result {
    let mut o = Output {
        buf: output,
        written: 0,
        limit,
    };
    let mut d = Decoder {
        model_h: None,
        model_i: None,
        rc_h: Decoder_H::default(),
        rc_i: Coder_I::default(),
        input: Input::new(input),
        size: if declared >= 0 { declared as i64 } else { -1 },
        limit: limit as i64,
        written: 0,
        done: false,
    };
    match props.variant {
        Variant::H => match Model_H::new(props) {
            Ok(m) => d.model_h = Some(Box::new(m)),
            Err(err) => {
                return Decode_Result {
                    written: 0,
                    result: Err(err),
                }
            }
        },
        Variant::I => match Model_I::new(props) {
            Ok(m) => d.model_i = Some(Box::new(m)),
            Err(err) => {
                return Decode_Result {
                    written: 0,
                    result: Err(err),
                }
            }
        },
    }
    let result = decode_to_output(&mut d, &mut o, options, total_in);
    return Decode_Result {
        written: o.written,
        result,
    };
}

fn decode_to_output(
    d: &mut Decoder,
    o: &mut Output,
    options: &mut Options,
    total_in: i64,
) -> Result<(), Error> {
    match decoder_start(d) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let target = if d.size >= 0 { d.size } else { d.limit };
    let interval = progress_interval(options);
    let mut mark: usize = usize::MAX;
    if options.progress.is_some() {
        if interval < usize::MAX {
            mark = interval;
        }
    }
    while !d.done {
        if o.written >= o.buf.len() && (o.written as i64) < target {
            match output_grow(o) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        let end = usize::min(o.buf.len(), mark);
        let mut n: usize = 0;
        let mut fill_result: Result<(), Error> = Ok(());
        if o.written <= end {
            let result = decoder_fill(d, &mut o.buf[o.written..end]);
            n = result.0;
            fill_result = result.1;
        }
        o.written += n;
        match fill_result {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if o.written >= mark {
            match report_progress(
                options,
                d.input.consumed,
                o.written as i64,
                total_in,
                d.size,
            ) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            if interval < usize::MAX - o.written {
                mark = o.written + interval;
            } else {
                mark = usize::MAX;
            }
        }
    }
    return Ok(());
}

/// Decompresses a raw PPMd stream from a byte slice into `output`.
pub fn decompress_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    props: Properties,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let mut ctx = crate::ppmd_codec::common::init_context_from_slice(input);
    core::mem::swap(&mut ctx.output, output);
    let result = decompress_from_context(&mut ctx, props, expected_output_size, options);
    core::mem::swap(&mut ctx.output, output);
    return result;
}

/// Decompresses a raw PPMd stream from a `Context` into its output buffer.
pub fn decompress_from_context(
    z: &mut crate::ppmd_codec::common::Context,
    props: Properties,
    expected_output_size: isize,
    mut options: Options,
) -> Result<(), Error> {
    let max_output_size: usize;
    if options.max_output_size < 0 || options.max_memory < 0 || options.progress_interval < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    max_output_size = output_limit(&options);
    match check_properties(props) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if props.mem_size as u64 > u64::min(memory_limit(&options) as u64, MEMORY_MAX as u64) {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    let declared: isize = if expected_output_size >= 0 {
        expected_output_size
    } else {
        -1
    };
    if declared >= 0 && declared as usize > max_output_size {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let total_in: i64 = if options.progress.is_some() {
        z.input.input_size() as i64
    } else {
        -1
    };
    let limit = if declared >= 0 {
        declared as usize
    } else {
        max_output_size
    };
    let input_size = z.input.input_size() as isize;
    let reservation = usize::min(output_reservation(declared, -1, input_size), limit);
    let result = {
        let input = &mut z.input;
        let output = &mut z.output;
        output.resize(reservation, 0);
        let decoded = decode_core(
            input,
            output,
            props,
            declared,
            limit,
            &mut options,
            total_in,
        );
        output.truncate(decoded.written);
        z.bytes_written = decoded.written as i64;
        decoded.result
    };
    return result;
}

/// A streaming PPMd decoder; set it up with `reader_init`.
pub struct Reader<'a, 'b, 'p> {
    pub(crate) decoder: Decoder<'a, 'b>,
    window: Vec<u8>,
    progress: Option<&'p mut dyn Progress_Sink>,
    total_in: i64,
    /// The sticky error, if any.
    pub err: Option<Error>,
    bytes_written: Option<&'a mut i64>,
}

impl<'a, 'b, 'p> Default for Reader<'a, 'b, 'p> {
    fn default() -> Self {
        return Reader {
            decoder: Decoder::default(),
            window: Vec::new(),
            progress: None,
            total_in: -1,
            err: None,
            bytes_written: None,
        };
    }
}

fn stream_init<'a, 'b, 'p>(
    r: &mut Reader<'a, 'b, 'p>,
    input: &'a mut Input_State<'b>,
    bytes_written: &'a mut i64,
    props: Properties,
    expected_output_size: isize,
    options: Options<'p>,
    chunked: bool,
) -> Result<(), Error> {
    *r = Reader::default();
    if options.max_output_size < 0
        || options.max_memory < 0
        || options.chunk_size < 0
        || options.progress_interval < 0
    {
        let err = Error::General(General_Error::Incompatible_Options);
        *r = Reader::default();
        return Err(err);
    }
    match &options.buffer {
        Some(buffer) => {
            if chunked && buffer.len() == 0 {
                let err = Error::General(General_Error::Incompatible_Options);
                *r = Reader::default();
                return Err(err);
            }
        }
        None => {}
    }
    match check_properties(props) {
        Ok(()) => {}
        Err(err) => {
            *r = Reader::default();
            return Err(err);
        }
    }
    let expected: i64 = if expected_output_size >= 0 {
        expected_output_size as i64
    } else {
        -1
    };
    let mut limit: i64 = i64::MAX;
    if options.max_output_size > 0 {
        limit = options.max_output_size as i64;
    }
    if expected >= 0 {
        if expected > limit {
            let err = Error::General(General_Error::Output_Too_Short);
            *r = Reader::default();
            return Err(err);
        }
    }
    let mut window_size: usize = 0;
    if chunked && options.buffer.is_none() {
        if options.chunk_size > 0 {
            window_size = options.chunk_size as usize;
        } else {
            window_size = CHUNK_SIZE;
        }
        if expected > 0 && expected < window_size as i64 {
            window_size = expected as usize;
        }
    }
    let memory_cap = memory_limit(&options);
    if props.mem_size as u64 > MEMORY_MAX as u64
        || props.mem_size as u64 + window_size as u64 > memory_cap as u64
    {
        let err = Error::General(General_Error::Memory_Limit_Exceeded);
        *r = Reader::default();
        return Err(err);
    }
    let total_in: i64 = if options.progress.is_some() {
        input.input_size() as i64
    } else {
        -1
    };
    let progress = options.progress;
    let mut opt_buffer = options.buffer;
    let mut window: Vec<u8> = Vec::new();
    if chunked {
        match opt_buffer.take() {
            Some(buffer) => {
                window = buffer;
            }
            None => {
                window = vec![0; usize::max(window_size, 1)];
            }
        }
    }
    let mut decoder: Decoder<'a, 'b> = Decoder {
        model_h: None,
        model_i: None,
        rc_h: Decoder_H::default(),
        rc_i: Coder_I::default(),
        input: Input::new(input),
        size: expected,
        limit,
        written: 0,
        done: false,
    };
    match props.variant {
        Variant::H => match Model_H::new(props) {
            Ok(m) => decoder.model_h = Some(Box::new(m)),
            Err(err) => {
                *r = Reader::default();
                return Err(err);
            }
        },
        Variant::I => match Model_I::new(props) {
            Ok(m) => decoder.model_i = Some(Box::new(m)),
            Err(err) => {
                *r = Reader::default();
                return Err(err);
            }
        },
    }
    *r = Reader {
        decoder,
        window,
        progress,
        total_in,
        err: None,
        bytes_written: Some(bytes_written),
    };
    let start_result = decoder_start(&mut r.decoder);
    match start_result {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(r);
            return Err(err);
        }
    }
    return Ok(());
}

/// Sets up a `Reader` that decompresses a raw PPMd stream as it is read.
pub fn reader_init<'a, 'b, 'p>(
    r: &mut Reader<'a, 'b, 'p>,
    z: &'a mut crate::ppmd_codec::common::Context<'b>,
    props: Properties,
    expected_output_size: isize,
    options: Options<'p>,
) -> Result<(), Error> {
    let result = stream_init(
        r,
        &mut z.input,
        &mut z.bytes_written,
        props,
        expected_output_size,
        options,
        false,
    );
    match result {
        Ok(()) => {
            r.err = None;
            return Ok(());
        }
        Err(err) => {
            r.err = Some(err);
            return Err(err);
        }
    }
}

fn reader_progress(r: &mut Reader) -> Result<(), Error> {
    if r.progress.is_none() {
        return Ok(());
    }
    let bytes_in = r.decoder.input.consumed;
    let bytes_out = r.decoder.written;
    let total_in = r.total_in;
    let total_out = r.decoder.size;
    match r.progress.as_mut() {
        Some(sink) => return report_to_sink(*sink, bytes_in, bytes_out, total_in, total_out),
        None => return Ok(()),
    }
}

/// Decompresses into `p`, returning `Err(IO(EOF))` at the end of the stream.
pub fn reader_read<'a, 'b, 'p>(r: &mut Reader<'a, 'b, 'p>, p: &mut [u8]) -> Result<usize, Error> {
    let mut n: usize = 0;
    if p.len() > 0 && r.err.is_none() && !r.decoder.done {
        let result = decoder_fill(&mut r.decoder, p);
        n = result.0;
        let fill_result = result.1;
        match &r.bytes_written {
            Some(slot) => {
                // Update through the stored slot; the decoder itself holds the authoritative written count.
                let _ = slot;
            }
            None => {}
        }
        let written = r.decoder.written;
        if let Some(slot) = r.bytes_written.as_deref_mut() {
            *slot = written;
        }
        match fill_result {
            Ok(()) => {}
            Err(err) => {
                r.err = Some(err);
            }
        }
        if r.err.is_none() && (n > 0 || r.decoder.done) {
            match reader_progress(r) {
                Ok(()) => {}
                Err(err) => {
                    r.err = Some(err);
                }
            }
        }
    }
    if n > 0 {
        return Ok(n);
    }
    match &r.err {
        Some(err) => return Err(*err),
        None => {}
    }
    if p.len() > 0 && r.decoder.done {
        return Err(Error::IO(io::Error::EOF));
    }
    return Ok(0);
}

/// Frees a `Reader`'s model and window; its context is left alone.
pub fn reader_destroy(r: &mut Reader) {
    r.decoder.model_h = None;
    r.decoder.model_i = None;
    r.decoder.input.state = None;
    r.window.clear();
    return;
}

/// Decompresses a raw PPMd stream to a writer, a chunk at a time.
pub fn decompress_to_writer(
    w: &mut dyn io::Writer,
    z: &mut crate::ppmd_codec::common::Context,
    props: Properties,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let mut r: Reader = Reader::default();
    let init_result = stream_init(
        &mut r,
        &mut z.input,
        &mut z.bytes_written,
        props,
        expected_output_size,
        options,
        true,
    );
    if let Err(err) = init_result {
        reader_destroy(&mut r);
        z.bytes_written = 0;
        return Err(err);
    }
    let mut result: Result<(), Error> = Ok(());
    while !r.decoder.done {
        let fill = decoder_fill(&mut r.decoder, &mut r.window[..]);
        let n = fill.0;
        let fill_result = fill.1;
        if n > 0 {
            let write_result = io::write_full(w, &r.window[..n]);
            match write_result.1 {
                Ok(()) => {}
                Err(err) => {
                    result = Err(Error::IO(err));
                    break;
                }
            }
        }
        match fill_result {
            Ok(()) => {}
            Err(err) => {
                result = Err(err);
                break;
            }
        }
        match reader_progress(&mut r) {
            Ok(()) => {}
            Err(err) => {
                result = Err(err);
                break;
            }
        }
    }
    let written = r.decoder.written;
    if let Some(slot) = r.bytes_written.as_deref_mut() {
        *slot = written;
    }
    reader_destroy(&mut r);
    return result;
}
