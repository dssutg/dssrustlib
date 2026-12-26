//!

use crate::common::*;
use crate::compress::*;
use crate::decompress::*;

const BZ_HELLO_PACKED: [u8; 65] = [
    0x42, 0x5a, 0x68, 0x39, 0x31, 0x41, 0x59, 0x26, 0x53, 0x59, 0xbd, 0x5c, 0x87, 0x6d, 0x00, 0x00,
    0x95, 0x99, 0x80, 0x40, 0x00, 0x10, 0x00, 0x12, 0x64, 0xc0, 0x10, 0x20, 0x00, 0x40, 0x52, 0xa8,
    0xd1, 0x93, 0xd4, 0x20, 0x06, 0x1c, 0x45, 0xda, 0x2f, 0x91, 0x69, 0x16, 0xd1, 0x74, 0x8b, 0x11,
    0x71, 0x16, 0x11, 0x62, 0x2c, 0x45, 0xf8, 0xbb, 0x92, 0x29, 0xc2, 0x84, 0x85, 0xea, 0xe4, 0x3b,
    0x68,
];

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xffff_ffff;
    let mut i: usize = 0;
    while i < data.len() {
        crc ^= data[i] as u32;
        let mut k: usize = 0;
        while k < 8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
            k += 1;
        }
        i += 1;
    }
    return !crc;
}

fn bz_lcg(n: usize, alpha: usize) -> Vec<u8> {
    let mut data: Vec<u8> = vec![0; n];
    let mut x: u32 = 1;
    let mut i: usize = 0;
    while i < n {
        x = x.wrapping_mul(1103515245).wrapping_add(12345);
        data[i] = (97 + ((x >> 16) as usize % alpha)) as u8;
        i += 1;
    }
    return data;
}

fn repeat_bytes(pattern: &[u8], count: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(pattern.len() * count);
    let mut i: usize = 0;
    while i < count {
        out.extend_from_slice(pattern);
        i += 1;
    }
    return out;
}

