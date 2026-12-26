// Derived from fiat-crypto generated Go output (BSD-1-Clause).

pub(crate) type Montgomery_Domain_Field_Element = [u64; 4];
pub(crate) type Non_Montgomery_Domain_Field_Element = [u64; 4];

pub(crate) const ELL: [u64; 4] = [0xffffffffffffffff, 0xffffffff, 0x0, 0xffffffff00000001];

pub(crate) fn mul_u64(x: u64, y: u64) -> (u64, u64) {
    let prod = (x as u128) * (y as u128);
    return ((prod >> 64) as u64, prod as u64);
}

pub(crate) fn add_u64(x: u64, y: u64, carry: u64) -> (u64, u64) {
    let sum = (x as u128) + (y as u128) + (carry as u128);
    return ((sum & 0xffff_ffff_ffff_ffff) as u64, (sum >> 64) as u64);
}

pub(crate) fn sub_u64(x: u64, y: u64, borrow: u64) -> (u64, u64) {
    let sub = (x as u128) + 0x1_0000_0000_0000_0000u128;
    let rhs = (y as u128) + (borrow as u128);
    let diff = sub - rhs;
    let borrow_out = if diff < 0x1_0000_0000_0000_0000u128 {
        1u64
    } else {
        0u64
    };
    return ((diff & 0xffff_ffff_ffff_ffff) as u64, borrow_out);
}

pub(crate) fn cmovznz_u64(ctrl: u8, arg2: u64, arg3: u64) -> u64 {
    let x1 = (ctrl as u64).wrapping_mul(u64::MAX);
    return (x1 & arg3) | ((!x1) & arg2);
}

fn fe_clear(arg1: &mut Montgomery_Domain_Field_Element) {
    let mut i: usize = 0;
    while i < arg1.len() {
        arg1[i] = 0;
        i += 1;
    }
    std::hint::black_box(arg1);
    return;
}

fn fe_set_zero() -> Montgomery_Domain_Field_Element {
    return [0u64; 4];
}

