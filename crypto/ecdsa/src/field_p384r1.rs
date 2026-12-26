// Derived from fiat-crypto generated Go output (BSD-1-Clause).

pub(crate) type Montgomery_Domain_Field_Element = [u64; 6];
pub(crate) type Non_Montgomery_Domain_Field_Element = [u64; 6];

pub(crate) const ELL: [u64; 6] = [
    0xffffffff,
    0xffffffff00000000,
    0xfffffffffffffffe,
    0xffffffffffffffff,
    0xffffffffffffffff,
    0xffffffffffffffff,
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
    return [0u64; 6];
}

///
pub(crate) fn fe_mul(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    let x1 = arg1[1];
    let x2 = arg1[2];
    let x3 = arg1[3];
    let x4 = arg1[4];
    let x5 = arg1[5];
    let x6 = arg1[0];
    let (x8, x7) = mul_u64(x6, arg2[5]);
    let (x10, x9) = mul_u64(x6, arg2[4]);
    let (x12, x11) = mul_u64(x6, arg2[3]);
    let (x14, x13) = mul_u64(x6, arg2[2]);
    let (x16, x15) = mul_u64(x6, arg2[1]);
    let (x18, x17) = mul_u64(x6, arg2[0]);
    let (x19, x20) = add_u64(x18, x15, 0x0u64);
    let (x21, x22) = add_u64(x16, x13, (((x20) as u8) as u64));
    let (x23, x24) = add_u64(x14, x11, (((x22) as u8) as u64));
    let (x25, x26) = add_u64(x12, x9, (((x24) as u8) as u64));
    let (x27, x28) = add_u64(x10, x7, (((x26) as u8) as u64));
    let x29 = ((((x28) as u8) as u64).wrapping_add(x8));
    let (_, x30) = mul_u64(x17, 0x100000001u64);
    let (x33, x32) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x35, x34) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x37, x36) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x39, x38) = mul_u64(x30, 0xfffffffffffffffeu64);
    let (x41, x40) = mul_u64(x30, 0xffffffff00000000u64);
    let (x43, x42) = mul_u64(x30, 0xffffffffu64);
    let (x44, x45) = add_u64(x43, x40, 0x0u64);
    let (x46, x47) = add_u64(x41, x38, (((x45) as u8) as u64));
    let (x48, x49) = add_u64(x39, x36, (((x47) as u8) as u64));
    let (x50, x51) = add_u64(x37, x34, (((x49) as u8) as u64));
    let (x52, x53) = add_u64(x35, x32, (((x51) as u8) as u64));
    let x54 = ((((x53) as u8) as u64).wrapping_add(x33));
    let (_, x56) = add_u64(x17, x42, 0x0u64);
    let (x57, x58) = add_u64(x19, x44, (((x56) as u8) as u64));
    let (x59, x60) = add_u64(x21, x46, (((x58) as u8) as u64));
    let (x61, x62) = add_u64(x23, x48, (((x60) as u8) as u64));
    let (x63, x64) = add_u64(x25, x50, (((x62) as u8) as u64));
    let (x65, x66) = add_u64(x27, x52, (((x64) as u8) as u64));
    let (x67, x68) = add_u64(x29, x54, (((x66) as u8) as u64));
    let (x70, x69) = mul_u64(x1, arg2[5]);
    let (x72, x71) = mul_u64(x1, arg2[4]);
    let (x74, x73) = mul_u64(x1, arg2[3]);
    let (x76, x75) = mul_u64(x1, arg2[2]);
    let (x78, x77) = mul_u64(x1, arg2[1]);
    let (x80, x79) = mul_u64(x1, arg2[0]);
    let (x81, x82) = add_u64(x80, x77, 0x0u64);
    let (x83, x84) = add_u64(x78, x75, (((x82) as u8) as u64));
    let (x85, x86) = add_u64(x76, x73, (((x84) as u8) as u64));
    let (x87, x88) = add_u64(x74, x71, (((x86) as u8) as u64));
    let (x89, x90) = add_u64(x72, x69, (((x88) as u8) as u64));
    let x91 = ((((x90) as u8) as u64).wrapping_add(x70));
    let (x92, x93) = add_u64(x57, x79, 0x0u64);
    let (x94, x95) = add_u64(x59, x81, (((x93) as u8) as u64));
    let (x96, x97) = add_u64(x61, x83, (((x95) as u8) as u64));
    let (x98, x99) = add_u64(x63, x85, (((x97) as u8) as u64));
    let (x100, x101) = add_u64(x65, x87, (((x99) as u8) as u64));
    let (x102, x103) = add_u64(x67, x89, (((x101) as u8) as u64));
    let (x104, x105) = add_u64((((x68) as u8) as u64), x91, (((x103) as u8) as u64));
    let (_, x106) = mul_u64(x92, 0x100000001u64);
    let (x109, x108) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x111, x110) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x113, x112) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x115, x114) = mul_u64(x106, 0xfffffffffffffffeu64);
    let (x117, x116) = mul_u64(x106, 0xffffffff00000000u64);
    let (x119, x118) = mul_u64(x106, 0xffffffffu64);
    let (x120, x121) = add_u64(x119, x116, 0x0u64);
    let (x122, x123) = add_u64(x117, x114, (((x121) as u8) as u64));
    let (x124, x125) = add_u64(x115, x112, (((x123) as u8) as u64));
    let (x126, x127) = add_u64(x113, x110, (((x125) as u8) as u64));
    let (x128, x129) = add_u64(x111, x108, (((x127) as u8) as u64));
    let x130 = ((((x129) as u8) as u64).wrapping_add(x109));
    let (_, x132) = add_u64(x92, x118, 0x0u64);
    let (x133, x134) = add_u64(x94, x120, (((x132) as u8) as u64));
    let (x135, x136) = add_u64(x96, x122, (((x134) as u8) as u64));
    let (x137, x138) = add_u64(x98, x124, (((x136) as u8) as u64));
    let (x139, x140) = add_u64(x100, x126, (((x138) as u8) as u64));
    let (x141, x142) = add_u64(x102, x128, (((x140) as u8) as u64));
    let (x143, x144) = add_u64(x104, x130, (((x142) as u8) as u64));
    let x145 = ((((x144) as u8) as u64).wrapping_add((((x105) as u8) as u64)));
    let (x147, x146) = mul_u64(x2, arg2[5]);
    let (x149, x148) = mul_u64(x2, arg2[4]);
    let (x151, x150) = mul_u64(x2, arg2[3]);
    let (x153, x152) = mul_u64(x2, arg2[2]);
    let (x155, x154) = mul_u64(x2, arg2[1]);
    let (x157, x156) = mul_u64(x2, arg2[0]);
    let (x158, x159) = add_u64(x157, x154, 0x0u64);
    let (x160, x161) = add_u64(x155, x152, (((x159) as u8) as u64));
    let (x162, x163) = add_u64(x153, x150, (((x161) as u8) as u64));
    let (x164, x165) = add_u64(x151, x148, (((x163) as u8) as u64));
    let (x166, x167) = add_u64(x149, x146, (((x165) as u8) as u64));
    let x168 = ((((x167) as u8) as u64).wrapping_add(x147));
    let (x169, x170) = add_u64(x133, x156, 0x0u64);
    let (x171, x172) = add_u64(x135, x158, (((x170) as u8) as u64));
    let (x173, x174) = add_u64(x137, x160, (((x172) as u8) as u64));
    let (x175, x176) = add_u64(x139, x162, (((x174) as u8) as u64));
    let (x177, x178) = add_u64(x141, x164, (((x176) as u8) as u64));
    let (x179, x180) = add_u64(x143, x166, (((x178) as u8) as u64));
    let (x181, x182) = add_u64(x145, x168, (((x180) as u8) as u64));
    let (_, x183) = mul_u64(x169, 0x100000001u64);
    let (x186, x185) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x188, x187) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x190, x189) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x192, x191) = mul_u64(x183, 0xfffffffffffffffeu64);
    let (x194, x193) = mul_u64(x183, 0xffffffff00000000u64);
    let (x196, x195) = mul_u64(x183, 0xffffffffu64);
    let (x197, x198) = add_u64(x196, x193, 0x0u64);
    let (x199, x200) = add_u64(x194, x191, (((x198) as u8) as u64));
    let (x201, x202) = add_u64(x192, x189, (((x200) as u8) as u64));
    let (x203, x204) = add_u64(x190, x187, (((x202) as u8) as u64));
    let (x205, x206) = add_u64(x188, x185, (((x204) as u8) as u64));
    let x207 = ((((x206) as u8) as u64).wrapping_add(x186));
    let (_, x209) = add_u64(x169, x195, 0x0u64);
    let (x210, x211) = add_u64(x171, x197, (((x209) as u8) as u64));
    let (x212, x213) = add_u64(x173, x199, (((x211) as u8) as u64));
    let (x214, x215) = add_u64(x175, x201, (((x213) as u8) as u64));
    let (x216, x217) = add_u64(x177, x203, (((x215) as u8) as u64));
    let (x218, x219) = add_u64(x179, x205, (((x217) as u8) as u64));
    let (x220, x221) = add_u64(x181, x207, (((x219) as u8) as u64));
    let x222 = ((((x221) as u8) as u64).wrapping_add((((x182) as u8) as u64)));
    let (x224, x223) = mul_u64(x3, arg2[5]);
    let (x226, x225) = mul_u64(x3, arg2[4]);
    let (x228, x227) = mul_u64(x3, arg2[3]);
    let (x230, x229) = mul_u64(x3, arg2[2]);
    let (x232, x231) = mul_u64(x3, arg2[1]);
    let (x234, x233) = mul_u64(x3, arg2[0]);
    let (x235, x236) = add_u64(x234, x231, 0x0u64);
    let (x237, x238) = add_u64(x232, x229, (((x236) as u8) as u64));
    let (x239, x240) = add_u64(x230, x227, (((x238) as u8) as u64));
    let (x241, x242) = add_u64(x228, x225, (((x240) as u8) as u64));
    let (x243, x244) = add_u64(x226, x223, (((x242) as u8) as u64));
    let x245 = ((((x244) as u8) as u64).wrapping_add(x224));
    let (x246, x247) = add_u64(x210, x233, 0x0u64);
    let (x248, x249) = add_u64(x212, x235, (((x247) as u8) as u64));
    let (x250, x251) = add_u64(x214, x237, (((x249) as u8) as u64));
    let (x252, x253) = add_u64(x216, x239, (((x251) as u8) as u64));
    let (x254, x255) = add_u64(x218, x241, (((x253) as u8) as u64));
    let (x256, x257) = add_u64(x220, x243, (((x255) as u8) as u64));
    let (x258, x259) = add_u64(x222, x245, (((x257) as u8) as u64));
    let (_, x260) = mul_u64(x246, 0x100000001u64);
    let (x263, x262) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x265, x264) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x267, x266) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x269, x268) = mul_u64(x260, 0xfffffffffffffffeu64);
    let (x271, x270) = mul_u64(x260, 0xffffffff00000000u64);
    let (x273, x272) = mul_u64(x260, 0xffffffffu64);
    let (x274, x275) = add_u64(x273, x270, 0x0u64);
    let (x276, x277) = add_u64(x271, x268, (((x275) as u8) as u64));
    let (x278, x279) = add_u64(x269, x266, (((x277) as u8) as u64));
    let (x280, x281) = add_u64(x267, x264, (((x279) as u8) as u64));
    let (x282, x283) = add_u64(x265, x262, (((x281) as u8) as u64));
    let x284 = ((((x283) as u8) as u64).wrapping_add(x263));
    let (_, x286) = add_u64(x246, x272, 0x0u64);
    let (x287, x288) = add_u64(x248, x274, (((x286) as u8) as u64));
    let (x289, x290) = add_u64(x250, x276, (((x288) as u8) as u64));
    let (x291, x292) = add_u64(x252, x278, (((x290) as u8) as u64));
    let (x293, x294) = add_u64(x254, x280, (((x292) as u8) as u64));
    let (x295, x296) = add_u64(x256, x282, (((x294) as u8) as u64));
    let (x297, x298) = add_u64(x258, x284, (((x296) as u8) as u64));
    let x299 = ((((x298) as u8) as u64).wrapping_add((((x259) as u8) as u64)));
    let (x301, x300) = mul_u64(x4, arg2[5]);
    let (x303, x302) = mul_u64(x4, arg2[4]);
    let (x305, x304) = mul_u64(x4, arg2[3]);
    let (x307, x306) = mul_u64(x4, arg2[2]);
    let (x309, x308) = mul_u64(x4, arg2[1]);
    let (x311, x310) = mul_u64(x4, arg2[0]);
    let (x312, x313) = add_u64(x311, x308, 0x0u64);
    let (x314, x315) = add_u64(x309, x306, (((x313) as u8) as u64));
    let (x316, x317) = add_u64(x307, x304, (((x315) as u8) as u64));
    let (x318, x319) = add_u64(x305, x302, (((x317) as u8) as u64));
    let (x320, x321) = add_u64(x303, x300, (((x319) as u8) as u64));
    let x322 = ((((x321) as u8) as u64).wrapping_add(x301));
    let (x323, x324) = add_u64(x287, x310, 0x0u64);
    let (x325, x326) = add_u64(x289, x312, (((x324) as u8) as u64));
    let (x327, x328) = add_u64(x291, x314, (((x326) as u8) as u64));
    let (x329, x330) = add_u64(x293, x316, (((x328) as u8) as u64));
    let (x331, x332) = add_u64(x295, x318, (((x330) as u8) as u64));
    let (x333, x334) = add_u64(x297, x320, (((x332) as u8) as u64));
    let (x335, x336) = add_u64(x299, x322, (((x334) as u8) as u64));
    let (_, x337) = mul_u64(x323, 0x100000001u64);
    let (x340, x339) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x342, x341) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x344, x343) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x346, x345) = mul_u64(x337, 0xfffffffffffffffeu64);
    let (x348, x347) = mul_u64(x337, 0xffffffff00000000u64);
    let (x350, x349) = mul_u64(x337, 0xffffffffu64);
    let (x351, x352) = add_u64(x350, x347, 0x0u64);
    let (x353, x354) = add_u64(x348, x345, (((x352) as u8) as u64));
    let (x355, x356) = add_u64(x346, x343, (((x354) as u8) as u64));
    let (x357, x358) = add_u64(x344, x341, (((x356) as u8) as u64));
    let (x359, x360) = add_u64(x342, x339, (((x358) as u8) as u64));
    let x361 = ((((x360) as u8) as u64).wrapping_add(x340));
    let (_, x363) = add_u64(x323, x349, 0x0u64);
    let (x364, x365) = add_u64(x325, x351, (((x363) as u8) as u64));
    let (x366, x367) = add_u64(x327, x353, (((x365) as u8) as u64));
    let (x368, x369) = add_u64(x329, x355, (((x367) as u8) as u64));
    let (x370, x371) = add_u64(x331, x357, (((x369) as u8) as u64));
    let (x372, x373) = add_u64(x333, x359, (((x371) as u8) as u64));
    let (x374, x375) = add_u64(x335, x361, (((x373) as u8) as u64));
    let x376 = ((((x375) as u8) as u64).wrapping_add((((x336) as u8) as u64)));
    let (x378, x377) = mul_u64(x5, arg2[5]);
    let (x380, x379) = mul_u64(x5, arg2[4]);
    let (x382, x381) = mul_u64(x5, arg2[3]);
    let (x384, x383) = mul_u64(x5, arg2[2]);
    let (x386, x385) = mul_u64(x5, arg2[1]);
    let (x388, x387) = mul_u64(x5, arg2[0]);
    let (x389, x390) = add_u64(x388, x385, 0x0u64);
    let (x391, x392) = add_u64(x386, x383, (((x390) as u8) as u64));
    let (x393, x394) = add_u64(x384, x381, (((x392) as u8) as u64));
    let (x395, x396) = add_u64(x382, x379, (((x394) as u8) as u64));
    let (x397, x398) = add_u64(x380, x377, (((x396) as u8) as u64));
    let x399 = ((((x398) as u8) as u64).wrapping_add(x378));
    let (x400, x401) = add_u64(x364, x387, 0x0u64);
    let (x402, x403) = add_u64(x366, x389, (((x401) as u8) as u64));
    let (x404, x405) = add_u64(x368, x391, (((x403) as u8) as u64));
    let (x406, x407) = add_u64(x370, x393, (((x405) as u8) as u64));
    let (x408, x409) = add_u64(x372, x395, (((x407) as u8) as u64));
    let (x410, x411) = add_u64(x374, x397, (((x409) as u8) as u64));
    let (x412, x413) = add_u64(x376, x399, (((x411) as u8) as u64));
    let (_, x414) = mul_u64(x400, 0x100000001u64);
    let (x417, x416) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x419, x418) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x421, x420) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x423, x422) = mul_u64(x414, 0xfffffffffffffffeu64);
    let (x425, x424) = mul_u64(x414, 0xffffffff00000000u64);
    let (x427, x426) = mul_u64(x414, 0xffffffffu64);
    let (x428, x429) = add_u64(x427, x424, 0x0u64);
    let (x430, x431) = add_u64(x425, x422, (((x429) as u8) as u64));
    let (x432, x433) = add_u64(x423, x420, (((x431) as u8) as u64));
    let (x434, x435) = add_u64(x421, x418, (((x433) as u8) as u64));
    let (x436, x437) = add_u64(x419, x416, (((x435) as u8) as u64));
    let x438 = ((((x437) as u8) as u64).wrapping_add(x417));
    let (_, x440) = add_u64(x400, x426, 0x0u64);
    let (x441, x442) = add_u64(x402, x428, (((x440) as u8) as u64));
    let (x443, x444) = add_u64(x404, x430, (((x442) as u8) as u64));
    let (x445, x446) = add_u64(x406, x432, (((x444) as u8) as u64));
    let (x447, x448) = add_u64(x408, x434, (((x446) as u8) as u64));
    let (x449, x450) = add_u64(x410, x436, (((x448) as u8) as u64));
    let (x451, x452) = add_u64(x412, x438, (((x450) as u8) as u64));
    let x453 = ((((x452) as u8) as u64).wrapping_add((((x413) as u8) as u64)));
    let (x454, x455) = sub_u64(x441, 0xffffffffu64, 0x0u64);
    let (x456, x457) = sub_u64(x443, 0xffffffff00000000u64, (((x455) as u8) as u64));
    let (x458, x459) = sub_u64(x445, 0xfffffffffffffffeu64, (((x457) as u8) as u64));
    let (x460, x461) = sub_u64(x447, 0xffffffffffffffffu64, (((x459) as u8) as u64));
    let (x462, x463) = sub_u64(x449, 0xffffffffffffffffu64, (((x461) as u8) as u64));
    let (x464, x465) = sub_u64(x451, 0xffffffffffffffffu64, (((x463) as u8) as u64));
    let (_, x467) = sub_u64(x453, 0x0u64, (((x465) as u8) as u64));
    let x468 = cmovznz_u64(((x467) as u8), x454, x441);
    let x469 = cmovznz_u64(((x467) as u8), x456, x443);
    let x470 = cmovznz_u64(((x467) as u8), x458, x445);
    let x471 = cmovznz_u64(((x467) as u8), x460, x447);
    let x472 = cmovznz_u64(((x467) as u8), x462, x449);
    let x473 = cmovznz_u64(((x467) as u8), x464, x451);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    out1[0] = x468;
    out1[1] = x469;
    out1[2] = x470;
    out1[3] = x471;
    out1[4] = x472;
    out1[5] = x473;
    return out1;
}

