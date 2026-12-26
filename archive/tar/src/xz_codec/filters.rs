//! Delta and branch-converter (BCJ) filters used by xz blocks.
//! Only the in-place stateful converters are needed by xz; the general streaming filter adapters live in the removed filter package and are not part of this crate's public surface.

#![allow(non_camel_case_types, non_upper_case_globals)]

/// Instruction sets handled by a branch converter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch_Arch {
    /// x86 / x86-64.
    X86,
    /// PowerPC.
    PowerPC,
    /// IA-64.
    IA64,
    /// ARM.
    ARM,
    /// ARM Thumb.
    ARM_Thumb,
    /// SPARC.
    SPARC,
    /// ARM64.
    ARM64,
    /// RISC-V.
    RISCV,
}

/// Alignment of each architecture's instructions.
pub fn branch_alignment(arch: Branch_Arch) -> u32 {
    match arch {
        Branch_Arch::X86 => return 1,
        Branch_Arch::PowerPC => return 4,
        Branch_Arch::IA64 => return 16,
        Branch_Arch::ARM => return 4,
        Branch_Arch::ARM_Thumb => return 2,
        Branch_Arch::SPARC => return 4,
        Branch_Arch::ARM64 => return 4,
        Branch_Arch::RISCV => return 2,
    }
}

/// A branch converter's state between calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Branch_State {
    /// The instruction set to convert.
    pub arch: Branch_Arch,
    /// The stream offset of the next call's first byte.
    pub pc: u32,
    /// The x86 converter's state carried over from the previous call.
    pub x86_mask: u32,
}

impl Default for Branch_State {
    fn default() -> Self {
        return Branch_State {
            arch: Branch_Arch::X86,
            pc: 0,
            x86_mask: 0,
        };
    }
}

/// Initializes a branch converter; false if `start_offset` is misaligned.
pub fn branch_init(state: &mut Branch_State, arch: Branch_Arch, start_offset: u32) -> bool {
    let align = branch_alignment(arch);
    if start_offset % align != 0 {
        return false;
    }
    state.arch = arch;
    state.pc = start_offset;
    state.x86_mask = 0;
    return true;
}

/// Converts branch targets from relative to absolute addresses in place.
pub fn branch_encode(state: &mut Branch_State, data: &mut [u8]) -> usize {
    return branch_convert(state, data, true);
}

