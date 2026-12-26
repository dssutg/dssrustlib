//! Each converter rewrites relative branch targets to absolute addresses (encode) or back (decode) in place. The conversions are reversible on byte-aligned instruction streams; callers pass consecutive chunks and the state carries the stream offset and the x86 previous-byte mask.

use crate::deps::filters::common::{
    get_be32, get_le16, get_le32, put_be32, put_le16, put_le32, Branch_Arch, Branch_State,
    BRANCH_ALIGNMENT,
};

const X86_MASK_TO_ALLOWED: [bool; 8] = [true, true, true, false, true, false, false, false];
const X86_MASK_TO_BIT_NUMBER: [u32; 8] = [0, 1, 2, 2, 3, 3, 3, 3];
const RISCV_REG_VAL: u32 = 2 << 7;

/// Sets up a branch converter's state.
/// Returns `false` when `start_offset` is not a multiple of the architecture's instruction alignment.
pub fn branch_init(state: &mut Branch_State, arch: Branch_Arch, start_offset: u32) -> bool {
    let align = BRANCH_ALIGNMENT[arch as usize];
    if start_offset % align != 0 {
        return false;
    }
    state.arch = arch;
    state.pc = start_offset;
    state.x86_mask = 0;
    return true;
}

/// Converts relative branch targets in `data` to absolute addresses in place.
/// Returns the number of leading bytes processed; pass the remaining suffix again at the start of the next call, or leave it untouched at end of stream.
pub fn branch_encode(state: &mut Branch_State, data: &mut [u8]) -> usize {
    let processed = branch_convert(state, data, true);
    return processed;
}

/// Converts absolute branch targets in `data` back to relative addresses in place. Returns the processed byte count like `branch_encode`.
pub fn branch_decode(state: &mut Branch_State, data: &mut [u8]) -> usize {
    let processed = branch_convert(state, data, false);
    return processed;
}

fn branch_convert(state: &mut Branch_State, data: &mut [u8], encoding: bool) -> usize {
    let processed: usize;
    match state.arch {
        Branch_Arch::X86 => {
            processed = x86_convert(data, state.pc, &mut state.x86_mask, encoding);
        }
        Branch_Arch::PowerPC => {
            processed = ppc_convert(data, state.pc, encoding);
        }
        Branch_Arch::IA64 => {
            processed = ia64_convert(data, state.pc, encoding);
        }
        Branch_Arch::ARM => {
            processed = arm_convert(data, state.pc, encoding);
        }
        Branch_Arch::ARM_Thumb => {
            processed = armt_convert(data, state.pc, encoding);
        }
        Branch_Arch::SPARC => {
            processed = sparc_convert(data, state.pc, encoding);
        }
        Branch_Arch::ARM64 => {
            processed = arm64_convert(data, state.pc, encoding);
        }
        Branch_Arch::RISCV => {
            if encoding {
                processed = riscv_encode(data, state.pc);
            } else {
                processed = riscv_decode(data, state.pc);
            }
        }
    }
    state.pc = state.pc.wrapping_add(processed as u32);
    return processed;
}