///
pub(crate) fn fe_square(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let x1 = arg1[1];
    let x2 = arg1[2];
    let x3 = arg1[3];
    let x4 = arg1[4];
    let x5 = arg1[5];
    let x6 = arg1[0];
    let (x8, x7) = mul_u64(x6, arg1[5]);
    let (x10, x9) = mul_u64(x6, arg1[4]);
    let (x12, x11) = mul_u64(x6, arg1[3]);
    let (x14, x13) = mul_u64(x6, arg1[2]);
    let (x16, x15) = mul_u64(x6, arg1[1]);
    let (x18, x17) = mul_u64(x6, arg1[0]);
    let (x19, x20) = add_u64(x18, x15, 0x0u64);
    let (x21, x22) = add_u64(x16, x13, (((x20) as u8) as u64));
    let (x23, x24) = add_u64(x14, x11, (((x22) as u8) as u64));
    let (x25, x26) = add_u64(x12, x9, (((x24) as u8) as u64));
    let (x27, x28) = add_u64(x10, x7, (((x26) as u8) as u64));
    let x29 = ((((x28) as u8) as u64).wrapping_add(x8));
    let (_, x30) = mul_u64(x17, 0x100000001u64);
    let (x33, x32) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x35, x34) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x37, x36) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x39, x38) = mul_u64(x30, 0xfffffffffffffffeu64);
    let (x41, x40) = mul_u64(x30, 0xffffffff00000000u64);
    let (x43, x42) = mul_u64(x30, 0xffffffffu64);
    let (x44, x45) = add_u64(x43, x40, 0x0u64);
    let (x46, x47) = add_u64(x41, x38, (((x45) as u8) as u64));
    let (x48, x49) = add_u64(x39, x36, (((x47) as u8) as u64));
    let (x50, x51) = add_u64(x37, x34, (((x49) as u8) as u64));
    let (x52, x53) = add_u64(x35, x32, (((x51) as u8) as u64));
    let x54 = ((((x53) as u8) as u64).wrapping_add(x33));
    let (_, x56) = add_u64(x17, x42, 0x0u64);
    let (x57, x58) = add_u64(x19, x44, (((x56) as u8) as u64));
    let (x59, x60) = add_u64(x21, x46, (((x58) as u8) as u64));
    let (x61, x62) = add_u64(x23, x48, (((x60) as u8) as u64));
    let (x63, x64) = add_u64(x25, x50, (((x62) as u8) as u64));
    let (x65, x66) = add_u64(x27, x52, (((x64) as u8) as u64));
    let (x67, x68) = add_u64(x29, x54, (((x66) as u8) as u64));
    let (x70, x69) = mul_u64(x1, arg1[5]);
    let (x72, x71) = mul_u64(x1, arg1[4]);
    let (x74, x73) = mul_u64(x1, arg1[3]);
    let (x76, x75) = mul_u64(x1, arg1[2]);
    let (x78, x77) = mul_u64(x1, arg1[1]);
    let (x80, x79) = mul_u64(x1, arg1[0]);
    let (x81, x82) = add_u64(x80, x77, 0x0u64);
    let (x83, x84) = add_u64(x78, x75, (((x82) as u8) as u64));
    let (x85, x86) = add_u64(x76, x73, (((x84) as u8) as u64));
    let (x87, x88) = add_u64(x74, x71, (((x86) as u8) as u64));
    let (x89, x90) = add_u64(x72, x69, (((x88) as u8) as u64));
    let x91 = ((((x90) as u8) as u64).wrapping_add(x70));
    let (x92, x93) = add_u64(x57, x79, 0x0u64);
    let (x94, x95) = add_u64(x59, x81, (((x93) as u8) as u64));
    let (x96, x97) = add_u64(x61, x83, (((x95) as u8) as u64));
    let (x98, x99) = add_u64(x63, x85, (((x97) as u8) as u64));
    let (x100, x101) = add_u64(x65, x87, (((x99) as u8) as u64));
    let (x102, x103) = add_u64(x67, x89, (((x101) as u8) as u64));
    let (x104, x105) = add_u64((((x68) as u8) as u64), x91, (((x103) as u8) as u64));
    let (_, x106) = mul_u64(x92, 0x100000001u64);
    let (x109, x108) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x111, x110) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x113, x112) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x115, x114) = mul_u64(x106, 0xfffffffffffffffeu64);
    let (x117, x116) = mul_u64(x106, 0xffffffff00000000u64);
    let (x119, x118) = mul_u64(x106, 0xffffffffu64);
    let (x120, x121) = add_u64(x119, x116, 0x0u64);
    let (x122, x123) = add_u64(x117, x114, (((x121) as u8) as u64));
    let (x124, x125) = add_u64(x115, x112, (((x123) as u8) as u64));
    let (x126, x127) = add_u64(x113, x110, (((x125) as u8) as u64));
    let (x128, x129) = add_u64(x111, x108, (((x127) as u8) as u64));
    let x130 = ((((x129) as u8) as u64).wrapping_add(x109));
    let (_, x132) = add_u64(x92, x118, 0x0u64);
    let (x133, x134) = add_u64(x94, x120, (((x132) as u8) as u64));
    let (x135, x136) = add_u64(x96, x122, (((x134) as u8) as u64));
    let (x137, x138) = add_u64(x98, x124, (((x136) as u8) as u64));
    let (x139, x140) = add_u64(x100, x126, (((x138) as u8) as u64));
    let (x141, x142) = add_u64(x102, x128, (((x140) as u8) as u64));
    let (x143, x144) = add_u64(x104, x130, (((x142) as u8) as u64));
    let x145 = ((((x144) as u8) as u64).wrapping_add((((x105) as u8) as u64)));
    let (x147, x146) = mul_u64(x2, arg1[5]);
    let (x149, x148) = mul_u64(x2, arg1[4]);
    let (x151, x150) = mul_u64(x2, arg1[3]);
    let (x153, x152) = mul_u64(x2, arg1[2]);
    let (x155, x154) = mul_u64(x2, arg1[1]);
    let (x157, x156) = mul_u64(x2, arg1[0]);
    let (x158, x159) = add_u64(x157, x154, 0x0u64);
    let (x160, x161) = add_u64(x155, x152, (((x159) as u8) as u64));
    let (x162, x163) = add_u64(x153, x150, (((x161) as u8) as u64));
    let (x164, x165) = add_u64(x151, x148, (((x163) as u8) as u64));
    let (x166, x167) = add_u64(x149, x146, (((x165) as u8) as u64));
    let x168 = ((((x167) as u8) as u64).wrapping_add(x147));
    let (x169, x170) = add_u64(x133, x156, 0x0u64);
    let (x171, x172) = add_u64(x135, x158, (((x170) as u8) as u64));
    let (x173, x174) = add_u64(x137, x160, (((x172) as u8) as u64));
    let (x175, x176) = add_u64(x139, x162, (((x174) as u8) as u64));
    let (x177, x178) = add_u64(x141, x164, (((x176) as u8) as u64));
    let (x179, x180) = add_u64(x143, x166, (((x178) as u8) as u64));
    let (x181, x182) = add_u64(x145, x168, (((x180) as u8) as u64));
    let (_, x183) = mul_u64(x169, 0x100000001u64);
    let (x186, x185) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x188, x187) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x190, x189) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x192, x191) = mul_u64(x183, 0xfffffffffffffffeu64);
    let (x194, x193) = mul_u64(x183, 0xffffffff00000000u64);
    let (x196, x195) = mul_u64(x183, 0xffffffffu64);
    let (x197, x198) = add_u64(x196, x193, 0x0u64);
    let (x199, x200) = add_u64(x194, x191, (((x198) as u8) as u64));
    let (x201, x202) = add_u64(x192, x189, (((x200) as u8) as u64));
    let (x203, x204) = add_u64(x190, x187, (((x202) as u8) as u64));
    let (x205, x206) = add_u64(x188, x185, (((x204) as u8) as u64));
    let x207 = ((((x206) as u8) as u64).wrapping_add(x186));
    let (_, x209) = add_u64(x169, x195, 0x0u64);
    let (x210, x211) = add_u64(x171, x197, (((x209) as u8) as u64));
    let (x212, x213) = add_u64(x173, x199, (((x211) as u8) as u64));
    let (x214, x215) = add_u64(x175, x201, (((x213) as u8) as u64));
    let (x216, x217) = add_u64(x177, x203, (((x215) as u8) as u64));
    let (x218, x219) = add_u64(x179, x205, (((x217) as u8) as u64));
    let (x220, x221) = add_u64(x181, x207, (((x219) as u8) as u64));
    let x222 = ((((x221) as u8) as u64).wrapping_add((((x182) as u8) as u64)));
    let (x224, x223) = mul_u64(x3, arg1[5]);
    let (x226, x225) = mul_u64(x3, arg1[4]);
    let (x228, x227) = mul_u64(x3, arg1[3]);
    let (x230, x229) = mul_u64(x3, arg1[2]);
    let (x232, x231) = mul_u64(x3, arg1[1]);
    let (x234, x233) = mul_u64(x3, arg1[0]);
    let (x235, x236) = add_u64(x234, x231, 0x0u64);
    let (x237, x238) = add_u64(x232, x229, (((x236) as u8) as u64));
    let (x239, x240) = add_u64(x230, x227, (((x238) as u8) as u64));
    let (x241, x242) = add_u64(x228, x225, (((x240) as u8) as u64));
    let (x243, x244) = add_u64(x226, x223, (((x242) as u8) as u64));
    let x245 = ((((x244) as u8) as u64).wrapping_add(x224));
    let (x246, x247) = add_u64(x210, x233, 0x0u64);
    let (x248, x249) = add_u64(x212, x235, (((x247) as u8) as u64));
    let (x250, x251) = add_u64(x214, x237, (((x249) as u8) as u64));
    let (x252, x253) = add_u64(x216, x239, (((x251) as u8) as u64));
    let (x254, x255) = add_u64(x218, x241, (((x253) as u8) as u64));
    let (x256, x257) = add_u64(x220, x243, (((x255) as u8) as u64));
    let (x258, x259) = add_u64(x222, x245, (((x257) as u8) as u64));
    let (_, x260) = mul_u64(x246, 0x100000001u64);
    let (x263, x262) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x265, x264) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x267, x266) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x269, x268) = mul_u64(x260, 0xfffffffffffffffeu64);
    let (x271, x270) = mul_u64(x260, 0xffffffff00000000u64);
    let (x273, x272) = mul_u64(x260, 0xffffffffu64);
    let (x274, x275) = add_u64(x273, x270, 0x0u64);
    let (x276, x277) = add_u64(x271, x268, (((x275) as u8) as u64));
    let (x278, x279) = add_u64(x269, x266, (((x277) as u8) as u64));
    let (x280, x281) = add_u64(x267, x264, (((x279) as u8) as u64));
    let (x282, x283) = add_u64(x265, x262, (((x281) as u8) as u64));
    let x284 = ((((x283) as u8) as u64).wrapping_add(x263));
    let (_, x286) = add_u64(x246, x272, 0x0u64);
    let (x287, x288) = add_u64(x248, x274, (((x286) as u8) as u64));
    let (x289, x290) = add_u64(x250, x276, (((x288) as u8) as u64));
    let (x291, x292) = add_u64(x252, x278, (((x290) as u8) as u64));
    let (x293, x294) = add_u64(x254, x280, (((x292) as u8) as u64));
    let (x295, x296) = add_u64(x256, x282, (((x294) as u8) as u64));
    let (x297, x298) = add_u64(x258, x284, (((x296) as u8) as u64));
    let x299 = ((((x298) as u8) as u64).wrapping_add((((x259) as u8) as u64)));
    let (x301, x300) = mul_u64(x4, arg1[5]);
    let (x303, x302) = mul_u64(x4, arg1[4]);
    let (x305, x304) = mul_u64(x4, arg1[3]);
    let (x307, x306) = mul_u64(x4, arg1[2]);
    let (x309, x308) = mul_u64(x4, arg1[1]);
    let (x311, x310) = mul_u64(x4, arg1[0]);
    let (x312, x313) = add_u64(x311, x308, 0x0u64);
    let (x314, x315) = add_u64(x309, x306, (((x313) as u8) as u64));
    let (x316, x317) = add_u64(x307, x304, (((x315) as u8) as u64));
    let (x318, x319) = add_u64(x305, x302, (((x317) as u8) as u64));
    let (x320, x321) = add_u64(x303, x300, (((x319) as u8) as u64));
    let x322 = ((((x321) as u8) as u64).wrapping_add(x301));
    let (x323, x324) = add_u64(x287, x310, 0x0u64);
    let (x325, x326) = add_u64(x289, x312, (((x324) as u8) as u64));
    let (x327, x328) = add_u64(x291, x314, (((x326) as u8) as u64));
    let (x329, x330) = add_u64(x293, x316, (((x328) as u8) as u64));
    let (x331, x332) = add_u64(x295, x318, (((x330) as u8) as u64));
    let (x333, x334) = add_u64(x297, x320, (((x332) as u8) as u64));
    let (x335, x336) = add_u64(x299, x322, (((x334) as u8) as u64));
    let (_, x337) = mul_u64(x323, 0x100000001u64);
    let (x340, x339) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x342, x341) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x344, x343) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x346, x345) = mul_u64(x337, 0xfffffffffffffffeu64);
    let (x348, x347) = mul_u64(x337, 0xffffffff00000000u64);
    let (x350, x349) = mul_u64(x337, 0xffffffffu64);
    let (x351, x352) = add_u64(x350, x347, 0x0u64);
    let (x353, x354) = add_u64(x348, x345, (((x352) as u8) as u64));
    let (x355, x356) = add_u64(x346, x343, (((x354) as u8) as u64));
    let (x357, x358) = add_u64(x344, x341, (((x356) as u8) as u64));
    let (x359, x360) = add_u64(x342, x339, (((x358) as u8) as u64));
    let x361 = ((((x360) as u8) as u64).wrapping_add(x340));
    let (_, x363) = add_u64(x323, x349, 0x0u64);
    let (x364, x365) = add_u64(x325, x351, (((x363) as u8) as u64));
    let (x366, x367) = add_u64(x327, x353, (((x365) as u8) as u64));
    let (x368, x369) = add_u64(x329, x355, (((x367) as u8) as u64));
    let (x370, x371) = add_u64(x331, x357, (((x369) as u8) as u64));
    let (x372, x373) = add_u64(x333, x359, (((x371) as u8) as u64));
    let (x374, x375) = add_u64(x335, x361, (((x373) as u8) as u64));
    let x376 = ((((x375) as u8) as u64).wrapping_add((((x336) as u8) as u64)));
    let (x378, x377) = mul_u64(x5, arg1[5]);
    let (x380, x379) = mul_u64(x5, arg1[4]);
    let (x382, x381) = mul_u64(x5, arg1[3]);
    let (x384, x383) = mul_u64(x5, arg1[2]);
    let (x386, x385) = mul_u64(x5, arg1[1]);
    let (x388, x387) = mul_u64(x5, arg1[0]);
    let (x389, x390) = add_u64(x388, x385, 0x0u64);
    let (x391, x392) = add_u64(x386, x383, (((x390) as u8) as u64));
    let (x393, x394) = add_u64(x384, x381, (((x392) as u8) as u64));
    let (x395, x396) = add_u64(x382, x379, (((x394) as u8) as u64));
    let (x397, x398) = add_u64(x380, x377, (((x396) as u8) as u64));
    let x399 = ((((x398) as u8) as u64).wrapping_add(x378));
    let (x400, x401) = add_u64(x364, x387, 0x0u64);
    let (x402, x403) = add_u64(x366, x389, (((x401) as u8) as u64));
    let (x404, x405) = add_u64(x368, x391, (((x403) as u8) as u64));
    let (x406, x407) = add_u64(x370, x393, (((x405) as u8) as u64));
    let (x408, x409) = add_u64(x372, x395, (((x407) as u8) as u64));
    let (x410, x411) = add_u64(x374, x397, (((x409) as u8) as u64));
    let (x412, x413) = add_u64(x376, x399, (((x411) as u8) as u64));
    let (_, x414) = mul_u64(x400, 0x100000001u64);
    let (x417, x416) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x419, x418) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x421, x420) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x423, x422) = mul_u64(x414, 0xfffffffffffffffeu64);
    let (x425, x424) = mul_u64(x414, 0xffffffff00000000u64);
    let (x427, x426) = mul_u64(x414, 0xffffffffu64);
    let (x428, x429) = add_u64(x427, x424, 0x0u64);
    let (x430, x431) = add_u64(x425, x422, (((x429) as u8) as u64));
    let (x432, x433) = add_u64(x423, x420, (((x431) as u8) as u64));
    let (x434, x435) = add_u64(x421, x418, (((x433) as u8) as u64));
    let (x436, x437) = add_u64(x419, x416, (((x435) as u8) as u64));
    let x438 = ((((x437) as u8) as u64).wrapping_add(x417));
    let (_, x440) = add_u64(x400, x426, 0x0u64);
    let (x441, x442) = add_u64(x402, x428, (((x440) as u8) as u64));
    let (x443, x444) = add_u64(x404, x430, (((x442) as u8) as u64));
    let (x445, x446) = add_u64(x406, x432, (((x444) as u8) as u64));
    let (x447, x448) = add_u64(x408, x434, (((x446) as u8) as u64));
    let (x449, x450) = add_u64(x410, x436, (((x448) as u8) as u64));
    let (x451, x452) = add_u64(x412, x438, (((x450) as u8) as u64));
    let x453 = ((((x452) as u8) as u64).wrapping_add((((x413) as u8) as u64)));
    let (x454, x455) = sub_u64(x441, 0xffffffffu64, 0x0u64);
    let (x456, x457) = sub_u64(x443, 0xffffffff00000000u64, (((x455) as u8) as u64));
    let (x458, x459) = sub_u64(x445, 0xfffffffffffffffeu64, (((x457) as u8) as u64));
    let (x460, x461) = sub_u64(x447, 0xffffffffffffffffu64, (((x459) as u8) as u64));
    let (x462, x463) = sub_u64(x449, 0xffffffffffffffffu64, (((x461) as u8) as u64));
    let (x464, x465) = sub_u64(x451, 0xffffffffffffffffu64, (((x463) as u8) as u64));
    let (_, x467) = sub_u64(x453, 0x0u64, (((x465) as u8) as u64));
    let x468 = cmovznz_u64(((x467) as u8), x454, x441);
    let x469 = cmovznz_u64(((x467) as u8), x456, x443);
    let x470 = cmovznz_u64(((x467) as u8), x458, x445);
    let x471 = cmovznz_u64(((x467) as u8), x460, x447);
    let x472 = cmovznz_u64(((x467) as u8), x462, x449);
    let x473 = cmovznz_u64(((x467) as u8), x464, x451);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    out1[0] = x468;
    out1[1] = x469;
    out1[2] = x470;
    out1[3] = x471;
    out1[4] = x472;
    out1[5] = x473;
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
    let (x9, x10) = add_u64(arg1[4], arg2[4], (((x8) as u8) as u64));
    let (x11, x12) = add_u64(arg1[5], arg2[5], (((x10) as u8) as u64));
    let (x13, x14) = sub_u64(x1, 0xffffffffu64, 0x0u64);
    let (x15, x16) = sub_u64(x3, 0xffffffff00000000u64, (((x14) as u8) as u64));
    let (x17, x18) = sub_u64(x5, 0xfffffffffffffffeu64, (((x16) as u8) as u64));
    let (x19, x20) = sub_u64(x7, 0xffffffffffffffffu64, (((x18) as u8) as u64));
    let (x21, x22) = sub_u64(x9, 0xffffffffffffffffu64, (((x20) as u8) as u64));
    let (x23, x24) = sub_u64(x11, 0xffffffffffffffffu64, (((x22) as u8) as u64));
    let (_, x26) = sub_u64((((x12) as u8) as u64), 0x0u64, (((x24) as u8) as u64));
    let x27 = cmovznz_u64(((x26) as u8), x13, x1);
    let x28 = cmovznz_u64(((x26) as u8), x15, x3);
    let x29 = cmovznz_u64(((x26) as u8), x17, x5);
    let x30 = cmovznz_u64(((x26) as u8), x19, x7);
    let x31 = cmovznz_u64(((x26) as u8), x21, x9);
    let x32 = cmovznz_u64(((x26) as u8), x23, x11);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    out1[0] = x27;
    out1[1] = x28;
    out1[2] = x29;
    out1[3] = x30;
    out1[4] = x31;
    out1[5] = x32;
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
    let (x9, x10) = sub_u64(arg1[4], arg2[4], (((x8) as u8) as u64));
    let (x11, x12) = sub_u64(arg1[5], arg2[5], (((x10) as u8) as u64));
    let x13 = cmovznz_u64(((x12) as u8), 0x0u64, 0xffffffffffffffffu64);
    let (x14, x15) = add_u64(x1, (x13 & 0xffffffffu64), 0x0u64);
    let (x16, x17) = add_u64(x3, (x13 & 0xffffffff00000000u64), (((x15) as u8) as u64));
    let (x18, x19) = add_u64(x5, (x13 & 0xfffffffffffffffeu64), (((x17) as u8) as u64));
    let (x20, x21) = add_u64(x7, x13, (((x19) as u8) as u64));
    let (x22, x23) = add_u64(x9, x13, (((x21) as u8) as u64));
    let (x24, _) = add_u64(x11, x13, (((x23) as u8) as u64));
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    out1[0] = x14;
    out1[1] = x16;
    out1[2] = x18;
    out1[3] = x20;
    out1[4] = x22;
    out1[5] = x24;
    return out1;
}

