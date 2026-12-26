//!

use crate::common::{
    Implode_Option, Implode_Options, REDUCE_DLE, SHRINK_CONTROL_CODE, SHRINK_INCREASE_CODE_SIZE,
    SHRINK_MIN_CODE_SIZE, SHRINK_PARTIAL_CLEAR,
};
use crate::io::{self, Reader as Io_Reader, Seek_From, Writer as Io_Writer};

pub(crate) const LEGACY_ZIP: &[u8] = include_bytes!("../testdata/pkzip-legacy.zip");

fn crc32_table(table: &mut [u32; 256]) {
    let mut i: usize = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut j: usize = 0;
        while j < 8 {
            if (c & 1) != 0 {
                c = (c >> 1) ^ 0xEDB8_8320;
            } else {
                c >>= 1;
            }
            j += 1;
        }
        table[i] = c;
        i += 1;
    }
    return;
}

pub(crate) fn crc32_update(state: u32, data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    crc32_table(&mut table);
    let mut crc = state;
    let mut i: usize = 0;
    while i < data.len() {
        let idx = ((crc as u8) ^ data[i]) as usize;
        crc = (crc >> 8) ^ table[idx];
        i += 1;
    }
    return crc;
}

pub(crate) fn crc32(data: &[u8]) -> u32 {
    return !crc32_update(0xFFFF_FFFF, data);
}

pub(crate) struct Lcg {
    pub(crate) state: u64,
}

impl Lcg {
    pub(crate) fn next(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        return (self.state >> 32) as u32;
    }
}

pub(crate) struct Legacy_Member<'a> {
    pub(crate) name: &'a str,
    pub(crate) method: u16,
    pub(crate) flags: u16,
    pub(crate) data: &'a [u8],
    pub(crate) unpacked: usize,
    pub(crate) crc: u32,
}

fn get_u16le(data: &[u8], i: usize) -> u16 {
    return (data[i] as u16) | ((data[i + 1] as u16) << 8);
}

fn get_u32le(data: &[u8], i: usize) -> u32 {
    return (data[i] as u32)
        | ((data[i + 1] as u32) << 8)
        | ((data[i + 2] as u32) << 16)
        | ((data[i + 3] as u32) << 24);
}

pub(crate) fn legacy_members(file: &[u8]) -> Option<Vec<Legacy_Member<'_>>> {
    if file.len() < 22 {
        return None;
    }
    let mut end: isize = file.len() as isize - 22;
    let mut found: isize = -1;
    while end >= 0 {
        let idx = end as usize;
        if get_u32le(file, idx) == 0x06054b50 {
            found = end;
            break;
        }
        end -= 1;
    }
    if found < 0 {
        return None;
    }
    let e = found as usize;
    if e + 22 > file.len() {
        return None;
    }
    let count = get_u16le(file, e + 10) as usize;
    let mut p = get_u32le(file, e + 16) as usize;
    let mut members: Vec<Legacy_Member> = Vec::new();
    let mut n: usize = 0;
    while n < count {
        if p + 46 > file.len() || get_u32le(file, p) != 0x02014b50 {
            return None;
        }
        let flags = get_u16le(file, p + 8);
        let method = get_u16le(file, p + 10);
        let crc = get_u32le(file, p + 16);
        let packed = get_u32le(file, p + 20) as usize;
        let unpacked = get_u32le(file, p + 24) as usize;
        let name_len = get_u16le(file, p + 28) as usize;
        let extra = get_u16le(file, p + 30) as usize;
        let comment = get_u16le(file, p + 32) as usize;
        let local = get_u32le(file, p + 42) as usize;
        if p + 46 + name_len > file.len() {
            return None;
        }
        let name_bytes = &file[p + 46..p + 46 + name_len];
        let name = match core::str::from_utf8(name_bytes) {
            Ok(s) => s,
            Err(_) => "",
        };
        p += 46 + name_len + extra + comment;
        if local + 30 > file.len() {
            return None;
        }
        let local_name = get_u16le(file, local + 26) as usize;
        let local_extra = get_u16le(file, local + 28) as usize;
        let start = local + 30 + local_name + local_extra;
        if start + packed > file.len() {
            return None;
        }
        members.push(Legacy_Member {
            name,
            method,
            flags,
            data: &file[start..start + packed],
            unpacked,
            crc,
        });
        n += 1;
    }
    return Some(members);
}