fn x86_convert(data: &mut [u8], pc: u32, state: &mut u32, encoding: bool) -> usize {
    let size = data.len();
    if size < 5 {
        return 0;
    }
    let ip = pc.wrapping_add(5);
    let mut prev_mask = *state & 7;
    let mut prev_pos: isize = -1;
    let mut pos: usize = 0;
    let limit = size - 4;
    loop {
        pos = x86_scan(data, pos, limit);
        if pos >= limit {
            break;
        }
        let distance = pos as isize - prev_pos;
        if distance > 3 {
            prev_mask = 0;
        } else {
            prev_mask = (prev_mask << ((distance - 1) as u32)) & 7;
            if prev_mask != 0 {
                let idx = X86_MASK_TO_BIT_NUMBER[prev_mask as usize] as usize;
                let b = data[pos + 4 - idx];
                if !X86_MASK_TO_ALLOWED[prev_mask as usize] || b == 0 || b == 0xFF {
                    prev_pos = pos as isize;
                    prev_mask = ((prev_mask << 1) & 7) | 1;
                    pos += 1;
                    continue;
                }
            }
        }
        prev_pos = pos as isize;

        let b4 = data[pos + 4];
        if b4 != 0 && b4 != 0xFF {
            prev_mask = ((prev_mask << 1) & 7) | 1;
            pos += 1;
            continue;
        }
        let mut src: u32 = ((b4 as u32) << 24)
            | ((data[pos + 3] as u32) << 16)
            | ((data[pos + 2] as u32) << 8)
            | (data[pos + 1] as u32);
        let mut dest: u32;
        loop {
            if encoding {
                dest = ip.wrapping_add(pos as u32).wrapping_add(src);
            } else {
                dest = src.wrapping_sub(ip.wrapping_add(pos as u32));
            }
            if prev_mask == 0 {
                break;
            }
            let index = X86_MASK_TO_BIT_NUMBER[prev_mask as usize] * 8;
            let b = ((dest >> (24 - index)) & 0xFF) as u8;
            if b != 0 && b != 0xFF {
                break;
            }
            src = dest ^ ((1u32 << (32 - index)) - 1);
        }
        if ((dest >> 24) & 1) != 0 {
            data[pos + 4] = 0xFF;
        } else {
            data[pos + 4] = 0x00;
        }
        data[pos + 3] = (dest >> 16) as u8;
        data[pos + 2] = (dest >> 8) as u8;
        data[pos + 1] = dest as u8;
        pos += 5;
    }
    let distance = pos as isize - prev_pos;
    if distance > 3 {
        *state = 0;
    } else if distance > 0 {
        *state = (prev_mask << ((distance - 1) as u32)) & 7;
    } else {
        *state = 0;
    }
    return pos;
}

fn x86_scan(data: &[u8], pos: usize, limit: usize) -> usize {
    if pos >= limit {
        return pos;
    }
    let mut i = pos;
    while i + 8 <= data.len() {
        let mut v: u64 = 0;
        let mut k = 0;
        while k < 8 {
            v |= (data[i + k] as u64) << (8 * k);
            k += 1;
        }
        v = (v & 0xFEFE_FEFE_FEFE_FEFE) ^ 0xE8E8_E8E8_E8E8_E8E8;
        let z = v.wrapping_sub(0x0101_0101_0101_0101) & !v & 0x8080_8080_8080_8080;
        if z != 0 {
            let off = (z.trailing_zeros() >> 3) as usize;
            let found = i + off;
            if found < limit {
                return found;
            }
            return limit;
        }
        i += 8;
    }
    while i < limit && (data[i] & 0xFE) != 0xE8 {
        i += 1;
    }
    if i < limit {
        return i;
    }
    return limit;
}

fn arm_convert(data: &mut [u8], pc: u32, encoding: bool) -> usize {
    let size = data.len() & !3;
    let mut i: usize = 0;
    if size >= 8 {
        while i + 8 <= size {
            let mut x: u64 = 0;
            let mut k = 0;
            while k < 8 {
                x |= (data[i + k] as u64) << (8 * k);
                k += 1;
            }
            x = ((x >> 24) & 0x0000_00FF_0000_00FF) ^ 0x0000_00EB_0000_00EB;
            let z = x.wrapping_sub(0x0000_0001_0000_0001) & 0x8000_0000_8000_0000;
            if z == 0 {
                i += 8;
                continue;
            }
            if z & 0x8000_0000 == 0 {
                i += 4;
            }
            arm_patch(data, i, pc, encoding);
            i += 4;
        }
    }
    while i < size {
        if data[i + 3] == 0xEB {
            arm_patch(data, i, pc, encoding);
        }
        i += 4;
    }
    return size;
}

fn arm_patch(data: &mut [u8], i: usize, pc: u32, encoding: bool) {
    let mut v = get_le32(data, i);
    let c = pc.wrapping_add(i as u32).wrapping_add(8) >> 2;
    if encoding {
        v = v.wrapping_add(c);
    } else {
        v = v.wrapping_sub(c);
    }
    put_le32(data, i, (v & 0x00FF_FFFF) | 0xEB00_0000);
    return;
}

