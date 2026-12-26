// Derived from fiat-crypto generated Go output (BSD-1-Clause).

pub(crate) type Montgomery_Domain_Field_Element = [u64; 6];
pub(crate) type Non_Montgomery_Domain_Field_Element = [u64; 6];

pub(crate) const ELL: [u64; 6] = [
    0xecec196accc52973,
    0x581a0db248b0a77a,
    0xc7634d81f4372ddf,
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
    let (_, x30) = mul_u64(x17, 0x6ed46089e88fdc45u64);
    let (x33, x32) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x35, x34) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x37, x36) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x39, x38) = mul_u64(x30, 0xc7634d81f4372ddfu64);
    let (x41, x40) = mul_u64(x30, 0x581a0db248b0a77au64);
    let (x43, x42) = mul_u64(x30, 0xecec196accc52973u64);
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
    let (_, x106) = mul_u64(x92, 0x6ed46089e88fdc45u64);
    let (x109, x108) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x111, x110) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x113, x112) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x115, x114) = mul_u64(x106, 0xc7634d81f4372ddfu64);
    let (x117, x116) = mul_u64(x106, 0x581a0db248b0a77au64);
    let (x119, x118) = mul_u64(x106, 0xecec196accc52973u64);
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
    let (_, x183) = mul_u64(x169, 0x6ed46089e88fdc45u64);
    let (x186, x185) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x188, x187) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x190, x189) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x192, x191) = mul_u64(x183, 0xc7634d81f4372ddfu64);
    let (x194, x193) = mul_u64(x183, 0x581a0db248b0a77au64);
    let (x196, x195) = mul_u64(x183, 0xecec196accc52973u64);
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
    let (_, x260) = mul_u64(x246, 0x6ed46089e88fdc45u64);
    let (x263, x262) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x265, x264) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x267, x266) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x269, x268) = mul_u64(x260, 0xc7634d81f4372ddfu64);
    let (x271, x270) = mul_u64(x260, 0x581a0db248b0a77au64);
    let (x273, x272) = mul_u64(x260, 0xecec196accc52973u64);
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
    let (_, x337) = mul_u64(x323, 0x6ed46089e88fdc45u64);
    let (x340, x339) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x342, x341) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x344, x343) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x346, x345) = mul_u64(x337, 0xc7634d81f4372ddfu64);
    let (x348, x347) = mul_u64(x337, 0x581a0db248b0a77au64);
    let (x350, x349) = mul_u64(x337, 0xecec196accc52973u64);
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
    let (_, x414) = mul_u64(x400, 0x6ed46089e88fdc45u64);
    let (x417, x416) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x419, x418) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x421, x420) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x423, x422) = mul_u64(x414, 0xc7634d81f4372ddfu64);
    let (x425, x424) = mul_u64(x414, 0x581a0db248b0a77au64);
    let (x427, x426) = mul_u64(x414, 0xecec196accc52973u64);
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
    let (x454, x455) = sub_u64(x441, 0xecec196accc52973u64, 0x0u64);
    let (x456, x457) = sub_u64(x443, 0x581a0db248b0a77au64, (((x455) as u8) as u64));
    let (x458, x459) = sub_u64(x445, 0xc7634d81f4372ddfu64, (((x457) as u8) as u64));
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
    let (_, x30) = mul_u64(x17, 0x6ed46089e88fdc45u64);
    let (x33, x32) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x35, x34) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x37, x36) = mul_u64(x30, 0xffffffffffffffffu64);
    let (x39, x38) = mul_u64(x30, 0xc7634d81f4372ddfu64);
    let (x41, x40) = mul_u64(x30, 0x581a0db248b0a77au64);
    let (x43, x42) = mul_u64(x30, 0xecec196accc52973u64);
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
    let (_, x106) = mul_u64(x92, 0x6ed46089e88fdc45u64);
    let (x109, x108) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x111, x110) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x113, x112) = mul_u64(x106, 0xffffffffffffffffu64);
    let (x115, x114) = mul_u64(x106, 0xc7634d81f4372ddfu64);
    let (x117, x116) = mul_u64(x106, 0x581a0db248b0a77au64);
    let (x119, x118) = mul_u64(x106, 0xecec196accc52973u64);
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
    let (_, x183) = mul_u64(x169, 0x6ed46089e88fdc45u64);
    let (x186, x185) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x188, x187) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x190, x189) = mul_u64(x183, 0xffffffffffffffffu64);
    let (x192, x191) = mul_u64(x183, 0xc7634d81f4372ddfu64);
    let (x194, x193) = mul_u64(x183, 0x581a0db248b0a77au64);
    let (x196, x195) = mul_u64(x183, 0xecec196accc52973u64);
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
    let (_, x260) = mul_u64(x246, 0x6ed46089e88fdc45u64);
    let (x263, x262) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x265, x264) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x267, x266) = mul_u64(x260, 0xffffffffffffffffu64);
    let (x269, x268) = mul_u64(x260, 0xc7634d81f4372ddfu64);
    let (x271, x270) = mul_u64(x260, 0x581a0db248b0a77au64);
    let (x273, x272) = mul_u64(x260, 0xecec196accc52973u64);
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
    let (_, x337) = mul_u64(x323, 0x6ed46089e88fdc45u64);
    let (x340, x339) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x342, x341) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x344, x343) = mul_u64(x337, 0xffffffffffffffffu64);
    let (x346, x345) = mul_u64(x337, 0xc7634d81f4372ddfu64);
    let (x348, x347) = mul_u64(x337, 0x581a0db248b0a77au64);
    let (x350, x349) = mul_u64(x337, 0xecec196accc52973u64);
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
    let (_, x414) = mul_u64(x400, 0x6ed46089e88fdc45u64);
    let (x417, x416) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x419, x418) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x421, x420) = mul_u64(x414, 0xffffffffffffffffu64);
    let (x423, x422) = mul_u64(x414, 0xc7634d81f4372ddfu64);
    let (x425, x424) = mul_u64(x414, 0x581a0db248b0a77au64);
    let (x427, x426) = mul_u64(x414, 0xecec196accc52973u64);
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
    let (x454, x455) = sub_u64(x441, 0xecec196accc52973u64, 0x0u64);
    let (x456, x457) = sub_u64(x443, 0x581a0db248b0a77au64, (((x455) as u8) as u64));
    let (x458, x459) = sub_u64(x445, 0xc7634d81f4372ddfu64, (((x457) as u8) as u64));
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
    let (x13, x14) = sub_u64(x1, 0xecec196accc52973u64, 0x0u64);
    let (x15, x16) = sub_u64(x3, 0x581a0db248b0a77au64, (((x14) as u8) as u64));
    let (x17, x18) = sub_u64(x5, 0xc7634d81f4372ddfu64, (((x16) as u8) as u64));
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
    let (x14, x15) = add_u64(x1, (x13 & 0xecec196accc52973u64), 0x0u64);
    let (x16, x17) = add_u64(x3, (x13 & 0x581a0db248b0a77au64), (((x15) as u8) as u64));
    let (x18, x19) = add_u64(x5, (x13 & 0xc7634d81f4372ddfu64), (((x17) as u8) as u64));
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
    let (x14, x15) = add_u64(x1, (x13 & 0xecec196accc52973u64), 0x0u64);
    let (x16, x17) = add_u64(x3, (x13 & 0x581a0db248b0a77au64), (((x15) as u8) as u64));
    let (x18, x19) = add_u64(x5, (x13 & 0xc7634d81f4372ddfu64), (((x17) as u8) as u64));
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
    out1[0] = 0x1313e695333ad68du64;
    out1[1] = 0xa7e5f24db74f5885u64;
    out1[2] = 0x389cb27e0bc8d220u64;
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
    let (_, x2) = mul_u64(x1, 0x6ed46089e88fdc45u64);
    let (x5, x4) = mul_u64(x2, 0xffffffffffffffffu64);
    let (x7, x6) = mul_u64(x2, 0xffffffffffffffffu64);
    let (x9, x8) = mul_u64(x2, 0xffffffffffffffffu64);
    let (x11, x10) = mul_u64(x2, 0xc7634d81f4372ddfu64);
    let (x13, x12) = mul_u64(x2, 0x581a0db248b0a77au64);
    let (x15, x14) = mul_u64(x2, 0xecec196accc52973u64);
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
    let (_, x52) = mul_u64(x40, 0x6ed46089e88fdc45u64);
    let (x55, x54) = mul_u64(x52, 0xffffffffffffffffu64);
    let (x57, x56) = mul_u64(x52, 0xffffffffffffffffu64);
    let (x59, x58) = mul_u64(x52, 0xffffffffffffffffu64);
    let (x61, x60) = mul_u64(x52, 0xc7634d81f4372ddfu64);
    let (x63, x62) = mul_u64(x52, 0x581a0db248b0a77au64);
    let (x65, x64) = mul_u64(x52, 0xecec196accc52973u64);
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
    let (_, x102) = mul_u64(x90, 0x6ed46089e88fdc45u64);
    let (x105, x104) = mul_u64(x102, 0xffffffffffffffffu64);
    let (x107, x106) = mul_u64(x102, 0xffffffffffffffffu64);
    let (x109, x108) = mul_u64(x102, 0xffffffffffffffffu64);
    let (x111, x110) = mul_u64(x102, 0xc7634d81f4372ddfu64);
    let (x113, x112) = mul_u64(x102, 0x581a0db248b0a77au64);
    let (x115, x114) = mul_u64(x102, 0xecec196accc52973u64);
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
    let (_, x152) = mul_u64(x140, 0x6ed46089e88fdc45u64);
    let (x155, x154) = mul_u64(x152, 0xffffffffffffffffu64);
    let (x157, x156) = mul_u64(x152, 0xffffffffffffffffu64);
    let (x159, x158) = mul_u64(x152, 0xffffffffffffffffu64);
    let (x161, x160) = mul_u64(x152, 0xc7634d81f4372ddfu64);
    let (x163, x162) = mul_u64(x152, 0x581a0db248b0a77au64);
    let (x165, x164) = mul_u64(x152, 0xecec196accc52973u64);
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
    let (_, x202) = mul_u64(x190, 0x6ed46089e88fdc45u64);
    let (x205, x204) = mul_u64(x202, 0xffffffffffffffffu64);
    let (x207, x206) = mul_u64(x202, 0xffffffffffffffffu64);
    let (x209, x208) = mul_u64(x202, 0xffffffffffffffffu64);
    let (x211, x210) = mul_u64(x202, 0xc7634d81f4372ddfu64);
    let (x213, x212) = mul_u64(x202, 0x581a0db248b0a77au64);
    let (x215, x214) = mul_u64(x202, 0xecec196accc52973u64);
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
    let (_, x252) = mul_u64(x240, 0x6ed46089e88fdc45u64);
    let (x255, x254) = mul_u64(x252, 0xffffffffffffffffu64);
    let (x257, x256) = mul_u64(x252, 0xffffffffffffffffu64);
    let (x259, x258) = mul_u64(x252, 0xffffffffffffffffu64);
    let (x261, x260) = mul_u64(x252, 0xc7634d81f4372ddfu64);
    let (x263, x262) = mul_u64(x252, 0x581a0db248b0a77au64);
    let (x265, x264) = mul_u64(x252, 0xecec196accc52973u64);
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
    let (x290, x291) = sub_u64(x278, 0xecec196accc52973u64, 0x0u64);
    let (x292, x293) = sub_u64(x280, 0x581a0db248b0a77au64, (((x291) as u8) as u64));
    let (x294, x295) = sub_u64(x282, 0xc7634d81f4372ddfu64, (((x293) as u8) as u64));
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
    let (x8, x7) = mul_u64(x6, 0xc84ee012b39bf21u64);
    let (x10, x9) = mul_u64(x6, 0x3fb05b7a28266895u64);
    let (x12, x11) = mul_u64(x6, 0xd40d49174aab1cc5u64);
    let (x14, x13) = mul_u64(x6, 0xbc3e483afcb82947u64);
    let (x16, x15) = mul_u64(x6, 0xff3d81e5df1aa419u64);
    let (x18, x17) = mul_u64(x6, 0x2d319b2419b409a9u64);
    let (x19, x20) = add_u64(x18, x15, 0x0u64);
    let (x21, x22) = add_u64(x16, x13, (((x20) as u8) as u64));
    let (x23, x24) = add_u64(x14, x11, (((x22) as u8) as u64));
    let (x25, x26) = add_u64(x12, x9, (((x24) as u8) as u64));
    let (x27, x28) = add_u64(x10, x7, (((x26) as u8) as u64));
    let (_, x29) = mul_u64(x17, 0x6ed46089e88fdc45u64);
    let (x32, x31) = mul_u64(x29, 0xffffffffffffffffu64);
    let (x34, x33) = mul_u64(x29, 0xffffffffffffffffu64);
    let (x36, x35) = mul_u64(x29, 0xffffffffffffffffu64);
    let (x38, x37) = mul_u64(x29, 0xc7634d81f4372ddfu64);
    let (x40, x39) = mul_u64(x29, 0x581a0db248b0a77au64);
    let (x42, x41) = mul_u64(x29, 0xecec196accc52973u64);
    let (x43, x44) = add_u64(x42, x39, 0x0u64);
    let (x45, x46) = add_u64(x40, x37, (((x44) as u8) as u64));
    let (x47, x48) = add_u64(x38, x35, (((x46) as u8) as u64));
    let (x49, x50) = add_u64(x36, x33, (((x48) as u8) as u64));
    let (x51, x52) = add_u64(x34, x31, (((x50) as u8) as u64));
    let (_, x54) = add_u64(x17, x41, 0x0u64);
    let (x55, x56) = add_u64(x19, x43, (((x54) as u8) as u64));
    let (x57, x58) = add_u64(x21, x45, (((x56) as u8) as u64));
    let (x59, x60) = add_u64(x23, x47, (((x58) as u8) as u64));
    let (x61, x62) = add_u64(x25, x49, (((x60) as u8) as u64));
    let (x63, x64) = add_u64(x27, x51, (((x62) as u8) as u64));
    let (x65, x66) = add_u64(
        ((((x28) as u8) as u64).wrapping_add(x8)),
        ((((x52) as u8) as u64).wrapping_add(x32)),
        (((x64) as u8) as u64),
    );
    let (x68, x67) = mul_u64(x1, 0xc84ee012b39bf21u64);
    let (x70, x69) = mul_u64(x1, 0x3fb05b7a28266895u64);
    let (x72, x71) = mul_u64(x1, 0xd40d49174aab1cc5u64);
    let (x74, x73) = mul_u64(x1, 0xbc3e483afcb82947u64);
    let (x76, x75) = mul_u64(x1, 0xff3d81e5df1aa419u64);
    let (x78, x77) = mul_u64(x1, 0x2d319b2419b409a9u64);
    let (x79, x80) = add_u64(x78, x75, 0x0u64);
    let (x81, x82) = add_u64(x76, x73, (((x80) as u8) as u64));
    let (x83, x84) = add_u64(x74, x71, (((x82) as u8) as u64));
    let (x85, x86) = add_u64(x72, x69, (((x84) as u8) as u64));
    let (x87, x88) = add_u64(x70, x67, (((x86) as u8) as u64));
    let (x89, x90) = add_u64(x55, x77, 0x0u64);
    let (x91, x92) = add_u64(x57, x79, (((x90) as u8) as u64));
    let (x93, x94) = add_u64(x59, x81, (((x92) as u8) as u64));
    let (x95, x96) = add_u64(x61, x83, (((x94) as u8) as u64));
    let (x97, x98) = add_u64(x63, x85, (((x96) as u8) as u64));
    let (x99, x100) = add_u64(x65, x87, (((x98) as u8) as u64));
    let (_, x101) = mul_u64(x89, 0x6ed46089e88fdc45u64);
    let (x104, x103) = mul_u64(x101, 0xffffffffffffffffu64);
    let (x106, x105) = mul_u64(x101, 0xffffffffffffffffu64);
    let (x108, x107) = mul_u64(x101, 0xffffffffffffffffu64);
    let (x110, x109) = mul_u64(x101, 0xc7634d81f4372ddfu64);
    let (x112, x111) = mul_u64(x101, 0x581a0db248b0a77au64);
    let (x114, x113) = mul_u64(x101, 0xecec196accc52973u64);
    let (x115, x116) = add_u64(x114, x111, 0x0u64);
    let (x117, x118) = add_u64(x112, x109, (((x116) as u8) as u64));
    let (x119, x120) = add_u64(x110, x107, (((x118) as u8) as u64));
    let (x121, x122) = add_u64(x108, x105, (((x120) as u8) as u64));
    let (x123, x124) = add_u64(x106, x103, (((x122) as u8) as u64));
    let (_, x126) = add_u64(x89, x113, 0x0u64);
    let (x127, x128) = add_u64(x91, x115, (((x126) as u8) as u64));
    let (x129, x130) = add_u64(x93, x117, (((x128) as u8) as u64));
    let (x131, x132) = add_u64(x95, x119, (((x130) as u8) as u64));
    let (x133, x134) = add_u64(x97, x121, (((x132) as u8) as u64));
    let (x135, x136) = add_u64(x99, x123, (((x134) as u8) as u64));
    let (x137, x138) = add_u64(
        (((((x100) as u8) as u64).wrapping_add((((x66) as u8) as u64)))
            .wrapping_add(((((x88) as u8) as u64).wrapping_add(x68)))),
        ((((x124) as u8) as u64).wrapping_add(x104)),
        (((x136) as u8) as u64),
    );
    let (x140, x139) = mul_u64(x2, 0xc84ee012b39bf21u64);
    let (x142, x141) = mul_u64(x2, 0x3fb05b7a28266895u64);
    let (x144, x143) = mul_u64(x2, 0xd40d49174aab1cc5u64);
    let (x146, x145) = mul_u64(x2, 0xbc3e483afcb82947u64);
    let (x148, x147) = mul_u64(x2, 0xff3d81e5df1aa419u64);
    let (x150, x149) = mul_u64(x2, 0x2d319b2419b409a9u64);
    let (x151, x152) = add_u64(x150, x147, 0x0u64);
    let (x153, x154) = add_u64(x148, x145, (((x152) as u8) as u64));
    let (x155, x156) = add_u64(x146, x143, (((x154) as u8) as u64));
    let (x157, x158) = add_u64(x144, x141, (((x156) as u8) as u64));
    let (x159, x160) = add_u64(x142, x139, (((x158) as u8) as u64));
    let (x161, x162) = add_u64(x127, x149, 0x0u64);
    let (x163, x164) = add_u64(x129, x151, (((x162) as u8) as u64));
    let (x165, x166) = add_u64(x131, x153, (((x164) as u8) as u64));
    let (x167, x168) = add_u64(x133, x155, (((x166) as u8) as u64));
    let (x169, x170) = add_u64(x135, x157, (((x168) as u8) as u64));
    let (x171, x172) = add_u64(x137, x159, (((x170) as u8) as u64));
    let (_, x173) = mul_u64(x161, 0x6ed46089e88fdc45u64);
    let (x176, x175) = mul_u64(x173, 0xffffffffffffffffu64);
    let (x178, x177) = mul_u64(x173, 0xffffffffffffffffu64);
    let (x180, x179) = mul_u64(x173, 0xffffffffffffffffu64);
    let (x182, x181) = mul_u64(x173, 0xc7634d81f4372ddfu64);
    let (x184, x183) = mul_u64(x173, 0x581a0db248b0a77au64);
    let (x186, x185) = mul_u64(x173, 0xecec196accc52973u64);
    let (x187, x188) = add_u64(x186, x183, 0x0u64);
    let (x189, x190) = add_u64(x184, x181, (((x188) as u8) as u64));
    let (x191, x192) = add_u64(x182, x179, (((x190) as u8) as u64));
    let (x193, x194) = add_u64(x180, x177, (((x192) as u8) as u64));
    let (x195, x196) = add_u64(x178, x175, (((x194) as u8) as u64));
    let (_, x198) = add_u64(x161, x185, 0x0u64);
    let (x199, x200) = add_u64(x163, x187, (((x198) as u8) as u64));
    let (x201, x202) = add_u64(x165, x189, (((x200) as u8) as u64));
    let (x203, x204) = add_u64(x167, x191, (((x202) as u8) as u64));
    let (x205, x206) = add_u64(x169, x193, (((x204) as u8) as u64));
    let (x207, x208) = add_u64(x171, x195, (((x206) as u8) as u64));
    let (x209, x210) = add_u64(
        (((((x172) as u8) as u64).wrapping_add((((x138) as u8) as u64)))
            .wrapping_add(((((x160) as u8) as u64).wrapping_add(x140)))),
        ((((x196) as u8) as u64).wrapping_add(x176)),
        (((x208) as u8) as u64),
    );
    let (x212, x211) = mul_u64(x3, 0xc84ee012b39bf21u64);
    let (x214, x213) = mul_u64(x3, 0x3fb05b7a28266895u64);
    let (x216, x215) = mul_u64(x3, 0xd40d49174aab1cc5u64);
    let (x218, x217) = mul_u64(x3, 0xbc3e483afcb82947u64);
    let (x220, x219) = mul_u64(x3, 0xff3d81e5df1aa419u64);
    let (x222, x221) = mul_u64(x3, 0x2d319b2419b409a9u64);
    let (x223, x224) = add_u64(x222, x219, 0x0u64);
    let (x225, x226) = add_u64(x220, x217, (((x224) as u8) as u64));
    let (x227, x228) = add_u64(x218, x215, (((x226) as u8) as u64));
    let (x229, x230) = add_u64(x216, x213, (((x228) as u8) as u64));
    let (x231, x232) = add_u64(x214, x211, (((x230) as u8) as u64));
    let (x233, x234) = add_u64(x199, x221, 0x0u64);
    let (x235, x236) = add_u64(x201, x223, (((x234) as u8) as u64));
    let (x237, x238) = add_u64(x203, x225, (((x236) as u8) as u64));
    let (x239, x240) = add_u64(x205, x227, (((x238) as u8) as u64));
    let (x241, x242) = add_u64(x207, x229, (((x240) as u8) as u64));
    let (x243, x244) = add_u64(x209, x231, (((x242) as u8) as u64));
    let (_, x245) = mul_u64(x233, 0x6ed46089e88fdc45u64);
    let (x248, x247) = mul_u64(x245, 0xffffffffffffffffu64);
    let (x250, x249) = mul_u64(x245, 0xffffffffffffffffu64);
    let (x252, x251) = mul_u64(x245, 0xffffffffffffffffu64);
    let (x254, x253) = mul_u64(x245, 0xc7634d81f4372ddfu64);
    let (x256, x255) = mul_u64(x245, 0x581a0db248b0a77au64);
    let (x258, x257) = mul_u64(x245, 0xecec196accc52973u64);
    let (x259, x260) = add_u64(x258, x255, 0x0u64);
    let (x261, x262) = add_u64(x256, x253, (((x260) as u8) as u64));
    let (x263, x264) = add_u64(x254, x251, (((x262) as u8) as u64));
    let (x265, x266) = add_u64(x252, x249, (((x264) as u8) as u64));
    let (x267, x268) = add_u64(x250, x247, (((x266) as u8) as u64));
    let (_, x270) = add_u64(x233, x257, 0x0u64);
    let (x271, x272) = add_u64(x235, x259, (((x270) as u8) as u64));
    let (x273, x274) = add_u64(x237, x261, (((x272) as u8) as u64));
    let (x275, x276) = add_u64(x239, x263, (((x274) as u8) as u64));
    let (x277, x278) = add_u64(x241, x265, (((x276) as u8) as u64));
    let (x279, x280) = add_u64(x243, x267, (((x278) as u8) as u64));
    let (x281, x282) = add_u64(
        (((((x244) as u8) as u64).wrapping_add((((x210) as u8) as u64)))
            .wrapping_add(((((x232) as u8) as u64).wrapping_add(x212)))),
        ((((x268) as u8) as u64).wrapping_add(x248)),
        (((x280) as u8) as u64),
    );
    let (x284, x283) = mul_u64(x4, 0xc84ee012b39bf21u64);
    let (x286, x285) = mul_u64(x4, 0x3fb05b7a28266895u64);
    let (x288, x287) = mul_u64(x4, 0xd40d49174aab1cc5u64);
    let (x290, x289) = mul_u64(x4, 0xbc3e483afcb82947u64);
    let (x292, x291) = mul_u64(x4, 0xff3d81e5df1aa419u64);
    let (x294, x293) = mul_u64(x4, 0x2d319b2419b409a9u64);
    let (x295, x296) = add_u64(x294, x291, 0x0u64);
    let (x297, x298) = add_u64(x292, x289, (((x296) as u8) as u64));
    let (x299, x300) = add_u64(x290, x287, (((x298) as u8) as u64));
    let (x301, x302) = add_u64(x288, x285, (((x300) as u8) as u64));
    let (x303, x304) = add_u64(x286, x283, (((x302) as u8) as u64));
    let (x305, x306) = add_u64(x271, x293, 0x0u64);
    let (x307, x308) = add_u64(x273, x295, (((x306) as u8) as u64));
    let (x309, x310) = add_u64(x275, x297, (((x308) as u8) as u64));
    let (x311, x312) = add_u64(x277, x299, (((x310) as u8) as u64));
    let (x313, x314) = add_u64(x279, x301, (((x312) as u8) as u64));
    let (x315, x316) = add_u64(x281, x303, (((x314) as u8) as u64));
    let (_, x317) = mul_u64(x305, 0x6ed46089e88fdc45u64);
    let (x320, x319) = mul_u64(x317, 0xffffffffffffffffu64);
    let (x322, x321) = mul_u64(x317, 0xffffffffffffffffu64);
    let (x324, x323) = mul_u64(x317, 0xffffffffffffffffu64);
    let (x326, x325) = mul_u64(x317, 0xc7634d81f4372ddfu64);
    let (x328, x327) = mul_u64(x317, 0x581a0db248b0a77au64);
    let (x330, x329) = mul_u64(x317, 0xecec196accc52973u64);
    let (x331, x332) = add_u64(x330, x327, 0x0u64);
    let (x333, x334) = add_u64(x328, x325, (((x332) as u8) as u64));
    let (x335, x336) = add_u64(x326, x323, (((x334) as u8) as u64));
    let (x337, x338) = add_u64(x324, x321, (((x336) as u8) as u64));
    let (x339, x340) = add_u64(x322, x319, (((x338) as u8) as u64));
    let (_, x342) = add_u64(x305, x329, 0x0u64);
    let (x343, x344) = add_u64(x307, x331, (((x342) as u8) as u64));
    let (x345, x346) = add_u64(x309, x333, (((x344) as u8) as u64));
    let (x347, x348) = add_u64(x311, x335, (((x346) as u8) as u64));
    let (x349, x350) = add_u64(x313, x337, (((x348) as u8) as u64));
    let (x351, x352) = add_u64(x315, x339, (((x350) as u8) as u64));
    let (x353, x354) = add_u64(
        (((((x316) as u8) as u64).wrapping_add((((x282) as u8) as u64)))
            .wrapping_add(((((x304) as u8) as u64).wrapping_add(x284)))),
        ((((x340) as u8) as u64).wrapping_add(x320)),
        (((x352) as u8) as u64),
    );
    let (x356, x355) = mul_u64(x5, 0xc84ee012b39bf21u64);
    let (x358, x357) = mul_u64(x5, 0x3fb05b7a28266895u64);
    let (x360, x359) = mul_u64(x5, 0xd40d49174aab1cc5u64);
    let (x362, x361) = mul_u64(x5, 0xbc3e483afcb82947u64);
    let (x364, x363) = mul_u64(x5, 0xff3d81e5df1aa419u64);
    let (x366, x365) = mul_u64(x5, 0x2d319b2419b409a9u64);
    let (x367, x368) = add_u64(x366, x363, 0x0u64);
    let (x369, x370) = add_u64(x364, x361, (((x368) as u8) as u64));
    let (x371, x372) = add_u64(x362, x359, (((x370) as u8) as u64));
    let (x373, x374) = add_u64(x360, x357, (((x372) as u8) as u64));
    let (x375, x376) = add_u64(x358, x355, (((x374) as u8) as u64));
    let (x377, x378) = add_u64(x343, x365, 0x0u64);
    let (x379, x380) = add_u64(x345, x367, (((x378) as u8) as u64));
    let (x381, x382) = add_u64(x347, x369, (((x380) as u8) as u64));
    let (x383, x384) = add_u64(x349, x371, (((x382) as u8) as u64));
    let (x385, x386) = add_u64(x351, x373, (((x384) as u8) as u64));
    let (x387, x388) = add_u64(x353, x375, (((x386) as u8) as u64));
    let (_, x389) = mul_u64(x377, 0x6ed46089e88fdc45u64);
    let (x392, x391) = mul_u64(x389, 0xffffffffffffffffu64);
    let (x394, x393) = mul_u64(x389, 0xffffffffffffffffu64);
    let (x396, x395) = mul_u64(x389, 0xffffffffffffffffu64);
    let (x398, x397) = mul_u64(x389, 0xc7634d81f4372ddfu64);
    let (x400, x399) = mul_u64(x389, 0x581a0db248b0a77au64);
    let (x402, x401) = mul_u64(x389, 0xecec196accc52973u64);
    let (x403, x404) = add_u64(x402, x399, 0x0u64);
    let (x405, x406) = add_u64(x400, x397, (((x404) as u8) as u64));
    let (x407, x408) = add_u64(x398, x395, (((x406) as u8) as u64));
    let (x409, x410) = add_u64(x396, x393, (((x408) as u8) as u64));
    let (x411, x412) = add_u64(x394, x391, (((x410) as u8) as u64));
    let (_, x414) = add_u64(x377, x401, 0x0u64);
    let (x415, x416) = add_u64(x379, x403, (((x414) as u8) as u64));
    let (x417, x418) = add_u64(x381, x405, (((x416) as u8) as u64));
    let (x419, x420) = add_u64(x383, x407, (((x418) as u8) as u64));
    let (x421, x422) = add_u64(x385, x409, (((x420) as u8) as u64));
    let (x423, x424) = add_u64(x387, x411, (((x422) as u8) as u64));
    let (x425, x426) = add_u64(
        (((((x388) as u8) as u64).wrapping_add((((x354) as u8) as u64)))
            .wrapping_add(((((x376) as u8) as u64).wrapping_add(x356)))),
        ((((x412) as u8) as u64).wrapping_add(x392)),
        (((x424) as u8) as u64),
    );
    let (x427, x428) = sub_u64(x415, 0xecec196accc52973u64, 0x0u64);
    let (x429, x430) = sub_u64(x417, 0x581a0db248b0a77au64, (((x428) as u8) as u64));
    let (x431, x432) = sub_u64(x419, 0xc7634d81f4372ddfu64, (((x430) as u8) as u64));
    let (x433, x434) = sub_u64(x421, 0xffffffffffffffffu64, (((x432) as u8) as u64));
    let (x435, x436) = sub_u64(x423, 0xffffffffffffffffu64, (((x434) as u8) as u64));
    let (x437, x438) = sub_u64(x425, 0xffffffffffffffffu64, (((x436) as u8) as u64));
    let (_, x440) = sub_u64((((x426) as u8) as u64), 0x0u64, (((x438) as u8) as u64));
    let x441 = cmovznz_u64(((x440) as u8), x427, x415);
    let x442 = cmovznz_u64(((x440) as u8), x429, x417);
    let x443 = cmovznz_u64(((x440) as u8), x431, x419);
    let x444 = cmovznz_u64(((x440) as u8), x433, x421);
    let x445 = cmovznz_u64(((x440) as u8), x435, x423);
    let x446 = cmovznz_u64(((x440) as u8), x437, x425);
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    out1[0] = x441;
    out1[1] = x442;
    out1[2] = x443;
    out1[3] = x444;
    out1[4] = x445;
    out1[5] = x446;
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

