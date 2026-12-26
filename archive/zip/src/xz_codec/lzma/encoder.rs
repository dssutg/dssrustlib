//! LZMA/LZMA2 encoder core and match finder.

use crate::xz_codec::lzma::common::*;
use crate::xz_codec::lzma::errors::{general_error, Error, General_Error};
use crate::xz_codec::lzma::io::output_grow_capacity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Optimal {
    pub price: u32,
    pub state: u16,
    pub extra: u16,
    pub len: u32,
    pub dist: u32,
    pub reps: [u32; NUM_REPS],
}

impl Default for Optimal {
    fn default() -> Self {
        return Optimal {
            price: 0,
            state: 0,
            extra: 0,
            len: 0,
            dist: 0,
            reps: [0; NUM_REPS],
        };
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Len_Enc {
    pub low: [u16; NUM_POS_STATES_MAX << (LEN_NUM_LOW_BITS + 1)],
    pub high: [u16; LEN_NUM_HIGH_SYMBOLS],
}

impl Default for Len_Enc {
    fn default() -> Self {
        return Len_Enc {
            low: [0; NUM_POS_STATES_MAX << (LEN_NUM_LOW_BITS + 1)],
            high: [0; LEN_NUM_HIGH_SYMBOLS],
        };
    }
}

#[derive(Clone)]
pub(crate) struct Len_Price_Enc {
    pub table_size: u32,
    pub prices: [[u32; LEN_NUM_SYMBOLS_TOTAL]; NUM_POS_STATES_MAX],
}

impl Default for Len_Price_Enc {
    fn default() -> Self {
        return Len_Price_Enc {
            table_size: 0,
            prices: [[0; LEN_NUM_SYMBOLS_TOTAL]; NUM_POS_STATES_MAX],
        };
    }
}

#[derive(Clone)]
pub(crate) struct Encoder_State {
    pub state: u32,
    pub reps: [u32; NUM_REPS],
    pub pos_align_encoder: [u16; ALIGN_TABLE_SIZE],
    pub is_rep: [u16; NUM_STATES],
    pub is_rep_g0: [u16; NUM_STATES],
    pub is_rep_g1: [u16; NUM_STATES],
    pub is_rep_g2: [u16; NUM_STATES],
    pub is_match: [[u16; NUM_POS_STATES_MAX]; NUM_STATES],
    pub is_rep0_long: [[u16; NUM_POS_STATES_MAX]; NUM_STATES],
    pub pos_slot_encoder: [[u16; 1 << NUM_POS_SLOT_BITS]; NUM_LEN_TO_POS_STATES],
    pub pos_encoders: [u16; NUM_FULL_DISTANCES],
    pub len_probs: Len_Enc,
    pub rep_len_probs: Len_Enc,
}

impl Default for Encoder_State {
    fn default() -> Self {
        return Encoder_State {
            state: 0,
            reps: [0; NUM_REPS],
            pos_align_encoder: [0; ALIGN_TABLE_SIZE],
            is_rep: [0; NUM_STATES],
            is_rep_g0: [0; NUM_STATES],
            is_rep_g1: [0; NUM_STATES],
            is_rep_g2: [0; NUM_STATES],
            is_match: [[0; NUM_POS_STATES_MAX]; NUM_STATES],
            is_rep0_long: [[0; NUM_POS_STATES_MAX]; NUM_STATES],
            pos_slot_encoder: [[0; 1 << NUM_POS_SLOT_BITS]; NUM_LEN_TO_POS_STATES],
            pos_encoders: [0; NUM_FULL_DISTANCES],
            len_probs: Len_Enc::default(),
            rep_len_probs: Len_Enc::default(),
        };
    }
}

#[derive(Clone)]
pub(crate) struct Match_Finder {
    pub buf: Vec<u8>,
    pub buf_pos: usize,
    pub pos: u32,
    pub pos_limit: u32,
    pub stream_pos: u32,
    pub len_limit: u32,
    pub cyclic_pos: u32,
    pub cyclic_size: u32,
    pub kind: Match_Finder_Kind,
    pub stream_end: bool,
    pub bt_mode: bool,
    pub num_hash_bytes: u32,
    pub direct_rem: i64,
    pub match_max_len: u32,
    pub hash: Vec<u32>,
    pub son: Vec<u32>,
    pub hash_mask: u32,
    pub cut_value: u32,
    pub keep_size_after: u32,
    pub history_size: u32,
    pub fixed_hash_size: u32,
    pub crc: [u32; 256],
    pub block_size: usize,
    pub keep_before: u32,
    pub streaming: bool,
}

impl Default for Match_Finder {
    fn default() -> Self {
        return Match_Finder {
            buf: Vec::new(),
            buf_pos: 0,
            pos: 0,
            pos_limit: 0,
            stream_pos: 0,
            len_limit: 0,
            cyclic_pos: 0,
            cyclic_size: 0,
            kind: Match_Finder_Kind::HC4,
            stream_end: false,
            bt_mode: false,
            num_hash_bytes: 0,
            direct_rem: 0,
            match_max_len: 0,
            hash: Vec::new(),
            son: Vec::new(),
            hash_mask: 0,
            cut_value: 0,
            keep_size_after: 0,
            history_size: 0,
            fixed_hash_size: 0,
            crc: [0; 256],
            block_size: 0,
            keep_before: 0,
            streaming: false,
        };
    }
}

#[derive(Clone)]
pub(crate) struct LZMA2_Chunker {
    pub src_pos: i64,
    pub props_byte: u8,
    pub need_init_state: bool,
    pub need_init_prop: bool,
}

pub(crate) struct Range_Encoder {
    pub range_: u32,
    pub cache: u32,
    pub low: u64,
    pub cache_size: u64,
    pub start: usize,
    pub pos: usize,
    pub buf: Vec<u8>,
    pub cap: usize,
    pub limit: usize,
    pub grow_err: Option<Error>,
}

impl Default for Range_Encoder {
    fn default() -> Self {
        return Range_Encoder {
            range_: 0xFFFF_FFFF,
            cache: 0,
            low: 0,
            cache_size: 0,
            start: 0,
            pos: 0,
            buf: Vec::new(),
            cap: 0,
            limit: 0,
            grow_err: None,
        };
    }
}

pub(crate) struct Encoder {
    pub probs: Encoder_State,
    pub mf: Match_Finder,
    pub opt_cur: u32,
    pub opt_end: u32,
    pub longest_match_len: u32,
    pub num_pairs: u32,
    pub num_avail: u32,
    pub num_fast_bytes: u32,
    pub additional_offset: u32,
    pub lp_mask: u32,
    pub pb_mask: u32,
    pub lit_probs: Vec<u16>,
    pub saved_lit_probs: Vec<u16>,
    pub saved: Encoder_State,
    pub rc: Range_Encoder,
    pub back_res: u32,
    pub lc: u32,
    pub lp: u32,
    pub pb: u32,
    pub fast_mode: bool,
    pub write_end_mark: bool,
    pub finished: bool,
    pub need_init: bool,
    pub now_pos64: u64,
    pub match_price_count: u32,
    pub rep_len_enc_counter: i32,
    pub dist_table_size: u32,
    pub dict_size: u32,
    pub input: Vec<u8>,
    pub prob_prices: [u32; BIT_MODEL_TOTAL as usize >> NUM_MOVE_REDUCING_BITS],
    pub matches: [u32; (MATCH_MAX_LEN * 2 + 2) as usize],
    pub align_prices: [u32; ALIGN_TABLE_SIZE],
    pub pos_slot_prices: [[u32; DIST_TABLE_SIZE_MAX]; NUM_LEN_TO_POS_STATES],
    pub distances_prices: [[u32; NUM_FULL_DISTANCES]; NUM_LEN_TO_POS_STATES],
    pub len_enc: Len_Price_Enc,
    pub rep_len_enc: Len_Price_Enc,
    pub opt: [Optimal; NUM_OPTS],
}

impl Default for Encoder {
    fn default() -> Self {
        return Encoder {
            probs: Encoder_State::default(),
            mf: Match_Finder::default(),
            opt_cur: 0,
            opt_end: 0,
            longest_match_len: 0,
            num_pairs: 0,
            num_avail: 0,
            num_fast_bytes: 0,
            additional_offset: 0,
            lp_mask: 0,
            pb_mask: 0,
            lit_probs: Vec::new(),
            saved_lit_probs: Vec::new(),
            saved: Encoder_State::default(),
            rc: Range_Encoder::default(),
            back_res: 0,
            lc: 0,
            lp: 0,
            pb: 0,
            fast_mode: false,
            write_end_mark: false,
            finished: false,
            need_init: false,
            now_pos64: 0,
            match_price_count: 0,
            rep_len_enc_counter: 0,
            dist_table_size: 0,
            dict_size: 0,
            input: Vec::new(),
            prob_prices: [0; BIT_MODEL_TOTAL as usize >> NUM_MOVE_REDUCING_BITS],
            matches: [0; (MATCH_MAX_LEN * 2 + 2) as usize],
            align_prices: [0; ALIGN_TABLE_SIZE],
            pos_slot_prices: [[0; DIST_TABLE_SIZE_MAX]; NUM_LEN_TO_POS_STATES],
            distances_prices: [[0; NUM_FULL_DISTANCES]; NUM_LEN_TO_POS_STATES],
            len_enc: Len_Price_Enc::default(),
            rep_len_enc: Len_Price_Enc::default(),
            opt: [Optimal::default(); NUM_OPTS],
        };
    }
}

/// Returns the signed-offset byte at `buf[base + offset]`.
#[inline]
fn byte_at(buf: &[u8], base: usize, offset: isize) -> u8 {
    let index = (base as isize + offset) as usize;
    return buf[index];
}

fn mf_hash_mask(mf: &Match_Finder, hs_in: u32) -> u32 {
    if mf.num_hash_bytes == 2 {
        return (1 << 16) - 1;
    }
    let mut hs = hs_in;
    if hs != 0 {
        hs -= 1;
    }
    hs |= hs >> 1;
    hs |= hs >> 2;
    hs |= hs >> 4;
    hs |= hs >> 8;
    hs >>= 1;
    if hs >= 1 << 24 {
        if mf.num_hash_bytes == 3 {
            hs = (1 << 24) - 1;
        } else {
            hs >>= 1;
        }
    }
    hs |= (1 << 16) - 1;
    if mf.num_hash_bytes >= 5 {
        hs |= (256 << MF_CRC_SHIFT_2) - 1;
    }
    return hs;
}

pub(crate) fn mf_setup(
    mf: &mut Match_Finder,
    kind: Match_Finder_Kind,
    history_size: u32,
    match_max_len: u32,
    keep_after_in: u32,
    cut_value: u32,
    expected_size: u64,
) -> (u64, u64) {
    mf.kind = kind;
    mf.bt_mode = match kind {
        Match_Finder_Kind::HC4 => false,
        Match_Finder_Kind::HC5 => false,
        Match_Finder_Kind::BT2 => true,
        Match_Finder_Kind::BT3 => true,
        Match_Finder_Kind::BT4 => true,
        Match_Finder_Kind::BT5 => true,
        Match_Finder_Kind::Invalid => false,
    };
    mf.num_hash_bytes = match mf_hash_bytes(kind) {
        Ok(n) => n,
        Err(_) => 0,
    };
    mf.cut_value = cut_value;

    let mut keep_after = keep_after_in;
    keep_after = keep_after.wrapping_add(match_max_len);
    if keep_after < mf.num_hash_bytes {
        keep_after = mf.num_hash_bytes;
    }
    mf.keep_size_after = keep_after;

    let hs = mf_hash_mask(mf, history_size);
    let mut hs_cur = hs;
    if expected_size < history_size as u64 {
        hs_cur = mf_hash_mask(mf, expected_size as u32);
        if hs_cur >= hs {
            hs_cur = hs;
        }
    }
    mf.hash_mask = hs_cur;

    let mut fixed: u32 = 0;
    if mf.num_hash_bytes > 2 {
        fixed += MF_HASH2_SIZE;
    }
    if mf.num_hash_bytes > 3 {
        fixed += MF_HASH3_SIZE;
    }
    mf.fixed_hash_size = fixed;
    mf.match_max_len = match_max_len;
    mf.history_size = history_size;
    mf.cyclic_size = history_size + 1;

    let hash_size_sum = hs as u64 + 1 + fixed as u64;
    let mut num_sons = mf.cyclic_size as u64;
    if mf.bt_mode {
        num_sons <<= 1;
    }
    let total = (hash_size_sum + num_sons + 15) & !15u64;
    return (total, hash_size_sum);
}

pub(crate) fn mf_create(
    mf: &mut Match_Finder,
    kind: Match_Finder_Kind,
    history_size: u32,
    match_max_len: u32,
    keep_after: u32,
    cut_value: u32,
    expected_size: u64,
) -> Result<(), Error> {
    let setup = mf_setup(
        mf,
        kind,
        history_size,
        match_max_len,
        keep_after,
        cut_value,
        expected_size,
    );
    let total = setup.0;
    let hash_size_sum = setup.1;
    if total > (usize::MAX / std::mem::size_of::<u32>()) as u64 {
        return Err(general_error(General_Error::Allocation_Failed));
    }
    let hash_len = (mf.hash_mask as usize) + 1 + mf.fixed_hash_size as usize;
    let full_hash_len = hash_size_sum as usize;
    let son_len = if mf.bt_mode {
        (mf.cyclic_size as usize) * 2
    } else {
        mf.cyclic_size as usize
    };
    mf.hash = vec![0u32; full_hash_len];
    mf.son = vec![0u32; son_len];
    let _ = hash_len;
    let mut i: usize = 0;
    while i < 256 {
        let mut r = i as u32;
        let mut bit: usize = 0;
        while bit < 8 {
            r = (r >> 1) ^ (MF_CRC_POLY & (0u32.wrapping_sub(r & 1)));
            bit += 1;
        }
        mf.crc[i] = r;
        i += 1;
    }
    return Ok(());
}

pub(crate) fn encoder_history(dict_size: u32) -> u32 {
    if dict_size == (2u32 << 30) || dict_size == (3u32 << 30) {
        return dict_size - 1;
    }
    return dict_size;
}

pub(crate) fn encoder_memory(opts: Options, expected_size: u64, lzma2: bool) -> u64 {
    let mut mf = Match_Finder::default();
    let setup = mf_setup(
        &mut mf,
        opts.match_finder,
        encoder_history(opts.dict_size),
        opts.nice_len,
        MATCH_MAX_LEN + 1,
        opts.depth,
        expected_size,
    );
    let refs = setup.0;
    let mut lit = ((LITERAL_CODER_SIZE << (opts.lc as usize + opts.lp as usize))
        * std::mem::size_of::<u16>()) as u64;
    if lzma2 {
        lit *= 2;
    }
    return refs * std::mem::size_of::<u32>() as u64 + lit;
}

#[inline]
fn mf_avail(mf: &Match_Finder) -> u32 {
    return mf.stream_pos.wrapping_sub(mf.pos);
}

pub(crate) fn mf_avail_pub(mf: &Match_Finder) -> u32 {
    return mf_avail(mf);
}

fn mf_read_block(mf: &mut Match_Finder) {
    if mf.stream_end {
        return;
    }
    let mut cur = 0xFFFF_FFFFu32.wrapping_sub(mf_avail(mf));
    if (cur as u64) > (mf.direct_rem as u64) {
        cur = mf.direct_rem as u32;
    }
    mf.stream_pos = mf.stream_pos.wrapping_add(cur);
    mf.direct_rem -= cur as i64;
    if mf.direct_rem == 0 {
        mf.stream_end = true;
    }
    return;
}

pub(crate) fn mf_move_block(mf: &mut Match_Finder) {
    let offset = mf.buf_pos as isize - mf.keep_before as isize;
    let align_mask = BLOCK_MOVE_ALIGN as isize - 1;
    let keep = ((offset & align_mask) as usize) + mf.keep_before as usize;
    let src = (offset & !align_mask) as usize;
    let len = keep + mf_avail(mf) as usize;
    if src + len <= mf.buf.len() && len <= mf.buf.len() {
        mf.buf.copy_within(src..src + len, 0);
    }
    mf.buf_pos = keep;
    return;
}

pub(crate) fn mf_room(mf: &Match_Finder) -> usize {
    let used = mf.buf_pos + mf_avail(mf) as usize;
    if used >= mf.block_size {
        return 0;
    }
    return mf.block_size - used;
}

fn mf_set_limits(mf: &mut Match_Finder) {
    let mut n = MF_MAX_VAL_FOR_NORMALIZE.wrapping_sub(mf.pos);
    if n == 0 {
        n = 0xFFFF_FFFF;
    }
    let mut k = mf.cyclic_size.wrapping_sub(mf.cyclic_pos);
    if k < n {
        n = k;
    }
    k = mf_avail(mf);
    let mut mm = mf.match_max_len;
    if k > mf.keep_size_after {
        k -= mf.keep_size_after;
    } else if k >= mm {
        k -= mm;
        k += 1;
    } else {
        mm = k;
        if k != 0 {
            k = 1;
        }
    }
    mf.len_limit = mm;
    if k < n {
        n = k;
    }
    mf.pos_limit = mf.pos.wrapping_add(n);
    return;
}

fn mf_normalize(sub: u32, items: &mut [u32], count: usize) {
    let mut i: usize = 0;
    while i < count {
        let value = items[i];
        if value > sub {
            items[i] = value - sub;
        } else {
            items[i] = 0;
        }
        i += 1;
    }
    return;
}

fn mf_check_limits(mf: &mut Match_Finder) {
    if mf.keep_size_after == mf_avail(mf) {
        mf_read_block(mf);
    }
    let mut normalize = mf.pos == MF_MAX_VAL_FOR_NORMALIZE && mf_avail(mf) >= mf.num_hash_bytes;
    if MF_MAX_VAL_FOR_NORMALIZE != 0 {
        normalize = normalize && mf.pos > mf.history_size + 1;
    }
    if normalize {
        let sub = mf.pos - mf.history_size - 1;
        mf.pos -= sub;
        mf.stream_pos -= sub;
        let hash_count = mf.hash_mask as usize + 1 + mf.fixed_hash_size as usize;
        mf_normalize(sub, &mut mf.hash, hash_count);
        let mut num_sons = mf.cyclic_size as usize;
        if mf.bt_mode {
            num_sons <<= 1;
        }
        mf_normalize(sub, &mut mf.son, num_sons);
    }
    if mf.cyclic_pos == mf.cyclic_size {
        mf.cyclic_pos = 0;
    }
    mf_set_limits(mf);
    return;
}

fn mf_move_pos(mf: &mut Match_Finder) {
    mf.cyclic_pos += 1;
    mf.buf_pos += 1;
    mf.pos += 1;
    if mf.pos == mf.pos_limit {
        mf_check_limits(mf);
    }
    return;
}

fn mf_init(mf: &mut Match_Finder, input: &[u8]) {
    let clear_count = mf.hash_mask as usize + 1 + mf.fixed_hash_size as usize;
    let mut i: usize = 0;
    while i < clear_count && i < mf.hash.len() {
        mf.hash[i] = MF_EMPTY_HASH;
        i += 1;
    }
    if !mf.streaming {
        mf.buf = input.to_vec();
        mf.buf_pos = 0;
        mf.direct_rem = input.len() as i64;
        mf.pos = 1;
        mf.stream_pos = 1;
        mf.stream_end = false;
        mf_read_block(mf);
    }
    mf.cyclic_pos = mf.pos;
    mf_set_limits(mf);
    return;
}

fn hc_get_matches_spec(
    buf: &[u8],
    cur_base: usize,
    len_limit: u32,
    mut cur_match: u32,
    pos: u32,
    son: &mut [u32],
    cyclic_pos: u32,
    cyclic_size: u32,
    mut cut_value: u32,
    d: &mut [u32],
    mut d_pos: usize,
    mut max_len: u32,
) -> usize {
    son[cyclic_pos as usize] = cur_match;
    loop {
        if cur_match == 0 {
            break;
        }
        let delta = pos.wrapping_sub(cur_match);
        if delta >= cyclic_size {
            break;
        }
        let index = if cyclic_pos < delta {
            (cyclic_pos + cyclic_size - delta) as usize
        } else {
            (cyclic_pos - delta) as usize
        };
        cur_match = son[index];
        let diff = -(delta as isize);
        if byte_at(buf, cur_base, max_len as isize)
            == byte_at(buf, cur_base, max_len as isize + diff)
        {
            let mut c: usize = 0;
            loop {
                if byte_at(buf, cur_base, c as isize) != byte_at(buf, cur_base, c as isize + diff) {
                    break;
                }
                c += 1;
                if c == len_limit as usize {
                    d[d_pos] = len_limit;
                    d[d_pos + 1] = delta - 1;
                    d_pos += 2;
                    return d_pos;
                }
            }
            if max_len < c as u32 {
                max_len = c as u32;
                d[d_pos] = c as u32;
                d[d_pos + 1] = delta - 1;
                d_pos += 2;
            }
        }
        cut_value = cut_value.wrapping_sub(1);
        if cut_value == 0 {
            break;
        }
    }
    return d_pos;
}

fn bt_get_matches_spec(
    buf: &[u8],
    cur_base: usize,
    len_limit: u32,
    mut cur_match: u32,
    pos: u32,
    son: &mut [u32],
    cyclic_pos: u32,
    cyclic_size: u32,
    mut cut_value: u32,
    d: &mut [u32],
    mut d_pos: usize,
    mut max_len: u32,
) -> usize {
    let mut ptr0: usize = ((cyclic_pos as usize) << 1) + 1;
    let mut ptr1: usize = (cyclic_pos as usize) << 1;
    let mut len0: u32 = 0;
    let mut len1: u32 = 0;

    let cm_check: u32;
    if pos < cyclic_size {
        cm_check = 0;
    } else {
        cm_check = pos - cyclic_size;
    }
    if cm_check < cur_match {
        loop {
            let delta = pos.wrapping_sub(cur_match);
            let node_idx: u32 = if cyclic_pos < delta {
                cyclic_pos + cyclic_size - delta
            } else {
                cyclic_pos - delta
            };
            let pair_idx = (node_idx as usize) << 1;
            let pb_diff = -(delta as isize);
            let mut l = if len0 < len1 { len0 } else { len1 };
            let pair0 = son[pair_idx];
            if byte_at(buf, cur_base, l as isize + pb_diff) == byte_at(buf, cur_base, l as isize) {
                l += 1;
                if l != len_limit
                    && byte_at(buf, cur_base, l as isize + pb_diff)
                        == byte_at(buf, cur_base, l as isize)
                {
                    loop {
                        l += 1;
                        if l == len_limit
                            || byte_at(buf, cur_base, l as isize + pb_diff)
                                != byte_at(buf, cur_base, l as isize)
                        {
                            break;
                        }
                    }
                }
                if max_len < l {
                    max_len = l;
                    d[d_pos] = l;
                    d[d_pos + 1] = delta - 1;
                    d_pos += 2;
                    if l == len_limit {
                        son[ptr1] = pair0;
                        son[ptr0] = son[pair_idx + 1];
                        return d_pos;
                    }
                }
            }
            if byte_at(buf, cur_base, l as isize + pb_diff) < byte_at(buf, cur_base, l as isize) {
                son[ptr1] = cur_match;
                cur_match = son[pair_idx + 1];
                ptr1 = pair_idx + 1;
                len1 = l;
            } else {
                son[ptr0] = cur_match;
                cur_match = pair0;
                ptr0 = pair_idx;
                len0 = l;
            }
            cut_value = cut_value.wrapping_sub(1);
            if cut_value == 0 || cm_check >= cur_match {
                break;
            }
        }
    }
    son[ptr0] = MF_EMPTY_HASH;
    son[ptr1] = MF_EMPTY_HASH;
    return d_pos;
}

fn bt_skip_matches_spec(
    buf: &[u8],
    cur_base: usize,
    len_limit: u32,
    mut cur_match: u32,
    pos: u32,
    son: &mut [u32],
    cyclic_pos: u32,
    cyclic_size: u32,
    mut cut_value: u32,
) {
    let mut ptr0: usize = ((cyclic_pos as usize) << 1) + 1;
    let mut ptr1: usize = (cyclic_pos as usize) << 1;
    let mut len0: u32 = 0;
    let mut len1: u32 = 0;

    let cm_check: u32;
    if pos < cyclic_size {
        cm_check = 0;
    } else {
        cm_check = pos - cyclic_size;
    }
    if cm_check < cur_match {
        loop {
            let delta = pos.wrapping_sub(cur_match);
            let node_idx: u32 = if cyclic_pos < delta {
                cyclic_pos + cyclic_size - delta
            } else {
                cyclic_pos - delta
            };
            let pair_idx = (node_idx as usize) << 1;
            let pb_diff = -(delta as isize);
            let mut l = if len0 < len1 { len0 } else { len1 };
            if byte_at(buf, cur_base, l as isize + pb_diff) == byte_at(buf, cur_base, l as isize) {
                loop {
                    l += 1;
                    if l == len_limit
                        || byte_at(buf, cur_base, l as isize + pb_diff)
                            != byte_at(buf, cur_base, l as isize)
                    {
                        break;
                    }
                }
                if l == len_limit {
                    son[ptr1] = son[pair_idx];
                    son[ptr0] = son[pair_idx + 1];
                    return;
                }
            }
            if byte_at(buf, cur_base, l as isize + pb_diff) < byte_at(buf, cur_base, l as isize) {
                son[ptr1] = cur_match;
                cur_match = son[pair_idx + 1];
                ptr1 = pair_idx + 1;
                len1 = l;
            } else {
                son[ptr0] = cur_match;
                let pair0 = son[pair_idx];
                cur_match = pair0;
                ptr0 = pair_idx;
                len0 = l;
            }
            cut_value = cut_value.wrapping_sub(1);
            if cut_value == 0 || cm_check >= cur_match {
                break;
            }
        }
    }
    son[ptr0] = MF_EMPTY_HASH;
    son[ptr1] = MF_EMPTY_HASH;
    return;
}

fn mf_update_max_len(buf: &[u8], cur_base: usize, d2: u32, max_len: u32, len_limit: u32) -> u32 {
    let mut c = max_len;
    let diff = -(d2 as isize);
    while c != len_limit
        && byte_at(buf, cur_base, c as isize + diff) == byte_at(buf, cur_base, c as isize)
    {
        c += 1;
    }
    return c;
}

pub(crate) fn mf_get_matches(mf: &mut Match_Finder, distances: &mut [u32]) -> u32 {
    let len_limit = mf.len_limit;
    if len_limit < mf.num_hash_bytes {
        mf_move_pos(mf);
        return 0;
    }
    let cur_base = mf.buf_pos;
    let pos = mf.pos;
    let count: u32;
    let mut d_pos: usize;
    let mut result_full: bool = false;
    {
        let buf: &[u8] = &mf.buf;
        let hash: &mut [u32] = &mut mf.hash;
        let son: &mut [u32] = &mut mf.son;
        let crc = &mf.crc;
        let cyclic_size = mf.cyclic_size;
        let cyclic_pos = mf.cyclic_pos;
        let cut_value = mf.cut_value;
        let hash_mask = mf.hash_mask;
        let bt_mode = mf.bt_mode;
        let kind = mf.kind;
        let mut cur_match: u32 = 0;
        let mut max_len: u32 = 0;
        d_pos = 0;

        match kind {
            Match_Finder_Kind::BT2 => {
                let cur0 = byte_at(buf, cur_base, 0);
                let cur1 = byte_at(buf, cur_base, 1);
                let hv = (cur0 as u32) | ((cur1 as u32) << 8);
                cur_match = hash[hv as usize];
                hash[hv as usize] = pos;
                max_len = 1;
            }
            Match_Finder_Kind::BT3 => {
                let c0 = byte_at(buf, cur_base, 0);
                let c1 = byte_at(buf, cur_base, 1);
                let c2 = byte_at(buf, cur_base, 2);
                let temp = crc[c0 as usize] ^ (c1 as u32);
                let h2 = temp & (MF_HASH2_SIZE - 1);
                let hv = (temp ^ ((c2 as u32) << 8)) & hash_mask;
                let d2 = pos.wrapping_sub(hash[h2 as usize]);
                cur_match = hash[(MF_FIX3_HASH_SIZE + hv) as usize];
                hash[h2 as usize] = pos;
                hash[(MF_FIX3_HASH_SIZE + hv) as usize] = pos;
                let mmm = if cyclic_size < pos { cyclic_size } else { pos };
                max_len = 2;
                if d2 < mmm && byte_at(buf, cur_base, -(d2 as isize)) == byte_at(buf, cur_base, 0) {
                    max_len = mf_update_max_len(buf, cur_base, d2, max_len, len_limit);
                    distances[d_pos] = max_len;
                    distances[d_pos + 1] = d2.wrapping_sub(1);
                    d_pos += 2;
                    if max_len == len_limit {
                        bt_skip_matches_spec(
                            buf,
                            cur_base,
                            len_limit,
                            cur_match,
                            pos,
                            son,
                            cyclic_pos,
                            cyclic_size,
                            cut_value,
                        );
                        result_full = true;
                    }
                }
            }
            Match_Finder_Kind::BT4
            | Match_Finder_Kind::HC4
            | Match_Finder_Kind::BT5
            | Match_Finder_Kind::HC5 => {
                let c0 = byte_at(buf, cur_base, 0);
                let c1 = byte_at(buf, cur_base, 1);
                let c2 = byte_at(buf, cur_base, 2);
                let c3 = byte_at(buf, cur_base, 3);
                let mut temp = crc[c0 as usize] ^ (c1 as u32);
                let h2 = temp & (MF_HASH2_SIZE - 1);
                temp ^= (c2 as u32) << 8;
                let h3 = temp & (MF_HASH3_SIZE - 1);
                let hv: u32;
                let five = kind == Match_Finder_Kind::BT5 || kind == Match_Finder_Kind::HC5;
                if five {
                    temp ^= crc[c3 as usize] << MF_CRC_SHIFT_1;
                    let c4 = byte_at(buf, cur_base, 4);
                    hv = (temp ^ (crc[c4 as usize] << MF_CRC_SHIFT_2)) & hash_mask;
                } else {
                    hv = (temp ^ (crc[c3 as usize] << MF_CRC_SHIFT_1)) & hash_mask;
                }
                let mut d2 = pos.wrapping_sub(hash[h2 as usize]);
                let d3 = pos.wrapping_sub(hash[(MF_FIX3_HASH_SIZE + h3) as usize]);
                cur_match = hash[(MF_FIX4_HASH_SIZE + hv) as usize];
                hash[h2 as usize] = pos;
                hash[(MF_FIX3_HASH_SIZE + h3) as usize] = pos;
                hash[(MF_FIX4_HASH_SIZE + hv) as usize] = pos;
                let mmm = if cyclic_size < pos { cyclic_size } else { pos };
                max_len = if five { 4 } else { 3 };

                'pair: {
                    let mut break_search = false;
                    let mut wrote_pair = false;
                    if d2 < mmm
                        && byte_at(buf, cur_base, -(d2 as isize)) == byte_at(buf, cur_base, 0)
                    {
                        distances[d_pos] = 2;
                        distances[d_pos + 1] = d2.wrapping_sub(1);
                        d_pos += 2;
                        if byte_at(buf, cur_base, 2 - d2 as isize) == byte_at(buf, cur_base, 2) {
                            wrote_pair = true;
                        } else if d3 < mmm
                            && byte_at(buf, cur_base, -(d3 as isize)) == byte_at(buf, cur_base, 0)
                        {
                            d2 = d3;
                            distances[d_pos + 1] = d3.wrapping_sub(1);
                            d_pos += 2;
                            wrote_pair = true;
                        } else {
                            break_search = true;
                        }
                    } else if d3 < mmm
                        && byte_at(buf, cur_base, -(d3 as isize)) == byte_at(buf, cur_base, 0)
                    {
                        d2 = d3;
                        distances[d_pos + 1] = d3.wrapping_sub(1);
                        d_pos += 2;
                        wrote_pair = true;
                    } else {
                        break_search = true;
                    }
                    if break_search {
                        break 'pair;
                    }
                    if !wrote_pair {
                        break 'pair;
                    }
                    if five {
                        distances[d_pos - 2] = 3;
                        if byte_at(buf, cur_base, 3 - d2 as isize) != byte_at(buf, cur_base, 3) {
                            break 'pair;
                        }
                    }
                    max_len = mf_update_max_len(buf, cur_base, d2, max_len, len_limit);
                    distances[d_pos - 2] = max_len;
                    if max_len == len_limit {
                        if bt_mode {
                            bt_skip_matches_spec(
                                buf,
                                cur_base,
                                len_limit,
                                cur_match,
                                pos,
                                son,
                                cyclic_pos,
                                cyclic_size,
                                cut_value,
                            );
                        } else {
                            son[cyclic_pos as usize] = cur_match;
                        }
                        result_full = true;
                    }
                    break 'pair;
                }
            }
            Match_Finder_Kind::Invalid => {}
        }

        if !result_full {
            if bt_mode {
                d_pos = bt_get_matches_spec(
                    buf,
                    cur_base,
                    len_limit,
                    cur_match,
                    pos,
                    son,
                    cyclic_pos,
                    cyclic_size,
                    cut_value,
                    distances,
                    d_pos,
                    max_len,
                );
            } else {
                d_pos = hc_get_matches_spec(
                    buf,
                    cur_base,
                    len_limit,
                    cur_match,
                    pos,
                    son,
                    cyclic_pos,
                    cyclic_size,
                    cut_value,
                    distances,
                    d_pos,
                    max_len,
                );
            }
        }
        count = d_pos as u32;
    }
    mf_move_pos(mf);
    return count;
}

pub(crate) fn mf_skip(mf: &mut Match_Finder, num_in: u32) {
    let mut num = num_in;
    if !mf.bt_mode {
        let five = mf.kind == Match_Finder_Kind::HC5;
        while num != 0 {
            if mf.len_limit < mf.num_hash_bytes {
                mf_move_pos(mf);
                num -= 1;
                continue;
            }
            let mut pos = mf.pos;
            let mut num2 = num;
            let rem = mf.pos_limit - pos;
            if num2 >= rem {
                num2 = rem;
            }
            num -= num2;
            let mut son_offset = mf.cyclic_pos as usize;
            mf.cyclic_pos += num2;
            let mut cur_base = mf.buf_pos;
            {
                let buf: &[u8] = &mf.buf;
                let hash: &mut [u32] = &mut mf.hash;
                let son: &mut [u32] = &mut mf.son;
                let crc = &mf.crc;
                let hash_mask = mf.hash_mask;
                loop {
                    let c0 = byte_at(buf, cur_base, 0);
                    let c1 = byte_at(buf, cur_base, 1);
                    let c2 = byte_at(buf, cur_base, 2);
                    let c3 = byte_at(buf, cur_base, 3);
                    let mut temp = crc[c0 as usize] ^ (c1 as u32);
                    let h2 = temp & (MF_HASH2_SIZE - 1);
                    temp ^= (c2 as u32) << 8;
                    let h3 = temp & (MF_HASH3_SIZE - 1);
                    let hv: u32;
                    if five {
                        temp ^= crc[c3 as usize] << MF_CRC_SHIFT_1;
                        let c4 = byte_at(buf, cur_base, 4);
                        hv = (temp ^ (crc[c4 as usize] << MF_CRC_SHIFT_2)) & hash_mask;
                    } else {
                        hv = (temp ^ (crc[c3 as usize] << MF_CRC_SHIFT_1)) & hash_mask;
                    }
                    let cur_match = hash[(MF_FIX4_HASH_SIZE + hv) as usize];
                    hash[h2 as usize] = pos;
                    hash[(MF_FIX3_HASH_SIZE + h3) as usize] = pos;
                    hash[(MF_FIX4_HASH_SIZE + hv) as usize] = pos;
                    cur_base += 1;
                    pos += 1;
                    son[son_offset] = cur_match;
                    son_offset += 1;
                    num2 -= 1;
                    if num2 == 0 {
                        break;
                    }
                }
            }
            mf.buf_pos = cur_base;
            mf.pos = pos;
            if pos == mf.pos_limit {
                mf_check_limits(mf);
            }
        }
        return;
    }

    loop {
        if mf.len_limit >= mf.num_hash_bytes {
            let cur_base = mf.buf_pos;
            let pos = mf.pos;
            let mut cur_match: u32 = 0;
            {
                let buf: &[u8] = &mf.buf;
                let hash: &mut [u32] = &mut mf.hash;
                let crc = &mf.crc;
                let hash_mask = mf.hash_mask;
                match mf.kind {
                    Match_Finder_Kind::BT2 => {
                        let cur0 = byte_at(buf, cur_base, 0);
                        let cur1 = byte_at(buf, cur_base, 1);
                        let hv = (cur0 as u32) | ((cur1 as u32) << 8);
                        cur_match = hash[hv as usize];
                        hash[hv as usize] = pos;
                    }
                    Match_Finder_Kind::BT3 => {
                        let c0 = byte_at(buf, cur_base, 0);
                        let c1 = byte_at(buf, cur_base, 1);
                        let c2 = byte_at(buf, cur_base, 2);
                        let temp = crc[c0 as usize] ^ (c1 as u32);
                        let h2 = temp & (MF_HASH2_SIZE - 1);
                        let hv = (temp ^ ((c2 as u32) << 8)) & hash_mask;
                        cur_match = hash[(MF_FIX3_HASH_SIZE + hv) as usize];
                        hash[h2 as usize] = pos;
                        hash[(MF_FIX3_HASH_SIZE + hv) as usize] = pos;
                    }
                    Match_Finder_Kind::BT4
                    | Match_Finder_Kind::BT5
                    | Match_Finder_Kind::HC4
                    | Match_Finder_Kind::HC5 => {
                        let c0 = byte_at(buf, cur_base, 0);
                        let c1 = byte_at(buf, cur_base, 1);
                        let c2 = byte_at(buf, cur_base, 2);
                        let c3 = byte_at(buf, cur_base, 3);
                        let mut temp = crc[c0 as usize] ^ (c1 as u32);
                        let h2 = temp & (MF_HASH2_SIZE - 1);
                        temp ^= (c2 as u32) << 8;
                        let h3 = temp & (MF_HASH3_SIZE - 1);
                        let hv: u32;
                        if mf.kind == Match_Finder_Kind::BT5 {
                            temp ^= crc[c3 as usize] << MF_CRC_SHIFT_1;
                            let c4 = byte_at(buf, cur_base, 4);
                            hv = (temp ^ (crc[c4 as usize] << MF_CRC_SHIFT_2)) & hash_mask;
                        } else {
                            hv = (temp ^ (crc[c3 as usize] << MF_CRC_SHIFT_1)) & hash_mask;
                        }
                        cur_match = hash[(MF_FIX4_HASH_SIZE + hv) as usize];
                        hash[h2 as usize] = pos;
                        hash[(MF_FIX3_HASH_SIZE + h3) as usize] = pos;
                        hash[(MF_FIX4_HASH_SIZE + hv) as usize] = pos;
                    }
                    Match_Finder_Kind::Invalid => {}
                }
            }
            {
                let buf: &[u8] = &mf.buf;
                let son: &mut [u32] = &mut mf.son;
                bt_skip_matches_spec(
                    buf,
                    cur_base,
                    mf.len_limit,
                    cur_match,
                    pos,
                    son,
                    mf.cyclic_pos,
                    mf.cyclic_size,
                    mf.cut_value,
                );
            }
        }
        mf_move_pos(mf);
        num -= 1;
        if num == 0 {
            break;
        }
    }
    return;
}

pub(crate) fn re_reset(rc: &mut Range_Encoder) {
    rc.range_ = 0xFFFF_FFFF;
    rc.cache = 0;
    rc.low = 0;
    rc.cache_size = 0;
    rc.start = rc.pos;
    return;
}

#[inline]
pub(crate) fn re_processed(rc: &Range_Encoder) -> usize {
    return rc.pos - rc.start + rc.cache_size as usize;
}

pub(crate) fn re_reserve(rc: &mut Range_Encoder, need: usize) -> bool {
    if need <= rc.cap {
        return true;
    }
    if rc.grow_err.is_some() || need > rc.limit {
        return false;
    }
    let capacity = output_grow_capacity(rc.cap, need, rc.limit);
    if capacity < need {
        return false;
    }
    rc.cap = capacity;
    return true;
}

#[inline]
fn re_write_byte(rc: &mut Range_Encoder, b: u8) {
    if rc.pos < rc.cap {
        if rc.pos >= rc.buf.len() {
            let new_len = output_grow_capacity(rc.buf.len(), rc.pos + 1, rc.cap);
            rc.buf.resize(new_len, 0);
        }
        rc.buf[rc.pos] = b;
    }
    rc.pos += 1;
    return;
}

pub(crate) fn re_shift_low(rc: &mut Range_Encoder) {
    let low = rc.low as u32;
    let high = (rc.low >> 32) as u32;
    rc.low = (low << 8) as u64;
    if low < 0xFF00_0000 || high != 0 {
        re_write_byte(rc, (rc.cache.wrapping_add(high)) as u8);
        rc.cache = low >> 24;
        if rc.cache_size == 0 {
            return;
        }
        let mut high2 = high.wrapping_add(0xFF);
        loop {
            re_write_byte(rc, high2 as u8);
            rc.cache_size -= 1;
            if rc.cache_size == 0 {
                return;
            }
            high2 = high2.wrapping_add(0);
        }
    }
    rc.cache_size += 1;
    return;
}

pub(crate) fn re_flush_data(rc: &mut Range_Encoder) {
    let mut i: usize = 0;
    while i < 5 {
        re_shift_low(rc);
        i += 1;
    }
    return;
}

#[inline]
fn re_norm(rc: &mut Range_Encoder) {
    if rc.range_ < TOP_VALUE {
        rc.range_ <<= 8;
        re_shift_low(rc);
    }
    return;
}

#[inline]
pub(crate) fn re_bit(rc: &mut Range_Encoder, probs: &mut [u16], index: usize, bit: u32) {
    let mut range = rc.range_;
    re_bit_local(rc, &mut range, probs, index, bit);
    rc.range_ = range;
    return;
}

#[inline]
fn re_bit_local(
    rc: &mut Range_Encoder,
    range: &mut u32,
    probs: &mut [u16],
    index: usize,
    bit: u32,
) {
    let mut ttt = probs[index] as u32;
    let bound = (*range >> NUM_BIT_MODEL_TOTAL_BITS) * ttt;
    let mut mask = 0u32.wrapping_sub(bit);
    let mut r = *range & mask;
    mask &= bound;
    r = r.wrapping_sub(mask);
    rc.low = rc.low.wrapping_add(mask as u64);
    mask = bit.wrapping_sub(1);
    r = r.wrapping_add(bound & mask);
    mask &= BIT_MODEL_TOTAL - ((1u32 << NUM_MOVE_BITS) - 1);
    mask = mask.wrapping_add((1u32 << NUM_MOVE_BITS) - 1);
    ttt = (ttt as i32 + ((mask.wrapping_sub(ttt)) as i32 >> NUM_MOVE_BITS)) as u32;
    probs[index] = ttt as u16;
    if r < TOP_VALUE {
        r <<= 8;
        *range = r;
        re_shift_low(rc);
    } else {
        *range = r;
    }
    return;
}

pub(crate) fn lit_encode(rc: &mut Range_Encoder, probs: &mut [u16], sym_in: u32) {
    let mut sym = sym_in | 0x100;
    let mut range = rc.range_;
    loop {
        let index = (sym >> 8) as usize;
        let bit = (sym >> 7) & 1;
        sym <<= 1;
        re_bit_local(rc, &mut range, probs, index, bit);
        if sym >= 0x10000 {
            break;
        }
    }
    rc.range_ = range;
    return;
}

pub(crate) fn lit_encode_matched(
    rc: &mut Range_Encoder,
    probs: &mut [u16],
    sym_in: u32,
    match_byte_in: u32,
) {
    let mut sym = sym_in | 0x100;
    let mut match_byte = match_byte_in;
    let mut offs: u32 = 0x100;
    let mut range = rc.range_;
    loop {
        match_byte <<= 1;
        let index = (offs + (match_byte & offs) + (sym >> 8)) as usize;
        let bit = (sym >> 7) & 1;
        sym <<= 1;
        offs &= !(match_byte ^ sym);
        re_bit_local(rc, &mut range, probs, index, bit);
        if sym >= 0x10000 {
            break;
        }
    }
    rc.range_ = range;
    return;
}

pub(crate) fn len_enc_init(p: &mut Len_Enc) {
    let mut i: usize = 0;
    while i < p.low.len() {
        p.low[i] = PROB_INIT;
        i += 1;
    }
    i = 0;
    while i < p.high.len() {
        p.high[i] = PROB_INIT;
        i += 1;
    }
    return;
}

fn len_encode(p: &mut Len_Enc, rc: &mut Range_Encoder, sym_in: u32, pos_state: u32) {
    let mut sym = sym_in;
    let mut choice_offset: usize = 0;
    if sym >= LEN_NUM_LOW_SYMBOLS as u32 {
        re_bit(rc, &mut p.low[..], 0, 1);
        choice_offset = LEN_NUM_LOW_SYMBOLS;
        if sym >= (LEN_NUM_LOW_SYMBOLS * 2) as u32 {
            re_bit(rc, &mut p.low[choice_offset..], 0, 1);
            lit_encode(rc, &mut p.high[..], sym - (LEN_NUM_LOW_SYMBOLS * 2) as u32);
            return;
        }
        sym -= LEN_NUM_LOW_SYMBOLS as u32;
    }
    re_bit(rc, &mut p.low[choice_offset..], 0, 0);
    let base = choice_offset + ((pos_state as usize) << (1 + LEN_NUM_LOW_BITS as usize));
    let probs = &mut p.low[base..];
    let bit = sym >> 2;
    re_bit(rc, probs, 1, bit);
    let mut m = (1u32 << 1) + bit;
    let bit2 = (sym >> 1) & 1;
    re_bit(rc, probs, m as usize, bit2);
    m = (m << 1) + bit2;
    let bit3 = sym & 1;
    re_bit(rc, probs, m as usize, bit3);
    return;
}

#[inline]
fn price_bit(e: &Encoder, prob: u16, bit: u32) -> u32 {
    let index = ((prob as u32) ^ ((0u32.wrapping_sub(bit)) & (BIT_MODEL_TOTAL - 1)))
        >> NUM_MOVE_REDUCING_BITS;
    return e.prob_prices[index as usize];
}

#[inline]
fn price_0(e: &Encoder, prob: u16) -> u32 {
    return e.prob_prices[(prob as u32 >> NUM_MOVE_REDUCING_BITS) as usize];
}

#[inline]
fn price_1(e: &Encoder, prob: u16) -> u32 {
    let index = ((prob as u32) ^ (BIT_MODEL_TOTAL - 1)) >> NUM_MOVE_REDUCING_BITS;
    return e.prob_prices[index as usize];
}

#[inline]
fn lit_price(e: &Encoder, probs: &[u16], sym_in: u32) -> u32 {
    let mut sym = sym_in | 0x100;
    let mut price: u32 = 0;
    loop {
        let bit = sym & 1;
        sym >>= 1;
        price += price_bit(e, probs[sym as usize], bit);
        if sym < 2 {
            break;
        }
    }
    return price;
}

#[inline]
fn lit_matched_price(e: &Encoder, probs: &[u16], sym_in: u32, match_byte_in: u32) -> u32 {
    let mut sym = sym_in | 0x100;
    let mut match_byte = match_byte_in;
    let mut offs: u32 = 0x100;
    let mut price: u32 = 0;
    loop {
        match_byte <<= 1;
        let index = (offs + (match_byte & offs) + (sym >> 8)) as usize;
        price += price_bit(e, probs[index], (sym >> 7) & 1);
        sym <<= 1;
        offs &= !(match_byte ^ sym);
        if sym >= 0x10000 {
            break;
        }
    }
    return price;
}

#[inline]
fn set_prices_3(e: &Encoder, probs: &[u16], start_price: u32, prices: &mut [u32]) {
    let mut i: u32 = 0;
    while i < 8 {
        let mut price = start_price;
        price += price_bit(e, probs[1], i >> 2);
        price += price_bit(e, probs[2 + (i >> 2) as usize], (i >> 1) & 1);
        let prob = probs[4 + (i >> 1) as usize];
        prices[i as usize] = price + price_0(e, prob);
        prices[i as usize + 1] = price + price_1(e, prob);
        i += 2;
    }
    return;
}

fn len_price_update_tables(e: &Encoder, p: &mut Len_Price_Enc, num_pos_states: u32, enc: &Len_Enc) {
    let b: u32;
    let prob = enc.low[0];
    b = price_1(e, prob);
    let a = price_0(e, prob);
    let c = b + price_0(e, enc.low[LEN_NUM_LOW_SYMBOLS]);
    let mut pos_state: u32 = 0;
    while pos_state < num_pos_states {
        let base = (pos_state << (1 + LEN_NUM_LOW_BITS)) as usize;
        let probs = &enc.low[base..];
        set_prices_3(e, &probs[..], a, &mut p.prices[pos_state as usize]);
        set_prices_3(
            e,
            &probs[LEN_NUM_LOW_SYMBOLS..],
            c,
            &mut p.prices[pos_state as usize][LEN_NUM_LOW_SYMBOLS..],
        );
        pos_state += 1;
    }
    let mut i = p.table_size;
    if i > (LEN_NUM_LOW_SYMBOLS * 2) as u32 {
        let probs = &enc.high;
        let prices = &mut p.prices[0][LEN_NUM_LOW_SYMBOLS * 2..];
        i -= (LEN_NUM_LOW_SYMBOLS * 2 - 1) as u32;
        i >>= 1;
        let b2 = b + price_1(e, enc.low[LEN_NUM_LOW_SYMBOLS]);
        loop {
            i -= 1;
            let mut sym = i + (1u32 << (LEN_NUM_HIGH_BITS - 1));
            let mut price = b2;
            loop {
                let bit = sym & 1;
                sym >>= 1;
                price += price_bit(e, probs[sym as usize], bit);
                if sym < 2 {
                    break;
                }
            }
            let prob = probs[i as usize + (1usize << (LEN_NUM_HIGH_BITS - 1))];
            prices[i as usize * 2] = price + price_0(e, prob);
            prices[i as usize * 2 + 1] = price + price_1(e, prob);
            if i == 0 {
                break;
            }
        }
        let num = p.table_size as usize - LEN_NUM_LOW_SYMBOLS * 2;
        if num > 0 {
            let mut ps: usize = 1;
            while ps < num_pos_states as usize {
                let mut k: usize = 0;
                while k < num {
                    let value = p.prices[0][LEN_NUM_LOW_SYMBOLS * 2 + k];
                    p.prices[ps][LEN_NUM_LOW_SYMBOLS * 2 + k] = value;
                    k += 1;
                }
                ps += 1;
            }
        }
    }
    return;
}

#[inline]
fn pos_slot_bsr(pos: u32) -> u32 {
    if pos < 2 {
        return pos;
    }
    let zz = 30u32 - pos.leading_zeros();
    return (zz + zz) + (pos >> zz);
}

#[inline]
fn pos_slot(pos: u32) -> u32 {
    if pos < 2 {
        return pos;
    }
    return pos_slot_bsr(pos);
}

fn fill_align_prices(e: &mut Encoder) {
    let mut i: u32 = 0;
    while i < (ALIGN_TABLE_SIZE / 2) as u32 {
        let mut price: u32 = 0;
        let mut sym = i;
        let mut m: u32 = 1;
        let probs = &e.probs.pos_align_encoder;
        let mut bit = sym & 1;
        sym >>= 1;
        price += price_bit(e, probs[m as usize], bit);
        m = (m << 1) + bit;
        bit = sym & 1;
        sym >>= 1;
        price += price_bit(e, probs[m as usize], bit);
        m = (m << 1) + bit;
        bit = sym & 1;
        price += price_bit(e, probs[m as usize], bit);
        m = (m << 1) + bit;
        let prob = probs[m as usize];
        e.align_prices[i as usize] = price + price_0(e, prob);
        e.align_prices[i as usize + 8] = price + price_1(e, prob);
        i += 1;
    }
    return;
}

fn fill_distances_prices(e: &mut Encoder) {
    let mut temp_prices = [0u32; NUM_FULL_DISTANCES];
    e.match_price_count = 0;
    let mut i: u32 = (START_POS_MODEL_INDEX / 2) as u32;
    while i < (NUM_FULL_DISTANCES / 2) as u32 {
        let slot = pos_slot_bsr(i);
        let footer_bits = (slot >> 1) - 1;
        let mut base = (2 | (slot & 1)) << footer_bits;
        let probs = &e.probs.pos_encoders[((base * 2) as usize)..];
        let mut price: u32 = 0;
        let mut m: u32 = 1;
        let mut sym = i;
        let offset = 1u32 << footer_bits;
        base += i;
        let mut count: u32 = 0;
        while count < footer_bits {
            let bit = sym & 1;
            sym >>= 1;
            price += price_bit(e, probs[m as usize], bit);
            m = (m << 1) + bit;
            count += 1;
        }
        let prob = probs[m as usize];
        temp_prices[base as usize] = price + price_0(e, prob);
        temp_prices[(base + offset) as usize] = price + price_1(e, prob);
        i += 1;
    }

    let mut lps: usize = 0;
    while lps < NUM_LEN_TO_POS_STATES {
        let dist_table_size2 = ((e.dist_table_size + 1) >> 1) as usize;
        let mut slot: u32 = 0;
        while (slot as usize) < dist_table_size2 {
            let mut sym = slot + (1u32 << (NUM_POS_SLOT_BITS - 1));
            let mut bit = sym & 1;
            sym >>= 1;
            let mut price = price_bit(e, e.probs.pos_slot_encoder[lps][sym as usize], bit);
            let mut c: usize = 0;
            while c < 4 {
                bit = sym & 1;
                sym >>= 1;
                price += price_bit(e, e.probs.pos_slot_encoder[lps][sym as usize], bit);
                c += 1;
            }
            let prob =
                e.probs.pos_slot_encoder[lps][slot as usize + (1usize << (NUM_POS_SLOT_BITS - 1))];
            e.pos_slot_prices[lps][slot as usize * 2] = price + price_0(e, prob);
            e.pos_slot_prices[lps][slot as usize * 2 + 1] = price + price_1(e, prob);
            slot += 1;
        }
        let mut delta = (((END_POS_MODEL_INDEX / 2 - 1) - NUM_ALIGN_BITS as usize) as u32)
            << NUM_BIT_PRICE_SHIFT_BITS;
        slot = (END_POS_MODEL_INDEX / 2) as u32;
        while (slot as usize) < dist_table_size2 {
            e.pos_slot_prices[lps][slot as usize * 2] += delta;
            e.pos_slot_prices[lps][slot as usize * 2 + 1] += delta;
            delta += 1u32 << NUM_BIT_PRICE_SHIFT_BITS;
            slot += 1;
        }
        e.distances_prices[lps][0] = e.pos_slot_prices[lps][0];
        e.distances_prices[lps][1] = e.pos_slot_prices[lps][1];
        e.distances_prices[lps][2] = e.pos_slot_prices[lps][2];
        e.distances_prices[lps][3] = e.pos_slot_prices[lps][3];
        let mut j: usize = 4;
        while j < NUM_FULL_DISTANCES {
            let slot_price = e.pos_slot_prices[lps][pos_slot_bsr(j as u32) as usize];
            e.distances_prices[lps][j] = slot_price + temp_prices[j];
            e.distances_prices[lps][j + 1] = slot_price + temp_prices[j + 1];
            j += 2;
        }
        lps += 1;
    }
    return;
}

fn init_price_tables(e: &mut Encoder) {
    let count = BIT_MODEL_TOTAL >> NUM_MOVE_REDUCING_BITS;
    let mut i: u32 = 0;
    while i < count {
        let mut w = (i << NUM_MOVE_REDUCING_BITS) + (1 << (NUM_MOVE_REDUCING_BITS - 1));
        let mut bit_count: u32 = 0;
        let mut c: u32 = 0;
        while c < NUM_BIT_PRICE_SHIFT_BITS {
            w = w.wrapping_mul(w);
            bit_count <<= 1;
            while w >= 1 << 16 {
                w >>= 1;
                bit_count += 1;
            }
            c += 1;
        }
        e.prob_prices[i as usize] =
            (NUM_BIT_MODEL_TOTAL_BITS << NUM_BIT_PRICE_SHIFT_BITS) - 15 - bit_count;
        i += 1;
    }
    return;
}

pub(crate) fn encoder_init(e: &mut Encoder) {
    e.probs.state = 0;
    e.probs.reps = [1, 1, 1, 1];
    re_reset(&mut e.rc);
    let mut i: usize = 0;
    while i < ALIGN_TABLE_SIZE {
        e.probs.pos_align_encoder[i] = PROB_INIT;
        i += 1;
    }
    let mut s: usize = 0;
    while s < NUM_STATES {
        let mut j: usize = 0;
        while j < NUM_POS_STATES_MAX {
            e.probs.is_match[s][j] = PROB_INIT;
            e.probs.is_rep0_long[s][j] = PROB_INIT;
            j += 1;
        }
        e.probs.is_rep[s] = PROB_INIT;
        e.probs.is_rep_g0[s] = PROB_INIT;
        e.probs.is_rep_g1[s] = PROB_INIT;
        e.probs.is_rep_g2[s] = PROB_INIT;
        s += 1;
    }
    s = 0;
    while s < NUM_LEN_TO_POS_STATES {
        let mut j: usize = 0;
        while j < (1 << NUM_POS_SLOT_BITS) {
            e.probs.pos_slot_encoder[s][j] = PROB_INIT;
            j += 1;
        }
        s += 1;
    }
    i = 0;
    while i < NUM_FULL_DISTANCES {
        e.probs.pos_encoders[i] = PROB_INIT;
        i += 1;
    }
    i = 0;
    while i < e.lit_probs.len() {
        e.lit_probs[i] = PROB_INIT;
        i += 1;
    }
    len_enc_init(&mut e.probs.len_probs);
    len_enc_init(&mut e.probs.rep_len_probs);
    e.opt_end = 0;
    e.opt_cur = 0;
    i = 0;
    while i < NUM_OPTS {
        e.opt[i].price = INFINITY_PRICE;
        i += 1;
    }
    e.additional_offset = 0;
    e.pb_mask = (1u32 << e.pb) - 1;
    e.lp_mask = (0x100u32 << e.lp) - (0x100u32 >> e.lc);
    return;
}

pub(crate) fn encoder_init_prices(e: &mut Encoder) {
    if !e.fast_mode {
        fill_distances_prices(e);
        fill_align_prices(e);
    }
    let table = e.num_fast_bytes + 1 - MATCH_MIN_LEN;
    e.len_enc.table_size = table;
    e.rep_len_enc.table_size = table;
    e.rep_len_enc_counter = REP_LEN_COUNT;
    let num_pos = 1u32 << e.pb;
    let len_probs = e.probs.len_probs;
    let mut len_prices = std::mem::take(&mut e.len_enc);
    len_price_update_tables(e, &mut len_prices, num_pos, &len_probs);
    e.len_enc = len_prices;
    let rep_probs = e.probs.rep_len_probs;
    let mut rep_prices = std::mem::take(&mut e.rep_len_enc);
    len_price_update_tables(e, &mut rep_prices, num_pos, &rep_probs);
    e.rep_len_enc = rep_prices;
    return;
}

pub(crate) fn encoder_create(
    e: &mut Encoder,
    opts: Options,
    expected_size: u64,
    lzma2: bool,
) -> Result<(), Error> {
    e.dict_size = opts.dict_size;
    e.num_fast_bytes = opts.nice_len;
    e.lc = opts.lc as u32;
    e.lp = opts.lp as u32;
    e.pb = opts.pb as u32;
    e.fast_mode = opts.fast;
    e.write_end_mark = opts.end_marker;

    let mut i: u32 = (END_POS_MODEL_INDEX / 2) as u32;
    while i < DIC_LOG_SIZE_MAX {
        if e.dict_size <= (1u32 << (i & 31)) {
            break;
        }
        i += 1;
    }
    e.dist_table_size = i * 2;
    e.finished = false;
    e.now_pos64 = 0;
    e.need_init = true;

    let lit_count = LITERAL_CODER_SIZE << (e.lc as usize + e.lp as usize);
    e.lit_probs = vec![0u16; lit_count];
    if lzma2 {
        e.saved_lit_probs = vec![0u16; lit_count];
    } else {
        e.saved_lit_probs = Vec::new();
    }
    let mf_res = mf_create(
        &mut e.mf,
        opts.match_finder,
        encoder_history(e.dict_size),
        e.num_fast_bytes,
        MATCH_MAX_LEN + 1,
        opts.depth,
        expected_size,
    );
    match mf_res {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    init_price_tables(e);
    encoder_init(e);
    encoder_init_prices(e);
    return Ok(());
}

#[inline]
fn move_pos(e: &mut Encoder, num: u32) {
    e.additional_offset += num;
    mf_skip(&mut e.mf, num);
    return;
}

pub(crate) fn read_match_distances(e: &mut Encoder) -> (u32, u32) {
    e.additional_offset += 1;
    let avail = mf_avail(&e.mf);
    e.num_avail = avail;
    let pairs = mf_get_matches(&mut e.mf, &mut e.matches);
    if pairs == 0 {
        return (0, 0);
    }
    let mut length = e.matches[pairs as usize - 2];
    if length != e.num_fast_bytes {
        return (length, pairs);
    }
    let num_avail = if e.num_avail < MATCH_MAX_LEN {
        e.num_avail
    } else {
        MATCH_MAX_LEN
    };
    let base = e.mf.buf_pos - 1;
    let mut p2 = length;
    let dif = -1isize - (e.matches[pairs as usize - 1] as isize);
    while p2 != num_avail
        && byte_at(&e.mf.buf, base, p2 as isize) == byte_at(&e.mf.buf, base, p2 as isize + dif)
    {
        p2 += 1;
    }
    length = p2;
    return (length, pairs);
}

#[inline]
fn lit_probs_offset(e: &Encoder, pos: u32, prev_byte: u8) -> usize {
    return 3 * (((((pos << 8) + prev_byte as u32) & e.lp_mask) as usize) << e.lc);
}

#[inline]
fn price_short_rep(e: &Encoder, state: u32, pos_state: u32) -> u32 {
    return price_0(e, e.probs.is_rep_g0[state as usize])
        + price_0(e, e.probs.is_rep0_long[state as usize][pos_state as usize]);
}

#[inline]
fn price_rep_0(e: &Encoder, state: u32, pos_state: u32) -> u32 {
    return price_1(e, e.probs.is_match[state as usize][pos_state as usize])
        + price_1(e, e.probs.is_rep0_long[state as usize][pos_state as usize])
        + price_1(e, e.probs.is_rep[state as usize])
        + price_0(e, e.probs.is_rep_g0[state as usize]);
}

#[inline]
fn price_pure_rep(e: &Encoder, rep_index: u32, state: u32, pos_state: u32) -> u32 {
    let mut price: u32;
    let prob = e.probs.is_rep_g0[state as usize];
    if rep_index == 0 {
        price = price_0(e, prob);
        price += price_1(e, e.probs.is_rep0_long[state as usize][pos_state as usize]);
    } else {
        price = price_1(e, prob);
        let prob1 = e.probs.is_rep_g1[state as usize];
        if rep_index == 1 {
            price += price_0(e, prob1);
        } else {
            price += price_1(e, prob1);
            price += price_bit(e, e.probs.is_rep_g2[state as usize], rep_index - 2);
        }
    }
    return price;
}

#[inline]
fn price_len(p: &Len_Price_Enc, pos_state: u32, length: u32) -> u32 {
    return p.prices[pos_state as usize][(length - MATCH_MIN_LEN) as usize];
}

fn backward(e: &mut Encoder, cur_in: u32) -> u32 {
    let mut cur = cur_in;
    let mut wr = cur + 1;
    e.opt_end = wr;
    loop {
        let mut dist = e.opt[cur as usize].dist;
        let mut l = e.opt[cur as usize].len;
        let extra = e.opt[cur as usize].extra as u32;
        cur -= l;
        if extra != 0 {
            wr -= 1;
            e.opt[wr as usize].len = l;
            cur -= extra;
            l = extra;
            if extra == 1 {
                e.opt[wr as usize].dist = dist;
                dist = MARK_LIT;
            } else {
                e.opt[wr as usize].dist = 0;
                l -= 1;
                wr -= 1;
                e.opt[wr as usize].dist = MARK_LIT;
                e.opt[wr as usize].len = 1;
            }
        }
        if cur == 0 {
            e.back_res = dist;
            e.opt_cur = wr;
            return l;
        }
        wr -= 1;
        e.opt[wr as usize].dist = dist;
        e.opt[wr as usize].len = l;
    }
}

fn get_optimum(e: &mut Encoder, position_in: u32) -> u32 {
    let mut position = position_in;
    let mut last: u32;
    let mut cur: u32;
    let mut reps = [0u32; NUM_REPS];
    let mut rep_lens = [0u32; NUM_REPS];

    let num_pairs: u32;
    let main_len: u32;
    e.opt_cur = 0;
    e.opt_end = 0;
    if e.additional_offset == 0 {
        let read = read_match_distances(e);
        main_len = read.0;
        num_pairs = read.1;
    } else {
        main_len = e.longest_match_len;
        num_pairs = e.num_pairs;
    }
    let mut num_avail = e.num_avail;
    if num_avail < 2 {
        e.back_res = MARK_LIT;
        return 1;
    }
    if num_avail > MATCH_MAX_LEN {
        num_avail = MATCH_MAX_LEN;
    }
    let data_base = e.mf.buf_pos - 1;
    let mut rep_max_index: u32 = 0;
    let mut i: u32 = 0;
    while i < NUM_REPS as u32 {
        reps[i as usize] = e.probs.reps[i as usize];
        let rep = reps[i as usize] as isize;
        if byte_at(&e.mf.buf, data_base, 0) != byte_at(&e.mf.buf, data_base, -rep)
            || byte_at(&e.mf.buf, data_base, 1) != byte_at(&e.mf.buf, data_base, 1 - rep)
        {
            rep_lens[i as usize] = 0;
            i += 1;
            continue;
        }
        let mut l: u32 = 2;
        while l < num_avail
            && byte_at(&e.mf.buf, data_base, l as isize)
                == byte_at(&e.mf.buf, data_base, l as isize - rep)
        {
            l += 1;
        }
        rep_lens[i as usize] = l;
        if l > rep_lens[rep_max_index as usize] {
            rep_max_index = i;
        }
        if l == MATCH_MAX_LEN {
            break;
        }
        i += 1;
    }

    if rep_lens[rep_max_index as usize] >= e.num_fast_bytes {
        e.back_res = rep_max_index;
        let l = rep_lens[rep_max_index as usize];
        move_pos(e, l - 1);
        return l;
    }
    if main_len >= e.num_fast_bytes {
        e.back_res = e.matches[num_pairs as usize - 1] + NUM_REPS as u32;
        move_pos(e, main_len - 1);
        return main_len;
    }

    let cur_byte = byte_at(&e.mf.buf, data_base, 0);
    let match_byte = byte_at(&e.mf.buf, data_base, -(reps[0] as isize));
    last = rep_lens[rep_max_index as usize];
    if last <= main_len {
        last = main_len;
    }
    if last < 2 && cur_byte != match_byte {
        e.back_res = MARK_LIT;
        return 1;
    }
    e.opt[0].state = e.probs.state as u16;
    let pos_state = position_in & e.pb_mask;

    {
        let offset = lit_probs_offset(e, position_in, byte_at(&e.mf.buf, data_base, -1));
        let probs = &e.lit_probs[offset..];
        let lp: u32;
        if e.probs.state >= NUM_LIT_STATES as u32 {
            lp = lit_matched_price(e, probs, cur_byte as u32, match_byte as u32);
        } else {
            lp = lit_price(e, probs, cur_byte as u32);
        }
        let match_prob = e.probs.is_match[e.probs.state as usize][pos_state as usize];
        e.opt[1].price = price_0(e, match_prob) + lp;
    }
    e.opt[1].dist = MARK_LIT;
    e.opt[1].extra = 0;

    let match_price = price_1(
        e,
        e.probs.is_match[e.probs.state as usize][pos_state as usize],
    );
    let rep_match_price = match_price + price_1(e, e.probs.is_rep[e.probs.state as usize]);

    if match_byte == cur_byte && rep_lens[0] == 0 {
        let short_rep_price = rep_match_price + price_short_rep(e, e.probs.state, pos_state);
        if short_rep_price < e.opt[1].price {
            e.opt[1].price = short_rep_price;
            e.opt[1].dist = 0;
            e.opt[1].extra = 0;
        }
        if last < 2 {
            e.back_res = e.opt[1].dist;
            return 1;
        }
    }

    e.opt[1].len = 1;
    e.opt[0].reps[0] = reps[0];
    e.opt[0].reps[1] = reps[1];
    e.opt[0].reps[2] = reps[2];
    e.opt[0].reps[3] = reps[3];

    i = 0;
    while i < NUM_REPS as u32 {
        let mut rep_len = rep_lens[i as usize];
        if rep_len < 2 {
            i += 1;
            continue;
        }
        let price = rep_match_price + price_pure_rep(e, i, e.probs.state, pos_state);
        loop {
            let price2 = price + price_len(&e.rep_len_enc, pos_state, rep_len);
            let idx = rep_len as usize;
            if price2 < e.opt[idx].price {
                e.opt[idx].price = price2;
                e.opt[idx].len = rep_len;
                e.opt[idx].dist = i;
                e.opt[idx].extra = 0;
            }
            if rep_len < 3 {
                break;
            }
            rep_len -= 1;
            if rep_len < 2 {
                break;
            }
        }
        i += 1;
    }

    {
        let mut l = rep_lens[0] + 1;
        if l <= main_len {
            let mut offs: u32 = 0;
            let normal_match_price =
                match_price + price_0(e, e.probs.is_rep[e.probs.state as usize]);
            if l < 2 {
                l = 2;
            } else {
                while l > e.matches[offs as usize] {
                    offs += 2;
                }
            }
            loop {
                let dist = e.matches[offs as usize + 1];
                let mut price = normal_match_price + price_len(&e.len_enc, pos_state, l);
                let len_to_pos_state: u32;
                if l < NUM_LEN_TO_POS_STATES as u32 + 1 {
                    len_to_pos_state = l - 2;
                } else {
                    len_to_pos_state = NUM_LEN_TO_POS_STATES as u32 - 1;
                }
                if (dist as usize) < NUM_FULL_DISTANCES {
                    price += e.distances_prices[len_to_pos_state as usize]
                        [dist as usize & (NUM_FULL_DISTANCES - 1)];
                } else {
                    let slot = pos_slot_bsr(dist);
                    price += e.align_prices[dist as usize & ALIGN_MASK];
                    price += e.pos_slot_prices[len_to_pos_state as usize][slot as usize];
                }
                let idx = l as usize;
                if price < e.opt[idx].price {
                    e.opt[idx].price = price;
                    e.opt[idx].len = l;
                    e.opt[idx].dist = dist + NUM_REPS as u32;
                    e.opt[idx].extra = 0;
                }
                if l == e.matches[offs as usize] {
                    offs += 2;
                    if offs == num_pairs {
                        break;
                    }
                }
                l += 1;
            }
        }
    }
    cur = 0;

    let mut did_early_break = false;
    loop {
        cur += 1;
        if cur == last {
            break;
        }
        if cur >= NUM_OPTS as u32 - 64 {
            let mut price = e.opt[cur as usize].price;
            let mut best = cur;
            let mut j = cur + 1;
            while j <= last {
                let price2 = e.opt[j as usize].price;
                if price >= price2 {
                    price = price2;
                    best = j;
                }
                j += 1;
            }
            let delta = best - cur;
            if delta != 0 {
                move_pos(e, delta);
            }
            cur = best;
            did_early_break = true;
            break;
        }
        let read = read_match_distances(e);
        let mut new_len = read.0;
        let mut num_pairs_new = read.1;
        if new_len >= e.num_fast_bytes {
            e.num_pairs = num_pairs_new;
            e.longest_match_len = new_len;
            did_early_break = true;
            break;
        }
        let cur_price = e.opt[cur as usize].price;
        let cur_len = e.opt[cur as usize].len;
        let cur_dist = e.opt[cur as usize].dist;
        let cur_extra = e.opt[cur as usize].extra as u32;
        position += 1;
        let mut prev = cur - cur_len;
        let mut state: u32;
        if cur_len == 1 {
            state = e.opt[prev as usize].state as u32;
            if cur_dist == 0 {
                state = short_rep_next_state(state as usize) as u32;
            } else {
                state = literal_next_state(state as usize) as u32;
            }
        } else {
            let dist = cur_dist;
            if cur_extra != 0 {
                prev -= cur_extra;
                state = STATE_REP_AFTER_LIT;
                if cur_extra == 1 {
                    if dist < NUM_REPS as u32 {
                        state = STATE_REP_AFTER_LIT;
                    } else {
                        state = STATE_MATCH_AFTER_LIT;
                    }
                }
            } else {
                state = e.opt[prev as usize].state as u32;
                if dist < NUM_REPS as u32 {
                    state = rep_next_state(state as usize) as u32;
                } else {
                    state = match_next_state(state as usize) as u32;
                }
            }
            let prev_opt = e.opt[prev as usize];
            let mut b0 = prev_opt.reps[0];
            if dist < NUM_REPS as u32 {
                if dist == 0 {
                    reps[0] = b0;
                    reps[1] = prev_opt.reps[1];
                    reps[2] = prev_opt.reps[2];
                    reps[3] = prev_opt.reps[3];
                } else {
                    reps[1] = b0;
                    b0 = prev_opt.reps[1];
                    if dist == 1 {
                        reps[0] = b0;
                        reps[2] = prev_opt.reps[2];
                        reps[3] = prev_opt.reps[3];
                    } else {
                        reps[2] = b0;
                        reps[0] = prev_opt.reps[dist as usize];
                        reps[3] = prev_opt.reps[(dist ^ 1) as usize];
                    }
                }
            } else {
                reps[0] = dist - NUM_REPS as u32 + 1;
                reps[1] = b0;
                reps[2] = prev_opt.reps[1];
                reps[3] = prev_opt.reps[2];
            }
        }
        e.opt[cur as usize].state = state as u16;
        e.opt[cur as usize].reps[0] = reps[0];
        e.opt[cur as usize].reps[1] = reps[1];
        e.opt[cur as usize].reps[2] = reps[2];
        e.opt[cur as usize].reps[3] = reps[3];

        let data_base_now = e.mf.buf_pos - 1;
        let cur_byte = byte_at(&e.mf.buf, data_base_now, 0);
        let match_byte = byte_at(&e.mf.buf, data_base_now, -(reps[0] as isize));
        let pos_state = position & e.pb_mask;

        let mut lit_price_value: u32;
        let match_price_value: u32;
        {
            let prob = e.probs.is_match[state as usize][pos_state as usize];
            match_price_value = cur_price + price_1(e, prob);
            lit_price_value = cur_price + price_0(e, prob);
        }

        let next_price = e.opt[cur as usize + 1].price;
        let next_dist = e.opt[cur as usize + 1].dist;
        let next_len = e.opt[cur as usize + 1].len;
        let mut next_is_lit = false;
        if (next_price < INFINITY_PRICE && match_byte == cur_byte) || lit_price_value > next_price {
            lit_price_value = 0;
        } else {
            let offset = lit_probs_offset(e, position, byte_at(&e.mf.buf, data_base_now, -1));
            let probs = &e.lit_probs[offset..];
            if state >= NUM_LIT_STATES as u32 {
                lit_price_value += lit_matched_price(e, probs, cur_byte as u32, match_byte as u32);
            } else {
                lit_price_value += lit_price(e, probs, cur_byte as u32);
            }
            if lit_price_value < next_price {
                e.opt[cur as usize + 1].price = lit_price_value;
                e.opt[cur as usize + 1].len = 1;
                e.opt[cur as usize + 1].dist = MARK_LIT;
                e.opt[cur as usize + 1].extra = 0;
                next_is_lit = true;
            }
        }
        let _ = next_len;

        let rep_match_price = match_price_value + price_1(e, e.probs.is_rep[state as usize]);

        let mut num_avail_full = e.num_avail;
        {
            let temp = NUM_OPTS as u32 - 1 - cur;
            if num_avail_full > temp {
                num_avail_full = temp;
            }
        }

        if state < NUM_LIT_STATES as u32
            && match_byte == cur_byte
            && rep_match_price < e.opt[cur as usize + 1].price
        {
            if next_len < 2 || next_dist != 0 {
                let short_rep_price = rep_match_price + price_short_rep(e, state, pos_state);
                if short_rep_price < e.opt[cur as usize + 1].price {
                    e.opt[cur as usize + 1].price = short_rep_price;
                    e.opt[cur as usize + 1].len = 1;
                    e.opt[cur as usize + 1].dist = 0;
                    e.opt[cur as usize + 1].extra = 0;
                    next_is_lit = false;
                }
            }
        }
        if num_avail_full < 2 {
            continue;
        }
        let num_avail_short = if num_avail_full <= e.num_fast_bytes {
            num_avail_full
        } else {
            e.num_fast_bytes
        };

        if !next_is_lit && lit_price_value != 0 && match_byte != cur_byte && num_avail_full > 2 {
            let rep = reps[0] as isize;
            if byte_at(&e.mf.buf, data_base_now, 1) == byte_at(&e.mf.buf, data_base_now, 1 - rep)
                && byte_at(&e.mf.buf, data_base_now, 2)
                    == byte_at(&e.mf.buf, data_base_now, 2 - rep)
            {
                let mut limit = e.num_fast_bytes + 1;
                if limit > num_avail_full {
                    limit = num_avail_full;
                }
                let mut l: u32 = 3;
                while l < limit
                    && byte_at(&e.mf.buf, data_base_now, l as isize)
                        == byte_at(&e.mf.buf, data_base_now, l as isize - rep)
                {
                    l += 1;
                }
                let state2 = literal_next_state(state as usize) as u32;
                let pos_state2 = (position + 1) & e.pb_mask;
                let price = lit_price_value + price_rep_0(e, state2, pos_state2);
                let offset = cur + l;
                if last < offset {
                    last = offset;
                }
                l -= 1;
                let price2 = price + price_len(&e.rep_len_enc, pos_state2, l);
                if price2 < e.opt[offset as usize].price {
                    e.opt[offset as usize].price = price2;
                    e.opt[offset as usize].len = l;
                    e.opt[offset as usize].dist = 0;
                    e.opt[offset as usize].extra = 1;
                }
            }
        }

        let mut start_len: u32 = 2;
        let mut rep_index: u32 = 0;
        while rep_index < NUM_REPS as u32 {
            let rep = reps[rep_index as usize] as isize;
            if byte_at(&e.mf.buf, data_base_now, 0) != byte_at(&e.mf.buf, data_base_now, -rep)
                || byte_at(&e.mf.buf, data_base_now, 1)
                    != byte_at(&e.mf.buf, data_base_now, 1 - rep)
            {
                rep_index += 1;
                continue;
            }
            let mut l: u32 = 2;
            while l < num_avail_short
                && byte_at(&e.mf.buf, data_base_now, l as isize)
                    == byte_at(&e.mf.buf, data_base_now, l as isize - rep)
            {
                l += 1;
            }
            {
                let offset = cur + l;
                if last < offset {
                    last = offset;
                }
            }
            {
                let mut len2 = l;
                let price = rep_match_price + price_pure_rep(e, rep_index, state, pos_state);
                loop {
                    let price2 = price + price_len(&e.rep_len_enc, pos_state, len2);
                    let idx = (cur + len2) as usize;
                    if price2 < e.opt[idx].price {
                        e.opt[idx].price = price2;
                        e.opt[idx].len = len2;
                        e.opt[idx].dist = rep_index;
                        e.opt[idx].extra = 0;
                    }
                    if len2 < 3 {
                        break;
                    }
                    len2 -= 1;
                    if len2 < 2 {
                        break;
                    }
                }
            }
            if rep_index == 0 {
                start_len = l + 1;
            }
            {
                let mut len2 = l + 1;
                let mut limit = len2 + e.num_fast_bytes;
                if limit > num_avail_full {
                    limit = num_avail_full;
                }
                len2 += 2;
                if len2 <= limit
                    && byte_at(&e.mf.buf, data_base_now, len2 as isize - 2)
                        == byte_at(&e.mf.buf, data_base_now, len2 as isize - 2 - rep)
                    && byte_at(&e.mf.buf, data_base_now, len2 as isize - 1)
                        == byte_at(&e.mf.buf, data_base_now, len2 as isize - 1 - rep)
                {
                    let state2 = rep_next_state(state as usize) as u32;
                    let mut pos_state2 = (position + l) & e.pb_mask;
                    let lit_off = lit_probs_offset(
                        e,
                        position + l,
                        byte_at(&e.mf.buf, data_base_now, l as isize - 1),
                    );
                    let lit_p = &e.lit_probs[lit_off..];
                    let mut price2 = rep_match_price
                        + price_pure_rep(e, rep_index, state, pos_state)
                        + price_len(&e.rep_len_enc, pos_state, l)
                        + price_0(e, e.probs.is_match[state2 as usize][pos_state2 as usize])
                        + lit_matched_price(
                            e,
                            lit_p,
                            byte_at(&e.mf.buf, data_base_now, l as isize) as u32,
                            byte_at(&e.mf.buf, data_base_now, l as isize - rep) as u32,
                        );
                    let state3 = STATE_LIT_AFTER_REP;
                    let _ = state3;
                    pos_state2 = (pos_state2 + 1) & e.pb_mask;
                    price2 += price_rep_0(e, STATE_LIT_AFTER_REP, pos_state2);
                    while len2 < limit
                        && byte_at(&e.mf.buf, data_base_now, len2 as isize)
                            == byte_at(&e.mf.buf, data_base_now, len2 as isize - rep)
                    {
                        len2 += 1;
                    }
                    len2 -= l;
                    let offset = cur + l + len2;
                    if last < offset {
                        last = offset;
                    }
                    len2 -= 1;
                    let price3 = price2 + price_len(&e.rep_len_enc, pos_state2, len2);
                    let idx = offset as usize;
                    if price3 < e.opt[idx].price {
                        e.opt[idx].price = price3;
                        e.opt[idx].len = len2;
                        e.opt[idx].extra = (l + 1) as u16;
                        e.opt[idx].dist = rep_index;
                    }
                }
            }
            rep_index += 1;
        }

        if new_len > num_avail_short {
            new_len = num_avail_short;
            num_pairs_new = 0;
            while new_len > e.matches[num_pairs_new as usize] {
                num_pairs_new += 2;
            }
            e.matches[num_pairs_new as usize] = new_len;
            num_pairs_new += 2;
        }

        if new_len >= start_len {
            let normal_match_price = match_price_value + price_0(e, e.probs.is_rep[state as usize]);
            {
                let offset = cur + new_len;
                if last < offset {
                    last = offset;
                }
            }
            let mut offs: u32 = 0;
            while start_len > e.matches[offs as usize] {
                offs += 2;
            }
            let mut dist = e.matches[offs as usize + 1];
            let mut slot = pos_slot_bsr(dist);
            let mut l = start_len;
            loop {
                let mut price = normal_match_price + price_len(&e.len_enc, pos_state, l);
                {
                    let mut len_norm = l - 2;
                    if len_norm >= NUM_LEN_TO_POS_STATES as u32 - 1 {
                        len_norm = NUM_LEN_TO_POS_STATES as u32 - 1;
                    }
                    if (dist as usize) < NUM_FULL_DISTANCES {
                        price += e.distances_prices[len_norm as usize]
                            [dist as usize & (NUM_FULL_DISTANCES - 1)];
                    } else {
                        price += e.pos_slot_prices[len_norm as usize][slot as usize]
                            + e.align_prices[dist as usize & ALIGN_MASK];
                    }
                    let idx = (cur + l) as usize;
                    if price < e.opt[idx].price {
                        e.opt[idx].price = price;
                        e.opt[idx].len = l;
                        e.opt[idx].dist = dist + NUM_REPS as u32;
                        e.opt[idx].extra = 0;
                    }
                }
                if l == e.matches[offs as usize] {
                    let dist_rep = -(dist as isize) - 1;
                    let mut len2 = l + 1;
                    let mut limit = len2 + e.num_fast_bytes;
                    if limit > num_avail_full {
                        limit = num_avail_full;
                    }
                    len2 += 2;
                    if len2 <= limit
                        && byte_at(&e.mf.buf, data_base_now, len2 as isize - 2)
                            == byte_at(&e.mf.buf, data_base_now, len2 as isize - 2 + dist_rep)
                        && byte_at(&e.mf.buf, data_base_now, len2 as isize - 1)
                            == byte_at(&e.mf.buf, data_base_now, len2 as isize - 1 + dist_rep)
                    {
                        while len2 < limit
                            && byte_at(&e.mf.buf, data_base_now, len2 as isize)
                                == byte_at(&e.mf.buf, data_base_now, len2 as isize + dist_rep)
                        {
                            len2 += 1;
                        }
                        len2 -= l;
                        let state2 = match_next_state(state as usize) as u32;
                        let mut pos_state2 = (position + l) & e.pb_mask;
                        let lit_off = lit_probs_offset(
                            e,
                            position + l,
                            byte_at(&e.mf.buf, data_base_now, l as isize - 1),
                        );
                        let lit_p = &e.lit_probs[lit_off..];
                        let mut price2 = price
                            + price_0(e, e.probs.is_match[state2 as usize][pos_state2 as usize])
                            + lit_matched_price(
                                e,
                                lit_p,
                                byte_at(&e.mf.buf, data_base_now, l as isize) as u32,
                                byte_at(&e.mf.buf, data_base_now, l as isize + dist_rep) as u32,
                            );
                        pos_state2 = (pos_state2 + 1) & e.pb_mask;
                        price2 += price_rep_0(e, STATE_LIT_AFTER_MATCH, pos_state2);
                        let offset = cur + l + len2;
                        if last < offset {
                            last = offset;
                        }
                        len2 -= 1;
                        let price3 = price2 + price_len(&e.rep_len_enc, pos_state2, len2);
                        let idx = offset as usize;
                        if price3 < e.opt[idx].price {
                            e.opt[idx].price = price3;
                            e.opt[idx].len = len2;
                            e.opt[idx].extra = (l + 1) as u16;
                            e.opt[idx].dist = dist + NUM_REPS as u32;
                        }
                    }
                    offs += 2;
                    if offs == num_pairs_new {
                        break;
                    }
                    dist = e.matches[offs as usize + 1];
                    slot = pos_slot_bsr(dist);
                }
                l += 1;
            }
        }
    }

    let _ = did_early_break;
    loop {
        e.opt[last as usize].price = INFINITY_PRICE;
        last -= 1;
        if last == 0 {
            break;
        }
    }
    return backward(e, cur);
}

#[inline]
fn change_pair(small_dist: u32, big_dist: u32) -> bool {
    return (big_dist >> 7) > small_dist;
}

fn get_optimum_fast(e: &mut Encoder) -> u32 {
    let main_result: (u32, u32);
    let mut main_len: u32;
    let mut num_pairs: u32;
    if e.additional_offset == 0 {
        main_result = read_match_distances(e);
        main_len = main_result.0;
        num_pairs = main_result.1;
    } else {
        main_len = e.longest_match_len;
        num_pairs = e.num_pairs;
    }
    let mut num_avail = e.num_avail;
    e.back_res = MARK_LIT;
    if num_avail < 2 {
        return 1;
    }
    if num_avail > MATCH_MAX_LEN {
        num_avail = MATCH_MAX_LEN;
    }
    let data_base = e.mf.buf_pos - 1;
    let mut rep_len: u32 = 0;
    let mut rep_index: u32 = 0;
    let mut i: u32 = 0;
    while i < NUM_REPS as u32 {
        let rep = e.probs.reps[i as usize] as isize;
        if byte_at(&e.mf.buf, data_base, 0) != byte_at(&e.mf.buf, data_base, -rep)
            || byte_at(&e.mf.buf, data_base, 1) != byte_at(&e.mf.buf, data_base, 1 - rep)
        {
            i += 1;
            continue;
        }
        let mut l: u32 = 2;
        while l < num_avail
            && byte_at(&e.mf.buf, data_base, l as isize)
                == byte_at(&e.mf.buf, data_base, l as isize - rep)
        {
            l += 1;
        }
        if l >= e.num_fast_bytes {
            e.back_res = i;
            move_pos(e, l - 1);
            return l;
        }
        if l > rep_len {
            rep_index = i;
            rep_len = l;
        }
        i += 1;
    }

    if main_len >= e.num_fast_bytes {
        e.back_res = e.matches[num_pairs as usize - 1] + NUM_REPS as u32;
        move_pos(e, main_len - 1);
        return main_len;
    }

    let mut main_dist: u32 = 0;
    if main_len >= 2 {
        main_dist = e.matches[num_pairs as usize - 1];
        while num_pairs > 2 {
            if main_len != e.matches[num_pairs as usize - 4] + 1 {
                break;
            }
            let dist2 = e.matches[num_pairs as usize - 3];
            if !change_pair(dist2, main_dist) {
                break;
            }
            num_pairs -= 2;
            main_len -= 1;
            main_dist = dist2;
        }
        if main_len == 2 && main_dist >= 0x80 {
            main_len = 1;
        }
    }

    if rep_len >= 2 {
        if rep_len + 1 >= main_len
            || (rep_len + 2 >= main_len && main_dist >= 1 << 9)
            || (rep_len + 3 >= main_len && main_dist >= 1 << 15)
        {
            e.back_res = rep_index;
            move_pos(e, rep_len - 1);
            return rep_len;
        }
    }

    if main_len < 2 || num_avail <= 2 {
        return 1;
    }

    {
        let read = read_match_distances(e);
        let len1 = read.0;
        let pairs1 = read.1;
        e.num_pairs = pairs1;
        e.longest_match_len = len1;
        if len1 >= 2 {
            let new_dist = e.matches[pairs1 as usize - 1];
            if (len1 >= main_len && new_dist < main_dist)
                || (len1 == main_len + 1 && !change_pair(main_dist, new_dist))
                || len1 > main_len + 1
                || (len1 + 1 >= main_len && main_len >= 3 && change_pair(new_dist, main_dist))
            {
                return 1;
            }
        }
    }

    let data_base2 = e.mf.buf_pos - 1;
    let mut i: u32 = 0;
    while i < NUM_REPS as u32 {
        let rep = e.probs.reps[i as usize] as isize;
        if byte_at(&e.mf.buf, data_base2, 0) != byte_at(&e.mf.buf, data_base2, -rep)
            || byte_at(&e.mf.buf, data_base2, 1) != byte_at(&e.mf.buf, data_base2, 1 - rep)
        {
            i += 1;
            continue;
        }
        let limit = main_len - 1;
        let mut l: u32 = 2;
        loop {
            if l >= limit {
                return 1;
            }
            if byte_at(&e.mf.buf, data_base2, l as isize)
                != byte_at(&e.mf.buf, data_base2, l as isize - rep)
            {
                break;
            }
            l += 1;
        }
        i += 1;
    }

    e.back_res = main_dist + NUM_REPS as u32;
    if main_len != 2 {
        move_pos(e, main_len - 2);
    }
    return main_len;
}

fn write_end_marker(e: &mut Encoder, pos_state: u32) {
    re_bit(
        &mut e.rc,
        &mut e.probs.is_match[e.probs.state as usize],
        pos_state as usize,
        1,
    );
    re_bit(&mut e.rc, &mut e.probs.is_rep, e.probs.state as usize, 0);
    e.probs.state = match_next_state(e.probs.state as usize) as u32;
    let state = e.probs.state as usize;
    let _ = state;
    let probs = &mut e.probs.len_probs;
    len_encode(probs, &mut e.rc, 0, pos_state);
    {
        let probs = &mut e.probs.pos_slot_encoder[0];
        let mut m: u32 = 1;
        while m < 1 << NUM_POS_SLOT_BITS {
            re_bit(&mut e.rc, probs, m as usize, 1);
            m = (m << 1) + 1;
        }
    }
    let mut count: u32 = 0;
    while count < 30 - NUM_ALIGN_BITS {
        e.rc.range_ >>= 1;
        e.rc.low += e.rc.range_ as u64;
        re_norm(&mut e.rc);
        count += 1;
    }
    {
        let mut m: u32 = 1;
        while m < ALIGN_TABLE_SIZE as u32 {
            re_bit(&mut e.rc, &mut e.probs.pos_align_encoder, m as usize, 1);
            m = (m << 1) + 1;
        }
    }
    return;
}

fn flush(e: &mut Encoder, now_pos: u32) {
    e.finished = true;
    if e.write_end_mark {
        write_end_marker(e, now_pos & e.pb_mask);
    }
    re_flush_data(&mut e.rc);
    return;
}

pub(crate) fn code_one_block(e: &mut Encoder, max_pack_size: u32, max_unpack_size: u32) {
    if e.need_init {
        let input = e.input.clone();
        mf_init(&mut e.mf, &input);
        e.need_init = false;
    }
    if e.finished {
        return;
    }
    let mut now_pos32 = e.now_pos64 as u32;
    let start_pos32 = now_pos32;

    if e.now_pos64 == 0 {
        if mf_avail(&e.mf) == 0 {
            flush(e, now_pos32);
            return;
        }
        let _ = read_match_distances(e);
        re_bit(&mut e.rc, &mut e.probs.is_match[0], 0, 0);
        let data_base = e.mf.buf_pos;
        let cur_byte = byte_at(&e.mf.buf, data_base, -(e.additional_offset as isize));
        lit_encode(&mut e.rc, &mut e.lit_probs, cur_byte as u32);
        e.additional_offset -= 1;
        now_pos32 += 1;
    }

    if mf_avail(&e.mf) != 0 {
        loop {
            let l: u32;
            if e.fast_mode {
                l = get_optimum_fast(e);
            } else {
                let oci = e.opt_cur;
                if e.opt_end == oci {
                    l = get_optimum(e, now_pos32);
                } else {
                    let opt = e.opt[oci as usize];
                    l = opt.len;
                    e.back_res = opt.dist;
                    e.opt_cur = oci + 1;
                }
            }
            let pos_state = now_pos32 & e.pb_mask;
            let mut dist = e.back_res;
            if dist == MARK_LIT {
                re_bit(
                    &mut e.rc,
                    &mut e.probs.is_match[e.probs.state as usize],
                    pos_state as usize,
                    0,
                );
                let data_base = e.mf.buf_pos;
                let cur_idx = data_base - e.additional_offset as usize;
                let probs_off = lit_probs_offset(e, now_pos32, byte_at(&e.mf.buf, cur_idx, -1));
                let cur_byte = byte_at(&e.mf.buf, cur_idx, 0);
                let state = e.probs.state as usize;
                e.probs.state = literal_next_state(state) as u32;
                if state < NUM_LIT_STATES {
                    let probs = &mut e.lit_probs[probs_off..];
                    lit_encode(&mut e.rc, probs, cur_byte as u32);
                } else {
                    let mb = byte_at(&e.mf.buf, cur_idx, -(e.probs.reps[0] as isize));
                    let probs = &mut e.lit_probs[probs_off..];
                    lit_encode_matched(&mut e.rc, probs, cur_byte as u32, mb as u32);
                }
            } else {
                re_bit(
                    &mut e.rc,
                    &mut e.probs.is_match[e.probs.state as usize],
                    pos_state as usize,
                    1,
                );
                if dist < NUM_REPS as u32 {
                    re_bit(&mut e.rc, &mut e.probs.is_rep, e.probs.state as usize, 1);
                    if dist == 0 {
                        re_bit(&mut e.rc, &mut e.probs.is_rep_g0, e.probs.state as usize, 0);
                        if l != 1 {
                            re_bit(
                                &mut e.rc,
                                &mut e.probs.is_rep0_long[e.probs.state as usize],
                                pos_state as usize,
                                1,
                            );
                        } else {
                            re_bit(
                                &mut e.rc,
                                &mut e.probs.is_rep0_long[e.probs.state as usize],
                                pos_state as usize,
                                0,
                            );
                            e.probs.state = short_rep_next_state(e.probs.state as usize) as u32;
                        }
                    } else {
                        re_bit(&mut e.rc, &mut e.probs.is_rep_g0, e.probs.state as usize, 1);
                        if dist == 1 {
                            re_bit(&mut e.rc, &mut e.probs.is_rep_g1, e.probs.state as usize, 0);
                            dist = e.probs.reps[1];
                        } else {
                            re_bit(&mut e.rc, &mut e.probs.is_rep_g1, e.probs.state as usize, 1);
                            if dist == 2 {
                                re_bit(
                                    &mut e.rc,
                                    &mut e.probs.is_rep_g2,
                                    e.probs.state as usize,
                                    0,
                                );
                                dist = e.probs.reps[2];
                            } else {
                                re_bit(
                                    &mut e.rc,
                                    &mut e.probs.is_rep_g2,
                                    e.probs.state as usize,
                                    1,
                                );
                                dist = e.probs.reps[3];
                                e.probs.reps[3] = e.probs.reps[2];
                            }
                            e.probs.reps[2] = e.probs.reps[1];
                        }
                        e.probs.reps[1] = e.probs.reps[0];
                        e.probs.reps[0] = dist;
                    }
                    if l != 1 {
                        let probs = &mut e.probs.rep_len_probs;
                        len_encode(probs, &mut e.rc, l - MATCH_MIN_LEN, pos_state);
                        e.rep_len_enc_counter -= 1;
                        e.probs.state = rep_next_state(e.probs.state as usize) as u32;
                    }
                } else {
                    re_bit(&mut e.rc, &mut e.probs.is_rep, e.probs.state as usize, 0);
                    e.probs.state = match_next_state(e.probs.state as usize) as u32;
                    let probs = &mut e.probs.len_probs;
                    len_encode(probs, &mut e.rc, l - MATCH_MIN_LEN, pos_state);
                    dist -= NUM_REPS as u32;
                    e.probs.reps[3] = e.probs.reps[2];
                    e.probs.reps[2] = e.probs.reps[1];
                    e.probs.reps[1] = e.probs.reps[0];
                    e.probs.reps[0] = dist + 1;
                    e.match_price_count += 1;
                    let slot = pos_slot(dist);
                    {
                        let mut sym = slot + (1u32 << NUM_POS_SLOT_BITS);
                        let lps: usize;
                        if l < NUM_LEN_TO_POS_STATES as u32 + 1 {
                            lps = (l - 2) as usize;
                        } else {
                            lps = NUM_LEN_TO_POS_STATES - 1;
                        }
                        loop {
                            let idx = (sym >> NUM_POS_SLOT_BITS) as usize;
                            let bit = (sym >> (NUM_POS_SLOT_BITS - 1)) & 1;
                            sym <<= 1;
                            re_bit(&mut e.rc, &mut e.probs.pos_slot_encoder[lps], idx, bit);
                            if sym >= 1 << (NUM_POS_SLOT_BITS * 2) {
                                break;
                            }
                        }
                    }
                    if (dist as usize) >= START_POS_MODEL_INDEX {
                        let footer_bits = (slot >> 1) - 1;
                        if (dist as usize) < NUM_FULL_DISTANCES {
                            let base = ((2 | (slot & 1)) << footer_bits) as usize;
                            let mut dist_sym = dist;
                            let mut m: u32 = 1;
                            let mut count: u32 = 0;
                            let probs = &mut e.probs.pos_encoders[base..];
                            while count < footer_bits {
                                let bit = dist_sym & 1;
                                dist_sym >>= 1;
                                re_bit(&mut e.rc, probs, m as usize, bit);
                                m = (m << 1) | bit;
                                count += 1;
                            }
                        } else {
                            let mut pos2 = (dist | 0xF) << (32 - footer_bits);
                            loop {
                                e.rc.range_ >>= 1;
                                let mask = 0u32.wrapping_sub(pos2 >> 31);
                                e.rc.low += (e.rc.range_ & mask) as u64;
                                pos2 = pos2.wrapping_add(pos2);
                                re_norm(&mut e.rc);
                                if pos2 == 0xF000_0000 {
                                    break;
                                }
                            }
                            let mut m: u32 = 1;
                            let mut bit = dist & 1;
                            dist >>= 1;
                            re_bit(&mut e.rc, &mut e.probs.pos_align_encoder, m as usize, bit);
                            m = (m << 1) + bit;
                            bit = dist & 1;
                            dist >>= 1;
                            re_bit(&mut e.rc, &mut e.probs.pos_align_encoder, m as usize, bit);
                            m = (m << 1) + bit;
                            bit = dist & 1;
                            dist >>= 1;
                            re_bit(&mut e.rc, &mut e.probs.pos_align_encoder, m as usize, bit);
                            m = (m << 1) + bit;
                            bit = dist & 1;
                            re_bit(&mut e.rc, &mut e.probs.pos_align_encoder, m as usize, bit);
                        }
                    }
                }
            }

            now_pos32 += l;
            e.additional_offset -= l;
            if e.additional_offset == 0 {
                if !e.fast_mode {
                    if e.match_price_count >= 64 {
                        fill_align_prices(e);
                        fill_distances_prices(e);
                        let len_probs = e.probs.len_probs;
                        let num_pos = 1u32 << e.pb;
                        let mut len_prices = std::mem::take(&mut e.len_enc);
                        len_price_update_tables(e, &mut len_prices, num_pos, &len_probs);
                        e.len_enc = len_prices;
                    }
                    if e.rep_len_enc_counter <= 0 {
                        e.rep_len_enc_counter = REP_LEN_COUNT;
                        let rep_probs = e.probs.rep_len_probs;
                        let num_pos = 1u32 << e.pb;
                        let mut rep_prices = std::mem::take(&mut e.rep_len_enc);
                        len_price_update_tables(e, &mut rep_prices, num_pos, &rep_probs);
                        e.rep_len_enc = rep_prices;
                    }
                }
                if mf_avail(&e.mf) == 0 {
                    break;
                }
                let processed = now_pos32 - start_pos32;
                if max_pack_size != 0 {
                    if processed + NUM_OPTS as u32 + 300 >= max_unpack_size
                        || re_processed(&e.rc) + PACK_RESERVE >= max_pack_size as usize
                    {
                        break;
                    }
                } else if processed as usize >= CODE_BLOCK_UNPACK {
                    e.now_pos64 += processed as u64;
                    return;
                }
            }
        }
    }

    e.now_pos64 += (now_pos32 - start_pos32) as u64;
    flush(e, now_pos32);
    return;
}

pub(crate) fn lzma2_chunker_init(opts: Options) -> LZMA2_Chunker {
    let mut c = LZMA2_Chunker {
        src_pos: 0,
        props_byte: 0,
        need_init_state: true,
        need_init_prop: true,
    };
    c.props_byte = (opts.pb * 5 + opts.lp) * 9 + opts.lc;
    return c;
}

pub(crate) fn lzma2_chunk(e: &mut Encoder, c: &mut LZMA2_Chunker) -> Result<usize, Error> {
    let chunk_start = e.rc.pos;
    let header_size = if c.need_init_prop { 6 } else { 5 };
    if e.rc.limit.saturating_sub(chunk_start) < header_size {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    e.saved = e.probs.clone();
    if e.saved_lit_probs.len() == e.lit_probs.len() {
        let mut i: usize = 0;
        while i < e.lit_probs.len() {
            e.saved_lit_probs[i] = e.lit_probs[i];
            i += 1;
        }
    }
    e.write_end_mark = false;
    e.finished = false;
    e.rc.pos = chunk_start + header_size;
    if e.rc.buf.len() < e.rc.pos {
        e.rc.buf.resize(e.rc.pos, 0);
    }
    if c.need_init_state {
        encoder_init(e);
    }
    encoder_init_prices(e);
    re_reset(&mut e.rc);

    let now_pos = e.now_pos64;
    code_one_block(
        e,
        LZMA2_PACK_CHUNK_MAX as u32,
        LZMA2_UNPACK_CHUNK_MAX as u32,
    );
    if e.rc.grow_err.is_some() {
        match e.rc.grow_err {
            Some(err) => return Err(err),
            None => return Err(Error::General(General_Error::Allocation_Failed)),
        }
    }
    let unpack_size = (e.now_pos64 - now_pos) as usize;
    let pack_size = e.rc.pos - (chunk_start + header_size);
    if unpack_size == 0 {
        e.rc.pos = chunk_start;
        return Ok(0);
    }
    if e.rc.pos > e.rc.cap || pack_size + 2 >= unpack_size || pack_size > LZMA2_PACK_CHUNK_MAX {
        let mut dest = chunk_start;
        let src_start = (e.mf.buf_pos - e.additional_offset as usize - unpack_size) as usize;
        let mut src = src_start;
        let mut left = unpack_size;
        while left > 0 {
            let mut u = left;
            if u > LZMA2_COPY_CHUNK_MAX {
                u = LZMA2_COPY_CHUNK_MAX;
            }
            if e.rc.limit.saturating_sub(dest) < u + 3 || !re_reserve(&mut e.rc, dest + u + 3) {
                e.rc.pos = dest;
                if e.rc.grow_err.is_some() {
                    match e.rc.grow_err {
                        Some(err) => return Err(err),
                        None => return Err(Error::General(General_Error::Allocation_Failed)),
                    }
                }
                return Err(general_error(General_Error::Output_Too_Short));
            }
            if e.rc.buf.len() < dest + 3 + u {
                let new_len = output_grow_capacity(e.rc.buf.len(), dest + 3 + u, e.rc.cap);
                e.rc.buf.resize(new_len, 0);
            }
            e.rc.buf[dest] = if c.src_pos == 0 {
                LZMA2_CONTROL_COPY_RESET_DICT
            } else {
                LZMA2_CONTROL_COPY
            };
            e.rc.buf[dest + 1] = ((u - 1) >> 8) as u8;
            e.rc.buf[dest + 2] = (u - 1) as u8;
            let mut k: usize = 0;
            while k < u {
                e.rc.buf[dest + 3 + k] = e.mf.buf[src + k];
                k += 1;
            }
            src += u;
            left -= u;
            dest += 3 + u;
            c.src_pos += u as i64;
        }
        e.rc.pos = dest;
        e.probs = e.saved.clone();
        if e.saved_lit_probs.len() == e.lit_probs.len() {
            let mut i: usize = 0;
            while i < e.lit_probs.len() {
                e.lit_probs[i] = e.saved_lit_probs[i];
                i += 1;
            }
        }
        return Ok(unpack_size);
    }

    let mut mode: u32 = 0;
    if c.src_pos == 0 {
        mode = 3;
    } else if c.need_init_state {
        if c.need_init_prop {
            mode = 2;
        } else {
            mode = 1;
        }
    }
    let u = (unpack_size - 1) as u32;
    let pm = (pack_size - 1) as u32;
    if e.rc.buf.len() < chunk_start + header_size {
        let new_len = output_grow_capacity(e.rc.buf.len(), chunk_start + header_size, e.rc.cap);
        e.rc.buf.resize(new_len, 0);
    }
    e.rc.buf[chunk_start] =
        (LZMA2_CONTROL_LZMA | ((mode as u8) << 5) | (((u >> 16) & 0x1F) as u8)) as u8;
    e.rc.buf[chunk_start + 1] = (u >> 8) as u8;
    e.rc.buf[chunk_start + 2] = u as u8;
    e.rc.buf[chunk_start + 3] = (pm >> 8) as u8;
    e.rc.buf[chunk_start + 4] = pm as u8;
    if c.need_init_prop {
        e.rc.buf[chunk_start + 5] = c.props_byte;
    }
    c.need_init_prop = false;
    c.need_init_state = false;
    c.src_pos += unpack_size as i64;
    return Ok(unpack_size);
}
