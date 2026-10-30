// Package dxt is a pure Odin rewrite of the DXT1/DXT5 (BC1/BC3) and
// BC4/BC5 block compressors from stb_dxt.h v1.12 by Sean Barrett,
// released under the MIT / public-domain licenses.
//
// Every compressor consumes exactly one 4x4 block of source pixels and
// returns the fixed-size encoded block. Larger images must be tiled
// into 4x4 blocks (and padded to a multiple of 4 on each axis) before
// compressing; these procedures neither pad nor require context.state.
//
//   Procedure              Source                              Output
//   -------------------------------------------------------------
//   [compress_dxt1_block]  16 RGBA pixels (64 bytes, row-major)  8 bytes
//   [compress_dxt5_block]  16 RGBA pixels (64 bytes, row-major) 16 bytes
//   [compress_bc4_block]   16 single-channel pixels (16 bytes)   8 bytes
//   [compress_bc5_block]   16 {R,G} pairs (32 bytes)            16 bytes
//
// DXT1 does not store alpha. Its color path is identical regardless of
// the alpha byte, but the block-constandy detection compares all four
// bytes of every pixel, so the 16 alpha bytes must be equal (the
// reference library imposes the same requirement: "you must supply some
// constant alpha in the alpha channel"). DXT5 stores alpha separately,
// so its input alpha may vary freely.
//
// The reference implementation never emits a three-color (1-bit
// alpha) DXT1 block: endpoints are swapped so c0 >= c1 keeps all four
// colors active, flipping the index bits to stay consistent. This port
// preserves that behavior.
//
// The `HighQual` mode runs two color-refinement passes instead of one
// (the STB_DXT_HIGHQUAL flag); it is ~30-40% slower for slightly
// better quality. STB's `DITHER` bit is a no-op since v1.11 and is
// not exposed.
//
// Credit:
//
//	original encoder - Fabian "ryg" Giesen
//	port to C        - Sean Barrett
//	this Odin port   - the dssodinlib maintainers

// Mode controls the color-compression effort for DXT1/DXT5 blocks.
// The numeric values match the STB bit flags so existing constants
// keep working; Mode.HighQual is the STB_DXT_HIGHQUAL bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Mode {
    Normal = 0,
    // HighQual runs a second color-refinement pass after the first,
    // improving quality at the cost of roughly 30-40% more time.
    HighQual = 2,
}

// compress_dxt1_block compresses one 4x4 RGBA block of pixels into an
// 8-byte BC1 (DXT1) block. mode selects the color-quality effort.
// All 16 alpha bytes must be equal (see package docs).
pub fn compress_dxt1_block(src: &[u8], mode: Mode) -> [u8; 8] {
    assert!(
        src.len() >= 4 * 16,
        "dxt: DXT1 input needs 16 RGBA pixels (>= 64 bytes)"
    );
    compress_color_block(src, mode)
}

// compress_dxt5_block compresses one 4x4 RGBA block of pixels into a
// 16-byte BC3 (DXT5) block: an 8-byte BC4 alpha block first, then the
// color block on the alpha-blended-to-opaque source. The color always
// compresses as if the block were opaque, matching the reference.
pub fn compress_dxt5_block(src: &[u8], mode: Mode) -> [u8; 16] {
    assert!(
        src.len() >= 4 * 16,
        "dxt: DXT5 input needs 16 RGBA pixels (>= 64 bytes)"
    );
    let mut result = [0u8; 16];
    let alpha = compress_alpha_block(&src[3..], 4);
    result[0..8].copy_from_slice(&alpha);

    // Re-copy the color data with alpha forced opaque so the color
    // constancy test inside compress_color_block sees a constant alpha.
    let mut opaque = [0u8; 4 * 16];
    for i in 0..16 {
        opaque[i * 4 + 0] = src[i * 4 + 0];
        opaque[i * 4 + 1] = src[i * 4 + 1];
        opaque[i * 4 + 2] = src[i * 4 + 2];
        opaque[i * 4 + 3] = 255;
    }
    let color = compress_color_block(&opaque, mode);
    result[8..16].copy_from_slice(&color);
    result
}

// compress_bc4_block compresses one 4x4 single-channel block of pixels
// (16 bytes, one per pixel) into an 8-byte BC4 (also called ATI1)
// block. The source channel is conventionally the image's red channel.
pub fn compress_bc4_block(src: &[u8]) -> [u8; 8] {
    assert!(
        src.len() >= 16,
        "dxt: BC4 input needs 16 single-channel pixels"
    );
    compress_alpha_block(src, 1)
}

