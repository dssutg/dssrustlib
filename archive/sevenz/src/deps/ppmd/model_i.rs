//! var.I is zip method 98: a carryless range coder, two-byte properties (order, memory in MiB and restore method) and an end marker. When memory runs out it restarts or cuts off the model as the restore method says; freezing is rejected before the model is constructed.

use crate::deps::ppmd::common::{Error, Properties, Restore_Method, I_ORDER_MAX};
use crate::deps::ppmd::model_common::{
    hi_bits_flag_3, hi_bits_flag_4, hi_bits_prepare, ns2bs_init, see_escape, state_at, state_index,
    u2b, See, See_Ref, State, Sub_Allocator, BIN_SCALE, EMPTY_NODE_I, INIT_BIN_ESC, MAX_FREQ,
    NUM_INDEXES, PERIOD_BITS, UNIT_SIZE,
};

pub(crate) const FLAG_RESCALED: u32 = 1 << 2;
pub(crate) const FLAG_PREV_HIGH: u32 = 1 << 4;

pub(crate) struct Model_I {
    pub(crate) sa: Sub_Allocator,
    pub(crate) min_context: usize,
    pub(crate) max_context: usize,
    pub(crate) found_state: usize,
    pub(crate) order_fall: u32,
    pub(crate) init_esc: u32,
    pub(crate) prev_success: u32,
    pub(crate) max_order: u32,
    pub(crate) restore_method: u32,
    pub(crate) run_length: i32,
    pub(crate) init_rl: i32,
    pub(crate) stamps: [u32; NUM_INDEXES],
    pub(crate) ns2bs_indx: [u8; 256],
    pub(crate) ns2indx: [u8; 260],
    pub(crate) dummy_see: See,
    pub(crate) see: [[See; 32]; 24],
    pub(crate) bin_summ: [[u16; 64]; 25],
}

impl Model_I {
    pub(crate) fn new(props: Properties) -> Result<Model_I, Error> {
        let sa = match Sub_Allocator::init(props.mem_size) {
            Ok(sa) => sa,
            Err(err) => return Err(err),
        };
        let mut p = Model_I {
            sa,
            min_context: 0,
            max_context: 0,
            found_state: 0,
            order_fall: 0,
            init_esc: 0,
            prev_success: 0,
            max_order: props.order as u32,
            restore_method: props.restore as u32,
            run_length: 0,
            init_rl: 0,
            stamps: [0; NUM_INDEXES],
            ns2bs_indx: [0; 256],
            ns2indx: [0; 260],
            dummy_see: See::default(),
            see: [[See::default(); 32]; 24],
            bin_summ: [[0; 64]; 25],
        };
        ns2bs_init(&mut p.ns2bs_indx);
        let mut i: usize = 0;
        while i < 5 {
            p.ns2indx[i] = i as u8;
            i += 1;
        }
        let mut m: u32 = 5;
        let mut k: u32 = 1;
        while i < 260 {
            p.ns2indx[i] = m as u8;
            k -= 1;
            if k == 0 {
                m += 1;
                k = m - 4;
            }
            i += 1;
        }
        p.max_order = props.order as u32;
        p.restore_method = props.restore as u32;
        restart_model(&mut p);
        return Ok(p);
    }

    #[inline(always)]
    pub(crate) fn stats(&self, c: usize) -> usize {
        return self.sa.get_u32(c + 4) as usize;
    }

    #[inline(always)]
    pub(crate) fn set_stats(&mut self, c: usize, value: usize) {
        self.sa.set_u32(c + 4, value as u32);
        return;
    }

    #[inline(always)]
    pub(crate) fn suffix(&self, c: usize) -> usize {
        return self.sa.get_u32(c + 8) as usize;
    }

    #[inline(always)]
    pub(crate) fn set_suffix(&mut self, c: usize, value: usize) {
        self.sa.set_u32(c + 8, value as u32);
        return;
    }

    #[inline(always)]
    pub(crate) fn num_stats(&self, c: usize) -> u32 {
        return self.sa.get_u8(c) as u32;
    }

    #[inline(always)]
    pub(crate) fn set_num_stats(&mut self, c: usize, value: u32) {
        self.sa.set_u8(c, value as u8);
        return;
    }

    #[inline(always)]
    pub(crate) fn flags(&self, c: usize) -> u32 {
        return self.sa.get_u8(c + 1) as u32;
    }

    #[inline(always)]
    pub(crate) fn set_flags(&mut self, c: usize, value: u32) {
        self.sa.set_u8(c + 1, value as u8);
        return;
    }

    #[inline(always)]
    pub(crate) fn summ_freq(&self, c: usize) -> u32 {
        return self.sa.get_u16(c + 2) as u32;
    }

    #[inline(always)]
    pub(crate) fn set_summ_freq(&mut self, c: usize, value: u32) {
        self.sa.set_u16(c + 2, value as u16);
        return;
    }

    #[inline(always)]
    pub(crate) fn one_state(c: usize) -> usize {
        return c + 2;
    }

    #[inline(always)]
    pub(crate) fn get_see(&self, which: See_Ref) -> See {
        match which {
            See_Ref::Dummy => return self.dummy_see,
            See_Ref::Real(row, col) => return self.see[row][col],
        }
    }

    #[inline(always)]
    pub(crate) fn set_see(&mut self, which: See_Ref, value: See) {
        match which {
            See_Ref::Dummy => {
                self.dummy_see = value;
            }
            See_Ref::Real(row, col) => {
                self.see[row][col] = value;
            }
        }
        return;
    }