///
pub(crate) fn fe_mul(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    let x1 = arg1[1];
    let x2 = arg1[2];
    let x3 = arg1[3];
    let x4 = arg1[0];
    let (x6, x5) = mul_u64(x4, arg2[3]);
    let (x8, x7) = mul_u64(x4, arg2[2]);
    let (x10, x9) = mul_u64(x4, arg2[1]);
    let (x12, x11) = mul_u64(x4, arg2[0]);
    let (x13, x14) = add_u64(x12, x9, 0x0u64);
    let (x15, x16) = add_u64(x10, x7, (((x14) as u8) as u64));
    let (x17, x18) = add_u64(x8, x5, (((x16) as u8) as u64));
    let x19 = ((((x18) as u8) as u64).wrapping_add(x6));
    let (x21, x20) = mul_u64(x11, 0xffffffff00000001u64);
    let (x23, x22) = mul_u64(x11, 0xffffffffu64);
    let (x25, x24) = mul_u64(x11, 0xffffffffffffffffu64);
    let (x26, x27) = add_u64(x25, x22, 0x0u64);
    let x28 = ((((x27) as u8) as u64).wrapping_add(x23));
    let (_, x30) = add_u64(x11, x24, 0x0u64);
    let (x31, x32) = add_u64(x13, x26, (((x30) as u8) as u64));
    let (x33, x34) = add_u64(x15, x28, (((x32) as u8) as u64));
    let (x35, x36) = add_u64(x17, x20, (((x34) as u8) as u64));
    let (x37, x38) = add_u64(x19, x21, (((x36) as u8) as u64));
    let (x40, x39) = mul_u64(x1, arg2[3]);
    let (x42, x41) = mul_u64(x1, arg2[2]);
    let (x44, x43) = mul_u64(x1, arg2[1]);
    let (x46, x45) = mul_u64(x1, arg2[0]);
    let (x47, x48) = add_u64(x46, x43, 0x0u64);
    let (x49, x50) = add_u64(x44, x41, (((x48) as u8) as u64));
    let (x51, x52) = add_u64(x42, x39, (((x50) as u8) as u64));
    let x53 = ((((x52) as u8) as u64).wrapping_add(x40));
    let (x54, x55) = add_u64(x31, x45, 0x0u64);
    let (x56, x57) = add_u64(x33, x47, (((x55) as u8) as u64));
    let (x58, x59) = add_u64(x35, x49, (((x57) as u8) as u64));
    let (x60, x61) = add_u64(x37, x51, (((x59) as u8) as u64));
    let (x62, x63) = add_u64((((x38) as u8) as u64), x53, (((x61) as u8) as u64));
    let (x65, x64) = mul_u64(x54, 0xffffffff00000001u64);
    let (x67, x66) = mul_u64(x54, 0xffffffffu64);
    let (x69, x68) = mul_u64(x54, 0xffffffffffffffffu64);
    let (x70, x71) = add_u64(x69, x66, 0x0u64);
    let x72 = ((((x71) as u8) as u64).wrapping_add(x67));
    let (_, x74) = add_u64(x54, x68, 0x0u64);
    let (x75, x76) = add_u64(x56, x70, (((x74) as u8) as u64));
    let (x77, x78) = add_u64(x58, x72, (((x76) as u8) as u64));
    let (x79, x80) = add_u64(x60, x64, (((x78) as u8) as u64));
    let (x81, x82) = add_u64(x62, x65, (((x80) as u8) as u64));
    let x83 = ((((x82) as u8) as u64).wrapping_add((((x63) as u8) as u64)));
    let (x85, x84) = mul_u64(x2, arg2[3]);
    let (x87, x86) = mul_u64(x2, arg2[2]);
    let (x89, x88) = mul_u64(x2, arg2[1]);
    let (x91, x90) = mul_u64(x2, arg2[0]);
    let (x92, x93) = add_u64(x91, x88, 0x0u64);
    let (x94, x95) = add_u64(x89, x86, (((x93) as u8) as u64));
    let (x96, x97) = add_u64(x87, x84, (((x95) as u8) as u64));
    let x98 = ((((x97) as u8) as u64).wrapping_add(x85));
    let (x99, x100) = add_u64(x75, x90, 0x0u64);
    let (x101, x102) = add_u64(x77, x92, (((x100) as u8) as u64));
    let (x103, x104) = add_u64(x79, x94, (((x102) as u8) as u64));
    let (x105, x106) = add_u64(x81, x96, (((x104) as u8) as u64));
    let (x107, x108) = add_u64(x83, x98, (((x106) as u8) as u64));
    let (x110, x109) = mul_u64(x99, 0xffffffff00000001u64);
    let (x112, x111) = mul_u64(x99, 0xffffffffu64);
    let (x114, x113) = mul_u64(x99, 0xffffffffffffffffu64);
    let (x115, x116) = add_u64(x114, x111, 0x0u64);
    let x117 = ((((x116) as u8) as u64).wrapping_add(x112));
    let (_, x119) = add_u64(x99, x113, 0x0u64);
    let (x120, x121) = add_u64(x101, x115, (((x119) as u8) as u64));
    let (x122, x123) = add_u64(x103, x117, (((x121) as u8) as u64));
    let (x124, x125) = add_u64(x105, x109, (((x123) as u8) as u64));
    let (x126, x127) = add_u64(x107, x110, (((x125) as u8) as u64));
    let x128 = ((((x127) as u8) as u64).wrapping_add((((x108) as u8) as u64)));
    let (x130, x129) = mul_u64(x3, arg2[3]);
    let (x132, x131) = mul_u64(x3, arg2[2]);
    let (x134, x133) = mul_u64(x3, arg2[1]);
    let (x136, x135) = mul_u64(x3, arg2[0]);
    let (x137, x138) = add_u64(x136, x133, 0x0u64);
    let (x139, x140) = add_u64(x134, x131, (((x138) as u8) as u64));
    let (x141, x142) = add_u64(x132, x129, (((x140) as u8) as u64));
    let x143 = ((((x142) as u8) as u64).wrapping_add(x130));
    let (x144, x145) = add_u64(x120, x135, 0x0u64);
    let (x146, x147) = add_u64(x122, x137, (((x145) as u8) as u64));
    let (x148, x149) = add_u64(x124, x139, (((x147) as u8) as u64));
    let (x150, x151) = add_u64(x126, x141, (((x149) as u8) as u64));
    let (x152, x153) = add_u64(x128, x143, (((x151) as u8) as u64));
    let (x155, x154) = mul_u64(x144, 0xffffffff00000001u64);
    let (x157, x156) = mul_u64(x144, 0xffffffffu64);
    let (x159, x158) = mul_u64(x144, 0xffffffffffffffffu64);
    let (x160, x161) = add_u64(x159, x156, 0x0u64);
    let x162 = ((((x161) as u8) as u64).wrapping_add(x157));
    let (_, x164) = add_u64(x144, x158, 0x0u64);
    let (x165, x166) = add_u64(x146, x160, (((x164) as u8) as u64));
    let (x167, x168) = add_u64(x148, x162, (((x166) as u8) as u64));
    let (x169, x170) = add_u64(x150, x154, (((x168) as u8) as u64));
    let (x171, x172) = add_u64(x152, x155, (((x170) as u8) as u64));
    let x173 = ((((x172) as u8) as u64).wrapping_add((((x153) as u8) as u64)));
    let (x174, x175) = sub_u64(x165, 0xffffffffffffffffu64, 0x0u64);
    let (x176, x177) = sub_u64(x167, 0xffffffffu64, (((x175) as u8) as u64));
    let (x178, x179) = sub_u64(x169, 0x0u64, (((x177) as u8) as u64));
    let (x180, x181) = sub_u64(x171, 0xffffffff00000001u64, (((x179) as u8) as u64));
    let (_, x183) = sub_u64(x173, 0x0u64, (((x181) as u8) as u64));
    let x184 = cmovznz_u64(((x183) as u8), x174, x165);
    let x185 = cmovznz_u64(((x183) as u8), x176, x167);
    let x186 = cmovznz_u64(((x183) as u8), x178, x169);
    let x187 = cmovznz_u64(((x183) as u8), x180, x171);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x184;
    out1[1] = x185;
    out1[2] = x186;
    out1[3] = x187;
    return out1;
}

