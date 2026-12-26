//! var.H is the 7z method 03 04 01 model: 7z's range coder and five property bytes (order, then little-endian memory size). It has no restore method; it restarts whenever its model memory is exhausted.

use crate::deps::ppmd::common::{Error, Properties, H_ORDER_MAX};
use crate::deps::ppmd::model_common::{
    hi_bits_flag_3, hi_bits_flag_4, ns2bs_init, see_escape, state_at, state_index, u2b, See,
    See_Ref, State, Sub_Allocator, BIN_SCALE, EMPTY_NODE_H, INIT_BIN_ESC, MAX_FREQ, NUM_INDEXES,
    PERIOD_BITS, UNIT_SIZE,
};

pub(crate) struct Model_H {
    pub(crate) sa: Sub_Allocator,
    pub(crate) min_context: usize,
    pub(crate) max_context: usize,
    pub(crate) found_state: usize,
    pub(crate) order_fall: u32,
    pub(crate) init_esc: u32,
    pub(crate) prev_success: u32,
    pub(crate) max_order: u32,
    pub(crate) hi_bits_flag: u32,
    pub(crate) run_length: i32,
    pub(crate) init_rl: i32,
    pub(crate) ns2bs_indx: [u8; 256],
    pub(crate) ns2indx: [u8; 256],
    pub(crate) dummy_see: See,
    pub(crate) see: [[See; 16]; 25],
    pub(crate) bin_summ: [[u16; 64]; 128],
}

impl Model_H {
    pub(crate) fn new(props: Properties) -> Result<Model_H, Error> {
        let sa = match Sub_Allocator::init(props.mem_size) {
            Ok(sa) => sa,
            Err(err) => return Err(err),
        };
        let mut p = Model_H {
            sa,
            min_context: 0,
            max_context: 0,
            found_state: 0,
            order_fall: 0,
            init_esc: 0,
            prev_success: 0,
            max_order: props.order as u32,
            hi_bits_flag: 0,
            run_length: 0,
            init_rl: 0,
            ns2bs_indx: [0; 256],
            ns2indx: [0; 256],
            dummy_see: See::default(),
            see: [[See::default(); 16]; 25],
            bin_summ: [[0; 64]; 128],
        };
        ns2bs_init(&mut p.ns2bs_indx);
        let mut i: usize = 0;
        while i < 3 {
            p.ns2indx[i] = i as u8;
            i += 1;
        }
        let mut m: u32 = 3;
        let mut k: u32 = 1;
        while i < 256 {
            p.ns2indx[i] = m as u8;
            k -= 1;
            if k == 0 {
                m += 1;
                k = m - 2;
            }
            i += 1;
        }
        p.max_order = props.order as u32;
        restart_model(&mut p);
        return Ok(p);
    }

    #[inline(always)]
    pub(crate) fn ctx(&self, r: u32) -> usize {
        return r as usize;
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
        return self.sa.get_u16(c) as u32;
    }

