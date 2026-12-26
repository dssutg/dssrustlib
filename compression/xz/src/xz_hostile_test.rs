#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::common::*;
use crate::crc::{crc32, crc64_xz};
use crate::decompress::*;
use crate::filters::*;
use crate::lzma::common as lzma_common;
use crate::lzma::compress as lzma_compress;
use crate::lzma::errors::*;
use crate::lzma::io as lzma_io;
use crate::lzma::io::Compress_Options;
use crate::sha256::Sha256;
use crate::xz_test::*;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Xz_Size_Mode {
    #[default]
    Absent,
    Correct,
    Value,
    Raw,
}

#[derive(Clone, Default)]
pub struct Xz_Size {
    pub mode: Xz_Size_Mode,
    pub value: u64,
    pub raw: Vec<u8>,
}

#[derive(Clone, Default)]
pub struct Xz_Craft_Block {
    pub size_byte: Option<u8>,
    pub flags_extra: u8,
    pub compressed: Xz_Size,
    pub uncompressed: Xz_Size,
    pub filter_count: i64,
    pub filters: Vec<u8>,
    pub header_padding: u8,
    pub header_crc_xor: u32,
    pub plain_set: bool,
    pub plain: Vec<u8>,
    pub lzma2: Vec<u8>,
    pub extra_data: Vec<u8>,
    pub block_padding: u8,
    pub check_xor: u8,
}

#[derive(Clone, Default)]
pub struct Xz_Craft {
    pub bad_magic: bool,
    pub stream_flags: [u8; 2],
    pub header_crc_xor: u32,
    pub blocks: Vec<Xz_Craft_Block>,
    pub index_count_delta: i64,
    pub index_count_raw: Vec<u8>,
    pub unpadded_delta: i64,
    pub uncompressed_delta: i64,
    pub unpadded_value: Option<u64>,
    pub index_padding: u8,
    pub index_crc_xor: u32,
    pub backward_delta: i64,
    pub footer_flags: Option<[u8; 2]>,
    pub footer_crc_xor: u32,
    pub bad_footer_magic: bool,
    pub truncate: i64,
    pub tail: Vec<u8>,
}

pub struct Xz_Hostile {
    pub label: &'static str,
    pub craft: Xz_Craft,
    pub err: Option<Error>,
    pub limit: i64,
}

const XZ_CRAFT_PLAIN: &[u8] = b"\x4fdin xz";

pub fn xz_put_vli(out: &mut Vec<u8>, value: u64) {
    let mut v = value;
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
    return;
}

pub fn xz_put_u32(out: &mut Vec<u8>, v: u32) {
    out.push(v as u8);
    out.push((v >> 8) as u8);
    out.push((v >> 16) as u8);
    out.push((v >> 24) as u8);
    return;
}

pub fn xz_put_u64(out: &mut Vec<u8>, v: u64) {
    xz_put_u32(out, v as u32);
    xz_put_u32(out, (v >> 32) as u32);
    return;
}

fn xz_put_size(out: &mut Vec<u8>, size: &Xz_Size, correct: u64) {
    match size.mode {
        Xz_Size_Mode::Absent => {}
        Xz_Size_Mode::Correct => xz_put_vli(out, correct),
        Xz_Size_Mode::Value => xz_put_vli(out, size.value),
        Xz_Size_Mode::Raw => out.extend_from_slice(&size.raw[..]),
    }
    return;
}