///
pub(crate) fn fe_square(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let x1 = arg1[1];
    let x2 = arg1[2];
    let x3 = arg1[3];
    let x4 = arg1[0];
    let (x6, x5) = mul_u64(x4, arg1[3]);
    let (x8, x7) = mul_u64(x4, arg1[2]);
    let (x10, x9) = mul_u64(x4, arg1[1]);
    let (x12, x11) = mul_u64(x4, arg1[0]);
    let (x13, x14) = add_u64(x12, x9, 0x0u64);
    let (x15, x16) = add_u64(x10, x7, (((x14) as u8) as u64));
    let (x17, x18) = add_u64(x8, x5, (((x16) as u8) as u64));
    let x19 = ((((x18) as u8) as u64).wrapping_add(x6));
    let (x21, x20) = mul_u64(x11, 0xffffffff00000001u64);
    let (x23, x22) = mul_u64(x11, 0xffffffffu64);
    let (x25, x24) = mul_u64(x11, 0xffffffffffffffffu64);
    let (x26, x27) = add_u64(x25, x22, 0x0u64);
    let x28 = ((((x27) as u8) as u64).wrapping_add(x23));
    let (_, x30) = add_u64(x11, x24, 0x0u64);
    let (x31, x32) = add_u64(x13, x26, (((x30) as u8) as u64));
    let (x33, x34) = add_u64(x15, x28, (((x32) as u8) as u64));
    let (x35, x36) = add_u64(x17, x20, (((x34) as u8) as u64));
    let (x37, x38) = add_u64(x19, x21, (((x36) as u8) as u64));
    let (x40, x39) = mul_u64(x1, arg1[3]);
    let (x42, x41) = mul_u64(x1, arg1[2]);
    let (x44, x43) = mul_u64(x1, arg1[1]);
    let (x46, x45) = mul_u64(x1, arg1[0]);
    let (x47, x48) = add_u64(x46, x43, 0x0u64);
    let (x49, x50) = add_u64(x44, x41, (((x48) as u8) as u64));
    let (x51, x52) = add_u64(x42, x39, (((x50) as u8) as u64));
    let x53 = ((((x52) as u8) as u64).wrapping_add(x40));
    let (x54, x55) = add_u64(x31, x45, 0x0u64);
    let (x56, x57) = add_u64(x33, x47, (((x55) as u8) as u64));
    let (x58, x59) = add_u64(x35, x49, (((x57) as u8) as u64));
    let (x60, x61) = add_u64(x37, x51, (((x59) as u8) as u64));
    let (x62, x63) = add_u64((((x38) as u8) as u64), x53, (((x61) as u8) as u64));
    let (x65, x64) = mul_u64(x54, 0xffffffff00000001u64);
    let (x67, x66) = mul_u64(x54, 0xffffffffu64);
    let (x69, x68) = mul_u64(x54, 0xffffffffffffffffu64);
    let (x70, x71) = add_u64(x69, x66, 0x0u64);
    let x72 = ((((x71) as u8) as u64).wrapping_add(x67));
    let (_, x74) = add_u64(x54, x68, 0x0u64);
    let (x75, x76) = add_u64(x56, x70, (((x74) as u8) as u64));
    let (x77, x78) = add_u64(x58, x72, (((x76) as u8) as u64));
    let (x79, x80) = add_u64(x60, x64, (((x78) as u8) as u64));
    let (x81, x82) = add_u64(x62, x65, (((x80) as u8) as u64));
    let x83 = ((((x82) as u8) as u64).wrapping_add((((x63) as u8) as u64)));
    let (x85, x84) = mul_u64(x2, arg1[3]);
    let (x87, x86) = mul_u64(x2, arg1[2]);
    let (x89, x88) = mul_u64(x2, arg1[1]);
    let (x91, x90) = mul_u64(x2, arg1[0]);
    let (x92, x93) = add_u64(x91, x88, 0x0u64);
    let (x94, x95) = add_u64(x89, x86, (((x93) as u8) as u64));
    let (x96, x97) = add_u64(x87, x84, (((x95) as u8) as u64));
    let x98 = ((((x97) as u8) as u64).wrapping_add(x85));
    let (x99, x100) = add_u64(x75, x90, 0x0u64);
    let (x101, x102) = add_u64(x77, x92, (((x100) as u8) as u64));
    let (x103, x104) = add_u64(x79, x94, (((x102) as u8) as u64));
    let (x105, x106) = add_u64(x81, x96, (((x104) as u8) as u64));
    let (x107, x108) = add_u64(x83, x98, (((x106) as u8) as u64));
    let (x110, x109) = mul_u64(x99, 0xffffffff00000001u64);
    let (x112, x111) = mul_u64(x99, 0xffffffffu64);
    let (x114, x113) = mul_u64(x99, 0xffffffffffffffffu64);
    let (x115, x116) = add_u64(x114, x111, 0x0u64);
    let x117 = ((((x116) as u8) as u64).wrapping_add(x112));
    let (_, x119) = add_u64(x99, x113, 0x0u64);
    let (x120, x121) = add_u64(x101, x115, (((x119) as u8) as u64));
    let (x122, x123) = add_u64(x103, x117, (((x121) as u8) as u64));
    let (x124, x125) = add_u64(x105, x109, (((x123) as u8) as u64));
    let (x126, x127) = add_u64(x107, x110, (((x125) as u8) as u64));
    let x128 = ((((x127) as u8) as u64).wrapping_add((((x108) as u8) as u64)));
    let (x130, x129) = mul_u64(x3, arg1[3]);
    let (x132, x131) = mul_u64(x3, arg1[2]);
    let (x134, x133) = mul_u64(x3, arg1[1]);
    let (x136, x135) = mul_u64(x3, arg1[0]);
    let (x137, x138) = add_u64(x136, x133, 0x0u64);
    let (x139, x140) = add_u64(x134, x131, (((x138) as u8) as u64));
    let (x141, x142) = add_u64(x132, x129, (((x140) as u8) as u64));
    let x143 = ((((x142) as u8) as u64).wrapping_add(x130));
    let (x144, x145) = add_u64(x120, x135, 0x0u64);
    let (x146, x147) = add_u64(x122, x137, (((x145) as u8) as u64));
    let (x148, x149) = add_u64(x124, x139, (((x147) as u8) as u64));
    let (x150, x151) = add_u64(x126, x141, (((x149) as u8) as u64));
    let (x152, x153) = add_u64(x128, x143, (((x151) as u8) as u64));
    let (x155, x154) = mul_u64(x144, 0xffffffff00000001u64);
    let (x157, x156) = mul_u64(x144, 0xffffffffu64);
    let (x159, x158) = mul_u64(x144, 0xffffffffffffffffu64);
    let (x160, x161) = add_u64(x159, x156, 0x0u64);
    let x162 = ((((x161) as u8) as u64).wrapping_add(x157));
    let (_, x164) = add_u64(x144, x158, 0x0u64);
    let (x165, x166) = add_u64(x146, x160, (((x164) as u8) as u64));
    let (x167, x168) = add_u64(x148, x162, (((x166) as u8) as u64));
    let (x169, x170) = add_u64(x150, x154, (((x168) as u8) as u64));
    let (x171, x172) = add_u64(x152, x155, (((x170) as u8) as u64));
    let x173 = ((((x172) as u8) as u64).wrapping_add((((x153) as u8) as u64)));
    let (x174, x175) = sub_u64(x165, 0xffffffffffffffffu64, 0x0u64);
    let (x176, x177) = sub_u64(x167, 0xffffffffu64, (((x175) as u8) as u64));
    let (x178, x179) = sub_u64(x169, 0x0u64, (((x177) as u8) as u64));
    let (x180, x181) = sub_u64(x171, 0xffffffff00000001u64, (((x179) as u8) as u64));
    let (_, x183) = sub_u64(x173, 0x0u64, (((x181) as u8) as u64));
    let x184 = cmovznz_u64(((x183) as u8), x174, x165);
    let x185 = cmovznz_u64(((x183) as u8), x176, x167);
    let x186 = cmovznz_u64(((x183) as u8), x178, x169);
    let x187 = cmovznz_u64(((x183) as u8), x180, x171);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x184;
    out1[1] = x185;
    out1[2] = x186;
    out1[3] = x187;
    return out1;
}