    #[inline(always)]
    pub(crate) fn set_num_stats(&mut self, c: usize, value: u32) {
        self.sa.set_u16(c, value as u16);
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
fn insert_node(p: &mut Model_H, node: usize, indx: u32) {
    let idx = indx as usize;
    p.sa.set_u32(node, p.sa.free_list[idx]);
    p.sa.free_list[idx] = node as u32;
    return;
}

#[inline(always)]
fn remove_node(p: &mut Model_H, indx: u32) -> usize {
    let idx = indx as usize;
    let node = p.sa.free_list[idx] as usize;
    p.sa.free_list[idx] = p.sa.get_u32(node);
    return node;
}

fn split_block(p: &mut Model_H, ptr: usize, old_indx: u32, new_indx: u32) {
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

fn glue_free_blocks(p: &mut Model_H) {
    let mut n: u32 = 0;
    p.sa.glue_count = 255;
    if p.sa.lo_unit != p.sa.hi_unit {
        p.sa.set_u16(p.sa.lo_unit, 1);
    }
    let mut i: usize = 0;
    while i < NUM_INDEXES {
        let nu = p.sa.i2u(i as u32) as u16;
        let mut next = p.sa.free_list[i];
        p.sa.free_list[i] = 0;
        while next != 0 {
            let un = next as usize;
            let tmp = next;
            next = p.sa.get_u32(un);
            p.sa.set_u16(un, EMPTY_NODE_H);
            p.sa.set_u16(un + 2, nu);
            p.sa.set_u32(un + 4, n);
            n = tmp;
        }
        i += 1;
    }

    let mut head = n;
    let mut prev_is_head = true;
    let mut prev_node: usize = 0;
    let mut cur = n;
    while cur != 0 {
        let node = cur as usize;
        let mut nu = p.sa.get_u16(node + 2) as u32;
        cur = p.sa.get_u32(node + 4);
        if nu == 0 {
            if prev_is_head {
                head = cur;
            } else {
                p.sa.set_u32(prev_node + 4, cur);
            }
            continue;
        }
        prev_is_head = false;
        prev_node = node;
        loop {
            let node2 = node + u2b(nu);
            let nu2 = p.sa.get_u16(node2 + 2) as u32;
            nu += nu2;
            if p.sa.get_u16(node2) != EMPTY_NODE_H || nu >= 0x10000 {
                break;
            }
            p.sa.set_u16(node + 2, nu as u16);
            p.sa.set_u16(node2 + 2, 0);
        }
    }

    let mut n2 = head;
    while n2 != 0 {
        let node = n2 as usize;
        let mut nu = p.sa.get_u16(node + 2) as u32;
        n2 = p.sa.get_u32(node + 4);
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

fn alloc_units_rare(p: &mut Model_H, indx: u32) -> Option<usize> {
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

fn alloc_units(p: &mut Model_H, indx: u32) -> Option<usize> {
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

fn restart_model(p: &mut Model_H) {
    p.sa.free_list = [0; NUM_INDEXES];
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

    p.sa.set_u16(mc, 256);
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

    let mut i2: usize = 0;
    while i2 < 128 {
        let mut k: usize = 0;
        while k < 8 {
            let val = (BIN_SCALE - (INIT_BIN_ESC[k] as u32) / ((i2 + 2) as u32)) as u16;
            let mut m: usize = 0;
            while m < 64 {
                p.bin_summ[i2][k + m] = val;
                m += 8;
            }
            k += 1;
        }
        i2 += 1;
    }
    let mut i3: usize = 0;
    while i3 < 25 {
        let summ = ((5 * i3 + 10) << (PERIOD_BITS - 4)) as u16;
        let mut k: usize = 0;
        while k < 16 {
            p.see[i3][k] = See {
                summ,
                shift: PERIOD_BITS as u8 - 4,
                count: 4,
            };
            k += 1;
        }
        i3 += 1;
    }
    p.dummy_see = See {
        summ: 0,
        shift: PERIOD_BITS as u8,
        count: 64,
    };
    return;
}

fn create_successors(p: &mut Model_H) -> Option<usize> {
    let mut c = p.min_context;
    let mut up_branch = p.sa.get_successor(p.found_state);
    let mut ps = [0usize; H_ORDER_MAX as usize + 1];
    let mut num_ps: usize = 0;
    if p.order_fall != 0 {
        ps[num_ps] = p.found_state;
        num_ps += 1;
    }
    while p.suffix(c) != 0 {
        c = p.suffix(c);
        let s: usize;
        if p.num_stats(c) != 1 {
            let sym = p.sa.get_state(p.found_state).symbol;
            let mut off = p.stats(c);
            while p.sa.get_state(off).symbol != sym {
                off += 6;
            }
            s = off;
        } else {
            s = Model_H::one_state(c);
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
    let new_freq: u8;
    if p.num_stats(c) == 1 {
        new_freq = p.sa.get_state(Model_H::one_state(c)).freq;
    } else {
        let mut off = p.stats(c);
        while p.sa.get_state(off).symbol != new_sym {
            off += 6;
        }
        let cf = p.sa.get_state(off).freq as u32 - 1;
        let s0 = p.summ_freq(c) - p.num_stats(c) - cf;
        if 2 * cf <= s0 {
            new_freq = (1 + (5 * cf > s0) as u32) as u8;
        } else {
            new_freq = (1 + (2 * cf + s0 - 1) / (2 * s0) + 1) as u8;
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
        p.set_num_stats(c1, 1);
        let one = Model_H::one_state(c1);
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

fn update_model(p: &mut Model_H) {
    let fs = p.found_state;
    let fs_freq = p.sa.get_state(fs).freq as u32;
    let fs_symbol = p.sa.get_state(fs).symbol;
    if fs_freq < MAX_FREQ / 4 && p.suffix(p.min_context) != 0 {
        let c = p.suffix(p.min_context);
        if p.num_stats(c) == 1 {
            let s = Model_H::one_state(c);
            let mut st = p.sa.get_state(s);
            if st.freq < 32 {
                st.freq += 1;
                p.sa.set_state(s, st);
            }
        } else {
            let mut s = p.stats(c);
            if p.sa.get_state(s).symbol != fs_symbol {
                loop {
                    s = state_at(s, 1);
                    if p.sa.get_state(s).symbol == fs_symbol {
                        break;
                    }
                }
                let prev = state_at(s, -1);
                if p.sa.get_state(s).freq >= p.sa.get_state(prev).freq {
                    p.sa.swap_states(s, prev);
                    s = prev;
                }
            }
            if (p.sa.get_state(s).freq as u32) < MAX_FREQ - 9 {
                let mut st = p.sa.get_state(s);
                st.freq = st.freq.wrapping_add(2);
                p.sa.set_state(s, st);
                p.set_summ_freq(c, p.summ_freq(c).wrapping_add(2));
            }
        }
    }

    if p.order_fall == 0 {
        let mc = create_successors(p);
        match mc {
            None => {
                restart_model(p);
                return;
            }
            Some(mc_off) => {
                p.max_context = mc_off;
                p.min_context = mc_off;
                p.sa.set_successor(p.found_state, mc_off as u32);
                return;
            }
        }
    }

    p.sa.set_u8(p.sa.text, fs_symbol);
    p.sa.text += 1;
    if p.sa.text >= p.sa.units_start {
        restart_model(p);
        return;
    }
    let mut max_successor = p.sa.text as u32;
    let mut min_successor = p.sa.get_successor(fs);

    if min_successor != 0 {
        if min_successor <= max_successor {
            match create_successors(p) {
                None => {
                    restart_model(p);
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
    } else {
        p.sa.set_successor(fs, max_successor);
        min_successor = p.min_context as u32;
    }

    let mc = p.min_context;
    let mut c = p.max_context;
    p.max_context = p.ctx(min_successor);
    p.min_context = p.max_context;
    if c == mc {
        return;
    }

    let ns = p.num_stats(mc);
    let s0 = p.summ_freq(mc) - ns - (p.sa.get_state(fs).freq as u32 - 1);
    loop {
        let ns1 = p.num_stats(c);
        let mut sum: u32;
        if ns1 != 1 {
            if (ns1 & 1) == 0 {
                let old_nu = ns1 >> 1;
                let i = p.sa.u2i(old_nu);
                if i != p.sa.u2i(old_nu + 1) {
                    let ptr = match alloc_units(p, i + 1) {
                        Some(ptr) => ptr,
                        None => {
                            restart_model(p);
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
            sum +=
                (2 * ns1 < ns) as u32 + 2 * (((4 * ns1 <= ns) as u32) & ((sum <= 8 * ns1) as u32));
        } else {
            let s_off = match alloc_units(p, 0) {
                Some(off) => off,
                None => {
                    restart_model(p);
                    return;
                }
            };
            let one = Model_H::one_state(c);
            let one_state = p.sa.get_state(one);
            let mut freq = one_state.freq as u32;
            p.sa.set_state(s_off, one_state);
            p.set_stats(c, s_off);
            if freq < MAX_FREQ / 4 - 1 {
                freq <<= 1;
            } else {
                freq = MAX_FREQ - 4;
            }
            let mut st = p.sa.get_state(s_off);
            st.freq = freq as u8;
            p.sa.set_state(s_off, st);
            sum = freq + p.init_esc + (ns > 3) as u32;
        }

        let s_off = p.stats(c) + (ns1 as usize) * 6;
        let cf0 = 2 * (sum + 6) * p.sa.get_state(fs).freq as u32;
        let sf = s0 + sum;
        let mut st = p.sa.get_state(s_off);
        st.symbol = fs_symbol;
        p.sa.set_state(s_off, st);
        p.set_num_stats(c, ns1 + 1);
        p.sa.set_successor(s_off, max_successor);
        let mut cf = cf0;
        if cf < 6 * sf {
            cf = 1 + (cf > sf) as u32 + (cf >= 4 * sf) as u32;
            sum += 3;
        } else {
            cf = 4 + (cf >= 9 * sf) as u32 + (cf >= 12 * sf) as u32 + (cf >= 15 * sf) as u32;
            sum += cf;
        }
        p.set_summ_freq(c, sum);
        let mut st2 = p.sa.get_state(s_off);
        st2.freq = cf as u8;
        p.sa.set_state(s_off, st2);

        c = p.suffix(c);
        if c == mc {
            break;
        }
    }
    return;
}

fn rescale(p: &mut Model_H) {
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
    let mut i = p.num_stats(mc).wrapping_sub(1);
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
        esc_freq = esc_freq.wrapping_add(i2);
        let num_stats = p.num_stats(mc);
        let num_stats_new = num_stats - i2;
        p.set_num_stats(mc, num_stats_new);
        let n0 = (num_stats + 1) >> 1;

        if num_stats_new == 1 {
            let mut freq = p.sa.get_state(stats).freq as u32;
            loop {
                esc_freq >>= 1;
                freq = (freq + 1) >> 1;
                if esc_freq <= 1 {
                    break;
                }
            }
            let one = Model_H::one_state(mc);
            let st = p.sa.get_state(stats);
            p.sa.set_state(one, st);
            let mut st_one = p.sa.get_state(one);
            st_one.freq = freq as u8;
            p.sa.set_state(one, st_one);
            p.found_state = one;
            insert_node(p, stats, p.sa.u2i(n0));
            return;
        }

        let n1 = (num_stats_new + 1) >> 1;
        if n0 != n1 {
            let i0 = p.sa.u2i(n0);
            let i1 = p.sa.u2i(n1);
            if i0 != i1 {
                if p.sa.free_list[i1 as usize] != 0 {
                    let ptr = remove_node(p, i1);
                    p.set_stats(mc, ptr);
                    p.sa.copy_units(ptr, stats, n1 as usize);
                    insert_node(p, stats, i0);
                } else {
                    split_block(p, stats, i0, i1);
                }
            }
        }
    }
    p.set_summ_freq(
        mc,
        sum_freq.wrapping_add(esc_freq).wrapping_sub(esc_freq >> 1),
    );
    p.found_state = p.stats(mc);
    return;
}

#[inline(always)]
pub(crate) fn make_esc_freq(p: &mut Model_H, num_masked: u32) -> (See_Ref, u32) {
    let mc = p.min_context;
    let num_stats = p.num_stats(mc);
    if num_stats == 256 {
        let mut see = p.dummy_see;
        see_escape(&mut see);
        p.dummy_see = see;
        return (See_Ref::Dummy, 1);
    }
    let non_masked = num_stats - num_masked;
    let suffix_stats = p.num_stats(p.suffix(mc));
    let idx = ((non_masked < suffix_stats.wrapping_sub(num_stats)) as u32)
        + 2 * ((p.summ_freq(mc) < 11 * num_stats) as u32)
        + 4 * ((num_masked > non_masked) as u32)
        + p.hi_bits_flag;
    let row = p.ns2indx[(non_masked - 1) as usize] as usize;
    let which = See_Ref::Real(row, idx as usize);
    let mut see = p.get_see(which);
    let esc = see_escape(&mut see);
    p.set_see(which, see);
    return (which, esc);
}

#[inline(always)]
fn next_context(p: &mut Model_H) {
    let fs_succ = p.sa.get_successor(p.found_state);
    let c = fs_succ as usize;
    if p.order_fall == 0 && c > p.sa.text {
        p.max_context = c;
        p.min_context = c;
    } else {
        update_model(p);
    }
    return;
}

#[inline(always)]
pub(crate) fn update1(p: &mut Model_H) {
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
pub(crate) fn update1_0(p: &mut Model_H) {
    let s = p.found_state;
    let mc = p.min_context;
    let freq = p.sa.get_state(s).freq as u32;
    let summ = p.summ_freq(mc);
    p.prev_success = (2 * freq > summ) as u32;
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
pub(crate) fn update2(p: &mut Model_H) {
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
pub(crate) fn update_bin(p: &mut Model_H, s: usize) {
    let freq = p.sa.get_state(s).freq as u32;
    let succ = p.sa.get_successor(s);
    let c = succ as usize;
    p.found_state = s;
    p.prev_success = 1;
    p.run_length += 1;
    let mut st = p.sa.get_state(s);
    st.freq = (freq + (freq < 128) as u32) as u8;
    p.sa.set_state(s, st);
    if p.order_fall == 0 && c > p.sa.text {
        p.max_context = c;
        p.min_context = c;
    } else {
        update_model(p);
    }
    return;
}

#[inline(always)]
pub(crate) fn bin_summ_index(p: &mut Model_H) -> (usize, usize) {
    let mc = p.min_context;
    let one = Model_H::one_state(mc);
    let fs_symbol = p.sa.get_state(p.found_state).symbol;
    p.hi_bits_flag = hi_bits_flag_3(fs_symbol);
    let suffix_stats = p.num_stats(p.suffix(mc));
    let col = p.prev_success
        + (((p.run_length >> 26) as u32) & 0x20)
        + p.ns2bs_indx[(suffix_stats - 1) as usize] as u32
        + hi_bits_flag_4(p.sa.get_state(one).symbol)
        + p.hi_bits_flag;
    let row = p.sa.get_state(one).freq as usize - 1;
    return (row, col as usize);
}

// The concrete symbol coder lives in encoder.rs / decoder.rs, where the range coder state and output sink are visible. These small exported helpers keep the model's hot lookups available to those modules.