///
pub(crate) fn fe_opp(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let (x1, x2) = sub_u64(0x0u64, arg1[0], 0x0u64);
    let (x3, x4) = sub_u64(0x0u64, arg1[1], (((x2) as u8) as u64));
    let (x5, x6) = sub_u64(0x0u64, arg1[2], (((x4) as u8) as u64));
    let (x7, x8) = sub_u64(0x0u64, arg1[3], (((x6) as u8) as u64));
    let (x9, x10) = sub_u64(0x0u64, arg1[4], (((x8) as u8) as u64));
    let (x11, x12) = sub_u64(0x0u64, arg1[5], (((x10) as u8) as u64));
    let x13 = cmovznz_u64(((x12) as u8), 0x0u64, 0xffffffffffffffffu64);
    let (x14, x15) = add_u64(x1, (x13 & 0xffffffffu64), 0x0u64);
    let (x16, x17) = add_u64(x3, (x13 & 0xffffffff00000000u64), (((x15) as u8) as u64));
    let (x18, x19) = add_u64(x5, (x13 & 0xfffffffffffffffeu64), (((x17) as u8) as u64));
    let (x20, x21) = add_u64(x7, x13, (((x19) as u8) as u64));
    let (x22, x23) = add_u64(x9, x13, (((x21) as u8) as u64));
    let (x24, _) = add_u64(x11, x13, (((x23) as u8) as u64));
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    out1[0] = x14;
    out1[1] = x16;
    out1[2] = x18;
    out1[3] = x20;
    out1[4] = x22;
    out1[5] = x24;
    return out1;
}