///
pub(crate) fn fe_add(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    let (x1, x2) = add_u64(arg1[0], arg2[0], 0x0u64);
    let (x3, x4) = add_u64(arg1[1], arg2[1], (((x2) as u8) as u64));
    let (x5, x6) = add_u64(arg1[2], arg2[2], (((x4) as u8) as u64));
    let (x7, x8) = add_u64(arg1[3], arg2[3], (((x6) as u8) as u64));
    let (x9, x10) = sub_u64(x1, 0xffffffffffffffffu64, 0x0u64);
    let (x11, x12) = sub_u64(x3, 0xffffffffu64, (((x10) as u8) as u64));
    let (x13, x14) = sub_u64(x5, 0x0u64, (((x12) as u8) as u64));
    let (x15, x16) = sub_u64(x7, 0xffffffff00000001u64, (((x14) as u8) as u64));
    let (_, x18) = sub_u64((((x8) as u8) as u64), 0x0u64, (((x16) as u8) as u64));
    let x19 = cmovznz_u64(((x18) as u8), x9, x1);
    let x20 = cmovznz_u64(((x18) as u8), x11, x3);
    let x21 = cmovznz_u64(((x18) as u8), x13, x5);
    let x22 = cmovznz_u64(((x18) as u8), x15, x7);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x19;
    out1[1] = x20;
    out1[2] = x21;
    out1[3] = x22;
    return out1;
}

///
pub(crate) fn fe_sub(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    let (x1, x2) = sub_u64(arg1[0], arg2[0], 0x0u64);
    let (x3, x4) = sub_u64(arg1[1], arg2[1], (((x2) as u8) as u64));
    let (x5, x6) = sub_u64(arg1[2], arg2[2], (((x4) as u8) as u64));
    let (x7, x8) = sub_u64(arg1[3], arg2[3], (((x6) as u8) as u64));
    let x9 = cmovznz_u64(((x8) as u8), 0x0u64, 0xffffffffffffffffu64);
    let (x10, x11) = add_u64(x1, x9, 0x0u64);
    let (x12, x13) = add_u64(x3, (x9 & 0xffffffffu64), (((x11) as u8) as u64));
    let (x14, x15) = add_u64(x5, 0x0u64, (((x13) as u8) as u64));
    let (x16, _) = add_u64(x7, (x9 & 0xffffffff00000001u64), (((x15) as u8) as u64));
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x10;
    out1[1] = x12;
    out1[2] = x14;
    out1[3] = x16;
    return out1;
}

///
pub(crate) fn fe_opp(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let (x1, x2) = sub_u64(0x0u64, arg1[0], 0x0u64);
    let (x3, x4) = sub_u64(0x0u64, arg1[1], (((x2) as u8) as u64));
    let (x5, x6) = sub_u64(0x0u64, arg1[2], (((x4) as u8) as u64));
    let (x7, x8) = sub_u64(0x0u64, arg1[3], (((x6) as u8) as u64));
    let x9 = cmovznz_u64(((x8) as u8), 0x0u64, 0xffffffffffffffffu64);
    let (x10, x11) = add_u64(x1, x9, 0x0u64);
    let (x12, x13) = add_u64(x3, (x9 & 0xffffffffu64), (((x11) as u8) as u64));
    let (x14, x15) = add_u64(x5, 0x0u64, (((x13) as u8) as u64));
    let (x16, _) = add_u64(x7, (x9 & 0xffffffff00000001u64), (((x15) as u8) as u64));
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x10;
    out1[1] = x12;
    out1[2] = x14;
    out1[3] = x16;
    return out1;
}