fn bz_crc_table() -> [u32; 256] {
    let mut table: [u32; 256] = [0; 256];
    let mut i: usize = 0;
    while i < 256 {
        let mut c: u32 = (i as u32) << 24;
        let mut k: usize = 0;
        while k < 8 {
            if (c & 0x8000_0000) != 0 {
                c = (c << 1) ^ 0x04c1_1db7;
            } else {
                c <<= 1;
            }
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    return table;
}

fn bz_crc(data: &[u8]) -> u32 {
    let table = bz_crc_table();
    let mut crc: u32 = 0xffff_ffff;
    let mut i: usize = 0;
    while i < data.len() {
        crc = (crc << 8) ^ table[((crc >> 24) ^ data[i] as u32) as usize];
        i += 1;
    }
    return !crc;
}

fn bz_set_bits(data: &mut [u8], pos: usize, n: usize, v: u32) {
    let mut i: usize = 0;
    while i < n {
        let bit = pos + i;
        let mask = 0x80u8 >> (bit & 7);
        let bit_val = (v >> (n - 1 - i)) & 1;
        if bit_val != 0 {
            data[bit >> 3] |= mask;
        } else {
            data[bit >> 3] &= !mask;
        }
        i += 1;
    }
    return;
}

fn bz_get_bits(data: &[u8], pos: usize, n: usize) -> u64 {
    let mut v: u64 = 0;
    let mut i: usize = 0;
    while i < n {
        let bit = pos + i;
        let b = (data[bit >> 3] >> (7 - (bit & 7))) & 1;
        v = (v << 1) | b as u64;
        i += 1;
    }
    return v;
}

fn bz_find_end(data: &[u8]) -> isize {
    let mut pad: usize = 0;
    while pad < 8 {
        let pos = data.len() * 8 - pad - 80;
        if pos < data.len() * 8 && bz_get_bits(data, pos, 48) == 0x1772_4538_5090 {
            return pos as isize;
        }
        pad += 1;
    }
    return -1;
}

struct BZ_Block {
    magic: u64,
    crc: u32,
    bad_combined: bool,
    orig_ptr: usize,
    in_use: Vec<u8>,
    n_groups: usize,
    n_selectors: isize,
    selector_mtf: Vec<u8>,
    lengths: Vec<u8>,
    symbols: Vec<u16>,
}

struct BZ_Writer {
    buf: Vec<u8>,
    bits: u64,
    live: u32,
}

fn bz_put(w: &mut BZ_Writer, n: u32, v: u64) {
    let mut i: i32 = n as i32 - 1;
    while i >= 0 {
        let bit = ((v >> i as u32) & 1) as u64;
        w.bits = (w.bits << 1) | bit;
        w.live += 1;
        if w.live == 8 {
            w.buf.push(w.bits as u8);
            w.bits = 0;
            w.live = 0;
        }
        i -= 1;
    }
    return;
}

fn bz_stream(level: u8, blocks: &[BZ_Block]) -> Vec<u8> {
    let mut w = BZ_Writer {
        buf: Vec::new(),
        bits: 0,
        live: 0,
    };
    w.buf.push(b'B');
    w.buf.push(b'Z');
    w.buf.push(b'h');
    w.buf.push(level);
    let mut combined: u32 = 0;
    let mut bad = false;
    let mut bi: usize = 0;
    while bi < blocks.len() {
        let b = &blocks[bi];
        let magic = if b.magic != 0 {
            b.magic
        } else {
            0x3141_5926_5359
        };
        bz_put(&mut w, 48, magic);
        let crc = if b.crc != 0 {
            b.crc
        } else if b.in_use.len() > 0 {
            bz_crc(&[b.in_use[0]])
        } else {
            bz_crc(&[])
        };
        combined = combined.rotate_left(1) ^ crc;
        if b.bad_combined {
            bad = true;
        }
        bz_put(&mut w, 32, crc as u64);
        bz_put(&mut w, 1, 0);
        bz_put(&mut w, 24, b.orig_ptr as u64);

        let mut used: [u16; 16] = [0; 16];
        let mut i: usize = 0;
        while i < b.in_use.len() {
            let c = b.in_use[i] as usize;
            used[c >> 4] |= 0x8000 >> (c & 15);
            i += 1;
        }
        let mut groups: u64 = 0;
        i = 0;
        while i < 16 {
            if used[i] != 0 {
                groups |= (0x8000u64) >> i;
            }
            i += 1;
        }
        bz_put(&mut w, 16, groups);
        i = 0;
        while i < 16 {
            if used[i] != 0 {
                bz_put(&mut w, 16, used[i] as u64);
            }
            i += 1;
        }

        bz_put(&mut w, 3, b.n_groups as u64);
        let mut n_selectors = b.n_selectors;
        if n_selectors < 0 {
            n_selectors = 0;
        } else if n_selectors == 0 {
            let mut ns = (b.symbols.len() + 49) / 50;
            if ns < 1 {
                ns = 1;
            }
            n_selectors = ns as isize;
        }
        bz_put(&mut w, 15, n_selectors as u64);
        i = 0;
        while i < n_selectors as usize {
            let j = if i < b.selector_mtf.len() {
                b.selector_mtf[i]
            } else {
                0
            };
            let mut k: u8 = 0;
            while k < j {
                bz_put(&mut w, 1, 1);
                k += 1;
            }
            bz_put(&mut w, 1, 0);
            i += 1;
        }

        let mut g: usize = 0;
        while g < b.n_groups {
            let mut curr = b.lengths[0] as i32;
            bz_put(&mut w, 5, curr as u64);
            let mut li: usize = 0;
            while li < b.lengths.len() {
                let target = b.lengths[li] as i32;
                while curr < target {
                    bz_put(&mut w, 2, 2);
                    curr += 1;
                }
                while curr > target {
                    bz_put(&mut w, 2, 3);
                    curr -= 1;
                }
                bz_put(&mut w, 1, 0);
                li += 1;
            }
            g += 1;
        }

        let mut codes: [u64; 258] = [0; 258];
        let mut next: u64 = 0;
        let mut l: usize = 1;
        while l <= 20 {
            let mut si: usize = 0;
            while si < b.lengths.len() {
                if b.lengths[si] as usize == l {
                    codes[si] = next;
                    next += 1;
                }
                si += 1;
            }
            next <<= 1;
            l += 1;
        }
        let mut si: usize = 0;
        while si < b.symbols.len() {
            let s = b.symbols[si] as usize;
            if s >= b.lengths.len() {
                bz_put(&mut w, 20, 0xf_ffff);
            } else {
                bz_put(&mut w, b.lengths[s] as u32, codes[s]);
            }
            si += 1;
        }
        bi += 1;
    }
    bz_put(&mut w, 48, 0x1772_4538_5090);
    let combined_out = if bad { combined ^ 1 } else { combined };
    bz_put(&mut w, 32, combined_out as u64);
    if w.live > 0 {
        let pad = 8 - w.live;
        bz_put(&mut w, pad, 0);
    }
    return w.buf;
}

struct BZ_Reference {
    name: &'static str,
    size: usize,
    level: Level,
    packed: usize,
    crc: u32,
}

fn bz_reference_input(name: &str) -> Vec<u8> {
    return match name {
        "hello" => repeat_bytes(b"hello bzip2 ", 50),
        "empty" => Vec::new(),
        "lcg20k_1" => bz_lcg(20_000, 8),
        "lcg20k_9" => bz_lcg(20_000, 8),
        "lcg250k_1" => bz_lcg(250_000, 26),
        "zeros1m_9" => vec![0; 1_000_000],
        _ => Vec::new(),
    };
}

#[test]
fn bzip2_matches_reference() {
    let references: [BZ_Reference; 6] = [
        BZ_Reference {
            name: "hello",
            size: 600,
            level: Level::Level_9,
            packed: 65,
            crc: 0x9d12_fcec,
        },
        BZ_Reference {
            name: "empty",
            size: 0,
            level: Level::Level_9,
            packed: 14,
            crc: 0x039e_0d3a,
        },
        BZ_Reference {
            name: "lcg20k_1",
            size: 20_000,
            level: Level::Level_1,
            packed: 7856,
            crc: 0x5296_53f9,
        },
        BZ_Reference {
            name: "lcg20k_9",
            size: 20_000,
            level: Level::Level_9,
            packed: 7856,
            crc: 0xd972_2b1e,
        },
        BZ_Reference {
            name: "lcg250k_1",
            size: 250_000,
            level: Level::Level_1,
            packed: 149_569,
            crc: 0x8b46_b29b,
        },
        BZ_Reference {
            name: "zeros1m_9",
            size: 1_000_000,
            level: Level::Level_9,
            packed: 48,
            crc: 0xa7f9_d496,
        },
    ];
    let mut ri: usize = 0;
    while ri < references.len() {
        let r = &references[ri];
        let input = bz_reference_input(r.name);
        assert_eq!(input.len(), r.size, "{} size", r.name);
        let mut packed: Vec<u8> = Vec::new();
        match compress_to_dynamic(&mut packed, &input, r.level, Options::default()) {
            Ok(()) => {}
            Err(err) => panic!("{}: compress failed: {:?}", r.name, err),
        }
        let got_crc = crc32(&packed);
        assert!(
            packed.len() == r.packed && got_crc == r.crc,
            "{}: {} bytes, crc {:x}, want {} bytes, crc {:x}",
            r.name,
            packed.len(),
            got_crc,
            r.packed,
            r.crc
        );
        let mut output: Vec<u8> = Vec::new();
        match decompress_from_bytes(&mut output, &packed, -1, Options::default()) {
            Ok(()) => {}
            Err(err) => panic!("{}: decompress failed: {:?}", r.name, err),
        }
        assert!(output == input, "{}: round trip differs", r.name);
        ri += 1;
    }
    let mut output: Vec<u8> = Vec::new();
    match decompress_from_bytes(&mut output, &BZ_HELLO_PACKED, -1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("hello golden decompress failed: {:?}", err),
    }
    let want = repeat_bytes(b"hello bzip2 ", 50);
    assert!(output == want, "hello golden output differs");
    return;
}

#[test]
fn bzip2_round_trip() {
    let mut inputs: Vec<Vec<u8>> = Vec::new();
    let sizes: [usize; 15] = [
        1, 2, 3, 4, 5, 6, 254, 255, 256, 257, 258, 259, 260, 1000, 70_000,
    ];
    let mut si: usize = 0;
    while si < sizes.len() {
        inputs.push(vec![b'x'; sizes[si]]);
        si += 1;
    }
    {
        let mut mixed: Vec<u8> = Vec::new();
        let mut i: usize = 0;
        while i < 5000 {
            let count = i % 300;
            let mut k: usize = 0;
            while k < count {
                mixed.push(i as u8);
                k += 1;
            }
            i += 1;
        }
        inputs.push(mixed);
    }
    {
        let mut noise: Vec<u8> = vec![0; 150_000];
        let mut state: u64 = 42;
        let mut i: usize = 0;
        while i < noise.len() {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            noise[i] = (state >> 33) as u8;
            i += 1;
        }
        inputs.push(noise);
    }
    {
        let mut two_letters: Vec<u8> = vec![0; 400_000];
        let mut state: u64 = 43;
        let mut i: usize = 0;
        while i < two_letters.len() {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            two_letters[i] = b'a' + ((state >> 33) & 1) as u8;
            i += 1;
        }
        inputs.push(two_letters);
    }
    let levels: [Level; 2] = [Level::Level_1, Level::Level_9];
    let mut ii: usize = 0;
    while ii < inputs.len() {
        let input = &inputs[ii];
        let mut li: usize = 0;
        while li < levels.len() {
            let level = levels[li];
            let mut packed: Vec<u8> = Vec::new();
            match compress_to_dynamic(&mut packed, input, level, Options::default()) {
                Ok(()) => {}
                Err(err) => panic!("input {} level {}: compress failed: {:?}", ii, li, err),
            }
            assert!(
                packed.len() as isize <= compress_bound(input.len() as isize),
                "input {} level {}: {} bytes over bound",
                ii,
                li,
                packed.len()
            );
            let mut output: Vec<u8> = Vec::new();
            match decompress_from_bytes(&mut output, &packed, -1, Options::default()) {
                Ok(()) => {}
                Err(err) => panic!("input {} level {}: decompress failed: {:?}", ii, li, err),
            }
            assert!(
                output == *input,
                "input {} level {}: round trip differs",
                ii,
                li
            );
            li += 1;
        }
        ii += 1;
    }
    return;
}

const BZ_RAND_TABLE: [u16; 512] = [
    619, 720, 127, 481, 931, 816, 813, 233, 566, 247, 985, 724, 205, 454, 863, 491, 741, 242, 949,
    214, 733, 859, 335, 708, 621, 574, 73, 654, 730, 472, 419, 436, 278, 496, 867, 210, 399, 680,
    480, 51, 878, 465, 811, 169, 869, 675, 611, 697, 867, 561, 862, 687, 507, 283, 482, 129, 807,
    591, 733, 623, 150, 238, 59, 379, 684, 877, 625, 169, 643, 105, 170, 607, 520, 932, 727, 476,
    693, 425, 174, 647, 73, 122, 335, 530, 442, 853, 695, 249, 445, 515, 909, 545, 703, 919, 874,
    474, 882, 500, 594, 612, 641, 801, 220, 162, 819, 984, 589, 513, 495, 799, 161, 604, 958, 533,
    221, 400, 386, 867, 600, 782, 382, 596, 414, 171, 516, 375, 682, 485, 911, 276, 98, 553, 163,
    354, 666, 933, 424, 341, 533, 870, 227, 730, 475, 186, 263, 647, 537, 686, 600, 224, 469, 68,
    770, 919, 190, 373, 294, 822, 808, 206, 184, 943, 795, 384, 383, 461, 404, 758, 839, 887, 715,
    67, 618, 276, 204, 918, 873, 777, 604, 560, 951, 160, 578, 722, 79, 804, 96, 409, 713, 940,
    652, 934, 970, 447, 318, 353, 859, 672, 112, 785, 645, 863, 803, 350, 139, 93, 354, 99, 820,
    908, 609, 772, 154, 274, 580, 184, 79, 626, 630, 742, 653, 282, 762, 623, 680, 81, 927, 626,
    789, 125, 411, 521, 938, 300, 821, 78, 343, 175, 128, 250, 170, 774, 972, 275, 999, 639, 495,
    78, 352, 126, 857, 956, 358, 619, 580, 124, 737, 594, 701, 612, 669, 112, 134, 694, 363, 992,
    809, 743, 168, 974, 944, 375, 748, 52, 600, 747, 642, 182, 862, 81, 344, 805, 988, 739, 511,
    655, 814, 334, 249, 515, 897, 955, 664, 981, 649, 113, 974, 459, 893, 228, 433, 837, 553, 268,
    926, 240, 102, 654, 459, 51, 686, 754, 806, 760, 493, 403, 415, 394, 687, 700, 946, 670, 656,
    610, 738, 392, 760, 799, 887, 653, 978, 321, 576, 617, 626, 502, 894, 679, 243, 440, 680, 879,
    194, 572, 640, 724, 926, 56, 204, 700, 707, 151, 457, 449, 797, 195, 791, 558, 945, 679, 297,
    59, 87, 824, 713, 663, 412, 693, 342, 606, 134, 108, 571, 364, 631, 212, 174, 643, 304, 329,
    343, 97, 430, 751, 497, 314, 983, 374, 822, 928, 140, 206, 73, 263, 980, 736, 876, 478, 430,
    305, 170, 514, 364, 692, 829, 82, 855, 953, 676, 246, 369, 970, 294, 750, 807, 827, 150, 790,
    288, 923, 804, 378, 215, 828, 592, 281, 565, 555, 710, 82, 896, 831, 547, 261, 524, 462, 293,
    465, 502, 56, 661, 821, 976, 991, 658, 869, 905, 758, 745, 193, 768, 550, 608, 933, 378, 286,
    215, 979, 792, 961, 61, 688, 793, 644, 986, 403, 106, 366, 905, 644, 372, 567, 466, 434, 645,
    210, 389, 550, 919, 135, 780, 773, 635, 389, 707, 100, 626, 958, 165, 504, 920, 176, 193, 713,
    857, 265, 203, 50, 668, 108, 645, 990, 626, 197, 510, 357, 358, 850, 858, 364, 936, 638,
];

fn bz_bomb(k: usize) -> Vec<u8> {
    let mut symbols: Vec<u16> = Vec::new();
    fn run(symbols: &mut Vec<u16>, n: usize) {
        let mut z = n as isize - 1;
        loop {
            symbols.push((z & 1) as u16);
            if z < 2 {
                break;
            }
            z = (z - 2) / 2;
        }
        return;
    }
    symbols.push(2);
    run(&mut symbols, k - 1);
    symbols.push(2);
    run(&mut symbols, 4 * k - 1);
    symbols.push(3);
    let table = bz_crc_table();
    let mut crc: u32 = !0u32;
    let mut i: usize = 0;
    while i < k * 259 {
        crc = (crc << 8) ^ table[(crc >> 24) as usize];
        i += 1;
    }
    let blocks: [BZ_Block; 1] = [BZ_Block {
        magic: 0,
        crc: !crc,
        bad_combined: false,
        orig_ptr: 0,
        in_use: vec![0x00, 0xff],
        n_groups: 2,
        n_selectors: 0,
        selector_mtf: Vec::new(),
        lengths: vec![1, 2, 3, 3],
        symbols,
    }];
    return bz_stream(b'9', &blocks);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stream_Kind {
    Memory,
    Bytes_Reader,
    One_Byte_No_Seek,
    Odd_Chunks_Seekable,
}

const STREAM_KINDS: [Stream_Kind; 4] = [
    Stream_Kind::Memory,
    Stream_Kind::Bytes_Reader,
    Stream_Kind::One_Byte_No_Seek,
    Stream_Kind::Odd_Chunks_Seekable,
];

struct Test_Stream<'a> {
    data: &'a [u8],
    pos: usize,
    chunk: usize,
    seekable: bool,
}

impl<'a> Read_Stream for Test_Stream<'a> {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, IO_Error> {
        if self.pos >= self.data.len() {
            return Err(IO_Error::EOF);
        }
        let mut limit = self.data.len() - self.pos;
        if self.chunk > 0 && self.chunk < limit {
            limit = self.chunk;
        }
        if p.len() < limit {
            limit = p.len();
        }
        p[..limit].copy_from_slice(&self.data[self.pos..self.pos + limit]);
        self.pos += limit;
        return Ok(limit);
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, IO_Error> {
        if !self.seekable {
            return Err(IO_Error::Unsupported);
        }
        let base: i64 = match whence {
            Seek_From::Start => 0,
            Seek_From::Current => self.pos as i64,
            Seek_From::End => self.data.len() as i64,
        };
        let target = base + offset;
        if target < 0 {
            return Err(IO_Error::Invalid_Offset);
        }
        if target > self.data.len() as i64 {
            self.pos = self.data.len();
        } else {
            self.pos = target as usize;
        }
        return Ok(target);
    }

    fn size(&mut self) -> Result<i64, IO_Error> {
        if !self.seekable {
            return Err(IO_Error::Unsupported);
        }
        return Ok(self.data.len() as i64);
    }
}

fn make_test_stream<'a>(data: &'a [u8], kind: Stream_Kind) -> Test_Stream<'a> {
    return match kind {
        Stream_Kind::Memory => Test_Stream {
            data,
            pos: 0,
            chunk: 0,
            seekable: true,
        },
        Stream_Kind::Bytes_Reader => Test_Stream {
            data,
            pos: 0,
            chunk: 0,
            seekable: true,
        },
        Stream_Kind::One_Byte_No_Seek => Test_Stream {
            data,
            pos: 0,
            chunk: 1,
            seekable: false,
        },
        Stream_Kind::Odd_Chunks_Seekable => Test_Stream {
            data,
            pos: 0,
            chunk: 4097,
            seekable: true,
        },
    };
}

fn stream_kind_name(kind: Stream_Kind) -> &'static str {
    return match kind {
        Stream_Kind::Memory => "Memory",
        Stream_Kind::Bytes_Reader => "Bytes_Reader",
        Stream_Kind::One_Byte_No_Seek => "One_Byte_No_Seek",
        Stream_Kind::Odd_Chunks_Seekable => "Odd_Chunks_Seekable",
    };
}