pub fn xz_craft(c: &Xz_Craft) -> Vec<u8> {
    let mut out = Vec::new();
    let check_id = c.stream_flags[1] & 0x0F;
    let sizes = CHECK_SIZES;
    let check_size = sizes[check_id as usize];
    out.extend_from_slice(&[0xFD, b'7', b'z', b'X', b'Z', 0x00]);
    if c.bad_magic {
        out[1] = b'8';
    }
    out.push(c.stream_flags[0]);
    out.push(c.stream_flags[1]);
    let flags_crc = crc32(&c.stream_flags[..], 0) ^ c.header_crc_xor;
    xz_put_u32(&mut out, flags_crc);
    let default_blocks = vec![Xz_Craft_Block::default()];
    let blocks: &Vec<Xz_Craft_Block>;
    if c.blocks.is_empty() {
        blocks = &default_blocks;
    } else {
        blocks = &c.blocks;
    }
    let mut records: Vec<[u64; 2]> = Vec::new();
    for b in blocks {
        let plain: Vec<u8>;
        if b.plain.is_empty() && !b.plain_set {
            plain = XZ_CRAFT_PLAIN.to_vec();
        } else {
            plain = b.plain.clone();
        }
        let mut lzma2 = Vec::new();
        if !b.lzma2.is_empty() {
            lzma2.extend_from_slice(&b.lzma2[..]);
        } else {
            let mut done: usize = 0;
            while done < plain.len() {
                let mut n = plain.len() - done;
                if n > 1 << 16 {
                    n = 1 << 16;
                }
                lzma2.push(if done == 0 { 0x01 } else { 0x02 });
                lzma2.push(((n - 1) >> 8) as u8);
                lzma2.push((n - 1) as u8);
                lzma2.extend_from_slice(&plain[done..done + n]);
                done += n;
            }
            lzma2.push(0x00);
        }
        let data_size = lzma2.len() + b.extra_data.len();
        let mut header = Vec::new();
        let mut count = b.filter_count;
        if count < 1 {
            count = 1;
        }
        let mut flags = ((count - 1) as u8) | b.flags_extra;
        if b.compressed.mode != Xz_Size_Mode::Absent {
            flags |= 0x40;
        }
        if b.uncompressed.mode != Xz_Size_Mode::Absent {
            flags |= 0x80;
        }
        header.push(0);
        header.push(flags);
        xz_put_size(&mut header, &b.compressed, data_size as u64);
        xz_put_size(&mut header, &b.uncompressed, plain.len() as u64);
        if !b.filters.is_empty() {
            header.extend_from_slice(&b.filters[..]);
        } else {
            header.extend_from_slice(&[0x21, 0x01, 0x00]);
        }
        while (header.len() + 4) % 4 != 0 {
            header.push(b.header_padding);
        }
        let size_byte = match b.size_byte {
            Some(v) => v,
            None => ((header.len() + 4) / 4 - 1) as u8,
        };
        header[0] = size_byte;
        let hcrc = crc32(&header[..], 0) ^ b.header_crc_xor;
        xz_put_u32(&mut header, hcrc);
        let block_start = out.len();
        out.extend_from_slice(&header[..]);
        out.extend_from_slice(&lzma2[..]);
        out.extend_from_slice(&b.extra_data[..]);
        while (out.len() - block_start) % 4 != 0 {
            out.push(b.block_padding);
        }
        let check_start = out.len();
        match check_id {
            0 => {}
            1 => {
                xz_put_u32(&mut out, crc32(&plain[..], 0));
            }
            4 => {
                xz_put_u64(&mut out, crc64_xz(&plain[..], 0));
            }
            10 => {
                let mut h = Sha256::new();
                h.update(&plain[..]);
                let mut digest = [0u8; 32];
                h.finalize(&mut digest[..]);
                out.extend_from_slice(&digest[..]);
            }
            _ => {
                let mut k: usize = 0;
                while k < check_size {
                    out.push(0);
                    k += 1;
                }
            }
        }
        if check_size > 0 {
            out[check_start] ^= b.check_xor;
        }
        records.push([
            (header.len() + data_size + check_size) as u64,
            plain.len() as u64,
        ]);
    }
    let index_start = out.len();
    out.push(0);
    if !c.index_count_raw.is_empty() {
        out.extend_from_slice(&c.index_count_raw[..]);
    } else {
        let count = records.len() as i64 + c.index_count_delta;
        xz_put_vli(&mut out, count as u64);
    }
    let mut ri: usize = 0;
    while ri < records.len() {
        let mut unpadded = records[ri][0];
        let mut uncompressed = records[ri][1];
        if ri == 0 {
            unpadded = (unpadded as i64 + c.unpadded_delta) as u64;
            uncompressed = (uncompressed as i64 + c.uncompressed_delta) as u64;
            match c.unpadded_value {
                Some(v) => unpadded = v,
                None => {}
            }
        }
        if ri == 1 && c.unpadded_delta != 0 && records.len() == 2 {
            unpadded = (unpadded as i64 - c.unpadded_delta) as u64;
            uncompressed = (uncompressed as i64 - c.uncompressed_delta) as u64;
        }
        xz_put_vli(&mut out, unpadded);
        xz_put_vli(&mut out, uncompressed);
        ri += 1;
    }
    while (out.len() - index_start) % 4 != 0 {
        out.push(c.index_padding);
    }
    let icrc = crc32(&out[index_start..], 0) ^ c.index_crc_xor;
    xz_put_u32(&mut out, icrc);
    let index_size = out.len() - index_start;
    let mut footer = [0u8; 12];
    let flags = match c.footer_flags {
        Some(v) => v,
        None => c.stream_flags,
    };
    let back = (index_size as i64 / 4 - 1 + c.backward_delta) as u32;
    footer[4] = back as u8;
    footer[5] = (back >> 8) as u8;
    footer[6] = (back >> 16) as u8;
    footer[7] = (back >> 24) as u8;
    footer[8] = flags[0];
    footer[9] = flags[1];
    footer[10] = b'Y';
    footer[11] = b'Z';
    if c.bad_footer_magic {
        footer[11] = b'Q';
    }
    let fcrc = crc32(&footer[4..10], 0) ^ c.footer_crc_xor;
    footer[0] = fcrc as u8;
    footer[1] = (fcrc >> 8) as u8;
    footer[2] = (fcrc >> 16) as u8;
    footer[3] = (fcrc >> 24) as u8;
    out.extend_from_slice(&footer[..]);
    out.extend_from_slice(&c.tail[..]);
    if c.truncate > 0 {
        let new_len = (c.truncate - 1) as usize;
        out.truncate(new_len);
    }
    return out;
}

