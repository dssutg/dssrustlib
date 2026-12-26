//! A private, inlined XXH32 implementation for LZ4 frame checksums.

const PRIME32_1: u32 = 2654435761;
const PRIME32_2: u32 = 2246822519;
const PRIME32_3: u32 = 3266489917;
const PRIME32_4: u32 = 668265263;
const PRIME32_5: u32 = 374761393;

fn read_u32_le(data: &[u8], pos: usize) -> u32 {
    return u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
}

fn round(acc: u32, input: u32) -> u32 {
    let mut value = acc.wrapping_add(input.wrapping_mul(PRIME32_2));
    value = value.rotate_left(13);
    value = value.wrapping_mul(PRIME32_1);
    return value;
}

fn avalanche(mut h: u32) -> u32 {
    h ^= h >> 15;
    h = h.wrapping_mul(PRIME32_2);
    h ^= h >> 13;
    h = h.wrapping_mul(PRIME32_3);
    h ^= h >> 16;
    return h;
}

pub(crate) fn xxh32(data: &[u8]) -> u32 {
    let len = data.len();
    let mut pos: usize = 0;
    let mut h: u32;
    if len >= 16 {
        let mut v1: u32 = 0u32.wrapping_add(PRIME32_1).wrapping_add(PRIME32_2);
        let mut v2: u32 = 0u32.wrapping_add(PRIME32_2);
        let mut v3: u32 = 0;
        let mut v4: u32 = 0u32.wrapping_sub(PRIME32_1);
        while pos + 16 <= len {
            v1 = round(v1, read_u32_le(data, pos));
            v2 = round(v2, read_u32_le(data, pos + 4));
            v3 = round(v3, read_u32_le(data, pos + 8));
            v4 = round(v4, read_u32_le(data, pos + 12));
            pos += 16;
        }
        h = v1
            .rotate_left(1)
            .wrapping_add(v2.rotate_left(7))
            .wrapping_add(v3.rotate_left(12))
            .wrapping_add(v4.rotate_left(18));
    } else {
        h = PRIME32_5;
    }
    h = h.wrapping_add(len as u32);
    while pos + 4 <= len {
        h = h.wrapping_add(read_u32_le(data, pos).wrapping_mul(PRIME32_3));
        h = h.rotate_left(17).wrapping_mul(PRIME32_4);
        pos += 4;
    }
    while pos < len {
        h = h.wrapping_add((data[pos] as u32).wrapping_mul(PRIME32_5));
        h = h.rotate_left(11).wrapping_mul(PRIME32_1);
        pos += 1;
    }
    return avalanche(h);
}

pub(crate) struct XXH32_State {
    total_len: u64,
    v1: u32,
    v2: u32,
    v3: u32,
    v4: u32,
    mem: [u8; 16],
    memsize: usize,
}

impl XXH32_State {
    pub(crate) fn new() -> XXH32_State {
        return XXH32_State {
            total_len: 0,
            v1: 0u32.wrapping_add(PRIME32_1).wrapping_add(PRIME32_2),
            v2: 0u32.wrapping_add(PRIME32_2),
            v3: 0,
            v4: 0u32.wrapping_sub(PRIME32_1),
            mem: [0; 16],
            memsize: 0,
        };
    }

    pub(crate) fn reset(&mut self) {
        self.total_len = 0;
        self.v1 = 0u32.wrapping_add(PRIME32_1).wrapping_add(PRIME32_2);
        self.v2 = 0u32.wrapping_add(PRIME32_2);
        self.v3 = 0;
        self.v4 = 0u32.wrapping_sub(PRIME32_1);
        self.mem = [0; 16];
        self.memsize = 0;
        return;
    }

    pub(crate) fn update(&mut self, data: &[u8]) {
        if data.len() == 0 {
            return;
        }
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        let mut pos: usize = 0;

        if self.memsize + data.len() < 16 {
            let mut i: usize = 0;
            while i < data.len() {
                self.mem[self.memsize + i] = data[i];
                i += 1;
            }
            self.memsize += data.len();
            return;
        }

        if self.memsize > 0 {
            let mut i: usize = 0;
            while i < 16 - self.memsize {
                self.mem[self.memsize + i] = data[i];
                i += 1;
            }
            pos = 16 - self.memsize;
            self.v1 = round(self.v1, read_u32_le(&self.mem, 0));
            self.v2 = round(self.v2, read_u32_le(&self.mem, 4));
            self.v3 = round(self.v3, read_u32_le(&self.mem, 8));
            self.v4 = round(self.v4, read_u32_le(&self.mem, 12));
            self.memsize = 0;
        }

        while pos + 16 <= data.len() {
            self.v1 = round(self.v1, read_u32_le(data, pos));
            self.v2 = round(self.v2, read_u32_le(data, pos + 4));
            self.v3 = round(self.v3, read_u32_le(data, pos + 8));
            self.v4 = round(self.v4, read_u32_le(data, pos + 12));
            pos += 16;
        }

        let remaining = data.len() - pos;
        let mut i: usize = 0;
        while i < remaining {
            self.mem[i] = data[pos + i];
            i += 1;
        }
        self.memsize = remaining;
        return;
    }

    pub(crate) fn digest(&self) -> u32 {
        let mut h: u32;
        if self.total_len >= 16 {
            h = self
                .v1
                .rotate_left(1)
                .wrapping_add(self.v2.rotate_left(7))
                .wrapping_add(self.v3.rotate_left(12))
                .wrapping_add(self.v4.rotate_left(18));
        } else {
            h = PRIME32_5;
        }
        h = h.wrapping_add(self.total_len as u32);
        let mut pos: usize = 0;
        while pos + 4 <= self.memsize {
            h = h.wrapping_add(read_u32_le(&self.mem, pos).wrapping_mul(PRIME32_3));
            h = h.rotate_left(17).wrapping_mul(PRIME32_4);
            pos += 4;
        }
        while pos < self.memsize {
            h = h.wrapping_add((self.mem[pos] as u32).wrapping_mul(PRIME32_5));
            h = h.rotate_left(11).wrapping_mul(PRIME32_1);
            pos += 1;
        }
        return avalanche(h);
    }
}
