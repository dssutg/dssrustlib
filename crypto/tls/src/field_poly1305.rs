// The BSD 1-Clause License (BSD-1-Clause)
// Copyright (c) 2015-2020 the fiat-crypto authors (see the AUTHORS file) All rights reserved.
// Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:
// 1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.
// THIS SOFTWARE IS PROVIDED BY THE fiat-crypto authors "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL Berkeley Software Design, Inc. BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

// This module provides arithmetic on the field Z/(2^130 - 5) using unsaturated 64-bit integer arithmetic.
// All wrapping arithmetic is explicit.

// Loose_Field_Element is an unreduced field element in three limbs.
pub(crate) type Loose_Field_Element = [u64; 3];
// Tight_Field_Element is a reduced field element in three limbs.
pub(crate) type Tight_Field_Element = [u64; 3];

fn mul_u64(x: u64, y: u64) -> (u64, u64) {
    let prod = (x as u128) * (y as u128);
    let hi = (prod >> 64) as u64;
    let lo = prod as u64;
    return (hi, lo);
}

fn add_u64(x: u64, y: u64, carry: u64) -> (u64, u64) {
    let a = x.wrapping_add(y);
    let c1 = if a < x { 1u64 } else { 0u64 };
    let b = a.wrapping_add(carry);
    let c2 = if b < a { 1u64 } else { 0u64 };
    return (b, c1 | c2);
}

// cmovznz_u64 returns arg3 if ctrl == 1, arg2 if ctrl == 0, in constant time.
fn cmovznz_u64(ctrl: u8, arg2: u64, arg3: u64) -> u64 {
    let x1 = (ctrl as u64).wrapping_mul(u64::MAX);
    let x2 = (x1 & arg3) | ((!x1) & arg2);
    return x2;
}