#[test]
fn bzip2_compress_arguments() {
    let input = bz_lcg(1000, 4);
    let mut state = BZip2::new();
    let mut small: [u8; 16] = [0; 16];
    let result = compress_to_slice(
        Some(&mut state),
        &mut small,
        &input,
        Level::Default,
        Options::default(),
    );
    match result {
        Err(err) => assert!(
            err == Error::General(General_Error::Output_Too_Short),
            "small output error {:?}",
            err
        ),
        Ok(n) => panic!("small output succeeded with {} bytes", n),
    }
    let mut big: Vec<u8> = vec![0; compress_bound(input.len() as isize) as usize];
    let result = compress_to_slice(None, &mut big, &input, Level::Default, Options::default());
    match result {
        Err(err) => assert!(
            err == Error::General(General_Error::Incompatible_Options),
            "nil state error {:?}",
            err
        ),
        Ok(_) => panic!("nil state accepted"),
    }
    let result = compress_to_slice(
        Some(&mut state),
        &mut big,
        &input,
        Level(0),
        Options::default(),
    );
    match result {
        Err(err) => assert!(err == Error::General(General_Error::Incompatible_Options)),
        Ok(_) => panic!("level 0 accepted"),
    }
    let result = compress_to_slice(
        Some(&mut state),
        &mut big,
        &input,
        Level(10),
        Options::default(),
    );
    match result {
        Err(err) => assert!(err == Error::General(General_Error::Incompatible_Options)),
        Ok(_) => panic!("level 10 accepted"),
    }

    let mut dynamic_output: Vec<u8> = Vec::new();
    match compress_to_dynamic(
        &mut dynamic_output,
        &input,
        Level::Default,
        Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("dynamic compress failed: {:?}", err),
    }
    let mut lvl: i32 = 1;
    while lvl <= 9 {
        let level = Level(lvl);
        let n = match compress_to_slice(
            Some(&mut state),
            &mut big,
            &input,
            level,
            Options::default(),
        ) {
            Ok(n) => n,
            Err(err) => panic!("level {} compress failed: {:?}", lvl, err),
        };
        if level == Level::Default {
            assert!(
                big[..n] == dynamic_output[..],
                "default level differs from dynamic"
            );
        }
        let mut decoded: Vec<u8> = Vec::new();
        match decompress_from_bytes(&mut decoded, &big[..n], -1, Options::default()) {
            Ok(()) => {}
            Err(err) => panic!("level {} decompress failed: {:?}", lvl, err),
        }
        assert!(decoded == input, "level {} round trip differs", lvl);
        lvl += 1;
    }
    assert_eq!(compress_bound(-1), -1, "negative bound");
    assert_eq!(compress_bound(isize::MAX), -1, "huge bound");
    assert_eq!(compress_bound(0), 600, "zero bound");
    return;
}

#[test]
fn bzip2_interleave_concatenated_and_trailing() {
    let noise = bz_lcg(500_000, 7);
    let mut input: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < noise.len() {
        let c = noise[i];
        input.push(c);
        if c < 16 {
            let mut k: usize = 0;
            while k < c as usize * 17 {
                input.push(c);
                k += 1;
            }
        }
        i += 1;
    }
    let mut packed: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed, &input, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("interleave compress failed: {:?}", err),
    }
    let mut blocks: usize = 1;
    while blocks <= 5 {
        let mut part: Vec<u8> = Vec::new();
        match compress_to_dynamic(
            &mut part,
            &noise[..blocks * 99_000],
            Level::Level_1,
            Options::default(),
        ) {
            Ok(()) => {}
            Err(err) => panic!("{} blocks compress failed: {:?}", blocks, err),
        }
        let mut output: Vec<u8> = Vec::new();
        match decompress_from_bytes(
            &mut output,
            &part,
            (blocks * 99_000) as isize,
            Options::default(),
        ) {
            Ok(()) => {}
            Err(err) => panic!("{} blocks decompress failed: {:?}", blocks, err),
        }
        assert!(
            output == noise[..blocks * 99_000],
            "{} blocks output differs",
            blocks
        );
        blocks += 1;
    }
    let mut output: Vec<u8> = Vec::new();
    match decompress_from_bytes(
        &mut output,
        &packed,
        input.len() as isize,
        Options::default(),
    ) {
        Ok(()) => {}
        Err(err) => panic!("full interleave decompress failed: {:?}", err),
    }
    assert!(output == input, "full interleave output differs");

    // Concatenated streams with trailing bytes across context kinds.
    let a = bz_lcg(30_000, 5);
    let b = repeat_bytes(b"concatenated ", 1000);
    let mut cat: Vec<u8> = Vec::new();
    let mut part: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut part, &a, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("concat compress a failed: {:?}", err),
    }
    cat.extend_from_slice(&part);
    part.clear();
    match compress_to_dynamic(&mut part, &b, Level::Level_5, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("concat compress b failed: {:?}", err),
    }
    cat.extend_from_slice(&part);
    cat.extend_from_slice(b"trailing");
    let mut ki: usize = 0;
    while ki < STREAM_KINDS.len() {
        let kind = STREAM_KINDS[ki];
        let mut stream = make_test_stream(&cat, kind);
        let mut ctx = if kind == Stream_Kind::Memory {
            init_context_from_slice(&cat)
        } else {
            init_context_from_stream(&mut stream)
        };
        let mut output: Vec<u8> = Vec::new();
        let result = decompress_from_context(&mut output, &mut ctx, -1, Options::default());
        let rest_res = read_remaining(&mut ctx);
        destroy_context(&mut ctx);
        match result {
            Ok(()) => {}
            Err(err) => panic!(
                "{}: concatenated decompress failed: {:?}",
                stream_kind_name(kind),
                err
            ),
        }
        let rest = match rest_res {
            Ok(data) => data,
            Err(err) => panic!("{}: rest error {:?}", stream_kind_name(kind), err),
        };
        assert!(
            rest == b"trailing",
            "{}: remaining {:?}",
            stream_kind_name(kind),
            String::from_utf8_lossy(&rest)
        );
        let mut both: Vec<u8> = Vec::new();
        both.extend_from_slice(&a);
        both.extend_from_slice(&b);
        assert!(
            output == both,
            "{}: concatenated output differs",
            stream_kind_name(kind)
        );
        ki += 1;
    }
    return;
}

#[test]
fn bzip2_randomised_and_bit_flips() {
    let mut data: Vec<u8> = vec![0; 5000];
    let mut x: u32 = 7;
    let mut i: usize = 0;
    while i < data.len() {
        x = x.wrapping_mul(1103515245).wrapping_add(12345);
        let mut b = ((x >> 16) as u8) & 0xfe;
        if i >= 3 && data[i - 1] == b && data[i - 2] == b && data[i - 3] == b {
            b += 2;
        }
        data[i] = b;
        i += 1;
    }
    let mut masked: Vec<u8> = vec![0; data.len()];
    let mut to_go: isize = 0;
    let mut pos: usize = 0;
    i = 0;
    while i < data.len() {
        if to_go == 0 {
            to_go = BZ_RAND_TABLE[pos] as isize;
            pos = (pos + 1) & 511;
        }
        to_go -= 1;
        masked[i] = if to_go == 1 { data[i] ^ 1 } else { data[i] };
        i += 1;
    }
    assert!(masked != data, "masked data equals original");
    let mut packed: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed, &masked, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("randomised compress failed: {:?}", err),
    }
    let crc = bz_crc(&data);
    bz_set_bits(&mut packed, 80, 32, crc);
    bz_set_bits(&mut packed, 112, 1, 1);
    let end = bz_find_end(&packed);
    assert!(end > 0, "end marker not found");
    bz_set_bits(&mut packed, end as usize + 48, 32, crc);
    let mut output: Vec<u8> = Vec::new();
    match decompress_from_bytes(&mut output, &packed, -1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("randomised decompress failed: {:?}", err),
    }
    assert!(output == data, "randomised output differs");

    // Bit flips.
    let data2 = bz_lcg(20_000, 6);
    let mut packed2: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed2, &data2, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("bit flip compress failed: {:?}", err),
    }
    let mut state: u64 = 1234;
    let mut round: usize = 0;
    while round < 500 {
        let mut corrupt: Vec<u8> = packed2.clone();
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let flips = 1 + (state >> 33) as usize % 3;
        let mut f: usize = 0;
        while f < flips {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let bit = (state >> 16) as usize % (corrupt.len() * 8);
            let byte_index = bit >> 3;
            corrupt[byte_index] ^= 0x80 >> (bit & 7);
            f += 1;
        }
        let mut output: Vec<u8> = Vec::new();
        let mut opts = Options::default();
        opts.max_output_size = 1 << 20;
        let result = decompress_from_bytes(&mut output, &corrupt, -1, opts);
        assert!(
            output.capacity() <= 1 << 20,
            "capacity {} over limit",
            output.capacity()
        );
        match result {
            Ok(()) => assert!(output == data2, "flipped data decoded to wrong output"),
            Err(_) => {}
        }
        round += 1;
    }
    return;
}

