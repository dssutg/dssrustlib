// Derived from fiat-crypto generated Go output (BSD-1-Clause).

pub(crate) type Montgomery_Domain_Field_Element = [u64; 4];
pub(crate) type Non_Montgomery_Domain_Field_Element = [u64; 4];

pub(crate) const ELL: [u64; 4] = [
    0xf3b9cac2fc632551,
    0xbce6faada7179e84,
    0xffffffffffffffff,
    0xffffffff00000000,
];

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
    let (_, x20) = mul_u64(x11, 0xccd1c8aaee00bc4fu64);
    let (x23, x22) = mul_u64(x20, 0xffffffff00000000u64);
    let (x25, x24) = mul_u64(x20, 0xffffffffffffffffu64);
    let (x27, x26) = mul_u64(x20, 0xbce6faada7179e84u64);
    let (x29, x28) = mul_u64(x20, 0xf3b9cac2fc632551u64);
    let (x30, x31) = add_u64(x29, x26, 0x0u64);
    let (x32, x33) = add_u64(x27, x24, (((x31) as u8) as u64));
    let (x34, x35) = add_u64(x25, x22, (((x33) as u8) as u64));
    let x36 = ((((x35) as u8) as u64).wrapping_add(x23));
    let (_, x38) = add_u64(x11, x28, 0x0u64);
    let (x39, x40) = add_u64(x13, x30, (((x38) as u8) as u64));
    let (x41, x42) = add_u64(x15, x32, (((x40) as u8) as u64));
    let (x43, x44) = add_u64(x17, x34, (((x42) as u8) as u64));
    let (x45, x46) = add_u64(x19, x36, (((x44) as u8) as u64));
    let (x48, x47) = mul_u64(x1, arg2[3]);
    let (x50, x49) = mul_u64(x1, arg2[2]);
    let (x52, x51) = mul_u64(x1, arg2[1]);
    let (x54, x53) = mul_u64(x1, arg2[0]);
    let (x55, x56) = add_u64(x54, x51, 0x0u64);
    let (x57, x58) = add_u64(x52, x49, (((x56) as u8) as u64));
    let (x59, x60) = add_u64(x50, x47, (((x58) as u8) as u64));
    let x61 = ((((x60) as u8) as u64).wrapping_add(x48));
    let (x62, x63) = add_u64(x39, x53, 0x0u64);
    let (x64, x65) = add_u64(x41, x55, (((x63) as u8) as u64));
    let (x66, x67) = add_u64(x43, x57, (((x65) as u8) as u64));
    let (x68, x69) = add_u64(x45, x59, (((x67) as u8) as u64));
    let (x70, x71) = add_u64((((x46) as u8) as u64), x61, (((x69) as u8) as u64));
    let (_, x72) = mul_u64(x62, 0xccd1c8aaee00bc4fu64);
    let (x75, x74) = mul_u64(x72, 0xffffffff00000000u64);
    let (x77, x76) = mul_u64(x72, 0xffffffffffffffffu64);
    let (x79, x78) = mul_u64(x72, 0xbce6faada7179e84u64);
    let (x81, x80) = mul_u64(x72, 0xf3b9cac2fc632551u64);
    let (x82, x83) = add_u64(x81, x78, 0x0u64);
    let (x84, x85) = add_u64(x79, x76, (((x83) as u8) as u64));
    let (x86, x87) = add_u64(x77, x74, (((x85) as u8) as u64));
    let x88 = ((((x87) as u8) as u64).wrapping_add(x75));
    let (_, x90) = add_u64(x62, x80, 0x0u64);
    let (x91, x92) = add_u64(x64, x82, (((x90) as u8) as u64));
    let (x93, x94) = add_u64(x66, x84, (((x92) as u8) as u64));
    let (x95, x96) = add_u64(x68, x86, (((x94) as u8) as u64));
    let (x97, x98) = add_u64(x70, x88, (((x96) as u8) as u64));
    let x99 = ((((x98) as u8) as u64).wrapping_add((((x71) as u8) as u64)));
    let (x101, x100) = mul_u64(x2, arg2[3]);
    let (x103, x102) = mul_u64(x2, arg2[2]);
    let (x105, x104) = mul_u64(x2, arg2[1]);
    let (x107, x106) = mul_u64(x2, arg2[0]);
    let (x108, x109) = add_u64(x107, x104, 0x0u64);
    let (x110, x111) = add_u64(x105, x102, (((x109) as u8) as u64));
    let (x112, x113) = add_u64(x103, x100, (((x111) as u8) as u64));
    let x114 = ((((x113) as u8) as u64).wrapping_add(x101));
    let (x115, x116) = add_u64(x91, x106, 0x0u64);
    let (x117, x118) = add_u64(x93, x108, (((x116) as u8) as u64));
    let (x119, x120) = add_u64(x95, x110, (((x118) as u8) as u64));
    let (x121, x122) = add_u64(x97, x112, (((x120) as u8) as u64));
    let (x123, x124) = add_u64(x99, x114, (((x122) as u8) as u64));
    let (_, x125) = mul_u64(x115, 0xccd1c8aaee00bc4fu64);
    let (x128, x127) = mul_u64(x125, 0xffffffff00000000u64);
    let (x130, x129) = mul_u64(x125, 0xffffffffffffffffu64);
    let (x132, x131) = mul_u64(x125, 0xbce6faada7179e84u64);
    let (x134, x133) = mul_u64(x125, 0xf3b9cac2fc632551u64);
    let (x135, x136) = add_u64(x134, x131, 0x0u64);
    let (x137, x138) = add_u64(x132, x129, (((x136) as u8) as u64));
    let (x139, x140) = add_u64(x130, x127, (((x138) as u8) as u64));
    let x141 = ((((x140) as u8) as u64).wrapping_add(x128));
    let (_, x143) = add_u64(x115, x133, 0x0u64);
    let (x144, x145) = add_u64(x117, x135, (((x143) as u8) as u64));
    let (x146, x147) = add_u64(x119, x137, (((x145) as u8) as u64));
    let (x148, x149) = add_u64(x121, x139, (((x147) as u8) as u64));
    let (x150, x151) = add_u64(x123, x141, (((x149) as u8) as u64));
    let x152 = ((((x151) as u8) as u64).wrapping_add((((x124) as u8) as u64)));
    let (x154, x153) = mul_u64(x3, arg2[3]);
    let (x156, x155) = mul_u64(x3, arg2[2]);
    let (x158, x157) = mul_u64(x3, arg2[1]);
    let (x160, x159) = mul_u64(x3, arg2[0]);
    let (x161, x162) = add_u64(x160, x157, 0x0u64);
    let (x163, x164) = add_u64(x158, x155, (((x162) as u8) as u64));
    let (x165, x166) = add_u64(x156, x153, (((x164) as u8) as u64));
    let x167 = ((((x166) as u8) as u64).wrapping_add(x154));
    let (x168, x169) = add_u64(x144, x159, 0x0u64);
    let (x170, x171) = add_u64(x146, x161, (((x169) as u8) as u64));
    let (x172, x173) = add_u64(x148, x163, (((x171) as u8) as u64));
    let (x174, x175) = add_u64(x150, x165, (((x173) as u8) as u64));
    let (x176, x177) = add_u64(x152, x167, (((x175) as u8) as u64));
    let (_, x178) = mul_u64(x168, 0xccd1c8aaee00bc4fu64);
    let (x181, x180) = mul_u64(x178, 0xffffffff00000000u64);
    let (x183, x182) = mul_u64(x178, 0xffffffffffffffffu64);
    let (x185, x184) = mul_u64(x178, 0xbce6faada7179e84u64);
    let (x187, x186) = mul_u64(x178, 0xf3b9cac2fc632551u64);
    let (x188, x189) = add_u64(x187, x184, 0x0u64);
    let (x190, x191) = add_u64(x185, x182, (((x189) as u8) as u64));
    let (x192, x193) = add_u64(x183, x180, (((x191) as u8) as u64));
    let x194 = ((((x193) as u8) as u64).wrapping_add(x181));
    let (_, x196) = add_u64(x168, x186, 0x0u64);
    let (x197, x198) = add_u64(x170, x188, (((x196) as u8) as u64));
    let (x199, x200) = add_u64(x172, x190, (((x198) as u8) as u64));
    let (x201, x202) = add_u64(x174, x192, (((x200) as u8) as u64));
    let (x203, x204) = add_u64(x176, x194, (((x202) as u8) as u64));
    let x205 = ((((x204) as u8) as u64).wrapping_add((((x177) as u8) as u64)));
    let (x206, x207) = sub_u64(x197, 0xf3b9cac2fc632551u64, 0x0u64);
    let (x208, x209) = sub_u64(x199, 0xbce6faada7179e84u64, (((x207) as u8) as u64));
    let (x210, x211) = sub_u64(x201, 0xffffffffffffffffu64, (((x209) as u8) as u64));
    let (x212, x213) = sub_u64(x203, 0xffffffff00000000u64, (((x211) as u8) as u64));
    let (_, x215) = sub_u64(x205, 0x0u64, (((x213) as u8) as u64));
    let x216 = cmovznz_u64(((x215) as u8), x206, x197);
    let x217 = cmovznz_u64(((x215) as u8), x208, x199);
    let x218 = cmovznz_u64(((x215) as u8), x210, x201);
    let x219 = cmovznz_u64(((x215) as u8), x212, x203);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x216;
    out1[1] = x217;
    out1[2] = x218;
    out1[3] = x219;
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
    let (_, x20) = mul_u64(x11, 0xccd1c8aaee00bc4fu64);
    let (x23, x22) = mul_u64(x20, 0xffffffff00000000u64);
    let (x25, x24) = mul_u64(x20, 0xffffffffffffffffu64);
    let (x27, x26) = mul_u64(x20, 0xbce6faada7179e84u64);
    let (x29, x28) = mul_u64(x20, 0xf3b9cac2fc632551u64);
    let (x30, x31) = add_u64(x29, x26, 0x0u64);
    let (x32, x33) = add_u64(x27, x24, (((x31) as u8) as u64));
    let (x34, x35) = add_u64(x25, x22, (((x33) as u8) as u64));
    let x36 = ((((x35) as u8) as u64).wrapping_add(x23));
    let (_, x38) = add_u64(x11, x28, 0x0u64);
    let (x39, x40) = add_u64(x13, x30, (((x38) as u8) as u64));
    let (x41, x42) = add_u64(x15, x32, (((x40) as u8) as u64));
    let (x43, x44) = add_u64(x17, x34, (((x42) as u8) as u64));
    let (x45, x46) = add_u64(x19, x36, (((x44) as u8) as u64));
    let (x48, x47) = mul_u64(x1, arg1[3]);
    let (x50, x49) = mul_u64(x1, arg1[2]);
    let (x52, x51) = mul_u64(x1, arg1[1]);
    let (x54, x53) = mul_u64(x1, arg1[0]);
    let (x55, x56) = add_u64(x54, x51, 0x0u64);
    let (x57, x58) = add_u64(x52, x49, (((x56) as u8) as u64));
    let (x59, x60) = add_u64(x50, x47, (((x58) as u8) as u64));
    let x61 = ((((x60) as u8) as u64).wrapping_add(x48));
    let (x62, x63) = add_u64(x39, x53, 0x0u64);
    let (x64, x65) = add_u64(x41, x55, (((x63) as u8) as u64));
    let (x66, x67) = add_u64(x43, x57, (((x65) as u8) as u64));
    let (x68, x69) = add_u64(x45, x59, (((x67) as u8) as u64));
    let (x70, x71) = add_u64((((x46) as u8) as u64), x61, (((x69) as u8) as u64));
    let (_, x72) = mul_u64(x62, 0xccd1c8aaee00bc4fu64);
    let (x75, x74) = mul_u64(x72, 0xffffffff00000000u64);
    let (x77, x76) = mul_u64(x72, 0xffffffffffffffffu64);
    let (x79, x78) = mul_u64(x72, 0xbce6faada7179e84u64);
    let (x81, x80) = mul_u64(x72, 0xf3b9cac2fc632551u64);
    let (x82, x83) = add_u64(x81, x78, 0x0u64);
    let (x84, x85) = add_u64(x79, x76, (((x83) as u8) as u64));
    let (x86, x87) = add_u64(x77, x74, (((x85) as u8) as u64));
    let x88 = ((((x87) as u8) as u64).wrapping_add(x75));
    let (_, x90) = add_u64(x62, x80, 0x0u64);
    let (x91, x92) = add_u64(x64, x82, (((x90) as u8) as u64));
    let (x93, x94) = add_u64(x66, x84, (((x92) as u8) as u64));
    let (x95, x96) = add_u64(x68, x86, (((x94) as u8) as u64));
    let (x97, x98) = add_u64(x70, x88, (((x96) as u8) as u64));
    let x99 = ((((x98) as u8) as u64).wrapping_add((((x71) as u8) as u64)));
    let (x101, x100) = mul_u64(x2, arg1[3]);
    let (x103, x102) = mul_u64(x2, arg1[2]);
    let (x105, x104) = mul_u64(x2, arg1[1]);
    let (x107, x106) = mul_u64(x2, arg1[0]);
    let (x108, x109) = add_u64(x107, x104, 0x0u64);
    let (x110, x111) = add_u64(x105, x102, (((x109) as u8) as u64));
    let (x112, x113) = add_u64(x103, x100, (((x111) as u8) as u64));
    let x114 = ((((x113) as u8) as u64).wrapping_add(x101));
    let (x115, x116) = add_u64(x91, x106, 0x0u64);
    let (x117, x118) = add_u64(x93, x108, (((x116) as u8) as u64));
    let (x119, x120) = add_u64(x95, x110, (((x118) as u8) as u64));
    let (x121, x122) = add_u64(x97, x112, (((x120) as u8) as u64));
    let (x123, x124) = add_u64(x99, x114, (((x122) as u8) as u64));
    let (_, x125) = mul_u64(x115, 0xccd1c8aaee00bc4fu64);
    let (x128, x127) = mul_u64(x125, 0xffffffff00000000u64);
    let (x130, x129) = mul_u64(x125, 0xffffffffffffffffu64);
    let (x132, x131) = mul_u64(x125, 0xbce6faada7179e84u64);
    let (x134, x133) = mul_u64(x125, 0xf3b9cac2fc632551u64);
    let (x135, x136) = add_u64(x134, x131, 0x0u64);
    let (x137, x138) = add_u64(x132, x129, (((x136) as u8) as u64));
    let (x139, x140) = add_u64(x130, x127, (((x138) as u8) as u64));
    let x141 = ((((x140) as u8) as u64).wrapping_add(x128));
    let (_, x143) = add_u64(x115, x133, 0x0u64);
    let (x144, x145) = add_u64(x117, x135, (((x143) as u8) as u64));
    let (x146, x147) = add_u64(x119, x137, (((x145) as u8) as u64));
    let (x148, x149) = add_u64(x121, x139, (((x147) as u8) as u64));
    let (x150, x151) = add_u64(x123, x141, (((x149) as u8) as u64));
    let x152 = ((((x151) as u8) as u64).wrapping_add((((x124) as u8) as u64)));
    let (x154, x153) = mul_u64(x3, arg1[3]);
    let (x156, x155) = mul_u64(x3, arg1[2]);
    let (x158, x157) = mul_u64(x3, arg1[1]);
    let (x160, x159) = mul_u64(x3, arg1[0]);
    let (x161, x162) = add_u64(x160, x157, 0x0u64);
    let (x163, x164) = add_u64(x158, x155, (((x162) as u8) as u64));
    let (x165, x166) = add_u64(x156, x153, (((x164) as u8) as u64));
    let x167 = ((((x166) as u8) as u64).wrapping_add(x154));
    let (x168, x169) = add_u64(x144, x159, 0x0u64);
    let (x170, x171) = add_u64(x146, x161, (((x169) as u8) as u64));
    let (x172, x173) = add_u64(x148, x163, (((x171) as u8) as u64));
    let (x174, x175) = add_u64(x150, x165, (((x173) as u8) as u64));
    let (x176, x177) = add_u64(x152, x167, (((x175) as u8) as u64));
    let (_, x178) = mul_u64(x168, 0xccd1c8aaee00bc4fu64);
    let (x181, x180) = mul_u64(x178, 0xffffffff00000000u64);
    let (x183, x182) = mul_u64(x178, 0xffffffffffffffffu64);
    let (x185, x184) = mul_u64(x178, 0xbce6faada7179e84u64);
    let (x187, x186) = mul_u64(x178, 0xf3b9cac2fc632551u64);
    let (x188, x189) = add_u64(x187, x184, 0x0u64);
    let (x190, x191) = add_u64(x185, x182, (((x189) as u8) as u64));
    let (x192, x193) = add_u64(x183, x180, (((x191) as u8) as u64));
    let x194 = ((((x193) as u8) as u64).wrapping_add(x181));
    let (_, x196) = add_u64(x168, x186, 0x0u64);
    let (x197, x198) = add_u64(x170, x188, (((x196) as u8) as u64));
    let (x199, x200) = add_u64(x172, x190, (((x198) as u8) as u64));
    let (x201, x202) = add_u64(x174, x192, (((x200) as u8) as u64));
    let (x203, x204) = add_u64(x176, x194, (((x202) as u8) as u64));
    let x205 = ((((x204) as u8) as u64).wrapping_add((((x177) as u8) as u64)));
    let (x206, x207) = sub_u64(x197, 0xf3b9cac2fc632551u64, 0x0u64);
    let (x208, x209) = sub_u64(x199, 0xbce6faada7179e84u64, (((x207) as u8) as u64));
    let (x210, x211) = sub_u64(x201, 0xffffffffffffffffu64, (((x209) as u8) as u64));
    let (x212, x213) = sub_u64(x203, 0xffffffff00000000u64, (((x211) as u8) as u64));
    let (_, x215) = sub_u64(x205, 0x0u64, (((x213) as u8) as u64));
    let x216 = cmovznz_u64(((x215) as u8), x206, x197);
    let x217 = cmovznz_u64(((x215) as u8), x208, x199);
    let x218 = cmovznz_u64(((x215) as u8), x210, x201);
    let x219 = cmovznz_u64(((x215) as u8), x212, x203);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x216;
    out1[1] = x217;
    out1[2] = x218;
    out1[3] = x219;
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
    let (x9, x10) = sub_u64(x1, 0xf3b9cac2fc632551u64, 0x0u64);
    let (x11, x12) = sub_u64(x3, 0xbce6faada7179e84u64, (((x10) as u8) as u64));
    let (x13, x14) = sub_u64(x5, 0xffffffffffffffffu64, (((x12) as u8) as u64));
    let (x15, x16) = sub_u64(x7, 0xffffffff00000000u64, (((x14) as u8) as u64));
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
    let (x10, x11) = add_u64(x1, (x9 & 0xf3b9cac2fc632551u64), 0x0u64);
    let (x12, x13) = add_u64(x3, (x9 & 0xbce6faada7179e84u64), (((x11) as u8) as u64));
    let (x14, x15) = add_u64(x5, x9, (((x13) as u8) as u64));
    let (x16, _) = add_u64(x7, (x9 & 0xffffffff00000000u64), (((x15) as u8) as u64));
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
    let (x10, x11) = add_u64(x1, (x9 & 0xf3b9cac2fc632551u64), 0x0u64);
    let (x12, x13) = add_u64(x3, (x9 & 0xbce6faada7179e84u64), (((x11) as u8) as u64));
    let (x14, x15) = add_u64(x5, x9, (((x13) as u8) as u64));
    let (x16, _) = add_u64(x7, (x9 & 0xffffffff00000000u64), (((x15) as u8) as u64));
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
    out1[0] = 0xc46353d039cdaafu64;
    out1[1] = 0x4319055258e8617bu64;
    out1[2] = 0x0u64;
    out1[3] = 0xffffffffu64;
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
    let (_, x2) = mul_u64(x1, 0xccd1c8aaee00bc4fu64);
    let (x5, x4) = mul_u64(x2, 0xffffffff00000000u64);
    let (x7, x6) = mul_u64(x2, 0xffffffffffffffffu64);
    let (x9, x8) = mul_u64(x2, 0xbce6faada7179e84u64);
    let (x11, x10) = mul_u64(x2, 0xf3b9cac2fc632551u64);
    let (x12, x13) = add_u64(x11, x8, 0x0u64);
    let (x14, x15) = add_u64(x9, x6, (((x13) as u8) as u64));
    let (x16, x17) = add_u64(x7, x4, (((x15) as u8) as u64));
    let (_, x19) = add_u64(x1, x10, 0x0u64);
    let (x20, x21) = add_u64(0x0u64, x12, (((x19) as u8) as u64));
    let (x22, x23) = add_u64(0x0u64, x14, (((x21) as u8) as u64));
    let (x24, x25) = add_u64(0x0u64, x16, (((x23) as u8) as u64));
    let (x26, x27) = add_u64(x20, arg1[1], 0x0u64);
    let (x28, x29) = add_u64(x22, 0x0u64, (((x27) as u8) as u64));
    let (x30, x31) = add_u64(x24, 0x0u64, (((x29) as u8) as u64));
    let (_, x32) = mul_u64(x26, 0xccd1c8aaee00bc4fu64);
    let (x35, x34) = mul_u64(x32, 0xffffffff00000000u64);
    let (x37, x36) = mul_u64(x32, 0xffffffffffffffffu64);
    let (x39, x38) = mul_u64(x32, 0xbce6faada7179e84u64);
    let (x41, x40) = mul_u64(x32, 0xf3b9cac2fc632551u64);
    let (x42, x43) = add_u64(x41, x38, 0x0u64);
    let (x44, x45) = add_u64(x39, x36, (((x43) as u8) as u64));
    let (x46, x47) = add_u64(x37, x34, (((x45) as u8) as u64));
    let (_, x49) = add_u64(x26, x40, 0x0u64);
    let (x50, x51) = add_u64(x28, x42, (((x49) as u8) as u64));
    let (x52, x53) = add_u64(x30, x44, (((x51) as u8) as u64));
    let (x54, x55) = add_u64(
        ((((x31) as u8) as u64).wrapping_add(
            ((((x25) as u8) as u64).wrapping_add(((((x17) as u8) as u64).wrapping_add(x5)))),
        )),
        x46,
        (((x53) as u8) as u64),
    );
    let (x56, x57) = add_u64(x50, arg1[2], 0x0u64);
    let (x58, x59) = add_u64(x52, 0x0u64, (((x57) as u8) as u64));
    let (x60, x61) = add_u64(x54, 0x0u64, (((x59) as u8) as u64));
    let (_, x62) = mul_u64(x56, 0xccd1c8aaee00bc4fu64);
    let (x65, x64) = mul_u64(x62, 0xffffffff00000000u64);
    let (x67, x66) = mul_u64(x62, 0xffffffffffffffffu64);
    let (x69, x68) = mul_u64(x62, 0xbce6faada7179e84u64);
    let (x71, x70) = mul_u64(x62, 0xf3b9cac2fc632551u64);
    let (x72, x73) = add_u64(x71, x68, 0x0u64);
    let (x74, x75) = add_u64(x69, x66, (((x73) as u8) as u64));
    let (x76, x77) = add_u64(x67, x64, (((x75) as u8) as u64));
    let (_, x79) = add_u64(x56, x70, 0x0u64);
    let (x80, x81) = add_u64(x58, x72, (((x79) as u8) as u64));
    let (x82, x83) = add_u64(x60, x74, (((x81) as u8) as u64));
    let (x84, x85) = add_u64(
        ((((x61) as u8) as u64).wrapping_add(
            ((((x55) as u8) as u64).wrapping_add(((((x47) as u8) as u64).wrapping_add(x35)))),
        )),
        x76,
        (((x83) as u8) as u64),
    );
    let (x86, x87) = add_u64(x80, arg1[3], 0x0u64);
    let (x88, x89) = add_u64(x82, 0x0u64, (((x87) as u8) as u64));
    let (x90, x91) = add_u64(x84, 0x0u64, (((x89) as u8) as u64));
    let (_, x92) = mul_u64(x86, 0xccd1c8aaee00bc4fu64);
    let (x95, x94) = mul_u64(x92, 0xffffffff00000000u64);
    let (x97, x96) = mul_u64(x92, 0xffffffffffffffffu64);
    let (x99, x98) = mul_u64(x92, 0xbce6faada7179e84u64);
    let (x101, x100) = mul_u64(x92, 0xf3b9cac2fc632551u64);
    let (x102, x103) = add_u64(x101, x98, 0x0u64);
    let (x104, x105) = add_u64(x99, x96, (((x103) as u8) as u64));
    let (x106, x107) = add_u64(x97, x94, (((x105) as u8) as u64));
    let (_, x109) = add_u64(x86, x100, 0x0u64);
    let (x110, x111) = add_u64(x88, x102, (((x109) as u8) as u64));
    let (x112, x113) = add_u64(x90, x104, (((x111) as u8) as u64));
    let (x114, x115) = add_u64(
        ((((x91) as u8) as u64).wrapping_add(
            ((((x85) as u8) as u64).wrapping_add(((((x77) as u8) as u64).wrapping_add(x65)))),
        )),
        x106,
        (((x113) as u8) as u64),
    );
    let x116 = ((((x115) as u8) as u64).wrapping_add(((((x107) as u8) as u64).wrapping_add(x95))));
    let (x117, x118) = sub_u64(x110, 0xf3b9cac2fc632551u64, 0x0u64);
    let (x119, x120) = sub_u64(x112, 0xbce6faada7179e84u64, (((x118) as u8) as u64));
    let (x121, x122) = sub_u64(x114, 0xffffffffffffffffu64, (((x120) as u8) as u64));
    let (x123, x124) = sub_u64(x116, 0xffffffff00000000u64, (((x122) as u8) as u64));
    let (_, x126) = sub_u64(0x0u64, 0x0u64, (((x124) as u8) as u64));
    let x127 = cmovznz_u64(((x126) as u8), x117, x110);
    let x128 = cmovznz_u64(((x126) as u8), x119, x112);
    let x129 = cmovznz_u64(((x126) as u8), x121, x114);
    let x130 = cmovznz_u64(((x126) as u8), x123, x116);
    let mut out1: Non_Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x127;
    out1[1] = x128;
    out1[2] = x129;
    out1[3] = x130;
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
    let (x6, x5) = mul_u64(x4, 0x66e12d94f3d95620u64);
    let (x8, x7) = mul_u64(x4, 0x2845b2392b6bec59u64);
    let (x10, x9) = mul_u64(x4, 0x4699799c49bd6fa6u64);
    let (x12, x11) = mul_u64(x4, 0x83244c95be79eea2u64);
    let (x13, x14) = add_u64(x12, x9, 0x0u64);
    let (x15, x16) = add_u64(x10, x7, (((x14) as u8) as u64));
    let (x17, x18) = add_u64(x8, x5, (((x16) as u8) as u64));
    let (_, x19) = mul_u64(x11, 0xccd1c8aaee00bc4fu64);
    let (x22, x21) = mul_u64(x19, 0xffffffff00000000u64);
    let (x24, x23) = mul_u64(x19, 0xffffffffffffffffu64);
    let (x26, x25) = mul_u64(x19, 0xbce6faada7179e84u64);
    let (x28, x27) = mul_u64(x19, 0xf3b9cac2fc632551u64);
    let (x29, x30) = add_u64(x28, x25, 0x0u64);
    let (x31, x32) = add_u64(x26, x23, (((x30) as u8) as u64));
    let (x33, x34) = add_u64(x24, x21, (((x32) as u8) as u64));
    let (_, x36) = add_u64(x11, x27, 0x0u64);
    let (x37, x38) = add_u64(x13, x29, (((x36) as u8) as u64));
    let (x39, x40) = add_u64(x15, x31, (((x38) as u8) as u64));
    let (x41, x42) = add_u64(x17, x33, (((x40) as u8) as u64));
    let (x43, x44) = add_u64(
        ((((x18) as u8) as u64).wrapping_add(x6)),
        ((((x34) as u8) as u64).wrapping_add(x22)),
        (((x42) as u8) as u64),
    );
    let (x46, x45) = mul_u64(x1, 0x66e12d94f3d95620u64);
    let (x48, x47) = mul_u64(x1, 0x2845b2392b6bec59u64);
    let (x50, x49) = mul_u64(x1, 0x4699799c49bd6fa6u64);
    let (x52, x51) = mul_u64(x1, 0x83244c95be79eea2u64);
    let (x53, x54) = add_u64(x52, x49, 0x0u64);
    let (x55, x56) = add_u64(x50, x47, (((x54) as u8) as u64));
    let (x57, x58) = add_u64(x48, x45, (((x56) as u8) as u64));
    let (x59, x60) = add_u64(x37, x51, 0x0u64);
    let (x61, x62) = add_u64(x39, x53, (((x60) as u8) as u64));
    let (x63, x64) = add_u64(x41, x55, (((x62) as u8) as u64));
    let (x65, x66) = add_u64(x43, x57, (((x64) as u8) as u64));
    let (_, x67) = mul_u64(x59, 0xccd1c8aaee00bc4fu64);
    let (x70, x69) = mul_u64(x67, 0xffffffff00000000u64);
    let (x72, x71) = mul_u64(x67, 0xffffffffffffffffu64);
    let (x74, x73) = mul_u64(x67, 0xbce6faada7179e84u64);
    let (x76, x75) = mul_u64(x67, 0xf3b9cac2fc632551u64);
    let (x77, x78) = add_u64(x76, x73, 0x0u64);
    let (x79, x80) = add_u64(x74, x71, (((x78) as u8) as u64));
    let (x81, x82) = add_u64(x72, x69, (((x80) as u8) as u64));
    let (_, x84) = add_u64(x59, x75, 0x0u64);
    let (x85, x86) = add_u64(x61, x77, (((x84) as u8) as u64));
    let (x87, x88) = add_u64(x63, x79, (((x86) as u8) as u64));
    let (x89, x90) = add_u64(x65, x81, (((x88) as u8) as u64));
    let (x91, x92) = add_u64(
        (((((x66) as u8) as u64).wrapping_add((((x44) as u8) as u64)))
            .wrapping_add(((((x58) as u8) as u64).wrapping_add(x46)))),
        ((((x82) as u8) as u64).wrapping_add(x70)),
        (((x90) as u8) as u64),
    );
    let (x94, x93) = mul_u64(x2, 0x66e12d94f3d95620u64);
    let (x96, x95) = mul_u64(x2, 0x2845b2392b6bec59u64);
    let (x98, x97) = mul_u64(x2, 0x4699799c49bd6fa6u64);
    let (x100, x99) = mul_u64(x2, 0x83244c95be79eea2u64);
    let (x101, x102) = add_u64(x100, x97, 0x0u64);
    let (x103, x104) = add_u64(x98, x95, (((x102) as u8) as u64));
    let (x105, x106) = add_u64(x96, x93, (((x104) as u8) as u64));
    let (x107, x108) = add_u64(x85, x99, 0x0u64);
    let (x109, x110) = add_u64(x87, x101, (((x108) as u8) as u64));
    let (x111, x112) = add_u64(x89, x103, (((x110) as u8) as u64));
    let (x113, x114) = add_u64(x91, x105, (((x112) as u8) as u64));
    let (_, x115) = mul_u64(x107, 0xccd1c8aaee00bc4fu64);
    let (x118, x117) = mul_u64(x115, 0xffffffff00000000u64);
    let (x120, x119) = mul_u64(x115, 0xffffffffffffffffu64);
    let (x122, x121) = mul_u64(x115, 0xbce6faada7179e84u64);
    let (x124, x123) = mul_u64(x115, 0xf3b9cac2fc632551u64);
    let (x125, x126) = add_u64(x124, x121, 0x0u64);
    let (x127, x128) = add_u64(x122, x119, (((x126) as u8) as u64));
    let (x129, x130) = add_u64(x120, x117, (((x128) as u8) as u64));
    let (_, x132) = add_u64(x107, x123, 0x0u64);
    let (x133, x134) = add_u64(x109, x125, (((x132) as u8) as u64));
    let (x135, x136) = add_u64(x111, x127, (((x134) as u8) as u64));
    let (x137, x138) = add_u64(x113, x129, (((x136) as u8) as u64));
    let (x139, x140) = add_u64(
        (((((x114) as u8) as u64).wrapping_add((((x92) as u8) as u64)))
            .wrapping_add(((((x106) as u8) as u64).wrapping_add(x94)))),
        ((((x130) as u8) as u64).wrapping_add(x118)),
        (((x138) as u8) as u64),
    );
    let (x142, x141) = mul_u64(x3, 0x66e12d94f3d95620u64);
    let (x144, x143) = mul_u64(x3, 0x2845b2392b6bec59u64);
    let (x146, x145) = mul_u64(x3, 0x4699799c49bd6fa6u64);
    let (x148, x147) = mul_u64(x3, 0x83244c95be79eea2u64);
    let (x149, x150) = add_u64(x148, x145, 0x0u64);
    let (x151, x152) = add_u64(x146, x143, (((x150) as u8) as u64));
    let (x153, x154) = add_u64(x144, x141, (((x152) as u8) as u64));
    let (x155, x156) = add_u64(x133, x147, 0x0u64);
    let (x157, x158) = add_u64(x135, x149, (((x156) as u8) as u64));
    let (x159, x160) = add_u64(x137, x151, (((x158) as u8) as u64));
    let (x161, x162) = add_u64(x139, x153, (((x160) as u8) as u64));
    let (_, x163) = mul_u64(x155, 0xccd1c8aaee00bc4fu64);
    let (x166, x165) = mul_u64(x163, 0xffffffff00000000u64);
    let (x168, x167) = mul_u64(x163, 0xffffffffffffffffu64);
    let (x170, x169) = mul_u64(x163, 0xbce6faada7179e84u64);
    let (x172, x171) = mul_u64(x163, 0xf3b9cac2fc632551u64);
    let (x173, x174) = add_u64(x172, x169, 0x0u64);
    let (x175, x176) = add_u64(x170, x167, (((x174) as u8) as u64));
    let (x177, x178) = add_u64(x168, x165, (((x176) as u8) as u64));
    let (_, x180) = add_u64(x155, x171, 0x0u64);
    let (x181, x182) = add_u64(x157, x173, (((x180) as u8) as u64));
    let (x183, x184) = add_u64(x159, x175, (((x182) as u8) as u64));
    let (x185, x186) = add_u64(x161, x177, (((x184) as u8) as u64));
    let (x187, x188) = add_u64(
        (((((x162) as u8) as u64).wrapping_add((((x140) as u8) as u64)))
            .wrapping_add(((((x154) as u8) as u64).wrapping_add(x142)))),
        ((((x178) as u8) as u64).wrapping_add(x166)),
        (((x186) as u8) as u64),
    );
    let (x189, x190) = sub_u64(x181, 0xf3b9cac2fc632551u64, 0x0u64);
    let (x191, x192) = sub_u64(x183, 0xbce6faada7179e84u64, (((x190) as u8) as u64));
    let (x193, x194) = sub_u64(x185, 0xffffffffffffffffu64, (((x192) as u8) as u64));
    let (x195, x196) = sub_u64(x187, 0xffffffff00000000u64, (((x194) as u8) as u64));
    let (_, x198) = sub_u64((((x188) as u8) as u64), 0x0u64, (((x196) as u8) as u64));
    let x199 = cmovznz_u64(((x198) as u8), x189, x181);
    let x200 = cmovznz_u64(((x198) as u8), x191, x183);
    let x201 = cmovznz_u64(((x198) as u8), x193, x185);
    let x202 = cmovznz_u64(((x198) as u8), x195, x187);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    out1[0] = x199;
    out1[1] = x200;
    out1[2] = x201;
    out1[3] = x202;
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