    #[inline(always)]
    pub(crate) fn mask_all(&self, char_mask: &mut [u8; 256], stats_base: usize, n: usize) {
        let mut i: usize = 0;
        while i < n {
            let sym = self.sa.get_u8(stats_base + i * 6);
            char_mask[sym as usize] = 0;
            i += 1;
        }
        return;
    }
}

#[inline(always)]
fn insert_node(p: &mut Model_I, node: usize, indx: u32) {
    let idx = indx as usize;
    p.sa.set_u32(node, EMPTY_NODE_I);
    p.sa.set_u32(node + 4, p.sa.free_list[idx]);
    p.sa.set_u32(node + 8, p.sa.i2u(indx));
    p.sa.free_list[idx] = node as u32;
    p.stamps[idx] = p.stamps[idx].wrapping_add(1);
    return;
}

#[inline(always)]
fn remove_node(p: &mut Model_I, indx: u32) -> usize {
    let idx = indx as usize;
    let node = p.sa.free_list[idx] as usize;
    p.sa.free_list[idx] = p.sa.get_u32(node + 4);
    p.stamps[idx] = p.stamps[idx].wrapping_sub(1);
    return node;
}

fn split_block(p: &mut Model_I, ptr: usize, old_indx: u32, new_indx: u32) {
    let nu = p.sa.i2u(old_indx) - p.sa.i2u(new_indx);
    let block = ptr + u2b(p.sa.i2u(new_indx));
    let mut i = p.sa.u2i(nu);
    if p.sa.i2u(i) != nu {
        i -= 1;
        let k = p.sa.i2u(i);
        insert_node(p, block + u2b(k), nu - k - 1);
    }
    insert_node(p, block, i);
    return;
}

fn glue_free_blocks(p: &mut Model_I) {
    let mut n: u32 = 0;
    p.sa.glue_count = 1 << 13;
    p.stamps = [0; NUM_INDEXES];
    if p.sa.lo_unit != p.sa.hi_unit {
        p.sa.set_u32(p.sa.lo_unit, 0);
    }
    let mut prev_is_head = true;
    let mut prev_node: usize = 0;
    let mut i: usize = 0;
    while i < NUM_INDEXES {
        let mut next = p.sa.free_list[i];
        p.sa.free_list[i] = 0;
        while next != 0 {
            let node = next as usize;
            let mut nu = p.sa.get_u32(node + 8);
            if prev_is_head {
                n = next;
            } else {
                p.sa.set_u32(prev_node + 4, next);
            }
            next = p.sa.get_u32(node + 4);
            if nu != 0 {
                prev_is_head = false;
                prev_node = node;
                loop {
                    let node2 = node + u2b(nu);
                    if p.sa.get_u32(node2) != EMPTY_NODE_I {
                        break;
                    }
                    nu += p.sa.get_u32(node2 + 8);
                    p.sa.set_u32(node2 + 8, 0);
                    p.sa.set_u32(node + 8, nu);
                }
            }
        }
        i += 1;
    }
    if prev_is_head {
        n = 0;
    } else {
        p.sa.set_u32(prev_node + 4, 0);
    }

    let mut cur = n;
    while cur != 0 {
        let node = cur as usize;
        let mut nu = p.sa.get_u32(node + 8);
        cur = p.sa.get_u32(node + 4);
        if nu == 0 {
            continue;
        }
        let mut cur_node = node;
        while nu > 128 {
            insert_node(p, cur_node, (NUM_INDEXES - 1) as u32);
            cur_node += u2b(128);
            nu -= 128;
        }
        let mut i2 = p.sa.u2i(nu);
        if p.sa.i2u(i2) != nu {
            i2 -= 1;
            let k = p.sa.i2u(i2);
            insert_node(p, cur_node + u2b(k), nu - k - 1);
        }
        insert_node(p, cur_node, i2);
    }
    return;
}

fn alloc_units_rare(p: &mut Model_I, indx: u32) -> Option<usize> {
    if p.sa.glue_count == 0 {
        glue_free_blocks(p);
        if p.sa.free_list[indx as usize] != 0 {
            return Some(remove_node(p, indx));
        }
    }
    let mut i = indx;
    loop {
        i += 1;
        if i as usize == NUM_INDEXES {
            let num_bytes = u2b(p.sa.i2u(indx));
            let us = p.sa.units_start;
            p.sa.glue_count = p.sa.glue_count.wrapping_sub(1);
            if us > p.sa.text && us - p.sa.text > num_bytes {
                p.sa.units_start = us - num_bytes;
                return Some(p.sa.units_start);
            }
            return None;
        }
        if p.sa.free_list[i as usize] != 0 {
            break;
        }
    }
    let block = remove_node(p, i);
    split_block(p, block, i, indx);
    return Some(block);
}

fn alloc_units(p: &mut Model_I, indx: u32) -> Option<usize> {
    if p.sa.free_list[indx as usize] != 0 {
        return Some(remove_node(p, indx));
    }
    let num_bytes = u2b(p.sa.i2u(indx));
    let lo = p.sa.lo_unit;
    if p.sa.hi_unit >= lo && p.sa.hi_unit - lo >= num_bytes {
        p.sa.lo_unit = lo + num_bytes;
        return Some(lo);
    }
    return alloc_units_rare(p, indx);
}