pub(crate) fn legacy_implode_options(flags: u16) -> Implode_Options {
    let mut options = Implode_Options(0);
    if (flags & 2) != 0 {
        options = options.union(Implode_Options::Large_Window);
    }
    if (flags & 4) != 0 {
        options = options.union(Implode_Options::Literal_Tree);
    }
    return options;
}

/// A chunked, optionally seekable in-memory input stream.
pub(crate) struct Trickle_Reader<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) position: usize,
    pub(crate) chunk: usize,
    pub(crate) seekable: bool,
}

impl<'a> Io_Reader for Trickle_Reader<'a> {
    fn read(&mut self, buf: &mut [u8]) -> (usize, Result<(), io::Error>) {
        if self.position >= self.data.len() {
            return (0, Err(io::Error::EOF));
        }
        let count = usize::min(
            self.chunk,
            usize::min(buf.len(), self.data.len() - self.position),
        );
        let mut i: usize = 0;
        while i < count {
            buf[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += count;
        return (count, Ok(()));
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, io::Error> {
        if !self.seekable {
            return Err(io::Error::Unsupported);
        }
        let base: i64;
        match whence {
            Seek_From::Start => base = 0,
            Seek_From::Current => base = self.position as i64,
            Seek_From::End => base = self.data.len() as i64,
        }
        let target = base + offset;
        if target < 0 {
            return Err(io::Error::Invalid_Offset);
        }
        if target > self.data.len() as i64 {
            self.position = self.data.len();
        } else {
            self.position = target as usize;
        }
        return Ok(target);
    }

    fn size(&mut self) -> Result<i64, io::Error> {
        if !self.seekable {
            return Err(io::Error::Unsupported);
        }
        return Ok(self.data.len() as i64);
    }
}

/// An output stream writing into a vector, optionally failing at a limit.
pub(crate) struct Append_Writer {
    pub(crate) out: Vec<u8>,
    pub(crate) fail_at: isize,
}

impl Append_Writer {
    pub(crate) fn new(fail_at: isize) -> Append_Writer {
        return Append_Writer {
            out: Vec::new(),
            fail_at,
        };
    }
}

impl Io_Writer for Append_Writer {
    fn write(&mut self, data: &[u8]) -> (usize, Result<(), io::Error>) {
        if self.fail_at >= 0 && self.out.len() + data.len() > self.fail_at as usize {
            let mut room = 0usize;
            if self.fail_at as usize > self.out.len() {
                room = self.fail_at as usize - self.out.len();
            }
            let mut i: usize = 0;
            while i < room && i < data.len() {
                self.out.push(data[i]);
                i += 1;
            }
            return (i, Err(io::Error::Short_Write));
        }
        let mut i: usize = 0;
        while i < data.len() {
            self.out.push(data[i]);
            i += 1;
        }
        return (data.len(), Ok(()));
    }
}

pub(crate) struct Shrink_Writer {
    pub(crate) buffer: Vec<u8>,
    pub(crate) bits: u64,
    pub(crate) count: u32,
    pub(crate) code_size: u64,
}

impl Shrink_Writer {
    pub(crate) fn new() -> Shrink_Writer {
        return Shrink_Writer {
            buffer: Vec::new(),
            bits: 0,
            count: 0,
            code_size: SHRINK_MIN_CODE_SIZE,
        };
    }

    pub(crate) fn put_bits(&mut self, value: u64, bits: u32) {
        self.bits |= value << self.count;
        self.count += bits;
        while self.count >= 8 {
            self.buffer.push(self.bits as u8);
            self.bits >>= 8;
            self.count -= 8;
        }
        return;
    }

    pub(crate) fn put(&mut self, code: isize) {
        if code == -1 {
            self.put_bits(SHRINK_CONTROL_CODE as u64, self.code_size as u32);
            self.put_bits(SHRINK_INCREASE_CODE_SIZE, self.code_size as u32);
            self.code_size += 1;
        } else if code == -2 {
            self.put_bits(SHRINK_CONTROL_CODE as u64, self.code_size as u32);
            self.put_bits(SHRINK_PARTIAL_CLEAR, self.code_size as u32);
        } else {
            self.put_bits(code as u64, self.code_size as u32);
        }
        return;
    }

    pub(crate) fn finish(&mut self) -> Vec<u8> {
        if self.count > 0 {
            self.buffer.push(self.bits as u8);
            self.bits = 0;
            self.count = 0;
        }
        return self.buffer.clone();
    }
}

pub(crate) struct Reduce_Followers {
    pub(crate) value: u8,
    pub(crate) followers: Vec<u8>,
}

pub(crate) struct Reduce_Writer {
    pub(crate) buffer: Vec<u8>,
    pub(crate) bits: u64,
    pub(crate) count: u32,
    pub(crate) followers: [[u8; 32]; 256],
    pub(crate) counts: [usize; 256],
    pub(crate) last: usize,
}

impl Reduce_Writer {
    pub(crate) fn new() -> Reduce_Writer {
        return Reduce_Writer {
            buffer: Vec::new(),
            bits: 0,
            count: 0,
            followers: [[0; 32]; 256],
            counts: [0; 256],
            last: 0,
        };
    }

    pub(crate) fn put_bits(&mut self, value: u64, bits: u32) {
        self.bits |= value << self.count;
        self.count += bits;
        while self.count >= 8 {
            self.buffer.push(self.bits as u8);
            self.bits >>= 8;
            self.count -= 8;
        }
        return;
    }

    pub(crate) fn init(&mut self, sets: &[Reduce_Followers]) {
        let mut si: usize = 0;
        while si < sets.len() {
            let set = &sets[si];
            self.counts[set.value as usize] = set.followers.len();
            let mut j: usize = 0;
            while j < set.followers.len() {
                self.followers[set.value as usize][j] = set.followers[j];
                j += 1;
            }
            si += 1;
        }
        let mut i: isize = 255;
        while i >= 0 {
            let idx = i as usize;
            let count = self.counts[idx];
            self.put_bits(count as u64, 6);
            let mut j: usize = 0;
            while j < count {
                self.put_bits(self.followers[idx][j] as u64, 8);
                j += 1;
            }
            i -= 1;
        }
        return;
    }

    pub(crate) fn put_symbol(&mut self, symbol: usize) {
        let count = self.counts[self.last];
        if count == 0 {
            self.put_bits(symbol as u64, 8);
        } else {
            let mut index: isize = -1;
            let mut j: usize = 0;
            while j < count {
                if self.followers[self.last][j] as usize == symbol {
                    index = j as isize;
                    break;
                }
                j += 1;
            }
            if index < 0 {
                self.put_bits(1, 1);
                self.put_bits(symbol as u64, 8);
            } else {
                let mut bits: u32 = 1;
                while (1usize << bits) < count {
                    bits += 1;
                }
                self.put_bits(0, 1);
                self.put_bits(index as u64, bits);
            }
        }
        self.last = symbol;
        return;
    }

    pub(crate) fn finish(&mut self) -> Vec<u8> {
        if self.count > 0 {
            self.buffer.push(self.bits as u8);
            self.bits = 0;
            self.count = 0;
        }
        return self.buffer.clone();
    }
}

struct Implode_Code_Table {
    lengths: [u8; 256],
    codes: [usize; 256],
    count: usize,
}

pub(crate) struct Implode_Writer {
    pub(crate) buffer: Vec<u8>,
    bits: u64,
    count: u32,
    options: Implode_Options,
    literals: Implode_Code_Table,
    lengths: Implode_Code_Table,
    distances: Implode_Code_Table,
}

fn implode_table(lengths: &[u8]) -> Implode_Code_Table {
    let mut t = Implode_Code_Table {
        lengths: [0; 256],
        codes: [0; 256],
        count: lengths.len(),
    };
    let mut i: usize = 0;
    while i < lengths.len() {
        t.lengths[i] = lengths[i];
        i += 1;
    }
    let mut code: usize = 0;
    let mut length: usize = 16;
    while length >= 1 {
        let mut value = code >> (16 - length);
        let mut symbol = t.count;
        while symbol > 0 {
            symbol -= 1;
            if t.lengths[symbol] as usize == length {
                t.codes[symbol] = value;
                value += 1;
                code += 1usize << (16 - length);
            }
        }
        length -= 1;
    }
    return t;
}

fn implode_uniform(count: usize, length: u8) -> Vec<u8> {
    let mut lengths: Vec<u8> = Vec::new();
    lengths.resize(count, length);
    return lengths;
}

impl Implode_Writer {
    pub(crate) fn new(
        options: Implode_Options,
        literals: Option<&[u8]>,
        lengths: Option<&[u8]>,
        distances: Option<&[u8]>,
    ) -> Implode_Writer {
        let lit_vec = match literals {
            Some(v) => v.to_vec(),
            None => implode_uniform(256, 8),
        };
        let len_vec = match lengths {
            Some(v) => v.to_vec(),
            None => implode_uniform(64, 6),
        };
        let dist_vec = match distances {
            Some(v) => v.to_vec(),
            None => implode_uniform(64, 6),
        };
        let mut w = Implode_Writer {
            buffer: Vec::new(),
            bits: 0,
            count: 0,
            options,
            literals: implode_table(&lit_vec),
            lengths: implode_table(&len_vec),
            distances: implode_table(&dist_vec),
        };
        if w.options.contains(Implode_Option::Literal_Tree) {
            w.put_tree(0);
        }
        w.put_tree(1);
        w.put_tree(2);
        return w;
    }

    fn put_bits(&mut self, value: u64, bits: u32) {
        self.bits |= value << self.count;
        self.count += bits;
        while self.count >= 8 {
            self.buffer.push(self.bits as u8);
            self.bits >>= 8;
            self.count -= 8;
        }
        return;
    }

    fn put_code(&mut self, which: usize, symbol: usize) {
        let symbol_len;
        let symbol_code;
        if which == 0 {
            symbol_len = self.literals.lengths[symbol];
            symbol_code = self.literals.codes[symbol];
        } else if which == 1 {
            symbol_len = self.lengths.lengths[symbol];
            symbol_code = self.lengths.codes[symbol];
        } else {
            symbol_len = self.distances.lengths[symbol];
            symbol_code = self.distances.codes[symbol];
        }
        let mut bit: isize = symbol_len as isize - 1;
        while bit >= 0 {
            let value = ((symbol_code >> bit as usize) & 1) as u64;
            self.put_bits(value, 1);
            bit -= 1;
        }
        return;
    }

    fn put_tree(&mut self, tree_idx: usize) {
        let counts;
        let lens;
        if tree_idx == 0 {
            counts = self.literals.count;
            lens = self.literals.lengths;
        } else if tree_idx == 1 {
            counts = self.lengths.count;
            lens = self.lengths.lengths;
        } else {
            counts = self.distances.count;
            lens = self.distances.lengths;
        }
        let mut runs: Vec<u8> = Vec::new();
        let mut i: usize = 0;
        while i < counts {
            let mut run: usize = 1;
            while i + run < counts && lens[i + run] == lens[i] && run < 16 {
                run += 1;
            }
            let b = (lens[i] - 1) | (((run - 1) as u8) << 4);
            runs.push(b);
            i += run;
        }
        self.put_bits((runs.len() - 1) as u64, 8);
        let mut j: usize = 0;
        while j < runs.len() {
            self.put_bits(runs[j] as u64, 8);
            j += 1;
        }
        return;
    }

    pub(crate) fn literal(&mut self, value: u8) {
        self.put_bits(1, 1);
        if self.options.contains(Implode_Option::Literal_Tree) {
            self.put_code(0, value as usize);
        } else {
            self.put_bits(value as u64, 8);
        }
        return;
    }

    pub(crate) fn match_run(&mut self, distance: usize, length: usize) {
        let low_bits: u32 = if self.options.contains(Implode_Option::Large_Window) {
            7
        } else {
            6
        };
        let min_match: usize = if self.options.contains(Implode_Option::Literal_Tree) {
            3
        } else {
            2
        };
        self.put_bits(0, 1);
        self.put_bits(
            ((distance - 1) & ((1usize << low_bits) - 1)) as u64,
            low_bits,
        );
        self.put_code(2, (distance - 1) >> low_bits);
        let symbol = length - min_match;
        if symbol >= 63 {
            self.put_code(1, 63);
            self.put_bits((symbol - 63) as u64, 8);
        } else {
            self.put_code(1, symbol);
        }
        return;
    }

    pub(crate) fn put_raw_bits(&mut self, value: u64, bits: u32) {
        self.put_bits(value, bits);
        return;
    }

    pub(crate) fn finish(&mut self) -> Vec<u8> {
        if self.count > 0 {
            self.buffer.push(self.bits as u8);
            self.bits = 0;
            self.count = 0;
        }
        return self.buffer.clone();
    }
}

pub(crate) fn random_implode_writer(seed: u64, flags: u16, size: usize) -> Implode_Writer {
    let mut g = Lcg { state: seed };
    let options = legacy_implode_options(flags);
    let window: usize = if options.contains(Implode_Option::Large_Window) {
        8192
    } else {
        4096
    };
    let min_match: usize = if options.contains(Implode_Option::Literal_Tree) {
        3
    } else {
        2
    };
    let mut w = Implode_Writer::new(options, None, None, None);
    let mut produced: usize = 0;
    while produced < size {
        let r = g.next();
        if (r % 3) == 0 || size - produced < min_match {
            w.literal((g.next() & 0xFF) as u8);
            produced += 1;
            continue;
        }
        let mut length: usize;
        if (g.next() % 4) == 0 {
            length = min_match + (g.next() as usize) % (64 + 255);
        } else {
            length = min_match + (g.next() as usize) % 20;
        }
        if length > size - produced {
            length = size - produced;
        }
        let distance = 1 + (g.next() as usize) % window;
        w.match_run(distance, length);
        produced += length;
    }
    return w;
}

pub(crate) fn random_reduce_writer(seed: u64, factor: usize, size: usize) -> Reduce_Writer {
    let mut g = Lcg { state: seed };
    let mut sets: Vec<Reduce_Followers> = Vec::new();
    let mut si: usize = 0;
    while si < 32 {
        let value = (g.next() & 0xFF) as u8;
        let count = 1 + (g.next() as usize) % 32;
        let mut followers: Vec<u8> = Vec::new();
        let mut j: usize = 0;
        while j < count {
            followers.push((g.next() & 0xFF) as u8);
            j += 1;
        }
        sets.push(Reduce_Followers { value, followers });
        si += 1;
    }
    let mut w = Reduce_Writer::new();
    w.init(&sets);
    let length_bits = (8 - factor) as u32;
    let length_max: usize = (1usize << length_bits) - 1;
    let distance_max: usize = (((1usize << factor) - 1) << 8) + 256;
    let mut produced: usize = 0;
    while produced < size {
        if (g.next() % 3) == 0 || size - produced < 3 {
            let b = (g.next() & 0xFF) as usize;
            w.put_symbol(b);
            if b == REDUCE_DLE as usize {
                w.put_symbol(0);
            }
            produced += 1;
            continue;
        }
        let distance = 1 + (g.next() as usize) % distance_max;
        let extra = (g.next() as usize) % (length_max + 256);
        let mut length = 3 + extra;
        if length > size - produced {
            length = size - produced;
        }
        let high = (distance - 1) >> 8;
        let field = length - 3;
        if field < length_max {
            let v = (high << length_bits) | field;
            if v == 0 {
                continue;
            }
            w.put_symbol(REDUCE_DLE as usize);
            w.put_symbol(v);
        } else {
            w.put_symbol(REDUCE_DLE as usize);
            w.put_symbol((high << length_bits) | length_max);
            w.put_symbol(field - length_max);
        }
        w.put_symbol((distance - 1) & 0xFF);
        produced += length;
    }
    return w;
}
