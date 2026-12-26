//!

use crate::common::{Options, Progress, Progress_Sink, Properties, Restore_Method, Variant};
use crate::io::{self, Reader as Io_Reader, Seek_From, Writer as Io_Writer};

pub(crate) const PPMD_TEST_TRAILER: [u8; 5] = *b"\x4fdin!";

pub(crate) const PPMD_VECTOR_7Z: &[u8] = include_bytes!("../testdata/ppmd_vector_7z.bin");
pub(crate) const PPMD_VECTOR_ZIP5: &[u8] = include_bytes!("../testdata/ppmd_vector_zip5.bin");
pub(crate) const PPMD_VECTOR_ZIP9: &[u8] = include_bytes!("../testdata/ppmd_vector_zip9.bin");
pub(crate) const PPMD_VECTOR_I_RESTART: &[u8] =
    include_bytes!("../testdata/ppmd_vector_i_restart.bin");
pub(crate) const PPMD_VECTOR_I_CUT_OFF: &[u8] =
    include_bytes!("../testdata/ppmd_vector_i_cut_off.bin");

pub(crate) fn props_7z() -> Properties {
    return Properties {
        variant: Variant::H,
        order: 8,
        mem_size: 1 << 18,
        restore: Restore_Method::Restart,
    };
}

pub(crate) fn props_zip5() -> Properties {
    return Properties {
        variant: Variant::I,
        order: 8,
        mem_size: 1 << 20,
        restore: Restore_Method::Restart,
    };
}

pub(crate) fn props_zip9() -> Properties {
    return Properties {
        variant: Variant::I,
        order: 12,
        mem_size: 1 << 20,
        restore: Restore_Method::Cut_Off,
    };
}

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

pub(crate) fn lcg_text(g: &mut Lcg, size: usize) -> Vec<u8> {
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
    let mut data: Vec<u8> = Vec::new();
    data.resize(size, 0);
    let mut i: usize = 0;
    while i < size {
        let wi = (g.next() as usize) % words.len();
        let word = words[wi];
        let mut k: usize = 0;
        while k < word.len() && i < size {
            data[i] = word[k];
            i += 1;
            k += 1;
        }
    }
    return data;
}

pub(crate) fn lcg_bytes(g: &mut Lcg, size: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    data.resize(size, 0);
    let mut i: usize = 0;
    while i < size {
        data[i] = (g.next() >> 24) as u8;
        i += 1;
    }
    return data;
}

pub(crate) fn lcg_repeat(g: &mut Lcg, size: usize) -> Vec<u8> {
    let chunk = lcg_bytes(g, 1000);
    let mut data: Vec<u8> = Vec::new();
    data.resize(size, 0);
    let mut i: usize = 0;
    while i < size {
        let n = usize::min(1000, size - i);
        let mut j: usize = 0;
        while j < n {
            data[i + j] = chunk[j];
            j += 1;
        }
        let mut k: usize = 0;
        while k < 3 {
            let at = i + ((g.next() as usize) % n);
            data[at] = g.next() as u8;
            k += 1;
        }
        i += 1000;
    }
    return data;
}

pub(crate) struct Ppmd_Inputs {
    pub(crate) text: Vec<u8>,
    pub(crate) random: Vec<u8>,
    pub(crate) repeat: Vec<u8>,
    pub(crate) mixed: Vec<u8>,
}

pub(crate) fn ppmd_inputs() -> Ppmd_Inputs {
    let mut g = Lcg { state: 0x50504d64 };
    let text = lcg_text(&mut g, 20_000);
    let random = lcg_bytes(&mut g, 4096);
    let repeat = lcg_repeat(&mut g, 70_000);
    let mut mixed: Vec<u8> = Vec::new();
    mixed.extend_from_slice(&text);
    mixed.extend_from_slice(&random);
    mixed.extend_from_slice(&repeat);
    return Ppmd_Inputs {
        text,
        random,
        repeat,
        mixed,
    };
}

pub(crate) struct Ppmd_Progress_Log {
    pub(crate) calls: Vec<Progress>,
    pub(crate) cancel_at: usize,
}

impl Progress_Sink for Ppmd_Progress_Log {
    fn progress(&mut self, progress: &Progress) -> bool {
        self.calls.push(progress.clone());
        return self.cancel_at > 0 && self.calls.len() >= self.cancel_at;
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Test_Options {
    pub(crate) chunk_size: isize,
    pub(crate) max_output_size: isize,
    pub(crate) max_memory: isize,
    pub(crate) progress_interval: isize,
}

pub(crate) fn opts_none() -> Test_Options {
    return Test_Options {
        chunk_size: 0,
        max_output_size: 0,
        max_memory: 0,
        progress_interval: 0,
    };
}

pub(crate) fn build_options<'a>(
    base: &Test_Options,
    progress: Option<&'a mut dyn Progress_Sink>,
) -> Options<'a> {
    return Options {
        max_output_size: base.max_output_size,
        max_memory: base.max_memory,
        chunk_size: base.chunk_size,
        buffer: None,
        progress,
        progress_interval: base.progress_interval,
    };
}

pub(crate) fn build_options_buffer<'a>(
    base: &Test_Options,
    buffer: Vec<u8>,
    progress: Option<&'a mut dyn Progress_Sink>,
) -> Options<'a> {
    return Options {
        max_output_size: base.max_output_size,
        max_memory: base.max_memory,
        chunk_size: base.chunk_size,
        buffer: Some(buffer),
        progress,
        progress_interval: base.progress_interval,
    };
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
        self.out.extend_from_slice(data);
        return (data.len(), Ok(()));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Stream_Kind {
    Memory,
    Bytes_Reader,
    One_Byte_No_Seek,
    Odd_Chunks_Seekable,
}

pub(crate) const KINDS: [Stream_Kind; 4] = [
    Stream_Kind::Memory,
    Stream_Kind::Bytes_Reader,
    Stream_Kind::One_Byte_No_Seek,
    Stream_Kind::Odd_Chunks_Seekable,
];

/// A reader that returns `hiccups` empty reads before each chunk and then either probes the supplied error or stalls forever after its data ends.
pub(crate) struct Stall_Reader<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) position: usize,
    pub(crate) fail: Option<io::Error>,
    pub(crate) chunk: usize,
    pub(crate) hiccups: usize,
    pub(crate) pending: usize,
}

impl<'a> Io_Reader for Stall_Reader<'a> {
    fn read(&mut self, buf: &mut [u8]) -> (usize, Result<(), io::Error>) {
        if self.position < self.data.len() {
            if self.pending < self.hiccups {
                self.pending += 1;
                return (0, Ok(()));
            }
            self.pending = 0;
            let mut limit = self.data.len() - self.position;
            if self.chunk > 0 && self.chunk < limit {
                limit = self.chunk;
            }
            let count = usize::min(limit, buf.len());
            let mut i: usize = 0;
            while i < count {
                buf[i] = self.data[self.position + i];
                i += 1;
            }
            self.position += count;
            return (count, Ok(()));
        }
        match self.fail {
            Some(err) => return (0, Err(err)),
            None => return (0, Ok(())),
        }
    }

    fn seek(&mut self, _offset: i64, _whence: Seek_From) -> Result<i64, io::Error> {
        return Err(io::Error::Unsupported);
    }

    fn size(&mut self) -> Result<i64, io::Error> {
        return Err(io::Error::Unsupported);
    }
}