fn armt_convert(data: &mut [u8], pc: u32, encoding: bool) -> usize {
    let size = data.len() & !1;
    if size <= 2 {
        return 0;
    }
    let limit = size - 2;
    let mut i: usize = 0;
    loop {
        let mut found = false;
        while i + 8 <= size {
            let mut x: u64 = 0;
            let mut k = 0;
            while k < 8 {
                x |= (data[i + k] as u64) << (8 * k);
                k += 1;
            }
            let w = !((x ^ 0x0808_0808_0808_0808) & (x >> 16)) & 0xF800_F800_F800_F800;
            let z = w.wrapping_sub(0x0001_0001_0001_0001) & !w & 0x8000_8000_8000_8000;
            if z != 0 {
                i += ((z.trailing_zeros() >> 4) as usize) * 2;
                found = true;
                break;
            }
            i += 6;
        }
        if !found {
            while i < limit && ((data[i + 3] as u32) & ((data[i + 1] as u32) ^ 8)) < 0xF8 {
                i += 2;
            }
            if i >= limit {
                break;
            }
        }
        let mut v = (get_le16(data, i) << 11) | (get_le16(data, i + 2) & 0x7FF);
        let c = pc.wrapping_add(i as u32).wrapping_add(4) >> 1;
        if encoding {
            v = v.wrapping_add(c);
        } else {
            v = v.wrapping_sub(c);
        }
        put_le16(data, i, ((v >> 11) & 0x7FF) | 0xF000);
        put_le16(data, i + 2, v | 0xF800);
        i += 4;
    }
    return i;
}

fn ppc_convert(data: &mut [u8], pc: u32, encoding: bool) -> usize {
    let size = data.len() & !3;
    let mut i: usize = 0;
    if size >= 8 {
        while i + 8 <= size {
            let mut x: u64 = 0;
            let mut k = 0;
            while k < 8 {
                x |= (data[i + k] as u64) << (8 * k);
                k += 1;
            }
            x = (x & 0x0300_00FC_0300_00FC) ^ 0x0100_0048_0100_0048;
            let z = x.wrapping_sub(0x0000_0001_0000_0001) & 0x8000_0000_8000_0000;
            if z == 0 {
                i += 8;
                continue;
            }
            if z & 0x8000_0000 == 0 {
                i += 4;
            }
            ppc_patch(data, i, pc, encoding);
            i += 4;
        }
    }
    while i < size {
        if get_le32(data, i) & 0x0300_00FC == 0x0100_0048 {
            ppc_patch(data, i, pc, encoding);
        }
        i += 4;
    }
    return size;
}

fn ppc_patch(data: &mut [u8], i: usize, pc: u32, encoding: bool) {
    let mut v = get_be32(data, i);
    let c = pc.wrapping_add(i as u32);
    if encoding {
        v = v.wrapping_add(c);
    } else {
        v = v.wrapping_sub(c);
    }
    put_be32(data, i, (v & 0x03FF_FFFF) | 0x4800_0000);
    return;
}

fn sparc_convert(data: &mut [u8], pc: u32, encoding: bool) -> usize {
    let flag: u32 = 1 << 22;
    let size = data.len() & !3;
    let mut i: usize = 0;
    while i < size {
        let mut v = get_be32(data, i);
        v = (v << 2) | (v >> 30);
        v = v.wrapping_add((flag << 2) - 1);
        if (v & 0xFE00_0003) == 0 {
            let c = pc.wrapping_add(i as u32);
            if encoding {
                v = v.wrapping_add(c);
            } else {
                v = v.wrapping_sub(c);
            }
            v &= (flag << 3) - 1;
            v = v.wrapping_sub((flag << 2) - 1);
            v = (v >> 2) | (v << 30);
            put_be32(data, i, v);
        }
        i += 4;
    }
    return size;
}