///
pub(crate) fn fe_one() -> Montgomery_Domain_Field_Element {
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    out1[0] = 0xffffffff00000001u64;
    out1[1] = 0xffffffffu64;
    out1[2] = 0x1u64;
    out1[3] = 0x0u64;
    out1[4] = 0x0u64;
    out1[5] = 0x0u64;
    return out1;
}

///
pub(crate) fn fe_non_zero(arg1: &Montgomery_Domain_Field_Element) -> u64 {
    return (arg1[0] | (arg1[1] | (arg1[2] | (arg1[3] | (arg1[4] | arg1[5])))));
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
    let x5 = cmovznz_u64(((arg2) as u8), out1[4], arg1[4]);
    let x6 = cmovznz_u64(((arg2) as u8), out1[5], arg1[5]);
    out1[0] = x1;
    out1[1] = x2;
    out1[2] = x3;
    out1[3] = x4;
    out1[4] = x5;
    out1[5] = x6;
    return;
}

///
pub(crate) fn fe_from_montgomery(
    arg1: &Montgomery_Domain_Field_Element,
) -> Non_Montgomery_Domain_Field_Element {
    let x1 = arg1[0];
    let (_, x2) = mul_u64(x1, 0x100000001u64);
    let (x5, x4) = mul_u64(x2, 0xffffffffffffffffu64);
    let (x7, x6) = mul_u64(x2, 0xffffffffffffffffu64);
    let (x9, x8) = mul_u64(x2, 0xffffffffffffffffu64);
    let (x11, x10) = mul_u64(x2, 0xfffffffffffffffeu64);
    let (x13, x12) = mul_u64(x2, 0xffffffff00000000u64);
    let (x15, x14) = mul_u64(x2, 0xffffffffu64);
    let (x16, x17) = add_u64(x15, x12, 0x0u64);
    let (x18, x19) = add_u64(x13, x10, (((x17) as u8) as u64));
    let (x20, x21) = add_u64(x11, x8, (((x19) as u8) as u64));
    let (x22, x23) = add_u64(x9, x6, (((x21) as u8) as u64));
    let (x24, x25) = add_u64(x7, x4, (((x23) as u8) as u64));
    let (_, x27) = add_u64(x1, x14, 0x0u64);
    let (x28, x29) = add_u64(0x0u64, x16, (((x27) as u8) as u64));
    let (x30, x31) = add_u64(0x0u64, x18, (((x29) as u8) as u64));
    let (x32, x33) = add_u64(0x0u64, x20, (((x31) as u8) as u64));
    let (x34, x35) = add_u64(0x0u64, x22, (((x33) as u8) as u64));
    let (x36, x37) = add_u64(0x0u64, x24, (((x35) as u8) as u64));
    let (x38, x39) = add_u64(
        0x0u64,
        ((((x25) as u8) as u64).wrapping_add(x5)),
        (((x37) as u8) as u64),
    );
    let (x40, x41) = add_u64(x28, arg1[1], 0x0u64);
    let (x42, x43) = add_u64(x30, 0x0u64, (((x41) as u8) as u64));
    let (x44, x45) = add_u64(x32, 0x0u64, (((x43) as u8) as u64));
    let (x46, x47) = add_u64(x34, 0x0u64, (((x45) as u8) as u64));
    let (x48, x49) = add_u64(x36, 0x0u64, (((x47) as u8) as u64));
    let (x50, x51) = add_u64(x38, 0x0u64, (((x49) as u8) as u64));
    let (_, x52) = mul_u64(x40, 0x100000001u64);
    let (x55, x54) = mul_u64(x52, 0xffffffffffffffffu64);
    let (x57, x56) = mul_u64(x52, 0xffffffffffffffffu64);
    let (x59, x58) = mul_u64(x52, 0xffffffffffffffffu64);
    let (x61, x60) = mul_u64(x52, 0xfffffffffffffffeu64);
    let (x63, x62) = mul_u64(x52, 0xffffffff00000000u64);
    let (x65, x64) = mul_u64(x52, 0xffffffffu64);
    let (x66, x67) = add_u64(x65, x62, 0x0u64);
    let (x68, x69) = add_u64(x63, x60, (((x67) as u8) as u64));
    let (x70, x71) = add_u64(x61, x58, (((x69) as u8) as u64));
    let (x72, x73) = add_u64(x59, x56, (((x71) as u8) as u64));
    let (x74, x75) = add_u64(x57, x54, (((x73) as u8) as u64));
    let (_, x77) = add_u64(x40, x64, 0x0u64);
    let (x78, x79) = add_u64(x42, x66, (((x77) as u8) as u64));
    let (x80, x81) = add_u64(x44, x68, (((x79) as u8) as u64));
    let (x82, x83) = add_u64(x46, x70, (((x81) as u8) as u64));
    let (x84, x85) = add_u64(x48, x72, (((x83) as u8) as u64));
    let (x86, x87) = add_u64(x50, x74, (((x85) as u8) as u64));
    let (x88, x89) = add_u64(
        ((((x51) as u8) as u64).wrapping_add((((x39) as u8) as u64))),
        ((((x75) as u8) as u64).wrapping_add(x55)),
        (((x87) as u8) as u64),
    );
    let (x90, x91) = add_u64(x78, arg1[2], 0x0u64);
    let (x92, x93) = add_u64(x80, 0x0u64, (((x91) as u8) as u64));
    let (x94, x95) = add_u64(x82, 0x0u64, (((x93) as u8) as u64));
    let (x96, x97) = add_u64(x84, 0x0u64, (((x95) as u8) as u64));
    let (x98, x99) = add_u64(x86, 0x0u64, (((x97) as u8) as u64));
    let (x100, x101) = add_u64(x88, 0x0u64, (((x99) as u8) as u64));
    let (_, x102) = mul_u64(x90, 0x100000001u64);
    let (x105, x104) = mul_u64(x102, 0xffffffffffffffffu64);
    let (x107, x106) = mul_u64(x102, 0xffffffffffffffffu64);
    let (x109, x108) = mul_u64(x102, 0xffffffffffffffffu64);
    let (x111, x110) = mul_u64(x102, 0xfffffffffffffffeu64);
    let (x113, x112) = mul_u64(x102, 0xffffffff00000000u64);
    let (x115, x114) = mul_u64(x102, 0xffffffffu64);
    let (x116, x117) = add_u64(x115, x112, 0x0u64);
    let (x118, x119) = add_u64(x113, x110, (((x117) as u8) as u64));
    let (x120, x121) = add_u64(x111, x108, (((x119) as u8) as u64));
    let (x122, x123) = add_u64(x109, x106, (((x121) as u8) as u64));
    let (x124, x125) = add_u64(x107, x104, (((x123) as u8) as u64));
    let (_, x127) = add_u64(x90, x114, 0x0u64);
    let (x128, x129) = add_u64(x92, x116, (((x127) as u8) as u64));
    let (x130, x131) = add_u64(x94, x118, (((x129) as u8) as u64));
    let (x132, x133) = add_u64(x96, x120, (((x131) as u8) as u64));
    let (x134, x135) = add_u64(x98, x122, (((x133) as u8) as u64));
    let (x136, x137) = add_u64(x100, x124, (((x135) as u8) as u64));
    let (x138, x139) = add_u64(
        ((((x101) as u8) as u64).wrapping_add((((x89) as u8) as u64))),
        ((((x125) as u8) as u64).wrapping_add(x105)),
        (((x137) as u8) as u64),
    );
    let (x140, x141) = add_u64(x128, arg1[3], 0x0u64);
    let (x142, x143) = add_u64(x130, 0x0u64, (((x141) as u8) as u64));
    let (x144, x145) = add_u64(x132, 0x0u64, (((x143) as u8) as u64));
    let (x146, x147) = add_u64(x134, 0x0u64, (((x145) as u8) as u64));
    let (x148, x149) = add_u64(x136, 0x0u64, (((x147) as u8) as u64));
    let (x150, x151) = add_u64(x138, 0x0u64, (((x149) as u8) as u64));
    let (_, x152) = mul_u64(x140, 0x100000001u64);
    let (x155, x154) = mul_u64(x152, 0xffffffffffffffffu64);
    let (x157, x156) = mul_u64(x152, 0xffffffffffffffffu64);
    let (x159, x158) = mul_u64(x152, 0xffffffffffffffffu64);
    let (x161, x160) = mul_u64(x152, 0xfffffffffffffffeu64);
    let (x163, x162) = mul_u64(x152, 0xffffffff00000000u64);
    let (x165, x164) = mul_u64(x152, 0xffffffffu64);
    let (x166, x167) = add_u64(x165, x162, 0x0u64);
    let (x168, x169) = add_u64(x163, x160, (((x167) as u8) as u64));
    let (x170, x171) = add_u64(x161, x158, (((x169) as u8) as u64));
    let (x172, x173) = add_u64(x159, x156, (((x171) as u8) as u64));
    let (x174, x175) = add_u64(x157, x154, (((x173) as u8) as u64));
    let (_, x177) = add_u64(x140, x164, 0x0u64);
    let (x178, x179) = add_u64(x142, x166, (((x177) as u8) as u64));
    let (x180, x181) = add_u64(x144, x168, (((x179) as u8) as u64));
    let (x182, x183) = add_u64(x146, x170, (((x181) as u8) as u64));
    let (x184, x185) = add_u64(x148, x172, (((x183) as u8) as u64));
    let (x186, x187) = add_u64(x150, x174, (((x185) as u8) as u64));
    let (x188, x189) = add_u64(
        ((((x151) as u8) as u64).wrapping_add((((x139) as u8) as u64))),
        ((((x175) as u8) as u64).wrapping_add(x155)),
        (((x187) as u8) as u64),
    );
    let (x190, x191) = add_u64(x178, arg1[4], 0x0u64);
    let (x192, x193) = add_u64(x180, 0x0u64, (((x191) as u8) as u64));
    let (x194, x195) = add_u64(x182, 0x0u64, (((x193) as u8) as u64));
    let (x196, x197) = add_u64(x184, 0x0u64, (((x195) as u8) as u64));
    let (x198, x199) = add_u64(x186, 0x0u64, (((x197) as u8) as u64));
    let (x200, x201) = add_u64(x188, 0x0u64, (((x199) as u8) as u64));
    let (_, x202) = mul_u64(x190, 0x100000001u64);
    let (x205, x204) = mul_u64(x202, 0xffffffffffffffffu64);
    let (x207, x206) = mul_u64(x202, 0xffffffffffffffffu64);
    let (x209, x208) = mul_u64(x202, 0xffffffffffffffffu64);
    let (x211, x210) = mul_u64(x202, 0xfffffffffffffffeu64);
    let (x213, x212) = mul_u64(x202, 0xffffffff00000000u64);
    let (x215, x214) = mul_u64(x202, 0xffffffffu64);
    let (x216, x217) = add_u64(x215, x212, 0x0u64);
    let (x218, x219) = add_u64(x213, x210, (((x217) as u8) as u64));
    let (x220, x221) = add_u64(x211, x208, (((x219) as u8) as u64));
    let (x222, x223) = add_u64(x209, x206, (((x221) as u8) as u64));
    let (x224, x225) = add_u64(x207, x204, (((x223) as u8) as u64));
    let (_, x227) = add_u64(x190, x214, 0x0u64);
    let (x228, x229) = add_u64(x192, x216, (((x227) as u8) as u64));
    let (x230, x231) = add_u64(x194, x218, (((x229) as u8) as u64));
    let (x232, x233) = add_u64(x196, x220, (((x231) as u8) as u64));
    let (x234, x235) = add_u64(x198, x222, (((x233) as u8) as u64));
    let (x236, x237) = add_u64(x200, x224, (((x235) as u8) as u64));
    let (x238, x239) = add_u64(
        ((((x201) as u8) as u64).wrapping_add((((x189) as u8) as u64))),
        ((((x225) as u8) as u64).wrapping_add(x205)),
        (((x237) as u8) as u64),
    );
    let (x240, x241) = add_u64(x228, arg1[5], 0x0u64);
    let (x242, x243) = add_u64(x230, 0x0u64, (((x241) as u8) as u64));
    let (x244, x245) = add_u64(x232, 0x0u64, (((x243) as u8) as u64));
    let (x246, x247) = add_u64(x234, 0x0u64, (((x245) as u8) as u64));
    let (x248, x249) = add_u64(x236, 0x0u64, (((x247) as u8) as u64));
    let (x250, x251) = add_u64(x238, 0x0u64, (((x249) as u8) as u64));
    let (_, x252) = mul_u64(x240, 0x100000001u64);
    let (x255, x254) = mul_u64(x252, 0xffffffffffffffffu64);
    let (x257, x256) = mul_u64(x252, 0xffffffffffffffffu64);
    let (x259, x258) = mul_u64(x252, 0xffffffffffffffffu64);
    let (x261, x260) = mul_u64(x252, 0xfffffffffffffffeu64);
    let (x263, x262) = mul_u64(x252, 0xffffffff00000000u64);
    let (x265, x264) = mul_u64(x252, 0xffffffffu64);
    let (x266, x267) = add_u64(x265, x262, 0x0u64);
    let (x268, x269) = add_u64(x263, x260, (((x267) as u8) as u64));
    let (x270, x271) = add_u64(x261, x258, (((x269) as u8) as u64));
    let (x272, x273) = add_u64(x259, x256, (((x271) as u8) as u64));
    let (x274, x275) = add_u64(x257, x254, (((x273) as u8) as u64));
    let (_, x277) = add_u64(x240, x264, 0x0u64);
    let (x278, x279) = add_u64(x242, x266, (((x277) as u8) as u64));
    let (x280, x281) = add_u64(x244, x268, (((x279) as u8) as u64));
    let (x282, x283) = add_u64(x246, x270, (((x281) as u8) as u64));
    let (x284, x285) = add_u64(x248, x272, (((x283) as u8) as u64));
    let (x286, x287) = add_u64(x250, x274, (((x285) as u8) as u64));
    let (x288, x289) = add_u64(
        ((((x251) as u8) as u64).wrapping_add((((x239) as u8) as u64))),
        ((((x275) as u8) as u64).wrapping_add(x255)),
        (((x287) as u8) as u64),
    );
    let (x290, x291) = sub_u64(x278, 0xffffffffu64, 0x0u64);
    let (x292, x293) = sub_u64(x280, 0xffffffff00000000u64, (((x291) as u8) as u64));
    let (x294, x295) = sub_u64(x282, 0xfffffffffffffffeu64, (((x293) as u8) as u64));
    let (x296, x297) = sub_u64(x284, 0xffffffffffffffffu64, (((x295) as u8) as u64));
    let (x298, x299) = sub_u64(x286, 0xffffffffffffffffu64, (((x297) as u8) as u64));
    let (x300, x301) = sub_u64(x288, 0xffffffffffffffffu64, (((x299) as u8) as u64));
    let (_, x303) = sub_u64((((x289) as u8) as u64), 0x0u64, (((x301) as u8) as u64));
    let x304 = cmovznz_u64(((x303) as u8), x290, x278);
    let x305 = cmovznz_u64(((x303) as u8), x292, x280);
    let x306 = cmovznz_u64(((x303) as u8), x294, x282);
    let x307 = cmovznz_u64(((x303) as u8), x296, x284);
    let x308 = cmovznz_u64(((x303) as u8), x298, x286);
    let x309 = cmovznz_u64(((x303) as u8), x300, x288);
    let mut out1: Non_Montgomery_Domain_Field_Element = [0u64; 6];
    out1[0] = x304;
    out1[1] = x305;
    out1[2] = x306;
    out1[3] = x307;
    out1[4] = x308;
    out1[5] = x309;
    return out1;
}