///
pub(crate) fn fe_one() -> Montgomery_Domain_Field_Element {
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = 0x1u64;
    out1[1] = 0xffffffff00000000u64;
    out1[2] = 0xffffffffffffffffu64;
    out1[3] = 0xfffffffeu64;
    return out1;
}

///
pub(crate) fn fe_non_zero(arg1: &Montgomery_Domain_Field_Element) -> u64 {
    return (arg1[0] | (arg1[1] | (arg1[2] | arg1[3])));
}

///
pub(crate) fn fe_cond_assign(
    out1: &mut Montgomery_Domain_Field_Element,
    arg1: &Montgomery_Domain_Field_Element,
    arg2: i32,
) {
    let x1 = cmovznz_u64(((arg2) as u8), out1[0], arg1[0]);
    let x2 = cmovznz_u64(((arg2) as u8), out1[1], arg1[1]);
    let x3 = cmovznz_u64(((arg2) as u8), out1[2], arg1[2]);
    let x4 = cmovznz_u64(((arg2) as u8), out1[3], arg1[3]);
    out1[0] = x1;
    out1[1] = x2;
    out1[2] = x3;
    out1[3] = x4;
    return;
}

///
pub(crate) fn fe_from_montgomery(
    arg1: &Montgomery_Domain_Field_Element,
) -> Non_Montgomery_Domain_Field_Element {
    let x1 = arg1[0];
    let (x3, x2) = mul_u64(x1, 0xffffffff00000001u64);
    let (x5, x4) = mul_u64(x1, 0xffffffffu64);
    let (x7, x6) = mul_u64(x1, 0xffffffffffffffffu64);
    let (x8, x9) = add_u64(x7, x4, 0x0u64);
    let (_, x11) = add_u64(x1, x6, 0x0u64);
    let (x12, x13) = add_u64(0x0u64, x8, (((x11) as u8) as u64));
    let (x14, x15) = add_u64(x12, arg1[1], 0x0u64);
    let (x17, x16) = mul_u64(x14, 0xffffffff00000001u64);
    let (x19, x18) = mul_u64(x14, 0xffffffffu64);
    let (x21, x20) = mul_u64(x14, 0xffffffffffffffffu64);
    let (x22, x23) = add_u64(x21, x18, 0x0u64);
    let (_, x25) = add_u64(x14, x20, 0x0u64);
    let (x26, x27) = add_u64(
        ((((x15) as u8) as u64).wrapping_add(
            ((((x13) as u8) as u64).wrapping_add(((((x9) as u8) as u64).wrapping_add(x5)))),
        )),
        x22,
        (((x25) as u8) as u64),
    );
    let (x28, x29) = add_u64(
        x2,
        ((((x23) as u8) as u64).wrapping_add(x19)),
        (((x27) as u8) as u64),
    );
    let (x30, x31) = add_u64(x3, x16, (((x29) as u8) as u64));
    let (x32, x33) = add_u64(x26, arg1[2], 0x0u64);
    let (x34, x35) = add_u64(x28, 0x0u64, (((x33) as u8) as u64));
    let (x36, x37) = add_u64(x30, 0x0u64, (((x35) as u8) as u64));
    let (x39, x38) = mul_u64(x32, 0xffffffff00000001u64);
    let (x41, x40) = mul_u64(x32, 0xffffffffu64);
    let (x43, x42) = mul_u64(x32, 0xffffffffffffffffu64);
    let (x44, x45) = add_u64(x43, x40, 0x0u64);
    let (_, x47) = add_u64(x32, x42, 0x0u64);
    let (x48, x49) = add_u64(x34, x44, (((x47) as u8) as u64));
    let (x50, x51) = add_u64(
        x36,
        ((((x45) as u8) as u64).wrapping_add(x41)),
        (((x49) as u8) as u64),
    );
    let (x52, x53) = add_u64(
        ((((x37) as u8) as u64).wrapping_add(((((x31) as u8) as u64).wrapping_add(x17)))),
        x38,
        (((x51) as u8) as u64),
    );
    let (x54, x55) = add_u64(x48, arg1[3], 0x0u64);
    let (x56, x57) = add_u64(x50, 0x0u64, (((x55) as u8) as u64));
    let (x58, x59) = add_u64(x52, 0x0u64, (((x57) as u8) as u64));
    let (x61, x60) = mul_u64(x54, 0xffffffff00000001u64);
    let (x63, x62) = mul_u64(x54, 0xffffffffu64);
    let (x65, x64) = mul_u64(x54, 0xffffffffffffffffu64);
    let (x66, x67) = add_u64(x65, x62, 0x0u64);
    let (_, x69) = add_u64(x54, x64, 0x0u64);
    let (x70, x71) = add_u64(x56, x66, (((x69) as u8) as u64));
    let (x72, x73) = add_u64(
        x58,
        ((((x67) as u8) as u64).wrapping_add(x63)),
        (((x71) as u8) as u64),
    );
    let (x74, x75) = add_u64(
        ((((x59) as u8) as u64).wrapping_add(((((x53) as u8) as u64).wrapping_add(x39)))),
        x60,
        (((x73) as u8) as u64),
    );
    let x76 = ((((x75) as u8) as u64).wrapping_add(x61));
    let (x77, x78) = sub_u64(x70, 0xffffffffffffffffu64, 0x0u64);
    let (x79, x80) = sub_u64(x72, 0xffffffffu64, (((x78) as u8) as u64));
    let (x81, x82) = sub_u64(x74, 0x0u64, (((x80) as u8) as u64));
    let (x83, x84) = sub_u64(x76, 0xffffffff00000001u64, (((x82) as u8) as u64));
    let (_, x86) = sub_u64(0x0u64, 0x0u64, (((x84) as u8) as u64));
    let x87 = cmovznz_u64(((x86) as u8), x77, x70);
    let x88 = cmovznz_u64(((x86) as u8), x79, x72);
    let x89 = cmovznz_u64(((x86) as u8), x81, x74);
    let x90 = cmovznz_u64(((x86) as u8), x83, x76);
    let mut out1: Non_Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x87;
    out1[1] = x88;
    out1[2] = x89;
    out1[3] = x90;
    return out1;
}