fn ia64_convert(data: &mut [u8], pc: u32, encoding: bool) -> usize {
    let size = data.len() & !15;
    let mut ip = pc.wrapping_sub(16) >> 3;
    let mut i: usize = 0;
    while i < size {
        ip = ip.wrapping_add(2);
        let mut m = (0x334B_0000u32 >> (data[i] & 0x1E)) & 3;
        if m == 0 {
            i += 16;
            continue;
        }
        let mut p = i + (m as usize) * 5 - 4;
        loop {
            let t = get_le16(data, p);
            let mut z = get_le32(data, p + 1) >> m;
            p += 5;
            if ((t >> m) & 0xE0) == 0
                && (((z.wrapping_sub(0x500_0000 << 1)) & (0xF00_0000 << 1)) == 0)
            {
                let mut v = (0x8F_FFFFu32 << 1 | 1) & z;
                z ^= v;
                if encoding {
                    ip &= (0x1F_FFFFu32 << 1) | 1;
                    v = v.wrapping_add(ip);
                } else {
                    ip |= !((0x1F_FFFFu32 << 1) | 1);
                    v = v.wrapping_sub(ip);
                }
                v &= !(0x60_0000u32 << 1);
                v = v.wrapping_add(0x70_0000u32 << 1);
                v &= (0x8F_FFFFu32 << 1) | 1;
                z |= v;
                z <<= m;
                put_le32(data, p - 4, z);
            }
            m = (m + 1) & 3;
            if m == 0 {
                break;
            }
        }
        i += 16;
    }
    return size;
}

fn arm64_convert(data: &mut [u8], pc: u32, encoding: bool) -> usize {
    let flag: u32 = 1 << (24 - 4);
    let mask: u32 = (1u32 << 24) - (flag << 1);
    let size = data.len() & !3;
    let mut i: usize = 0;
    while i < size {
        let mut v = get_le32(data, i);
        if ((v.wrapping_sub(0x9400_0000)) & 0xFC00_0000) == 0 {
            let c = pc.wrapping_add(i as u32) >> 2;
            if encoding {
                v = v.wrapping_add(c);
            } else {
                v = v.wrapping_sub(c);
            }
            put_le32(data, i, (v & 0x03FF_FFFF) | 0x9400_0000);
            i += 4;
            continue;
        }
        v = v.wrapping_sub(0x9000_0000);
        if (v & 0x9F00_0000) != 0 {
            i += 4;
            continue;
        }
        v = v.wrapping_add(flag);
        if (v & mask) != 0 {
            i += 4;
            continue;
        }
        let mut z = (v & 0xFFFF_FFE0) | (v >> 26);
        let c = (pc.wrapping_add(i as u32) >> (12 - 3)) & !7u32;
        if encoding {
            z = z.wrapping_add(c);
        } else {
            z = z.wrapping_sub(c);
        }
        v &= 0x1F;
        v |= 0x9000_0000;
        v |= z << 26;
        v |= 0x00FF_FFE0 & (z & ((flag << 1) - 1)).wrapping_sub(flag);
        put_le32(data, i, v);
        i += 4;
    }
    return size;
}

fn riscv_check_1(v: u32, b: u32) -> bool {
    return ((b.wrapping_sub(3)) ^ (v << 8)) & (0xF_8000 + 3) == 0;
}

fn riscv_check_2(v: u32, r: u32) -> bool {
    let delta = v.wrapping_sub((3 << 12) | RISCV_REG_VAL | 8);
    return (delta << 18) < (r & 0x1D);
}

fn riscv_scan(data: &[u8], i: &mut usize, limit: usize) -> (u32, bool) {
    while (*i as isize) < (limit as isize) - 8 {
        let mut x: u64 = 0;
        let mut k = 0;
        while k < 8 {
            x |= (data[*i + k] as u64) << (8 * k);
            k += 1;
        }
        let w = (((x ^ 0x0010_0010_0010_0010) & 0x007F_007F_007F_007F)
            .wrapping_add(0x0001_0001_0001_0001))
            & 0x0077_0077_0077_0077;
        let z = w.wrapping_sub(0x0001_0001_0001_0001) & !w & 0x8000_8000_8000_8000;
        if z != 0 {
            *i += ((z.trailing_zeros() >> 4) as usize) * 2;
            let a = (get_le16(data, *i) ^ 0x10).wrapping_add(1);
            return (a, true);
        }
        *i += 8;
    }
    loop {
        if *i >= limit {
            return (0, false);
        }
        let mut a = (get_le16(data, *i) ^ 0x10).wrapping_add(1);
        if (a & 0x77) == 0 {
            return (a, true);
        }
        a = (get_le16(data, *i + 2) ^ 0x10).wrapping_add(1);
        *i += 4;
        if (a & 0x77) == 0 {
            *i -= 2;
            if *i >= limit {
                return (0, false);
            }
            return (a, true);
        }
    }
}