///
pub(crate) fn fe_inv(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let mut out1: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t0: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t1: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t2: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t3: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t4: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t5: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t6: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t7: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t8: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut t9: Montgomery_Domain_Field_Element = [0u64; 6];
    let mut xx: Montgomery_Domain_Field_Element = *arg1;
    t3 = fe_square(arg1);
    t1 = fe_mul(arg1, &t3);
    t0 = fe_mul(&t3, &t1);
    t2 = fe_mul(&t3, &t0);
    t4 = fe_mul(&t3, &t2);
    out1 = fe_mul(&t3, &t4);
    t5 = fe_mul(&t3, &out1);
    t3 = fe_mul(&t3, &t5);
    t6 = fe_square(&t3);
    t6 = fe_mul(&xx, &t6);
    t8 = fe_pow2k(&t6, 2);
    t7 = fe_pow2k(&t8, 2);
    t9 = fe_pow2k(&t7, 3);
    t8 = fe_mul(&t8, &t9);
    t8 = fe_pow2k(&t8, 7);
    t7 = fe_mul(&t7, &t8);
    t8 = fe_pow2k(&t7, 15);
    t7 = fe_mul(&t7, &t8);
    t8 = fe_pow2k(&t7, 30);
    t7 = fe_mul(&t7, &t8);
    t7 = fe_mul(&t3, &t7);
    t8 = fe_pow2k(&t7, 64);
    t8 = fe_mul(&t7, &t8);
    t8 = fe_pow2k(&t8, 64);
    t7 = fe_mul(&t7, &t8);
    t7 = fe_pow2k(&t7, 2);
    t7 = fe_mul(&t1, &t7);
    t7 = fe_pow2k(&t7, 6);
    t7 = fe_mul(&t2, &t7);
    t7 = fe_pow2k(&t7, 3);
    t7 = fe_mul(&t1, &t7);
    t7 = fe_pow2k(&t7, 7);
    t7 = fe_mul(&t5, &t7);
    t7 = fe_pow2k(&t7, 6);
    t7 = fe_mul(&t5, &t7);
    t7 = fe_square(&t7);
    t7 = fe_mul(&xx, &t7);
    t7 = fe_pow2k(&t7, 11);
    t7 = fe_mul(&t6, &t7);
    t7 = fe_pow2k(&t7, 2);
    t7 = fe_mul(&xx, &t7);
    t7 = fe_pow2k(&t7, 8);
    t7 = fe_mul(&t5, &t7);
    t7 = fe_pow2k(&t7, 2);
    t7 = fe_mul(&t1, &t7);
    t7 = fe_pow2k(&t7, 6);
    t7 = fe_mul(&out1, &t7);
    t7 = fe_pow2k(&t7, 4);
    t7 = fe_mul(&t2, &t7);
    t7 = fe_pow2k(&t7, 6);
    t6 = fe_mul(&t6, &t7);
    t6 = fe_pow2k(&t6, 5);
    t6 = fe_mul(&out1, &t6);
    t6 = fe_pow2k(&t6, 10);
    t6 = fe_mul(&t5, &t6);
    t6 = fe_pow2k(&t6, 9);
    t5 = fe_mul(&t5, &t6);
    t5 = fe_pow2k(&t5, 4);
    t5 = fe_mul(&out1, &t5);
    t5 = fe_pow2k(&t5, 6);
    t4 = fe_mul(&t4, &t5);
    t4 = fe_pow2k(&t4, 3);
    t4 = fe_mul(&xx, &t4);
    t4 = fe_pow2k(&t4, 7);
    t4 = fe_mul(&out1, &t4);
    t4 = fe_pow2k(&t4, 7);
    t4 = fe_mul(&t0, &t4);
    t4 = fe_pow2k(&t4, 5);
    t4 = fe_mul(&t2, &t4);
    t4 = fe_pow2k(&t4, 5);
    t3 = fe_mul(&t3, &t4);
    t3 = fe_pow2k(&t3, 5);
    t3 = fe_mul(&out1, &t3);
    t3 = fe_pow2k(&t3, 4);
    t3 = fe_mul(&out1, &t3);
    t3 = fe_pow2k(&t3, 5);
    t2 = fe_mul(&t2, &t3);
    t2 = fe_pow2k(&t2, 3);
    t2 = fe_mul(&t1, &t2);
    t2 = fe_pow2k(&t2, 7);
    t2 = fe_mul(&t1, &t2);
    t2 = fe_pow2k(&t2, 6);
    t2 = fe_mul(&out1, &t2);
    t2 = fe_pow2k(&t2, 4);
    t2 = fe_mul(&t0, &t2);
    t2 = fe_pow2k(&t2, 3);
    t2 = fe_mul(&t1, &t2);
    t2 = fe_pow2k(&t2, 4);
    t2 = fe_mul(&t1, &t2);
    t2 = fe_pow2k(&t2, 4);
    t1 = fe_mul(&t1, &t2);
    t1 = fe_pow2k(&t1, 6);
    t1 = fe_mul(&t0, &t1);
    t1 = fe_pow2k(&t1, 5);
    t0 = fe_mul(&t0, &t1);
    t0 = fe_pow2k(&t0, 6);
    out1 = fe_mul(&out1, &t0);
    out1 = fe_square(&out1);
    out1 = fe_mul(&xx, &out1);
    out1 = fe_pow2k(&out1, 4);
    out1 = fe_mul(&xx, &out1);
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
    fe_clear(&mut xx);
    return out1;
}