fn shrink_units(p: &mut Model_I, old_ptr: usize, old_nu: u32, new_nu: u32) -> usize {
    let i0 = p.sa.u2i(old_nu);
    let i1 = p.sa.u2i(new_nu);
    if i0 == i1 {
        return old_ptr;
    }
    if p.sa.free_list[i1 as usize] != 0 {
        let ptr = remove_node(p, i1);
        p.sa.copy_units(ptr, old_ptr, new_nu as usize);
        insert_node(p, old_ptr, i0);
        return ptr;
    }
    split_block(p, old_ptr, i0, i1);
    return old_ptr;
}

fn free_units(p: &mut Model_I, ptr: usize, nu: u32) {
    insert_node(p, ptr, p.sa.u2i(nu));
    return;
}

fn special_free_unit(p: &mut Model_I, ptr: usize) {
    if ptr != p.sa.units_start {
        insert_node(p, ptr, 0);
    } else {
        p.sa.set_u32(ptr, EMPTY_NODE_I);
        p.sa.units_start += UNIT_SIZE;
    }
    return;
}

fn expand_text_area(p: &mut Model_I) {
    let mut count = [0u32; NUM_INDEXES];
    if p.sa.lo_unit != p.sa.hi_unit {
        p.sa.set_u32(p.sa.lo_unit, 0);
    }
    let mut node = p.sa.units_start;
    while node + UNIT_SIZE <= p.sa.data.len() && p.sa.get_u32(node) == EMPTY_NODE_I {
        let nu = p.sa.get_u32(node + 8);
        p.sa.set_u32(node, 0);
        let idx = p.sa.u2i(nu) as usize;
        count[idx] = count[idx].wrapping_add(1);
        node += u2b(nu);
    }
    p.sa.units_start = node;

    let mut i: usize = 0;
    while i < NUM_INDEXES {
        let mut cnt = count[i];
        if cnt == 0 {
            i += 1;
            continue;
        }
        let mut prev_is_list = true;
        let mut prev_node: usize = 0;
        let mut n = p.sa.free_list[i];
        p.stamps[i] = p.stamps[i].wrapping_sub(cnt);
        loop {
            if n == 0 {
                break;
            }
            let nd = n as usize;
            let nd_stamp = p.sa.get_u32(nd);
            n = p.sa.get_u32(nd + 4);
            if nd_stamp != 0 {
                prev_is_list = false;
                prev_node = nd;
                continue;
            }
            if prev_is_list {
                p.sa.free_list[i] = n;
            } else {
                p.sa.set_u32(prev_node + 4, n);
            }
            cnt -= 1;
            if cnt == 0 {
                break;
            }
        }
        i += 1;
    }
    return;
}

fn restart_model(p: &mut Model_I) {
    p.sa.free_list = [0; NUM_INDEXES];
    p.stamps = [0; NUM_INDEXES];
    p.sa.text = p.sa.align_offset as usize;
    p.sa.hi_unit = p.sa.text + p.sa.size as usize;
    let lo_back = (p.sa.size as usize / 8 / UNIT_SIZE) * 7 * UNIT_SIZE;
    p.sa.lo_unit = p.sa.hi_unit - lo_back;
    p.sa.units_start = p.sa.lo_unit;
    p.sa.glue_count = 0;

    p.order_fall = p.max_order;
    p.init_rl = -(i32::min(p.max_order as i32, 12)) - 1;
    p.run_length = p.init_rl;
    p.prev_success = 0;

    p.sa.hi_unit -= UNIT_SIZE;
    let mc = p.sa.hi_unit;
    let s = p.sa.lo_unit;
    p.sa.lo_unit += u2b(256 / 2);
    p.max_context = mc;
    p.min_context = mc;
    p.found_state = s;

    p.sa.set_u8(mc, 0);
    p.sa.set_u8(mc + 1, 0);
    p.sa.set_u8(mc, 255);
    p.sa.set_u16(mc + 2, 256 + 1);
    p.sa.set_u32(mc + 4, s as u32);
    p.sa.set_u32(mc + 8, 0);
    let mut i: usize = 0;
    while i < 256 {
        p.sa.set_state(
            s + i * 6,
            State {
                symbol: i as u8,
                freq: 1,
                successor: 0,
            },
        );
        i += 1;
    }

    let mut idx: usize = 0;
    let mut m: usize = 0;
    while m < 25 {
        while p.ns2indx[idx] as usize == m {
            idx += 1;
        }
        let mut k: usize = 0;
        while k < 8 {
            let val = (BIN_SCALE - (INIT_BIN_ESC[k] as u32) / ((idx + 1) as u32)) as u16;
            let mut r: usize = 0;
            while r < 64 {
                p.bin_summ[m][k + r] = val;
                r += 8;
            }
            k += 1;
        }
        m += 1;
    }
    let mut idx2: usize = 0;
    let mut m2: usize = 0;
    while m2 < 24 {
        while p.ns2indx[idx2 + 3] as usize == m2 + 3 {
            idx2 += 1;
        }
        let summ = ((2 * idx2 + 5) << (PERIOD_BITS - 4)) as u16;
        let mut k: usize = 0;
        while k < 32 {
            p.see[m2][k] = See {
                summ,
                shift: PERIOD_BITS as u8 - 4,
                count: 7,
            };
            k += 1;
        }
        m2 += 1;
    }
    p.dummy_see = See {
        summ: 0,
        shift: PERIOD_BITS as u8,
        count: 64,
    };
    return;
}