#[test]
fn bzip2_format_errors_and_trailing_run() {
    let valid = BZ_Block {
        magic: 0,
        crc: 0,
        bad_combined: false,
        orig_ptr: 0,
        in_use: vec![b'a'],
        n_groups: 2,
        n_selectors: 0,
        selector_mtf: Vec::new(),
        lengths: vec![1, 2, 2],
        symbols: vec![0, 2],
    };
    struct Case {
        name: &'static str,
        block: BZ_Block,
        want: Option<Error>,
    }
    let mut cases: Vec<Case> = Vec::new();
    cases.push(Case {
        name: "valid",
        block: BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        },
        want: None,
    });
    {
        let mut b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 1,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "one group",
            block: BZ_Block {
                magic: b.magic,
                crc: b.crc,
                bad_combined: b.bad_combined,
                orig_ptr: b.orig_ptr,
                in_use: b.in_use.clone(),
                n_groups: b.n_groups,
                n_selectors: b.n_selectors,
                selector_mtf: b.selector_mtf.clone(),
                lengths: b.lengths.clone(),
                symbols: b.symbols.clone(),
            },
            want: Some(Error::BZip2(BZip2_Error::Invalid_Group_Count)),
        });
        b.n_groups = 7;
        cases.push(Case {
            name: "seven groups",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Invalid_Group_Count)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: -1,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "no selectors",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Invalid_Selector_Count)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: vec![2],
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "selector past groups",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Invalid_Selector)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 18_010,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "selectors past the maximum",
            block: b,
            want: None,
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: Vec::new(),
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "no symbols",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::No_Symbols_In_Use)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 1, 1],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "oversubscribed",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Invalid_Huffman_Code)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![2, 2, 2],
            symbols: vec![0, 3],
        };
        cases.push(Case {
            name: "unused code",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Invalid_Huffman_Code)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![21, 21, 21],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "length 21",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Invalid_Code_Length)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![0, 1, 1],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "length 0",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Invalid_Code_Length)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 1,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "orig_ptr past block",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Invalid_Original_Pointer)),
        });
    }
    {
        let mut symbols: Vec<u16> = vec![0; 23];
        symbols[22] = 2;
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols,
        };
        cases.push(Case {
            name: "run too long",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Run_Too_Long)),
        });
    }
    {
        let mut symbols: Vec<u16> = vec![1; 18];
        symbols[17] = 2;
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols,
        };
        cases.push(Case {
            name: "run past block",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Block_Too_Large)),
        });
    }
    {
        let mut symbols: Vec<u16> = vec![2; 100_002];
        symbols[100_001] = 3;
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a', b'b'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![2, 2, 2, 2],
            symbols,
        };
        cases.push(Case {
            name: "symbols past block",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Block_Too_Large)),
        });
    }
    {
        let mut symbols: Vec<u16> = vec![2; 52];
        symbols[51] = 3;
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a', b'b'],
            n_groups: 2,
            n_selectors: 1,
            selector_mtf: Vec::new(),
            lengths: vec![2, 2, 2, 2],
            symbols,
        };
        cases.push(Case {
            name: "selectors exhausted",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Selectors_Exhausted)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 1,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "block crc",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Block_Checksum_Failed)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0x314159265358,
            crc: 0,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "block magic",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Invalid_Block_Magic)),
        });
    }
    {
        let b = BZ_Block {
            magic: 0,
            crc: 0,
            bad_combined: true,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![0, 2],
        };
        cases.push(Case {
            name: "stream crc",
            block: b,
            want: Some(Error::BZip2(BZip2_Error::Stream_Checksum_Failed)),
        });
    }
    let _ = valid;

    let mut ci: usize = 0;
    while ci < cases.len() {
        let case = &cases[ci];
        let stream = bz_stream(
            b'1',
            &[BZ_Block {
                magic: case.block.magic,
                crc: case.block.crc,
                bad_combined: case.block.bad_combined,
                orig_ptr: case.block.orig_ptr,
                in_use: case.block.in_use.clone(),
                n_groups: case.block.n_groups,
                n_selectors: case.block.n_selectors,
                selector_mtf: case.block.selector_mtf.clone(),
                lengths: case.block.lengths.clone(),
                symbols: case.block.symbols.clone(),
            }],
        );
        let mut output: Vec<u8> = Vec::new();
        let result = decompress_from_bytes(&mut output, &stream, -1, Options::default());
        match case.want {
            None => match result {
                Ok(()) => assert!(output == b"a", "{}: output differs", case.name),
                Err(err) => panic!("{}: got error {:?}", case.name, err),
            },
            Some(want) => match result {
                Err(err) => assert!(err == want, "{}: got {:?}, want {:?}", case.name, err, want),
                Ok(()) => panic!("{}: decoded without error", case.name),
            },
        }
        // Streaming context forms mirror the one-shot error.
        let mut ki: usize = 0;
        while ki < STREAM_KINDS.len() {
            let kind = STREAM_KINDS[ki];
            let mut stream_reader = make_test_stream(&stream, kind);
            let mut ctx = if kind == Stream_Kind::Memory {
                init_context_from_slice(&stream)
            } else {
                init_context_from_stream(&mut stream_reader)
            };
            let mut out2: Vec<u8> = Vec::new();
            let result2 = decompress_from_context(&mut out2, &mut ctx, -1, Options::default());
            destroy_context(&mut ctx);
            match case.want {
                None => match result2 {
                    Ok(()) => assert!(out2 == b"a", "{}: streaming output differs", case.name),
                    Err(err) => panic!(
                        "{} {}: streaming error {:?}",
                        case.name,
                        stream_kind_name(kind),
                        err
                    ),
                },
                Some(want) => match result2 {
                    Err(err) => assert!(
                        err == want,
                        "{} {}: got {:?}, want {:?}",
                        case.name,
                        stream_kind_name(kind),
                        err,
                        want
                    ),
                    Ok(()) => panic!(
                        "{} {}: streaming decoded without error",
                        case.name,
                        stream_kind_name(kind)
                    ),
                },
            }
            ki += 1;
        }
        ci += 1;
    }

    // Second block CRC failure must fail the whole stream.
    let second = BZ_Block {
        magic: 0,
        crc: 1,
        bad_combined: false,
        orig_ptr: 0,
        in_use: vec![b'a'],
        n_groups: 2,
        n_selectors: 0,
        selector_mtf: Vec::new(),
        lengths: vec![1, 2, 2],
        symbols: vec![0, 2],
    };
    let first = BZ_Block {
        magic: 0,
        crc: 0,
        bad_combined: false,
        orig_ptr: 0,
        in_use: vec![b'a'],
        n_groups: 2,
        n_selectors: 0,
        selector_mtf: Vec::new(),
        lengths: vec![1, 2, 2],
        symbols: vec![0, 2],
    };
    let stream = bz_stream(b'1', &[first, second]);
    let mut output: Vec<u8> = Vec::new();
    match decompress_from_bytes(&mut output, &stream, -1, Options::default()) {
        Err(err) => assert!(
            err == Error::BZip2(BZip2_Error::Block_Checksum_Failed),
            "second block crc error {:?}",
            err
        ),
        Ok(()) => panic!("second block crc accepted"),
    }

    let headers: [(&[u8], Error); 6] = [
        (b"", Error::General(General_Error::Stream_Too_Short)),
        (b"BZh", Error::General(General_Error::Stream_Too_Short)),
        (b"BZh0", Error::BZip2(BZip2_Error::Invalid_Magic)),
        (b"BZx9", Error::BZip2(BZip2_Error::Invalid_Magic)),
        (b"BZh9", Error::General(General_Error::Stream_Too_Short)),
        (
            &[b'B', b'Z', b'h', b'9', 0x17, 0x72, 0x45],
            Error::General(General_Error::Stream_Too_Short),
        ),
    ];
    let mut hi: usize = 0;
    while hi < headers.len() {
        let mut out2: Vec<u8> = Vec::new();
        match decompress_from_bytes(&mut out2, headers[hi].0, -1, Options::default()) {
            Err(err) => assert!(
                err == headers[hi].1,
                "header {:?}: got {:?}, want {:?}",
                headers[hi].0,
                err,
                headers[hi].1
            ),
            Ok(()) => panic!("header {:?} accepted", headers[hi].0),
        }
        hi += 1;
    }

    // Trailing run.
    let want = b"aaaa";
    let crc = bz_crc(want);
    let stream = bz_stream(
        b'9',
        &[BZ_Block {
            magic: 0,
            crc,
            bad_combined: false,
            orig_ptr: 0,
            in_use: vec![b'a'],
            n_groups: 2,
            n_selectors: 0,
            selector_mtf: Vec::new(),
            lengths: vec![1, 2, 2],
            symbols: vec![1, 0, 2],
        }],
    );
    let mut ki2: usize = 0;
    while ki2 < STREAM_KINDS.len() {
        let kind = STREAM_KINDS[ki2];
        let mut stream_reader = make_test_stream(&stream, kind);
        let mut ctx = if kind == Stream_Kind::Memory {
            init_context_from_slice(&stream)
        } else {
            init_context_from_stream(&mut stream_reader)
        };
        let mut out2: Vec<u8> = Vec::new();
        let result = decompress_from_context(&mut out2, &mut ctx, -1, Options::default());
        destroy_context(&mut ctx);
        match result {
            Ok(()) => assert!(
                out2 == want,
                "{}: trailing run output differs",
                stream_kind_name(kind)
            ),
            Err(err) => panic!("{}: trailing run error {:?}", stream_kind_name(kind), err),
        }
        ki2 += 1;
    }
    return;
}

struct Progress_Log {
    calls: Vec<Progress>,
    cancel_at: usize,
}

impl Progress_Proc for Progress_Log {
    fn progress(&mut self, progress: &Progress) -> bool {
        self.calls.push(progress.clone());
        return self.cancel_at > 0 && self.calls.len() >= self.cancel_at;
    }
}

fn progress_options<'a>(log: &'a mut Progress_Log, mut options: Options<'a>) -> Options<'a> {
    options.progress = Some(log);
    return options;
}

#[test]
fn bzip2_exact_size_and_max_output() {
    let data = bz_lcg(300_000, 3);
    let mut packed: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed, &data, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("compress failed: {:?}", err),
    }
    let mut ki: usize = 0;
    while ki < STREAM_KINDS.len() {
        let kind = STREAM_KINDS[ki];
        let expected_values: [isize; 2] = [data.len() as isize, 100];
        let mut ei: usize = 0;
        while ei < expected_values.len() {
            let expected = expected_values[ei];
            let mut stream = make_test_stream(&packed, kind);
            let mut ctx = if kind == Stream_Kind::Memory {
                init_context_from_slice(&packed)
            } else {
                init_context_from_stream(&mut stream)
            };
            let mut output: Vec<u8> = Vec::new();
            let result =
                decompress_from_context(&mut output, &mut ctx, expected, Options::default());
            destroy_context(&mut ctx);
            if expected == data.len() as isize {
                match result {
                    Ok(()) => {}
                    Err(err) => panic!("{}: exact size failed: {:?}", stream_kind_name(kind), err),
                }
                assert!(output == data, "{}: output differs", stream_kind_name(kind));
                assert_eq!(
                    output.capacity(),
                    data.len(),
                    "{}: capacity for exact size",
                    stream_kind_name(kind)
                );
            } else {
                match result {
                    Err(err) => assert!(
                        err == Error::General(General_Error::Size_Mismatch),
                        "{}: got {:?}",
                        stream_kind_name(kind),
                        err
                    ),
                    Ok(()) => panic!("{}: declared 100 succeeded", stream_kind_name(kind)),
                }
                assert!(
                    output.capacity() <= expected as usize,
                    "{}: capacity {} for declared {}",
                    stream_kind_name(kind),
                    output.capacity(),
                    expected
                );
            }
            ei += 1;
        }
        ki += 1;
    }

    struct Case {
        expected: isize,
        limit: isize,
        want: Option<Error>,
    }
    let cases: [Case; 4] = [
        Case {
            expected: -1,
            limit: data.len() as isize,
            want: None,
        },
        Case {
            expected: -1,
            limit: data.len() as isize / 2,
            want: Some(Error::General(General_Error::Output_Too_Short)),
        },
        Case {
            expected: data.len() as isize,
            limit: data.len() as isize - 1,
            want: Some(Error::General(General_Error::Output_Too_Short)),
        },
        Case {
            expected: -1,
            limit: -1,
            want: Some(Error::General(General_Error::Incompatible_Options)),
        },
    ];
    let mut ci: usize = 0;
    while ci < cases.len() {
        let c = &cases[ci];
        let mut output: Vec<u8> = Vec::new();
        let mut opts = Options::default();
        opts.max_output_size = c.limit;
        let result = decompress_from_bytes(&mut output, &packed, c.expected, opts);
        match c.want {
            None => match result {
                Ok(()) => assert!(output == data, "max output case {} differs", ci),
                Err(err) => panic!("max output case {}: {:?}", ci, err),
            },
            Some(want) => match result {
                Err(err) => assert!(err == want, "max output case {}: got {:?}", ci, err),
                Ok(()) => panic!("max output case {} succeeded", ci),
            },
        }
        assert!(
            output.capacity() <= if c.limit > 0 { c.limit as usize } else { 0 },
            "case {}: capacity {}",
            ci,
            output.capacity()
        );
        ci += 1;
    }
    return;
}

#[test]
fn bzip2_bomb_growth() {
    let k = 180_000;
    let stream = bz_bomb(k);
    let want = k * 259;
    let mut output: Vec<u8> = Vec::new();
    match decompress_from_bytes(&mut output, &stream, -1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("bomb decompress failed: {:?}", err),
    }
    assert_eq!(output.len(), want, "bomb output length");
    assert!(
        output.capacity() - output.len() <= 16 << 20,
        "capacity {} for {} bytes",
        output.capacity(),
        output.len()
    );
    let bound = (stream.len() as isize - 14) * (900_000 / 5 * 259 / 20);
    let defaults: [isize; 2] = [want as isize, isize::MAX];
    let mut di: usize = 0;
    while di < defaults.len() {
        let expected = defaults[di];
        let mut claimed: Vec<u8> = Vec::new();
        let mut opts = Options::default();
        opts.max_output_size = isize::MAX;
        let result = decompress_from_bytes(&mut claimed, &stream, expected, opts);
        let want_err = if expected == want as isize {
            None
        } else {
            Some(Error::General(General_Error::Size_Mismatch))
        };
        match want_err {
            None => match result {
                Ok(()) => {}
                Err(err) => panic!("bomb expected {}: {:?}", expected, err),
            },
            Some(want_error) => match result {
                Err(err) => assert!(
                    err == want_error,
                    "bomb expected {}: got {:?}",
                    expected,
                    err
                ),
                Ok(()) => panic!("bomb expected {} succeeded", expected),
            },
        }
        let cap_bound = if want as isize > expected.min(bound) {
            want as isize
        } else {
            expected.min(bound)
        };
        assert!(
            claimed.capacity() as isize <= cap_bound,
            "expected {}: capacity {}, bound {}",
            expected,
            claimed.capacity(),
            bound
        );
        di += 1;
    }
    let empty_stream = [
        b'B', b'Z', b'h', b'9', 0x17, 0x72, 0x45, 0x38, 0x50, 0x90, 0x00, 0x00, 0x00, 0x00,
    ];
    let mut empty: Vec<u8> = Vec::new();
    let mut opts2 = Options::default();
    opts2.max_output_size = isize::MAX;
    match decompress_from_bytes(&mut empty, &empty_stream, 1 << 30, opts2) {
        Err(err) => assert!(
            err == Error::General(General_Error::Size_Mismatch),
            "empty stream error {:?}",
            err
        ),
        Ok(()) => panic!("empty stream accepted"),
    }
    assert_eq!(empty.len(), 0, "empty output length");
    assert_eq!(empty.capacity(), 0, "empty output capacity");
    return;
}