const TWO_256: Montgomery_Domain_Field_Element = [
    17975668497346362272,
    12895982994901192340,
    1913828944324294218,
    902107514168524577,
    1374695839762142861,
    12098342389602539653,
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
    while i < 6 {
        let sub = sub_u64(
            if i == 0 {
                ELL[0].wrapping_sub(1)
            } else {
                ELL[i]
            },
            read_u64_be(&arg1[(5 - i) * 8..]),
            borrow,
        );
        borrow = sub.1;
        i += 1;
    }
    return borrow == 0;
}

fn fe_unchecked_set_saturated(arg1: &[u8]) -> Non_Montgomery_Domain_Field_Element {
    let mut out1: Non_Montgomery_Domain_Field_Element = [0u64; 6];
    let mut i: usize = 0;
    while i < 6 {
        out1[i] = read_u64_be(&arg1[(5 - i) * 8..]);
        i += 1;
    }
    return out1;
}

fn fe_unchecked_set(arg1: &[u8]) -> Montgomery_Domain_Field_Element {
    let mut arg1_384 = [0u8; 48];
    let len = arg1.len();
    let mut i: usize = 0;
    while i < len {
        arg1_384[48 - len + i] = arg1[i];
        i += 1;
    }
    let tmp = fe_unchecked_set_saturated(&arg1_384);
    let out1 = fe_to_montgomery(&tmp);
    let mut tmp2 = tmp;
    let mut k: usize = 0;
    while k < 6 {
        tmp2[k] = 0;
        k += 1;
    }
    std::hint::black_box(&tmp2);
    return out1;
}