fn refresh(p: &mut Model_I, ctx: usize, old_nu: u32, scale: u32) {
    let mut i = p.num_stats(ctx);
    let old_stats = p.stats(ctx);
    let s_off = shrink_units(p, old_stats, old_nu, (i + 2) >> 1);
    p.set_stats(ctx, s_off);

    let sc = scale | ((p.summ_freq(ctx) >= 1 << 15) as u32);
    let mut flags = hi_bits_prepare(p.sa.get_state(s_off).symbol);
    let mut freq = p.sa.get_state(s_off).freq as u32;
    let mut esc_freq = p.summ_freq(ctx).wrapping_sub(freq);
    freq = (freq + sc) >> sc;
    let mut sum_freq = freq;
    let mut st = p.sa.get_state(s_off);
    st.freq = freq as u8;
    p.sa.set_state(s_off, st);

    let mut k: usize = 0;
    loop {
        k += 1;
        let off = s_off + k * 6;
        freq = p.sa.get_state(off).freq as u32;
        esc_freq = esc_freq.wrapping_sub(freq);
        freq = (freq + sc) >> sc;
        sum_freq = sum_freq.wrapping_add(freq);
        let st_k = p.sa.get_state(off);
        flags |= hi_bits_prepare(st_k.symbol);
        let mut st_new = st_k;
        st_new.freq = freq as u8;
        p.sa.set_state(off, st_new);
        i -= 1;
        if i == 0 {
            break;
        }
    }
    p.set_summ_freq(
        ctx,
        sum_freq.wrapping_add((esc_freq.wrapping_add(sc)) >> sc),
    );
    let old_flags = p.flags(ctx);
    let add = (flags >> (8 - 3)) & (1 << 3);
    p.set_flags(
        ctx,
        (old_flags & (FLAG_PREV_HIGH + FLAG_RESCALED * sc)) + add,
    );
    return;
}

#[inline(always)]
fn to_one_state(p: &mut Model_I, ctx: usize, s_off: usize) {
    let s = p.sa.get_state(s_off);
    let sym = s.symbol;
    let old_flags = p.flags(ctx);
    p.set_flags(ctx, (old_flags & FLAG_PREV_HIGH) + hi_bits_flag_3(sym));
    let one = Model_I::one_state(ctx);
    p.sa.set_state(
        one,
        State {
            symbol: sym,
            freq: ((s.freq as u32 + 11) >> 3) as u8,
            successor: s.successor,
        },
    );
    return;
}

fn cut_off(p: &mut Model_I, ctx: usize, order: u32) -> u32 {
    let mut ns = p.num_stats(ctx) as i32;
    if ns == 0 {
        let s = Model_I::one_state(ctx);
        let mut successor = p.sa.get_successor(s);
        if successor as usize >= p.sa.units_start {
            if order < p.max_order {
                successor = cut_off(p, successor as usize, order + 1);
            } else {
                successor = 0;
            }
            p.sa.set_successor(s, successor);
            if successor != 0 || order <= 9 {
                return ctx as u32;
            }
        }
        special_free_unit(p, ctx);
        return 0;
    }

    let nu = ((ns as u32) + 2) >> 1;
    let indx = p.sa.u2i(nu);
    let mut stats = p.stats(ctx);
    if stats.wrapping_sub(p.sa.units_start) <= 1 << 14
        && (p.sa.get_u32(ctx + 4) <= p.sa.free_list[indx as usize])
    {
        let ptr = remove_node(p, indx);
        p.set_stats(ctx, ptr);
        p.sa.copy_units(ptr, stats, nu as usize);
        if stats != p.sa.units_start {
            insert_node(p, stats, indx);
        } else {
            p.sa.units_start += u2b(p.sa.i2u(indx));
        }
        stats = ptr;
    }

    let mut k = ns;
    while k >= 0 {
        let s_off = stats + (k as usize) * 6;
        let successor = p.sa.get_successor(s_off);
        if (successor as usize) < p.sa.units_start {
            let s2_off = stats + (ns as usize) * 6;
            ns -= 1;
            if order != 0 {
                if s_off != s2_off {
                    let st2 = p.sa.get_state(s2_off);
                    p.sa.set_state(s_off, st2);
                }
            } else {
                p.sa.swap_states(s_off, s2_off);
                p.sa.set_successor(s2_off, 0);
            }
        } else if order < p.max_order {
            let cut = cut_off(p, successor as usize, order + 1);
            p.sa.set_successor(s_off, cut);
        } else {
            p.sa.set_successor(s_off, 0);
        }
        k -= 1;
    }

    if ns != p.num_stats(ctx) as i32 && order != 0 {
        if ns < 0 {
            free_units(p, stats, nu);
            special_free_unit(p, ctx);
            return 0;
        }
        p.set_num_stats(ctx, ns as u32);
        if ns == 0 {
            to_one_state(p, ctx, stats);
            free_units(p, stats, nu);
        } else {
            let scale = (p.summ_freq(ctx) > 16 * (ns as u32)) as u32;
            refresh(p, ctx, nu, scale);
        }
    }
    return ctx as u32;
}

fn used_memory(p: &Model_I) -> u32 {
    let mut v: u32 = 0;
    let mut i: usize = 0;
    while i < NUM_INDEXES {
        v = v.wrapping_add(p.stamps[i].wrapping_mul(p.sa.i2u(i as u32)));
        i += 1;
    }
    let d1 = (p.sa.hi_unit.wrapping_sub(p.sa.lo_unit)) as u32;
    let d2 = (p.sa.units_start.wrapping_sub(p.sa.text)) as u32;
    return p
        .sa
        .size
        .wrapping_sub(d1)
        .wrapping_sub(d2)
        .wrapping_sub(v.wrapping_mul(UNIT_SIZE as u32));
}