/// Converts branch targets from absolute to relative addresses in place.
pub fn branch_decode(state: &mut Branch_State, data: &mut [u8]) -> usize {
    return branch_convert(state, data, false);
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

fn get_le16(data: &[u8], i: usize) -> u32 {
    return (data[i] as u32) | ((data[i + 1] as u32) << 8);
}

fn get_le32(data: &[u8], i: usize) -> u32 {
    return (data[i] as u32)
        | ((data[i + 1] as u32) << 8)
        | ((data[i + 2] as u32) << 16)
        | ((data[i + 3] as u32) << 24);
}

fn get_be32(data: &[u8], i: usize) -> u32 {
    return ((data[i] as u32) << 24)
        | ((data[i + 1] as u32) << 16)
        | ((data[i + 2] as u32) << 8)
        | data[i + 3] as u32;
}

fn put_le16(data: &mut [u8], i: usize, v: u32) {
    data[i] = v as u8;
    data[i + 1] = (v >> 8) as u8;
    return;
}

fn put_le32(data: &mut [u8], i: usize, v: u32) {
    data[i] = v as u8;
    data[i + 1] = (v >> 8) as u8;
    data[i + 2] = (v >> 16) as u8;
    data[i + 3] = (v >> 24) as u8;
    return;
}

fn put_be32(data: &mut [u8], i: usize, v: u32) {
    data[i] = (v >> 24) as u8;
    data[i + 1] = (v >> 16) as u8;
    data[i + 2] = (v >> 8) as u8;
    data[i + 3] = v as u8;
    return;
}

fn load_u64_le(data: &[u8], i: usize) -> u64 {
    return (data[i] as u64)
        | ((data[i + 1] as u64) << 8)
        | ((data[i + 2] as u64) << 16)
        | ((data[i + 3] as u64) << 24)
        | ((data[i + 4] as u64) << 32)
        | ((data[i + 5] as u64) << 40)
        | ((data[i + 6] as u64) << 48)
        | ((data[i + 7] as u64) << 56);
}

const X86_MASK_TO_ALLOWED: [bool; 8] = [true, true, true, false, true, false, false, false];
const X86_MASK_TO_BIT_NUMBER: [u32; 8] = [0, 1, 2, 2, 3, 3, 3, 3];

fn x86_scan(data: &[u8], pos_in: usize, limit: usize) -> usize {
    if pos_in >= limit {
        return pos_in;
    }
    let mut i = pos_in;
    while i + 8 <= data.len() {
        let v0 = load_u64_le(data, i);
        let v = (v0 & 0xFEFE_FEFE_FEFE_FEFE) ^ 0xE8E8_E8E8_E8E8_E8E8;
        let z = v.wrapping_sub(0x0101_0101_0101_0101) & !v & 0x8080_8080_8080_8080;
        if z != 0 {
            let found = i + (z.trailing_zeros() >> 3) as usize;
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
    if i > limit {
        return limit;
    }
    return i;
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
            let shift = (distance - 1) as u32;
            prev_mask = (prev_mask << shift) & 7;
            if prev_mask != 0 {
                let b = data[pos + 4 - X86_MASK_TO_BIT_NUMBER[prev_mask as usize] as usize];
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
        let mut src = ((b4 as u32) << 24)
            | ((data[pos + 3] as u32) << 16)
            | ((data[pos + 2] as u32) << 8)
            | data[pos + 1] as u32;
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
            let b = (dest >> (24 - index)) as u8;
            if b != 0 && b != 0xFF {
                break;
            }
            src = dest ^ ((1u32 << (32 - index)).wrapping_sub(1));
        }
        data[pos + 4] = !(((dest >> 24) & 1).wrapping_sub(1) as u8);
        data[pos + 3] = (dest >> 16) as u8;
        data[pos + 2] = (dest >> 8) as u8;
        data[pos + 1] = dest as u8;
        pos += 5;
    }
    let distance = pos as isize - prev_pos;
    if distance > 3 {
        *state = 0;
    } else {
        let shift = (distance - 1) as u32;
        *state = (prev_mask << shift) & 7;
    }
    return pos;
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

fn arm_convert(data: &mut [u8], pc: u32, encoding: bool) -> usize {
    let size = data.len() & !3;
    let mut i: usize = 0;
    if size >= 8 {
        let last = size - 8;
        while i <= last {
            let x0 = load_u64_le(data, i);
            let x = ((x0 >> 24) & 0x0000_00FF_0000_00FF) ^ 0x0000_00EB_0000_00EB;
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
            let x = load_u64_le(data, i);
            let w = !((x ^ 0x0808_0808_0808_0808) & (x >> 16)) & 0xF800_F800_F800_F800;
            let z = w.wrapping_sub(0x0001_0001_0001_0001) & !w & 0x8000_8000_8000_8000;
            if z != 0 {
                i += (z.trailing_zeros() >> 4) as usize * 2;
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

fn ppc_convert(data: &mut [u8], pc: u32, encoding: bool) -> usize {
    let size = data.len() & !3;
    let mut i: usize = 0;
    if size >= 8 {
        let last = size - 8;
        while i <= last {
            let x0 = load_u64_le(data, i);
            let x = (x0 & 0x0300_00FC_0300_00FC) ^ 0x0100_0048_0100_0048;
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

fn sparc_convert(data: &mut [u8], pc: u32, encoding: bool) -> usize {
    let flag: u32 = 1 << 22;
    let size = data.len() & !3;
    let mut i: usize = 0;
    while i < size {
        let mut v = get_be32(data, i);
        v = (v << 2) | (v >> 30);
        v = v.wrapping_add((flag << 2).wrapping_sub(1));
        if v & 0xFE00_0003 == 0 {
            let c = pc.wrapping_add(i as u32);
            if encoding {
                v = v.wrapping_add(c);
            } else {
                v = v.wrapping_sub(c);
            }
            v &= (flag << 3).wrapping_sub(1);
            v = v.wrapping_sub((flag << 2).wrapping_sub(1));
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
        let mut m: u32 = (0x334B_0000u32 >> (data[i] & 0x1E)) & 3;
        if m == 0 {
            i += 16;
            continue;
        }
        let mut p = i + m as usize * 5 - 4;
        loop {
            let t = get_le16(data, p);
            let mut z = get_le32(data, p + 1) >> m;
            p += 5;
            if ((t >> m) & 0xE0) == 0
                && (z.wrapping_sub(0x500_0000u32 << 1) & (0xF00_0000u32 << 1)) == 0
            {
                let mut v = ((0x8F_FFFFu32 << 1) | 1) & z;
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
        if v.wrapping_sub(0x9400_0000) & 0xFC00_0000 == 0 {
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
        if v & 0x9F00_0000 != 0 {
            i += 4;
            continue;
        }
        v = v.wrapping_add(flag);
        if v & mask != 0 {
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

const RISCV_REG_VAL: u32 = 2 << 7;

fn riscv_check_1(v: u32, b: u32) -> bool {
    return ((b.wrapping_sub(3)) ^ (v << 8)) & (0xF_8000 + 3) == 0;
}

fn riscv_check_2(v: u32, r: u32) -> bool {
    let x = v.wrapping_sub((3 << 12) | RISCV_REG_VAL | 8) << 18;
    return x < (r & 0x1D);
}

fn riscv_scan(data: &[u8], i: &mut usize, limit: usize) -> (u32, bool) {
    while *i + 8 <= limit {
        let x = load_u64_le(data, *i);
        let w = (((x ^ 0x0010_0010_0010_0010) & 0x007F_007F_007F_007F)
            .wrapping_add(0x0001_0001_0001_0001))
            & 0x0077_0077_0077_0077;
        let z = w.wrapping_sub(0x0001_0001_0001_0001) & !w & 0x8000_8000_8000_8000;
        if z != 0 {
            *i += (z.trailing_zeros() >> 4) as usize * 2;
            let a = (get_le16(data, *i) ^ 0x10) + 1;
            return (a, true);
        }
        *i += 8;
    }
    loop {
        if *i >= limit {
            return (0, false);
        }
        let a1 = (get_le16(data, *i) ^ 0x10) + 1;
        if a1 & 0x77 == 0 {
            return (a1, true);
        }
        let a2 = (get_le16(data, *i + 2) ^ 0x10) + 1;
        *i += 4;
        if a2 & 0x77 == 0 {
            *i -= 2;
            if *i >= limit {
                return (0, false);
            }
            return (a2, true);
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
        let scan = riscv_scan(data, &mut i, limit);
        let mut v = scan.0;
        if !scan.1 {
            break;
        }
        let a = get_le32(data, i);
        if v & 8 == 0 {
            if v.wrapping_sub(0x100) & 0xD80 != 0 {
                i += 2;
                continue;
            }
            v = ((a & (1u32 << 31)) >> 11)
                | ((a & (0x3FF << 21)) >> 20)
                | ((a & (1 << 20)) >> 9)
                | (a & (0xFF << 12));
            v = v.wrapping_add(pc.wrapping_add(i as u32));
            data[i + 1] = (((v >> 13) & 0xF0) | ((a >> 8) & 0xF)) as u8;
            data[i + 2] = (v >> 9) as u8;
            data[i + 3] = (v >> 1) as u8;
            i += 4;
            continue;
        }
        if v & 0xE80 != 0 {
            let b = get_le32(data, i + 4);
            if !riscv_check_1(v, b) {
                i += 6;
                continue;
            }
            put_le32(data, i, (b << 12) | (0x17 + RISCV_REG_VAL));
            let a2 = (a & 0xFFFF_F000).wrapping_add((b as i32 >> 20) as u32);
            let a3 = a2.wrapping_add(pc.wrapping_add(i as u32));
            put_be32(data, i + 4, a3);
            i += 8;
        } else {
            let mut r = a >> 27;
            if !riscv_check_2(v, r) {
                i += 4;
                continue;
            }
            let v2 = get_le32(data, i + 4);
            r = (r << 7) + 0x17 + (v2 & 0xFFFF_F000);
            let a2 = (a >> 12) | (v2 << 20);
            put_le32(data, i, r);
            put_le32(data, i + 4, a2);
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
        let scan = riscv_scan(data, &mut i, limit);
        let mut a = scan.0;
        if !scan.1 {
            break;
        }
        if a & 8 == 0 {
            a = a.wrapping_sub(0x100 - 0x7F);
            if a & 0xD80 != 0 {
                i += 2;
                continue;
            }
            let a_old = (a + (0xEF - 0x7F)) & 0xFFF;
            let mut v =
                ((data[i + 3] as u32) << 1) | ((data[i + 2] as u32) << 9) | ((a & 0xF000) << 5);
            v = v.wrapping_sub(pc.wrapping_add(i as u32));
            a = a_old
                | (v.wrapping_shl(11) & (1u32 << 31))
                | (v.wrapping_shl(20) & (0x3FF << 21))
                | (v.wrapping_shl(9) & (1 << 20))
                | (v & (0xFF << 12));
            put_le32(data, i, a);
            i += 4;
            continue;
        }
        let v = a;
        a = get_le32(data, i);
        if v & 0xE80 == 0 {
            let r = a >> 27;
            if !riscv_check_2(v, r) {
                i += 4;
                continue;
            }
            let mut b = get_be32(data, i + 4);
            let mut out_a = a >> 12;
            b = b.wrapping_sub(pc.wrapping_add(i as u32));
            let mut rval = (r << 7) + 0x17;
            rval = rval.wrapping_add((b.wrapping_add(0x800)) & 0xFFFF_F000);
            out_a |= b.wrapping_shl(20);
            put_le32(data, i, rval);
            put_le32(data, i + 4, out_a);
            i += 8;
        } else {
            let b = get_le32(data, i + 4);
            if !riscv_check_1(v, b) {
                i += 6;
                continue;
            }
            let v2 = (a & 0xFFFF_F000) | (b >> 20);
            let a2 = (b << 12) | (0x17 + RISCV_REG_VAL);
            put_le32(data, i, a2);
            put_le32(data, i + 4, v2);
            i += 8;
        }
    }
    return i;
}

/// A Delta filter's state between calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Delta_State {
    /// The distance in bytes, 1 to 256.
    pub distance: usize,
    /// The last `distance` bytes seen.
    pub history: [u8; 256],
}

impl Default for Delta_State {
    fn default() -> Self {
        return Delta_State {
            distance: 0,
            history: [0u8; 256],
        };
    }
}

/// Initializes a Delta filter; false if `distance` is out of range.
pub fn delta_init(state: &mut Delta_State, distance: usize) -> bool {
    if distance < 1 || distance > 256 {
        return false;
    }
    state.distance = distance;
    state.history = [0u8; 256];
    return true;
}

/// Replaces each byte with its difference from the byte `distance` before it.
pub fn delta_encode(state: &mut Delta_State, data: &mut [u8]) {
    let d = state.distance;
    let n = data.len();
    if n == 0 || d < 1 || d > 256 {
        return;
    }
    if n < d {
        let mut original = [0u8; 256];
        let mut i: usize = 0;
        while i < n {
            original[i] = data[i];
            i += 1;
        }
        i = 0;
        while i < n {
            data[i] = data[i].wrapping_sub(state.history[i]);
            i += 1;
        }
        let mut j: usize = 0;
        while j < d - n {
            state.history[j] = state.history[j + n];
            j += 1;
        }
        j = 0;
        while j < n {
            state.history[d - n + j] = original[j];
            j += 1;
        }
        return;
    }
    let previous = state.history;
    let mut j: usize = 0;
    while j < d {
        state.history[j] = data[n - d + j];
        j += 1;
    }
    let mut i = n;
    while i > d {
        i -= 1;
        data[i] = data[i].wrapping_sub(data[i - d]);
    }
    j = 0;
    while j < d {
        data[j] = data[j].wrapping_sub(previous[j]);
        j += 1;
    }
    return;
}

/// Undoes `delta_encode` in place.
pub fn delta_decode(state: &mut Delta_State, data: &mut [u8]) {
    let d = state.distance;
    let n = data.len();
    if n == 0 || d < 1 || d > 256 {
        return;
    }
    if n < d {
        let mut i: usize = 0;
        while i < n {
            data[i] = data[i].wrapping_add(state.history[i]);
            i += 1;
        }
        let mut j: usize = 0;
        while j < d - n {
            state.history[j] = state.history[j + n];
            j += 1;
        }
        j = 0;
        while j < n {
            state.history[d - n + j] = data[j];
            j += 1;
        }
        return;
    }
    let mut i: usize = 0;
    while i < d {
        data[i] = data[i].wrapping_add(state.history[i]);
        i += 1;
    }
    i = d;
    while i < n {
        data[i] = data[i].wrapping_add(data[i - d]);
        i += 1;
    }
    i = 0;
    while i < d {
        state.history[i] = data[n - d + i];
        i += 1;
    }
    return;
}