///
pub(crate) fn fe_to_montgomery(
    arg1: &Non_Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    let x1 = arg1[1];
    let x2 = arg1[2];
    let x3 = arg1[3];
    let x4 = arg1[4];
    let x5 = arg1[5];
    let x6 = arg1[0];
    let (x8, x7) = mul_u64(x6, 0x200000000u64);
    let (x10, x9) = mul_u64(x6, 0xfffffffe00000000u64);
    let (x12, x11) = mul_u64(x6, 0x200000000u64);
    let (x14, x13) = mul_u64(x6, 0xfffffffe00000001u64);
    let (x15, x16) = add_u64(x14, x11, 0x0u64);
    let (x17, x18) = add_u64(x12, x9, (((x16) as u8) as u64));
    let (x19, x20) = add_u64(x10, x7, (((x18) as u8) as u64));
    let (x21, x22) = add_u64(x8, x6, (((x20) as u8) as u64));
    let (_, x23) = mul_u64(x13, 0x100000001u64);
    let (x26, x25) = mul_u64(x23, 0xffffffffffffffffu64);
    let (x28, x27) = mul_u64(x23, 0xffffffffffffffffu64);
    let (x30, x29) = mul_u64(x23, 0xffffffffffffffffu64);
    let (x32, x31) = mul_u64(x23, 0xfffffffffffffffeu64);
    let (x34, x33) = mul_u64(x23, 0xffffffff00000000u64);
    let (x36, x35) = mul_u64(x23, 0xffffffffu64);
    let (x37, x38) = add_u64(x36, x33, 0x0u64);
    let (x39, x40) = add_u64(x34, x31, (((x38) as u8) as u64));
    let (x41, x42) = add_u64(x32, x29, (((x40) as u8) as u64));
    let (x43, x44) = add_u64(x30, x27, (((x42) as u8) as u64));
    let (x45, x46) = add_u64(x28, x25, (((x44) as u8) as u64));
    let (_, x48) = add_u64(x13, x35, 0x0u64);
    let (x49, x50) = add_u64(x15, x37, (((x48) as u8) as u64));
    let (x51, x52) = add_u64(x17, x39, (((x50) as u8) as u64));
    let (x53, x54) = add_u64(x19, x41, (((x52) as u8) as u64));
    let (x55, x56) = add_u64(x21, x43, (((x54) as u8) as u64));
    let (x57, x58) = add_u64((((x22) as u8) as u64), x45, (((x56) as u8) as u64));
    let (x59, x60) = add_u64(
        0x0u64,
        ((((x46) as u8) as u64).wrapping_add(x26)),
        (((x58) as u8) as u64),
    );
    let (x62, x61) = mul_u64(x1, 0x200000000u64);
    let (x64, x63) = mul_u64(x1, 0xfffffffe00000000u64);
    let (x66, x65) = mul_u64(x1, 0x200000000u64);
    let (x68, x67) = mul_u64(x1, 0xfffffffe00000001u64);
    let (x69, x70) = add_u64(x68, x65, 0x0u64);
    let (x71, x72) = add_u64(x66, x63, (((x70) as u8) as u64));
    let (x73, x74) = add_u64(x64, x61, (((x72) as u8) as u64));
    let (x75, x76) = add_u64(x62, x1, (((x74) as u8) as u64));
    let (x77, x78) = add_u64(x49, x67, 0x0u64);
    let (x79, x80) = add_u64(x51, x69, (((x78) as u8) as u64));
    let (x81, x82) = add_u64(x53, x71, (((x80) as u8) as u64));
    let (x83, x84) = add_u64(x55, x73, (((x82) as u8) as u64));
    let (x85, x86) = add_u64(x57, x75, (((x84) as u8) as u64));
    let (x87, x88) = add_u64(x59, (((x76) as u8) as u64), (((x86) as u8) as u64));
    let (_, x89) = mul_u64(x77, 0x100000001u64);
    let (x92, x91) = mul_u64(x89, 0xffffffffffffffffu64);
    let (x94, x93) = mul_u64(x89, 0xffffffffffffffffu64);
    let (x96, x95) = mul_u64(x89, 0xffffffffffffffffu64);
    let (x98, x97) = mul_u64(x89, 0xfffffffffffffffeu64);
    let (x100, x99) = mul_u64(x89, 0xffffffff00000000u64);
    let (x102, x101) = mul_u64(x89, 0xffffffffu64);
    let (x103, x104) = add_u64(x102, x99, 0x0u64);
    let (x105, x106) = add_u64(x100, x97, (((x104) as u8) as u64));
    let (x107, x108) = add_u64(x98, x95, (((x106) as u8) as u64));
    let (x109, x110) = add_u64(x96, x93, (((x108) as u8) as u64));
    let (x111, x112) = add_u64(x94, x91, (((x110) as u8) as u64));
    let (_, x114) = add_u64(x77, x101, 0x0u64);
    let (x115, x116) = add_u64(x79, x103, (((x114) as u8) as u64));
    let (x117, x118) = add_u64(x81, x105, (((x116) as u8) as u64));
    let (x119, x120) = add_u64(x83, x107, (((x118) as u8) as u64));
    let (x121, x122) = add_u64(x85, x109, (((x120) as u8) as u64));
    let (x123, x124) = add_u64(x87, x111, (((x122) as u8) as u64));
    let (x125, x126) = add_u64(
        ((((x88) as u8) as u64).wrapping_add((((x60) as u8) as u64))),
        ((((x112) as u8) as u64).wrapping_add(x92)),
        (((x124) as u8) as u64),
    );
    let (x128, x127) = mul_u64(x2, 0x200000000u64);
    let (x130, x129) = mul_u64(x2, 0xfffffffe00000000u64);
    let (x132, x131) = mul_u64(x2, 0x200000000u64);
    let (x134, x133) = mul_u64(x2, 0xfffffffe00000001u64);
    let (x135, x136) = add_u64(x134, x131, 0x0u64);
    let (x137, x138) = add_u64(x132, x129, (((x136) as u8) as u64));
    let (x139, x140) = add_u64(x130, x127, (((x138) as u8) as u64));
    let (x141, x142) = add_u64(x128, x2, (((x140) as u8) as u64));
    let (x143, x144) = add_u64(x115, x133, 0x0u64);
    let (x145, x146) = add_u64(x117, x135, (((x144) as u8) as u64));
    let (x147, x148) = add_u64(x119, x137, (((x146) as u8) as u64));
    let (x149, x150) = add_u64(x121, x139, (((x148) as u8) as u64));
    let (x151, x152) = add_u64(x123, x141, (((x150) as u8) as u64));
    let (x153, x154) = add_u64(x125, (((x142) as u8) as u64), (((x152) as u8) as u64));
    let (_, x155) = mul_u64(x143, 0x100000001u64);
    let (x158, x157) = mul_u64(x155, 0xffffffffffffffffu64);
    let (x160, x159) = mul_u64(x155, 0xffffffffffffffffu64);
    let (x162, x161) = mul_u64(x155, 0xffffffffffffffffu64);
    let (x164, x163) = mul_u64(x155, 0xfffffffffffffffeu64);
    let (x166, x165) = mul_u64(x155, 0xffffffff00000000u64);
    let (x168, x167) = mul_u64(x155, 0xffffffffu64);
    let (x169, x170) = add_u64(x168, x165, 0x0u64);
    let (x171, x172) = add_u64(x166, x163, (((x170) as u8) as u64));
    let (x173, x174) = add_u64(x164, x161, (((x172) as u8) as u64));
    let (x175, x176) = add_u64(x162, x159, (((x174) as u8) as u64));
    let (x177, x178) = add_u64(x160, x157, (((x176) as u8) as u64));
    let (_, x180) = add_u64(x143, x167, 0x0u64);
    let (x181, x182) = add_u64(x145, x169, (((x180) as u8) as u64));
    let (x183, x184) = add_u64(x147, x171, (((x182) as u8) as u64));
    let (x185, x186) = add_u64(x149, x173, (((x184) as u8) as u64));
    let (x187, x188) = add_u64(x151, x175, (((x186) as u8) as u64));
    let (x189, x190) = add_u64(x153, x177, (((x188) as u8) as u64));
    let (x191, x192) = add_u64(
        ((((x154) as u8) as u64).wrapping_add((((x126) as u8) as u64))),
        ((((x178) as u8) as u64).wrapping_add(x158)),
        (((x190) as u8) as u64),
    );
    let (x194, x193) = mul_u64(x3, 0x200000000u64);
    let (x196, x195) = mul_u64(x3, 0xfffffffe00000000u64);
    let (x198, x197) = mul_u64(x3, 0x200000000u64);
    let (x200, x199) = mul_u64(x3, 0xfffffffe00000001u64);
    let (x201, x202) = add_u64(x200, x197, 0x0u64);
    let (x203, x204) = add_u64(x198, x195, (((x202) as u8) as u64));
    let (x205, x206) = add_u64(x196, x193, (((x204) as u8) as u64));
    let (x207, x208) = add_u64(x194, x3, (((x206) as u8) as u64));
    let (x209, x210) = add_u64(x181, x199, 0x0u64);
    let (x211, x212) = add_u64(x183, x201, (((x210) as u8) as u64));
    let (x213, x214) = add_u64(x185, x203, (((x212) as u8) as u64));
    let (x215, x216) = add_u64(x187, x205, (((x214) as u8) as u64));
    let (x217, x218) = add_u64(x189, x207, (((x216) as u8) as u64));
    let (x219, x220) = add_u64(x191, (((x208) as u8) as u64), (((x218) as u8) as u64));
    let (_, x221) = mul_u64(x209, 0x100000001u64);
    let (x224, x223) = mul_u64(x221, 0xffffffffffffffffu64);
    let (x226, x225) = mul_u64(x221, 0xffffffffffffffffu64);
    let (x228, x227) = mul_u64(x221, 0xffffffffffffffffu64);
    let (x230, x229) = mul_u64(x221, 0xfffffffffffffffeu64);
    let (x232, x231) = mul_u64(x221, 0xffffffff00000000u64);
    let (x234, x233) = mul_u64(x221, 0xffffffffu64);
    let (x235, x236) = add_u64(x234, x231, 0x0u64);
    let (x237, x238) = add_u64(x232, x229, (((x236) as u8) as u64));
    let (x239, x240) = add_u64(x230, x227, (((x238) as u8) as u64));
    let (x241, x242) = add_u64(x228, x225, (((x240) as u8) as u64));
    let (x243, x244) = add_u64(x226, x223, (((x242) as u8) as u64));
    let (_, x246) = add_u64(x209, x233, 0x0u64);
    let (x247, x248) = add_u64(x211, x235, (((x246) as u8) as u64));
    let (x249, x250) = add_u64(x213, x237, (((x248) as u8) as u64));
    let (x251, x252) = add_u64(x215, x239, (((x250) as u8) as u64));
    let (x253, x254) = add_u64(x217, x241, (((x252) as u8) as u64));
    let (x255, x256) = add_u64(x219, x243, (((x254) as u8) as u64));
    let (x257, x258) = add_u64(
        ((((x220) as u8) as u64).wrapping_add((((x192) as u8) as u64))),
        ((((x244) as u8) as u64).wrapping_add(x224)),
        (((x256) as u8) as u64),
    );
    let (x260, x259) = mul_u64(x4, 0x200000000u64);
    let (x262, x261) = mul_u64(x4, 0xfffffffe00000000u64);
    let (x264, x263) = mul_u64(x4, 0x200000000u64);
    let (x266, x265) = mul_u64(x4, 0xfffffffe00000001u64);
    let (x267, x268) = add_u64(x266, x263, 0x0u64);
    let (x269, x270) = add_u64(x264, x261, (((x268) as u8) as u64));
    let (x271, x272) = add_u64(x262, x259, (((x270) as u8) as u64));
    let (x273, x274) = add_u64(x260, x4, (((x272) as u8) as u64));
    let (x275, x276) = add_u64(x247, x265, 0x0u64);
    let (x277, x278) = add_u64(x249, x267, (((x276) as u8) as u64));
    let (x279, x280) = add_u64(x251, x269, (((x278) as u8) as u64));
    let (x281, x282) = add_u64(x253, x271, (((x280) as u8) as u64));
    let (x283, x284) = add_u64(x255, x273, (((x282) as u8) as u64));
    let (x285, x286) = add_u64(x257, (((x274) as u8) as u64), (((x284) as u8) as u64));
    let (_, x287) = mul_u64(x275, 0x100000001u64);
    let (x290, x289) = mul_u64(x287, 0xffffffffffffffffu64);
    let (x292, x291) = mul_u64(x287, 0xffffffffffffffffu64);
    let (x294, x293) = mul_u64(x287, 0xffffffffffffffffu64);
    let (x296, x295) = mul_u64(x287, 0xfffffffffffffffeu64);
    let (x298, x297) = mul_u64(x287, 0xffffffff00000000u64);
    let (x300, x299) = mul_u64(x287, 0xffffffffu64);
    let (x301, x302) = add_u64(x300, x297, 0x0u64);
    let (x303, x304) = add_u64(x298, x295, (((x302) as u8) as u64));
    let (x305, x306) = add_u64(x296, x293, (((x304) as u8) as u64));
    let (x307, x308) = add_u64(x294, x291, (((x306) as u8) as u64));
    let (x309, x310) = add_u64(x292, x289, (((x308) as u8) as u64));
    let (_, x312) = add_u64(x275, x299, 0x0u64);
    let (x313, x314) = add_u64(x277, x301, (((x312) as u8) as u64));
    let (x315, x316) = add_u64(x279, x303, (((x314) as u8) as u64));
    let (x317, x318) = add_u64(x281, x305, (((x316) as u8) as u64));
    let (x319, x320) = add_u64(x283, x307, (((x318) as u8) as u64));
    let (x321, x322) = add_u64(x285, x309, (((x320) as u8) as u64));
    let (x323, x324) = add_u64(
        ((((x286) as u8) as u64).wrapping_add((((x258) as u8) as u64))),
        ((((x310) as u8) as u64).wrapping_add(x290)),
        (((x322) as u8) as u64),
    );
    let (x326, x325) = mul_u64(x5, 0x200000000u64);
    let (x328, x327) = mul_u64(x5, 0xfffffffe00000000u64);
    let (x330, x329) = mul_u64(x5, 0x200000000u64);
    let (x332, x331) = mul_u64(x5, 0xfffffffe00000001u64);
    let (x333, x334) = add_u64(x332, x329, 0x0u64);
    let (x335, x336) = add_u64(x330, x327, (((x334) as u8) as u64));
    let (x337, x338) = add_u64(x328, x325, (((x336) as u8) as u64));
    let (x339, x340) = add_u64(x326, x5, (((x338) as u8) as u64));
    let (x341, x342) = add_u64(x313, x331, 0x0u64);
    let (x343, x344) = add_u64(x315, x333, (((x342) as u8) as u64));
    let (x345, x346) = add_u64(x317, x335, (((x344) as u8) as u64));
    let (x347, x348) = add_u64(x319, x337, (((x346) as u8) as u64));
    let (x349, x350) = add_u64(x321, x339, (((x348) as u8) as u64));
    let (x351, x352) = add_u64(x323, (((x340) as u8) as u64), (((x350) as u8) as u64));
    let (_, x353) = mul_u64(x341, 0x100000001u64);
    let (x356, x355) = mul_u64(x353, 0xffffffffffffffffu64);
    let (x358, x357) = mul_u64(x353, 0xffffffffffffffffu64);
    let (x360, x359) = mul_u64(x353, 0xffffffffffffffffu64);
    let (x362, x361) = mul_u64(x353, 0xfffffffffffffffeu64);
    let (x364, x363) = mul_u64(x353, 0xffffffff00000000u64);
    let (x366, x365) = mul_u64(x353, 0xffffffffu64);
    let (x367, x368) = add_u64(x366, x363, 0x0u64);
    let (x369, x370) = add_u64(x364, x361, (((x368) as u8) as u64));
    let (x371, x372) = add_u64(x362, x359, (((x370) as u8) as u64));
    let (x373, x374) = add_u64(x360, x357, (((x372) as u8) as u64));
    let (x375, x376) = add_u64(x358, x355, (((x374) as u8) as u64));
    let (_, x378) = add_u64(x341, x365, 0x0u64);
    let (x379, x380) = add_u64(x343, x367, (((x378) as u8) as u64));
    let (x381, x382) = add_u64(x345, x369, (((x380) as u8) as u64));
    let (x383, x384) = add_u64(x347, x371, (((x382) as u8) as u64));
    let (x385, x386) = add_u64(x349, x373, (((x384) as u8) as u64));
    let (x387, x388) = add_u64(x351, x375, (((x386) as u8) as u64));
    let (x389, x390) = add_u64(
        ((((x352) as u8) as u64).wrapping_add((((x324) as u8) as u64))),
        ((((x376) as u8) as u64).wrapping_add(x356)),
        (((x388) as u8) as u64),
    );
    let (x391, x392) = sub_u64(x379, 0xffffffffu64, 0x0u64);
    let (x393, x394) = sub_u64(x381, 0xffffffff00000000u64, (((x392) as u8) as u64));
    let (x395, x396) = sub_u64(x383, 0xfffffffffffffffeu64, (((x394) as u8) as u64));
    let (x397, x398) = sub_u64(x385, 0xffffffffffffffffu64, (((x396) as u8) as u64));
    let (x399, x400) = sub_u64(x387, 0xffffffffffffffffu64, (((x398) as u8) as u64));
    let (x401, x402) = sub_u64(x389, 0xffffffffffffffffu64, (((x400) as u8) as u64));
    let (_, x404) = sub_u64((((x390) as u8) as u64), 0x0u64, (((x402) as u8) as u64));
    let x405 = cmovznz_u64(((x404) as u8), x391, x379);
    let x406 = cmovznz_u64(((x404) as u8), x393, x381);
    let x407 = cmovznz_u64(((x404) as u8), x395, x383);
    let x408 = cmovznz_u64(((x404) as u8), x397, x385);
    let x409 = cmovznz_u64(((x404) as u8), x399, x387);
    let x410 = cmovznz_u64(((x404) as u8), x401, x389);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    out1[0] = x405;
    out1[1] = x406;
    out1[2] = x407;
    out1[3] = x408;
    out1[4] = x409;
    out1[5] = x410;
    return out1;
}