///
pub(crate) fn fe_inv(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t0: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t1: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t2: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t3: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t4: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t5: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t6: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t7: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t8: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t9: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t10: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t11: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t12: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t13: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut t14: Montgomery_Domain_Field_Element = [0u64; 4];
    let mut xx: Montgomery_Domain_Field_Element = *arg1;
    t1 = fe_square(arg1);
    t5 = fe_square(&t1);
    t2 = fe_mul(arg1, &t5);
    t10 = fe_mul(arg1, &t2);
    t3 = fe_mul(&t5, &t2);
    out1 = fe_mul(&t10, &t3);
    t9 = fe_square(&t3);
    t4 = fe_mul(&t10, &out1);
    t0 = fe_mul(&t10, &t9);
    t13 = fe_mul(&t1, &t0);
    t8 = fe_mul(&t4, &t13);
    t4 = fe_mul(&t3, &t8);
    t7 = fe_mul(&t2, &t4);
    t2 = fe_mul(&t1, &t7);
    t6 = fe_mul(&t9, &t7);
    t3 = fe_mul(&t9, &t6);
    t1 = fe_mul(&t1, &t3);
    t12 = fe_mul(&t9, &t3);
    t5 = fe_mul(&t5, &t12);
    t11 = fe_mul(&t10, &t5);
    t0 = fe_mul(&t0, &t11);
    t9 = fe_mul(&t9, &t0);
    t10 = fe_mul(&t10, &t9);
    t4 = fe_mul(&t4, &t10);
    t13 = fe_mul(&t13, &t4);
    t14 = fe_pow2k(&t13, 8);
    t13 = fe_mul(&t13, &t14);
    t14 = fe_pow2k(&t13, 16);
    t14 = fe_mul(&t13, &t14);
    t14 = fe_pow2k(&t14, 48);
    t14 = fe_mul(&t13, &t14);
    t14 = fe_pow2k(&t14, 16);
    t14 = fe_mul(&t13, &t14);
    t14 = fe_pow2k(&t14, 16);
    t14 = fe_mul(&t13, &t14);
    t14 = fe_pow2k(&t14, 16);
    t13 = fe_mul(&t13, &t14);
    t13 = fe_pow2k(&t13, 6);
    t13 = fe_mul(&t8, &t13);
    t13 = fe_pow2k(&t13, 9);
    t12 = fe_mul(&t12, &t13);
    t12 = fe_pow2k(&t12, 8);
    t11 = fe_mul(&t11, &t12);
    t11 = fe_pow2k(&t11, 9);
    t10 = fe_mul(&t10, &t11);
    t10 = fe_pow2k(&t10, 8);
    t9 = fe_mul(&t9, &t10);
    t9 = fe_pow2k(&t9, 9);
    t8 = fe_mul(&t8, &t9);
    t8 = fe_pow2k(&t8, 8);
    t7 = fe_mul(&t7, &t8);
    t7 = fe_pow2k(&t7, 11);
    t6 = fe_mul(&t6, &t7);
    t6 = fe_pow2k(&t6, 9);
    t5 = fe_mul(&t5, &t6);
    t5 = fe_pow2k(&t5, 10);
    t4 = fe_mul(&t4, &t5);
    t4 = fe_pow2k(&t4, 8);
    t3 = fe_mul(&t3, &t4);
    t3 = fe_pow2k(&t3, 7);
    t2 = fe_mul(&t2, &t3);
    t2 = fe_pow2k(&t2, 10);
    t1 = fe_mul(&t1, &t2);
    t1 = fe_pow2k(&t1, 10);
    t0 = fe_mul(&t0, &t1);
    t0 = fe_pow2k(&t0, 6);
    out1 = fe_mul(&out1, &t0);
    fe_clear(&mut t0);
    fe_clear(&mut t1);
    fe_clear(&mut t2);
    fe_clear(&mut t3);
    fe_clear(&mut t4);
    fe_clear(&mut t5);
    fe_clear(&mut t6);
    fe_clear(&mut t7);
    fe_clear(&mut t8);
    fe_clear(&mut t9);
    fe_clear(&mut t10);
    fe_clear(&mut t11);
    fe_clear(&mut t12);
    fe_clear(&mut t13);
    fe_clear(&mut t14);
    fe_clear(&mut xx);
    return out1;
}