// compress_bc5_block compresses one 4x4 two-channel block of pixels
// (32 bytes: 16 {R, G} pairs) into a 16-byte BC5 (also called 3DC)
// block: the red channel block followed by the green channel block.
pub fn compress_bc5_block(src: &[u8]) -> [u8; 16] {
    assert!(
        src.len() >= 16 * 2,
        "dxt: BC5 input needs 16 RG pairs (>= 32 bytes)"
    );
    let mut result = [0u8; 16];
    let r = compress_alpha_block(src, 2);
    let g = compress_alpha_block(&src[1..], 2);
    result[0..8].copy_from_slice(&r);
    result[8..16].copy_from_slice(&g);
    result
}

// ---------------------------------------------------------------------------
// Optimal single-color endpoint tables.
//
// These map each possible 8-bit channel value to the optimal pair of
// 5/6-bit quantized endpoints {max, min} that can represent it through
// DXT-style interpolation (index 2 at 1/3 of the way from max to min).
// They are generated by the STB_DXT_GENERATE_TABLES block in the C
// original and transcribed verbatim.
// ---------------------------------------------------------------------------

#[rustfmt::skip]
static OMatch5: [[u8; 2]; 256] = [
    [  0,   0], [  0,   0], [  0,   1], [  0,   1], [  1,   0], [  1,   0], [  1,   0], [  1,   1],
    [  1,   1], [  1,   1], [  1,   2], [  0,   4], [  2,   1], [  2,   1], [  2,   1], [  2,   2],
    [  2,   2], [  2,   2], [  2,   3], [  1,   5], [  3,   2], [  3,   2], [  4,   0], [  3,   3],
    [  3,   3], [  3,   3], [  3,   4], [  3,   4], [  3,   4], [  3,   5], [  4,   3], [  4,   3],
    [  5,   2], [  4,   4], [  4,   4], [  4,   5], [  4,   5], [  5,   4], [  5,   4], [  5,   4],
    [  6,   3], [  5,   5], [  5,   5], [  5,   6], [  4,   8], [  6,   5], [  6,   5], [  6,   5],
    [  6,   6], [  6,   6], [  6,   6], [  6,   7], [  5,   9], [  7,   6], [  7,   6], [  8,   4],
    [  7,   7], [  7,   7], [  7,   7], [  7,   8], [  7,   8], [  7,   8], [  7,   9], [  8,   7],
    [  8,   7], [  9,   6], [  8,   8], [  8,   8], [  8,   9], [  8,   9], [  9,   8], [  9,   8],
    [  9,   8], [ 10,   7], [  9,   9], [  9,   9], [  9,  10], [  8,  12], [ 10,   9], [ 10,   9],
    [ 10,   9], [ 10,  10], [ 10,  10], [ 10,  10], [ 10,  11], [  9,  13], [ 11,  10], [ 11,  10],
    [ 12,   8], [ 11,  11], [ 11,  11], [ 11,  11], [ 11,  12], [ 11,  12], [ 11,  12], [ 11,  13],
    [ 12,  11], [ 12,  11], [ 13,  10], [ 12,  12], [ 12,  12], [ 12,  13], [ 12,  13], [ 13,  12],
    [ 13,  12], [ 13,  12], [ 14,  11], [ 13,  13], [ 13,  13], [ 13,  14], [ 12,  16], [ 14,  13],
    [ 14,  13], [ 14,  13], [ 14,  14], [ 14,  14], [ 14,  14], [ 14,  15], [ 13,  17], [ 15,  14],
    [ 15,  14], [ 16,  12], [ 15,  15], [ 15,  15], [ 15,  15], [ 15,  16], [ 15,  16], [ 15,  16],
    [ 15,  17], [ 16,  15], [ 16,  15], [ 17,  14], [ 16,  16], [ 16,  16], [ 16,  17], [ 16,  17],
    [ 17,  16], [ 17,  16], [ 17,  16], [ 18,  15], [ 17,  17], [ 17,  17], [ 17,  18], [ 16,  20],
    [ 18,  17], [ 18,  17], [ 18,  17], [ 18,  18], [ 18,  18], [ 18,  18], [ 18,  19], [ 17,  21],
    [ 19,  18], [ 19,  18], [ 20,  16], [ 19,  19], [ 19,  19], [ 19,  19], [ 19,  20], [ 19,  20],
    [ 19,  20], [ 19,  21], [ 20,  19], [ 20,  19], [ 21,  18], [ 20,  20], [ 20,  20], [ 20,  21],
    [ 20,  21], [ 21,  20], [ 21,  20], [ 21,  20], [ 22,  19], [ 21,  21], [ 21,  21], [ 21,  22],
    [ 20,  24], [ 22,  21], [ 22,  21], [ 22,  21], [ 22,  22], [ 22,  22], [ 22,  22], [ 22,  23],
    [ 21,  25], [ 23,  22], [ 23,  22], [ 24,  20], [ 23,  23], [ 23,  23], [ 23,  23], [ 23,  24],
    [ 23,  24], [ 23,  24], [ 23,  25], [ 24,  23], [ 24,  23], [ 25,  22], [ 24,  24], [ 24,  24],
    [ 24,  25], [ 24,  25], [ 25,  24], [ 25,  24], [ 25,  24], [ 26,  23], [ 25,  25], [ 25,  25],
    [ 25,  26], [ 24,  28], [ 26,  25], [ 26,  25], [ 26,  25], [ 26,  26], [ 26,  26], [ 26,  26],
    [ 26,  27], [ 25,  29], [ 27,  26], [ 27,  26], [ 28,  24], [ 27,  27], [ 27,  27], [ 27,  27],
    [ 27,  28], [ 27,  28], [ 27,  28], [ 27,  29], [ 28,  27], [ 28,  27], [ 29,  26], [ 28,  28],
    [ 28,  28], [ 28,  29], [ 28,  29], [ 29,  28], [ 29,  28], [ 29,  28], [ 30,  27], [ 29,  29],
    [ 29,  29], [ 29,  30], [ 29,  30], [ 30,  29], [ 30,  29], [ 30,  29], [ 30,  30], [ 30,  30],
    [ 30,  30], [ 30,  31], [ 30,  31], [ 31,  30], [ 31,  30], [ 31,  30], [ 31,  31], [ 31,  31],
];