fn err_of(r: Result<(), Error>) -> Option<Error> {
    match r {
        Ok(()) => return None,
        Err(e) => return Some(e),
    }
}

#[test]
fn test_xz_hostile() {
    let big_plain = vec![0u8; 1 << 20];
    let mut bomb = Vec::new();
    let bomb_res = lzma_compress::compress_lzma2_to_dynamic(
        &mut bomb,
        &big_plain,
        lzma_common::level_options(crate::Level::Level_6),
        Compress_Options::default(),
    );
    assert_eq!(bomb_res.is_ok(), true);
    let lclp = vec![
        0xE0, 0x00, 0x06, 0x00, 0x05, 13, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let no_reset_copy = vec![
        0x02, 0x00, 0x06, b'O', b'd', b'i', b'n', b' ', b'x', b'z', 0x00,
    ];
    let no_reset_lzma = vec![
        0xA0, 0x00, 0x06, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let mut filtered = XZ_CRAFT_PLAIN.to_vec();
    let mut delta = Delta_State::default();
    delta_init(&mut delta, 4);
    delta_encode(&mut delta, &mut filtered[..]);
    let mut branch = Branch_State::default();
    branch_init(&mut branch, Branch_Arch::X86, 0);
    branch_encode(&mut branch, &mut filtered[..]);
    let mut filtered_lzma2 = Vec::new();
    filtered_lzma2.push(0x01);
    filtered_lzma2.push(0x00);
    filtered_lzma2.push((filtered.len() - 1) as u8);
    filtered_lzma2.extend_from_slice(&filtered[..]);
    filtered_lzma2.push(0x00);
    let two_blocks = vec![Xz_Craft_Block::default(), Xz_Craft_Block::default()];
    let mut second_copy_b = Xz_Craft_Block::default();
    second_copy_b.lzma2 = no_reset_copy.clone();
    let second_copy = vec![Xz_Craft_Block::default(), second_copy_b];
    let mut second_lzma_b = Xz_Craft_Block::default();
    second_lzma_b.lzma2 = no_reset_lzma.clone();
    let second_lzma = vec![Xz_Craft_Block::default(), second_lzma_b];
    let tiny_blocks = vec![Xz_Craft_Block::default(); 2000];
    let delta_id = vec![0x03, 0x01, 0x00];

    // Build cases in a direct Vec to keep Rust borrow rules simple.
    let mut v: Vec<Xz_Hostile> = Vec::new();
    v.push(Xz_Hostile {
        label: "valid, CRC32",
        craft: Xz_Craft {
            stream_flags: [0, 1],
            ..Xz_Craft::default()
        },
        err: None,
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "valid, no check",
        craft: Xz_Craft {
            stream_flags: [0, 0],
            ..Xz_Craft::default()
        },
        err: None,
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "valid, CRC64",
        craft: Xz_Craft {
            stream_flags: [0, 4],
            ..Xz_Craft::default()
        },
        err: None,
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "valid, SHA-256",
        craft: Xz_Craft {
            stream_flags: [0, 10],
            ..Xz_Craft::default()
        },
        err: None,
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "valid, reserved check 2",
        craft: Xz_Craft {
            stream_flags: [0, 2],
            ..Xz_Craft::default()
        },
        err: None,
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "valid, reserved check 15",
        craft: Xz_Craft {
            stream_flags: [0, 15],
            ..Xz_Craft::default()
        },
        err: None,
        limit: 0,
    });
    {
        let mut b = Xz_Craft_Block::default();
        b.compressed.mode = Xz_Size_Mode::Correct;
        b.uncompressed.mode = Xz_Size_Mode::Correct;
        v.push(Xz_Hostile {
            label: "valid, both sizes",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: None,
            limit: 0,
        });
    }
    v.push(Xz_Hostile {
        label: "valid, two blocks",
        craft: Xz_Craft {
            stream_flags: [0, 1],
            blocks: two_blocks.clone(),
            ..Xz_Craft::default()
        },
        err: None,
        limit: 0,
    });
    {
        let mut b = Xz_Craft_Block::default();
        b.filters = vec![0x21, 0x01, 40];
        v.push(Xz_Hostile {
            label: "valid, dict prop 40",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: None,
            limit: 0,
        });
    }
    {
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 3;
        b.filters = vec![0x03, 0x01, 0x03, 0x04, 0x00, 0x21, 0x01, 0x00];
        b.lzma2 = filtered_lzma2.clone();
        v.push(Xz_Hostile {
            label: "valid, delta and x86",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: None,
            limit: 0,
        });
    }
    v.push(Xz_Hostile {
        label: "valid, 2000 one-chunk blocks",
        craft: Xz_Craft {
            stream_flags: [0, 1],
            blocks: tiny_blocks,
            ..Xz_Craft::default()
        },
        err: None,
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "header: wrong magic",
        craft: Xz_Craft {
            stream_flags: [0, 1],
            bad_magic: true,
            ..Xz_Craft::default()
        },
        err: Some(xz_error(XZ_Error::Invalid_Magic)),
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "header: CRC",
        craft: Xz_Craft {
            stream_flags: [0, 1],
            header_crc_xor: 1,
            ..Xz_Craft::default()
        },
        err: Some(xz_error(XZ_Error::Header_Checksum_Failed)),
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "header: reserved first flag byte",
        craft: Xz_Craft {
            stream_flags: [1, 1],
            ..Xz_Craft::default()
        },
        err: Some(xz_error(XZ_Error::Reserved_Bit_Set)),
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "header: reserved flag bits",
        craft: Xz_Craft {
            stream_flags: [0, 0x11],
            ..Xz_Craft::default()
        },
        err: Some(xz_error(XZ_Error::Reserved_Bit_Set)),
        limit: 0,
    });
    v.push(Xz_Hostile {
        label: "header: empty input",
        craft: Xz_Craft {
            stream_flags: [0, 1],
            truncate: 1,
            ..Xz_Craft::default()
        },
        err: Some(general_error(General_Error::Stream_Too_Short)),
        limit: 0,
    });
    {
        let mut b = Xz_Craft_Block::default();
        b.size_byte = Some(0xFF);
        v.push(Xz_Hostile {
            label: "block: header size past the end",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Stream_Too_Short)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.header_crc_xor = 1;
        v.push(Xz_Hostile {
            label: "block: header CRC",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Header_Checksum_Failed)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.flags_extra = 0x04;
        v.push(Xz_Hostile {
            label: "block: reserved flag bits",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Reserved_Bit_Set)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.flags_extra = 0x20;
        v.push(Xz_Hostile {
            label: "block: reserved flag bit 0x20",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Reserved_Bit_Set)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.compressed.mode = Xz_Size_Mode::Raw;
        b.compressed.raw = vec![0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01];
        v.push(Xz_Hostile {
            label: "block: 10-byte varint",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Block_Header)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.compressed.mode = Xz_Size_Mode::Raw;
        b.compressed.raw = vec![0x8C, 0x00];
        v.push(Xz_Hostile {
            label: "block: non-minimal varint",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Block_Header)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.compressed.mode = Xz_Size_Mode::Raw;
        b.compressed.raw = vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
        v.push(Xz_Hostile {
            label: "block: varint over 63 bits",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Block_Header)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.compressed.mode = Xz_Size_Mode::Value;
        b.compressed.value = 0;
        v.push(Xz_Hostile {
            label: "block: compressed size 0",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Block_Header)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.compressed.mode = Xz_Size_Mode::Value;
        b.compressed.value = 1 << 62;
        v.push(Xz_Hostile {
            label: "block: compressed size 2^62",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Stream_Too_Short)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filters = vec![0x21, 0x7F, 0x00];
        v.push(Xz_Hostile {
            label: "block: props size past the header",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Block_Header)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.header_padding = 1;
        v.push(Xz_Hostile {
            label: "block: non-zero header padding",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Reserved_Bit_Set)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.plain = big_plain[..200].to_vec();
        v.push(Xz_Hostile {
            label: "index: padding present",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: None,
            limit: 0,
        });
    }
    {
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![0x21, 0x01, 0x00, 0x03, 0x01, 0x00];
        v.push(Xz_Hostile {
            label: "chain: LZMA2 not last",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filters = delta_id.clone();
        v.push(Xz_Hostile {
            label: "chain: no LZMA2, Delta last",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filters = vec![0x04, 0x00];
        v.push(Xz_Hostile {
            label: "chain: BCJ last",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 4;
        b.filters = vec![0x21, 0x01, 0x00, 0x03, 0x01, 0x00, 0x04, 0x00, 0x05, 0x00];
        v.push(Xz_Hostile {
            label: "chain: four filters, LZMA2 first",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![0x22, 0x00, 0x21, 0x01, 0x00];
        v.push(Xz_Hostile {
            label: "chain: unknown ID",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Unsupported_Filter)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![0x01, 0x00, 0x21, 0x01, 0x00];
        v.push(Xz_Hostile {
            label: "chain: Subblock",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Unsupported_Filter)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![
            0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x40, 0x00, 0x21, 0x01, 0x00,
        ];
        v.push(Xz_Hostile {
            label: "chain: ID 2^62",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Unsupported_Filter)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![0x04, 0x01, 0x00, 0x21, 0x01, 0x00];
        v.push(Xz_Hostile {
            label: "chain: BCJ props 1 byte",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![0x04, 0x02, 0x00, 0x00, 0x21, 0x01, 0x00];
        v.push(Xz_Hostile {
            label: "chain: BCJ props 2 bytes",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![0x04, 0x03, 0x00, 0x00, 0x00, 0x21, 0x01, 0x00];
        v.push(Xz_Hostile {
            label: "chain: BCJ props 3 bytes",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![0x04, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x21, 0x01, 0x00];
        v.push(Xz_Hostile {
            label: "chain: BCJ props 5 bytes",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![0x05, 0x04, 0x02, 0x00, 0x00, 0x00, 0x21, 0x01, 0x00];
        v.push(Xz_Hostile {
            label: "chain: PowerPC start offset 2",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 2;
        b.filters = vec![0x03, 0x02, 0x00, 0x00, 0x21, 0x01, 0x00];
        v.push(Xz_Hostile {
            label: "chain: Delta props 2 bytes",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filters = vec![0x21, 0x02, 0x00, 0x00];
        v.push(Xz_Hostile {
            label: "chain: LZMA2 props 2 bytes",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filters = vec![0x21, 0x01, 41];
        v.push(Xz_Hostile {
            label: "chain: LZMA2 dict prop 41",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filters = vec![0x21, 0x01, 0x40];
        v.push(Xz_Hostile {
            label: "chain: LZMA2 reserved prop bits",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Filter_Chain)),
            limit: 0,
        });
    }
    {
        let mut b = Xz_Craft_Block::default();
        b.compressed.mode = Xz_Size_Mode::Correct;
        b.extra_data = vec![0, 0, 0, 0];
        v.push(Xz_Hostile {
            label: "data: LZMA2 ends before the compressed size",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Size_Mismatch)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.compressed.mode = Xz_Size_Mode::Value;
        b.compressed.value = 9;
        v.push(Xz_Hostile {
            label: "data: LZMA2 runs past the compressed size",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Size_Mismatch)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.lzma2 = no_reset_copy.clone();
        v.push(Xz_Hostile {
            label: "data: first chunk without a dict reset",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(lzma_error(LZMA_Error::Invalid_Chunk)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "data: second block without a dict reset, copy",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: second_copy.clone(),
                ..Xz_Craft::default()
            },
            err: Some(lzma_error(LZMA_Error::Invalid_Chunk)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "data: second block without a dict reset, LZMA",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: second_lzma.clone(),
                ..Xz_Craft::default()
            },
            err: Some(lzma_error(LZMA_Error::Invalid_Chunk)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.lzma2 = lclp.clone();
        v.push(Xz_Hostile {
            label: "data: lc + lp > 4",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(lzma_error(LZMA_Error::Invalid_Properties)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.uncompressed.mode = Xz_Size_Mode::Value;
        b.uncompressed.value = 6;
        v.push(Xz_Hostile {
            label: "data: uncompressed size too small",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Size_Mismatch)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.uncompressed.mode = Xz_Size_Mode::Value;
        b.uncompressed.value = 8;
        v.push(Xz_Hostile {
            label: "data: uncompressed size too large",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Size_Mismatch)),
            limit: 0,
        });
    }
    {
        let mut b = Xz_Craft_Block::default();
        b.block_padding = 1;
        v.push(Xz_Hostile {
            label: "trailer: non-zero block padding",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Padding)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.check_xor = 1;
        v.push(Xz_Hostile {
            label: "trailer: CRC32 check",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Block_Checksum_Failed)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.check_xor = 1;
        v.push(Xz_Hostile {
            label: "trailer: CRC64 check",
            craft: Xz_Craft {
                stream_flags: [0, 4],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Block_Checksum_Failed)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.check_xor = 1;
        v.push(Xz_Hostile {
            label: "trailer: SHA-256 check",
            craft: Xz_Craft {
                stream_flags: [0, 10],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Block_Checksum_Failed)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.check_xor = 1;
        v.push(Xz_Hostile {
            label: "trailer: reserved check not verified",
            craft: Xz_Craft {
                stream_flags: [0, 2],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: None,
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "trailer: truncated check",
            craft: Xz_Craft {
                stream_flags: [0, 4],
                truncate: 12 + 12 + 11 + 1 + 4,
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Stream_Too_Short)),
            limit: 0,
        });
    }
    {
        v.push(Xz_Hostile {
            label: "index: one record too many",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                index_count_delta: 1,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Index_Mismatch)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "index: one record too few",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: two_blocks.clone(),
                index_count_delta: -1,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Index_Mismatch)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "index: huge record count",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                index_count_raw: vec![0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Index_Mismatch)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "index: unpadded size 0",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                unpadded_value: Some(0),
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Index)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "index: unpadded size 4",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                unpadded_value: Some(4),
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Index)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "index: unpadded size off",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                unpadded_delta: 1,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Index_Mismatch)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "index: uncompressed size off",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                uncompressed_delta: 1,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Index_Mismatch)),
            limit: 0,
        });
        let mut b2 = Xz_Craft_Block::default();
        b2.plain = b"\x4fdin xz, longer".to_vec();
        v.push(Xz_Hostile {
            label: "index: sizes swapped between blocks",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![Xz_Craft_Block::default(), b2],
                unpadded_delta: 8,
                uncompressed_delta: 8,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Index_Mismatch)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.plain = big_plain[..200].to_vec();
        v.push(Xz_Hostile {
            label: "index: non-zero padding",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                index_padding: 1,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Index)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "index: CRC",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                index_crc_xor: 1,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Header_Checksum_Failed)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "index: backward size off",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                backward_delta: 1,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Index_Mismatch)),
            limit: 0,
        });
    }
    {
        v.push(Xz_Hostile {
            label: "footer: CRC",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                footer_crc_xor: 1,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Header_Checksum_Failed)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "footer: flags differ",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                footer_flags: Some([0, 4]),
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Footer_Mismatch)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "footer: missing YZ",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                bad_footer_magic: true,
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Magic)),
            limit: 0,
        });
    }
    {
        v.push(Xz_Hostile {
            label: "padding: garbage after the stream",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                tail: vec![0, 0, 0, 0, 0x42],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Data_After_End)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "padding: 2 bytes",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                tail: vec![0, 0],
                ..Xz_Craft::default()
            },
            err: Some(xz_error(XZ_Error::Invalid_Padding)),
            limit: 0,
        });
        v.push(Xz_Hostile {
            label: "padding: then a cut header",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                tail: vec![0, 0, 0, 0, 0xFD, b'7', b'z', b'X', b'Z', 0x00, 0x00],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Stream_Too_Short)),
            limit: 0,
        });
        let mut b = Xz_Craft_Block::default();
        b.filters = vec![0x21, 0x01, 16];
        b.plain = big_plain.clone();
        b.lzma2 = bomb.clone();
        v.push(Xz_Hostile {
            label: "bomb: 1 MiB of zeros over a 64 KiB limit",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Output_Too_Short)),
            limit: 64 * 1024,
        });
        let mut b = Xz_Craft_Block::default();
        b.filter_count = 4;
        b.filters = vec![0x03, 0x01, 0x00, 0x04, 0x00, 0x07, 0x00, 0x21, 0x01, 16];
        b.plain = big_plain.clone();
        b.lzma2 = bomb.clone();
        v.push(Xz_Hostile {
            label: "bomb: three filters, same limit",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Output_Too_Short)),
            limit: 64 * 1024,
        });
        let mut b = Xz_Craft_Block::default();
        b.uncompressed.mode = Xz_Size_Mode::Value;
        b.uncompressed.value = 1 << 40;
        v.push(Xz_Hostile {
            label: "bomb: declared 2^40 bytes",
            craft: Xz_Craft {
                stream_flags: [0, 1],
                blocks: vec![b],
                ..Xz_Craft::default()
            },
            err: Some(general_error(General_Error::Output_Too_Short)),
            limit: 0,
        });
    }

    for c in v {
        let input = xz_craft(&c.craft);
        let limit = if c.limit > 0 {
            c.limit
        } else {
            lzma_io::COMPRESS_OUTPUT_ALLOCATE_MAX as i64
        };
        let mut out = Vec::new();
        let got = err_of(decompress_from_bytes(
            &mut out,
            &input,
            Decode_Flags::default(),
            -1,
            Compress_Options {
                max_output_size: limit,
                ..Compress_Options::default()
            },
        ));
        assert_eq!(got, c.err, "{}: {:?}, want {:?}", c.label, got, c.err);
        if c.err.is_none() && got.is_none() {
            let blocks: Vec<Xz_Craft_Block>;
            if c.craft.blocks.is_empty() {
                blocks = vec![Xz_Craft_Block::default()];
            } else {
                blocks = c.craft.blocks.clone();
            }
            let mut want = 0usize;
            for b in &blocks {
                if !b.plain.is_empty() {
                    want += b.plain.len();
                } else {
                    want += XZ_CRAFT_PLAIN.len();
                }
            }
            assert_eq!(
                out.len(),
                want,
                "{}: {} bytes, want {want}",
                c.label,
                out.len()
            );
        }
        let mut stream_want = c.err;
        if c.label == "valid, dict prop 40" {
            stream_want = Some(general_error(General_Error::Memory_Limit_Exceeded));
        }
        for streamed in [false, true] {
            let read_size = if streamed { 4096 } else { 0 };
            let res = xz_stream_decode(
                &input,
                Decode_Flags::default(),
                -1,
                Compress_Options {
                    max_output_size: limit,
                    chunk_size: 1,
                    ..Compress_Options::default()
                },
                streamed,
                read_size,
            );
            assert_eq!(
                res.1, stream_want,
                "{} (stream, streamed {streamed}): {:?}, want {:?}",
                c.label, res.1, stream_want
            );
            if c.err.is_none() && res.1.is_none() {
                assert_eq!(
                    res.0.len(),
                    out.len(),
                    "{} (stream): {} bytes, want {}",
                    c.label,
                    res.0.len(),
                    out.len()
                );
            }
        }
    }
    return;
}
