//! Shared PPMd model storage: the unit-based sub-allocator, memory accessors for the fixed 12-byte unit layout, and the small state/see records.

use crate::ppmd_codec::common::{Error, General_Error, MEMORY_MAX};

pub(crate) const INT_BITS: u32 = 7;
pub(crate) const PERIOD_BITS: u32 = 7;
pub(crate) const BIN_SCALE: u32 = 1 << (INT_BITS + PERIOD_BITS);
pub(crate) const N1: usize = 4;
pub(crate) const N2: usize = 4;
pub(crate) const N3: usize = 4;
pub(crate) const N4: usize = (128 + 3 - N1 - 2 * N2 - 3 * N3) / 4;
pub(crate) const NUM_INDEXES: usize = N1 + N2 + N3 + N4;
pub(crate) const MAX_FREQ: u32 = 124;
pub(crate) const UNIT_SIZE: usize = 12;
pub(crate) const SYM_END: i32 = -1;
pub(crate) const SYM_ERROR: i32 = -2;
pub(crate) const EMPTY_NODE_H: u16 = 0;
pub(crate) const EMPTY_NODE_I: u32 = 0xFFFF_FFFF;

pub(crate) const EXP_ESCAPE: [u8; 16] = [25, 14, 9, 7, 5, 5, 4, 4, 4, 3, 3, 3, 2, 2, 2, 2];
pub(crate) const INIT_BIN_ESC: [u16; 8] = [
    0x3CDD, 0x1F3F, 0x59BF, 0x48F3, 0x64A1, 0x5ABC, 0x6632, 0x6051,
];

/// A model probability state, stored as 6 bytes in the arena: symbol u8, freq u8, 32-bit successor reference.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct State {
    pub(crate) symbol: u8,
    pub(crate) freq: u8,
    pub(crate) successor: u32,
}

/// The SEE (secondary escape estimation) state.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct See {
    pub(crate) summ: u16,
    pub(crate) shift: u8,
    pub(crate) count: u8,
}

/// A reference to either the shared dummy SEE slot or one entry of a model's SEE table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum See_Ref {
    Dummy,
    Real(usize, usize),
}

/// The unit-based sub-allocator shared by both PPMd models.
pub(crate) struct Sub_Allocator {
    pub(crate) data: Vec<u8>,
    pub(crate) units2indx: [u8; 128],
    pub(crate) indx2units: [u8; NUM_INDEXES + 2],
    pub(crate) free_list: [u32; NUM_INDEXES],
    pub(crate) lo_unit: usize,
    pub(crate) hi_unit: usize,
    pub(crate) text: usize,
    pub(crate) units_start: usize,
    pub(crate) size: u32,
    pub(crate) align_offset: u32,
    pub(crate) glue_count: u32,
}

impl Sub_Allocator {
    pub(crate) fn init(size: u32) -> Result<Sub_Allocator, Error> {
        let mut units2indx = [0u8; 128];
        let mut indx2units = [0u8; NUM_INDEXES + 2];
        let mut k: usize = 0;
        let mut i: usize = 0;
        while i < NUM_INDEXES {
            let step: usize = if i >= 12 { 4 } else { (i >> 2) + 1 };
            let mut j: usize = 0;
            while j < step {
                units2indx[k] = i as u8;
                k += 1;
                j += 1;
            }
            indx2units[i] = k as u8;
            i += 1;
        }
        if size as usize > MEMORY_MAX {
            return Err(Error::General(General_Error::Memory_Limit_Exceeded));
        }
        let align_offset = (4u32.wrapping_sub(size)) & 3;
        let total = align_offset as usize + size as usize;
        let data = vec![0u8; total];
        return Ok(Sub_Allocator {
            data,
            units2indx,
            indx2units,
            free_list: [0; NUM_INDEXES],
            lo_unit: 0,
            hi_unit: 0,
            text: 0,
            units_start: 0,
            size,
            align_offset,
            glue_count: 0,
        });
    }

    #[inline(always)]
    pub(crate) fn get_u8(&self, off: usize) -> u8 {
        return self.data[off];
    }

    #[inline(always)]
    pub(crate) fn set_u8(&mut self, off: usize, value: u8) {
        self.data[off] = value;
        return;
    }

    #[inline(always)]
    pub(crate) fn get_u16(&self, off: usize) -> u16 {
        return (self.data[off] as u16) | ((self.data[off + 1] as u16) << 8);
    }

    #[inline(always)]
    pub(crate) fn set_u16(&mut self, off: usize, value: u16) {
        self.data[off] = value as u8;
        self.data[off + 1] = (value >> 8) as u8;
        return;
    }

    #[inline(always)]
    pub(crate) fn get_u32(&self, off: usize) -> u32 {
        return (self.data[off] as u32)
            | ((self.data[off + 1] as u32) << 8)
            | ((self.data[off + 2] as u32) << 16)
            | ((self.data[off + 3] as u32) << 24);
    }