fn riscv_encode(data: &mut [u8], pc: u32) -> usize {
    let size = data.len() & !1;
    if size <= 6 {
        return 0;
    }
    let limit = size - 6;
    let mut i: usize = 0;
    loop {
        let scanned = riscv_scan(data, &mut i, limit);
        let mut v = scanned.0;
        if !scanned.1 {
            break;
        }
        let mut a = get_le32(data, i);
        if (v & 8) == 0 {
            if ((v.wrapping_sub(0x100)) & 0xD80) != 0 {
                i += 2;
                continue;
            }
            v = (((a & (1u32 << 31)) >> 11)
                | ((a & (0x3FF << 21)) >> 20)
                | ((a & (1 << 20)) >> 9)
                | (a & (0xFF << 12)))
                .wrapping_add(pc)
                .wrapping_add(i as u32);
            data[i + 1] = (((v >> 13) & 0xF0) | ((a >> 8) & 0xF)) as u8;
            data[i + 2] = (v >> 9) as u8;
            data[i + 3] = (v >> 1) as u8;
            i += 4;
            continue;
        }
        if (v & 0xE80) != 0 {
            let b = get_le32(data, i + 4);
            if !riscv_check_1(v, b) {
                i += 6;
                continue;
            }
            put_le32(data, i, (b << 12) | (0x17 + RISCV_REG_VAL));
            a &= 0xFFFF_F000;
            a = a
                .wrapping_add((b as i32 >> 20) as u32)
                .wrapping_add(pc)
                .wrapping_add(i as u32);
            put_be32(data, i + 4, a);
            i += 8;
        } else {
            let mut r = a >> 27;
            if !riscv_check_2(v, r) {
                i += 4;
                continue;
            }
            v = get_le32(data, i + 4);
            r = (r << 7).wrapping_add(0x17).wrapping_add(v & 0xFFFF_F000);
            a = (a >> 12) | (v << 20);
            put_le32(data, i, r);
            put_le32(data, i + 4, a);
            i += 8;
        }
    }
    return i;
}

fn riscv_decode(data: &mut [u8], pc: u32) -> usize {
    let size = data.len() & !1;
    if size <= 6 {
        return 0;
    }
    let limit = size - 6;
    let mut i: usize = 0;
    loop {
        let scanned = riscv_scan(data, &mut i, limit);
        let mut a = scanned.0;
        if !scanned.1 {
            break;
        }
        if (a & 8) == 0 {
            a = a.wrapping_sub(0x100 - 0x7F);
            if (a & 0xD80) != 0 {
                i += 2;
                continue;
            }
            let a_old = a.wrapping_add(0xEF - 0x7F) & 0xFFF;
            let mut v =
                ((data[i + 3] as u32) << 1) | ((data[i + 2] as u32) << 9) | ((a & 0xF000) << 5);
            v = v.wrapping_sub(pc.wrapping_add(i as u32));
            a = a_old
                | ((v << 11) & (1u32 << 31))
                | ((v << 20) & (0x3FF << 21))
                | ((v << 9) & (1 << 20))
                | (v & (0xFF << 12));
            put_le32(data, i, a);
            i += 4;
            continue;
        }
        let v = a;
        a = get_le32(data, i);
        if (v & 0xE80) == 0 {
            let r = a >> 27;
            if !riscv_check_2(v, r) {
                i += 4;
                continue;
            }
            let mut b = get_be32(data, i + 4);
            let mut out = a >> 12;
            b = b.wrapping_sub(pc.wrapping_add(i as u32));
            let mut hi = (r << 7).wrapping_add(0x17);
            hi = hi.wrapping_add((b.wrapping_add(0x800)) & 0xFFFF_F000);
            out |= b << 20;
            put_le32(data, i, hi);
            put_le32(data, i + 4, out);
            i += 8;
        } else {
            let b = get_le32(data, i + 4);
            if !riscv_check_1(v, b) {
                i += 6;
                continue;
            }
            let out = (a & 0xFFFF_F000) | (b >> 20);
            a = (b << 12) | (0x17 + RISCV_REG_VAL);
            put_le32(data, i, a);
            put_le32(data, i + 4, out);
            i += 8;
        }
    }
    return i;
}