const TWO_192: Montgomery_Domain_Field_Element = [
    2482910415990817935,
    2879494685571067143,
    8732918506673730078,
    85565669603516024,
];
const TWO_384: Montgomery_Domain_Field_Element = [
    2127524300190691059,
    17014302137236182484,
    16604910261202196099,
    3621421107472562910,
];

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

fn fe_is_canonical(arg1: &[u8]) -> bool {
    let mut borrow: u64 = 0;
    let mut i: usize = 0;
    while i < 4 {
        let sub = sub_u64(
            if i == 0 {
                ELL[0].wrapping_sub(1)
            } else {
                ELL[i]
            },
            read_u64_be(&arg1[(3 - i) * 8..]),
            borrow,
        );
        borrow = sub.1;
        i += 1;
    }
    return borrow == 0;
}

fn fe_unchecked_set(arg1: &[u8]) -> Montgomery_Domain_Field_Element {
    let mut arg1_256 = [0u8; 32];
    let len = arg1.len();
    let mut i: usize = 0;
    while i < len {
        arg1_256[32 - len + i] = arg1[i];
        i += 1;
    }
    let mut tmp: Non_Montgomery_Domain_Field_Element = [0u64; 4];
    tmp[0] = read_u64_be(&arg1_256[24..]);
    tmp[1] = read_u64_be(&arg1_256[16..]);
    tmp[2] = read_u64_be(&arg1_256[8..]);
    tmp[3] = read_u64_be(&arg1_256[0..]);
    let out1 = fe_to_montgomery(&tmp);
    let mut tmp2 = tmp;
    let mut k: usize = 0;
    while k < 4 {
        tmp2[k] = 0;
        k += 1;
    }
    std::hint::black_box(&tmp2);
    return out1;
}