#[rustfmt::skip]
static OMatch6: [[u8; 2]; 256] = [
    [  0,   0], [  0,   1], [  1,   0], [  1,   1], [  1,   1], [  1,   2], [  2,   1], [  2,   2],
    [  2,   2], [  2,   3], [  3,   2], [  3,   3], [  3,   3], [  3,   4], [  4,   3], [  4,   4],
    [  4,   4], [  4,   5], [  5,   4], [  5,   5], [  5,   5], [  5,   6], [  6,   5], [  6,   6],
    [  6,   6], [  6,   7], [  7,   6], [  7,   7], [  7,   7], [  7,   8], [  8,   7], [  8,   8],
    [  8,   8], [  8,   9], [  9,   8], [  9,   9], [  9,   9], [  9,  10], [ 10,   9], [ 10,  10],
    [ 10,  10], [ 10,  11], [ 11,  10], [  8,  16], [ 11,  11], [ 11,  12], [ 12,  11], [  9,  17],
    [ 12,  12], [ 12,  13], [ 13,  12], [ 11,  16], [ 13,  13], [ 13,  14], [ 14,  13], [ 12,  17],
    [ 14,  14], [ 14,  15], [ 15,  14], [ 14,  16], [ 15,  15], [ 15,  16], [ 16,  14], [ 16,  15],
    [ 17,  14], [ 16,  16], [ 16,  17], [ 17,  16], [ 18,  15], [ 17,  17], [ 17,  18], [ 18,  17],
    [ 20,  14], [ 18,  18], [ 18,  19], [ 19,  18], [ 21,  15], [ 19,  19], [ 19,  20], [ 20,  19],
    [ 20,  20], [ 20,  20], [ 20,  21], [ 21,  20], [ 21,  21], [ 21,  21], [ 21,  22], [ 22,  21],
    [ 22,  22], [ 22,  22], [ 22,  23], [ 23,  22], [ 23,  23], [ 23,  23], [ 23,  24], [ 24,  23],
    [ 24,  24], [ 24,  24], [ 24,  25], [ 25,  24], [ 25,  25], [ 25,  25], [ 25,  26], [ 26,  25],
    [ 26,  26], [ 26,  26], [ 26,  27], [ 27,  26], [ 24,  32], [ 27,  27], [ 27,  28], [ 28,  27],
    [ 25,  33], [ 28,  28], [ 28,  29], [ 29,  28], [ 27,  32], [ 29,  29], [ 29,  30], [ 30,  29],
    [ 28,  33], [ 30,  30], [ 30,  31], [ 31,  30], [ 30,  32], [ 31,  31], [ 31,  32], [ 32,  30],
    [ 32,  31], [ 33,  30], [ 32,  32], [ 32,  33], [ 33,  32], [ 34,  31], [ 33,  33], [ 33,  34],
    [ 34,  33], [ 36,  30], [ 34,  34], [ 34,  35], [ 35,  34], [ 37,  31], [ 35,  35], [ 35,  36],
    [ 36,  35], [ 36,  36], [ 36,  36], [ 36,  37], [ 37,  36], [ 37,  37], [ 37,  37], [ 37,  38],
    [ 38,  37], [ 38,  38], [ 38,  38], [ 38,  39], [ 39,  38], [ 39,  39], [ 39,  39], [ 39,  40],
    [ 40,  39], [ 40,  40], [ 40,  40], [ 40,  41], [ 41,  40], [ 41,  41], [ 41,  41], [ 41,  42],
    [ 42,  41], [ 42,  42], [ 42,  42], [ 42,  43], [ 43,  42], [ 40,  48], [ 43,  43], [ 43,  44],
    [ 44,  43], [ 41,  49], [ 44,  44], [ 44,  45], [ 45,  44], [ 43,  48], [ 45,  45], [ 45,  46],
    [ 46,  45], [ 44,  49], [ 46,  46], [ 46,  47], [ 47,  46], [ 46,  48], [ 47,  47], [ 47,  48],
    [ 48,  46], [ 48,  47], [ 49,  46], [ 48,  48], [ 48,  49], [ 49,  48], [ 50,  47], [ 49,  49],
    [ 49,  50], [ 50,  49], [ 52,  46], [ 50,  50], [ 50,  51], [ 51,  50], [ 53,  47], [ 51,  51],
    [ 51,  52], [ 52,  51], [ 52,  52], [ 52,  52], [ 52,  53], [ 53,  52], [ 53,  53], [ 53,  53],
    [ 53,  54], [ 54,  53], [ 54,  54], [ 54,  54], [ 54,  55], [ 55,  54], [ 55,  55], [ 55,  55],
    [ 55,  56], [ 56,  55], [ 56,  56], [ 56,  56], [ 56,  57], [ 57,  56], [ 57,  57], [ 57,  57],
    [ 57,  58], [ 58,  57], [ 58,  58], [ 58,  58], [ 58,  59], [ 59,  58], [ 59,  59], [ 59,  59],
    [ 59,  60], [ 60,  59], [ 60,  60], [ 60,  60], [ 60,  61], [ 61,  60], [ 61,  61], [ 61,  61],
    [ 61,  62], [ 62,  61], [ 62,  62], [ 62,  62], [ 62,  63], [ 63,  62], [ 63,  63], [ 63,  63],
];