fn restore_model(p: &mut Model_I, ctx_error: usize) {
    p.sa.text = p.sa.align_offset as usize;
    let mut c = p.max_context;
    while c != ctx_error {
        let st = p.num_stats(c);
        let new_ns = (st as u8).wrapping_sub(1) as u32;
        p.set_num_stats(c, new_ns);
        if new_ns == 0 {
            let s = p.stats(c);
            to_one_state(p, c, s);
            special_free_unit(p, s);
        } else {
            refresh(p, c, (new_ns + 3) >> 1, 0);
        }
        c = p.suffix(c);
    }
    while c != p.min_context {
        if p.num_stats(c) == 0 {
            let one = Model_I::one_state(c);
            let mut st = p.sa.get_state(one);
            st.freq = ((st.freq as u32 + 1) >> 1) as u8;
            p.sa.set_state(one, st);
        } else {
            let sf = p.summ_freq(c).wrapping_add(4);
            p.set_summ_freq(c, sf);
            if sf > 128 + 4 * p.num_stats(c) {
                refresh(p, c, (p.num_stats(c) + 2) >> 1, 1);
            }
        }
        c = p.suffix(c);
    }

    if p.restore_method == Restore_Method::Restart as u32 || used_memory(p) < (p.sa.size >> 1) {
        restart_model(p);
    } else {
        while p.suffix(p.max_context) != 0 {
            p.max_context = p.suffix(p.max_context);
        }
        loop {
            cut_off(p, p.max_context, 0);
            expand_text_area(p);
            if used_memory(p) <= 3 * (p.sa.size >> 2) {
                break;
            }
        }
        p.sa.glue_count = 0;
        p.order_fall = p.max_order;
    }
    p.min_context = p.max_context;
    return;
}

fn create_successors(
    p: &mut Model_I,
    skip: bool,
    s1_in: Option<usize>,
    c_in: usize,
) -> Option<usize> {
    let mut c = c_in;
    let mut s1 = s1_in;
    let up_branch0 = p.sa.get_successor(p.found_state);
    let mut up_branch = up_branch0;
    let mut ps = [0usize; I_ORDER_MAX as usize + 2];
    let mut num_ps: usize = 0;
    if !skip {
        ps[num_ps] = p.found_state;
        num_ps += 1;
    }

    while p.suffix(c) != 0 {
        c = p.suffix(c);
        let s: usize;
        match s1 {
            Some(off) => {
                s = off;
                s1 = None;
            }
            None => {
                if p.num_stats(c) != 0 {
                    let sym = p.sa.get_state(p.found_state).symbol;
                    let mut st_off = p.stats(c);
                    while p.sa.get_state(st_off).symbol != sym {
                        st_off += 6;
                    }
                    if (p.sa.get_state(st_off).freq as u32) < MAX_FREQ - 9 {
                        let mut st = p.sa.get_state(st_off);
                        st.freq = st.freq.wrapping_add(1);
                        p.sa.set_state(st_off, st);
                        p.set_summ_freq(c, p.summ_freq(c).wrapping_add(1));
                    }
                    s = st_off;
                } else {
                    let temp = (p.num_stats(p.suffix(c)) == 0) as u32;
                    s = Model_I::one_state(c);
                    let mut st = p.sa.get_state(s);
                    st.freq = (st.freq as u32 + (temp & ((st.freq as u32) < 24) as u32)) as u8;
                    p.sa.set_state(s, st);
                }
            }
        }
        let successor = p.sa.get_successor(s);
        if successor != up_branch {
            c = successor as usize;
            if num_ps == 0 {
                return Some(c);
            }
            break;
        }
        ps[num_ps] = s;
        num_ps += 1;
    }

    let new_sym = p.sa.get_u8(up_branch as usize);
    up_branch = up_branch.wrapping_add(1);
    let fs_sym = p.sa.get_state(p.found_state).symbol;
    let flags = (hi_bits_flag_4(fs_sym) + hi_bits_flag_3(new_sym)) as u8;
    let new_freq: u8;
    if p.num_stats(c) == 0 {
        new_freq = p.sa.get_state(Model_I::one_state(c)).freq;
    } else {
        let mut st_off = p.stats(c);
        while p.sa.get_state(st_off).symbol != new_sym {
            st_off += 6;
        }
        let cf = p.sa.get_state(st_off).freq as u32 - 1;
        let s0 = p.summ_freq(c) - p.num_stats(c) - cf;
        if 2 * cf <= s0 {
            new_freq = (1 + (5 * cf > s0) as u32) as u8;
        } else {
            new_freq = (1 + (cf + 2 * s0 - 3) / s0) as u8;
        }
    }

    loop {
        let c1: usize;
        if p.sa.hi_unit != p.sa.lo_unit {
            p.sa.hi_unit -= UNIT_SIZE;
            c1 = p.sa.hi_unit;
        } else if p.sa.free_list[0] != 0 {
            c1 = remove_node(p, 0);
        } else {
            match alloc_units_rare(p, 0) {
                Some(off) => c1 = off,
                None => return None,
            }
        }
        p.set_flags(c1, flags as u32);
        p.set_num_stats(c1, 0);
        let one = Model_I::one_state(c1);
        p.sa.set_state(
            one,
            State {
                symbol: new_sym,
                freq: new_freq,
                successor: up_branch,
            },
        );
        p.set_suffix(c1, c);
        num_ps -= 1;
        p.sa.set_successor(ps[num_ps], c1 as u32);
        c = c1;
        if num_ps == 0 {
            break;
        }
    }
    return Some(c);
}