#[test]
fn bzip2_truncated_and_flood() {
    let lengths: [usize; 2] = [100, 150_000];
    let mut li: usize = 0;
    while li < lengths.len() {
        let data = bz_lcg(lengths[li], 20);
        let mut packed: Vec<u8> = Vec::new();
        match compress_to_dynamic(&mut packed, &data, Level::Level_1, Options::default()) {
            Ok(()) => {}
            Err(err) => panic!("truncated compress failed: {:?}", err),
        }
        let mut cut: usize = 0;
        while cut < packed.len() {
            let mut output: Vec<u8> = Vec::new();
            match decompress_from_bytes(&mut output, &packed[..cut], -1, Options::default()) {
                Ok(()) => panic!(
                    "{} bytes, cut {} of {} decoded",
                    lengths[li],
                    cut,
                    packed.len()
                ),
                Err(_) => {}
            }
            if cut < 64 || cut > packed.len() - 64 {
                cut += 1;
            } else {
                cut += 997;
            }
        }
        li += 1;
    }

    let block = BZ_Block {
        magic: 0,
        crc: 0,
        bad_combined: false,
        orig_ptr: 0,
        in_use: vec![b'a'],
        n_groups: 6,
        n_selectors: 0,
        selector_mtf: Vec::new(),
        lengths: vec![1, 2, 2],
        symbols: vec![0, 2],
    };
    let mut blocks: Vec<BZ_Block> = Vec::new();
    let mut bi: usize = 0;
    while bi < 20_000 {
        blocks.push(BZ_Block {
            magic: block.magic,
            crc: block.crc,
            bad_combined: block.bad_combined,
            orig_ptr: block.orig_ptr,
            in_use: block.in_use.clone(),
            n_groups: block.n_groups,
            n_selectors: block.n_selectors,
            selector_mtf: block.selector_mtf.clone(),
            lengths: block.lengths.clone(),
            symbols: block.symbols.clone(),
        });
        bi += 1;
    }
    let stream = bz_stream(b'1', &blocks);
    let mut output: Vec<u8> = Vec::new();
    match decompress_from_bytes(&mut output, &stream, -1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("tiny block flood failed: {:?}", err),
    }
    assert_eq!(output.len(), blocks.len(), "tiny block flood length");
    return;
}

#[test]
fn bzip2_output_limit() {
    let mut state: u64 = 0xb2f1;
    let mut text = test_lcg_text(&mut state, 150_000);
    text.truncate(150_000);
    let mut random: Vec<u8> = vec![0; 280_000];
    let mut i: usize = 0;
    while i < random.len() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        random[i] = (((state >> 32) as u32) >> 24) as u8;
        i += 1;
    }
    let mut st = BZip2::new();
    let inputs: [&[u8]; 4] = [&text, &random, &text[..10], &[]];
    let labels: [&str; 4] = ["text", "random", "short", "empty"];
    i = 0;
    while i < inputs.len() {
        codec_limit_bzip2(&mut st, labels[i], inputs[i]);
        i += 1;
    }
    let mut got: Vec<u8> = Vec::new();
    let mut opts = Options::default();
    opts.max_output_size = text.len() as isize - 1;
    match compress_to_dynamic(&mut got, &text, Level::Level_1, opts) {
        Ok(()) => {}
        Err(err) => panic!("text output limit failed: {:?}", err),
    }
    let mut opts2 = Options::default();
    opts2.max_output_size = random.len() as isize - 1;
    match compress_to_dynamic(&mut got, &random, Level::Level_1, opts2) {
        Err(err) => assert!(
            err == Error::General(General_Error::Output_Too_Short),
            "random output limit error {:?}",
            err
        ),
        Ok(()) => panic!("random output limit succeeded"),
    }
    assert_eq!(got.len(), 0, "failed limit output not empty");
    return;
}

fn codec_limit_bzip2(state: &mut BZip2, label: &str, input: &[u8]) {
    let mut packed: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed, input, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("{}: initial compress failed: {:?}", label, err),
    }
    let n = packed.len();
    let steps: [usize; 10] = [1000, 34, 21, 13, 8, 5, 3, 2, 1, 0];
    let mut si: usize = 0;
    while si < steps.len() {
        let step = steps[si];
        if n > step {
            let limit = n - step;
            if limit >= 1 {
                let mut buffer: Vec<u8> = vec![0xa5; n + 64];
                let mut opts = Options::default();
                opts.max_output_size = limit as isize;
                let result =
                    compress_to_slice(Some(state), &mut buffer, input, Level::Level_1, opts);
                codec_limit_check_bzip2(label, &packed, &buffer, limit, result);
            }
        }
        si += 1;
    }
    let mut buffer: Vec<u8> = vec![0xa5; n + 64];
    let result = compress_to_slice(
        Some(state),
        &mut buffer[..n],
        input,
        Level::Level_1,
        Options::default(),
    );
    codec_limit_check_bzip2(label, &packed, &buffer[..n], n, result);
    let mut buffer2: Vec<u8> = vec![0xa5; n - 1];
    let result = compress_to_slice(
        Some(state),
        &mut buffer2,
        input,
        Level::Level_1,
        Options::default(),
    );
    codec_limit_check_bzip2(label, &packed, &buffer2, n - 1, result);

    let mut got: Vec<u8> = Vec::new();
    let mut opts = Options::default();
    opts.max_output_size = n as isize;
    match compress_to_dynamic(&mut got, input, Level::Level_1, opts) {
        Ok(()) => {}
        Err(err) => panic!("{}: dynamic at limit failed: {:?}", label, err),
    }
    assert!(got == packed, "{}: dynamic at limit differs", label);
    let mut opts2 = Options::default();
    opts2.max_output_size = n as isize - 1;
    match compress_to_dynamic(&mut got, input, Level::Level_1, opts2) {
        Err(err) => assert!(
            err == Error::General(General_Error::Output_Too_Short),
            "{}: dynamic below limit error {:?}",
            label,
            err
        ),
        Ok(()) => panic!("{}: dynamic below limit succeeded", label),
    }
    assert_eq!(got.len(), 0, "{}: dynamic below limit not empty", label);
    return;
}

fn codec_limit_check_bzip2(
    label: &str,
    packed: &[u8],
    buffer: &[u8],
    limit: usize,
    result: Result<usize, Error>,
) {
    let n = packed.len();
    if limit < n {
        match result {
            Err(err) => assert!(
                err == Error::General(General_Error::Output_Too_Short),
                "{}, limit {} of {}: got {:?}",
                label,
                limit,
                n,
                err
            ),
            Ok(written) => panic!(
                "{}, limit {} of {}: got Ok({}), want Output_Too_Short",
                label, limit, n, written
            ),
        }
    } else {
        match result {
            Ok(written) => assert!(
                written == n && buffer[..written] == packed[..],
                "{}, limit {} of {}: output differs",
                label,
                limit,
                n
            ),
            Err(err) => panic!(
                "{}, limit {} of {}: unexpected error {:?}",
                label, limit, n, err
            ),
        }
    }
    let mut i = if limit < buffer.len() {
        limit
    } else {
        buffer.len()
    };
    while i < buffer.len() {
        assert!(
            buffer[i] == 0xa5,
            "{}, limit {} of {}: wrote past limit at {}",
            label,
            limit,
            n,
            i
        );
        i += 1;
    }
    return;
}

fn test_lcg_text(state: &mut u64, size: usize) -> Vec<u8> {
    let words: [&[u8]; 8] = [
        b"\x6fdin ",
        b"block ",
        b"frame ",
        b"match ",
        b"literal ",
        b"token ",
        b"offset ",
        b"window\n",
    ];
    let mut data: Vec<u8> = vec![0; size];
    let mut i: usize = 0;
    while i < size {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let w = words[(((*state >> 32) as u32) as usize) % words.len()];
        let mut k: usize = 0;
        while k < w.len() {
            if i == size {
                break;
            }
            data[i] = w[k];
            i += 1;
            k += 1;
        }
    }
    return data;
}

struct Append_Writer {
    out: Vec<u8>,
    fail_at: isize,
}

impl Append_Writer {
    fn new(fail_at: isize) -> Append_Writer {
        return Append_Writer {
            out: Vec::new(),
            fail_at,
        };
    }
}

impl Write_Stream for Append_Writer {
    fn write(&mut self, data: &[u8]) -> Result<usize, IO_Error> {
        if self.fail_at >= 0 && self.out.len() + data.len() > self.fail_at as usize {
            let room = if self.fail_at as usize > self.out.len() {
                self.fail_at as usize - self.out.len()
            } else {
                0
            };
            self.out.extend_from_slice(&data[..room]);
            return Err(IO_Error::Short_Write);
        }
        self.out.extend_from_slice(data);
        return Ok(data.len());
    }
}