// ---------------------------------------------------------------------------
// Color arithmetic.
// ---------------------------------------------------------------------------

// mul8bit computes (a * b) / 255 with rounding to nearest: the
// "accurate" 8-bit multiply used for endpoint quantization.
fn mul8bit(a: i32, b: i32) -> i32 {
    let t = a * b + 128;
    (t + t / 256) / 256
}

// from16bit expands a 565 color to 8-bit-per-channel RGB via bit
// replication (rv*33 >> 2, gv*65 >> 4, bv*33 >> 2).
fn from16bit(v: u16) -> (i32, i32, i32) {
    let rv = (v & 0xf800) >> 11;
    let gv = (v & 0x07e0) >> 5;
    let bv = (v & 0x001f) >> 0;

    let r = (rv as i32) * 33 / 4;
    let g = (gv as i32) * 65 / 16;
    let b = (bv as i32) * 33 / 4;
    (r, g, b)
}

// as16bit quantizes an RGB color to 565: each channel is scaled by its
// 5/6-bit maximum using mul8bit, which maps [0,255] onto [0,31]/[0,63].
fn as16bit(r: i32, g: i32, b: i32) -> u16 {
    ((mul8bit(r, 31) << 11) + (mul8bit(g, 63) << 5) + mul8bit(b, 31)) as u16
}

// lerp13 linearly interpolates at the 1/3 point between a and b. The
// reference's default "no rounding bias" form is used: (2*a + b) / 3.
fn lerp13(a: i32, b: i32) -> i32 {
    (2 * a + b) / 3
}