fn reduce_order(p: &mut Model_I, s1_in: Option<usize>, c_in: usize) -> Option<usize> {
    let mut c = c_in;
    let mut s1 = s1_in;
    let c1 = c_in;
    let up_branch = p.sa.text as u32;
    let mut ps = [0usize; I_ORDER_MAX as usize + 2];
    ps[0] = p.found_state;
    let mut num_ps: usize = 1;

    p.sa.set_successor(p.found_state, up_branch);
    p.order_fall += 1;
    let mut s: usize;

    loop {
        match s1 {
            Some(off) => {
                c = p.suffix(c);
                s = off;
                s1 = None;
            }
            None => {
                if p.suffix(c) == 0 {
                    return Some(c);
                }
                c = p.suffix(c);
                if p.num_stats(c) != 0 {
                    let sym = p.sa.get_state(p.found_state).symbol;
                    let mut st_off = p.stats(c);
                    while p.sa.get_state(st_off).symbol != sym {
                        st_off += 6;
                    }
                    if (p.sa.get_state(st_off).freq as u32) < MAX_FREQ - 9 {
                        let mut st = p.sa.get_state(st_off);
                        st.freq = st.freq.wrapping_add(2);
                        p.sa.set_state(st_off, st);
                        p.set_summ_freq(c, p.summ_freq(c).wrapping_add(2));
                    }
                    s = st_off;
                } else {
                    s = Model_I::one_state(c);
                    let mut st = p.sa.get_state(s);
                    st.freq = (st.freq as u32 + ((st.freq as u32) < 32) as u32) as u8;
                    p.sa.set_state(s, st);
                }
            }
        }
        if p.sa.get_successor(s) != 0 {
            break;
        }
        ps[num_ps] = s;
        num_ps += 1;
        p.sa.set_successor(s, up_branch);
        p.order_fall += 1;
    }

    if p.sa.get_successor(s) <= up_branch {
        let s2 = p.found_state;
        p.found_state = s;
        let successor = create_successors(p, false, None, c);
        let succ_ref = match successor {
            Some(off) => off as u32,
            None => 0,
        };
        p.sa.set_successor(s, succ_ref);
        p.found_state = s2;
    }

    let successor = p.sa.get_successor(s);
    if p.order_fall == 1 && c1 == p.max_context {
        p.sa.set_successor(p.found_state, successor);
        p.sa.text = p.sa.text.wrapping_sub(1);
    }
    if successor == 0 {
        return None;
    }
    return Some(successor as usize);
}

fn update_model(p: &mut Model_I) {
    let fs = p.found_state;
    let mut min_successor = p.sa.get_successor(fs);
    let f_freq = p.sa.get_state(fs).freq as u32;
    let f_symbol = p.sa.get_state(fs).symbol;
    let mut s: Option<usize> = None;

    if f_freq < MAX_FREQ / 4 && p.suffix(p.min_context) != 0 {
        let c = p.suffix(p.min_context);
        if p.num_stats(c) == 0 {
            let s_off = Model_I::one_state(c);
            let mut st = p.sa.get_state(s_off);
            if st.freq < 32 {
                st.freq += 1;
                p.sa.set_state(s_off, st);
            }
            s = Some(s_off);
        } else {
            let sym = p.sa.get_state(fs).symbol;
            let mut st_off = p.stats(c);
            if p.sa.get_state(st_off).symbol != sym {
                loop {
                    st_off = state_at(st_off, 1);
                    if p.sa.get_state(st_off).symbol == sym {
                        break;
                    }
                }
                let prev = state_at(st_off, -1);
                if p.sa.get_state(st_off).freq >= p.sa.get_state(prev).freq {
                    p.sa.swap_states(st_off, prev);
                    st_off = prev;
                }
            }
            if (p.sa.get_state(st_off).freq as u32) < MAX_FREQ - 9 {
                let mut st = p.sa.get_state(st_off);
                st.freq = st.freq.wrapping_add(2);
                p.sa.set_state(st_off, st);
                p.set_summ_freq(c, p.summ_freq(c).wrapping_add(2));
            }
            s = Some(st_off);
        }
    }

    let mut c = p.max_context;
    if p.order_fall == 0 && min_successor != 0 {
        let cs = create_successors(p, true, s, p.min_context);
        match cs {
            None => {
                p.sa.set_successor(p.found_state, 0);
                restore_model(p, c);
                return;
            }
            Some(cs_off) => {
                p.sa.set_successor(p.found_state, cs_off as u32);
                p.min_context = cs_off;
                p.max_context = cs_off;
                return;
            }
        }
    }

    p.sa.set_u8(p.sa.text, f_symbol);
    p.sa.text += 1;
    if p.sa.text >= p.sa.units_start {
        restore_model(p, c);
        return;
    }
    let mut max_successor = p.sa.text as u32;

    if min_successor == 0 {
        match reduce_order(p, s, p.min_context) {
            None => {
                restore_model(p, c);
                return;
            }
            Some(cs) => {
                min_successor = cs as u32;
            }
        }
    } else if (min_successor as usize) < p.sa.units_start {
        match create_successors(p, false, s, p.min_context) {
            None => {
                restore_model(p, c);
                return;
            }
            Some(cs) => {
                min_successor = cs as u32;
            }
        }
    }

    p.order_fall -= 1;
    if p.order_fall == 0 {
        max_successor = min_successor;
        if p.max_context != p.min_context {
            p.sa.text -= 1;
        }
    }

    let flag = hi_bits_flag_3(f_symbol) as u8;
    let ns = p.num_stats(p.min_context);
    let s0 = p
        .summ_freq(p.min_context)
        .wrapping_sub(ns)
        .wrapping_sub(f_freq);

    while c != p.min_context {
        let ns1 = p.num_stats(c);
        let mut sum: u32;
        if ns1 != 0 {
            if (ns1 & 1) != 0 {
                let old_nu = (ns1 + 1) >> 1;
                let i = p.sa.u2i(old_nu);
                if i != p.sa.u2i(old_nu + 1) {
                    let ptr = match alloc_units(p, i + 1) {
                        Some(ptr) => ptr,
                        None => {
                            restore_model(p, c);
                            return;
                        }
                    };
                    let old_ptr = p.stats(c);
                    p.sa.copy_units(ptr, old_ptr, old_nu as usize);
                    insert_node(p, old_ptr, i);
                    p.set_stats(c, ptr);
                }
            }
            sum = p.summ_freq(c);
            sum += (3 * ns1 + 1 < ns) as u32;
        } else {
            let one_copy = match alloc_units(p, 0) {
                Some(off) => off,
                None => {
                    restore_model(p, c);
                    return;
                }
            };
            let one = Model_I::one_state(c);
            let one_state = p.sa.get_state(one);
            let mut freq = one_state.freq as u32;
            p.sa.set_state(one_copy, one_state);
            p.set_stats(c, one_copy);
            if freq < MAX_FREQ / 4 - 1 {
                freq <<= 1;
            } else {
                freq = MAX_FREQ - 4;
            }
            let mut st = p.sa.get_state(one_copy);
            st.freq = freq as u8;
            p.sa.set_state(one_copy, st);
            sum = freq + p.init_esc + (ns > 2) as u32;
        }

        let st_off = p.stats(c) + ((ns1 as usize) + 1) * 6;
        let cf0 = 2 * (sum + 6) * f_freq;
        let sf = s0 + sum;
        let mut st = p.sa.get_state(st_off);
        st.symbol = f_symbol;
        p.sa.set_state(st_off, st);
        p.set_num_stats(c, ns1 + 1);
        p.sa.set_successor(st_off, max_successor);
        p.set_flags(c, p.flags(c) | flag as u32);
        let mut cf = cf0;
        if cf < 6 * sf {
            cf = 1 + (cf > sf) as u32 + (cf >= 4 * sf) as u32;
            sum += 4;
        } else {
            cf = 4 + (cf > 9 * sf) as u32 + (cf > 12 * sf) as u32 + (cf > 15 * sf) as u32;
            sum += cf;
        }
        p.set_summ_freq(c, sum);
        let mut st2 = p.sa.get_state(st_off);
        st2.freq = cf as u8;
        p.sa.set_state(st_off, st2);
        c = p.suffix(c);
    }
    p.max_context = min_successor as usize;
    p.min_context = p.max_context;
    return;
}