    #[inline(always)]
    pub(crate) fn set_u32(&mut self, off: usize, value: u32) {
        self.data[off] = value as u8;
        self.data[off + 1] = (value >> 8) as u8;
        self.data[off + 2] = (value >> 16) as u8;
        self.data[off + 3] = (value >> 24) as u8;
        return;
    }

    #[inline(always)]
    pub(crate) fn get_state(&self, off: usize) -> State {
        return State {
            symbol: self.data[off],
            freq: self.data[off + 1],
            successor: self.get_u32(off + 2),
        };
    }

    #[inline(always)]
    pub(crate) fn set_state(&mut self, off: usize, state: State) {
        self.data[off] = state.symbol;
        self.data[off + 1] = state.freq;
        self.set_u32(off + 2, state.successor);
        return;
    }

    #[inline(always)]
    pub(crate) fn get_successor(&self, state_off: usize) -> u32 {
        return self.get_u32(state_off + 2);
    }

    #[inline(always)]
    pub(crate) fn set_successor(&mut self, state_off: usize, value: u32) {
        self.set_u32(state_off + 2, value);
        return;
    }

    #[inline(always)]
    pub(crate) fn swap_states(&mut self, a: usize, b: usize) {
        let sa = self.get_state(a);
        let sb = self.get_state(b);
        self.set_state(a, sb);
        self.set_state(b, sa);
        return;
    }

    #[inline(always)]
    pub(crate) fn copy_units(&mut self, dst: usize, src: usize, nu: usize) {
        let len = nu * UNIT_SIZE;
        self.data.copy_within(src..src + len, dst);
        return;
    }

    #[inline(always)]
    pub(crate) fn u2i(&self, nu: u32) -> u32 {
        return self.units2indx[(nu - 1) as usize] as u32;
    }

    #[inline(always)]
    pub(crate) fn i2u(&self, indx: u32) -> u32 {
        return self.indx2units[indx as usize] as u32;
    }
}

#[inline(always)]
pub(crate) fn u2b(nu: u32) -> usize {
    return nu as usize * UNIT_SIZE;
}

#[inline(always)]
pub(crate) fn state_at(state: usize, delta: isize) -> usize {
    return (state as isize + delta * UNIT_SIZE as isize / 2) as usize;
}

#[inline(always)]
pub(crate) fn state_index(state: usize, base: usize) -> usize {
    return (state - base) / (UNIT_SIZE / 2);
}

#[inline(always)]
pub(crate) fn hi_bits_prepare(sym: u8) -> u32 {
    return sym as u32 + 0xC0;
}

#[inline(always)]
pub(crate) fn hi_bits_flag_3(sym: u8) -> u32 {
    return ((sym as u32 + 0xC0) >> (8 - 3)) & (1 << 3);
}

#[inline(always)]
pub(crate) fn hi_bits_flag_4(sym: u8) -> u32 {
    return ((sym as u32 + 0xC0) >> (8 - 4)) & (1 << 4);
}

#[inline(always)]
pub(crate) fn get_mean(summ: u32) -> u32 {
    return (summ + (1 << (PERIOD_BITS - 2))) >> PERIOD_BITS;
}

#[inline(always)]
pub(crate) fn see_update(see: &mut See) {
    if (see.shift as u32) < PERIOD_BITS {
        see.count = see.count.wrapping_sub(1);
        if see.count == 0 {
            see.summ <<= 1;
            see.count = (3u32 << see.shift) as u8;
            see.shift += 1;
        }
    }
    return;
}

#[inline(always)]
pub(crate) fn see_escape(see: &mut See) -> u32 {
    let summ = see.summ as u32;
    let r = summ >> see.shift;
    see.summ = (summ - r) as u16;
    return r + (r == 0) as u32;
}

pub(crate) fn ns2bs_init(ns2bs: &mut [u8; 256]) {
    ns2bs[0] = 0 << 1;
    ns2bs[1] = 1 << 1;
    let mut i: usize = 2;
    while i < 11 {
        ns2bs[i] = 2 << 1;
        i += 1;
    }
    while i < 256 {
        ns2bs[i] = 3 << 1;
        i += 1;
    }
    return;
}

pub(crate) const TOP_7Z: u32 = 1 << 24;
pub(crate) const TOP_I: u32 = 1 << 24;
pub(crate) const BOT_I: u32 = 1 << 15;

/// Range coder for var.H encoding.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Encoder_H {
    pub(crate) low: u64,
    pub(crate) range_: u32,
    pub(crate) cache: u8,
    pub(crate) cache_size: u64,
}

/// Range decoder state for var.H.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Decoder_H {
    pub(crate) range_: u32,
    pub(crate) code: u32,
}

/// Carryless range coder state for var.I (encoder and decoder).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Coder_I {
    pub(crate) low: u32,
    pub(crate) range_: u32,
    pub(crate) code: u32,
}