// evalcolors expands two 565 endpoints c0/c1 into the four colors a DXT
// block interpolates between: c0, c1, 1/3 from c0->c1, and 1/3 from
// c1->c0. Pixel colors are stored packed in color as 4 RGBA entries at
// offsets 0, 4, 8, 12 (byte 4 of each is unused).
fn evalcolors(color: &mut [u8; 16], c0: u16, c1: u16) {
    let (r0, g0, b0) = from16bit(c0);
    let (r1, g1, b1) = from16bit(c1);
    color[0] = r0 as u8;
    color[1] = g0 as u8;
    color[2] = b0 as u8;
    color[4] = r1 as u8;
    color[5] = g1 as u8;
    color[6] = b1 as u8;
    color[8] = lerp13(r0, r1) as u8;
    color[9] = lerp13(g0, g1) as u8;
    color[10] = lerp13(b0, b1) as u8;
    color[12] = lerp13(r1, r0) as u8;
    color[13] = lerp13(g1, g0) as u8;
    color[14] = lerp13(b1, b0) as u8;
}

// matchcolorsblock projects every block pixel onto the interpolated
// color line and derives the best 2-bit index for each. The indices are
// packed into a 32-bit mask with pixel 0 in the least significant bits,
// as the DXT format stores them.
fn matchcolorsblock(block: &[u8], color: &[u8; 16]) -> u32 {
    let dirr = color[0] as i32 - color[4] as i32;
    let dirg = color[1] as i32 - color[5] as i32;
    let dirb = color[2] as i32 - color[6] as i32;

    // 1D approximation: project the 4 palette colors (stops) and every
    // pixel (dots) onto the c0->c1 line, then choose the closest color
    // by the cross-over points computed from the stops.
    let mut dots = [0i32; 16];
    for i in 0..16 {
        dots[i] = block[i * 4 + 0] as i32 * dirr
            + block[i * 4 + 1] as i32 * dirg
            + block[i * 4 + 2] as i32 * dirb;
    }
    let mut stops = [0i32; 4];
    for i in 0..4 {
        stops[i] = color[i * 4 + 0] as i32 * dirr
            + color[i * 4 + 1] as i32 * dirg
            + color[i * 4 + 2] as i32 * dirb;
    }

    let c0point = stops[1] + stops[3];
    let halfpoint = stops[3] + stops[2];
    let c3point = stops[2] + stops[0];

    let mut mask: u32 = 0;
    for i in (0..16).rev() {
        let dot = dots[i] * 2;
        mask <<= 2;
        if dot < halfpoint {
            if dot < c0point {
                mask |= 1;
            } else {
                mask |= 3;
            }
        } else {
            if dot < c3point {
                mask |= 2;
            } else {
                mask |= 0;
            }
        }
    }
    mask
}

// ---------------------------------------------------------------------------
// Endpoint optimization.
// ---------------------------------------------------------------------------