fn rescale(p: &mut Model_I) {
    let mc = p.min_context;
    let stats = p.stats(mc);
    let mut si = state_index(p.found_state, stats);
    if si != 0 {
        let tmp = p.sa.get_state(stats + si * 6);
        while si != 0 {
            let prev = p.sa.get_state(stats + (si - 1) * 6);
            p.sa.set_state(stats + si * 6, prev);
            si -= 1;
        }
        p.sa.set_state(stats, tmp);
    }

    let mut sum_freq = p.sa.get_state(stats).freq as u32;
    let mut esc_freq = p.summ_freq(mc).wrapping_sub(sum_freq);
    let adder = (p.order_fall != 0) as u32;
    sum_freq = (sum_freq + 4 + adder) >> 1;
    let mut i = p.num_stats(mc);
    let mut st0 = p.sa.get_state(stats);
    st0.freq = sum_freq as u8;
    p.sa.set_state(stats, st0);

    let mut k: usize = 0;
    loop {
        k += 1;
        let mut freq = p.sa.get_state(stats + k * 6).freq as u32;
        esc_freq = esc_freq.wrapping_sub(freq);
        freq = (freq + adder) >> 1;
        sum_freq = sum_freq.wrapping_add(freq);
        let mut st = p.sa.get_state(stats + k * 6);
        st.freq = freq as u8;
        p.sa.set_state(stats + k * 6, st);
        if freq > p.sa.get_state(stats + (k - 1) * 6).freq as u32 {
            let tmp = p.sa.get_state(stats + k * 6);
            let mut j = k;
            loop {
                let prev = p.sa.get_state(stats + (j - 1) * 6);
                p.sa.set_state(stats + j * 6, prev);
                j -= 1;
                if j == 0 || freq <= p.sa.get_state(stats + (j - 1) * 6).freq as u32 {
                    break;
                }
            }
            p.sa.set_state(stats + j * 6, tmp);
        }
        i -= 1;
        if i == 0 {
            break;
        }
    }

    if p.sa.get_state(stats + k * 6).freq == 0 {
        let mut i2: u32 = 0;
        loop {
            i2 += 1;
            k -= 1;
            if p.sa.get_state(stats + k * 6).freq != 0 {
                break;
            }
        }
        esc_freq += i2;
        let num_stats = p.num_stats(mc);
        let num_stats_new = num_stats - i2;
        p.set_num_stats(mc, num_stats_new);
        let n0 = (num_stats + 2) >> 1;

        if num_stats_new == 0 {
            let mut freq = (2 * p.sa.get_state(stats).freq as u32 + esc_freq - 1) / esc_freq;
            if freq > MAX_FREQ / 3 {
                freq = MAX_FREQ / 3;
            }
            let old_flags = p.flags(mc);
            let sym = p.sa.get_state(stats).symbol;
            p.set_flags(mc, (old_flags & FLAG_PREV_HIGH) + hi_bits_flag_3(sym));
            let one = Model_I::one_state(mc);
            let st = p.sa.get_state(stats);
            p.sa.set_state(one, st);
            let mut st_one = p.sa.get_state(one);
            st_one.freq = freq as u8;
            p.sa.set_state(one, st_one);
            p.found_state = one;
            insert_node(p, stats, p.sa.u2i(n0));
            return;
        }

        let n1 = (num_stats_new + 2) >> 1;
        if n0 != n1 {
            let new_stats = shrink_units(p, stats, n0, n1);
            p.set_stats(mc, new_stats);
        }
    }
    p.set_summ_freq(
        mc,
        sum_freq.wrapping_add(esc_freq).wrapping_sub(esc_freq >> 1),
    );
    p.set_flags(mc, p.flags(mc) | FLAG_RESCALED);
    p.found_state = p.stats(mc);
    return;
}