///
pub(crate) fn fe_to_montgomery(
    arg1: &Non_Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    let x1 = arg1[1];
    let x2 = arg1[2];
    let x3 = arg1[3];
    let x4 = arg1[0];
    let (x6, x5) = mul_u64(x4, 0x4fffffffdu64);
    let (x8, x7) = mul_u64(x4, 0xfffffffffffffffeu64);
    let (x10, x9) = mul_u64(x4, 0xfffffffbffffffffu64);
    let (x12, x11) = mul_u64(x4, 0x3u64);
    let (x13, x14) = add_u64(x12, x9, 0x0u64);
    let (x15, x16) = add_u64(x10, x7, (((x14) as u8) as u64));
    let (x17, x18) = add_u64(x8, x5, (((x16) as u8) as u64));
    let (x20, x19) = mul_u64(x11, 0xffffffff00000001u64);
    let (x22, x21) = mul_u64(x11, 0xffffffffu64);
    let (x24, x23) = mul_u64(x11, 0xffffffffffffffffu64);
    let (x25, x26) = add_u64(x24, x21, 0x0u64);
    let (_, x28) = add_u64(x11, x23, 0x0u64);
    let (x29, x30) = add_u64(x13, x25, (((x28) as u8) as u64));
    let (x31, x32) = add_u64(
        x15,
        ((((x26) as u8) as u64).wrapping_add(x22)),
        (((x30) as u8) as u64),
    );
    let (x33, x34) = add_u64(x17, x19, (((x32) as u8) as u64));
    let (x35, x36) = add_u64(
        ((((x18) as u8) as u64).wrapping_add(x6)),
        x20,
        (((x34) as u8) as u64),
    );
    let (x38, x37) = mul_u64(x1, 0x4fffffffdu64);
    let (x40, x39) = mul_u64(x1, 0xfffffffffffffffeu64);
    let (x42, x41) = mul_u64(x1, 0xfffffffbffffffffu64);
    let (x44, x43) = mul_u64(x1, 0x3u64);
    let (x45, x46) = add_u64(x44, x41, 0x0u64);
    let (x47, x48) = add_u64(x42, x39, (((x46) as u8) as u64));
    let (x49, x50) = add_u64(x40, x37, (((x48) as u8) as u64));
    let (x51, x52) = add_u64(x29, x43, 0x0u64);
    let (x53, x54) = add_u64(x31, x45, (((x52) as u8) as u64));
    let (x55, x56) = add_u64(x33, x47, (((x54) as u8) as u64));
    let (x57, x58) = add_u64(x35, x49, (((x56) as u8) as u64));
    let (x60, x59) = mul_u64(x51, 0xffffffff00000001u64);
    let (x62, x61) = mul_u64(x51, 0xffffffffu64);
    let (x64, x63) = mul_u64(x51, 0xffffffffffffffffu64);
    let (x65, x66) = add_u64(x64, x61, 0x0u64);
    let (_, x68) = add_u64(x51, x63, 0x0u64);
    let (x69, x70) = add_u64(x53, x65, (((x68) as u8) as u64));
    let (x71, x72) = add_u64(
        x55,
        ((((x66) as u8) as u64).wrapping_add(x62)),
        (((x70) as u8) as u64),
    );
    let (x73, x74) = add_u64(x57, x59, (((x72) as u8) as u64));
    let (x75, x76) = add_u64(
        (((((x58) as u8) as u64).wrapping_add((((x36) as u8) as u64)))
            .wrapping_add(((((x50) as u8) as u64).wrapping_add(x38)))),
        x60,
        (((x74) as u8) as u64),
    );
    let (x78, x77) = mul_u64(x2, 0x4fffffffdu64);
    let (x80, x79) = mul_u64(x2, 0xfffffffffffffffeu64);
    let (x82, x81) = mul_u64(x2, 0xfffffffbffffffffu64);
    let (x84, x83) = mul_u64(x2, 0x3u64);
    let (x85, x86) = add_u64(x84, x81, 0x0u64);
    let (x87, x88) = add_u64(x82, x79, (((x86) as u8) as u64));
    let (x89, x90) = add_u64(x80, x77, (((x88) as u8) as u64));
    let (x91, x92) = add_u64(x69, x83, 0x0u64);
    let (x93, x94) = add_u64(x71, x85, (((x92) as u8) as u64));
    let (x95, x96) = add_u64(x73, x87, (((x94) as u8) as u64));
    let (x97, x98) = add_u64(x75, x89, (((x96) as u8) as u64));
    let (x100, x99) = mul_u64(x91, 0xffffffff00000001u64);
    let (x102, x101) = mul_u64(x91, 0xffffffffu64);
    let (x104, x103) = mul_u64(x91, 0xffffffffffffffffu64);
    let (x105, x106) = add_u64(x104, x101, 0x0u64);
    let (_, x108) = add_u64(x91, x103, 0x0u64);
    let (x109, x110) = add_u64(x93, x105, (((x108) as u8) as u64));
    let (x111, x112) = add_u64(
        x95,
        ((((x106) as u8) as u64).wrapping_add(x102)),
        (((x110) as u8) as u64),
    );
    let (x113, x114) = add_u64(x97, x99, (((x112) as u8) as u64));
    let (x115, x116) = add_u64(
        (((((x98) as u8) as u64).wrapping_add((((x76) as u8) as u64)))
            .wrapping_add(((((x90) as u8) as u64).wrapping_add(x78)))),
        x100,
        (((x114) as u8) as u64),
    );
    let (x118, x117) = mul_u64(x3, 0x4fffffffdu64);
    let (x120, x119) = mul_u64(x3, 0xfffffffffffffffeu64);
    let (x122, x121) = mul_u64(x3, 0xfffffffbffffffffu64);
    let (x124, x123) = mul_u64(x3, 0x3u64);
    let (x125, x126) = add_u64(x124, x121, 0x0u64);
    let (x127, x128) = add_u64(x122, x119, (((x126) as u8) as u64));
    let (x129, x130) = add_u64(x120, x117, (((x128) as u8) as u64));
    let (x131, x132) = add_u64(x109, x123, 0x0u64);
    let (x133, x134) = add_u64(x111, x125, (((x132) as u8) as u64));
    let (x135, x136) = add_u64(x113, x127, (((x134) as u8) as u64));
    let (x137, x138) = add_u64(x115, x129, (((x136) as u8) as u64));
    let (x140, x139) = mul_u64(x131, 0xffffffff00000001u64);
    let (x142, x141) = mul_u64(x131, 0xffffffffu64);
    let (x144, x143) = mul_u64(x131, 0xffffffffffffffffu64);
    let (x145, x146) = add_u64(x144, x141, 0x0u64);
    let (_, x148) = add_u64(x131, x143, 0x0u64);
    let (x149, x150) = add_u64(x133, x145, (((x148) as u8) as u64));
    let (x151, x152) = add_u64(
        x135,
        ((((x146) as u8) as u64).wrapping_add(x142)),
        (((x150) as u8) as u64),
    );
    let (x153, x154) = add_u64(x137, x139, (((x152) as u8) as u64));
    let (x155, x156) = add_u64(
        (((((x138) as u8) as u64).wrapping_add((((x116) as u8) as u64)))
            .wrapping_add(((((x130) as u8) as u64).wrapping_add(x118)))),
        x140,
        (((x154) as u8) as u64),
    );
    let (x157, x158) = sub_u64(x149, 0xffffffffffffffffu64, 0x0u64);
    let (x159, x160) = sub_u64(x151, 0xffffffffu64, (((x158) as u8) as u64));
    let (x161, x162) = sub_u64(x153, 0x0u64, (((x160) as u8) as u64));
    let (x163, x164) = sub_u64(x155, 0xffffffff00000001u64, (((x162) as u8) as u64));
    let (_, x166) = sub_u64((((x156) as u8) as u64), 0x0u64, (((x164) as u8) as u64));
    let x167 = cmovznz_u64(((x166) as u8), x157, x149);
    let x168 = cmovznz_u64(((x166) as u8), x159, x151);
    let x169 = cmovznz_u64(((x166) as u8), x161, x153);
    let x170 = cmovznz_u64(((x166) as u8), x163, x155);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x167;
    out1[1] = x168;
    out1[2] = x169;
    out1[3] = x170;
    return out1;
}