// optimizecolorsblock computes the best 565 endpoint pair for a color
// block. It finds the principal axis of the color distribution via
// power iteration on the covariance matrix, then picks the two block
// colors at the extremes of the projection as the endpoints. ("Clever
// code, part 1" in the original.)
fn optimizecolorsblock(block: &[u8]) -> (u16, u16) {
    // Determine the color distribution: per-channel mean and min/max.
    let mut mu = [0i32; 3];
    let mut minc = [0i32; 3];
    let mut maxc = [0i32; 3];
    for ch in 0..3 {
        let mut muv = block[ch] as i32;
        let mut minv = muv;
        let mut maxv = muv;
        let mut i = 4;
        while i < 64 {
            let v = block[i + ch] as i32;
            muv += v;
            if v < minv {
                minv = v;
            } else if v > maxv {
                maxv = v;
            }
            i += 4;
        }
        mu[ch] = (muv + 8) / 16;
        minc[ch] = minv;
        maxc[ch] = maxv;
    }

    // Covariance matrix of the channel deviations (packed 6 unique
    // entries), converted to float for the power iteration.
    let mut cov = [0i32; 6];
    for i in 0..16 {
        let r = block[i * 4 + 0] as i32 - mu[0];
        let g = block[i * 4 + 1] as i32 - mu[1];
        let b = block[i * 4 + 2] as i32 - mu[2];
        cov[0] += r * r;
        cov[1] += r * g;
        cov[2] += r * b;
        cov[3] += g * g;
        cov[4] += g * b;
        cov[5] += b * b;
    }

    let mut covf = [0f32; 6];
    for i in 0..6 {
        covf[i] = (cov[i] as f32) / 255.0;
    }

    // Power iteration to find the principal axis, seeded by the color
    // range.
    let mut vfr = (maxc[0] - minc[0]) as f32;
    let mut vfg = (maxc[1] - minc[1]) as f32;
    let mut vfb = (maxc[2] - minc[2]) as f32;
    for _ in 0..4 {
        let r = vfr * covf[0] + vfg * covf[1] + vfb * covf[2];
        let g = vfr * covf[1] + vfg * covf[3] + vfb * covf[4];
        let b = vfr * covf[2] + vfg * covf[4] + vfb * covf[5];
        vfr = r;
        vfg = g;
        vfb = b;
    }

    // Normalize the axis to integers; if the distribution is too flat,
    // fall back to luminance so the extremes are still well-spread.
    let mut magn = (vfr.abs()) as f64;
    if (vfg.abs()) as f64 > magn {
        magn = (vfg.abs()) as f64;
    }
    if (vfb.abs()) as f64 > magn {
        magn = (vfb.abs()) as f64;
    }

    let (v_r, v_g, v_b): (i32, i32, i32);
    if magn < 4.0 {
        // JPEG YCbCr luma coefficients, scaled by 1000.
        v_r = 299;
        v_g = 587;
        v_b = 114;
    } else {
        let scale = 512.0f64 / magn;
        v_r = ((vfr as f64) * scale) as i32;
        v_g = ((vfg as f64) * scale) as i32;
        v_b = ((vfb as f64) * scale) as i32;
    }

    // Mark the block pixels at the extremes of the projection — those
    // are the best endpoints.
    let mut mind = block[0] as i32 * v_r + block[1] as i32 * v_g + block[2] as i32 * v_b;
    let mut maxd = mind;
    let mut min_index: usize = 0;
    let mut max_index: usize = 0;
    for i in 1..16 {
        let dot = block[i * 4 + 0] as i32 * v_r
            + block[i * 4 + 1] as i32 * v_g
            + block[i * 4 + 2] as i32 * v_b;
        if dot < mind {
            mind = dot;
            min_index = i;
        }
        if dot > maxd {
            maxd = dot;
            max_index = i;
        }
    }

    let max16 = as16bit(
        block[max_index * 4 + 0] as i32,
        block[max_index * 4 + 1] as i32,
        block[max_index * 4 + 2] as i32,
    );
    let min16 = as16bit(
        block[min_index * 4 + 0] as i32,
        block[min_index * 4 + 1] as i32,
        block[min_index * 4 + 2] as i32,
    );
    (max16, min16)
}

// ---------------------------------------------------------------------------
// Least-squares color refinement.
// ---------------------------------------------------------------------------

#[rustfmt::skip]
static midpoints5: [f32; 32] = [
    0.015686, 0.047059, 0.078431, 0.111765, 0.145098, 0.176471, 0.207843, 0.241176,
    0.274510, 0.305882, 0.337255, 0.370588, 0.403922, 0.435294, 0.466667, 0.5,
    0.533333, 0.564706, 0.596078, 0.629412, 0.662745, 0.694118, 0.725490, 0.758824,
    0.792157, 0.823529, 0.854902, 0.888235, 0.921569, 0.952941, 0.984314, 1.0,
];

#[rustfmt::skip]
static midpoints6: [f32; 64] = [
    0.007843, 0.023529, 0.039216, 0.054902, 0.070588, 0.086275, 0.101961, 0.117647,
    0.133333, 0.149020, 0.164706, 0.180392, 0.196078, 0.211765, 0.227451, 0.245098,
    0.262745, 0.278431, 0.294118, 0.309804, 0.325490, 0.341176, 0.356863, 0.372549,
    0.388235, 0.403922, 0.419608, 0.435294, 0.450980, 0.466667, 0.482353, 0.500000,
    0.517647, 0.533333, 0.549020, 0.564706, 0.580392, 0.596078, 0.611765, 0.627451,
    0.643137, 0.658824, 0.674510, 0.690196, 0.705882, 0.721569, 0.737255, 0.754902,
    0.772549, 0.788235, 0.803922, 0.819608, 0.835294, 0.850980, 0.866667, 0.882353,
    0.898039, 0.913725, 0.929412, 0.945098, 0.960784, 0.976471, 0.992157, 1.0,
];

// quantize5 maps a scalar in [0, 1] to the nearest of the 32 possible
// 5-bit levels: truncating gives q, and one more if the value pased the
// midpoint between q and q+1.
fn quantize5(x: f32) -> u16 {
    let v = x.clamp(0.0, 1.0);
    let mut q = (v * 31.0) as u16;
    if v > midpoints5[q as usize] {
        q += 1;
    }
    q
}

