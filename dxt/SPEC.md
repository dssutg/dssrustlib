# dxt — GPU block-compressed texture formats and this codec

This document explains how the DXT1/DXT5/BC4/BC5 formats store data on disk
and how the compressors in the `dxt` module produce it. It covers the GPU decode
side (formats) and the encoder side (algorithms) so either half can be read
on its own.

## 1. The formats

All four are **fixed-rate** formats: an image is tiled into independent 4x4
pixel blocks, each compressed to a constant byte size. Fixed rate means GPU
random access and mipmapping are trivial, but compression quality is bounded
by block size — no entropy coding, no look-ahead.

| Format | Standard | Channel layout | Bytes / block | Bits / texel | vs. raw           |
|--------|----------|----------------|--------------:|-------------:|-------------------|
| DXT1   | BC1      | RGB            |             8 |            4 | 8:1 vs RGBA       |
| DXT5   | BC3      | RGB + 8-bit A  |            16 |            8 | 4:1 vs RGBA       |
| BC4    | ATI1     | 1 channel      |             8 |            4 | 2:1 vs 8-bit gray |
| BC5    | ATI2/3DC | 2 channels     |            16 |            8 | 4:1 vs 2×8-bit    |

Every block stores a handful of **endpoint values** followed by small
per-pixel **indices** that select one of a few colors/luminances produced by
interpolating between the endpoints. Two independent sub-codecs build
everything:

- **Color codec** (DXT1/DXT5 color half): two 565 endpoints + 16 × 2-bit indices.
- **Alpha codec** (BC4, DXT5 alpha half, BC5 halves): two 8-bit endpoints + 16 × 3-bit indices.

## 2. On-disk layouts (little-endian)

**DXT1** — 8 bytes:

```
offset  size   field
0-1     2      color0      R5G6B5 (rgb = bits 15..11, 10..5, 4..0)
2-3     2      color1      R5G6B5
4-7     4      16 × 2-bit indices, pixel i at bits i*2 (pixel 0 = LSBs)
```

**BC4** — 8 bytes:

```
offset  size   field
0       1      a0          channel value
1       1      a1          channel value
2-7     6      16 × 3-bit indices, pixel i at bits i*3 (LSB-first)
```

**DXT5** — 16 bytes: BC4 alpha block at [0..8), DXT1 color block at [8..16).

**BC5** — 16 bytes: BC4 block for channel R at [0..8), BC4 block for channel G at [8..16).

### 2.1 Decode rules

**BC1 color.** 565 endpoints expand to 8-bit via bit replication
(`v*33>>2` for 5-bit channels, `v*65>>4` for 6-bit). The decoder picks one of
four colors:

- `c0 > c1` (4-color mode): `c0`, `c1`, `(2·c0+c1)/3`, `(2·c1+c0)/3`,
  indexed 0, 1, 2, 3 respectively.
- `c0 <= c1` (3-color mode): colors `c0`, `c1`, `(c0+c1)/2`, and index 3
  means transparent black. **This codec never emits 3-color mode**: the
  encoder always swaps so `c0 > c1` (see §3.5).

**BC4**. `a0 > a1` (8-level): index 0 → `a0`, index 7 → `a1`, index `k`
→ `((7-k)·a0 + k·a1)/7`. `a0 <= a1` (6-level): index 6 → 0, index 7 → 255,
indices 1-5 interpolate. In either case the two stored endpoints anchor the
ramp and the indices pick positions along it.

## 3. Color codec (DXT1 / DXT5 color half)

```
compress_color_block(src, mode):
  1. constancy fast path ── identical 16 pixels?
        yes → OMatch5/6 single-color endpoints, mask 0xaaaaaaaa
  2. optimizecolorsblock ── PCA principal axis, extremes → endpoints(565)
  3. evalcolors          ── expand endpoints to 4 palette colors
  4. matchcolorsblock    ── 1D projection, nearest-stop indices
  5. refineblock ×N      ── least-squares endpoint refinement
  6. guarantee c0 > c1   ── swap + flip indices (4-color mode)
```

### 3.1 Constancy fast path

If all 16 pixels are byte-identical, the block is a single color. The
`OMatch5`/`OMatch6` tables map every 8-bit channel value to the optimal pair
of 5/6-bit quantized endpoints `{near, far}` that bracket it; `max` is
packed from the near values, `min` from the far values, and every pixel
indexes the interior blend `(2·c0+c1)/3` (mask `0xaaaaaaaa`). DXT1's
constancy test compares all four bytes, so its alpha must be constant across
the block.