/// fe_from_bytes decodes a big-endian scalar, reducing modulo the curve order, and returns (value, did_reduce).
pub(crate) fn fe_from_bytes(arg1: &[u8]) -> (Montgomery_Domain_Field_Element, bool) {
    assert!(arg1.len() <= 64, "p384r1: invalid scalar input buffer");
    let mut is_canonical = false;
    let s_len = arg1.len();
    let out1: Montgomery_Domain_Field_Element;
    if s_len < 48 {
        out1 = fe_unchecked_set(arg1);
        is_canonical = true;
    } else if s_len == 48 {
        let tmp = fe_unchecked_set_saturated(arg1);
        let mut reduced: Non_Montgomery_Domain_Field_Element = [0u64; 6];
        let mut borrow: u64 = 0;
        let mut i: usize = 0;
        while i < 6 {
            let sub = sub_u64(tmp[i], ELL[i], borrow);
            reduced[i] = sub.0;
            borrow = sub.1;
            i += 1;
        }
        let need_reduced = crate::subtle::eq0_u64(borrow);
        let mask: u64 = 0u64.wrapping_sub(need_reduced);
        let mut selected: Non_Montgomery_Domain_Field_Element = [0u64; 6];
        i = 0;
        while i < 6 {
            selected[i] = (mask & reduced[i]) | ((!mask) & tmp[i]);
            i += 1;
        }
        out1 = fe_to_montgomery(&selected);
        is_canonical = need_reduced == 0;
        let mut tmp2 = tmp;
        let mut red2 = reduced;
        let mut sel2 = selected;
        i = 0;
        while i < 6 {
            tmp2[i] = 0;
            red2[i] = 0;
            sel2[i] = 0;
            i += 1;
        }
        std::hint::black_box(&tmp2);
        std::hint::black_box(&red2);
        std::hint::black_box(&sel2);
    } else {
        let mut src_512 = [0u8; 64];
        let mut i: usize = 0;
        while i < s_len {
            src_512[64 - s_len + i] = arg1[i];
            i += 1;
        }
        let a = fe_unchecked_set(&src_512[32..]);
        let mut b = fe_unchecked_set(&src_512[..32]);
        b = fe_mul(&b, &TWO_256);
        let acc = fe_add(&a, &b);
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
pub(crate) fn fe_to_bytes(arg1: &Montgomery_Domain_Field_Element) -> [u8; 48] {
    let tmp = fe_from_montgomery(arg1);
    let mut out1 = [0u8; 48];
    write_u64_be(&mut out1[40..], tmp[0]);
    write_u64_be(&mut out1[32..], tmp[1]);
    write_u64_be(&mut out1[24..], tmp[2]);
    write_u64_be(&mut out1[16..], tmp[3]);
    write_u64_be(&mut out1[8..], tmp[4]);
    write_u64_be(&mut out1[0..], tmp[5]);
    let mut tmp2 = tmp;
    let mut i: usize = 0;
    while i < 6 {
        tmp2[i] = 0;
        i += 1;
    }
    std::hint::black_box(&tmp2);
    return out1;
}