/// fe_zero returns the Montgomery-domain zero element.
pub(crate) fn fe_zero() -> Montgomery_Domain_Field_Element {
    return [0u64; 6];
}

/// fe_set returns a copy of arg1.
pub(crate) fn fe_set(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut i: usize = 0;
    while i < 6 {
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
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut i: usize = 0;
    while i < 6 {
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
    assert!(arg1.len() == 48, "p384r1: invalid fe input buffer");
    let mut tmp: Non_Montgomery_Domain_Field_Element = [0u64; 6];
    let mut i: usize = 0;
    while i < 6 {
        tmp[i] = read_u64_be(&arg1[(6 - 1 - i) * 8..]);
        i += 1;
    }
    if !unsafe_assume_canonical {
        let (_, mut borrow) = sub_u64(ELL[0].wrapping_sub(1), tmp[0], 0);
        let mut j: usize = 1;
        while j < 6 {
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
pub(crate) fn fe_to_bytes(arg1: &Montgomery_Domain_Field_Element) -> [u8; 48] {
    let tmp = fe_from_montgomery(arg1);
    let mut out1 = [0u8; 48];
    let mut i: usize = 0;
    while i < 6 {
        write_u64_be(&mut out1[(6 - 1 - i) * 8..], tmp[i]);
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
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t0: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t1: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t2: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t3: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut xx: Montgomery_Domain_Field_Element = *arg1;
    out1 = fe_square(arg1);
    out1 = fe_mul(&xx, &out1);
    out1 = fe_square(&out1);
    t1 = fe_mul(&xx, &out1);
    out1 = fe_pow2k(&t1, 3);
    out1 = fe_mul(&t1, &out1);
    t0 = fe_pow2k(&out1, 6);
    t0 = fe_mul(&out1, &t0);
    t2 = fe_pow2k(&t0, 12);
    t0 = fe_mul(&t0, &t2);
    t0 = fe_pow2k(&t0, 6);
    out1 = fe_mul(&out1, &t0);
    t0 = fe_square(&out1);
    t2 = fe_mul(&xx, &t0);
    t0 = fe_square(&t2);
    t0 = fe_mul(&xx, &t0);
    t3 = fe_pow2k(&t0, 31);
    t2 = fe_mul(&t2, &t3);
    t3 = fe_pow2k(&t2, 63);
    t2 = fe_mul(&t2, &t3);
    t3 = fe_pow2k(&t2, 126);
    t2 = fe_mul(&t2, &t3);
    t2 = fe_pow2k(&t2, 3);
    t1 = fe_mul(&t1, &t2);
    t1 = fe_pow2k(&t1, 33);
    t0 = fe_mul(&t0, &t1);
    t0 = fe_pow2k(&t0, 94);
    out1 = fe_mul(&out1, &t0);
    out1 = fe_pow2k(&out1, 2);
    out1 = fe_mul(&out1, &xx);
    fe_clear(&mut t0);
    fe_clear(&mut t1);
    fe_clear(&mut t2);
    fe_clear(&mut t3);
    fe_clear(&mut xx);
    return out1;
}

/// fe_sqrt computes the square root candidate and validity bit.
pub(crate) fn fe_sqrt(
    arg1: &Montgomery_Domain_Field_Element,
) -> (Montgomery_Domain_Field_Element, i32) {
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t0: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t1: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t2: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t3: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut xx: Montgomery_Domain_Field_Element = *arg1;
    out1 = fe_square(arg1);
    out1 = fe_mul(&xx, &out1);
    out1 = fe_square(&out1);
    t1 = fe_mul(&xx, &out1);
    out1 = fe_pow2k(&t1, 3);
    out1 = fe_mul(&t1, &out1);
    t0 = fe_pow2k(&out1, 6);
    t0 = fe_mul(&out1, &t0);
    t2 = fe_pow2k(&t0, 12);
    t0 = fe_mul(&t0, &t2);
    t0 = fe_pow2k(&t0, 6);
    out1 = fe_mul(&out1, &t0);
    t0 = fe_square(&out1);
    t2 = fe_mul(&xx, &t0);
    t0 = fe_square(&t2);
    t0 = fe_mul(&xx, &t0);
    t3 = fe_pow2k(&t0, 31);
    t2 = fe_mul(&t2, &t3);
    t3 = fe_pow2k(&t2, 63);
    t2 = fe_mul(&t2, &t3);
    t3 = fe_pow2k(&t2, 126);
    t2 = fe_mul(&t2, &t3);
    t2 = fe_pow2k(&t2, 3);
    t1 = fe_mul(&t1, &t2);
    t1 = fe_pow2k(&t1, 33);
    t0 = fe_mul(&t0, &t1);
    t0 = fe_pow2k(&t0, 94);
    out1 = fe_mul(&out1, &t0);
    out1 = fe_pow2k(&out1, 2);
    let mut check: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut zero: Montgomery_Domain_Field_Element = [0u64; 6];
    check = fe_square(&out1);
    let is_valid: i32 = fe_equal(&check, &xx);
    out1 = fe_cond_select(&zero, &out1, is_valid);
    fe_clear(&mut t0);
    fe_clear(&mut t1);
    fe_clear(&mut t2);
    fe_clear(&mut t3);
    fe_clear(&mut xx);
    fe_clear(&mut check);
    return (out1, is_valid);
}