#[test]
fn bzip2_progress_encode() {
    const BLOCK: usize = 100_000 - 19;
    let size = 950_000;
    let mut state: u64 = 0xb21b;
    let text = test_lcg_text(&mut state, size);
    let mut packed: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed, &text, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("base compress failed: {:?}", err),
    }
    let blocks = (text.len() + BLOCK - 1) / BLOCK;
    let mut log = Progress_Log {
        calls: Vec::new(),
        cancel_at: 0,
    };
    {
        let mut got: Vec<u8> = Vec::new();
        let mut opts = Options::default();
        opts.progress_interval = 1;
        match compress_to_dynamic(
            &mut got,
            &text,
            Level::Level_1,
            progress_options(&mut log, opts),
        ) {
            Ok(()) => {}
            Err(err) => panic!("progress compress failed: {:?}", err),
        }
        assert!(got == packed, "progress compress differs");
        assert_eq!(log.calls.len(), blocks, "memory encode calls");
        let mut ci: usize = 0;
        while ci < log.calls.len() {
            let c = &log.calls[ci];
            assert!(
                c.total_in == text.len() as i64 && c.total_out == -1,
                "memory encode totals {:?}",
                c
            );
            assert!(
                c.bytes_in <= text.len() as i64 && c.bytes_out <= packed.len() as i64,
                "memory encode past end"
            );
            if ci + 1 < log.calls.len() {
                let low = ((ci + 1) * BLOCK) as i64;
                assert!(
                    c.bytes_in >= low && c.bytes_in <= low + 3 * (ci as i64 + 2),
                    "memory encode call {}: {} bytes in",
                    ci,
                    c.bytes_in
                );
            }
            ci += 1;
        }
        let last = &log.calls[log.calls.len() - 1];
        assert!(
            last.bytes_in == text.len() as i64 && last.bytes_out == packed.len() as i64,
            "memory encode last call {:?}",
            last
        );

        log.calls.clear();
        match compress_to_dynamic(
            &mut got,
            &text,
            Level::Level_1,
            progress_options(&mut log, Options::default()),
        ) {
            Ok(()) => {}
            Err(err) => panic!("default interval compress failed: {:?}", err),
        }
        assert_eq!(log.calls.len(), 1, "default interval calls");

        let mut slice_state = BZip2::new();
        let mut slice: Vec<u8> = vec![0; compress_bound(text.len() as isize) as usize];
        log.calls.clear();
        let mut opts2 = Options::default();
        opts2.progress_interval = 1;
        let n = match compress_to_slice(
            Some(&mut slice_state),
            &mut slice,
            &text,
            Level::Level_1,
            progress_options(&mut log, opts2),
        ) {
            Ok(n) => n,
            Err(err) => panic!("slice progress compress failed: {:?}", err),
        };
        assert!(
            n == packed.len() && slice[..n] == packed[..],
            "slice progress output differs"
        );
        assert_eq!(log.calls.len(), blocks, "slice encode calls");

        log.calls.clear();
        log.cancel_at = 2;
        let mut opts3 = Options::default();
        opts3.progress_interval = 1;
        match compress_to_dynamic(
            &mut got,
            &text,
            Level::Level_1,
            progress_options(&mut log, opts3),
        ) {
            Err(err) => assert!(
                err == Error::General(General_Error::Canceled),
                "cancel error {:?}",
                err
            ),
            Ok(()) => panic!("canceled compress succeeded"),
        }
        assert_eq!(got.len(), 0, "canceled output not empty");
        assert_eq!(log.calls.len(), 2, "cancel calls");
        let mut opts4 = Options::default();
        opts4.progress_interval = 1;
        match compress_to_slice(
            Some(&mut slice_state),
            &mut slice,
            &text,
            Level::Level_1,
            progress_options(&mut log, opts4),
        ) {
            Err(err) => assert!(
                err == Error::General(General_Error::Canceled),
                "slice cancel error {:?}",
                err
            ),
            Ok(_) => panic!("slice canceled compress succeeded"),
        }
        log.cancel_at = 0;

        let mut opts5 = Options::default();
        opts5.progress_interval = -1;
        match compress_to_dynamic(&mut got, &text, Level::Level_1, opts5) {
            Err(err) => assert!(err == Error::General(General_Error::Incompatible_Options)),
            Ok(()) => panic!("negative interval accepted"),
        }
        let mut opts6 = Options::default();
        opts6.max_output_size = packed.len() as isize - 1;
        match compress_to_dynamic(&mut got, &text, Level::Level_1, opts6) {
            Err(err) => assert!(err == Error::General(General_Error::Output_Too_Short)),
            Ok(()) => panic!("output limit accepted"),
        }
        log.calls.clear();
        let mut opts7 = Options::default();
        opts7.max_output_size = packed.len() as isize;
        opts7.progress_interval = 1;
        match compress_to_dynamic(
            &mut got,
            &text,
            Level::Level_1,
            progress_options(&mut log, opts7),
        ) {
            Ok(()) => {}
            Err(err) => panic!("exact output limit failed: {:?}", err),
        }
        assert!(got == packed, "exact output limit differs");
        assert_eq!(log.calls.len(), blocks, "exact limit calls");
        let mut opts8 = Options::default();
        opts8.max_memory = BZIP2_STATE_SIZE as isize - 1;
        match compress_to_dynamic(&mut got, &text, Level::Level_1, opts8) {
            Err(err) => assert!(err == Error::General(General_Error::Memory_Limit_Exceeded)),
            Ok(()) => panic!("memory limit accepted"),
        }
        let mut opts9 = Options::default();
        opts9.max_output_size = packed.len() as isize - 1;
        match compress_to_slice(
            Some(&mut slice_state),
            &mut slice,
            &text,
            Level::Level_1,
            opts9,
        ) {
            Err(err) => assert!(err == Error::General(General_Error::Output_Too_Short)),
            Ok(_) => panic!("slice output limit accepted"),
        }
        let mut opts10 = Options::default();
        opts10.progress_interval = -1;
        match compress_to_slice(
            Some(&mut slice_state),
            &mut slice,
            &text,
            Level::Level_1,
            opts10,
        ) {
            Err(err) => assert!(err == Error::General(General_Error::Incompatible_Options)),
            Ok(_) => panic!("slice negative interval accepted"),
        }
    }

    // Writer encoding progress.
    {
        let mut got: Vec<u8> = Vec::new();
        let mut sink = Append_Writer::new(-1);
        let mut bw: Writer<'_, '_> = Writer::default();
        log.calls.clear();
        match writer_init(
            &mut bw,
            &mut sink,
            Level::Level_1,
            progress_options(&mut log, Options::default()),
        ) {
            Ok(()) => {}
            Err(err) => panic!("writer init failed: {:?}", err),
        }
        let mut pos: usize = 0;
        while pos < text.len() {
            let end = if text.len() - pos > 3000 {
                pos + 3000
            } else {
                text.len()
            };
            match writer_write(&mut bw, &text[pos..end]) {
                Ok(n) => assert_eq!(n, end - pos, "writer progress write count"),
                Err(err) => panic!("writer progress write failed: {:?}", err),
            }
            pos = end;
        }
        match writer_finish(&mut bw) {
            Ok(()) => {}
            Err(err) => panic!("writer progress finish failed: {:?}", err),
        }
        writer_destroy(&mut bw);
        got.extend_from_slice(&sink.out);
        assert!(got == packed, "writer progress output differs");
        assert_eq!(log.calls.len(), blocks, "writer encode calls");
        let mut ci: usize = 0;
        while ci < log.calls.len() {
            let c = &log.calls[ci];
            assert!(
                c.total_in == -1
                    && c.total_out == -1
                    && c.bytes_in <= text.len() as i64
                    && c.bytes_out <= packed.len() as i64,
                "writer encode call {:?}",
                c
            );
            ci += 1;
        }
        let last = &log.calls[log.calls.len() - 1];
        assert!(
            last.bytes_in == text.len() as i64 && last.bytes_out == packed.len() as i64,
            "writer encode last call {:?}",
            last
        );

        let mut sink2 = Append_Writer::new(-1);
        let mut bw2: Writer<'_, '_> = Writer::default();
        log.calls.clear();
        log.cancel_at = 2;
        match writer_init(
            &mut bw2,
            &mut sink2,
            Level::Level_1,
            progress_options(&mut log, Options::default()),
        ) {
            Ok(()) => {}
            Err(err) => panic!("writer cancel init failed: {:?}", err),
        }
        let mut pos2: usize = 0;
        let mut cancel_seen = false;
        while pos2 < text.len() {
            let end = if text.len() - pos2 > 3000 {
                pos2 + 3000
            } else {
                text.len()
            };
            match writer_write(&mut bw2, &text[pos2..end]) {
                Ok(n) => pos2 += n,
                Err(err) => {
                    assert!(
                        err == Error::General(General_Error::Canceled),
                        "writer cancel error {:?}",
                        err
                    );
                    cancel_seen = true;
                    break;
                }
            }
        }
        writer_destroy(&mut bw2);
        assert!(cancel_seen, "writer cancel never triggered");
        assert_eq!(log.calls.len(), 2, "writer cancel calls");
        assert_eq!(
            sink2.out.len() as i64,
            log.calls[1].bytes_out,
            "writer cancel output length"
        );
        log.cancel_at = 0;

        let mut sink3 = Append_Writer::new(-1);
        let mut bw3: Writer<'_, '_> = Writer::default();
        let mut opts = Options::default();
        opts.progress_interval = -1;
        match writer_init(&mut bw3, &mut sink3, Level::Level_1, opts) {
            Err(err) => assert!(err == Error::General(General_Error::Incompatible_Options)),
            Ok(()) => panic!("writer negative interval accepted"),
        }
        writer_destroy(&mut bw3);
    }
    return;
}