// quantize6 is [quantize5] for the 64 possible 6-bit levels.
fn quantize6(x: f32) -> u16 {
    let v = x.clamp(0.0, 1.0);
    let mut q = (v * 63.0) as u16;
    if v > midpoints6[q as usize] {
        q += 1;
    }
    q
}

// refineblock improves the 565 endpoints for block given the current
// pixel indices mask, by solving the least-squares system via normal
// equations and Cramer's rule ("Clever code, part 2"). It reports
// whether either endpoint changed.
//
// The w1tab/prods trick packs the per-index weights so the least-squares
// Gram matrix can be accumulated in a single 32-bit akku word during
// the pixel loop, avoiding per-channel multiplies.
fn refineblock(block: &[u8], pmin16: &mut u16, pmax16: &mut u16, mask: u32) -> bool {
    let w1tab = [3i32, 0, 2, 1];
    let prods = [0x090000u32, 0x000900, 0x040102, 0x010402];

    let oldmin = *pmin16;
    let oldmax = *pmax16;

    // If all pixels share the same index the linear system is singular;
    // solve for the optimal single-color match of the average color.
    if (mask ^ (mask << 2)) < 4 {
        let mut r: i32 = 8;
        let mut g: i32 = 8;
        let mut b: i32 = 8;
        for i in 0..16 {
            r += block[i * 4 + 0] as i32;
            g += block[i * 4 + 1] as i32;
            b += block[i * 4 + 2] as i32;
        }
        r /= 16;
        g /= 16;
        b /= 16;

        *pmax16 = ((OMatch5[r as usize][0] as u16) << 11)
            | ((OMatch6[g as usize][0] as u16) << 5)
            | (OMatch5[b as usize][0] as u16);
        *pmin16 = ((OMatch5[r as usize][1] as u16) << 11)
            | ((OMatch6[g as usize][1] as u16) << 5)
            | (OMatch5[b as usize][1] as u16);
    } else {
        let mut at1_r: i32 = 0;
        let mut at1_g: i32 = 0;
        let mut at1_b: i32 = 0;
        let mut at2_r: i32 = 0;
        let mut at2_g: i32 = 0;
        let mut at2_b: i32 = 0;
        let mut akku: u32 = 0;
        let mut cm = mask;
        for i in 0..16 {
            let step = (cm & 3) as usize;
            cm >>= 2;
            let w1 = w1tab[step];
            let r = block[i * 4 + 0] as i32;
            let g = block[i * 4 + 1] as i32;
            let b = block[i * 4 + 2] as i32;

            akku += prods[step];
            at1_r += w1 * r;
            at1_g += w1 * g;
            at1_b += w1 * b;
            at2_r += r;
            at2_g += g;
            at2_b += b;
        }

        at2_r = 3 * at2_r - at1_r;
        at2_g = 3 * at2_g - at1_g;
        at2_b = 3 * at2_b - at1_b;

        // Extract the least-squares Gram matrix and decide solvability.
        let xx = (akku >> 16) as i32;
        let yy = ((akku >> 8) & 0xff) as i32;
        let xy = (akku & 0xff) as i32;

        let f = (3.0f32 / 255.0f32) / ((xx * yy - xy * xy) as f32);

        let q5 = quantize5(((at1_r * yy - at2_r * xy) as f32) * f);
        let q6 = quantize6(((at1_g * yy - at2_g * xy) as f32) * f);
        let q7 = quantize5(((at1_b * yy - at2_b * xy) as f32) * f);
        *pmax16 = (((q5 as u32) << 11) | ((q6 as u32) << 5) | (q7 as u32)) as u16;

        let q8 = quantize5(((at2_r * xx - at1_r * xy) as f32) * f);
        let q9 = quantize6(((at2_g * xx - at1_g * xy) as f32) * f);
        let q10 = quantize5(((at2_b * xx - at1_b * xy) as f32) * f);
        *pmin16 = (((q8 as u32) << 11) | ((q9 as u32) << 5) | (q10 as u32)) as u16;
    }

    oldmin != *pmin16 || oldmax != *pmax16
}

// ---------------------------------------------------------------------------
// Block compressors.
// ---------------------------------------------------------------------------