#[inline(always)]
pub(crate) fn make_esc_freq(p: &mut Model_I, num_masked: u32) -> (See_Ref, u32) {
    let mc = p.min_context;
    let num_stats = p.num_stats(mc);
    if num_stats == 0xFF {
        let mut see = p.dummy_see;
        see_escape(&mut see);
        p.dummy_see = see;
        return (See_Ref::Dummy, 1);
    }
    let suffix_stats = p.num_stats(p.suffix(mc));
    let idx = ((p.summ_freq(mc) > 11 * (num_stats + 1)) as u32)
        + 2 * ((2 * num_stats < suffix_stats + num_masked) as u32)
        + p.flags(mc);
    let row = p.ns2indx[(num_stats + 2) as usize] as usize - 3;
    let which = See_Ref::Real(row, idx as usize);
    let mut see = p.get_see(which);
    let esc = see_escape(&mut see);
    p.set_see(which, see);
    return (which, esc);
}

#[inline(always)]
fn next_context(p: &mut Model_I) {
    let fs_succ = p.sa.get_successor(p.found_state);
    let c = fs_succ as usize;
    if p.order_fall == 0 && c >= p.sa.units_start {
        p.max_context = c;
        p.min_context = c;
    } else {
        update_model(p);
    }
    return;
}

#[inline(always)]
pub(crate) fn update1(p: &mut Model_I) {
    let s = p.found_state;
    let freq = p.sa.get_state(s).freq as u32 + 4;
    let mc = p.min_context;
    p.set_summ_freq(mc, p.summ_freq(mc) + 4);
    let mut st = p.sa.get_state(s);
    st.freq = freq as u8;
    p.sa.set_state(s, st);
    let prev = state_at(s, -1);
    if freq > p.sa.get_state(prev).freq as u32 {
        p.sa.swap_states(s, prev);
        p.found_state = prev;
        if freq > MAX_FREQ {
            rescale(p);
        }
    }
    next_context(p);
    return;
}

#[inline(always)]
pub(crate) fn update1_0(p: &mut Model_I) {
    let s = p.found_state;
    let mc = p.min_context;
    let freq = p.sa.get_state(s).freq as u32;
    let summ = p.summ_freq(mc);
    p.prev_success = (2 * freq >= summ) as u32;
    p.run_length += p.prev_success as i32;
    p.set_summ_freq(mc, summ + 4);
    let new_freq = freq + 4;
    let mut st = p.sa.get_state(s);
    st.freq = new_freq as u8;
    p.sa.set_state(s, st);
    if new_freq > MAX_FREQ {
        rescale(p);
    }
    next_context(p);
    return;
}

#[inline(always)]
pub(crate) fn update2(p: &mut Model_I) {
    let s = p.found_state;
    let freq = p.sa.get_state(s).freq as u32 + 4;
    p.run_length = p.init_rl;
    let mc = p.min_context;
    p.set_summ_freq(mc, p.summ_freq(mc) + 4);
    let mut st = p.sa.get_state(s);
    st.freq = freq as u8;
    p.sa.set_state(s, st);
    if freq > MAX_FREQ {
        rescale(p);
    }
    update_model(p);
    return;
}

#[inline(always)]
pub(crate) fn update_bin(p: &mut Model_I, s: usize) {
    let freq = p.sa.get_state(s).freq as u32;
    let succ = p.sa.get_successor(s);
    let c = succ as usize;
    p.found_state = s;
    p.prev_success = 1;
    p.run_length += 1;
    let mut st = p.sa.get_state(s);
    st.freq = (freq + (freq < 196) as u32) as u8;
    p.sa.set_state(s, st);
    if p.order_fall == 0 && c >= p.sa.units_start {
        p.max_context = c;
        p.min_context = c;
    } else {
        update_model(p);
    }
    return;
}

#[inline(always)]
pub(crate) fn bin_summ_index(p: &mut Model_I) -> (usize, usize) {
    let mc = p.min_context;
    let one = Model_I::one_state(mc);
    let suffix_stats = p.num_stats(p.suffix(mc));
    let col = p.prev_success
        + (((p.run_length >> 26) as u32) & 0x20)
        + p.ns2bs_indx[suffix_stats as usize] as u32
        + p.flags(mc);
    let freq = p.sa.get_state(one).freq as usize;
    let row = p.ns2indx[freq - 1] as usize;
    return (row, col as usize);
}