#[test]
fn bzip2_progress_decode() {
    let mut state: u64 = 0xb21c;
    let text = test_lcg_text(&mut state, 950_000);
    let mut packed: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed, &text, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("compress failed: {:?}", err),
    }
    let mut twice: Vec<u8> = Vec::new();
    twice.extend_from_slice(&packed);
    twice.extend_from_slice(&packed);
    let mut log = Progress_Log {
        calls: Vec::new(),
        cancel_at: 0,
    };
    let mut first: Vec<Progress> = Vec::new();
    let mut ki: usize = 0;
    while ki < STREAM_KINDS.len() {
        let kind = STREAM_KINDS[ki];
        let mut stream = make_test_stream(&packed, kind);
        let mut ctx = if kind == Stream_Kind::Memory {
            init_context_from_slice(&packed)
        } else {
            init_context_from_stream(&mut stream)
        };
        let mut output: Vec<u8> = Vec::new();
        log.calls.clear();
        let mut opts = Options::default();
        opts.progress_interval = 1;
        let result = decompress_from_context(
            &mut output,
            &mut ctx,
            text.len() as isize,
            progress_options(&mut log, opts),
        );
        destroy_context(&mut ctx);
        match result {
            Ok(()) => {}
            Err(err) => panic!("{}: memory decode error {:?}", stream_kind_name(kind), err),
        }
        assert!(
            output == text,
            "{}: memory decode differs",
            stream_kind_name(kind)
        );
        assert_eq!(
            log.calls.len(),
            3,
            "{}: memory decode calls",
            stream_kind_name(kind)
        );
        let want_total_in = if kind == Stream_Kind::One_Byte_No_Seek {
            -1
        } else {
            packed.len() as i64
        };
        let mut ci: usize = 0;
        let mut prev_in: i64 = 0;
        let mut prev_out: i64 = 0;
        while ci < log.calls.len() {
            let c = &log.calls[ci];
            assert!(
                c.total_in == want_total_in && c.total_out == text.len() as i64,
                "{}: totals {:?}",
                stream_kind_name(kind),
                c
            );
            assert!(
                c.bytes_in >= prev_in && c.bytes_out >= prev_out,
                "not monotonic"
            );
            assert!(c.bytes_in <= packed.len() as i64 && c.bytes_out <= text.len() as i64);
            prev_in = c.bytes_in;
            prev_out = c.bytes_out;
            ci += 1;
        }
        if log.calls.len() > 0 {
            assert_eq!(
                log.calls[log.calls.len() - 1].bytes_out,
                text.len() as i64,
                "{}: last call",
                stream_kind_name(kind)
            );
        }
        if first.is_empty() {
            first = log.calls.clone();
        } else {
            let mut c = 0;
            while c < first.len() && c < log.calls.len() {
                assert!(
                    first[c].bytes_in == log.calls[c].bytes_in
                        && first[c].bytes_out == log.calls[c].bytes_out,
                    "{}: progress differs from memory",
                    stream_kind_name(kind)
                );
                c += 1;
            }
        }
        ki += 1;
    }

    {
        let mut output: Vec<u8> = Vec::new();
        log.calls.clear();
        match decompress_from_bytes(
            &mut output,
            &packed,
            text.len() as isize,
            progress_options(&mut log, Options::default()),
        ) {
            Ok(()) => {}
            Err(err) => panic!("memory decode no interval failed: {:?}", err),
        }
        assert_eq!(log.calls.len(), 0, "no interval calls");
        log.calls.clear();
        log.cancel_at = 2;
        let mut opts = Options::default();
        opts.progress_interval = 1;
        match decompress_from_bytes(
            &mut output,
            &packed,
            text.len() as isize,
            progress_options(&mut log, opts),
        ) {
            Err(err) => assert!(
                err == Error::General(General_Error::Canceled),
                "memory decode cancel error {:?}",
                err
            ),
            Ok(()) => panic!("memory decode cancel succeeded"),
        }
        assert_eq!(log.calls.len(), 2, "memory decode cancel calls");
        assert_eq!(
            output.len() as i64,
            log.calls[1].bytes_out,
            "memory decode cancel prefix length"
        );
        assert!(
            output == text[..output.len()],
            "memory decode cancel prefix differs"
        );
        log.cancel_at = 0;
        let mut opts2 = Options::default();
        opts2.progress_interval = -1;
        match decompress_from_bytes(&mut output, &packed, text.len() as isize, opts2) {
            Err(err) => assert!(err == Error::General(General_Error::Incompatible_Options)),
            Ok(()) => panic!("negative interval decode accepted"),
        }
    }

    // Writer decode progress across streams.
    log.calls.clear();
    let mut first_writer: Vec<Progress> = Vec::new();
    let mut ki2: usize = 0;
    while ki2 < STREAM_KINDS.len() {
        let kind = STREAM_KINDS[ki2];
        let mut stream = make_test_stream(&twice, kind);
        let mut ctx = if kind == Stream_Kind::Memory {
            init_context_from_slice(&twice)
        } else {
            init_context_from_stream(&mut stream)
        };
        let mut aw = Append_Writer::new(-1);
        let mut opts = Options::default();
        opts.chunk_size = 65536;
        log.calls.clear();
        let result = decompress_to_writer(&mut aw, &mut ctx, -1, progress_options(&mut log, opts));
        destroy_context(&mut ctx);
        match result {
            Ok(()) => {}
            Err(err) => panic!("{}: writer decode error {:?}", stream_kind_name(kind), err),
        }
        assert!(
            aw.out.len() == 2 * text.len()
                && aw.out[..text.len()] == text[..]
                && aw.out[text.len()..] == text[..],
            "{}: writer decode output differs",
            stream_kind_name(kind)
        );
        assert!(
            log.calls.len() >= 2 * text.len() / 65536,
            "{}: writer decode {} calls",
            stream_kind_name(kind),
            log.calls.len()
        );
        let want_total_in = if kind == Stream_Kind::One_Byte_No_Seek {
            -1
        } else {
            twice.len() as i64
        };
        let mut ci: usize = 0;
        let mut prev_out: i64 = 0;
        while ci < log.calls.len() {
            let c = &log.calls[ci];
            assert!(
                c.total_in == want_total_in
                    && c.total_out == -1
                    && c.bytes_in <= twice.len() as i64
                    && c.bytes_out <= (2 * text.len()) as i64,
                "{}: writer totals {:?}",
                stream_kind_name(kind),
                c
            );
            assert!(
                c.bytes_out > prev_out && c.bytes_out - prev_out <= 65536,
                "{}: writer step {:?} after {}",
                stream_kind_name(kind),
                c.bytes_out,
                prev_out
            );
            prev_out = c.bytes_out;
            ci += 1;
        }
        if log.calls.len() > 0 {
            assert_eq!(
                log.calls[log.calls.len() - 1].bytes_out,
                (2 * text.len()) as i64,
                "{}: writer last call",
                stream_kind_name(kind)
            );
        }
        if first_writer.is_empty() {
            first_writer = log.calls.clone();
        } else {
            let mut c = 0;
            while c < first_writer.len() && c < log.calls.len() {
                assert!(
                    first_writer[c].bytes_in == log.calls[c].bytes_in
                        && first_writer[c].bytes_out == log.calls[c].bytes_out,
                    "{}: writer progress differs from memory at call {}: {:?} vs {:?} (len {})",
                    stream_kind_name(kind),
                    c,
                    log.calls[c],
                    first_writer[c],
                    log.calls.len()
                );
                c += 1;
            }
        }
        ki2 += 1;
    }

    {
        let mut ctx = init_context_from_slice(&packed);
        let mut aw = Append_Writer::new(-1);
        let mut opts = Options::default();
        opts.chunk_size = 65536;
        log.calls.clear();
        log.cancel_at = 2;
        match decompress_to_writer(
            &mut aw,
            &mut ctx,
            text.len() as isize,
            progress_options(&mut log, opts),
        ) {
            Err(err) => assert!(
                err == Error::General(General_Error::Canceled),
                "writer decode cancel error {:?}",
                err
            ),
            Ok(()) => panic!("writer decode cancel succeeded"),
        }
        assert_eq!(log.calls.len(), 2, "writer decode cancel calls");
        assert_eq!(
            aw.out.len() as i64,
            log.calls[1].bytes_out,
            "writer decode cancel prefix length"
        );
        assert_eq!(
            log.calls[1].total_out,
            text.len() as i64,
            "writer decode cancel total_out"
        );
        log.cancel_at = 0;
        destroy_context(&mut ctx);
    }

    // Reader progress and cancellation.
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut r: Reader<'_, '_, '_> = Reader::default();
        log.calls.clear();
        match reader_init(
            &mut r,
            &mut ctx,
            -1,
            progress_options(&mut log, Options::default()),
        ) {
            Ok(()) => {}
            Err(err) => panic!("reader init failed: {:?}", err),
        }
        let mut total: usize = 0;
        let mut buffer: [u8; 3000] = [0; 3000];
        loop {
            match reader_read(&mut r, &mut buffer) {
                Ok(n) => total += n,
                Err(err) => {
                    assert!(
                        err == Error::IO(IO_Error::EOF),
                        "reader drain error {:?}",
                        err
                    );
                    break;
                }
            }
        }
        reader_destroy(&mut r);
        destroy_context(&mut ctx);
        assert_eq!(total, text.len(), "reader drain length");
        assert_eq!(log.calls.len(), (text.len() + 2999) / 3000, "reader calls");
        let mut ci: usize = 0;
        while ci < log.calls.len() {
            let c = &log.calls[ci];
            assert!(
                c.total_in == packed.len() as i64
                    && c.total_out == -1
                    && c.bytes_in <= packed.len() as i64
                    && c.bytes_out <= text.len() as i64,
                "reader progress {:?}",
                c
            );
            let want_out = ((ci + 1) * 3000).min(text.len()) as i64;
            assert_eq!(c.bytes_out, want_out, "reader call {} bytes out", ci);
            ci += 1;
        }
    }
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut r: Reader<'_, '_, '_> = Reader::default();
        log.calls.clear();
        log.cancel_at = 2;
        match reader_init(
            &mut r,
            &mut ctx,
            -1,
            progress_options(&mut log, Options::default()),
        ) {
            Ok(()) => {}
            Err(err) => panic!("reader cancel init failed: {:?}", err),
        }
        let mut buffer: [u8; 3000] = [0; 3000];
        let r1 = reader_read(&mut r, &mut buffer);
        let r2 = reader_read(&mut r, &mut buffer);
        let r3 = reader_read(&mut r, &mut buffer);
        assert_eq!(r1, Ok(3000), "reader cancel read 1");
        assert_eq!(r2, Ok(3000), "reader cancel read 2");
        match r3 {
            Err(err) => assert!(
                err == Error::General(General_Error::Canceled),
                "reader cancel read 3 error {:?}",
                err
            ),
            Ok(n) => panic!("reader cancel read 3 returned {}", n),
        }
        reader_destroy(&mut r);
        destroy_context(&mut ctx);
        log.cancel_at = 0;
    }
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut r: Reader<'_, '_, '_> = Reader::default();
        let mut opts = Options::default();
        opts.progress_interval = -1;
        match reader_init(&mut r, &mut ctx, -1, opts) {
            Err(err) => assert!(
                err == Error::General(General_Error::Incompatible_Options),
                "reader negative interval error {:?}",
                err
            ),
            Ok(()) => panic!("reader negative interval accepted"),
        }
        reader_destroy(&mut r);
        destroy_context(&mut ctx);
    }
    return;
}

#[test]
fn bzip2_memory_fixes() {
    let mut text: Vec<u8> = vec![0; 400_000];
    let mut i: usize = 0;
    while i < text.len() {
        text[i] = (i * 7 + i / 251) as u8;
        i += 1;
    }
    let mut packed: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed, &text, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("compress failed: {:?}", err),
    }
    let memories: [isize; 3] = [0, 500_000, 1_000_000];
    let mut mi: usize = 0;
    while mi < memories.len() {
        let mut output: Vec<u8> = Vec::new();
        let mut opts = Options::default();
        opts.max_memory = memories[mi];
        let result = decompress_from_bytes(&mut output, &packed, -1, opts);
        match result {
            Ok(()) => assert!(output == text, "max_memory {} output differs", memories[mi]),
            Err(err) => panic!("max_memory {}: {:?}", memories[mi], err),
        }
        mi += 1;
    }
    let mut output: Vec<u8> = Vec::new();
    let mut opts = Options::default();
    opts.max_memory = 1000;
    match decompress_from_bytes(&mut output, &packed, -1, opts) {
        Err(err) => assert!(
            err == Error::General(General_Error::Memory_Limit_Exceeded),
            "small max_memory error {:?}",
            err
        ),
        Ok(()) => panic!("small max_memory accepted"),
    }
    let mut opts2 = Options::default();
    opts2.max_memory = -1;
    match decompress_from_bytes(&mut output, &packed, -1, opts2) {
        Err(err) => assert!(
            err == Error::General(General_Error::Incompatible_Options),
            "negative max_memory error {:?}",
            err
        ),
        Ok(()) => panic!("negative max_memory accepted"),
    }

    assert_eq!(writer_buffer_size(Level(0)), -1, "level 0 buffer size");
    let levels: [Level; 2] = [Level::Level_1, Level::Level_9];
    let mut li: usize = 0;
    while li < levels.len() {
        let size = writer_buffer_size(levels[li]);
        let buffer_sizes: [usize; 2] = [size as usize - 1, size as usize];
        let mut bi: usize = 0;
        while bi < buffer_sizes.len() {
            let mut buffer: Vec<u8> = vec![0; buffer_sizes[bi]];
            let mut sink = Append_Writer::new(-1);
            let mut bw: Writer<'_, '_> = Writer::default();
            let mut opts3 = Options::default();
            opts3.buffer = Some(&mut buffer);
            let result = writer_init(&mut bw, &mut sink, levels[li], opts3);
            let want_ok = buffer_sizes[bi] == size as usize;
            match result {
                Ok(()) => assert!(want_ok, "level {} buffer {} accepted", li, buffer_sizes[bi]),
                Err(err) => {
                    assert!(
                        !want_ok,
                        "level {} buffer {} failed: {:?}",
                        li, buffer_sizes[bi], err
                    );
                    assert!(
                        err == Error::General(General_Error::Incompatible_Options),
                        "level {} buffer {} error {:?}",
                        li,
                        buffer_sizes[bi],
                        err
                    );
                }
            }
            writer_destroy(&mut bw);
            assert_eq!(buffer.len(), buffer_sizes[bi], "buffer length changed");
            bi += 1;
        }
        li += 1;
    }
    return;
}