// zero_u8 is the safe zeroing stand-in for `crypto.zero_explicit`.
fn zero_u8(data: &mut [u8]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

// get_u64le reads a little-endian u64 from the first eight bytes.
fn get_u64le(data: &[u8]) -> u64 {
    let mut v = 0u64;
    let mut i = 0usize;
    while i < 8 {
        v |= (data[i] as u64) << (i * 8);
        i += 1;
    }
    return v;
}

// put_u64le writes a little-endian u64 to the first eight bytes.
fn put_u64le(data: &mut [u8], v: u64) {
    let mut i = 0usize;
    while i < 8 {
        data[i] = ((v >> (i * 8)) & 0xff) as u8;
        i += 1;
    }
    return;
}

// addcarryx_u44 adds with carry into a 44-bit limb.
fn addcarryx_u44(arg1: u8, arg2: u64, arg3: u64) -> (u64, u8) {
    let x1 = (arg1 as u64).wrapping_add(arg2).wrapping_add(arg3);
    let x2 = x1 & 0xfffffffffff;
    let x3 = (x1 >> 44) as u8;
    return (x2, x3);
}

// subborrowx_u44 subtracts with borrow from a 44-bit limb.
fn subborrowx_u44(arg1: u8, arg2: u64, arg3: u64) -> (u64, u8) {
    let x1 = (arg2 as i64)
        .wrapping_sub(arg1 as i64)
        .wrapping_sub(arg3 as i64);
    let x2 = (x1 >> 44) as i8;
    let x3 = (x1 as u64) & 0xfffffffffff;
    let out2 = 0u8.wrapping_sub(x2 as u8);
    return (x3, out2);
}

// addcarryx_u43 adds with carry into a 43-bit limb.
fn addcarryx_u43(arg1: u8, arg2: u64, arg3: u64) -> (u64, u8) {
    let x1 = (arg1 as u64).wrapping_add(arg2).wrapping_add(arg3);
    let x2 = x1 & 0x7ffffffffff;
    let x3 = (x1 >> 43) as u8;
    return (x2, x3);
}

// subborrowx_u43 subtracts with borrow from a 43-bit limb.
fn subborrowx_u43(arg1: u8, arg2: u64, arg3: u64) -> (u64, u8) {
    let x1 = (arg2 as i64)
        .wrapping_sub(arg1 as i64)
        .wrapping_sub(arg3 as i64);
    let x2 = (x1 >> 43) as i8;
    let x3 = (x1 as u64) & 0x7ffffffffff;
    let out2 = 0u8.wrapping_sub(x2 as u8);
    return (x3, out2);
}

// fe_carry_mul computes out1 = arg1 * arg2 mod p.
pub(crate) fn fe_carry_mul(
    out1: &mut Tight_Field_Element,
    arg1: &Loose_Field_Element,
    arg2: &Loose_Field_Element,
) {
    let p1 = mul_u64(arg1[2], arg2[2].wrapping_mul(0x5));
    let x2 = p1.0;
    let x1 = p1.1;
    let p2 = mul_u64(arg1[2], arg2[1].wrapping_mul(0xa));
    let x4 = p2.0;
    let x3 = p2.1;
    let p3 = mul_u64(arg1[1], arg2[2].wrapping_mul(0xa));
    let x6 = p3.0;
    let x5 = p3.1;
    let p4 = mul_u64(arg1[2], arg2[0]);
    let x8 = p4.0;
    let x7 = p4.1;
    let p5 = mul_u64(arg1[1], arg2[1].wrapping_mul(0x2));
    let x10 = p5.0;
    let x9 = p5.1;
    let p6 = mul_u64(arg1[1], arg2[0]);
    let x12 = p6.0;
    let x11 = p6.1;
    let p7 = mul_u64(arg1[0], arg2[2]);
    let x14 = p7.0;
    let x13 = p7.1;
    let p8 = mul_u64(arg1[0], arg2[1]);
    let x16 = p8.0;
    let x15 = p8.1;
    let p9 = mul_u64(arg1[0], arg2[0]);
    let x18 = p9.0;
    let x17 = p9.1;
    let s1 = add_u64(x5, x3, 0);
    let x19 = s1.0;
    let x20 = s1.1;
    let s2 = add_u64(x6, x4, x20 as u8 as u64);
    let x21 = s2.0;
    let s3 = add_u64(x17, x19, 0);
    let x23 = s3.0;
    let x24 = s3.1;
    let s4 = add_u64(x18, x21, x24 as u8 as u64);
    let x25 = s4.0;
    let x27 = (x23 >> 44) | ((x25 << 20) & 0xffffffffffffffff);
    let x28 = x23 & 0xfffffffffff;
    let s5 = add_u64(x9, x7, 0);
    let x29 = s5.0;
    let x30 = s5.1;
    let s6 = add_u64(x10, x8, x30 as u8 as u64);
    let x31 = s6.0;
    let s7 = add_u64(x13, x29, 0);
    let x33 = s7.0;
    let x34 = s7.1;
    let s8 = add_u64(x14, x31, x34 as u8 as u64);
    let x35 = s8.0;
    let s9 = add_u64(x11, x1, 0);
    let x37 = s9.0;
    let x38 = s9.1;
    let s10 = add_u64(x12, x2, x38 as u8 as u64);
    let x39 = s10.0;
    let s11 = add_u64(x15, x37, 0);
    let x41 = s11.0;
    let x42 = s11.1;
    let s12 = add_u64(x16, x39, x42 as u8 as u64);
    let x43 = s12.0;
    let s13 = add_u64(x27, x41, 0);
    let x45 = s13.0;
    let x46 = s13.1;
    let x47 = (x46 as u8 as u64).wrapping_add(x43);
    let x48 = (x45 >> 43) | ((x47 << 21) & 0xffffffffffffffff);
    let x49 = x45 & 0x7ffffffffff;
    let s14 = add_u64(x48, x33, 0);
    let x50 = s14.0;
    let x51 = s14.1;
    let x52 = (x51 as u8 as u64).wrapping_add(x35);
    let x53 = (x50 >> 43) | ((x52 << 21) & 0xffffffffffffffff);
    let x54 = x50 & 0x7ffffffffff;
    let x55 = x53.wrapping_mul(0x5);
    let x56 = x28.wrapping_add(x55);
    let x57 = x56 >> 44;
    let x58 = x56 & 0xfffffffffff;
    let x59 = x57.wrapping_add(x49);
    let x60 = (x59 >> 43) as u8;
    let x61 = x59 & 0x7ffffffffff;
    let x62 = (x60 as u64).wrapping_add(x54);
    out1[0] = x58;
    out1[1] = x61;
    out1[2] = x62;
    return;
}

// fe_carry_square computes out1 = arg1^2 mod p.
pub(crate) fn fe_carry_square(out1: &mut Tight_Field_Element, arg1: &Loose_Field_Element) {
    let x1 = arg1[2].wrapping_mul(0x5);
    let x2 = x1.wrapping_mul(0x2);
    let x3 = arg1[2].wrapping_mul(0x2);
    let x4 = arg1[1].wrapping_mul(0x2);
    let p1 = mul_u64(arg1[2], x1);
    let x6 = p1.0;
    let x5 = p1.1;
    let p2 = mul_u64(arg1[1], x2.wrapping_mul(0x2));
    let x8 = p2.0;
    let x7 = p2.1;
    let p3 = mul_u64(arg1[1], arg1[1].wrapping_mul(0x2));
    let x10 = p3.0;
    let x9 = p3.1;
    let p4 = mul_u64(arg1[0], x3);
    let x12 = p4.0;
    let x11 = p4.1;
    let p5 = mul_u64(arg1[0], x4);
    let x14 = p5.0;
    let x13 = p5.1;
    let p6 = mul_u64(arg1[0], arg1[0]);
    let x16 = p6.0;
    let x15 = p6.1;
    let s1 = add_u64(x15, x7, 0);
    let x17 = s1.0;
    let x18 = s1.1;
    let s2 = add_u64(x16, x8, x18 as u8 as u64);
    let x19 = s2.0;
    let x21 = (x17 >> 44) | ((x19 << 20) & 0xffffffffffffffff);
    let x22 = x17 & 0xfffffffffff;
    let s3 = add_u64(x11, x9, 0);
    let x23 = s3.0;
    let x24 = s3.1;
    let s4 = add_u64(x12, x10, x24 as u8 as u64);
    let x25 = s4.0;
    let s5 = add_u64(x13, x5, 0);
    let x27 = s5.0;
    let x28 = s5.1;
    let s6 = add_u64(x14, x6, x28 as u8 as u64);
    let x29 = s6.0;
    let s7 = add_u64(x21, x27, 0);
    let x31 = s7.0;
    let x32 = s7.1;
    let x33 = (x32 as u8 as u64).wrapping_add(x29);
    let x34 = (x31 >> 43) | ((x33 << 21) & 0xffffffffffffffff);
    let x35 = x31 & 0x7ffffffffff;
    let s8 = add_u64(x34, x23, 0);
    let x36 = s8.0;
    let x37 = s8.1;
    let x38 = (x37 as u8 as u64).wrapping_add(x25);
    let x39 = (x36 >> 43) | ((x38 << 21) & 0xffffffffffffffff);
    let x40 = x36 & 0x7ffffffffff;
    let x41 = x39.wrapping_mul(0x5);
    let x42 = x22.wrapping_add(x41);
    let x43 = x42 >> 44;
    let x44 = x42 & 0xfffffffffff;
    let x45 = x43.wrapping_add(x35);
    let x46 = (x45 >> 43) as u8;
    let x47 = x45 & 0x7ffffffffff;
    let x48 = (x46 as u64).wrapping_add(x40);
    out1[0] = x44;
    out1[1] = x47;
    out1[2] = x48;
    return;
}

// fe_carry reduces a loose element into the tight representation.
pub(crate) fn fe_carry(out1: &mut Tight_Field_Element, arg1: &Loose_Field_Element) {
    let x1 = arg1[0];
    let x2 = (x1 >> 44).wrapping_add(arg1[1]);
    let x3 = (x2 >> 43).wrapping_add(arg1[2]);
    let x4 = (x1 & 0xfffffffffff).wrapping_add((x3 >> 43).wrapping_mul(0x5));
    let x5 = ((x4 >> 44) as u8 as u64).wrapping_add(x2 & 0x7ffffffffff);
    let x6 = x4 & 0xfffffffffff;
    let x7 = x5 & 0x7ffffffffff;
    let x8 = ((x5 >> 43) as u8 as u64).wrapping_add(x3 & 0x7ffffffffff);
    out1[0] = x6;
    out1[1] = x7;
    out1[2] = x8;
    return;
}

// fe_add computes out1 = arg1 + arg2 as a loose element.
pub(crate) fn fe_add(
    out1: &mut Loose_Field_Element,
    arg1: &Tight_Field_Element,
    arg2: &Tight_Field_Element,
) {
    out1[0] = arg1[0].wrapping_add(arg2[0]);
    out1[1] = arg1[1].wrapping_add(arg2[1]);
    out1[2] = arg1[2].wrapping_add(arg2[2]);
    return;
}

// fe_sub computes out1 = arg1 - arg2 as a loose element.
pub(crate) fn fe_sub(
    out1: &mut Loose_Field_Element,
    arg1: &Tight_Field_Element,
    arg2: &Tight_Field_Element,
) {
    out1[0] = 0x1ffffffffff6u64
        .wrapping_add(arg1[0])
        .wrapping_sub(arg2[0]);
    out1[1] = 0xffffffffffeu64.wrapping_add(arg1[1]).wrapping_sub(arg2[1]);
    out1[2] = 0xffffffffffeu64.wrapping_add(arg1[2]).wrapping_sub(arg2[2]);
    return;
}

// fe_opp computes out1 = -arg1 as a loose element.
pub(crate) fn fe_opp(out1: &mut Loose_Field_Element, arg1: &Tight_Field_Element) {
    out1[0] = 0x1ffffffffff6u64.wrapping_sub(arg1[0]);
    out1[1] = 0xffffffffffeu64.wrapping_sub(arg1[1]);
    out1[2] = 0xffffffffffeu64.wrapping_sub(arg1[2]);
    return;
}

// fe_cond_assign copies arg1 into out1 if arg2 is true.
pub(crate) fn fe_cond_assign(
    out1: &mut Tight_Field_Element,
    arg1: &Tight_Field_Element,
    arg2: bool,
) {
    let x1 = cmovznz_u64(arg2 as u8, out1[0], arg1[0]);
    let x2 = cmovznz_u64(arg2 as u8, out1[1], arg1[1]);
    let x3 = cmovznz_u64(arg2 as u8, out1[2], arg1[2]);
    out1[0] = x1;
    out1[1] = x2;
    out1[2] = x3;
    return;
}

// fe_to_bytes serializes a tight element to its low 17 bytes.
pub(crate) fn fe_to_bytes(out1: &mut [u8; 32], arg1: &Tight_Field_Element) {
    let b1 = subborrowx_u44(0, arg1[0], 0xffffffffffb);
    let x1 = b1.0;
    let x2 = b1.1;
    let b2 = subborrowx_u43(x2, arg1[1], 0x7ffffffffff);
    let x3 = b2.0;
    let x4 = b2.1;
    let b3 = subborrowx_u43(x4, arg1[2], 0x7ffffffffff);
    let x5 = b3.0;
    let x6 = b3.1;
    let x7 = cmovznz_u64(x6, 0, u64::MAX);
    let a1 = addcarryx_u44(0, x1, x7 & 0xffffffffffb);
    let x8 = a1.0;
    let x9 = a1.1;
    let a2 = addcarryx_u43(x9, x3, x7 & 0x7ffffffffff);
    let x10 = a2.0;
    let x11 = a2.1;
    let a3 = addcarryx_u43(x11, x5, x7 & 0x7ffffffffff);
    let x12 = a3.0;
    let _ = a3.1;
    let x14 = x12 << 7;
    let x15 = x10 << 4;
    let x16 = (x8 as u8) & 0xff;
    let x17 = x8 >> 8;
    let x18 = (x17 as u8) & 0xff;
    let x19 = x17 >> 8;
    let x20 = (x19 as u8) & 0xff;
    let x21 = x19 >> 8;
    let x22 = (x21 as u8) & 0xff;
    let x23 = x21 >> 8;
    let x24 = (x23 as u8) & 0xff;
    let x25 = ((x23 >> 8) & 0xff) as u8;
    let x26 = x15.wrapping_add(x25 as u64);
    let x27 = (x26 & 0xff) as u8;
    let x28 = x26 >> 8;
    let x29 = (x28 & 0xff) as u8;
    let x30 = x28 >> 8;
    let x31 = (x30 & 0xff) as u8;
    let x32 = x30 >> 8;
    let x33 = (x32 & 0xff) as u8;
    let x34 = x32 >> 8;
    let x35 = (x34 & 0xff) as u8;
    let x36 = ((x34 >> 8) & 0xff) as u8;
    let x37 = x14.wrapping_add(x36 as u64);
    let x38 = (x37 & 0xff) as u8;
    let x39 = x37 >> 8;
    let x40 = (x39 & 0xff) as u8;
    let x41 = x39 >> 8;
    let x42 = (x41 & 0xff) as u8;
    let x43 = x41 >> 8;
    let x44 = (x43 & 0xff) as u8;
    let x45 = x43 >> 8;
    let x46 = (x45 & 0xff) as u8;
    let x47 = x45 >> 8;
    let x48 = (x47 & 0xff) as u8;
    let x49 = ((x47 >> 8) & 0xff) as u8;
    out1[0] = x16;
    out1[1] = x18;
    out1[2] = x20;
    out1[3] = x22;
    out1[4] = x24;
    out1[5] = x27;
    out1[6] = x29;
    out1[7] = x31;
    out1[8] = x33;
    out1[9] = x35;
    out1[10] = x38;
    out1[11] = x40;
    out1[12] = x42;
    out1[13] = x44;
    out1[14] = x46;
    out1[15] = x48;
    out1[16] = x49;
    return;
}

// fe_from_bytes_wide deserializes the first 17 bytes of arg1 into a tight element.
fn fe_from_bytes_wide(out1: &mut Tight_Field_Element, arg1: &[u8; 32]) {
    let x1 = (arg1[16] as u64) << 41;
    let x2 = (arg1[15] as u64) << 33;
    let x3 = (arg1[14] as u64) << 25;
    let x4 = (arg1[13] as u64) << 17;
    let x5 = (arg1[12] as u64) << 9;
    let x6 = (arg1[11] as u64).wrapping_mul(0x2);
    let x7 = (arg1[10] as u64) << 36;
    let x8 = (arg1[9] as u64) << 28;
    let x9 = (arg1[8] as u64) << 20;
    let x10 = (arg1[7] as u64) << 12;
    let x11 = (arg1[6] as u64) << 4;
    let x12 = (arg1[5] as u64) << 40;
    let x13 = (arg1[4] as u64) << 32;
    let x14 = (arg1[3] as u64) << 24;
    let x15 = (arg1[2] as u64) << 16;
    let x16 = (arg1[1] as u64) << 8;
    let x17 = arg1[0];
    let x18 = x16.wrapping_add(x17 as u64);
    let x19 = x15.wrapping_add(x18);
    let x20 = x14.wrapping_add(x19);
    let x21 = x13.wrapping_add(x20);
    let x22 = x12.wrapping_add(x21);
    let x23 = x22 & 0xfffffffffff;
    let x24 = ((x22 >> 44) & 0xff) as u8;
    let x25 = x11.wrapping_add(x24 as u64);
    let x26 = x10.wrapping_add(x25);
    let x27 = x9.wrapping_add(x26);
    let x28 = x8.wrapping_add(x27);
    let x29 = x7.wrapping_add(x28);
    let x30 = x29 & 0x7ffffffffff;
    let x31 = ((x29 >> 43) & 0xff) as u8;
    let x32 = x6.wrapping_add(x31 as u64);
    let x33 = x5.wrapping_add(x32);
    let x34 = x4.wrapping_add(x33);
    let x35 = x3.wrapping_add(x34);
    let x36 = x2.wrapping_add(x35);
    let x37 = x1.wrapping_add(x36);
    out1[0] = x23;
    out1[1] = x30;
    out1[2] = x37;
    return;
}

// fe_relax copies a tight element into loose form.
pub(crate) fn fe_relax(out1: &mut Loose_Field_Element, arg1: &Tight_Field_Element) {
    out1[0] = arg1[0];
    out1[1] = arg1[1];
    out1[2] = arg1[2];
    return;
}

// fe_from_bytes deserializes a 16-byte block, setting bit 128 from `hibit`.
pub(crate) fn fe_from_bytes(out1: &mut Tight_Field_Element, arg1: &[u8], hibit: u8) {
    assert!(arg1.len() == 16, "poly1305: invalid field element size");
    let lo = get_u64le(&arg1[0..8]);
    let hi = get_u64le(&arg1[8..16]);
    out1[0] = lo & 0xfffffffffff;
    out1[1] = ((lo >> 44) | (hi << 20)) & 0x7ffffffffff;
    out1[2] = ((hi >> 23) & 0x7ffffffffff) | ((hibit as u64) << 41);
    return;
}

// fe_from_u64s serializes lo/hi to bytes and deserializes into a tight element, used to derive the clamped Poly1305 r value.
pub(crate) fn fe_from_u64s(out1: &mut Tight_Field_Element, lo: u64, hi: u64) {
    let mut tmp = [0u8; 32];
    put_u64le(&mut tmp[0..8], lo);
    put_u64le(&mut tmp[8..16], hi);
    fe_from_bytes_wide(out1, &tmp);
    zero_u8(&mut tmp);
    return;
}

// fe_zero sets a tight element to zero.
pub(crate) fn fe_zero(out1: &mut Tight_Field_Element) {
    out1[0] = 0;
    out1[1] = 0;
    out1[2] = 0;
    return;
}

// fe_set copies one tight element into another.
pub(crate) fn fe_set(out1: &mut Tight_Field_Element, arg1: &Tight_Field_Element) {
    out1[0] = arg1[0];
    out1[1] = arg1[1];
    out1[2] = arg1[2];
    return;
}

// fe_cond_swap swaps out1 and out2 if arg1 is true, in constant time.
pub(crate) fn fe_cond_swap(
    out1: &mut Tight_Field_Element,
    out2: &mut Tight_Field_Element,
    arg1: bool,
) {
    let mask = (arg1 as u64).wrapping_mul(u64::MAX);
    let x = (out1[0] ^ out2[0]) & mask;
    let x1 = out1[0] ^ x;
    let y1 = out2[0] ^ x;
    let x = (out1[1] ^ out2[1]) & mask;
    let x2 = out1[1] ^ x;
    let y2 = out2[1] ^ x;
    let x = (out1[2] ^ out2[2]) & mask;
    let x3 = out1[2] ^ x;
    let y3 = out2[2] ^ x;
    out1[0] = x1;
    out2[0] = y1;
    out1[1] = x2;
    out2[1] = y2;
    out1[2] = x3;
    out2[2] = y3;
    return;
}