/// fe_zero returns the Montgomery-domain zero element.
pub(crate) fn fe_zero() -> Montgomery_Domain_Field_Element {
    return [0u64; 4];
}

/// fe_set returns a copy of arg1.
pub(crate) fn fe_set(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut i: usize = 0;
    while i < 4 {
        out1[i] = arg1[i];
        i += 1;
    }
    return out1;
}

/// fe_pow2k returns arg1^(2^arg2) by repeated squaring.
pub(crate) fn fe_pow2k(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: u32,
) -> Montgomery_Domain_Field_Element {
    if arg2 == 0 {
        return fe_one();
    }
    let mut out1 = fe_square(arg1);
    let mut i: u32 = 1;
    while i < arg2 {
        out1 = fe_square(&out1);
        i += 1;
    }
    return out1;
}

/// fe_cond_select returns arg2 if ctrl == 1, arg1 if ctrl == 0, in constant time.
pub(crate) fn fe_cond_select(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
    ctrl: i32,
) -> Montgomery_Domain_Field_Element {
    let mask: u64 = (ctrl as u64).wrapping_mul(u64::MAX);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut i: usize = 0;
    while i < 4 {
        out1[i] = (mask & arg2[i]) | ((!mask) & arg1[i]);
        i += 1;
    }
    return out1;
}

/// fe_cond_negate returns arg1 if ctrl == 0, its negation if ctrl == 1.
pub(crate) fn fe_cond_negate(
    arg1: &Montgomery_Domain_Field_Element,
    ctrl: i32,
) -> Montgomery_Domain_Field_Element {
    let tmp1 = fe_opp(arg1);
    return fe_cond_select(arg1, &tmp1, ctrl);
}

/// fe_clear zeroes a field element in place.
pub(crate) fn fe_clear_value(arg1: &mut Montgomery_Domain_Field_Element) {
    fe_clear(arg1);
    return;
}