#[test]
fn bzip2_writer_reader_options_and_errors() {
    let mut state: u64 = 0x5ee1;
    let mut data = test_lcg_text(&mut state, 200_000);
    data.truncate(200_000);
    let mut packed: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed, &data, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("compress failed: {:?}", err),
    }

    // Caller buffer size accepted by bzip2 streaming decoder, including 1 byte.
    let sizes: [usize; 3] = [1, 5000, 1 << 20];
    let mut si: usize = 0;
    while si < sizes.len() {
        let size = sizes[si];
        let mut buffer: Vec<u8> = vec![0; size];
        let mut aw = Append_Writer::new(-1);
        let mut ctx = init_context_from_slice(&packed);
        let mut opts = Options::default();
        opts.buffer = Some(&mut buffer);
        let result = decompress_to_writer(&mut aw, &mut ctx, -1, opts);
        destroy_context(&mut ctx);
        match result {
            Ok(()) => assert!(aw.out == data, "buffer {} output differs", size),
            Err(err) => panic!("buffer {}: {:?}", size, err),
        }
        assert_eq!(buffer.len(), size, "buffer {} length changed", size);
        buffer.clear();
        si += 1;
    }

    // max_memory thresholds for writer decode.
    let memories: [isize; 4] = [400_000, 600_000, 1_200_000, 3_000_000];
    let mut mi: usize = 0;
    while mi < memories.len() {
        let memory = memories[mi];
        let mut aw = Append_Writer::new(-1);
        let mut ctx = init_context_from_slice(&packed);
        let mut opts = Options::default();
        opts.max_memory = memory;
        opts.chunk_size = 4096;
        let result = decompress_to_writer(&mut aw, &mut ctx, -1, opts);
        destroy_context(&mut ctx);
        if memory < 600_000 {
            match result {
                Err(err) => assert!(
                    err == Error::General(General_Error::Memory_Limit_Exceeded),
                    "memory {} error {:?}",
                    memory,
                    err
                ),
                Ok(()) => panic!("memory {} accepted", memory),
            }
        } else {
            match result {
                Ok(()) => assert!(aw.out == data, "memory {} output differs", memory),
                Err(err) => panic!("memory {}: {:?}", memory, err),
            }
        }
        mi += 1;
    }

    // Negative options for writer decode.
    let mut ni: usize = 0;
    while ni < 3 {
        let mut opts = Options::default();
        if ni == 0 {
            opts.max_memory = -1;
        } else if ni == 1 {
            opts.chunk_size = -1;
        } else {
            opts.max_output_size = -1;
        }
        let mut aw = Append_Writer::new(-1);
        let mut ctx = init_context_from_slice(&packed);
        let result = decompress_to_writer(&mut aw, &mut ctx, -1, opts);
        destroy_context(&mut ctx);
        match result {
            Err(err) => assert!(
                err == Error::General(General_Error::Incompatible_Options),
                "negative option {} error {:?}",
                ni,
                err
            ),
            Ok(()) => panic!("negative option {} accepted", ni),
        }
        ni += 1;
    }

    let mut aw = Append_Writer::new(-1);
    let mut ctx = init_context_from_slice(&packed);
    let mut opts = Options::default();
    opts.max_output_size = data.len() as isize;
    match decompress_to_writer(&mut aw, &mut ctx, (2 * data.len()) as isize, opts) {
        Err(err) => assert!(
            err == Error::General(General_Error::Output_Too_Short),
            "expected over max output error {:?}",
            err
        ),
        Ok(()) => panic!("expected over max output accepted"),
    }
    destroy_context(&mut ctx);

    // Sink failure during writer decode.
    let fail_ats: [isize; 4] = [0, 1, 100_000, data.len() as isize - 1];
    let mut fi: usize = 0;
    while fi < fail_ats.len() {
        let fail_at = fail_ats[fi];
        let mut aw = Append_Writer::new(fail_at);
        let mut ctx = init_context_from_slice(&packed);
        let mut opts = Options::default();
        opts.chunk_size = 4096;
        let result = decompress_to_writer(&mut aw, &mut ctx, -1, opts);
        destroy_context(&mut ctx);
        match result {
            Err(err) => assert!(
                err == Error::IO(IO_Error::Short_Write),
                "fail at {} error {:?}",
                fail_at,
                err
            ),
            Ok(()) => panic!("fail at {} succeeded", fail_at),
        }
        assert!(
            aw.out == data[..fail_at as usize],
            "fail at {}: {} bytes written",
            fail_at,
            aw.out.len()
        );
        fi += 1;
    }

    // Reader options and chunked streaming reads.
    let mut ki: usize = 0;
    while ki < STREAM_KINDS.len() {
        let kind = STREAM_KINDS[ki];
        let mut stream = make_test_stream(&packed, kind);
        let mut ctx = if kind == Stream_Kind::Memory {
            init_context_from_slice(&packed)
        } else {
            init_context_from_stream(&mut stream)
        };
        let mut r: Reader<'_, '_, '_> = Reader::default();
        match reader_init(&mut r, &mut ctx, -1, Options::default()) {
            Ok(()) => {}
            Err(err) => panic!("{}: reader init failed: {:?}", stream_kind_name(kind), err),
        }
        let mut output: Vec<u8> = Vec::new();
        let mut buffer: Vec<u8> = vec![0; 100];
        loop {
            match reader_read(&mut r, &mut buffer) {
                Ok(n) => {
                    assert!(n > 0, "{}: empty read without EOF", stream_kind_name(kind));
                    output.extend_from_slice(&buffer[..n]);
                }
                Err(err) => {
                    assert!(
                        err == Error::IO(IO_Error::EOF),
                        "{}: reader ended with {:?}",
                        stream_kind_name(kind),
                        err
                    );
                    break;
                }
            }
        }
        assert!(
            output == data,
            "{}: reader output differs",
            stream_kind_name(kind)
        );
        match reader_read(&mut r, &mut buffer) {
            Err(err) => assert!(
                err == Error::IO(IO_Error::EOF),
                "{}: read after EOF {:?}",
                stream_kind_name(kind),
                err
            ),
            Ok(n) => panic!("{}: read after EOF returned {}", stream_kind_name(kind), n),
        }
        match reader_read(&mut r, &mut []) {
            Ok(0) => {}
            Ok(n) => panic!(
                "{}: empty read after EOF returned {}",
                stream_kind_name(kind),
                n
            ),
            Err(err) => panic!(
                "{}: empty read after EOF gave {:?}",
                stream_kind_name(kind),
                err
            ),
        }
        reader_destroy(&mut r);
        destroy_context(&mut ctx);
        ki += 1;
    }

    // Reader options errors.
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut r: Reader<'_, '_, '_> = Reader::default();
        let mut opts2 = Options::default();
        opts2.max_output_size = data.len() as isize;
        match reader_init(&mut r, &mut ctx, (2 * data.len()) as isize, opts2) {
            Err(err) => assert!(err == Error::General(General_Error::Output_Too_Short)),
            Ok(()) => panic!("reader expected over max accepted"),
        }
        reader_destroy(&mut r);
        destroy_context(&mut ctx);
    }
    {
        let mut ctx = init_context_from_slice(&packed);
        let mut r: Reader<'_, '_, '_> = Reader::default();
        let mut opts2 = Options::default();
        opts2.max_memory = 1000;
        match reader_init(&mut r, &mut ctx, -1, opts2) {
            Ok(()) => {
                let mut buffer: [u8; 100] = [0; 100];
                match reader_read(&mut r, &mut buffer) {
                    Err(err) => assert!(
                        err == Error::General(General_Error::Memory_Limit_Exceeded),
                        "reader memory error {:?}",
                        err
                    ),
                    Ok(_) => panic!("reader memory limit accepted"),
                }
            }
            Err(err) => assert!(
                err == Error::General(General_Error::Memory_Limit_Exceeded),
                "reader init memory error {:?}",
                err
            ),
        }
        reader_destroy(&mut r);
        destroy_context(&mut ctx);
    }

    // Writer encode identity, failures, closed state and options.
    let mut want: Vec<u8> = Vec::new();
    {
        let mut sink = Append_Writer::new(-1);
        let mut bw: Writer<'_, '_> = Writer::default();
        match writer_init(&mut bw, &mut sink, Level::Level_1, Options::default()) {
            Ok(()) => {}
            Err(err) => panic!("writer init failed: {:?}", err),
        }
        let mut pos: usize = 0;
        while pos < data.len() {
            let end = if data.len() - pos > 5000 {
                pos + 5000
            } else {
                data.len()
            };
            match writer_write(&mut bw, &data[pos..end]) {
                Ok(n) => assert_eq!(n, end - pos, "writer write count"),
                Err(err) => panic!("writer write failed: {:?}", err),
            }
            pos = end;
        }
        match writer_finish(&mut bw) {
            Ok(()) => {}
            Err(err) => panic!("writer finish failed: {:?}", err),
        }
        writer_destroy(&mut bw);
        want.extend_from_slice(&sink.out);
    }
    assert!(want == packed, "writer identity differs");

    let fail_ats2: [isize; 5] = [0, 1, 3, 10_000, want.len() as isize - 1];
    let mut fi2: usize = 0;
    while fi2 < fail_ats2.len() {
        let fail_at = fail_ats2[fi2];
        let mut sink = Append_Writer::new(fail_at);
        let mut bw: Writer<'_, '_> = Writer::default();
        match writer_init(&mut bw, &mut sink, Level::Level_1, Options::default()) {
            Ok(()) => {}
            Err(err) => panic!("writer fail init failed: {:?}", err),
        }
        let mut write_err: Option<Error> = None;
        match writer_write(&mut bw, &data) {
            Ok(_) => {}
            Err(err) => write_err = Some(err),
        }
        if write_err.is_none() {
            match writer_finish(&mut bw) {
                Ok(()) => {}
                Err(err) => write_err = Some(err),
            }
        }
        writer_destroy(&mut bw);
        let err = match write_err {
            Some(err) => err,
            None => panic!("writer fail at {} succeeded", fail_at),
        };
        assert!(
            err == Error::IO(IO_Error::Short_Write),
            "writer fail at {} error {:?}",
            fail_at,
            err
        );
        assert!(
            sink.out.len() as isize == fail_at && sink.out == want[..fail_at as usize],
            "writer fail at {}: {} bytes written",
            fail_at,
            sink.out.len()
        );
        fi2 += 1;
    }

    {
        let mut sink = Append_Writer::new(-1);
        let mut bw: Writer<'_, '_> = Writer::default();
        match writer_init(&mut bw, &mut sink, Level::Level_1, Options::default()) {
            Ok(()) => {}
            Err(err) => panic!("writer finish init failed: {:?}", err),
        }
        match writer_write(&mut bw, &data[..100]) {
            Ok(n) => assert_eq!(n, 100, "writer finish write count"),
            Err(err) => panic!("writer finish write failed: {:?}", err),
        }
        match writer_finish(&mut bw) {
            Ok(()) => {}
            Err(err) => panic!("first writer finish failed: {:?}", err),
        }
        match writer_finish(&mut bw) {
            Ok(()) => {}
            Err(err) => panic!("second writer finish failed: {:?}", err),
        }
        match writer_write(&mut bw, &data[..1]) {
            Err(err) => assert!(
                err == Error::IO(IO_Error::Closed),
                "write after finish error {:?}",
                err
            ),
            Ok(_) => panic!("write after finish accepted"),
        }
        writer_destroy(&mut bw);
    }
    {
        let mut sink = Append_Writer::new(-1);
        let mut bw: Writer<'_, '_> = Writer::default();
        let mut opts3 = Options::default();
        opts3.max_memory = 1 << 20;
        match writer_init(&mut bw, &mut sink, Level::Level_1, opts3) {
            Err(err) => assert!(
                err == Error::General(General_Error::Memory_Limit_Exceeded),
                "writer memory error {:?}",
                err
            ),
            Ok(()) => panic!("writer memory limit accepted"),
        }
        writer_destroy(&mut bw);
        let mut bw2: Writer<'_, '_> = Writer::default();
        match writer_init(&mut bw2, &mut sink, Level(10), Options::default()) {
            Err(err) => assert!(
                err == Error::General(General_Error::Incompatible_Options),
                "writer level error {:?}",
                err
            ),
            Ok(()) => panic!("writer level 10 accepted"),
        }
        writer_destroy(&mut bw2);
    }
    return;
}

#[test]
fn bzip2_reader_empty_read_before_error() {
    let mut state: u64 = 0xf17a;
    let data = test_lcg_text(&mut state, 40_000);
    let mut packed: Vec<u8> = Vec::new();
    match compress_to_dynamic(&mut packed, &data, Level::Level_1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("compress failed: {:?}", err),
    }
    let plen = packed.len();
    packed[plen - 3] ^= 0x55;
    let mut ctx = init_context_from_slice(&packed);
    let mut r: Reader<'_, '_, '_> = Reader::default();
    match reader_init(&mut r, &mut ctx, -1, Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("reader init failed: {:?}", err),
    }
    let mut output: Vec<u8> = Vec::new();
    let mut buffer: [u8; 100] = [0; 100];
    let mut held: usize = 0;
    loop {
        let waiting = r.flushed < r.written;
        let stored = r.err;
        match reader_read(&mut r, &mut []) {
            Ok(0) => {
                assert!(
                    waiting || stored.is_none(),
                    "empty read succeeded while an error was recorded"
                );
            }
            Ok(n) => panic!("empty read returned {}", n),
            Err(err) => {
                assert!(!waiting, "empty read with data waiting returned an error");
                match stored {
                    Some(want) => {
                        assert!(err == want, "empty read gave {:?}, want {:?}", err, want)
                    }
                    None => panic!("empty read returned unexpected error {:?}", err),
                }
            }
        }
        if waiting {
            if stored.is_some() {
                held += 1;
            }
        }
        match reader_read(&mut r, &mut buffer) {
            Ok(n) => output.extend_from_slice(&buffer[..n]),
            Err(err) => {
                assert!(
                    err == Error::BZip2(BZip2_Error::Stream_Checksum_Failed),
                    "corrupt reader error {:?}",
                    err
                );
                break;
            }
        }
    }
    assert!(held > 0, "no empty read while an error waited behind data");
    assert!(output == data, "corrupt reader output differs");
    reader_destroy(&mut r);
    destroy_context(&mut ctx);
    return;
}