/// fe_from_bytes decodes a big-endian scalar, reducing modulo the curve order, and returns (value, did_reduce).
pub(crate) fn fe_from_bytes(arg1: &[u8]) -> (Montgomery_Domain_Field_Element, bool) {
    assert!(arg1.len() <= 64, "p256r1: invalid scalar input buffer");
    let mut is_canonical = false;
    let s_len = arg1.len();
    let out1: Montgomery_Domain_Field_Element;
    if s_len < 32 {
        out1 = fe_unchecked_set(arg1);
        is_canonical = true;
    } else {
        if s_len == 32 {
            is_canonical = fe_is_canonical(arg1);
        }
        let mut src_512 = [0u8; 64];
        let mut i: usize = 0;
        while i < s_len {
            src_512[64 - s_len + i] = arg1[i];
            i += 1;
        }
        let a = fe_unchecked_set(&src_512[40..]);
        let mut b = fe_unchecked_set(&src_512[16..40]);
        b = fe_mul(&b, &TWO_192);
        let mut acc = fe_add(&a, &b);
        if s_len >= 48 {
            let mut c = fe_unchecked_set(&src_512[..16]);
            c = fe_mul(&c, &TWO_384);
            acc = fe_add(&acc, &c);
            fe_clear(&mut c);
        }
        fe_clear(&mut b);
        let mut src2 = src_512;
        let mut k: usize = 0;
        while k < 64 {
            src2[k] = 0;
            k += 1;
        }
        std::hint::black_box(&src2);
        out1 = acc;
    }
    return (out1, !is_canonical);
}

/// fe_to_bytes encodes a scalar element in big-endian form.
pub(crate) fn fe_to_bytes(arg1: &Montgomery_Domain_Field_Element) -> [u8; 32] {
    let tmp = fe_from_montgomery(arg1);
    let mut out1 = [0u8; 32];
    write_u64_be(&mut out1[24..], tmp[0]);
    write_u64_be(&mut out1[16..], tmp[1]);
    write_u64_be(&mut out1[8..], tmp[2]);
    write_u64_be(&mut out1[0..], tmp[3]);
    let mut tmp2 = tmp;
    let mut i: usize = 0;
    while i < 4 {
        tmp2[i] = 0;
        i += 1;
    }
    std::hint::black_box(&tmp2);
    return out1;
}