/// fe_equal returns 1 if and only if arg1 == arg2, in constant time.
pub(crate) fn fe_equal(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
) -> i32 {
    let tmp = fe_sub(arg1, arg2);
    let is_eq = crate::subtle::eq0_u64(fe_non_zero(&tmp));
    let mut tmp2 = tmp;
    fe_clear(&mut tmp2);
    return is_eq as i32;
}

/// fe_is_odd returns 1 if the canonical value is odd, 0 otherwise.
pub(crate) fn fe_is_odd(arg1: &Montgomery_Domain_Field_Element) -> i32 {
    let tmp = fe_from_montgomery(arg1);
    return (tmp[0] & 1) as i32;
}

/// fe_from_bytes decodes a big-endian field element, checking canonical range unless unsafe_assume_canonical is true.
pub(crate) fn fe_from_bytes(
    arg1: &[u8],
    unsafe_assume_canonical: bool,
) -> Option<Montgomery_Domain_Field_Element> {
    assert!(arg1.len() == 32, "p256r1: invalid fe input buffer");
    let mut tmp: Non_Montgomery_Domain_Field_Element = [0u64; 4];
    let mut i: usize = 0;
    while i < 4 {
        tmp[i] = read_u64_be(&arg1[(4 - 1 - i) * 8..]);
        i += 1;
    }
    if !unsafe_assume_canonical {
        let (_, mut borrow) = sub_u64(ELL[0].wrapping_sub(1), tmp[0], 0);
        let mut j: usize = 1;
        while j < 4 {
            let sub = sub_u64(ELL[j], tmp[j], borrow);
            borrow = sub.1;
            j += 1;
        }
        if borrow != 0 {
            return None;
        }
    }
    let out1 = fe_to_montgomery(&tmp);
    return Some(out1);
}

/// fe_to_bytes encodes a Montgomery-domain element in big-endian form.
pub(crate) fn fe_to_bytes(arg1: &Montgomery_Domain_Field_Element) -> [u8; 32] {
    let tmp = fe_from_montgomery(arg1);
    let mut out1 = [0u8; 32];
    let mut i: usize = 0;
    while i < 4 {
        write_u64_be(&mut out1[(4 - 1 - i) * 8..], tmp[i]);
        i += 1;
    }
    return out1;
}

fn read_u64_be(data: &[u8]) -> u64 {
    let mut v: u64 = 0;
    let mut i: usize = 0;
    while i < 8 {
        v = (v << 8) | (data[i] as u64);
        i += 1;
    }
    return v;
}

fn write_u64_be(dst: &mut [u8], v: u64) {
    let mut i: usize = 0;
    while i < 8 {
        dst[i] = ((v >> (56 - i * 8)) & 0xff) as u8;
        i += 1;
    }
    return;
}

///
pub(crate) fn fe_inv(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t0: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t1: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut xx: Montgomery_Domain_Field_Element = *arg1;
    out1 = fe_square(arg1);
    out1 = fe_mul(&xx, &out1);
    out1 = fe_square(&out1);
    out1 = fe_mul(&xx, &out1);
    t0 = fe_pow2k(&out1, 3);
    t0 = fe_mul(&out1, &t0);
    t1 = fe_pow2k(&t0, 6);
    t0 = fe_mul(&t0, &t1);
    t0 = fe_pow2k(&t0, 3);
    out1 = fe_mul(&out1, &t0);
    t0 = fe_square(&out1);
    t0 = fe_mul(&xx, &t0);
    t1 = fe_pow2k(&t0, 16);
    t0 = fe_mul(&t0, &t1);
    t0 = fe_pow2k(&t0, 15);
    out1 = fe_mul(&out1, &t0);
    t0 = fe_pow2k(&t0, 17);
    t0 = fe_mul(&xx, &t0);
    t0 = fe_pow2k(&t0, 143);
    t0 = fe_mul(&out1, &t0);
    t0 = fe_pow2k(&t0, 47);
    out1 = fe_mul(&out1, &t0);
    out1 = fe_pow2k(&out1, 2);
    out1 = fe_mul(&out1, &xx);
    fe_clear(&mut t0);
    fe_clear(&mut t1);
    fe_clear(&mut xx);
    return out1;
}

/// fe_sqrt computes the square root candidate and validity bit.
pub(crate) fn fe_sqrt(
    arg1: &Montgomery_Domain_Field_Element,
) -> (Montgomery_Domain_Field_Element, i32) {
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t0: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut xx: Montgomery_Domain_Field_Element = *arg1;
    out1 = fe_square(arg1);
    out1 = fe_mul(&xx, &out1);
    t0 = fe_pow2k(&out1, 2);
    out1 = fe_mul(&out1, &t0);
    t0 = fe_pow2k(&out1, 4);
    out1 = fe_mul(&out1, &t0);
    t0 = fe_pow2k(&out1, 8);
    out1 = fe_mul(&out1, &t0);
    t0 = fe_pow2k(&out1, 16);
    out1 = fe_mul(&out1, &t0);
    out1 = fe_pow2k(&out1, 32);
    out1 = fe_mul(&xx, &out1);
    out1 = fe_pow2k(&out1, 96);
    out1 = fe_mul(&xx, &out1);
    out1 = fe_pow2k(&out1, 94);
    let mut check: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut zero: Montgomery_Domain_Field_Element = [0u64; 4];
    check = fe_square(&out1);
    let is_valid: i32 = fe_equal(&check, &xx);
    out1 = fe_cond_select(&zero, &out1, is_valid);
    fe_clear(&mut t0);
    fe_clear(&mut xx);
    fe_clear(&mut check);
    return (out1, is_valid);
}