// compress_color_block encodes the RGB channels of one 4x4 RGBA block
// into an 8-byte BC1 (DXT1) block. mode selects the refinement count.
fn compress_color_block(block: &[u8], mode: Mode) -> [u8; 8] {
    let refinecount: i32 = if (mode as i32) & (Mode::HighQual as i32) != 0 {
        2
    } else {
        1
    };

    let mut mask: u32;
    let mut max16: u16;
    let mut min16: u16;

    // A block whose 16 pixels are byte-identical is a fixed color;
    // encode it directly from the optimal single-color tables.
    let mut all_same = true;
    for i in 1..16 {
        if block[i * 4 + 0] != block[0]
            || block[i * 4 + 1] != block[1]
            || block[i * 4 + 2] != block[2]
            || block[i * 4 + 3] != block[3]
        {
            all_same = false;
            break;
        }
    }
    if all_same {
        let r = block[0] as i32;
        let g = block[1] as i32;
        let b = block[2] as i32;
        mask = 0xaaaaaaaa;
        max16 = ((OMatch5[r as usize][0] as u16) << 11)
            | ((OMatch6[g as usize][0] as u16) << 5)
            | (OMatch5[b as usize][0] as u16);
        min16 = ((OMatch5[r as usize][1] as u16) << 11)
            | ((OMatch6[g as usize][1] as u16) << 5)
            | (OMatch5[b as usize][1] as u16);
    } else {
        // First step: PCA + mapping along the principal axis.
        (max16, min16) = optimizecolorsblock(block);
        let mut color = [0u8; 16];
        if max16 != min16 {
            evalcolors(&mut color, max16, min16);
            mask = matchcolorsblock(block, &color);
        } else {
            mask = 0;
        }

        // Second step: refine the endpoints to reduce error, repeating
        // until nothing changes or HighQual requested two passes.
        for _ in 0..refinecount {
            let lastmask = mask;
            if refineblock(block, &mut min16, &mut max16, mask) {
                if max16 != min16 {
                    evalcolors(&mut color, max16, min16);
                    mask = matchcolorsblock(block, &color);
                } else {
                    mask = 0;
                    break;
                }
            }
            if mask == lastmask {
                break;
            }
        }
    }

    // Keep c0 > c1 so the decoder uses 4-color mode; flipping the index
    // bits preserves the per-pixel color choices.
    if max16 < min16 {
        (max16, min16) = (min16, max16);
        mask ^= 0x55555555;
    }

    [
        max16 as u8,
        (max16 >> 8) as u8,
        min16 as u8,
        (min16 >> 8) as u8,
        mask as u8,
        (mask >> 8) as u8,
        (mask >> 16) as u8,
        (mask >> 24) as u8,
    ]
}

// compress_alpha_block encodes 16 single-channel pixels (spaced stride
// bytes apart in src) into an 8-byte BC4-style block: the two extremal
// values first, then 16 3-bit indices packed LSB-first.
fn compress_alpha_block(src: &[u8], stride: usize) -> [u8; 8] {
    // Find the extremal values.
    let mut mn = src[0];
    let mut mx = src[0];
    for i in 1..16 {
        let v = src[i * stride];
        if v < mn {
            mn = v;
        } else if v > mx {
            mx = v;
        }
    }

    // Emit the endpoints and derive the 3-bit index scale. Given the
    // choice mx/mn these indices are optimal (see the reference's
    // article on DXT5 alpha-block index determination).
    let dist = mx as i32 - mn as i32;
    let dist4 = dist * 4;
    let dist2 = dist * 2;
    let bias = (if dist < 8 { dist - 1 } else { dist / 2 + 2 }) - (mn as i32) * 7;

    let mut bits: u32 = 0;
    let mut mask: u32 = 0;
    let mut dest = [0u8; 8];
    dest[0] = mx;
    dest[1] = mn;
    let mut byte_index: usize = 2;

    for i in 0..16 {
        let mut a = (src[i * stride] as i32) * 7 + bias;

        // Select the index: a is scaled linearly between 0 (== mn) and
        // 7 (== mx), then mapped onto the DXT index layout where 0/1
        // are the extremal points.
        let mut ind: u32 = 0;
        if a >= dist4 {
            ind |= 4;
            a -= dist4;
        }
        if a >= dist2 {
            ind |= 2;
            a -= dist2;
        }
        if a >= dist {
            ind |= 1;
        }
        ind = ind.wrapping_neg() & 7;
        if ind < 2 {
            ind ^= 1;
        }

        // Pack 3 bits LSB-first, spilling full bytes into dest.
        mask |= ind << bits;
        bits += 3;
        if bits >= 8 {
            dest[byte_index] = mask as u8;
            byte_index += 1;
            mask >>= 8;
            bits -= 8;
        }
    }
    dest
}