### 3.2 Endpoint selection (PCA)

`optimizecolorsblock` finds the direction of greatest color variance:

1. Compute the per-channel `mean`, `min`, `max` over the block.
2. Accumulate the 3×3 covariance matrix of deviations (6 unique terms,
   scaled by 1/255) and run **power iteration** seeded with the channel
   range — 4 iterations to converge the principal axis.
3. If the axis magnitude is < 4 the distribution is too flat to trust;
   fall back to the luminance axis (YCbCr luma 299/587/114) so the extremes
   still spread correctly.
4. Quantize the axis to integers (`scale = 512 / magn`), project all 16
   pixels onto it, and take the **min/max projection pixels as endpoints**,
   quantized to 565 via `as16bit` (a rounded scale: `mul8bit(x,31/63)`
   maps [0,255] onto [0,31]/[0,63]).

### 3.3 Index selection

`evalcolors` expands both endpoints to 8-bit and materializes the four
palette stops (`c0`, `c1`, `(2c0+c1)/3`, `(2c1+c0)/3`). `matchcolorsblock`
then projects each pixel onto the `c0→c1` line (a 1D dot product) and picks
the closest stop by comparing against the **pairwise midpoints of the four
projected stops** — nearest-neighbor in 1D, no per-channel distance needed.
Indices are packed 2 bits per pixel, LSB-first.

### 3.4 Endpoint refinement

`refineblock` treats the current indices as fixed and solves for the 565
endpoints that minimize least-squares error along the line, using **normal
equations + Cramer's rule** per channel. The per-pixel weights are folded
into a single 32-bit accumulator (`prods` table) so the Gram matrix forms
during the pixel loop cheaply. Two cases:

- **All pixels share one index** → the linear system is singular; solve for
  the optimal single-color match of the block average via the OMatch tables.
- Otherwise the new `{max,min}` is quantized (`quantize5/6` with midpoint
  rounding) and indices are re-derived. Refinement repeats until the indices
  stop changing, or `Mode.HighQual` runs two passes (~30-40% slower for a
  small quality gain).

### 3.5 4-color guarantee

The encoder swaps endpoints so `max > min` and flips every index bit
(`mask ^= 0x55555555`, mapping `i → i^1`) to preserve each pixel's chosen
color. The result is always 4-color mode.

## 4. Alpha codec (BC4 / DXT5 alpha / BC5 halves)

```
compress_alpha_block(src, stride):
  1. find channel min/max
  2. emit max, min
  3. derive linear index scale + bias
  4. quantize each pixel to a 3-bit index (dist4/dist2/dist thresholds)
  5. apply index remap
  6. pack 3 bits × 16, LSB-first
```

1. Scan the 16 channel values for `mn`/`mx` and store them as the endpoints.
2. Build `bias = (dist<8 ? dist-1 : dist/2+2) - 7·mn` and compute
   `a = src·7 + bias`, scaling `mn → 0`, `mx → 7` with midpoint rounding on
   each level (small-dist blocks get their own bias branch because `/7`
   rounding collapses).
3. Recover the index by thresholding `dist4/dist2/dist` (a binary search
   over the 8 levels), then apply the remap
   `ind = -ind & 7; ind ^= (2 > ind)` — this anchors the max value on index 0,
   which hits the `a0` endpoint **exactly**, and pushes the min value onto an
   interior lerp slot. Consequence: a legal block can still have large
   per-pixel error at the extremes, so quality is judged by mean error, never
   per-pixel.
4. Pack all 16 3-bit indices into 6 bytes LSB-first (last byte may use 4
   padding bits, left zero).

## 5. Wiring and usage notes

- `compress_dxt1_block` = color codec on 64 bytes RGBA (alpha must be constant).
- `compress_dxt5_block` = BC4 alpha block + color codec on a copy with alpha
  forced opaque (so the color constancy test passes regardless of input alpha).
- `compress_bc4_block` = alpha codec, stride 1.
- `compress_bc5_block` = two alpha codecs, R at stride 2 then G at offset 1
  (stride 2).
- Inputs are single 4x4 blocks; the caller tiles and pads the image to a
  multiple of 4 on each axis. All buffers are fixed-size stack arrays — the
  codecs never allocate.
- Round-trip quality is bounded by the 5/6-bit color endpoints and 3-bit
  indices; endpoint quantization (`mul8bit`) and bit-replication expansion
  (§2.1) define the achievable fidelity.
