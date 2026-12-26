//!

#![allow(non_camel_case_types, non_upper_case_globals)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::common::*;
use crate::crypto::{put_u32, put_u64};
use crate::io::{Seek_From, Stream};
use crate::*;

fn find_default(r: &Reader, name: &str) -> File_Info {
    match find(r, name) {
        Ok(value) => return value,
        Err(_) => return File_Info::default(),
    }
}

fn find_bytes_default(r: &Reader, path: &[u8]) -> File_Info {
    match find_bytes(r, path) {
        Ok(value) => return value,
        Err(_) => return File_Info::default(),
    }
}

fn read_link_default(it: &mut Iterator<'_>) -> String {
    match read_link(it, Read_Options::default()) {
        Ok(value) => return value,
        Err(_) => return String::new(),
    }
}

fn fs_read_default(path: &str) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(value) => return value,
        Err(_) => return Vec::new(),
    }
}

fn open_member_default(r: &Reader, handle: Handle) -> Box<dyn Stream> {
    match open_member(r, handle, Read_Options::default()) {
        Ok(value) => return value,
        Err(err) => panic!("open_member: {:?}", err),
    }
}

fn progress_default(value: Option<Progress>) -> Progress {
    match value {
        Some(progress) => return progress,
        None => return Progress::default(),
    }
}

fn ppmd_props_default(value: Result<[u8; 5], crate::deps::ppmd::common::Error>) -> [u8; 5] {
    match value {
        Ok(data) => return data,
        Err(_) => return [0u8; 5],
    }
}

fn vfs_reader_or_panic(r: &Reader, options: Read_Options) -> Vfs_File {
    match reader_to_file(r, options) {
        Ok(value) => return value,
        Err(err) => panic!("reader_to_file: {:?}", err),
    }
}

fn vfs_writer_or_panic(sw: &mut Writer, options: Read_Options) -> Vfs_File {
    match writer_to_file(sw, options) {
        Ok(value) => return value,
        Err(err) => panic!("writer_to_file: {:?}", err),
    }
}

fn vfs_open_or_panic(root: &Vfs_File, path: &str) -> Vfs_File {
    match root.open(path) {
        Ok(value) => return value,
        Err(err) => panic!("open: {:?}", err),
    }
}

fn vfs_create_or_panic(root: &Vfs_File, path: &str) -> Vfs_File {
    match root.open_create(path) {
        Ok(value) => return value,
        Err(err) => panic!("open_create: {:?}", err),
    }
}

struct Memory_File {
    data: Vec<u8>,
    position: i64,
    seekable: bool,
}

#[derive(Clone)]
struct Shared_Memory(Rc<RefCell<Memory_File>>);

impl Stream for Shared_Memory {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        let mut m = self.0.borrow_mut();
        if !m.seekable && m.position >= m.data.len() as i64 {
            return Err(Io_Error::EOF);
        }
        if m.position >= m.data.len() as i64 {
            return Err(Io_Error::EOF);
        }
        let start = m.position as usize;
        let mut n = m.data.len() - start;
        if n > buf.len() {
            n = buf.len();
        }
        let mut i: usize = 0;
        while i < n {
            buf[i] = m.data[start + i];
            i += 1;
        }
        m.position += n as i64;
        return Ok(n);
    }

    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        let mut m = self.0.borrow_mut();
        let end = m.position as usize + data.len();
        if end > m.data.len() {
            m.data.resize(end, 0);
        }
        let start = m.position as usize;
        let mut i: usize = 0;
        while i < data.len() {
            m.data[start + i] = data[i];
            i += 1;
        }
        m.position = end as i64;
        return Ok(data.len());
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        let mut m = self.0.borrow_mut();
        if !m.seekable {
            return Err(Io_Error::Unsupported);
        }
        let target = match whence {
            Seek_From::Start => offset,
            Seek_From::Current => m.position + offset,
            Seek_From::End => m.data.len() as i64 + offset,
        };
        if target < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        m.position = target;
        return Ok(target);
    }

    fn size(&mut self) -> Result<i64, Io_Error> {
        let m = self.0.borrow();
        if !m.seekable {
            return Err(Io_Error::Unsupported);
        }
        return Ok(m.data.len() as i64);
    }

    fn flush(&mut self) -> Result<(), Io_Error> {
        return Ok(());
    }

    fn truncate(&mut self, length: i64) -> Result<(), Io_Error> {
        let mut m = self.0.borrow_mut();
        if length < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        m.data.truncate(length as usize);
        return Ok(());
    }

    fn read_at(&mut self, buf: &mut [u8], offset: i64) -> Result<usize, Io_Error> {
        let m = self.0.borrow();
        if offset < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        if offset as usize >= m.data.len() {
            return Err(Io_Error::EOF);
        }
        let start = offset as usize;
        let mut n = m.data.len() - start;
        if n > buf.len() {
            n = buf.len();
        }
        let mut i: usize = 0;
        while i < n {
            buf[i] = m.data[start + i];
            i += 1;
        }
        return Ok(n);
    }
}

fn memory_file() -> (Shared_Memory, Rc<RefCell<Memory_File>>) {
    let inner = Rc::new(RefCell::new(Memory_File {
        data: Vec::new(),
        position: 0,
        seekable: true,
    }));
    return (Shared_Memory(Rc::clone(&inner)), inner);
}

fn write_text() -> Vec<u8> {
    let s =
        "Each folder packs its streams, and the header lists every file with its size and CRC.\n";
    let mut out: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < 64 {
        out.extend_from_slice(s.as_bytes());
        i += 1;
    }
    return out;
}

fn read_stream(m: &mut dyn Stream, size: usize) -> Result<Vec<u8>, Io_Error> {
    let mut out: Vec<u8> = Vec::new();
    let mut chunk = vec![0u8; size];
    loop {
        match m.read(&mut chunk) {
            Ok(n) => {
                if n == 0 {
                    continue;
                }
                let mut i: usize = 0;
                while i < n {
                    out.push(chunk[i]);
                    i += 1;
                }
            }
            Err(Io_Error::EOF) => return Ok(out),
            Err(err) => return Err(err),
        }
    }
}

#[test]
fn smoke_roundtrip_lzma2() {
    let text = write_text();
    let (stream, mem) = memory_file();
    let mut sw = Writer::default();
    let options = Writer_Options::default();
    assert!(create_from_stream(&mut sw, Box::new(stream), options).is_ok());
    assert!(write_entry_named(&mut sw, "text.txt", &text, Entry_Options::default()).is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let data = mem.borrow().data.clone();
    assert!(data.len() > 32);
    assert_eq!(&data[..6], &[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C]);

    let mut r = Reader::default();
    let open_res = open_from_bytes(
        &mut r,
        &data,
        Compress_Options::default(),
        Read_Options::default(),
    );
    assert!(open_res.is_ok(), "open: {:?}", open_res);
    let fi = find(&r, "text.txt");
    assert!(fi.is_ok(), "find: {:?}", fi.err());
    let info = fi.unwrap();
    let mut out: Vec<u8> = Vec::new();
    let res = extract_to_dynamic(&mut r, info.handle, &mut out, Read_Options::default());
    assert!(res.is_ok(), "extract: {:?}", res);
    assert_eq!(out, text);
    close_reader(&mut r);
}

#[derive(Clone)]
struct Non_Seekable {
    inner: Shared_Memory,
}

impl Stream for Non_Seekable {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        return self.inner.read(buf);
    }
}

fn memory_stream(shared: &Shared_Memory) -> Box<dyn Stream> {
    return Box::new(shared.clone());
}

fn non_seekable_stream(inner: Shared_Memory) -> Box<dyn Stream> {
    return Box::new(Non_Seekable { inner });
}

fn write_random(n: usize, seed: u64) -> Vec<u8> {
    let mut data = vec![0u8; n];
    let mut state = seed;
    let mut i: usize = 0;
    while i < n {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        data[i] = (state >> 56) as u8;
        i += 1;
    }
    return data;
}

fn set_u16(b: &mut [u8], pos: usize, v: u16, be: bool) {
    if be {
        b[pos] = (v >> 8) as u8;
        b[pos + 1] = v as u8;
    } else {
        b[pos] = v as u8;
        b[pos + 1] = (v >> 8) as u8;
    }
    return;
}

fn set_u32(b: &mut [u8], pos: usize, v: u32, be: bool) {
    let mut i: usize = 0;
    while i < 4 {
        let shift = if be { 8 * (3 - i) } else { 8 * i };
        b[pos + i] = (v >> shift) as u8;
        i += 1;
    }
    return;
}

fn make_pe(machine: u16, size: usize) -> Vec<u8> {
    let mut b = write_random(size, machine as u64);
    if size < 0x100 {
        return b;
    }
    b[0] = b'M';
    b[1] = b'Z';
    set_u32(&mut b, 0x3C, 0x80, false);
    set_u32(&mut b, 0x80, 0x00004550, false);
    set_u16(&mut b, 0x84, machine, false);
    set_u16(&mut b, 0x86, 0, false);
    set_u16(&mut b, 0x94, 0xF0, false);
    set_u16(&mut b, 0x98, 0x20B, false);
    return b;
}

fn make_elf(machine: u16, be: bool, size: usize) -> Vec<u8> {
    let mut b = write_random(size, machine as u64 + 1000);
    set_u32(&mut b, 0, 0x464C457F, false);
    b[4] = 2;
    b[5] = if be { 2 } else { 1 };
    b[6] = 1;
    set_u16(&mut b, 0x12, machine, be);
    return b;
}

fn make_macho(cpu: u32, size: usize) -> Vec<u8> {
    let mut b = write_random(size, cpu as u64);
    set_u32(&mut b, 0, 0xFEEDFACF, false);
    set_u32(&mut b, 4, cpu, false);
    set_u32(&mut b, 0x10, 4, false);
    set_u32(&mut b, 0x14, 0x400, false);
    return b;
}

fn make_wav(channels: u16, bits: u16, size: usize) -> Vec<u8> {
    let mut b = write_random(size, ((channels as u64) << 8) | bits as u64);
    set_u32(&mut b, 0, 0x46464952, false);
    set_u32(&mut b, 4, (size - 8) as u32, false);
    set_u32(&mut b, 8, 0x45564157, false);
    set_u32(&mut b, 12, 0x20746D66, false);
    set_u32(&mut b, 16, 16, false);
    set_u16(&mut b, 0x14, 1, false);
    set_u16(&mut b, 0x16, channels, false);
    set_u32(&mut b, 0x18, 44_100, false);
    set_u32(
        &mut b,
        0x1C,
        44_100 * channels as u32 * (bits / 8) as u32,
        false,
    );
    set_u16(&mut b, 0x20, channels * (bits / 8), false);
    set_u16(&mut b, 0x22, bits, false);
    set_u32(&mut b, 0x24, 0x61746164, false);
    set_u32(&mut b, 0x28, (size - 0x2C) as u32, false);
    return b;
}

struct Progress_Log {
    calls: Vec<Progress>,
    cancel_at: usize,
}

impl Progress_Sink for Progress_Log {
    fn progress(&mut self, progress: &Progress) -> bool {
        self.calls.push(progress.clone());
        return self.cancel_at > 0 && self.calls.len() >= self.cancel_at;
    }
}

#[derive(Clone)]
struct Expect_Entry {
    name: String,
    kind: Entry_Type,
    content: Vec<u8>,
    method: Method,
    filters: Filters,
    mode: u32,
    dos: u32,
    link: String,
    encrypted: bool,
}

fn expect_entry(name: &str) -> Expect_Entry {
    return Expect_Entry {
        name: name.to_string(),
        kind: Entry_Type::Regular,
        content: Vec::new(),
        method: Method::Unknown,
        filters: Filters::NONE,
        mode: 0,
        dos: 0,
        link: String::new(),
        encrypted: false,
    };
}

fn check_written(data: &[u8], expected: &[Expect_Entry], password: &str) {
    let mut r = Reader::default();
    let read_options = Read_Options {
        password: password.to_string(),
        max_key_derivations: 0,
    };
    let res = open_from_bytes(&mut r, data, Compress_Options::default(), read_options);
    assert!(res.is_ok(), "open written archive: {:?}", res);
    let mut it = iterator_create(&r);
    let mut count: usize = 0;
    loop {
        let next = iterate(&mut it);
        let entry = match next {
            Some(value) => value,
            None => break,
        };
        let fi = entry.0;
        let index = entry.1;
        assert!(
            (index as usize) < expected.len(),
            "extra entry {} at {}",
            fi.path,
            index
        );
        let want = &expected[index as usize];
        assert_eq!(fi.path, want.name, "entry {} path", index);
        assert_eq!(fi.r#type, want.kind, "entry {} type", want.name);
        assert_eq!(
            fi.size,
            want.content.len() as i64,
            "entry {} size",
            want.name
        );
        if want.method != Method::Unknown {
            assert_eq!(fi.method, want.method, "entry {} method", want.name);
        }
        assert_eq!(fi.filters, want.filters, "entry {} filters", want.name);
        assert_eq!(
            fi.encrypted, want.encrypted,
            "entry {} encrypted",
            want.name
        );
        if want.mode != 0 {
            assert_eq!(
                fi.unix_mode, want.mode,
                "entry {} mode {:o}",
                want.name, fi.unix_mode
            );
        }
        if want.dos != 0 {
            assert_eq!(
                fi.dos_attributes, want.dos,
                "entry {} dos {:x}",
                want.name, fi.dos_attributes
            );
        }
        match want.kind {
            Entry_Type::Regular => {
                let mut out: Vec<u8> = Vec::new();
                let err = extract_current_to_dynamic(&mut it, &mut out, Read_Options::default());
                assert!(err.is_ok(), "extract {}: {:?}", want.name, err);
                assert_eq!(out, want.content, "entry {} content", want.name);
            }
            Entry_Type::Symlink => {
                let target = read_link_default(&mut it);
                assert_eq!(target, want.link, "entry {} link", want.name);
            }
            Entry_Type::Unknown
            | Entry_Type::Directory
            | Entry_Type::Hard_Link
            | Entry_Type::Named_Pipe
            | Entry_Type::Character_Device
            | Entry_Type::Block_Device
            | Entry_Type::Anti => {}
        }
        count += 1;
    }
    let (_path, it_err) = iterator_error(&it);
    assert!(it_err.is_none(), "iterator error: {:?}", it_err);
    assert_eq!(count, expected.len(), "entry count");
    iterator_destroy(&mut it);
    close_reader(&mut r);
    return;
}

fn count_folders(data: &[u8], password: &str) -> i64 {
    let mut r = Reader::default();
    let opts = Read_Options {
        password: password.to_string(),
        max_key_derivations: 0,
    };
    if open_from_bytes(&mut r, data, Compress_Options::default(), opts).is_err() {
        return -1;
    }
    let n = r.streams.folders.len() as i64;
    close_reader(&mut r);
    return n;
}

#[test]
fn test_write_methods() {
    let text = write_text();
    let random = write_random(70_000, 3);
    let methods = [
        Method::Store,
        Method::LZMA2,
        Method::LZMA,
        Method::PPMd_H,
        Method::BZip2,
        Method::Deflate,
        Method::Deflate64,
    ];
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let mut solid_i: usize = 0;
        while solid_i < 2 {
            let solid = solid_i == 1;
            let mut plain_i: usize = 0;
            while plain_i < 2 {
                let plain = plain_i == 1;
                let (stream, mem) = memory_file();
                let mut sw = Writer::default();
                let options = Writer_Options {
                    method,
                    solid,
                    plain_header: plain,
                    ..Writer_Options::default()
                };
                let res = create_from_stream(&mut sw, Box::new(stream), options);
                assert!(
                    res.is_ok(),
                    "create {:?} solid={} plain={}: {:?}",
                    method,
                    solid,
                    plain,
                    res
                );
                let mut r1 =
                    write_entry_named(&mut sw, "text.txt", &text, Entry_Options::default());
                assert!(r1.is_ok(), "text: {:?}", r1);
                let mut dir_fi = File_Info::default();
                dir_fi.path = "dir".to_string();
                dir_fi.r#type = Entry_Type::Directory;
                r1 = write_entry_info(&mut sw, dir_fi, Entry_Data::None, Entry_Options::default());
                assert!(r1.is_ok(), "dir: {:?}", r1);
                r1 =
                    write_entry_named(&mut sw, "dir/random.bin", &random, Entry_Options::default());
                assert!(r1.is_ok(), "random: {:?}", r1);
                r1 = write_entry_named(&mut sw, "empty.txt", &[], Entry_Options::default());
                assert!(r1.is_ok(), "empty: {:?}", r1);
                let mut fi = File_Info::default();
                fi.path = "streamed.txt".to_string();
                fi.r#type = Entry_Type::Regular;
                fi.size = -1;
                let mut ns_reader = Non_Seekable {
                    inner: Shared_Memory(Rc::new(RefCell::new(Memory_File {
                        data: text.clone(),
                        position: 0,
                        seekable: true,
                    }))),
                };
                r1 = write_entry_info(
                    &mut sw,
                    fi,
                    Entry_Data::Reader(&mut ns_reader),
                    Entry_Options::default(),
                );
                assert!(r1.is_ok(), "streamed: {:?}", r1);
                r1 = commit(&mut sw);
                assert!(r1.is_ok(), "commit {:?}: {:?}", method, r1);
                close_writer(&mut sw);
                let data = mem.borrow().data.clone();
                let mut expected: Vec<Expect_Entry> = Vec::new();
                let mut e0 = expect_entry("text.txt");
                e0.content = text.clone();
                e0.method = method;
                expected.push(e0);
                let mut e1 = expect_entry("dir");
                e1.kind = Entry_Type::Directory;
                e1.content = Vec::new();
                expected.push(e1);
                let mut e2 = expect_entry("dir/random.bin");
                e2.content = random.clone();
                e2.method = method;
                expected.push(e2);
                let mut e3 = expect_entry("empty.txt");
                e3.content = Vec::new();
                expected.push(e3);
                let mut e4 = expect_entry("streamed.txt");
                e4.content = text.clone();
                e4.method = method;
                expected.push(e4);
                check_written(&data, &expected, "");
                let folders = if !solid || method == Method::Store {
                    3
                } else {
                    1
                };
                assert_eq!(
                    count_folders(&data, ""),
                    folders,
                    "folders {:?} solid={}",
                    method,
                    solid
                );
                plain_i += 1;
            }
            solid_i += 1;
        }
        mi += 1;
    }
}

#[test]
fn test_write_filters() {
    let data = write_random(100_003, 11);
    let choices = [
        Filter_Choice::None,
        Filter_Choice::Delta,
        Filter_Choice::BCJ_X86,
        Filter_Choice::BCJ_PPC,
        Filter_Choice::BCJ_IA64,
        Filter_Choice::BCJ_ARM,
        Filter_Choice::BCJ_ARMT,
        Filter_Choice::BCJ_SPARC,
        Filter_Choice::BCJ_ARM64,
        Filter_Choice::BCJ_RISCV,
        Filter_Choice::BCJ2,
        Filter_Choice::Swap2,
        Filter_Choice::Swap4,
    ];
    let methods = [Method::LZMA2, Method::Store, Method::Deflate];
    let mut ci: usize = 0;
    while ci < choices.len() {
        let choice = choices[ci];
        let want_filter = match choice {
            Filter_Choice::Auto | Filter_Choice::None => Filters::NONE,
            Filter_Choice::Delta => Filters::DELTA,
            Filter_Choice::BCJ_X86 => Filters::BCJ_X86,
            Filter_Choice::BCJ_PPC => Filters::BCJ_PPC,
            Filter_Choice::BCJ_IA64 => Filters::BCJ_IA64,
            Filter_Choice::BCJ_ARM => Filters::BCJ_ARM,
            Filter_Choice::BCJ_ARMT => Filters::BCJ_ARMT,
            Filter_Choice::BCJ_SPARC => Filters::BCJ_SPARC,
            Filter_Choice::BCJ_ARM64 => Filters::BCJ_ARM64,
            Filter_Choice::BCJ_RISCV => Filters::BCJ_RISCV,
            Filter_Choice::BCJ2 => Filters::BCJ2,
            Filter_Choice::Swap2 => Filters::SWAP2,
            Filter_Choice::Swap4 => Filters::SWAP4,
        };
        let mut mi: usize = 0;
        while mi < methods.len() {
            let method = methods[mi];
            let mut solid_i: usize = 0;
            while solid_i < 2 {
                let solid = solid_i == 1;
                let (stream, mem) = memory_file();
                let mut sw = Writer::default();
                let options = Writer_Options {
                    method,
                    solid,
                    filter: choice,
                    delta_distance: if choice == Filter_Choice::Delta { 3 } else { 0 },
                    ..Writer_Options::default()
                };
                let res = create_from_stream(&mut sw, Box::new(stream), options);
                assert!(res.is_ok(), "create {:?} {:?}: {:?}", choice, method, res);
                assert!(
                    write_entry_named(&mut sw, "a.bin", &data, Entry_Options::default()).is_ok()
                );
                let mut b_reader = Non_Seekable {
                    inner: Shared_Memory(Rc::new(RefCell::new(Memory_File {
                        data: data.clone(),
                        position: 0,
                        seekable: true,
                    }))),
                };
                let mut bf = File_Info::default();
                bf.path = "b.bin".to_string();
                bf.r#type = Entry_Type::Regular;
                bf.size = -1;
                assert!(write_entry_info(
                    &mut sw,
                    bf,
                    Entry_Data::Reader(&mut b_reader),
                    Entry_Options::default()
                )
                .is_ok());
                assert!(write_entry_named(
                    &mut sw,
                    "c.bin",
                    &data[..4096],
                    Entry_Options::default()
                )
                .is_ok());
                let c = commit(&mut sw);
                assert!(c.is_ok(), "commit {:?} {:?}: {:?}", choice, method, c);
                close_writer(&mut sw);
                let out = mem.borrow().data.clone();
                let mut expected: Vec<Expect_Entry> = Vec::new();
                let mut e0 = expect_entry("a.bin");
                e0.content = data.clone();
                e0.method = method;
                e0.filters = want_filter;
                expected.push(e0);
                let mut e1 = expect_entry("b.bin");
                e1.content = data.clone();
                e1.method = method;
                e1.filters = want_filter;
                expected.push(e1);
                let mut e2 = expect_entry("c.bin");
                e2.content = data[..4096].to_vec();
                e2.method = method;
                e2.filters = want_filter;
                expected.push(e2);
                check_written(&out, &expected, "");
                solid_i += 1;
            }
            mi += 1;
        }
        ci += 1;
    }
}

#[test]
fn test_write_coder_options_and_metadata() {
    let text = write_text();
    let (stream, mem) = memory_file();
    let mut sw = Writer::default();
    let options = Writer_Options {
        lzma: Some(lzma::Options {
            lc: 3,
            lp: 0,
            pb: 2,
            dict_size: 1 << 20,
            fast: false,
            nice_len: 32,
            depth: 16,
            match_finder: lzma::Match_Finder_Kind::BT4,
            end_marker: false,
        }),
        ..Writer_Options::default()
    };
    assert!(create_from_stream(&mut sw, Box::new(stream), options).is_ok());
    assert!(write_entry_named(&mut sw, "a.txt", &text, Entry_Options::default()).is_ok());
    let mut small = ppmd::Properties {
        variant: ppmd::Variant::H,
        order: 4,
        mem_size: 1 << 20,
        restore: ppmd::Restore_Method::Restart,
    };
    let mut tiny = lzma::level_options(lzma::Level::Level_0);
    tiny.lc = 0;
    tiny.lp = 2;
    tiny.pb = 0;
    let mut op = Entry_Options::default();
    op.method = Method::LZMA;
    op.lzma = Some(tiny);
    assert!(write_entry_named(&mut sw, "lzma.txt", &text, op).is_ok());
    let mut op2 = Entry_Options::default();
    op2.method = Method::PPMd_H;
    op2.ppmd = Some(small);
    assert!(write_entry_named(&mut sw, "ppmd.txt", &text, op2).is_ok());
    let mut op3 = Entry_Options::default();
    op3.method = Method::BZip2;
    op3.level = Some(1);
    assert!(write_entry_named(&mut sw, "bzip2.txt", &text, op3).is_ok());
    let mut op4 = Entry_Options::default();
    op4.method = Method::Deflate;
    op4.level = Some(0);
    assert!(write_entry_named(&mut sw, "deflate.txt", &text, op4).is_ok());
    let mut op5 = Entry_Options::default();
    op5.method = Method::Deflate64;
    op5.level = Some(9);
    assert!(write_entry_named(&mut sw, "deflate64.txt", &text, op5).is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let out = mem.borrow().data.clone();
    let mut expected: Vec<Expect_Entry> = Vec::new();
    let mut a = expect_entry("a.txt");
    a.content = text.clone();
    a.method = Method::LZMA2;
    expected.push(a);
    let mut l = expect_entry("lzma.txt");
    l.content = text.clone();
    l.method = Method::LZMA;
    expected.push(l);
    let mut p = expect_entry("ppmd.txt");
    p.content = text.clone();
    p.method = Method::PPMd_H;
    expected.push(p);
    let mut b = expect_entry("bzip2.txt");
    b.content = text.clone();
    b.method = Method::BZip2;
    expected.push(b);
    let mut d = expect_entry("deflate.txt");
    d.content = text.clone();
    d.method = Method::Deflate;
    expected.push(d);
    let mut d64 = expect_entry("deflate64.txt");
    d64.content = text.clone();
    d64.method = Method::Deflate64;
    expected.push(d64);
    check_written(&out, &expected, "");
    let seven = lzma_options_7zip(5);
    assert_eq!(seven.dict_size, 1 << 25);
    assert_eq!(seven.nice_len, 32);
    assert_eq!(seven.match_finder, lzma::Match_Finder_Kind::BT4);
    let fast = lzma_options_7zip(1);
    assert_eq!(fast.dict_size, 1 << 18);
    assert!(fast.fast);
    assert_eq!(fast.match_finder, lzma::Match_Finder_Kind::HC5);
    let _ = &mut small;
}

#[test]
fn test_write_sniff_and_solid_limits() {
    let pe64 = make_pe(0x8664, 4096);
    let pe86 = make_pe(0x014C, 4096);
    let pe_arm64 = make_pe(0xAA64, 4096);
    let pe_armt = make_pe(0x01C4, 4096);
    let pe_riscv = make_pe(0x5064, 4096);
    let pe_ia64 = make_pe(0x0200, 4096);
    let elf_x64 = make_elf(62, false, 4096);
    let elf_arm = make_elf(40, false, 4096);
    let elf_arm64 = make_elf(183, false, 4096);
    let elf_riscv = make_elf(243, false, 4096);
    let elf_ppc = make_elf(20, true, 4096);
    let elf_ppc_le = make_elf(20, false, 4096);
    let elf_sparc = make_elf(2, true, 4096);
    let macho_arm64 = make_macho(0x0100_000C, 4096);
    let macho_x64 = make_macho(0x0100_0007, 4096);
    let wav = make_wav(2, 16, 4099);
    let wav24 = make_wav(1, 20, 4096);
    let snap: Vec<(&str, Vec<u8>, Filter_Choice, Filter_Choice)> = vec![
        (
            "pe-x64",
            pe64.clone(),
            Filter_Choice::BCJ_X86,
            Filter_Choice::BCJ2,
        ),
        (
            "pe-x86",
            pe86.clone(),
            Filter_Choice::BCJ_X86,
            Filter_Choice::BCJ2,
        ),
        (
            "pe-arm64",
            pe_arm64.clone(),
            Filter_Choice::BCJ_ARM64,
            Filter_Choice::BCJ_ARM64,
        ),
        (
            "pe-armt",
            pe_armt.clone(),
            Filter_Choice::BCJ_ARMT,
            Filter_Choice::BCJ_ARMT,
        ),
        (
            "pe-riscv",
            pe_riscv.clone(),
            Filter_Choice::BCJ_RISCV,
            Filter_Choice::BCJ_RISCV,
        ),
        (
            "pe-ia64",
            pe_ia64.clone(),
            Filter_Choice::BCJ_IA64,
            Filter_Choice::BCJ_IA64,
        ),
        (
            "elf-x64",
            elf_x64.clone(),
            Filter_Choice::BCJ_X86,
            Filter_Choice::BCJ2,
        ),
        (
            "elf-arm",
            elf_arm.clone(),
            Filter_Choice::BCJ_ARM,
            Filter_Choice::BCJ_ARM,
        ),
        (
            "elf-arm64",
            elf_arm64.clone(),
            Filter_Choice::BCJ_ARM64,
            Filter_Choice::BCJ_ARM64,
        ),
        (
            "elf-riscv",
            elf_riscv.clone(),
            Filter_Choice::BCJ_RISCV,
            Filter_Choice::BCJ_RISCV,
        ),
        (
            "elf-ppc",
            elf_ppc.clone(),
            Filter_Choice::BCJ_PPC,
            Filter_Choice::BCJ_PPC,
        ),
        (
            "elf-ppc-le",
            elf_ppc_le.clone(),
            Filter_Choice::None,
            Filter_Choice::None,
        ),
        (
            "elf-sparc",
            elf_sparc.clone(),
            Filter_Choice::BCJ_SPARC,
            Filter_Choice::BCJ_SPARC,
        ),
        (
            "macho-arm64",
            macho_arm64.clone(),
            Filter_Choice::BCJ_ARM64,
            Filter_Choice::BCJ_ARM64,
        ),
        (
            "macho-x64",
            macho_x64.clone(),
            Filter_Choice::BCJ_X86,
            Filter_Choice::BCJ2,
        ),
        (
            "wav",
            wav.clone(),
            Filter_Choice::Delta,
            Filter_Choice::Delta,
        ),
        (
            "wav-24",
            wav24.clone(),
            Filter_Choice::None,
            Filter_Choice::None,
        ),
    ];
    let mut ci: usize = 0;
    while ci < snap.len() {
        let name = snap[ci].0;
        let data = &snap[ci].1;
        let want = snap[ci].2;
        let high = snap[ci].3;
        let methods = [
            (Method::LZMA2, 6),
            (Method::LZMA, 6),
            (Method::PPMd_H, 5),
            (Method::BZip2, 9),
            (Method::Deflate, 6),
            (Method::Deflate64, 6),
        ];
        let mut mi: usize = 0;
        while mi < methods.len() {
            let method = methods[mi].0;
            let default_level = methods[mi].1;
            let mut li: usize = 0;
            while li < 3 {
                let level = if li == 0 {
                    Some(default_level - 1)
                } else if li == 1 {
                    Some(default_level)
                } else {
                    None
                };
                let want_f = if li == 0 { want } else { high };
                let (stream, mem) = memory_file();
                let mut sw = Writer::default();
                let options = Writer_Options {
                    method,
                    level,
                    ..Writer_Options::default()
                };
                assert!(create_from_stream(&mut sw, Box::new(stream), options).is_ok());
                assert!(
                    write_entry_named(&mut sw, name, data, Entry_Options::default()).is_ok(),
                    "{} write",
                    name
                );
                assert!(commit(&mut sw).is_ok(), "{} commit", name);
                close_writer(&mut sw);
                let out = mem.borrow().data.clone();
                let mut expected: Vec<Expect_Entry> = Vec::new();
                let mut e = expect_entry(name);
                e.content = data.clone();
                e.method = method;
                if want_f != Filter_Choice::None {
                    match want_f {
                        Filter_Choice::Delta => e.filters = Filters::DELTA,
                        Filter_Choice::BCJ_X86 => e.filters = Filters::BCJ_X86,
                        Filter_Choice::BCJ_ARM64 => e.filters = Filters::BCJ_ARM64,
                        Filter_Choice::BCJ_ARMT => e.filters = Filters::BCJ_ARMT,
                        Filter_Choice::BCJ_RISCV => e.filters = Filters::BCJ_RISCV,
                        Filter_Choice::BCJ_IA64 => e.filters = Filters::BCJ_IA64,
                        Filter_Choice::BCJ_ARM => e.filters = Filters::BCJ_ARM,
                        Filter_Choice::BCJ_PPC => e.filters = Filters::BCJ_PPC,
                        Filter_Choice::BCJ_SPARC => e.filters = Filters::BCJ_SPARC,
                        Filter_Choice::BCJ2 => e.filters = Filters::BCJ2,
                        Filter_Choice::Auto
                        | Filter_Choice::None
                        | Filter_Choice::Swap2
                        | Filter_Choice::Swap4 => {}
                    }
                }
                expected.push(e);
                check_written(&out, &expected, "");
                li += 1;
            }
            mi += 1;
        }
        ci += 1;
    }
}

#[test]
fn test_write_progress_and_errors_basic() {
    let text = write_text();
    let log = Rc::new(RefCell::new(Progress_Log {
        calls: Vec::new(),
        cancel_at: 0,
    }));
    let (stream, mem) = memory_file();
    let mut sw = Writer::default();
    let options = Writer_Options {
        options: Compress_Options {
            progress: Some(log.clone()),
            progress_interval: 1024,
            ..Compress_Options::default()
        },
        ..Writer_Options::default()
    };
    assert!(create_from_stream(&mut sw, Box::new(stream), options).is_ok());
    assert!(write_entry_named(&mut sw, "a.txt", &text, Entry_Options::default()).is_ok());
    let mut dir_fi = File_Info::default();
    dir_fi.path = "dir".to_string();
    dir_fi.r#type = Entry_Type::Directory;
    assert!(write_entry_info(&mut sw, dir_fi, Entry_Data::None, Entry_Options::default()).is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let calls = log.borrow().calls.clone();
    assert!(calls.len() > 2, "calls {}", calls.len());
    let last_archive = calls[calls.len() - 1].archive_in;
    assert_eq!(last_archive, text.len() as i64);

    // Basic validation errors.
    let (stream2, mem2) = memory_file();
    let mut sw2 = Writer::default();
    assert!(create_from_stream(&mut sw2, Box::new(stream2), Writer_Options::default()).is_ok());
    assert_eq!(
        write_entry_named(&mut sw2, "", &text, Entry_Options::default()),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Name))
    );
    assert_eq!(
        write_entry_named(&mut sw2, "/", &text, Entry_Options::default()),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Name))
    );
    assert_eq!(
        write_entry_named(&mut sw2, "../x", &text, Entry_Options::default()),
        Err(Error::General(General_Error::Unsafe_Path))
    );
    assert_eq!(
        write_entry_named(&mut sw2, "a/../b", &text, Entry_Options::default()),
        Err(Error::General(General_Error::Unsafe_Path))
    );
    let mut op = Entry_Options::default();
    op.method = Method::Implode;
    assert_eq!(
        write_entry_named(&mut sw2, "x", &text, op),
        Err(Error::General(General_Error::Unsupported_Method))
    );
    let mut bad_lzma = lzma::level_options(lzma::Level::Default);
    bad_lzma.lc = 4;
    bad_lzma.lp = 1;
    let mut opb = Entry_Options::default();
    opb.lzma = Some(bad_lzma);
    assert_eq!(
        write_entry_named(&mut sw2, "x", &text, opb),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut opl = Entry_Options::default();
    opl.method = Method::LZMA;
    opl.lzma = Some(bad_lzma);
    assert_eq!(write_entry_named(&mut sw2, "x", &text, opl), Ok(()));
    let mut badp = Entry_Options::default();
    badp.method = Method::PPMd_H;
    badp.ppmd = Some(ppmd::Properties {
        variant: ppmd::Variant::I,
        order: 6,
        mem_size: 1 << 24,
        restore: ppmd::Restore_Method::Restart,
    });
    assert_eq!(
        write_entry_named(&mut sw2, "x", &text, badp),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut opf = Entry_Options::default();
    opf.filter = Filter_Choice::Delta;
    opf.delta_distance = 257;
    assert_eq!(
        write_entry_named(&mut sw2, "x", &text, opf),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        write_entry_named(&mut sw2, "ok.txt", &text, Entry_Options::default()),
        Ok(())
    );
    assert!(commit(&mut sw2).is_ok());
    close_writer(&mut sw2);
    let out2 = mem2.borrow().data.clone();
    let mut expected: Vec<Expect_Entry> = Vec::new();
    let mut x = expect_entry("x");
    x.content = text.clone();
    x.method = Method::LZMA;
    expected.push(x);
    let mut ok = expect_entry("ok.txt");
    ok.content = text.clone();
    ok.method = Method::LZMA2;
    expected.push(ok);
    check_written(&out2, &expected, "");
}

#[test]
fn test_write_empty_metadata_times() {
    // Empty archive is the 32-byte signature/start header with zero next header.
    let (stream, mem) = memory_file();
    let mut sw = Writer::default();
    assert!(create_from_stream(&mut sw, Box::new(stream), Writer_Options::default()).is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let data = mem.borrow().data.clone();
    assert_eq!(data.len(), 32);
    assert_eq!(u64(&data, 12), 0);
    assert_eq!(u64(&data, 20), 0);
    assert_eq!(u32(&data, 28), 0);

    let text = write_text();
    let (stream2, mem2) = memory_file();
    let mut sw2 = Writer::default();
    assert!(create_from_stream(&mut sw2, Box::new(stream2), Writer_Options::default()).is_ok());
    let mut fi = File_Info::default();
    fi.path = "run.sh".to_string();
    fi.r#type = Entry_Type::Regular;
    fi.unix_mode = 0o755;
    assert!(write_entry_info(
        &mut sw2,
        fi,
        Entry_Data::Bytes(&text),
        Entry_Options::default()
    )
    .is_ok());
    let mut roi = File_Info::default();
    roi.path = "ro.txt".to_string();
    roi.r#type = Entry_Type::Regular;
    roi.dos_attributes = DOS_READ_ONLY;
    assert!(write_entry_info(
        &mut sw2,
        roi,
        Entry_Data::Bytes(&text),
        Entry_Options::default()
    )
    .is_ok());
    let mut pdi = File_Info::default();
    pdi.path = "private".to_string();
    pdi.r#type = Entry_Type::Directory;
    pdi.unix_mode = 0o700;
    assert!(write_entry_info(&mut sw2, pdi, Entry_Data::None, Entry_Options::default()).is_ok());
    let mut li = File_Info::default();
    li.path = "link".to_string();
    li.r#type = Entry_Type::Symlink;
    li.link_target = "run.sh".to_string();
    assert!(write_entry_info(&mut sw2, li, Entry_Data::None, Entry_Options::default()).is_ok());
    let mut full = File_Info::default();
    full.path = "full".to_string();
    full.r#type = Entry_Type::Regular;
    full.unix_mode = 0o100640 | 0o4000;
    assert!(write_entry_info(
        &mut sw2,
        full,
        Entry_Data::Bytes(&[]),
        Entry_Options::default()
    )
    .is_ok());
    assert!(commit(&mut sw2).is_ok());
    close_writer(&mut sw2);
    let out = mem2.borrow().data.clone();
    let mut expected: Vec<Expect_Entry> = Vec::new();
    let mut e0 = expect_entry("run.sh");
    e0.content = text.clone();
    e0.method = Method::LZMA2;
    e0.mode = 0o100755;
    e0.dos = 0x20;
    expected.push(e0);
    let mut e1 = expect_entry("ro.txt");
    e1.content = text.clone();
    e1.method = Method::LZMA2;
    e1.mode = 0o100444;
    e1.dos = 0x01;
    expected.push(e1);
    let mut e2 = expect_entry("private");
    e2.kind = Entry_Type::Directory;
    e2.mode = 0o40700;
    e2.dos = 0x10;
    expected.push(e2);
    let mut e3 = expect_entry("link");
    e3.kind = Entry_Type::Symlink;
    e3.content = b"run.sh".to_vec();
    e3.mode = 0o120777;
    e3.link = "run.sh".to_string();
    expected.push(e3);
    let mut e4 = expect_entry("full");
    e4.mode = 0o104640;
    expected.push(e4);
    check_written(&out, &expected, "");

    // Timestamps and deterministic mode.
    let modified = Time::unix(1_794_139_200, 0);
    let created = Time::unix(1_794_135_600, 500);
    let accessed = Time::unix(1_794_142_800, 0);
    let mut cidx: usize = 0;
    while cidx < 4 {
        let creation = cidx >= 1;
        let access = cidx >= 2;
        let deterministic = cidx == 3;
        let (st, memt) = memory_file();
        let mut w = Writer::default();
        let opts = Writer_Options {
            creation_time: creation,
            access_time: access,
            deterministic,
            ..Writer_Options::default()
        };
        assert!(create_from_stream(&mut w, Box::new(st), opts).is_ok());
        let mut tf = File_Info::default();
        tf.path = "timed.txt".to_string();
        tf.r#type = Entry_Type::Regular;
        tf.modification_time = modified;
        tf.creation_time = created;
        tf.access_time = accessed;
        assert!(write_entry_info(
            &mut w,
            tf,
            Entry_Data::Bytes(b"timed"),
            Entry_Options::default()
        )
        .is_ok());
        let mut uf = File_Info::default();
        uf.path = "untimed.txt".to_string();
        uf.r#type = Entry_Type::Regular;
        assert!(write_entry_info(
            &mut w,
            uf,
            Entry_Data::Bytes(b"untimed"),
            Entry_Options::default()
        )
        .is_ok());
        assert!(commit(&mut w).is_ok());
        close_writer(&mut w);
        let bytes = memt.borrow().data.clone();
        let mut r = Reader::default();
        assert!(open_from_bytes(
            &mut r,
            &bytes,
            Compress_Options::default(),
            Read_Options::default()
        )
        .is_ok());
        let got = find_default(&r, "timed.txt");
        let have_modified = got.modification_time == modified && !deterministic;
        let no_modified = got.modification_time == Time::ZERO;
        if creation && !deterministic {
            assert!(got.creation_time == created);
        } else {
            assert_eq!(got.creation_time, Time::ZERO);
        }
        if access && !deterministic {
            assert!(got.access_time == accessed);
        } else {
            assert_eq!(got.access_time, Time::ZERO);
        }
        if deterministic {
            assert!(no_modified);
        } else {
            assert!(have_modified);
        }
        let none = find_default(&r, "untimed.txt");
        assert_eq!(none.modification_time, Time::ZERO);
        assert_eq!(none.creation_time, Time::ZERO);
        assert_eq!(none.access_time, Time::ZERO);
        close_reader(&mut r);
        cidx += 1;
    }

    let mut outs: Vec<Vec<u8>> = Vec::new();
    let mut round: usize = 0;
    while round < 2 {
        let (st, memo) = memory_file();
        let mut w = Writer::default();
        let opts = Writer_Options {
            deterministic: true,
            creation_time: true,
            ..Writer_Options::default()
        };
        assert!(create_from_stream(&mut w, Box::new(st), opts).is_ok());
        let mut own = File_Info::default();
        own.path = "owned.txt".to_string();
        own.r#type = Entry_Type::Regular;
        own.uid = 1000 + round as i64;
        own.modification_time = Time::unix(1_794_139_200 + round as i64, 0);
        assert!(write_entry_named(
            &mut w,
            "simple.txt",
            &write_text(),
            Entry_Options::default()
        )
        .is_ok());
        assert!(write_entry_info(
            &mut w,
            own,
            Entry_Data::Bytes(&write_text()),
            Entry_Options::default()
        )
        .is_ok());
        assert!(commit(&mut w).is_ok());
        close_writer(&mut w);
        outs.push(memo.borrow().data.clone());
        round += 1;
    }
    assert_eq!(outs[0], outs[1], "deterministic outputs differ");
}

#[test]
fn test_write_names_ports() {
    let names = [
        "plain.txt",
        "dir/日本語.txt",
        "emoji-😀.txt",
        "escape-\u{EF85}.txt",
        "ab:c.txt",
        "a:c.txt",
        "C:x.txt",
        "dir/a:b.txt",
        "log 12:30.txt",
    ];
    let (stream, mem) = memory_file();
    let mut sw = Writer::default();
    assert!(create_from_stream(&mut sw, Box::new(stream), Writer_Options::default()).is_ok());
    let mut i: usize = 0;
    while i < names.len() {
        let name = names[i];
        assert!(
            write_entry_named(&mut sw, name, name.as_bytes(), Entry_Options::default()).is_ok(),
            "write {}",
            name
        );
        i += 1;
    }
    assert!(write_entry_named(&mut sw, "/abs/./x//", &[1u8], Entry_Options::default()).is_ok());
    // Invalid UTF-8 names use raw_path through File_Info.
    let raw1: &[u8] = b"bad\xff\xfename";
    let mut rf1 = File_Info::default();
    rf1.raw_path = raw1.to_vec();
    rf1.r#type = Entry_Type::Regular;
    assert!(write_entry_info(
        &mut sw,
        rf1,
        Entry_Data::Bytes(raw1),
        Entry_Options::default()
    )
    .is_ok());
    let raw2: &[u8] = b"lone-\xc3";
    let mut rf2 = File_Info::default();
    rf2.raw_path = raw2.to_vec();
    rf2.r#type = Entry_Type::Regular;
    assert!(write_entry_info(
        &mut sw,
        rf2,
        Entry_Data::Bytes(raw2),
        Entry_Options::default()
    )
    .is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let out = mem.borrow().data.clone();
    let mut r = Reader::default();
    assert!(open_from_bytes(
        &mut r,
        &out,
        Compress_Options::default(),
        Read_Options::default()
    )
    .is_ok());
    i = 0;
    while i < names.len() {
        let found = find(&r, names[i]);
        assert!(found.is_ok(), "find {}", names[i]);
        assert_eq!(found.unwrap().path, names[i]);
        i += 1;
    }
    assert!(find(&r, "abs/./x").is_ok());
    let bad = find_bytes_default(&r, raw1);
    let mut want: Vec<u8> = Vec::new();
    let payload = [
        b'b', 0, b'a', 0, b'd', 0, 0xFF, 0xEF, 0xFE, 0xEF, b'n', 0, b'a', 0, b'm', 0, b'e', 0,
    ];
    want.extend_from_slice(&payload);
    assert_eq!(bad.raw_path, want);
    assert!(find_bytes(&r, raw2).is_ok());
    close_reader(&mut r);
}

#[test]
fn test_write_solid_limits_and_progress_details() {
    let text = write_text();
    // solid limits matrix
    struct Limit_Case {
        options: Writer_Options,
        entries: [Entry_Options; 5],
        folders: i64,
    }
    let default_entry = Entry_Options::default();
    let mut cases: Vec<Limit_Case> = Vec::with_capacity(10);
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
        ],
        folders: 1,
    });
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            solid_files: 2,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
        ],
        folders: 3,
    });
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            solid_size: text.len() as i64 * 2 + 1,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
        ],
        folders: 3,
    });
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            method: Method::Store,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
        ],
        folders: 5,
    });
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            method: Method::Store,
            solid_size: 1 << 20,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
        ],
        folders: 1,
    });
    let mut bi = Entry_Options::default();
    bi.method = Method::BZip2;
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            bi,
            default_entry.clone(),
            default_entry.clone(),
            default_entry.clone(),
        ],
        folders: 3,
    });
    let mut lvl = Entry_Options::default();
    lvl.level = Some(1);
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            default_entry.clone(),
            lvl.clone(),
            lvl,
            default_entry.clone(),
        ],
        folders: 3,
    });
    let mut del = Entry_Options::default();
    del.filter = Filter_Choice::Delta;
    del.delta_distance = 2;
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            default_entry.clone(),
            del,
            default_entry.clone(),
            default_entry.clone(),
        ],
        folders: 3,
    });
    let mut bj = Entry_Options::default();
    bj.method = Method::BZip2;
    let mut bj9 = Entry_Options::default();
    bj9.method = Method::BZip2;
    bj9.level = Some(9);
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            method: Method::BZip2,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            bj,
            bj9,
            default_entry.clone(),
            default_entry.clone(),
        ],
        folders: 1,
    });
    let mut arm = Entry_Options::default();
    arm.filter = Filter_Choice::BCJ_ARM;
    cases.push(Limit_Case {
        options: Writer_Options {
            solid: true,
            ..Writer_Options::default()
        },
        entries: [
            default_entry.clone(),
            default_entry.clone(),
            arm.clone(),
            arm,
            default_entry.clone(),
        ],
        folders: 3,
    });
    let mut ci: usize = 0;
    while ci < cases.len() {
        let (stream, mem) = memory_file();
        let mut sw = Writer::default();
        assert!(create_from_stream(&mut sw, Box::new(stream), cases[ci].options.clone()).is_ok());
        let mut expected: Vec<Expect_Entry> = Vec::new();
        let mut i: usize = 0;
        while i < 5 {
            let name = format!("file{}.txt", i);
            assert!(write_entry_named(&mut sw, &name, &text, cases[ci].entries[i].clone()).is_ok());
            let mut e = expect_entry(&name);
            e.content = text.clone();
            match cases[ci].entries[i].filter {
                Filter_Choice::Delta => e.filters = Filters::DELTA,
                Filter_Choice::BCJ_ARM => e.filters = Filters::BCJ_ARM,
                Filter_Choice::Auto
                | Filter_Choice::None
                | Filter_Choice::BCJ_X86
                | Filter_Choice::BCJ_PPC
                | Filter_Choice::BCJ_IA64
                | Filter_Choice::BCJ_ARMT
                | Filter_Choice::BCJ_SPARC
                | Filter_Choice::BCJ_ARM64
                | Filter_Choice::BCJ_RISCV
                | Filter_Choice::BCJ2
                | Filter_Choice::Swap2
                | Filter_Choice::Swap4 => {}
            }
            expected.push(e);
            i += 1;
        }
        assert!(commit(&mut sw).is_ok());
        close_writer(&mut sw);
        let out = mem.borrow().data.clone();
        check_written(&out, &expected, "");
        assert_eq!(
            count_folders(&out, ""),
            cases[ci].folders,
            "solid case {}",
            ci
        );
        ci += 1;
    }

    // Progress details and cancel.
    let log = Rc::new(RefCell::new(Progress_Log {
        calls: Vec::new(),
        cancel_at: 0,
    }));
    let (stream, mem) = memory_file();
    let mut sw = Writer::default();
    let options = Writer_Options {
        options: Compress_Options {
            progress: Some(log.clone()),
            progress_interval: 1024,
            ..Compress_Options::default()
        },
        ..Writer_Options::default()
    };
    assert!(create_from_stream(&mut sw, Box::new(stream), options).is_ok());
    assert!(write_entry_named(&mut sw, "a.txt", &text, Entry_Options::default()).is_ok());
    let mut dirfi = File_Info::default();
    dirfi.path = "dir".to_string();
    dirfi.r#type = Entry_Type::Directory;
    assert!(write_entry_info(&mut sw, dirfi, Entry_Data::None, Entry_Options::default()).is_ok());
    let mut bfi = File_Info::default();
    bfi.path = "b.txt".to_string();
    bfi.r#type = Entry_Type::Regular;
    bfi.size = -1;
    let mut bsrc = Non_Seekable {
        inner: Shared_Memory(Rc::new(RefCell::new(Memory_File {
            data: text.clone(),
            position: 0,
            seekable: true,
        }))),
    };
    assert!(write_entry_info(
        &mut sw,
        bfi,
        Entry_Data::Reader(&mut bsrc),
        Entry_Options::default()
    )
    .is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let calls = log.borrow().calls.clone();
    let mut last_archive: i64 = 0;
    let mut last_by_index: [Option<Progress>; 3] = [None, None, None];
    let mut k: usize = 0;
    while k < calls.len() {
        let p = &calls[k];
        assert!(p.archive_in >= last_archive, "archive_in went back");
        last_archive = p.archive_in;
        if p.member_index >= 0 && p.member_index < 3 {
            last_by_index[p.member_index as usize] = Some(p.clone());
        }
        k += 1;
    }
    let size = text.len() as i64;
    let a = progress_default(last_by_index[0].clone());
    assert_eq!(a.member, "a.txt");
    assert_eq!(a.bytes_in, size);
    assert_eq!(a.total_in, size);
    assert_eq!(a.archive_in, size);
    assert!(a.bytes_out > 0 && a.bytes_out < size);
    let d = progress_default(last_by_index[1].clone());
    assert_eq!(d.member, "dir");
    assert_eq!(d.bytes_in, 0);
    assert_eq!(d.total_in, 0);
    assert_eq!(d.archive_in, size);
    assert_eq!(d.bytes_out, 0);
    let b = progress_default(last_by_index[2].clone());
    assert_eq!(b.member, "b.txt");
    assert_eq!(b.bytes_in, size);
    assert_eq!(b.total_in, size);
    assert_eq!(b.archive_in, 2 * size);
    assert!(b.bytes_out > 0 && b.bytes_out < size);
    assert!(calls.len() > 3);

    let cancel_log = Rc::new(RefCell::new(Progress_Log {
        calls: Vec::new(),
        cancel_at: 1,
    }));
    let (streamc, memc) = memory_file();
    let mut swc = Writer::default();
    let opts_c = Writer_Options {
        options: Compress_Options {
            progress: Some(cancel_log.clone()),
            progress_interval: 1024,
            ..Compress_Options::default()
        },
        ..Writer_Options::default()
    };
    assert!(create_from_stream(&mut swc, Box::new(streamc), opts_c).is_ok());
    let want = Error::compress(Compress_General_Error::Canceled);
    assert_eq!(
        write_entry_named(&mut swc, "a.txt", &text, Entry_Options::default()),
        Err(want)
    );
    assert_eq!(
        write_entry_named(&mut swc, "b.txt", &text, Entry_Options::default()),
        Err(want)
    );
    assert_eq!(commit(&mut swc), Err(want));
    close_writer(&mut swc);
    let _ = memc;
}

const WRITE_PASSWORD: &str = "Ostrich-Sesame-42";
const OTHER_PASSWORD: &str = "Pelican-Quartz-77";

#[test]
fn test_encrypt_basic() {
    let text = write_text();
    let random = write_random(70_000, 5);
    let methods = [
        Method::Store,
        Method::LZMA2,
        Method::LZMA,
        Method::PPMd_H,
        Method::BZip2,
        Method::Deflate,
        Method::Deflate64,
    ];
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let mut solid_i: usize = 0;
        while solid_i < 2 {
            let solid = solid_i == 1;
            let mut mode_i: usize = 0;
            while mode_i < 4 {
                let unencrypted = (mode_i & 1) == 1;
                let plain = (mode_i & 2) == 2;
                let (stream, mem) = memory_file();
                let mut sw = Writer::default();
                let options = Writer_Options {
                    method,
                    solid,
                    password: WRITE_PASSWORD.to_string(),
                    kdf_power: 1,
                    unencrypted_header: unencrypted,
                    plain_header: plain,
                    ..Writer_Options::default()
                };
                assert!(create_from_stream(&mut sw, Box::new(stream), options).is_ok());
                assert!(
                    write_entry_named(&mut sw, "text.txt", &text, Entry_Options::default()).is_ok()
                );
                let mut dfi = File_Info::default();
                dfi.path = "dir".to_string();
                dfi.r#type = Entry_Type::Directory;
                assert!(
                    write_entry_info(&mut sw, dfi, Entry_Data::None, Entry_Options::default())
                        .is_ok()
                );
                assert!(write_entry_named(
                    &mut sw,
                    "dir/random.bin",
                    &random,
                    Entry_Options::default()
                )
                .is_ok());
                assert!(
                    write_entry_named(&mut sw, "empty.txt", &[], Entry_Options::default()).is_ok()
                );
                assert!(
                    commit(&mut sw).is_ok(),
                    "commit {:?} solid={}",
                    method,
                    solid
                );
                close_writer(&mut sw);
                let data = mem.borrow().data.clone();
                let mut expected: Vec<Expect_Entry> = Vec::new();
                let mut e0 = expect_entry("text.txt");
                e0.content = text.clone();
                e0.method = method;
                e0.encrypted = true;
                expected.push(e0);
                let mut e1 = expect_entry("dir");
                e1.kind = Entry_Type::Directory;
                expected.push(e1);
                let mut e2 = expect_entry("dir/random.bin");
                e2.content = random.clone();
                e2.method = method;
                e2.encrypted = true;
                expected.push(e2);
                let e3 = expect_entry("empty.txt");
                expected.push(e3);
                check_written(&data, &expected, WRITE_PASSWORD);
                // Wrong/no password check.
                let mut r = Reader::default();
                let ro = Read_Options {
                    password: String::new(),
                    max_key_derivations: 0,
                };
                let err = open_from_bytes(&mut r, &data, Compress_Options::default(), ro);
                if !unencrypted {
                    assert_eq!(
                        err,
                        Err(Error::General(General_Error::Encrypted)),
                        "encrypted header no password"
                    );
                } else {
                    assert!(err.is_ok(), "unencrypted header open: {:?}", err);
                    let fi = find_default(&r, "text.txt");
                    let mut out: Vec<u8> = Vec::new();
                    assert_eq!(
                        extract_to_dynamic(&mut r, fi.handle, &mut out, Read_Options::default()),
                        Err(Error::General(General_Error::Encrypted))
                    );
                    assert!(out.is_empty());
                    close_reader(&mut r);
                }
                let folders = if !solid || method == Method::Store {
                    2
                } else {
                    1
                };
                assert_eq!(
                    count_folders(&data, WRITE_PASSWORD),
                    folders,
                    "folders {:?} solid={}",
                    method,
                    solid
                );
                // Check plaintext not present when header encrypted.
                if !unencrypted {
                    let mut found = false;
                    let needle = &text[..64];
                    let mut i: usize = 0;
                    while i + needle.len() <= data.len() {
                        if &data[i..i + needle.len()] == needle {
                            found = true;
                            break;
                        }
                        i += 1;
                    }
                    assert!(!found, "plaintext visible");
                }
                mode_i += 1;
            }
            solid_i += 1;
        }
        mi += 1;
    }
}

#[test]
fn test_encrypt_passwords_and_links() {
    let text = write_text();
    let (stream, mem) = memory_file();
    let mut sw = Writer::default();
    let options = Writer_Options {
        solid: true,
        password: WRITE_PASSWORD.to_string(),
        kdf_power: 1,
        unencrypted_header: true,
        ..Writer_Options::default()
    };
    assert!(create_from_stream(&mut sw, Box::new(stream), options).is_ok());
    assert!(write_entry_named(&mut sw, "a.txt", &text, Entry_Options::default()).is_ok());
    let mut op_empty = Entry_Options::default();
    op_empty.password = Some(String::new());
    assert!(write_entry_named(&mut sw, "b.txt", &text, op_empty).is_ok());
    let mut op_other = Entry_Options::default();
    op_other.password = Some(OTHER_PASSWORD.to_string());
    assert!(write_entry_named(&mut sw, "c.txt", &text, op_other).is_ok());
    let mut op_other2 = Entry_Options::default();
    op_other2.password = Some(OTHER_PASSWORD.to_string());
    assert!(write_entry_named(&mut sw, "d.txt", &text, op_other2).is_ok());
    assert!(write_entry_named(&mut sw, "e.txt", &text, Entry_Options::default()).is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let data = mem.borrow().data.clone();
    assert_eq!(count_folders(&data, ""), 4);

    // Open with no password and with writer password.
    let names = ["a.txt", "b.txt", "c.txt", "d.txt", "e.txt"];
    let no_pw_expect = [
        Error::General(General_Error::Encrypted),
        Error::General(General_Error::None),
        Error::General(General_Error::Encrypted),
        Error::General(General_Error::Encrypted),
        Error::General(General_Error::Encrypted),
    ];
    let with_pw_expect = [
        Error::General(General_Error::None),
        Error::General(General_Error::None),
        Error::General(General_Error::Wrong_Password),
        Error::General(General_Error::Wrong_Password),
        Error::General(General_Error::None),
    ];
    let mut pass_i: usize = 0;
    while pass_i < 2 {
        let password = if pass_i == 0 { "" } else { WRITE_PASSWORD };
        let mut r = Reader::default();
        let ro = Read_Options {
            password: password.to_string(),
            max_key_derivations: 0,
        };
        assert!(open_from_bytes(&mut r, &data, Compress_Options::default(), ro).is_ok());
        let mut i: usize = 0;
        while i < 5 {
            let fi = find_default(&r, names[i]);
            let want_enc = i != 1;
            assert_eq!(fi.encrypted, want_enc);
            let mut out: Vec<u8> = Vec::new();
            let err = extract_to_dynamic(&mut r, fi.handle, &mut out, Read_Options::default());
            let expected = if pass_i == 0 {
                no_pw_expect[i]
            } else {
                with_pw_expect[i]
            };
            if expected == Error::General(General_Error::None) {
                assert!(err.is_ok(), "{}: {:?}", names[i], err);
                assert_eq!(out, text);
            } else {
                assert_eq!(
                    err,
                    Err(expected),
                    "{} with password {}",
                    names[i],
                    password
                );
                assert!(out.is_empty());
            }
            if i == 2 || i == 3 {
                let mut out2: Vec<u8> = Vec::new();
                let ro2 = Read_Options {
                    password: OTHER_PASSWORD.to_string(),
                    max_key_derivations: 0,
                };
                let extra_res = extract_to_dynamic(&mut r, fi.handle, &mut out2, ro2);
                assert!(
                    extra_res.is_ok(),
                    "extra {}: {:?} len={}",
                    names[i],
                    extra_res,
                    out2.len()
                );
                assert_eq!(out2, text);
            }
            i += 1;
        }
        close_reader(&mut r);
        pass_i += 1;
    }

    // Encrypted link target with passwords.
    let (stream2, mem2) = memory_file();
    let mut sw2 = Writer::default();
    let opts2 = Writer_Options {
        password: WRITE_PASSWORD.to_string(),
        kdf_power: 1,
        unencrypted_header: true,
        ..Writer_Options::default()
    };
    assert!(create_from_stream(&mut sw2, Box::new(stream2), opts2).is_ok());
    assert!(write_entry_named(&mut sw2, "a.txt", &text, Entry_Options::default()).is_ok());
    let mut l1 = File_Info::default();
    l1.path = "link".to_string();
    l1.r#type = Entry_Type::Symlink;
    l1.link_target = "a.txt".to_string();
    assert!(write_entry_info(&mut sw2, l1, Entry_Data::None, Entry_Options::default()).is_ok());
    let mut l2 = File_Info::default();
    l2.path = "other".to_string();
    l2.r#type = Entry_Type::Symlink;
    l2.link_target = "../b.txt".to_string();
    let mut lo = Entry_Options::default();
    lo.password = Some(OTHER_PASSWORD.to_string());
    assert!(write_entry_info(&mut sw2, l2, Entry_Data::None, lo).is_ok());
    assert!(commit(&mut sw2).is_ok());
    close_writer(&mut sw2);
    let data2 = mem2.borrow().data.clone();
    // Simple link with encrypted folder: extract_current reads nothing; read_link needs password.
    let mut r2 = Reader::default();
    let opts_r2 = Writer_Options::default();
    let _ = opts_r2;
    let ro2 = Read_Options {
        password: WRITE_PASSWORD.to_string(),
        max_key_derivations: 0,
    };
    assert!(open_from_bytes(&mut r2, &data2, Compress_Options::default(), ro2).is_ok());
    let mut it = iterator_create(&r2);
    let mut seen_link = false;
    let mut seen_other = false;
    loop {
        let next = iterate(&mut it);
        let entry = match next {
            Some(v) => v,
            None => break,
        };
        let fi = entry.0;
        if fi.path == "link" {
            seen_link = true;
            let target = read_link(&mut it, Read_Options::default());
            assert_eq!(target, Ok("a.txt".to_string()));
        } else if fi.path == "other" {
            seen_other = true;
            let bad = read_link(&mut it, Read_Options::default());
            assert_eq!(bad, Err(Error::General(General_Error::Wrong_Password)));
            let ro3 = Read_Options {
                password: OTHER_PASSWORD.to_string(),
                max_key_derivations: 0,
            };
            let good = read_link(&mut it, ro3);
            assert_eq!(good, Ok("../b.txt".to_string()));
        }
    }
    assert!(seen_link && seen_other);
    iterator_destroy(&mut it);
    close_reader(&mut r2);

    // Password option validation.
    let (stream3, mem3) = memory_file();
    let mut sw3 = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut sw3,
            Box::new(stream3),
            Writer_Options {
                password: WRITE_PASSWORD.to_string(),
                deterministic: true,
                ..Writer_Options::default()
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let _ = mem3;
    let (stream4, mem4) = memory_file();
    let mut sw4 = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut sw4,
            Box::new(stream4),
            Writer_Options {
                kdf_power: -1,
                ..Writer_Options::default()
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let (stream5, mem5) = memory_file();
    let mut sw5 = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut sw5,
            Box::new(stream5),
            Writer_Options {
                kdf_power: 25,
                ..Writer_Options::default()
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let _ = mem5;
    let (stream6, mem6) = memory_file();
    let mut sw6 = Writer::default();
    assert!(create_from_stream(
        &mut sw6,
        Box::new(stream6),
        Writer_Options {
            kdf_power: 24,
            password: WRITE_PASSWORD.to_string(),
            ..Writer_Options::default()
        }
    )
    .is_ok());
    close_writer(&mut sw6);
    let _ = mem6;
}

#[derive(Clone)]
struct Update_Entry {
    name: String,
    content: Vec<u8>,
    method: Method,
    filter: Filter_Choice,
    delta: i32,
    directory: bool,
    link: String,
    password: Option<String>,
    encrypted: bool,
    filters: Filters,
    options: Writer_Options,
}

fn update_entry(name: &str, content: &[u8]) -> Update_Entry {
    return Update_Entry {
        name: name.to_string(),
        content: content.to_vec(),
        method: Method::Unknown,
        filter: Filter_Choice::Auto,
        delta: 0,
        directory: false,
        link: String::new(),
        password: None,
        encrypted: false,
        filters: Filters::NONE,
        options: Writer_Options::default(),
    };
}

fn write_updates(sw: &mut Writer, entries: &[Update_Entry]) {
    let mut i: usize = 0;
    while i < entries.len() {
        let e = &entries[i];
        if e.directory {
            let mut fi = File_Info::default();
            fi.path = e.name.clone();
            fi.r#type = Entry_Type::Directory;
            assert!(
                write_entry_info(sw, fi, Entry_Data::None, Entry_Options::default()).is_ok(),
                "write dir {}",
                e.name
            );
        } else if !e.link.is_empty() {
            let mut fi = File_Info::default();
            fi.path = e.name.clone();
            fi.r#type = Entry_Type::Symlink;
            fi.link_target = e.link.clone();
            assert!(
                write_entry_info(sw, fi, Entry_Data::None, Entry_Options::default()).is_ok(),
                "write link {}",
                e.name
            );
        } else {
            let mut op = Entry_Options::default();
            op.method = e.method;
            op.filter = e.filter;
            op.delta_distance = e.delta;
            op.password = e.password.clone();
            assert!(
                write_entry_named(sw, &e.name, &e.content, op).is_ok(),
                "write {}",
                e.name
            );
        }
        i += 1;
    }
    return;
}

fn make_archive(entries: &[Update_Entry], options: Writer_Options) -> Vec<u8> {
    let (stream, mem) = memory_file();
    let mut sw = Writer::default();
    assert!(create_from_stream(&mut sw, Box::new(stream), options).is_ok());
    write_updates(&mut sw, entries);
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    return mem.borrow().data.clone();
}

fn update_expect(entries: &[Update_Entry]) -> Vec<Expect_Entry> {
    let mut out: Vec<Expect_Entry> = Vec::new();
    let mut i: usize = 0;
    while i < entries.len() {
        let e = &entries[i];
        let mut w = expect_entry(&e.name);
        w.content = e.content.clone();
        w.method = e.method;
        w.filters = e.filters;
        w.encrypted = e.encrypted;
        if e.directory {
            w.kind = Entry_Type::Directory;
            w.method = Method::Unknown;
            w.encrypted = false;
            w.content.clear();
        } else if !e.link.is_empty() {
            w.kind = Entry_Type::Symlink;
            w.content = e.link.as_bytes().to_vec();
            w.method = Method::Unknown;
            w.link = e.link.clone();
        } else if e.content.is_empty() {
            w.method = Method::Unknown;
            w.encrypted = false;
        }
        out.push(w);
        i += 1;
    }
    return out;
}

fn check_path_entries(path: &str, expected: &[Expect_Entry], password: &str) {
    let mut r = Reader::default();
    let ro = Read_Options {
        password: password.to_string(),
        max_key_derivations: 0,
    };
    let res = open_from_path(&mut r, path, Compress_Options::default(), ro);
    assert_eq!(res, Ok(()), "open path {}", path);
    let mut it = iterator_create(&r);
    let mut count: usize = 0;
    loop {
        let next = iterate(&mut it);
        let entry = match next {
            Some(v) => v,
            None => break,
        };
        let fi = entry.0;
        assert!(
            (entry.1 as usize) < expected.len(),
            "extra entry {}",
            fi.path
        );
        let want = &expected[entry.1 as usize];
        assert_eq!(fi.path, want.name);
        assert_eq!(fi.r#type, want.kind);
        if want.method != Method::Unknown {
            assert_eq!(fi.method, want.method, "method {}", want.name);
        }
        assert_eq!(fi.filters, want.filters, "filters {}", want.name);
        assert_eq!(fi.encrypted, want.encrypted, "encrypted {}", want.name);
        match want.kind {
            Entry_Type::Regular => {
                let mut out: Vec<u8> = Vec::new();
                assert!(
                    extract_current_to_dynamic(&mut it, &mut out, Read_Options::default()).is_ok(),
                    "extract {}",
                    want.name
                );
                assert_eq!(out, want.content, "content {}", want.name);
            }
            Entry_Type::Unknown
            | Entry_Type::Directory
            | Entry_Type::Symlink
            | Entry_Type::Hard_Link
            | Entry_Type::Named_Pipe
            | Entry_Type::Character_Device
            | Entry_Type::Block_Device
            | Entry_Type::Anti => {}
        }
        count += 1;
    }
    assert_eq!(count, expected.len(), "member count at {}", path);
    iterator_destroy(&mut it);
    close_reader(&mut r);
}

fn update_temp_dir(tag: &str) -> String {
    let mut path = std::env::temp_dir().join("sevenz_test_");
    path.push(format!("{}_{}", tag, std::process::id()));
    let path = match path.to_str() {
        Some(value) => value.to_string(),
        None => panic!("invalid sevenz temp path"),
    };
    let _ = std::fs::remove_dir_all(&path);
    assert!(std::fs::create_dir_all(&path).is_ok());
    return path;
}

#[test]
fn test_update_path_basic() {
    let text = write_text();
    let random = write_random(30_000, 22);
    let dir = update_temp_dir("update_basic");
    let path = format!("{}/modify.7z", dir);
    let mut before: Vec<Update_Entry> = Vec::new();
    let mut a = update_entry("a.txt", &text);
    a.method = Method::LZMA2;
    before.push(a);
    let mut b = update_entry("b.bin", &random);
    b.method = Method::Store;
    before.push(b);
    let mut c = update_entry("c.txt", &text);
    c.method = Method::PPMd_H;
    before.push(c);
    let mut d = update_entry("d", &[]);
    d.directory = true;
    before.push(d);
    let mut l = update_entry("d/l", &[]);
    l.link = "../a.txt".to_string();
    before.push(l);
    let e = update_entry("e.empty", &[]);
    before.push(e);
    let old = make_archive(&before, Writer_Options::default());
    assert!(std::fs::write(&path, &old).is_ok());

    let mut sw = Writer::default();
    assert!(update_from_path(&mut sw, &path, Writer_Options::default()).is_ok());
    assert!(remove_entry(&mut sw, "a.txt").is_ok());
    assert!(remove_entry(&mut sw, "e.empty").is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let mut expected: Vec<Expect_Entry> = Vec::new();
    let mut i: usize = 1;
    while i < 5 {
        expected.extend(update_expect(&before[i..i + 1]));
        i += 1;
    }
    check_path_entries(&path, &expected, "");

    // Rename and add replacement.
    assert!(std::fs::write(&path, &old).is_ok());
    let mut sw2 = Writer::default();
    assert!(update_from_path(&mut sw2, &path, Writer_Options::default()).is_ok());
    assert!(rename_entry(&mut sw2, "c.txt", "d/c2.txt").is_ok());
    assert_eq!(rename_entry(&mut sw2, "d/l/", "d/link"), Ok(()));
    assert_eq!(rename_entry(&mut sw2, "b.bin", "b.bin"), Ok(()));
    assert_eq!(
        rename_entry(&mut sw2, "/d/l", "d/l2"),
        Err(Error::General(General_Error::Not_Found))
    );
    assert!(write_entry_named(&mut sw2, "c.txt", &random, Entry_Options::default()).is_ok());
    assert!(commit(&mut sw2).is_ok());
    close_writer(&mut sw2);
    let mut renamed: Vec<Update_Entry> = Vec::new();
    let mut j: usize = 0;
    while j < before.len() {
        renamed.push(before[j].clone());
        j += 1;
    }
    // Update_Entry is not Clone; build expected directly.
    let mut want2: Vec<Expect_Entry> = Vec::new();
    let mut ae = update_expect(&before[0..1]);
    want2.append(&mut ae);
    let mut be = update_expect(&before[1..2]);
    want2.append(&mut be);
    let mut ce = update_expect(&before[2..3]);
    ce[0].name = "d/c2.txt".to_string();
    want2.append(&mut ce);
    let mut de = update_expect(&before[3..4]);
    want2.append(&mut de);
    let mut le = update_expect(&before[4..5]);
    le[0].name = "d/link".to_string();
    want2.append(&mut le);
    let mut ee = update_expect(&before[5..6]);
    want2.append(&mut ee);
    let mut ne = expect_entry("c.txt");
    ne.content = random.clone();
    ne.method = Method::LZMA2;
    want2.push(ne);
    check_path_entries(&path, &want2, "");
    let _ = renamed;

    // Remove all leaves the 32-byte empty archive.
    assert!(std::fs::write(&path, &old).is_ok());
    let mut sw3 = Writer::default();
    assert!(update_from_path(&mut sw3, &path, Writer_Options::default()).is_ok());
    let mut k: usize = 0;
    while k < before.len() {
        assert!(remove_entry(&mut sw3, &before[k].name).is_ok());
        k += 1;
    }
    assert!(commit(&mut sw3).is_ok());
    close_writer(&mut sw3);
    let data = fs_read_default(&path);
    assert_eq!(data.len(), 32);

    // Stream append keeps packed streams and is restored on abort.
    let old_for_stream = make_archive(&before[0..2], Writer_Options::default());
    let start = {
        let mut r = Reader::default();
        assert!(open_from_bytes(
            &mut r,
            &old_for_stream,
            Compress_Options::default(),
            Read_Options::default()
        )
        .is_ok());
        let mut s = r.streams.pack_offsets[0];
        let p = r.streams.pack_sizes[0];
        s += p;
        close_reader(&mut r);
        s as usize
    };
    let (shared, mem) = memory_file();
    {
        let mut m = mem.borrow_mut();
        m.data = old_for_stream.clone();
        m.position = 0;
    }
    let mut sw4 = Writer::default();
    assert!(update_from_stream(&mut sw4, Box::new(shared), Writer_Options::default()).is_ok());
    write_updates(&mut sw4, &[update_entry("c.txt", &text)]);
    assert_eq!(
        remove_entry(&mut sw4, "a.txt"),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert!(commit(&mut sw4).is_ok());
    close_writer(&mut sw4);
    let out = mem.borrow().data.clone();
    assert!(out.len() > old_for_stream.len());
    assert_eq!(
        &out[32..start],
        &old_for_stream[32..start],
        "old packed streams stayed"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_write_errors_full() {
    let text = write_text();
    let (stream, mem) = memory_file();
    let mut sw = Writer::default();
    assert!(create_from_stream(&mut sw, Box::new(stream), Writer_Options::default()).is_ok());
    assert_eq!(
        write_entry_named(&mut sw, "", &text, Entry_Options::default()),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Name))
    );
    assert_eq!(
        write_entry_named(&mut sw, "/", &text, Entry_Options::default()),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Name))
    );
    assert_eq!(
        write_entry_named(&mut sw, "./", &text, Entry_Options::default()),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Name))
    );
    assert_eq!(
        write_entry_named(&mut sw, ".", &text, Entry_Options::default()),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Name))
    );
    let zero_name = b"a\0b".to_vec();
    let mut zfi = File_Info::default();
    zfi.raw_path = zero_name.clone();
    zfi.r#type = Entry_Type::Regular;
    assert_eq!(
        write_entry_info(
            &mut sw,
            zfi,
            Entry_Data::Bytes(&text),
            Entry_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Name))
    );
    assert_eq!(
        write_entry_named(&mut sw, "../x", &text, Entry_Options::default()),
        Err(Error::General(General_Error::Unsafe_Path))
    );
    assert_eq!(
        write_entry_named(&mut sw, "a/../b", &text, Entry_Options::default()),
        Err(Error::General(General_Error::Unsafe_Path))
    );
    let bad_methods = [
        Method::Implode,
        Method::PPMd_I,
        Method::XZ,
        Method::LZ4,
        Method::Shrink,
    ];
    let mut bi: usize = 0;
    while bi < bad_methods.len() {
        let mut op = Entry_Options::default();
        op.method = bad_methods[bi];
        assert_eq!(
            write_entry_named(&mut sw, "x", &text, op),
            Err(Error::General(General_Error::Unsupported_Method))
        );
        bi += 1;
    }
    let types = [Entry_Type::Named_Pipe, Entry_Type::Hard_Link];
    let mut ti: usize = 0;
    while ti < types.len() {
        let mut fi = File_Info::default();
        fi.path = "p".to_string();
        fi.r#type = types[ti];
        assert_eq!(
            write_entry_info(&mut sw, fi, Entry_Data::None, Entry_Options::default()),
            Err(Error::General(General_Error::Unsupported_Entry))
        );
        ti += 1;
    }
    let mut dfi = File_Info::default();
    dfi.path = "d".to_string();
    dfi.r#type = Entry_Type::Directory;
    assert_eq!(
        write_entry_info(
            &mut sw,
            dfi,
            Entry_Data::Bytes(&text),
            Entry_Options::default()
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut lfi = File_Info::default();
    lfi.path = "l".to_string();
    lfi.r#type = Entry_Type::Symlink;
    assert_eq!(
        write_entry_info(&mut sw, lfi, Entry_Data::None, Entry_Options::default()),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let long_target = vec![b't'; 4097];
    let mut lfi2 = File_Info::default();
    lfi2.path = "l".to_string();
    lfi2.r#type = Entry_Type::Symlink;
    lfi2.link_target = String::from_utf8_lossy(&long_target).into_owned();
    assert_eq!(
        write_entry_info(&mut sw, lfi2, Entry_Data::None, Entry_Options::default()),
        Err(Error::General(General_Error::Limit_Exceeded))
    );
    let mut bad_lzma = lzma::level_options(lzma::Level::Default);
    bad_lzma.lc = 4;
    bad_lzma.lp = 1;
    let mut opb = Entry_Options::default();
    opb.lzma = Some(bad_lzma);
    assert_eq!(
        write_entry_named(&mut sw, "x", &text, opb),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut opl = Entry_Options::default();
    opl.method = Method::LZMA;
    opl.lzma = Some(bad_lzma);
    assert_eq!(write_entry_named(&mut sw, "x", &text, opl), Ok(()));
    let mut opp_i = Entry_Options::default();
    opp_i.method = Method::PPMd_H;
    opp_i.ppmd = Some(ppmd::Properties {
        variant: ppmd::Variant::I,
        order: 6,
        mem_size: 1 << 24,
        restore: ppmd::Restore_Method::Restart,
    });
    assert_eq!(
        write_entry_named(&mut sw, "x", &text, opp_i),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut opp_o = Entry_Options::default();
    opp_o.method = Method::PPMd_H;
    opp_o.ppmd = Some(ppmd::Properties {
        variant: ppmd::Variant::H,
        order: 1,
        mem_size: 1 << 24,
        restore: ppmd::Restore_Method::Restart,
    });
    assert_eq!(
        write_entry_named(&mut sw, "x", &text, opp_o),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut opf = Entry_Options::default();
    opf.filter = Filter_Choice::Delta;
    opf.delta_distance = 257;
    assert_eq!(
        write_entry_named(&mut sw, "x", &text, opf),
        Err(Error::General(General_Error::Incompatible_Options))
    );

    let short = Shared_Memory(Rc::new(RefCell::new(Memory_File {
        data: text[..5].to_vec(),
        position: 0,
        seekable: true,
    })));
    let mut sfi = File_Info::default();
    sfi.path = "short".to_string();
    sfi.r#type = Entry_Type::Regular;
    sfi.size = 10;
    let mut sr = short.clone();
    assert_eq!(
        write_entry_info(
            &mut sw,
            sfi,
            Entry_Data::Reader(&mut sr),
            Entry_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Size_Mismatch))
    );
    let long = Shared_Memory(Rc::new(RefCell::new(Memory_File {
        data: text.clone(),
        position: 0,
        seekable: true,
    })));
    let mut lfi3 = File_Info::default();
    lfi3.path = "long".to_string();
    lfi3.r#type = Entry_Type::Regular;
    lfi3.size = 10;
    let mut lr = long.clone();
    assert_eq!(
        write_entry_info(
            &mut sw,
            lfi3,
            Entry_Data::Reader(&mut lr),
            Entry_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Size_Mismatch))
    );
    let none = Shared_Memory(Rc::new(RefCell::new(Memory_File {
        data: Vec::new(),
        position: 0,
        seekable: true,
    })));
    let mut nfi = File_Info::default();
    nfi.path = "none".to_string();
    nfi.r#type = Entry_Type::Regular;
    nfi.size = 10;
    let mut nr = none.clone();
    assert_eq!(
        write_entry_info(
            &mut sw,
            nfi,
            Entry_Data::Reader(&mut nr),
            Entry_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Size_Mismatch))
    );
    assert_eq!(
        write_entry_named(&mut sw, "ok.txt", &text, Entry_Options::default()),
        Ok(())
    );
    let huge = Shared_Memory(Rc::new(RefCell::new(Memory_File {
        data: text[..5].to_vec(),
        position: 0,
        seekable: true,
    })));
    let mut hfi = File_Info::default();
    hfi.path = "huge".to_string();
    hfi.r#type = Entry_Type::Regular;
    hfi.size = 32 << 20;
    let mut hr = huge.clone();
    let mut opstore = Entry_Options::default();
    opstore.method = Method::Store;
    assert_eq!(
        write_entry_info(&mut sw, hfi, Entry_Data::Reader(&mut hr), opstore),
        Err(Error::SevenZ(SevenZ_Error::Size_Mismatch))
    );
    assert_eq!(
        write_entry_named(&mut sw, "after.txt", &text, Entry_Options::default()),
        Err(Error::SevenZ(SevenZ_Error::Size_Mismatch))
    );
    assert_eq!(
        commit(&mut sw),
        Err(Error::SevenZ(SevenZ_Error::Size_Mismatch))
    );
    close_writer(&mut sw);

    // Bad create options.
    let (badstream, badmem) = memory_file();
    let mut bad = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut bad,
            Box::new(badstream),
            Writer_Options {
                method: Method::Implode,
                ..Writer_Options::default()
            }
        ),
        Err(Error::General(General_Error::Unsupported_Method))
    );
    let (bs2, _) = memory_file();
    assert_eq!(
        create_from_stream(
            &mut bad,
            Box::new(bs2),
            Writer_Options {
                solid_size: -1,
                ..Writer_Options::default()
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let (bs3, _) = memory_file();
    assert_eq!(
        create_from_stream(
            &mut bad,
            Box::new(bs3),
            Writer_Options {
                delta_distance: -1,
                filter: Filter_Choice::Delta,
                ..Writer_Options::default()
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let pipe_shared = Shared_Memory(Rc::new(RefCell::new(Memory_File {
        data: Vec::new(),
        position: 0,
        seekable: false,
    })));
    let pipe_mem = pipe_shared.clone();
    assert_eq!(
        create_from_stream(&mut bad, Box::new(pipe_mem), Writer_Options::default()),
        Err(Error::General(General_Error::Not_Seekable))
    );
    let _ = badmem;

    // BCJ2 memory limit on Store.
    let (others, othermem) = memory_file();
    let mut limited = Writer::default();
    let small = Writer_Options {
        method: Method::Store,
        filter: Filter_Choice::BCJ2,
        options: Compress_Options {
            max_memory: 64 << 10,
            ..Compress_Options::default()
        },
        ..Writer_Options::default()
    };
    assert!(create_from_stream(&mut limited, Box::new(others), small).is_ok());
    let big = write_random(32 << 10, 5);
    assert_eq!(
        write_entry_named(&mut limited, "big", &big, Entry_Options::default()),
        Err(Error::compress(
            Compress_General_Error::Memory_Limit_Exceeded
        ))
    );
    let known = Shared_Memory(Rc::new(RefCell::new(Memory_File {
        data: big.clone(),
        position: 0,
        seekable: true,
    })));
    let mut kfi = File_Info::default();
    kfi.path = "big".to_string();
    kfi.r#type = Entry_Type::Regular;
    kfi.size = big.len() as i64;
    let mut kr = known.clone();
    assert_eq!(
        write_entry_info(
            &mut limited,
            kfi,
            Entry_Data::Reader(&mut kr),
            Entry_Options::default()
        ),
        Err(Error::compress(
            Compress_General_Error::Memory_Limit_Exceeded
        ))
    );
    assert_eq!(known.0.borrow().position, 1 << 14);
    let unknown = Non_Seekable {
        inner: Shared_Memory(Rc::new(RefCell::new(Memory_File {
            data: big.clone(),
            position: 0,
            seekable: true,
        }))),
    };
    let mut ufi = File_Info::default();
    ufi.path = "big".to_string();
    ufi.r#type = Entry_Type::Regular;
    ufi.size = -1;
    let mut ur = unknown;
    assert_eq!(
        write_entry_info(
            &mut limited,
            ufi,
            Entry_Data::Reader(&mut ur),
            Entry_Options::default()
        ),
        Err(Error::compress(
            Compress_General_Error::Memory_Limit_Exceeded
        ))
    );
    assert_eq!(
        write_entry_named(
            &mut limited,
            "small",
            &big[..1000],
            Entry_Options::default()
        ),
        Ok(())
    );
    assert_eq!(commit(&mut limited), Ok(()));
    close_writer(&mut limited);
    let odata = othermem.borrow().data.clone();
    let mut expected2: Vec<Expect_Entry> = Vec::new();
    let mut e = expect_entry("small");
    e.content = big[..1000].to_vec();
    e.method = Method::Store;
    e.filters = Filters::BCJ2;
    expected2.push(e);
    check_written(&odata, &expected2, "");

    // Tight encoder memory limit.
    let (tstream, tmem) = memory_file();
    let mut tightw = Writer::default();
    let tight = Writer_Options {
        solid: true,
        filter: Filter_Choice::BCJ2,
        options: Compress_Options {
            max_memory: 128 << 10,
            ..Compress_Options::default()
        },
        ..Writer_Options::default()
    };
    assert!(create_from_stream(&mut tightw, Box::new(tstream), tight).is_ok());
    assert_eq!(
        write_entry_named(&mut tightw, "a", &text[..1000], Entry_Options::default()),
        Err(Error::compress(
            Compress_General_Error::Memory_Limit_Exceeded
        ))
    );
    assert!(tightw.err.is_none());
    assert_eq!(commit(&mut tightw), Ok(()));
    close_writer(&mut tightw);
    let te = Vec::new();
    let td = tmem.borrow().data.clone();
    check_written(&td, &te, "");

    // Split solid BCJ2 store.
    let (sstream, smem) = memory_file();
    let mut splitw = Writer::default();
    let split = Writer_Options {
        method: Method::Store,
        filter: Filter_Choice::BCJ2,
        solid: true,
        solid_size: 1 << 20,
        options: Compress_Options {
            max_memory: 64 << 10,
            ..Compress_Options::default()
        },
        ..Writer_Options::default()
    };
    assert!(create_from_stream(&mut splitw, Box::new(sstream), split).is_ok());
    let one = write_random(10 << 10, 6);
    let two = write_random(10 << 10, 7);
    assert_eq!(
        write_entry_named(&mut splitw, "one", &one, Entry_Options::default()),
        Ok(())
    );
    assert_eq!(
        write_entry_named(&mut splitw, "two", &two, Entry_Options::default()),
        Ok(())
    );
    assert_eq!(commit(&mut splitw), Ok(()));
    close_writer(&mut splitw);
    let sdata = smem.borrow().data.clone();
    let mut se: Vec<Expect_Entry> = Vec::new();
    let mut s1 = expect_entry("one");
    s1.content = one.clone();
    s1.method = Method::Store;
    s1.filters = Filters::BCJ2;
    se.push(s1);
    let mut s2 = expect_entry("two");
    s2.content = two.clone();
    s2.method = Method::Store;
    s2.filters = Filters::BCJ2;
    se.push(s2);
    check_written(&sdata, &se, "");

    // After commit.
    let (fstream, fmem) = memory_file();
    let mut done = Writer::default();
    assert!(create_from_stream(&mut done, Box::new(fstream), Writer_Options::default()).is_ok());
    assert_eq!(
        write_entry_named(&mut done, "a.txt", &text, Entry_Options::default()),
        Ok(())
    );
    assert_eq!(commit(&mut done), Ok(()));
    assert_eq!(commit(&mut done), Ok(()));
    assert_eq!(
        write_entry_named(&mut done, "b.txt", &text, Entry_Options::default()),
        Err(Error::Io(Io_Error::Closed))
    );
    close_writer(&mut done);
    let fdata = fmem.borrow().data.clone();
    let mut fe: Vec<Expect_Entry> = Vec::new();
    let mut fa = expect_entry("a.txt");
    fa.content = text.clone();
    fa.method = Method::LZMA2;
    fe.push(fa);
    check_written(&fdata, &fe, "");
}

#[test]
fn test_write_path_and_directory() {
    let text = write_text();
    let dir = update_temp_dir("write_path");
    let path = format!("{}/made.7z", dir);
    let mut no_sync_i: usize = 0;
    while no_sync_i < 2 {
        let opts = Writer_Options {
            no_sync: no_sync_i == 1,
            ..Writer_Options::default()
        };
        let mut sw = Writer::default();
        assert!(create_from_path(&mut sw, &path, opts).is_ok());
        assert!(write_entry_named(&mut sw, "text.txt", &text, Entry_Options::default()).is_ok());
        assert!(commit(&mut sw).is_ok());
        close_writer(&mut sw);
        let mut r = Reader::default();
        assert!(open_from_path(
            &mut r,
            &path,
            Compress_Options::default(),
            Read_Options::default()
        )
        .is_ok());
        let fi = find_default(&r, "text.txt");
        assert_eq!(fi.size, text.len() as i64);
        let mut out: Vec<u8> = Vec::new();
        assert!(extract_to_dynamic(&mut r, fi.handle, &mut out, Read_Options::default()).is_ok());
        assert_eq!(out, text);
        close_reader(&mut r);
        no_sync_i += 1;
    }
    // Uncommitted create removes temp.
    let dropped = format!("{}/dropped.7z", dir);
    let dropped_temp = format!("{}-temp", dropped);
    let mut sw = Writer::default();
    assert!(create_from_path(&mut sw, &dropped, Writer_Options::default()).is_ok());
    assert!(write_entry_named(&mut sw, "text.txt", &text, Entry_Options::default()).is_ok());
    assert!(!std::path::Path::new(&dropped).exists());
    assert!(std::path::Path::new(&dropped_temp).exists());
    close_writer(&mut sw);
    assert!(!std::path::Path::new(&dropped).exists());
    assert!(!std::path::Path::new(&dropped_temp).exists());

    // Prefix preserved.
    let (stream, mem) = memory_file();
    {
        let mut m = mem.borrow_mut();
        let mut i: u8 = 0;
        while i < 123 {
            m.data.push(i);
            i = i.wrapping_add(1);
        }
        m.position = m.data.len() as i64;
    }
    let mut pw = Writer::default();
    assert!(create_from_stream(&mut pw, Box::new(stream), Writer_Options::default()).is_ok());
    assert!(write_entry_named(&mut pw, "text.txt", &text, Entry_Options::default()).is_ok());
    assert!(commit(&mut pw).is_ok());
    close_writer(&mut pw);
    let mdata = mem.borrow().data.clone();
    let mut i: usize = 0;
    while i < 123 {
        assert_eq!(mdata[i], (i as u8).wrapping_add(0));
        i += 1;
    }
    let mut pe: Vec<Expect_Entry> = Vec::new();
    let mut e = expect_entry("text.txt");
    e.content = text.clone();
    e.method = Method::LZMA2;
    pe.push(e);
    check_written(&mdata[123..], &pe, "");

    // Directory walking and deterministic ordering.
    let root = format!("{}/tree", dir);
    let sub = format!("{}/sub", root);
    let deeper = format!("{}/deeper", sub);
    let emptydir = format!("{}/emptydir", root);
    assert!(std::fs::create_dir_all(&deeper).is_ok());
    assert!(std::fs::create_dir_all(&emptydir).is_ok());
    let random = write_random(20_000, 7);
    let exe = make_pe(0x8664, 8192);
    let wav = make_wav(2, 16, 6000);
    assert!(std::fs::write(format!("{}/z.txt", root), b"alpha").is_ok());
    assert!(std::fs::write(format!("{}/a.exe", root), &exe).is_ok());
    assert!(std::fs::write(format!("{}/b.txt", sub), &text).is_ok());
    assert!(std::fs::write(format!("{}/tone.wav", sub), &wav).is_ok());
    assert!(std::fs::write(format!("{}/c.bin", deeper), &random).is_ok());
    assert!(std::fs::write(format!("{}/d.c", deeper), &text[..100]).is_ok());
    assert!(std::fs::write(format!("{}/zero.txt", root), b"").is_ok());
    let mut has_link = false;
    #[cfg(unix)]
    {
        has_link = std::os::unix::fs::symlink("z.txt", format!("{}/link", root)).is_ok();
    }
    #[cfg(windows)]
    {
        has_link = std::os::windows::fs::symlink_file("z.txt", format!("{}/link", root)).is_ok();
    }

    let cases_opts = [
        Writer_Options {
            solid: true,
            deterministic: true,
            ..Writer_Options::default()
        },
        Writer_Options {
            solid: true,
            deterministic: true,
            solid_order: Solid_Order::Extension,
            ..Writer_Options::default()
        },
        Writer_Options {
            deterministic: true,
            ..Writer_Options::default()
        },
    ];
    let mut ci: usize = 0;
    while ci < 3 {
        let (st, mo) = memory_file();
        let mut w = Writer::default();
        assert!(create_from_stream(&mut w, Box::new(st), cases_opts[ci].clone()).is_ok());
        let res = write_directory(&mut w, &root, "pre/", Entry_Options::default());
        assert!(res.is_ok(), "write_directory case {}: {:?}", ci, res);
        assert!(commit(&mut w).is_ok());
        close_writer(&mut w);
        let out = mo.borrow().data.clone();
        let mut r = Reader::default();
        assert!(
            open_from_bytes(
                &mut r,
                &out,
                Compress_Options::default(),
                Read_Options::default()
            )
            .is_ok(),
            "case {}: open dir",
            ci
        );
        if ci == 0 || ci == 1 {
            assert_eq!(r.streams.folders.len(), 3, "case {}: folders", ci);
        }
        close_reader(&mut r);
        if ci == 0 {
            let mut names: Vec<String> = Vec::new();
            let mut r2 = Reader::default();
            assert!(open_from_bytes(
                &mut r2,
                &out,
                Compress_Options::default(),
                Read_Options::default()
            )
            .is_ok());
            let mut it = iterator_create(&r2);
            loop {
                let next = iterate(&mut it);
                let entry = match next {
                    Some(v) => v,
                    None => break,
                };
                names.push(entry.0.path);
            }
            iterator_destroy(&mut it);
            close_reader(&mut r2);
            let mut expected_order: Vec<&str> = Vec::with_capacity(12);
            expected_order.push("pre");
            expected_order.push("pre/emptydir");
            expected_order.push("pre/sub");
            expected_order.push("pre/sub/deeper");
            expected_order.push("pre/zero.txt");
            if has_link {
                expected_order.push("pre/link");
            }
            expected_order.push("pre/sub/b.txt");
            expected_order.push("pre/sub/deeper/c.bin");
            expected_order.push("pre/sub/deeper/d.c");
            expected_order.push("pre/z.txt");
            expected_order.push("pre/sub/tone.wav");
            expected_order.push("pre/a.exe");
            assert_eq!(names.len(), expected_order.len(), "dir names {:?}", names);
            let mut ni: usize = 0;
            while ni < names.len() {
                assert_eq!(names[ni], expected_order[ni], "dir order index {}", ni);
                ni += 1;
            }
        }
        ci += 1;
    }
    let _ = std::fs::remove_dir_all(&dir);
}

fn data_start_of(data: &[u8]) -> usize {
    let mut r = Reader::default();
    if open_from_bytes(
        &mut r,
        data,
        Compress_Options::default(),
        Read_Options::default(),
    )
    .is_err()
    {
        return 0;
    }
    if r.streams.pack_sizes.is_empty() {
        let n = data.len();
        close_reader(&mut r);
        return n;
    }
    let mut end = r.streams.pack_offsets[0];
    let mut i: usize = 0;
    while i < r.streams.pack_sizes.len() {
        end += r.streams.pack_sizes[i];
        i += 1;
    }
    close_reader(&mut r);
    return end as usize;
}

fn journal_expect(old: &[u8], check_end: usize, start: usize) -> Vec<u8> {
    let n = if check_end < old.len() { 2 } else { 1 };
    let mut tail = if check_end < start + 32 {
        0
    } else {
        check_end - start - 32
    };
    if tail > 64 << 10 {
        tail = 64 << 10;
    }
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"ARCJOURN");
    put_u64(&mut out, old.len() as u64);
    put_u64(&mut out, check_end as u64);
    put_u32(&mut out, tail as u32);
    put_u32(
        &mut out,
        crate::deps::hash::crc32::crc32(&old[check_end - tail..check_end], 0),
    );
    put_u32(&mut out, n as u32);
    let spans = [(start, 32usize), (check_end, old.len() - check_end)];
    let mut i: usize = 0;
    while i < n {
        let s = spans[i];
        put_u64(&mut out, s.0 as u64);
        put_u64(&mut out, s.1 as u64);
        put_u32(
            &mut out,
            crate::deps::hash::crc32::crc32(&old[s.0..s.0 + s.1], 0),
        );
        i += 1;
    }
    let table_crc = crate::deps::hash::crc32::crc32(&out, 0);
    put_u32(&mut out, table_crc);
    i = 0;
    while i < n {
        let s = spans[i];
        out.extend_from_slice(&old[s.0..s.0 + s.1]);
        i += 1;
    }
    return out;
}

#[test]
fn test_update_append_abort_and_journal() {
    let text = write_text();
    let random = write_random(30_000, 21);
    let dir = update_temp_dir("update_append");
    let path = format!("{}/append.7z", dir);
    let journal = format!("{}-journal", path);
    let temp = format!("{}-temp", path);
    let mut before: Vec<Update_Entry> = Vec::new();
    let mut a = update_entry("a.txt", &text);
    a.method = Method::LZMA2;
    before.push(a);
    let mut b = update_entry("b.bin", &random);
    b.method = Method::Store;
    before.push(b);
    let mut d = update_entry("d", &[]);
    d.directory = true;
    before.push(d);
    let e = update_entry("empty", &[]);
    before.push(e);
    let old = make_archive(&before, Writer_Options::default());
    assert!(std::fs::write(&path, &old).is_ok());

    // Unchanged update is a no-op byte for byte.
    let mut sw = Writer::default();
    assert!(update_from_path(&mut sw, &path, Writer_Options::default()).is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let same = fs_read_default(&path);
    assert_eq!(same, old, "unchanged update changed archive");
    let opt = Writer_Options {
        deterministic: true,
        ..Writer_Options::default()
    };
    let mut sw_d = Writer::default();
    // Deterministic options are allowed; content stays unchanged.
    assert!(update_from_path(&mut sw_d, &path, opt).is_ok());
    close_writer(&mut sw_d);
    let same2 = fs_read_default(&path);
    assert_eq!(same2, old, "uncommitted update changed archive");

    // Abort after writing creates and removes a journal, then restores old.
    let record = journal_expect(&old, data_start_of(&old), 0);
    let mut sw2 = Writer::default();
    assert!(update_from_path(&mut sw2, &path, Writer_Options::default()).is_ok());
    assert!(!std::path::Path::new(&journal).exists());
    let mut added = update_entry("new.bin", &random);
    added.method = Method::Store;
    write_updates(&mut sw2, &[added.clone()]);
    let journal_data = fs_read_default(&journal);
    assert_eq!(journal_data, record, "journal mismatch");
    close_writer(&mut sw2);
    let restored = fs_read_default(&path);
    assert_eq!(restored, old, "aborted update did not restore archive");
    assert!(!std::path::Path::new(&journal).exists());
    assert!(!std::path::Path::new(&temp).exists());

    // Commit append preserves old packed streams and adds a folder.
    let mut sw3 = Writer::default();
    assert!(update_from_path(&mut sw3, &path, Writer_Options::default()).is_ok());
    write_updates(&mut sw3, &[added.clone()]);
    assert!(write_anti_item(&mut sw3, "gone.txt", false).is_ok());
    assert!(commit(&mut sw3).is_ok());
    close_writer(&mut sw3);
    let appended = fs_read_default(&path);
    let start = data_start_of(&old);
    assert!(appended.len() > old.len());
    assert_eq!(
        &appended[32..start],
        &old[32..start],
        "old packed streams moved"
    );
    let mut want = update_expect(&before);
    want.extend(update_expect(&[added]));
    let mut anti = expect_entry("gone.txt");
    anti.kind = Entry_Type::Anti;
    want.push(anti);
    check_path_entries(&path, &want, "");

    // Crash recovery from a fabricated journal.
    let mut crash = old.clone();
    // Pretend the header region was overwritten and one byte of the start header too.
    let ds = data_start_of(&old);
    if ds < crash.len() {
        crash[ds] ^= 0xff;
    }
    crash[12] ^= 0x55;
    assert!(std::fs::write(&path, &crash).is_ok());
    assert!(std::fs::write(&journal, &record).is_ok());
    // A reader sees the committed old state through the journal overlay.
    check_path_entries(&path, &update_expect(&before), "");
    assert!(std::path::Path::new(&journal).exists());
    // update recovers then clears the journal.
    let mut sw4 = Writer::default();
    assert!(update_from_path(&mut sw4, &path, Writer_Options::default()).is_ok());
    assert!(!std::path::Path::new(&journal).exists());
    close_writer(&mut sw4);
    let recovered = fs_read_default(&path);
    assert_eq!(recovered, old, "journal recovery failed");

    // Leftover temp is cleared by update.
    assert!(std::fs::write(&temp, b"junk").is_ok());
    assert!(std::fs::write(&path, &old).is_ok());
    let mut sw5 = Writer::default();
    assert!(update_from_path(&mut sw5, &path, Writer_Options::default()).is_ok());
    assert!(!std::path::Path::new(&temp).exists());
    close_writer(&mut sw5);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_update_replace_repack_and_errors() {
    let text = write_text();
    let random = write_random(9_000, 24);
    let dir = update_temp_dir("update_repack");
    let path = format!("{}/repack.7z", dir);

    let mut before: Vec<Update_Entry> = Vec::new();
    let mut a = update_entry("a.txt", &text);
    a.method = Method::LZMA;
    before.push(a);
    let mut b = update_entry("b.bin", &random);
    b.method = Method::LZMA;
    before.push(b);
    let mut c = update_entry("c.txt", &text);
    c.method = Method::LZMA;
    before.push(c);
    let mut d = update_entry("d", &[]);
    d.directory = true;
    before.push(d);
    let old = make_archive(&before, Writer_Options::default());
    assert!(std::fs::write(&path, &old).is_ok());

    // Replace member and add (non-solid old entries, kept in slot order then new).
    let mut sw = Writer::default();
    assert!(update_from_path(&mut sw, &path, Writer_Options::default()).is_ok());
    let dup = Entry_Options::default();
    assert_eq!(
        write_entry_named(&mut sw, "b.bin", &text, dup),
        Err(Error::General(General_Error::Exists))
    );
    let mut rep = Entry_Options::default();
    rep.replace = true;
    assert!(write_entry_named(&mut sw, "b.bin", &text, rep.clone()).is_ok());
    assert_eq!(
        write_entry_named(&mut sw, "b.bin", &text, rep.clone()),
        Err(Error::General(General_Error::Exists))
    );
    assert!(write_entry_named(&mut sw, "new.txt", &text, rep.clone()).is_ok());
    assert_eq!(
        write_entry_named(&mut sw, "new.txt", &text, rep.clone()),
        Err(Error::General(General_Error::Exists))
    );
    assert!(write_anti_item(&mut sw, "new.txt", false).is_err());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let e = update_expect(&before);
    let mut want: Vec<Expect_Entry> = Vec::new();
    want.push(e[0].clone());
    want.push(e[2].clone());
    want.push(e[3].clone());
    let mut newb = expect_entry("b.bin");
    newb.content = text.clone();
    newb.method = Method::LZMA2;
    want.push(newb);
    let mut newf = expect_entry("new.txt");
    newf.content = text.clone();
    newf.method = Method::LZMA2;
    want.push(newf);
    check_path_entries(&path, &want, "");

    // Solid old folder repack after removing one member; directory (no stream) stays first in slot order, then the re-encoded survivors.
    let solid_old = make_archive(
        &before,
        Writer_Options {
            solid: true,
            ..Writer_Options::default()
        },
    );
    assert_eq!(count_folders(&solid_old, ""), 1, "initial solid folder");
    assert!(std::fs::write(&path, &solid_old).is_ok());
    let mut sw2 = Writer::default();
    assert!(update_from_path(&mut sw2, &path, Writer_Options::default()).is_ok());
    assert!(remove_entry(&mut sw2, "b.bin").is_ok());
    assert!(commit(&mut sw2).is_ok());
    close_writer(&mut sw2);
    let keep_e = update_expect(&before);
    let mut want2: Vec<Expect_Entry> = Vec::new();
    want2.push(keep_e[3].clone());
    let mut aa = update_expect(&before[0..1]);
    want2.push(aa.remove(0));
    let mut cc = update_expect(&before[2..3]);
    want2.push(cc.remove(0));
    check_path_entries(&path, &want2, "");
    let repacked = fs_read_default(&path);
    assert_eq!(count_folders(&repacked, ""), 1, "repack should stay solid");

    // Encrypted solid folder repack without password fails and leaves archive alone.
    let mut enc_before: Vec<Update_Entry> = Vec::new();
    let mut ea = update_entry("a.txt", &text);
    ea.method = Method::LZMA;
    enc_before.push(ea);
    let mut eb = update_entry("b.txt", &text);
    eb.method = Method::LZMA;
    enc_before.push(eb);
    let encoped = make_archive(
        &enc_before,
        Writer_Options {
            solid: true,
            password: WRITE_PASSWORD.to_string(),
            kdf_power: 1,
            unencrypted_header: true,
            ..Writer_Options::default()
        },
    );
    assert!(std::fs::write(&path, &encoped).is_ok());
    let mut sw3 = Writer::default();
    assert!(update_from_path(&mut sw3, &path, Writer_Options::default()).is_ok());
    assert!(remove_entry(&mut sw3, "a.txt").is_ok());
    let cerr = commit(&mut sw3);
    assert_eq!(
        cerr,
        Err(Error::General(General_Error::Encrypted)),
        "encrypted repack error"
    );
    close_writer(&mut sw3);
    let after = fs_read_default(&path);
    assert_eq!(after, encoped, "failed encrypted repack modified archive");

    let _ = std::fs::remove_dir_all(&dir);
}

fn sfx_build(head: &[u8], size: usize, plain: &[u8]) -> Vec<u8> {
    let mut data = vec![0u8; size + plain.len()];
    let mut i: usize = 0;
    while i < size {
        data[i] = (i * 7 + i / 13) as u8;
        i += 1;
    }
    let copy_n = if head.len() < size { head.len() } else { size };
    i = 0;
    while i < copy_n {
        data[i] = head[i];
        i += 1;
    }
    if size >= 64 {
        let mid = size / 2;
        let mut k: usize = 0;
        while k < 6 {
            data[mid + k] = crate::format::SIGNATURE[k];
            k += 1;
        }
    }
    i = 0;
    while i < plain.len() {
        data[size + i] = plain[i];
        i += 1;
    }
    return data;
}

fn sfx_start(b: &mut [u8], version: u8, next_offset: u64, next_size: u64) {
    let mut k: usize = 0;
    while k < 6 {
        b[k] = crate::format::SIGNATURE[k];
        k += 1;
    }
    b[6] = version;
    b[7] = 4;
    crate::crypto::put_u64_slice(&mut b[12..], next_offset);
    crate::crypto::put_u64_slice(&mut b[20..], next_size);
    crate::crypto::put_u32_slice(&mut b[28..], 0);
    let crc = crate::deps::hash::crc32::crc32(&b[12..32], 0);
    crate::crypto::put_u32_slice(&mut b[8..], crc);
    return;
}

#[test]
fn test_sfx_stubs_decoys_rejects() {
    let elf_head: &[u8] = b"\x7fELF\x02\x01\x01";
    let macho_head: &[u8] = b"\xcf\xfa\xed\xfe";
    let mz_head: &[u8] = b"MZ\x90\x00";
    let text = write_text();
    let mut entries: Vec<Update_Entry> = Vec::new();
    let mut a = update_entry("a.txt", &text);
    a.method = Method::LZMA2;
    entries.push(a);
    let mut d = update_entry("d", &[]);
    d.directory = true;
    entries.push(d);
    let plain = make_archive(&entries, Writer_Options::default());
    let want = update_expect(&entries);

    let stubs: [(&[u8], usize); 7] = [
        (b"MZ", 2),
        (macho_head, 4),
        (elf_head, 1000),
        (mz_head, (64 * 1024) as usize - 10),
        (elf_head, 64 * 1024 as usize),
        (macho_head, 64 * 1024 as usize + 1),
        (mz_head, (SFX_SEARCH_MAX as usize) - 1),
    ];
    let mut si: usize = 0;
    while si < stubs.len() {
        let data = sfx_build(stubs[si].0, stubs[si].1, &plain);
        let mut r = Reader::default();
        let res = open_from_bytes(
            &mut r,
            &data,
            Compress_Options::default(),
            Read_Options::default(),
        );
        assert!(res.is_ok(), "stub {} open: {:?}", si, res);
        assert_eq!(r.base, stubs[si].1 as i64, "stub {} base", si);
        close_reader(&mut r);
        let mut out_r = Reader::default();
        assert!(open_from_bytes(
            &mut out_r,
            &data,
            Compress_Options::default(),
            Read_Options::default()
        )
        .is_ok());
        let mut it = iterator_create(&out_r);
        let mut count: usize = 0;
        loop {
            let next = iterate(&mut it);
            let entry = match next {
                Some(v) => v,
                None => break,
            };
            let fi = entry.0;
            if fi.r#type == Entry_Type::Regular {
                let mut out: Vec<u8> = Vec::new();
                assert!(
                    extract_current_to_dynamic(&mut it, &mut out, Read_Options::default()).is_ok()
                );
                assert_eq!(out, want[entry.1 as usize].content);
            }
            count += 1;
        }
        assert_eq!(count, entries.len());
        iterator_destroy(&mut it);
        close_reader(&mut out_r);
        si += 1;
    }

    // Decoy signature headers inside the stub must not win.
    let entries2 = vec![update_entry("a.txt", &text)];
    let plain2 = make_archive(&entries2, Writer_Options::default());
    let data = sfx_build(mz_head, 1024, &plain2);
    let available = data.len() as u64 - 300 - 32;
    let mut d1 = data.clone();
    sfx_start(&mut d1[100..], 1, 0, 0);
    let mut d2 = data.clone();
    sfx_start(&mut d2[200..], 0, 5, 0);
    let mut d3 = data.clone();
    sfx_start(&mut d3[300..], 0, available - 10, 11);
    let mut d4 = data.clone();
    sfx_start(&mut d4[400..], 0, 1 << 40, 1);
    let mut d5 = data.clone();
    sfx_start(&mut d5[500..], 0, 0, 0);
    d5[500 + 8] ^= 1;
    let decoys = [d1, d2, d3, d4, d5];
    let mut di: usize = 0;
    while di < decoys.len() {
        let mut r = Reader::default();
        let res = open_from_bytes(
            &mut r,
            &decoys[di],
            Compress_Options::default(),
            Read_Options::default(),
        );
        assert!(res.is_ok(), "decoy {}: {:?}", di, res);
        assert_eq!(r.base, 1024);
        close_reader(&mut r);
        di += 1;
    }

    // Rejected stubs.
    let damaged = sfx_build(macho_head, 1000, &plain2);
    let mut damaged2 = damaged.clone();
    damaged2[1000 + 20] ^= 1;
    let rejects: [Vec<u8>; 5] = [
        sfx_build(b"Not an executable", 1000, &plain2),
        sfx_build(elf_head, SFX_SEARCH_MAX as usize, &plain2),
        sfx_build(mz_head, 5000, &[]),
        sfx_build(b"MZ", 2, &[]),
        damaged2,
    ];
    let mut ri: usize = 0;
    while ri < rejects.len() {
        let mut r = Reader::default();
        let err = open_from_bytes(
            &mut r,
            &rejects[ri],
            Compress_Options::default(),
            Read_Options::default(),
        );
        assert_eq!(
            err,
            Err(Error::SevenZ(SevenZ_Error::Invalid_Signature)),
            "reject {}",
            ri
        );
        ri += 1;
    }
    let mut broken = sfx_build(elf_head, 1000, &plain2);
    let last = broken.len() - 3;
    broken[last] ^= 1;
    let mut r = Reader::default();
    let err = open_from_bytes(
        &mut r,
        &broken,
        Compress_Options::default(),
        Read_Options::default(),
    );
    assert_eq!(err, Err(Error::SevenZ(SevenZ_Error::Header_CRC_Mismatch)));

    // Path SFX update keeps stub and old packed streams.
    let dir = update_temp_dir("sfx");
    let path = format!("{}/sfx.exe", dir);
    let stub: usize = 5000;
    let base_archive = make_archive(
        &[
            update_entry("a.txt", &text),
            update_entry("b.bin", &write_random(30_000, 31)),
        ],
        Writer_Options::default(),
    );
    let old = sfx_build(elf_head, stub, &base_archive);
    assert!(std::fs::write(&path, &old).is_ok());
    let start = data_start_of(&base_archive);
    let mut sw = Writer::default();
    assert!(update_from_path(&mut sw, &path, Writer_Options::default()).is_ok());
    let mut added = update_entry("c.txt", &text);
    added.method = Method::PPMd_H;
    write_updates(&mut sw, &[added.clone()]);
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let data = fs_read_default(&path);
    assert!(data.len() > stub);
    assert_eq!(&data[..stub], &old[..stub], "stub changed");
    assert_eq!(
        &data[stub + 32..stub + start],
        &old[stub + 32..stub + start],
        "old packed streams moved"
    );
    let mut want_entries: Vec<Expect_Entry>;
    let mut base_entries = vec![
        {
            let mut e = update_entry("a.txt", &text);
            e.method = Method::Unknown;
            e
        },
        {
            let mut e = update_entry("b.bin", &write_random(30_000, 31));
            e.method = Method::Unknown;
            e
        },
    ];
    base_entries[0].content = text.clone();
    base_entries[1].content = write_random(30_000, 31);
    want_entries = update_expect(&base_entries);
    let add_e = update_expect(&[added]);
    let mut ei: usize = 0;
    while ei < add_e.len() {
        want_entries.push(add_e[ei].clone());
        ei += 1;
    }
    // check via open_from_path
    let mut r = Reader::default();
    assert!(open_from_path(
        &mut r,
        &path,
        Compress_Options::default(),
        Read_Options::default()
    )
    .is_ok());
    let mut it = iterator_create(&r);
    let mut seen: usize = 0;
    loop {
        let next = iterate(&mut it);
        let entry = match next {
            Some(v) => v,
            None => break,
        };
        let fi = entry.0;
        assert_eq!(fi.path, want_entries[entry.1 as usize].name);
        if fi.r#type == Entry_Type::Regular {
            let mut out: Vec<u8> = Vec::new();
            assert!(extract_current_to_dynamic(&mut it, &mut out, Read_Options::default()).is_ok());
            assert_eq!(out, want_entries[entry.1 as usize].content);
        }
        seen += 1;
    }
    assert_eq!(seen, want_entries.len());
    iterator_destroy(&mut it);
    close_reader(&mut r);
    let _ = std::fs::remove_dir_all(&dir);
}

#[derive(Clone)]
struct Archive_Spec {
    packed: Vec<u8>,
    unpack_size: u64,
    coder: Vec<u8>,
    folder_crc: Option<u32>,
    file_crc: Option<u32>,
    name: String,
    file_count: u64,
    depth: i32,
    header_crc: Option<u32>,
    header_size: u64,
    coder_bytes: Option<Vec<u8>>,
    pack_sizes: Vec<u64>,
    streams: Vec<u64>,
    pack_pos: u64,
    unpack_tail: Vec<u8>,
    file_props: Vec<u8>,
    names: Vec<u8>,
    after_files: Vec<u8>,
    header_tail: Vec<u8>,
    coders: u64,
    coder_sizes: Vec<u64>,
}

impl Default for Archive_Spec {
    fn default() -> Self {
        return Archive_Spec {
            packed: Vec::new(),
            unpack_size: 0,
            coder: Vec::new(),
            folder_crc: None,
            file_crc: None,
            name: String::new(),
            file_count: 0,
            depth: 0,
            header_crc: None,
            header_size: 0,
            coder_bytes: None,
            pack_sizes: Vec::new(),
            streams: Vec::new(),
            pack_pos: 0,
            unpack_tail: Vec::new(),
            file_props: Vec::new(),
            names: Vec::new(),
            after_files: Vec::new(),
            header_tail: Vec::new(),
            coders: 0,
            coder_sizes: Vec::new(),
        };
    }
}

fn put_number(b: &mut Vec<u8>, v: u64) {
    if v < 0x80 {
        b.push(v as u8);
        return;
    }
    b.push(0xFF);
    let mut i: u32 = 0;
    while i < 8 {
        b.push((v >> (8 * i)) as u8);
        i += 1;
    }
    return;
}

fn put_u32_t(b: &mut Vec<u8>, v: u32) {
    put_u32(b, v);
    return;
}

fn put_u64_t(b: &mut Vec<u8>, v: u64) {
    put_u64(b, v);
    return;
}

fn build_archive(spec: &Archive_Spec) -> Vec<u8> {
    let mut header: Vec<u8> = Vec::new();
    let mut pack_sizes = spec.pack_sizes.clone();
    if pack_sizes.is_empty() {
        pack_sizes.push(spec.packed.len() as u64);
    }
    header.extend_from_slice(&[0x01, 0x04, 0x06]);
    put_number(&mut header, spec.pack_pos);
    put_number(&mut header, pack_sizes.len() as u64);
    header.push(0x09);
    let mut pi: usize = 0;
    while pi < pack_sizes.len() {
        put_number(&mut header, pack_sizes[pi]);
        pi += 1;
    }
    header.extend_from_slice(&[0x00, 0x07, 0x0B]);
    put_number(&mut header, 1);
    header.push(0x00);
    let coders = if spec.coders == 0 { 1 } else { spec.coders };
    put_number(&mut header, coders);
    match &spec.coder_bytes {
        Some(bytes) => header.extend_from_slice(bytes),
        None => {
            header.push(spec.coder.len() as u8);
            header.extend_from_slice(&spec.coder);
        }
    }
    if pack_sizes.len() > 1 {
        let mut i: usize = 0;
        while i < pack_sizes.len() {
            put_number(&mut header, i as u64);
            i += 1;
        }
    }
    header.push(0x0C);
    if !spec.coder_sizes.is_empty() {
        let mut i: usize = 0;
        while i < spec.coder_sizes.len() {
            put_number(&mut header, spec.coder_sizes[i]);
            i += 1;
        }
    } else {
        put_number(&mut header, spec.unpack_size);
    }
    if let Some(crc) = spec.folder_crc {
        header.push(0x0A);
        header.push(0x01);
        put_u32_t(&mut header, crc);
    }
    header.extend_from_slice(&spec.unpack_tail);
    header.push(0x00);
    if !spec.streams.is_empty() {
        header.extend_from_slice(&[0x08, 0x0D]);
        put_number(&mut header, spec.streams.len() as u64 + 1);
        header.push(0x09);
        let mut i: usize = 0;
        while i < spec.streams.len() {
            put_number(&mut header, spec.streams[i]);
            i += 1;
        }
        header.push(0x00);
    } else if let Some(crc) = spec.file_crc {
        header.extend_from_slice(&[0x08, 0x0A, 0x01]);
        put_u32_t(&mut header, crc);
        header.push(0x00);
    }
    let file_count = if spec.file_count == 0 {
        spec.streams.len() as u64 + 1
    } else {
        spec.file_count
    };
    header.extend_from_slice(&[0x00, 0x05]);
    put_number(&mut header, file_count);
    header.extend_from_slice(&spec.file_props);
    header.push(0x11);
    if !spec.names.is_empty() {
        put_number(&mut header, spec.names.len() as u64 + 1);
        header.push(0x00);
        header.extend_from_slice(&spec.names);
    } else {
        let names = if file_count <= 64 { file_count } else { 1 };
        put_number(&mut header, 1 + names * (2 * spec.name.len() as u64 + 2));
        header.push(0x00);
        let mut n: u64 = 0;
        while n < names {
            for b in spec.name.as_bytes() {
                header.push(*b);
                header.push(0);
            }
            header.push(0);
            header.push(0);
            n += 1;
        }
    }
    header.push(0x00);
    header.extend_from_slice(&spec.after_files);
    header.push(0x00);
    header.extend_from_slice(&spec.header_tail);

    let mut body: Vec<u8> = Vec::new();
    body.extend_from_slice(&spec.packed);
    let mut level: i32 = 0;
    while level < spec.depth {
        let position = body.len();
        body.extend_from_slice(&header);
        let mut size = header.len() as u64;
        let mut crc = crate::deps::hash::crc32::crc32(&header, 0);
        if level == spec.depth - 1 {
            if spec.header_size > 0 {
                size = spec.header_size;
            }
            if let Some(c) = spec.header_crc {
                crc = c;
            }
        }
        header.clear();
        header.extend_from_slice(&[0x17, 0x06]);
        put_number(&mut header, position as u64);
        put_number(&mut header, 1);
        header.push(0x09);
        put_number(&mut header, (body.len() - position) as u64);
        header.extend_from_slice(&[0x00, 0x07, 0x0B]);
        put_number(&mut header, 1);
        header.push(0x00);
        put_number(&mut header, 1);
        header.extend_from_slice(&[0x01, 0x00, 0x0C]);
        put_number(&mut header, size);
        header.extend_from_slice(&[0x0A, 0x01]);
        put_u32_t(&mut header, crc);
        header.extend_from_slice(&[0x00, 0x00]);
        level += 1;
    }
    let mut start: Vec<u8> = Vec::new();
    put_u64_t(&mut start, body.len() as u64);
    put_u64_t(&mut start, header.len() as u64);
    put_u32_t(&mut start, crate::deps::hash::crc32::crc32(&header, 0));
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C, 0x00, 0x04]);
    put_u32_t(&mut out, crate::deps::hash::crc32::crc32(&start, 0));
    out.extend_from_slice(&start);
    out.extend_from_slice(&body);
    out.extend_from_slice(&header);
    return out;
}

fn pattern(n: usize) -> Vec<u8> {
    let mut data = vec![0u8; n];
    let mut i: usize = 0;
    while i < n {
        data[i] = (i * 7 + i / 13) as u8;
        i += 1;
    }
    return data;
}

fn copy_coder() -> Vec<u8> {
    return vec![0x00];
}

#[test]
fn test_hardening_reader_edges() {
    let data = pattern(1000);
    // Substreams.
    let mut spec = Archive_Spec {
        packed: data.clone(),
        unpack_size: 1000,
        coder: copy_coder(),
        name: "A".to_string(),
        streams: vec![300, 200],
        ..Archive_Spec::default()
    };
    let built = build_archive(&spec);
    let mut r = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut r,
            &built,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    assert_eq!(r.items.len(), 3);
    {
        let mut it = iterator_create(&r);
        let mut offset: usize = 0;
        loop {
            let next = iterate(&mut it);
            let entry = match next {
                Some(v) => v,
                None => break,
            };
            let mut got: Vec<u8> = Vec::new();
            let res = extract_current_to_dynamic(&mut it, &mut got, Read_Options::default());
            assert!(res.is_ok());
            let end = offset + entry.0.size as usize;
            assert_eq!(&got[..], &data[offset..end]);
            offset = end;
        }
        assert_eq!(offset, 1000);
        iterator_destroy(&mut it);
    }
    close_reader(&mut r);
    spec.streams = vec![600, 600];
    let over = build_archive(&spec);
    assert!(open_from_bytes(
        &mut r,
        &over,
        Compress_Options::default(),
        Read_Options::default()
    )
    .is_err());

    // BCJ2 memory hostile and valid round-trip.
    let inputs = pattern(17);
    let bcj2 = vec![0x14, 0x03, 0x03, 0x01, 0x1B, 0x04, 0x01];
    let hostile = build_archive(&Archive_Spec {
        packed: inputs.clone(),
        pack_sizes: vec![4, 4, 4, 5],
        coder_bytes: Some(bcj2.clone()),
        unpack_size: 1 << 30,
        name: "A.EXE".to_string(),
        ..Archive_Spec::default()
    });
    let opts = Compress_Options {
        max_memory: 64 << 20,
        ..Compress_Options::default()
    };
    assert_eq!(
        open_from_bytes(&mut r, &hostile, opts, Read_Options::default()),
        Ok(())
    );
    let fi = find_default(&r, "A.EXE");
    assert!(fi.filters.contains(Filter::BCJ2) && fi.size == 1 << 30);
    let mut sink: Vec<u8> = Vec::new();
    let extract_res = extract_to_dynamic(&mut r, fi.handle, &mut sink, Read_Options::default());
    assert_eq!(extract_res, Err(Error::bcj2(BCJ2_Error::Corrupt_Data)));
    assert!(sink.is_empty());
    close_reader(&mut r);

    let mut bcj_data = vec![0u8; 2 << 20];
    let mut i: usize = 0;
    while i < bcj_data.len() {
        if i % 13 == 0 && i + 5 <= bcj_data.len() {
            bcj_data[i] = 0xE8;
            bcj_data[i + 1] = (i >> 3) as u8;
            bcj_data[i + 2] = (i >> 11) as u8;
            bcj_data[i + 3] = 0;
            bcj_data[i + 4] = 0;
            i += 5;
            continue;
        }
        bcj_data[i] = (i * 7 + i / 13) as u8;
        i += 1;
    }
    let mut bstreams = crate::deps::filters::common::Bcj2_Streams::default();
    assert!(
        crate::deps::filters::bcj2::bcj2_encode(&mut bstreams, &bcj_data, 0x0F00_0000, -1).is_ok()
    );
    let mut packed: Vec<u8> = Vec::new();
    packed.extend_from_slice(&bstreams.main);
    packed.extend_from_slice(&bstreams.call);
    packed.extend_from_slice(&bstreams.jump);
    packed.extend_from_slice(&bstreams.rc);
    let sizes = vec![
        bstreams.main.len() as u64,
        bstreams.call.len() as u64,
        bstreams.jump.len() as u64,
        bstreams.rc.len() as u64,
    ];
    let big = build_archive(&Archive_Spec {
        packed,
        pack_sizes: sizes,
        coder_bytes: Some(bcj2),
        unpack_size: bcj_data.len() as u64,
        file_crc: Some(crate::deps::hash::crc32::crc32(&bcj_data, 0)),
        name: "B.EXE".to_string(),
        ..Archive_Spec::default()
    });
    let opts2 = Compress_Options {
        max_memory: 1 << 20,
        ..Compress_Options::default()
    };
    assert_eq!(
        open_from_bytes(&mut r, &big, opts2, Read_Options::default()),
        Ok(())
    );
    let big_fi = find_default(&r, "B.EXE");
    let mut out: Vec<u8> = Vec::new();
    assert_eq!(
        extract_to_dynamic(&mut r, big_fi.handle, &mut out, Read_Options::default()),
        Ok(())
    );
    assert_eq!(out, bcj_data);
    close_reader(&mut r);

    // Encoded headers and depth limit.
    let hdata = pattern(1000);
    let mut hspec = Archive_Spec {
        packed: hdata.clone(),
        unpack_size: 1000,
        coder: copy_coder(),
        file_crc: Some(crate::deps::hash::crc32::crc32(&hdata, 0)),
        name: "A.BIN".to_string(),
        ..Archive_Spec::default()
    };
    let mut depth: i32 = 1;
    while depth <= 5 {
        hspec.depth = depth;
        let built_h = build_archive(&hspec);
        let mut rr = Reader::default();
        let res = open_from_bytes(
            &mut rr,
            &built_h,
            Compress_Options::default(),
            Read_Options::default(),
        );
        if depth > 4 {
            assert_eq!(res, Err(Error::SevenZ(SevenZ_Error::Header_Too_Deep)));
        } else {
            assert_eq!(res, Ok(()), "depth {}", depth);
            let fi = find_default(&rr, "A.BIN");
            let mut out: Vec<u8> = Vec::new();
            assert!(
                extract_to_dynamic(&mut rr, fi.handle, &mut out, Read_Options::default()).is_ok()
            );
            assert_eq!(out, hdata);
            close_reader(&mut rr);
        }
        depth += 1;
    }
    hspec.depth = 1;
    hspec.header_crc = Some(0x12345678);
    let bad_crc = build_archive(&hspec);
    assert_eq!(
        open_from_bytes(
            &mut r,
            &bad_crc,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::CRC_Mismatch))
    );
    hspec.header_crc = None;
    hspec.header_size = 1 << 20;
    let too_big = build_archive(&hspec);
    assert_eq!(
        open_from_bytes(
            &mut r,
            &too_big,
            Compress_Options {
                max_memory: 1 << 19,
                ..Compress_Options::default()
            },
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Header_Too_Large))
    );
    hspec.header_size = 0;
    hspec.name = "N".repeat(300);
    let long_h = build_archive(&hspec);
    assert_eq!(
        open_from_bytes(
            &mut r,
            &long_h,
            Compress_Options {
                max_memory: 200,
                ..Compress_Options::default()
            },
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Header_Too_Large))
    );

    // Built archive and partial data before errors.
    let d1000 = pattern(1000);
    let built_a = build_archive(&Archive_Spec {
        packed: d1000.clone(),
        unpack_size: 1000,
        coder: copy_coder(),
        file_crc: Some(crate::deps::hash::crc32::crc32(&d1000, 0)),
        name: "A.BIN".to_string(),
        ..Archive_Spec::default()
    });
    assert_eq!(
        open_from_bytes(
            &mut r,
            &built_a,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let fi = find_default(&r, "A.BIN");
    assert_eq!(fi.method, Method::Store);
    let mut out: Vec<u8> = Vec::new();
    assert!(extract_to_dynamic(&mut r, fi.handle, &mut out, Read_Options::default()).is_ok());
    assert_eq!(out, d1000);
    close_reader(&mut r);

    let built_size = build_archive(&Archive_Spec {
        packed: d1000.clone(),
        unpack_size: 2000,
        coder: copy_coder(),
        name: "A.BIN".to_string(),
        ..Archive_Spec::default()
    });
    assert_eq!(
        open_from_bytes(
            &mut r,
            &built_size,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let fi = find_default(&r, "A.BIN");
    let mut m = open_member_default(&r, fi.handle);
    let mut buf = [0u8; 4096];
    let first = m.read(&mut buf);
    assert_eq!(first, Ok(1000));
    assert_eq!(&buf[..1000], &d1000[..]);
    let second = m.read(&mut buf);
    assert_eq!(second, Err(Io_Error::Unknown));
    close_member(m);
    let mut out2: Vec<u8> = Vec::new();
    assert_eq!(
        extract_to_dynamic(&mut r, fi.handle, &mut out2, Read_Options::default()),
        Err(Error::SevenZ(SevenZ_Error::Size_Mismatch))
    );
    assert!(out2.is_empty());
    close_reader(&mut r);

    let bad_crc = !crate::deps::hash::crc32::crc32(&d1000, 0);
    let built_fcrc = build_archive(&Archive_Spec {
        packed: d1000.clone(),
        unpack_size: 1000,
        coder: copy_coder(),
        folder_crc: Some(bad_crc),
        name: "A.BIN".to_string(),
        ..Archive_Spec::default()
    });
    assert_eq!(
        open_from_bytes(
            &mut r,
            &built_fcrc,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let fi = find_default(&r, "A.BIN");
    assert_eq!(fi.crc32, Some(bad_crc));
    let mut out3: Vec<u8> = Vec::new();
    assert_eq!(
        extract_to_dynamic(&mut r, fi.handle, &mut out3, Read_Options::default()),
        Err(Error::SevenZ(SevenZ_Error::CRC_Mismatch))
    );
    assert!(out3.is_empty());
    close_reader(&mut r);

    // Member limit before write.
    let built_lim = build_archive(&Archive_Spec {
        packed: d1000.clone(),
        unpack_size: 1000,
        coder: copy_coder(),
        file_crc: Some(crate::deps::hash::crc32::crc32(&d1000, 0)),
        name: "A.BIN".to_string(),
        ..Archive_Spec::default()
    });
    let lims = [999i64, 1000];
    let mut li: usize = 0;
    while li < 2 {
        assert_eq!(
            open_from_bytes(
                &mut r,
                &built_lim,
                Compress_Options {
                    max_output_size: lims[li],
                    ..Compress_Options::default()
                },
                Read_Options::default()
            ),
            Ok(())
        );
        let fi = find_default(&r, "A.BIN");
        let mut sink: Vec<u8> = Vec::new();
        let res = extract_to_dynamic(&mut r, fi.handle, &mut sink, Read_Options::default());
        if lims[li] < 1000 {
            assert_eq!(
                res,
                Err(Error::compress(Compress_General_Error::Output_Too_Short))
            );
            assert!(sink.is_empty());
        } else {
            assert!(res.is_ok());
            assert_eq!(sink, d1000);
        }
        close_reader(&mut r);
        li += 1;
    }

    // Unknown method.
    let unknown = build_archive(&Archive_Spec {
        packed: pattern(100),
        unpack_size: 100,
        coder: vec![0x04, 0xF7, 0x11, 0x01],
        name: "A.BIN".to_string(),
        ..Archive_Spec::default()
    });
    assert_eq!(
        open_from_bytes(
            &mut r,
            &unknown,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let fi = find_default(&r, "A.BIN");
    assert!(
        !fi.supported
            && !fi.encrypted
            && fi.method == Method::Unknown
            && fi.method_id == 0x04F71101
    );
    let mut sink: Vec<u8> = Vec::new();
    assert_eq!(
        extract_to_dynamic(&mut r, fi.handle, &mut sink, Read_Options::default()),
        Err(Error::General(General_Error::Unsupported_Method))
    );
    assert_eq!(
        open_member(&mut r, fi.handle, Read_Options::default()).err(),
        Some(Error::General(General_Error::Unsupported_Method))
    );
    close_reader(&mut r);
}

#[test]
fn test_hardening_parser_strictness() {
    let data = pattern(100);
    let copy = copy_coder();
    // Repeated properties.
    let props = vec![
        0x13, 0x0A, 0x01, 0x00, 1, 0, 0, 0, 0, 0, 0, 0, 0x13, 0x03, 0x00, 0x00, 0x00, 0x18, 0x0A,
        0x01, 0x00, 1, 0, 0, 0, 0, 0, 0, 0, 0x18, 0x0A, 0x01, 0x00, 2, 0, 0, 0, 0, 0, 0, 0,
    ];
    let built_repeat = build_archive(&Archive_Spec {
        packed: data.clone(),
        unpack_size: 100,
        coder: copy.clone(),
        name: "A.BIN".to_string(),
        file_props: props,
        ..Archive_Spec::default()
    });
    let mut r = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut r,
            &built_repeat,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    assert_eq!(r.items[0].access_time, None);
    assert_eq!(r.items[0].start_position, Some(2));
    close_reader(&mut r);

    // Coder properties matrix.
    let coder_cases: Vec<(&str, Vec<u8>, bool)> = vec![
        ("copy", vec![0x01, 0x00], true),
        ("copy with props", vec![0x21, 0x00, 0x01, 0x00], false),
        (
            "lzma2 long props",
            vec![0x21, 0x21, 0x02, 0x10, 0x00],
            false,
        ),
        (
            "ppmd long props",
            vec![
                0x23, 0x03, 0x04, 0x01, 0x06, 0x06, 0x00, 0x00, 0x10, 0x00, 0x00,
            ],
            false,
        ),
        (
            "bcj start offset",
            vec![0x24, 0x03, 0x03, 0x01, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00],
            false,
        ),
        (
            "arm start offset",
            vec![0x24, 0x03, 0x03, 0x05, 0x01, 0x04, 0x00, 0x00, 0x00, 0x00],
            false,
        ),
        (
            "arm64 start offset",
            vec![0x21, 0x0A, 0x04, 0x00, 0x10, 0x00, 0x00],
            true,
        ),
        (
            "arm64 unaligned",
            vec![0x21, 0x0A, 0x04, 0x02, 0x00, 0x00, 0x00],
            false,
        ),
        (
            "riscv start offset",
            vec![0x21, 0x0B, 0x04, 0x02, 0x00, 0x00, 0x00],
            true,
        ),
        (
            "swap4 with props",
            vec![0x23, 0x02, 0x03, 0x04, 0x01, 0x00],
            false,
        ),
    ];
    let mut ci: usize = 0;
    while ci < coder_cases.len() {
        let built = build_archive(&Archive_Spec {
            packed: data.clone(),
            unpack_size: 100,
            coder_bytes: Some(coder_cases[ci].1.clone()),
            name: "A.BIN".to_string(),
            ..Archive_Spec::default()
        });
        let mut rr = Reader::default();
        assert_eq!(
            open_from_bytes(
                &mut rr,
                &built,
                Compress_Options::default(),
                Read_Options::default()
            ),
            Ok(()),
            "{}: open",
            coder_cases[ci].0
        );
        let fi = find_default(&rr, "A.BIN");
        let mut sink: Vec<u8> = Vec::new();
        let err = extract_to_dynamic(&mut rr, fi.handle, &mut sink, Read_Options::default());
        if coder_cases[ci].2 {
            assert_eq!(err, Ok(()), "{}", coder_cases[ci].0);
        } else {
            assert_eq!(
                err,
                Err(Error::SevenZ(SevenZ_Error::Invalid_Folder)),
                "{}",
                coder_cases[ci].0
            );
        }
        close_reader(&mut rr);
        ci += 1;
    }

    // Inner coder sizes.
    let coder = vec![0x21, 0x03, 0x01, 0x00, 0x01, 0x00, 0x00, 0x01];
    let sizes = [100u64, 1 << 63, u64::MAX];
    let mut si: usize = 0;
    while si < sizes.len() {
        let built = build_archive(&Archive_Spec {
            packed: data.clone(),
            unpack_size: 100,
            coders: 2,
            coder_bytes: Some(coder.clone()),
            coder_sizes: vec![100, sizes[si]],
            name: "A.BIN".to_string(),
            ..Archive_Spec::default()
        });
        let mut rr = Reader::default();
        assert_eq!(
            open_from_bytes(
                &mut rr,
                &built,
                Compress_Options::default(),
                Read_Options::default()
            ),
            Ok(()),
            "inner {}",
            sizes[si]
        );
        let fi = find_default(&rr, "A.BIN");
        let mut sink: Vec<u8> = Vec::new();
        let err = extract_to_dynamic(&mut rr, fi.handle, &mut sink, Read_Options::default());
        if sizes[si] == 100 {
            assert_eq!(err, Ok(()));
            assert_eq!(sink.len(), 100);
        } else {
            assert_eq!(
                err,
                Err(Error::SevenZ(SevenZ_Error::Size_Mismatch)),
                "inner {}",
                sizes[si]
            );
        }
        close_reader(&mut rr);
        si += 1;
    }

    // No pack streams and malformed header.
    let no_pack = build_archive(&Archive_Spec {
        packed: data.clone(),
        unpack_size: 100,
        coder_bytes: Some(vec![0x10, 0x00, 0x01]),
        name: "A.BIN".to_string(),
        ..Archive_Spec::default()
    });
    assert_eq!(
        open_from_bytes(
            &mut r,
            &no_pack,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let fi = find_default(&r, "A.BIN");
    assert!(!fi.supported);
    let mut sink: Vec<u8> = Vec::new();
    assert_eq!(
        extract_to_dynamic(&mut r, fi.handle, &mut sink, Read_Options::default()),
        Err(Error::General(General_Error::Unsupported_Method))
    );
    close_reader(&mut r);
    let short_pack = build_archive(&Archive_Spec {
        packed: data.clone(),
        unpack_size: 100,
        coders: 2,
        coder_bytes: Some(vec![0x10, 0x00, 0x01, 0x10, 0x00, 0x01]),
        coder_sizes: vec![100, 100],
        name: "A.BIN".to_string(),
        ..Archive_Spec::default()
    });
    assert_eq!(
        open_from_bytes(
            &mut r,
            &short_pack,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Folder))
    );

    // Short final byte LZMA stream.
    let lzdata = pattern(1000);
    let mut packed: Vec<u8> = Vec::new();
    let props = match crate::deps::lzma::compress::compress_raw_to_dynamic(
        &mut packed,
        &lzdata,
        crate::deps::lzma::common::level_options(crate::deps::lzma::common::Level::Default),
        crate::deps::lzma::io::Compress_Options::default(),
    ) {
        Ok(v) => v,
        Err(_) => crate::deps::lzma::common::Properties::default(),
    };
    let encoded = crate::deps::lzma::common::encode_properties(props);
    let mut coder = vec![0x23, 0x03, 0x01, 0x01, 5];
    coder.extend_from_slice(&encoded);
    let mut cut: usize = 0;
    while cut <= 1 {
        let built = build_archive(&Archive_Spec {
            packed: packed[..packed.len() - cut].to_vec(),
            unpack_size: 1000,
            coder_bytes: Some(coder.clone()),
            name: "A.BIN".to_string(),
            ..Archive_Spec::default()
        });
        let mut rr = Reader::default();
        assert_eq!(
            open_from_bytes(
                &mut rr,
                &built,
                Compress_Options::default(),
                Read_Options::default()
            ),
            Ok(())
        );
        let fi = find_default(&rr, "A.BIN");
        let mut out: Vec<u8> = Vec::new();
        let err = extract_to_dynamic(&mut rr, fi.handle, &mut out, Read_Options::default());
        if cut == 0 {
            assert_eq!(err, Ok(()));
            assert_eq!(out, lzdata);
        } else {
            assert_eq!(
                err,
                Err(Error::compress(Compress_General_Error::Stream_Too_Short)),
                "cut1 err"
            );
        }
        close_reader(&mut rr);
        cut += 1;
    }

    // AES folder variants built by hand.
    let aes_data = pattern(96);
    let salt = b"SALT".to_vec();
    let iv: Vec<u8> = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    struct Aes_Case {
        name: &'static str,
        power: u8,
        salt: Vec<u8>,
        iv: Vec<u8>,
        bare: bool,
    }
    let salt2 = salt.clone();
    let iv2 = iv.clone();
    let power = b"\x4fDIN";
    let cases = [
        Aes_Case {
            name: "raw key",
            power: 0x3F,
            salt: salt.clone(),
            iv: iv.clone(),
            bare: false,
        },
        Aes_Case {
            name: "one round",
            power: 0,
            salt: salt.clone(),
            iv: iv.clone(),
            bare: false,
        },
        Aes_Case {
            name: "no salt",
            power: 4,
            salt: Vec::new(),
            iv: iv.clone(),
            bare: false,
        },
        Aes_Case {
            name: "no iv",
            power: 2,
            salt: salt.clone(),
            iv: Vec::new(),
            bare: false,
        },
        Aes_Case {
            name: "power only",
            power: 1,
            salt: Vec::new(),
            iv: Vec::new(),
            bare: false,
        },
        Aes_Case {
            name: "no properties",
            power: 0,
            salt: Vec::new(),
            iv: Vec::new(),
            bare: true,
        },
    ];
    let _ = (&salt2, &iv2);
    let mut ai: usize = 0;
    while ai < cases.len() {
        let c = &cases[ai];
        let key = test_aes_key(c.power, &c.salt, power);
        let mut chain = [0u8; 16];
        chain[..c.iv.len()].copy_from_slice(&c.iv);
        let mut ecb = crate::deps::aes::aes::Context_ECB::default();
        crate::deps::aes::aes::init_ecb(
            &mut ecb,
            &key,
            crate::deps::aes::aes::Implementation::Portable,
        );
        let mut packed = vec![0u8; aes_data.len()];
        let mut offset: usize = 0;
        while offset < aes_data.len() {
            let mut block = [0u8; 16];
            let mut k: usize = 0;
            while k < 16 {
                block[k] = aes_data[offset + k] ^ chain[k];
                k += 1;
            }
            let mut out = [0u8; 16];
            crate::deps::aes::aes::encrypt_ecb(&mut ecb, &mut out, &block);
            packed[offset..offset + 16].copy_from_slice(&out);
            chain = out;
            offset += 16;
        }
        crate::deps::aes::aes::reset_ecb(&mut ecb);
        let coder = aes_coder(c.power, &c.salt, &c.iv, c.bare);
        let built = build_archive(&Archive_Spec {
            packed,
            unpack_size: aes_data.len() as u64,
            coder_bytes: Some(coder),
            folder_crc: Some(crate::deps::hash::crc32::crc32(&aes_data, 0)),
            name: "A.BIN".to_string(),
            ..Archive_Spec::default()
        });
        let mut rr = Reader::default();
        assert_eq!(
            open_from_bytes(
                &mut rr,
                &built,
                Compress_Options::default(),
                Read_Options::default()
            ),
            Ok(()),
            "{} open",
            c.name
        );
        let fi = find_default(&rr, "A.BIN");
        assert!(fi.encrypted && fi.supported, "{} flag", c.name);
        let mut sink: Vec<u8> = Vec::new();
        let err = extract_to_dynamic(&mut rr, fi.handle, &mut sink, Read_Options::default());
        assert_eq!(
            err,
            Err(Error::General(General_Error::Encrypted)),
            "{} no pw",
            c.name
        );
        assert!(sink.is_empty());
        sink.clear();
        let err = extract_to_dynamic(
            &mut rr,
            fi.handle,
            &mut sink,
            Read_Options {
                password: "\x6fdin".to_string(),
                max_key_derivations: 0,
            },
        );
        assert_eq!(
            err,
            Err(Error::General(General_Error::Wrong_Password)),
            "{} wrong pw",
            c.name
        );
        assert!(sink.is_empty());
        sink.clear();
        let err = extract_to_dynamic(
            &mut rr,
            fi.handle,
            &mut sink,
            Read_Options {
                password: String::from_utf8_lossy(power).into_owned(),
                max_key_derivations: 0,
            },
        );
        assert_eq!(err, Ok(()), "{} right pw", c.name);
        assert_eq!(sink, aes_data);
        close_reader(&mut rr);
        ai += 1;
    }

    // Bad AES coder properties.
    struct Bad_Aes {
        name: &'static str,
        coder: Vec<u8>,
        packed: usize,
        want: Error,
    }
    let bads = [
        Bad_Aes {
            name: "power over cap",
            coder: vec![0x24, 0x06, 0xF1, 0x07, 0x01, 0x01, 25],
            packed: 16,
            want: Error::General(General_Error::Limit_Exceeded),
        },
        Bad_Aes {
            name: "power 63 raw",
            coder: vec![0x24, 0x06, 0xF1, 0x07, 0x01, 0x01, 0x3F],
            packed: 16,
            want: Error::General(General_Error::Wrong_Password),
        },
        Bad_Aes {
            name: "short props",
            coder: vec![0x24, 0x06, 0xF1, 0x07, 0x01, 0x02, 0xC1, 0x00],
            packed: 16,
            want: Error::SevenZ(SevenZ_Error::Invalid_Folder),
        },
        Bad_Aes {
            name: "flagless extra",
            coder: vec![0x24, 0x06, 0xF1, 0x07, 0x01, 0x02, 0x01, 0x00],
            packed: 16,
            want: Error::SevenZ(SevenZ_Error::Invalid_Folder),
        },
        Bad_Aes {
            name: "flags no sizes",
            coder: vec![0x24, 0x06, 0xF1, 0x07, 0x01, 0x01, 0x41],
            packed: 16,
            want: Error::SevenZ(SevenZ_Error::Invalid_Folder),
        },
        Bad_Aes {
            name: "partial block",
            coder: vec![0x24, 0x06, 0xF1, 0x07, 0x01, 0x01, 0x01],
            packed: 15,
            want: Error::SevenZ(SevenZ_Error::Invalid_Folder),
        },
    ];
    let mut bi: usize = 0;
    while bi < bads.len() {
        let b = &bads[bi];
        let built = build_archive(&Archive_Spec {
            packed: pattern(b.packed),
            unpack_size: b.packed as u64,
            coder_bytes: Some(b.coder.clone()),
            folder_crc: Some(0),
            name: "A.BIN".to_string(),
            ..Archive_Spec::default()
        });
        let mut rr = Reader::default();
        assert_eq!(
            open_from_bytes(
                &mut rr,
                &built,
                Compress_Options::default(),
                Read_Options::default()
            ),
            Ok(()),
            "{} open",
            b.name
        );
        let fi = find_default(&rr, "A.BIN");
        let mut sink: Vec<u8> = Vec::new();
        let err = extract_to_dynamic(
            &mut rr,
            fi.handle,
            &mut sink,
            Read_Options {
                password: "\x4fDIN".to_string(),
                max_key_derivations: 0,
            },
        );
        assert_eq!(err, Err(b.want), "{}", b.name);
        close_reader(&mut rr);
        bi += 1;
    }
}

fn test_aes_key(power: u8, salt: &[u8], password: &[u8]) -> [u8; 32] {
    let mut encoded: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < password.len() {
        encoded.push(password[i]);
        encoded.push(0);
        i += 1;
    }
    let mut key = [0u8; 32];
    if power == 0x3F {
        let mut n = 0usize;
        while n < salt.len() && n < 32 {
            key[n] = salt[n];
            n += 1;
        }
        let mut i: usize = 0;
        while i < encoded.len() && n < 32 {
            key[n] = encoded[i];
            n += 1;
            i += 1;
        }
        return key;
    }
    let mut buf = salt.to_vec();
    buf.extend_from_slice(&encoded);
    let mut pad: [u8; 8] = [0u8; 8];
    buf.extend_from_slice(&pad);
    let mut ctx = crate::deps::sha2::sha2::Context_256::default();
    crate::deps::sha2::sha2::init_256(&mut ctx);
    let rounds: u64 = 1u64 << power;
    let mut round: u64 = 0;
    while round < rounds {
        crate::deps::sha2::sha2::update(&mut ctx, &buf);
        let mut k: usize = 0;
        while k < 8 {
            let pos = salt.len() + encoded.len() + k;
            buf[pos] = buf[pos].wrapping_add(1);
            if buf[pos] != 0 {
                break;
            }
            k += 1;
        }
        round += 1;
    }
    crate::deps::sha2::sha2::r#final(&mut ctx, &mut key);
    let _ = &mut pad;
    return key;
}

fn aes_coder(power: u8, salt: &[u8], iv: &[u8], bare: bool) -> Vec<u8> {
    if bare {
        return vec![0x04, 0x06, 0xF1, 0x07, 0x01];
    }
    let mut props: Vec<u8> = Vec::new();
    let mut b0 = power;
    if !salt.is_empty() {
        b0 |= 0x80;
    }
    if !iv.is_empty() {
        b0 |= 0x40;
    }
    props.push(b0);
    if !salt.is_empty() || !iv.is_empty() {
        let s = if !salt.is_empty() { salt.len() - 1 } else { 0 };
        let v = if !iv.is_empty() { iv.len() - 1 } else { 0 };
        props.push(((s << 4) | v) as u8);
        props.extend_from_slice(salt);
        props.extend_from_slice(iv);
    }
    let mut out = vec![0x24, 0x06, 0xF1, 0x07, 0x01, props.len() as u8];
    out.extend_from_slice(&props);
    return out;
}

#[test]
fn test_hardening_strict_header_and_malformed() {
    let data = pattern(100);
    let copy = copy_coder();
    // Malformed open errors.
    let built = build_archive(&Archive_Spec {
        packed: data.clone(),
        unpack_size: 100,
        coder: copy.clone(),
        name: "A.BIN".to_string(),
        ..Archive_Spec::default()
    });
    let mut r = Reader::default();
    let mut work = built.clone();
    work[0] = b'X';
    assert_eq!(
        open_from_bytes(
            &mut r,
            &work,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Signature))
    );
    work = built.clone();
    work[6] = 1;
    assert_eq!(
        open_from_bytes(
            &mut r,
            &work,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Unsupported_Version))
    );
    work = built.clone();
    work[20] ^= 1;
    assert_eq!(
        open_from_bytes(
            &mut r,
            &work,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Header_CRC_Mismatch))
    );
    work = built.clone();
    let wl = work.len();
    work[wl - 3] ^= 1;
    assert_eq!(
        open_from_bytes(
            &mut r,
            &work,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Header_CRC_Mismatch))
    );
    assert_eq!(
        open_from_bytes(
            &mut r,
            &built[..built.len() - 1],
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Truncated))
    );
    assert_eq!(
        open_from_bytes(
            &mut r,
            &built[..31],
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Signature))
    );

    let mut empty = [0u8; 32];
    empty[..8].copy_from_slice(&[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C, 0, 4]);
    sfx_start(&mut empty, 0, 0, 0);
    assert_eq!(
        open_from_bytes(
            &mut r,
            &empty,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    assert_eq!(r.items.len(), 0);
    close_reader(&mut r);
    sfx_start(&mut empty, 0, 4, 0);
    assert_eq!(
        open_from_bytes(
            &mut r,
            &empty,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Header))
    );
    sfx_start(&mut empty, 0, 0, 0);
    empty[28] = 1;
    let crc = crate::deps::hash::crc32::crc32(&empty[12..32], 0);
    crate::crypto::put_u32_slice(&mut empty[8..], crc);
    assert_eq!(
        open_from_bytes(
            &mut r,
            &empty,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Header))
    );

    let many = build_archive(&Archive_Spec {
        packed: data.clone(),
        unpack_size: 100,
        coder: copy.clone(),
        name: "A.BIN".to_string(),
        file_count: 1 << 40,
        ..Archive_Spec::default()
    });
    assert_eq!(
        open_from_bytes(
            &mut r,
            &many,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::SevenZ(SevenZ_Error::Invalid_Header))
    );

    // Strict header cases.
    let mtime: Vec<u8> = vec![
        0x14, 0x0A, 0x01, 0x00, 0x00, 0x80, 0x3E, 0xD5, 0xDE, 0xB1, 0x9D, 0x01,
    ];
    struct Strict_Case {
        label: &'static str,
        spec: Archive_Spec,
        want: Option<Error>,
    }
    let cases: Vec<Strict_Case> = vec![
        Strict_Case {
            label: "plain",
            spec: Archive_Spec::default(),
            want: None,
        },
        Strict_Case {
            label: "property after files",
            spec: Archive_Spec {
                after_files: vec![0x19, 0x00],
                ..Archive_Spec::default()
            },
            want: None,
        },
        Strict_Case {
            label: "mtime",
            spec: Archive_Spec {
                file_props: mtime.clone(),
                ..Archive_Spec::default()
            },
            want: None,
        },
        Strict_Case {
            label: "anti before empty stream",
            spec: Archive_Spec {
                file_props: vec![0x10, 0x00, 0x0E, 0x01, 0x80],
                file_count: 2,
                ..Archive_Spec::default()
            },
            want: None,
        },
        Strict_Case {
            label: "duplicate anti",
            spec: Archive_Spec {
                file_props: vec![0x0E, 0x01, 0x80, 0x10, 0x01, 0x00, 0x10, 0x01, 0x80],
                file_count: 2,
                ..Archive_Spec::default()
            },
            want: None,
        },
        Strict_Case {
            label: "folder crc",
            spec: Archive_Spec {
                unpack_tail: vec![0x0A, 0x01, 0x78, 0x56, 0x34, 0x12],
                ..Archive_Spec::default()
            },
            want: None,
        },
        Strict_Case {
            label: "byte after header end",
            spec: Archive_Spec {
                header_tail: vec![0x00],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "duplicate folder crc",
            spec: Archive_Spec {
                unpack_tail: vec![
                    0x0A, 0x01, 0x78, 0x56, 0x34, 0x12, 0x0A, 0x01, 0x78, 0x56, 0x34, 0x12,
                ],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "pack stream past header",
            spec: Archive_Spec {
                pack_pos: 1,
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "duplicate empty stream",
            spec: Archive_Spec {
                file_props: vec![0x0E, 0x01, 0x00, 0x0E, 0x01, 0x00],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "empty stream after empty file",
            spec: Archive_Spec {
                file_props: vec![0x0F, 0x00, 0x0E, 0x01, 0x00],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "long empty stream",
            spec: Archive_Spec {
                file_props: vec![0x0E, 0x02, 0x00, 0x00],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "anti without empty streams",
            spec: Archive_Spec {
                file_props: vec![0x10, 0x01, 0x00],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "long mtime",
            spec: Archive_Spec {
                file_props: vec![
                    0x14, 0x0B, 0x01, 0x00, 0x00, 0x80, 0x3E, 0xD5, 0xDE, 0xB1, 0x9D, 0x01, 0x00,
                ],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "duplicate mtime",
            spec: Archive_Spec {
                file_props: {
                    let mut v = mtime.clone();
                    v.extend_from_slice(&mtime);
                    v
                },
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "odd names",
            spec: Archive_Spec {
                names: vec![b'A', 0, 0],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "unterminated name",
            spec: Archive_Spec {
                names: vec![b'A', 0],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "bytes after names",
            spec: Archive_Spec {
                names: vec![b'A', 0, 0, 0, b'B', 0],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
        Strict_Case {
            label: "extra name",
            spec: Archive_Spec {
                names: vec![b'A', 0, 0, 0, 0, 0],
                ..Archive_Spec::default()
            },
            want: Some(Error::SevenZ(SevenZ_Error::Invalid_Header)),
        },
    ];
    let mut ci: usize = 0;
    while ci < cases.len() {
        let mut spec = cases[ci].spec.clone();
        spec.packed = data.clone();
        spec.unpack_size = 100;
        spec.coder = copy.clone();
        spec.name = "A.BIN".to_string();
        let built_case = build_archive(&spec);
        let mut rr = Reader::default();
        let res = open_from_bytes(
            &mut rr,
            &built_case,
            Compress_Options::default(),
            Read_Options::default(),
        );
        match &cases[ci].want {
            None => {
                assert!(res.is_ok(), "{}: {:?}", cases[ci].label, res);
                let expected_count = if spec.file_count == 0 {
                    1
                } else {
                    spec.file_count as usize
                };
                assert_eq!(rr.items.len(), expected_count, "{} items", cases[ci].label);
                if rr.items.len() > 0 {
                    assert_eq!(
                        rr.items[rr.items.len() - 1].path,
                        "A.BIN",
                        "{} name",
                        cases[ci].label
                    );
                }
                close_reader(&mut rr);
            }
            Some(err) => {
                assert_eq!(res, Err(*err), "{}", cases[ci].label);
            }
        }
        ci += 1;
    }
}

#[test]
fn test_hardening_unread_pack_tail() {
    let data = pattern(5000);
    let codec_names = [
        "Copy",
        "LZMA",
        "LZMA2",
        "PPMd",
        "BZip2",
        "Deflate",
        "Deflate64",
    ];
    let mut coder_index: usize = 0;
    while coder_index < codec_names.len() {
        let mut packed: Vec<u8> = Vec::new();
        let mut coder: Vec<u8> = Vec::new();
        match coder_index {
            0 => {
                packed.extend_from_slice(&data);
                coder.extend_from_slice(&[0x01, 0x00]);
            }
            1 => {
                let props = match crate::deps::lzma::compress::compress_raw_to_dynamic(
                    &mut packed,
                    &data,
                    crate::deps::lzma::common::level_options(
                        crate::deps::lzma::common::Level::Default,
                    ),
                    crate::deps::lzma::io::Compress_Options::default(),
                ) {
                    Ok(v) => v,
                    Err(e) => {
                        panic!("lzma compress {:?}", e);
                    }
                };
                let encoded = crate::deps::lzma::common::encode_properties(props);
                coder.extend_from_slice(&[0x23, 0x03, 0x01, 0x01, encoded.len() as u8]);
                coder.extend_from_slice(&encoded);
            }
            2 => {
                let props = match crate::deps::lzma::compress::compress_lzma2_to_dynamic(
                    &mut packed,
                    &data,
                    crate::deps::lzma::common::level_options(
                        crate::deps::lzma::common::Level::Default,
                    ),
                    crate::deps::lzma::io::Compress_Options::default(),
                ) {
                    Ok(v) => v,
                    Err(e) => {
                        panic!("lzma2 compress {:?}", e);
                    }
                };
                coder.extend_from_slice(&[
                    0x21,
                    0x21,
                    0x01,
                    crate::deps::lzma::common::lzma2_dict_prop(props.dict_size),
                ]);
            }
            3 => {
                let props = crate::deps::ppmd::common::level_properties(
                    crate::deps::ppmd::common::Variant::H,
                    crate::deps::ppmd::common::Level::Default,
                    -1,
                );
                let opts = crate::deps::ppmd::common::Options::default();
                match crate::deps::ppmd::encoder::compress_to_dynamic(
                    &mut packed,
                    &data,
                    props,
                    false,
                    opts,
                ) {
                    Ok(()) => {}
                    Err(e) => panic!("ppmd compress {:?}", e),
                }
                let encoded =
                    ppmd_props_default(crate::deps::ppmd::common::encode_properties_7z(props));
                coder.extend_from_slice(&[0x23, 0x03, 0x04, 0x01, 5]);
                coder.extend_from_slice(&encoded);
            }
            4 => {
                let opts = crate::deps::bzip2::common::Options::default();
                match crate::deps::bzip2::compress::compress_to_dynamic(
                    &mut packed,
                    &data,
                    crate::deps::bzip2::compress::Level::Default,
                    opts,
                ) {
                    Ok(()) => {}
                    Err(e) => panic!("bzip2 compress {:?}", e),
                }
                coder.extend_from_slice(&[0x03, 0x04, 0x02, 0x02]);
            }
            5 => {
                let opts = crate::deps::deflate::compress::Options::default();
                match crate::deps::deflate::deflate::compress_raw(
                    &mut packed,
                    &data,
                    crate::deps::deflate::common::Deflate_Level::Default,
                    opts,
                    crate::deps::deflate::common::Strategy::Default,
                ) {
                    Ok(()) => {}
                    Err(e) => panic!("deflate compress {:?}", e),
                }
                coder.extend_from_slice(&[0x03, 0x04, 0x01, 0x08]);
            }
            6 => {
                let opts = crate::deps::deflate::compress::Options::default();
                match crate::deps::deflate::deflate::compress_raw64(
                    &mut packed,
                    &data,
                    crate::deps::deflate::common::Deflate_Level::Default,
                    opts,
                    crate::deps::deflate::common::Strategy::Default,
                ) {
                    Ok(()) => {}
                    Err(e) => panic!("deflate64 compress {:?}", e),
                }
                coder.extend_from_slice(&[0x03, 0x04, 0x01, 0x09]);
            }
            _ => {}
        }
        let tails = [0usize, 1, 5];
        let mut ti: usize = 0;
        while ti < tails.len() {
            let tail = tails[ti];
            let mut packed_with_tail = packed.clone();
            let mut k: usize = 0;
            while k < tail {
                packed_with_tail.push(0x5A);
                k += 1;
            }
            let built = build_archive(&Archive_Spec {
                packed: packed_with_tail,
                unpack_size: data.len() as u64,
                coder_bytes: Some(coder.clone()),
                file_crc: Some(crate::deps::hash::crc32::crc32(&data, 0)),
                name: "A.BIN".to_string(),
                ..Archive_Spec::default()
            });
            let mut r = Reader::default();
            assert_eq!(
                open_from_bytes(
                    &mut r,
                    &built,
                    Compress_Options::default(),
                    Read_Options::default()
                ),
                Ok(()),
                "{} tail {}",
                codec_names[coder_index],
                tail
            );
            let fi = find_default(&r, "A.BIN");
            let mut out: Vec<u8> = Vec::new();
            let res = extract_to_dynamic(&mut r, fi.handle, &mut out, Read_Options::default());
            if tail > 0 {
                assert_eq!(
                    res,
                    Err(Error::SevenZ(SevenZ_Error::Size_Mismatch)),
                    "{} tail {}",
                    codec_names[coder_index],
                    tail
                );
            } else {
                assert_eq!(res, Ok(()), "{} tail0", codec_names[coder_index]);
                assert_eq!(out, data);
            }
            close_reader(&mut r);
            ti += 1;
        }
        coder_index += 1;
    }
}

fn read_stream_partial(m: &mut dyn Stream, size: usize) -> (Vec<u8>, Option<Io_Error>) {
    let mut out: Vec<u8> = Vec::new();
    let mut chunk = vec![0u8; size];
    loop {
        match m.read(&mut chunk) {
            Ok(n) => {
                let mut i: usize = 0;
                while i < n {
                    out.push(chunk[i]);
                    i += 1;
                }
                if n == 0 {
                    let mut stalls: usize = 0;
                    stalls += 1;
                    if stalls > 100 {
                        return (out, Some(Io_Error::No_Progress));
                    }
                }
            }
            Err(Io_Error::EOF) => return (out, None),
            Err(err) => return (out, Some(err)),
        }
    }
}

#[test]
fn test_reader_progress_limits_handles() {
    let text = write_text();
    let (st, mem) = memory_file();
    let mut sw = Writer::default();
    assert!(create_from_stream(
        &mut sw,
        Box::new(st),
        Writer_Options {
            method: Method::LZMA2,
            solid: false,
            plain_header: true,
            ..Writer_Options::default()
        }
    )
    .is_ok());
    assert!(write_entry_named(&mut sw, "TEXT.TXT", &text, Entry_Options::default()).is_ok());
    let mut dfi = File_Info::default();
    dfi.path = "dir".to_string();
    dfi.r#type = Entry_Type::Directory;
    assert!(write_entry_info(&mut sw, dfi, Entry_Data::None, Entry_Options::default()).is_ok());
    assert!(write_entry_named(
        &mut sw,
        "LICENSE",
        b"license body",
        Entry_Options::default()
    )
    .is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let data = mem.borrow().data.clone();

    // Progress on open_member + extract.
    let log = Rc::new(RefCell::new(Progress_Log {
        calls: Vec::new(),
        cancel_at: 0,
    }));
    let opts = Compress_Options {
        progress: Some(log.clone()),
        progress_interval: 4096,
        ..Compress_Options::default()
    };
    let mut r = Reader::default();
    assert_eq!(
        open_from_bytes(&mut r, &data, opts, Read_Options::default()),
        Ok(())
    );
    let fi = find_default(&r, "TEXT.TXT");
    let mut m = open_member_default(&r, fi.handle);
    let (got, gerr) = read_stream_partial(m.as_mut(), 4096);
    assert!(gerr.is_none());
    assert_eq!(got, text);
    close_member(m);
    let calls = log.borrow().calls.clone();
    assert!(calls.len() >= text.len() / 4096, "calls {}", calls.len());
    let last = &calls[calls.len() - 1];
    assert_eq!(last.bytes_out, fi.size);
    assert_eq!(last.total_out, fi.size);
    assert_eq!(last.member, "TEXT.TXT");
    assert_eq!(last.member_index, fi.handle.index);
    assert_eq!(last.member_count, r.items.len() as i64);
    assert_eq!(last.archive_total_in, data.len() as i64);
    assert_eq!(last.total_in, fi.compressed_size);
    assert_eq!(last.bytes_in, fi.compressed_size);
    let folder_idx = r.items[fi.handle.index as usize].folder as usize;
    let folder = &r.streams.folders[folder_idx];
    let folder_end = r.streams.pack_offsets[folder.first_pack as usize] + folder.pack_size;
    assert_eq!(last.archive_in, folder_end);
    assert!(last.archive_in <= last.archive_total_in);
    // monotonic
    let mut i: usize = 1;
    while i < calls.len() {
        assert!(calls[i].bytes_out >= calls[i - 1].bytes_out);
        assert!(calls[i].bytes_in >= calls[i - 1].bytes_in);
        assert!(calls[i].archive_in >= calls[i - 1].archive_in);
        i += 1;
    }

    // Cancel after one report.
    log.borrow_mut().calls.clear();
    log.borrow_mut().cancel_at = 1;
    let mut out: Vec<u8> = Vec::new();
    let err = extract_to_dynamic(&mut r, fi.handle, &mut out, Read_Options::default());
    assert_eq!(err, Err(Error::compress(Compress_General_Error::Canceled)));
    assert_eq!(log.borrow().calls.len(), 1);
    log.borrow_mut().cancel_at = 0;

    // Handles and iterator current.
    let mut it = iterator_create(&r);
    assert!(current_entry(&it).is_none());
    let mut sink: Vec<u8> = Vec::new();
    assert_eq!(
        extract_current_to_dynamic(&mut it, &mut sink, Read_Options::default()),
        Err(Error::General(General_Error::No_Current_Member))
    );
    assert_eq!(
        open_current(&mut it, Read_Options::default()).err(),
        Some(Error::General(General_Error::No_Current_Member))
    );
    loop {
        let next = iterate(&mut it);
        match next {
            Some(_) => {}
            None => break,
        }
    }
    assert!(current_entry(&it).is_none());
    iterator_destroy(&mut it);
    let mut stale = fi.handle;
    stale.generation += 1;
    assert_eq!(
        extract_to_dynamic(&mut r, stale, &mut sink, Read_Options::default()),
        Err(Error::General(General_Error::Not_Found))
    );
    assert_eq!(
        open_member(&mut r, stale, Read_Options::default()).err(),
        Some(Error::General(General_Error::Not_Found))
    );
    assert_eq!(
        find(&r, "missing").err(),
        Some(Error::General(General_Error::Not_Found))
    );

    // Output limit before write.
    let mut r_lim = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut r_lim,
            &data,
            Compress_Options {
                max_output_size: 999,
                ..Compress_Options::default()
            },
            Read_Options::default()
        ),
        Ok(())
    );
    let lfi = find_default(&r_lim, "TEXT.TXT");
    let mut lout: Vec<u8> = Vec::new();
    assert_eq!(
        extract_to_dynamic(&mut r_lim, lfi.handle, &mut lout, Read_Options::default()),
        Err(Error::compress(Compress_General_Error::Output_Too_Short))
    );
    assert!(lout.is_empty());
    assert_eq!(
        open_member(&mut r_lim, lfi.handle, Read_Options::default()).err(),
        Some(Error::compress(Compress_General_Error::Output_Too_Short))
    );
    close_reader(&mut r_lim);

    // Memory limit.
    let mut r_mem = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut r_mem,
            &data,
            Compress_Options {
                max_memory: 1000,
                ..Compress_Options::default()
            },
            Read_Options::default()
        ),
        Ok(())
    );
    let mfi = find_default(&r_mem, "TEXT.TXT");
    let mut mout: Vec<u8> = Vec::new();
    assert_eq!(
        extract_to_dynamic(&mut r_mem, mfi.handle, &mut mout, Read_Options::default()),
        Err(Error::compress(
            Compress_General_Error::Memory_Limit_Exceeded
        ))
    );
    close_reader(&mut r_mem);

    close_reader(&mut r);

    // Unsupported sources and options.
    let mut rr = Reader::default();
    let nonseek = Non_Seekable {
        inner: Shared_Memory(Rc::new(RefCell::new(Memory_File {
            data: data.clone(),
            position: 0,
            seekable: true,
        }))),
    };
    assert_eq!(
        open_from_stream(
            &mut rr,
            Box::new(nonseek),
            Compress_Options::default(),
            Read_Options::default()
        ),
        Err(Error::General(General_Error::Not_Seekable))
    );
    assert_eq!(
        open_from_bytes(
            &mut rr,
            &data,
            Compress_Options {
                max_output_size: -1,
                ..Compress_Options::default()
            },
            Read_Options::default()
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        open_from_bytes(
            &mut rr,
            &data,
            Compress_Options::default(),
            Read_Options {
                password: String::new(),
                max_key_derivations: -1
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );

    // Read sizes across chunk sizes.
    let mut rr2 = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut rr2,
            &data,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let rfi = find_default(&rr2, "TEXT.TXT");
    let chunk_sizes = [1usize, 7, 4096, 1 << 17];
    let mut ci: usize = 0;
    while ci < chunk_sizes.len() {
        let mut mm = open_member_default(&rr2, rfi.handle);
        let (bytes, err) = read_stream_partial(mm.as_mut(), chunk_sizes[ci]);
        assert!(err.is_none());
        assert_eq!(bytes, text);
        close_member(mm);
        ci += 1;
    }
    close_reader(&mut rr2);

    // Generic extract_current alternate.
    let mut rr3 = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut rr3,
            &data,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let mut it3 = iterator_create(&rr3);
    let mut license_ok = false;
    loop {
        let next = iterate(&mut it3);
        let entry = match next {
            Some(v) => v,
            None => break,
        };
        if entry.0.path == "LICENSE" {
            let mut buf: Vec<u8> = Vec::new();
            assert_eq!(
                extract_current_to_dynamic(&mut it3, &mut buf, Read_Options::default()),
                Ok(())
            );
            assert_eq!(buf, b"license body");
            license_ok = true;
        }
    }
    assert!(license_ok);
    iterator_destroy(&mut it3);
    close_reader(&mut rr3);
}

#[test]
fn test_reader_corruption_synthetic() {
    let text = write_text();
    let random = write_random(20_000, 77);
    let methods = [
        Method::Store,
        Method::LZMA,
        Method::LZMA2,
        Method::PPMd_H,
        Method::BZip2,
        Method::Deflate,
        Method::Deflate64,
    ];
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let (st, mem) = memory_file();
        let mut sw = Writer::default();
        assert!(create_from_stream(
            &mut sw,
            Box::new(st),
            Writer_Options {
                method,
                solid: false,
                ..Writer_Options::default()
            }
        )
        .is_ok());
        assert!(write_entry_named(&mut sw, "a.txt", &text, Entry_Options::default()).is_ok());
        assert!(write_entry_named(&mut sw, "b.bin", &random, Entry_Options::default()).is_ok());
        assert!(commit(&mut sw).is_ok());
        close_writer(&mut sw);
        let base = mem.borrow().data.clone();
        // packed region is 32..header_start
        let packed_end = {
            let mut r = Reader::default();
            assert_eq!(
                open_from_bytes(
                    &mut r,
                    &base,
                    Compress_Options::default(),
                    Read_Options::default()
                ),
                Ok(())
            );
            let hs = r.header_start as usize;
            close_reader(&mut r);
            hs
        };
        if packed_end <= 33 {
            mi += 1;
            continue;
        }
        let mut seed = 0x12345678u64 ^ (mi as u64).wrapping_mul(6364136223846793005);
        let mut flip: usize = 0;
        while flip < 12 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let mut work = base.clone();
            let at = 32 + (seed as usize % (packed_end - 32));
            work[at] ^= 1u8 << ((seed >> 29) & 7);
            let mut r = Reader::default();
            if open_from_bytes(
                &mut r,
                &work,
                Compress_Options::default(),
                Read_Options::default(),
            )
            .is_ok()
            {
                let mut it = iterator_create(&r);
                loop {
                    let next = iterate(&mut it);
                    let entry = match next {
                        Some(v) => v,
                        None => break,
                    };
                    let fi = entry.0;
                    if fi.r#type == Entry_Type::Directory {
                        continue;
                    }
                    let mut got: Vec<u8> = Vec::new();
                    let err =
                        extract_current_to_dynamic(&mut it, &mut got, Read_Options::default());
                    if err.is_ok() {
                        assert_eq!(got.len() as i64, fi.size);
                        if let Some(crc) = fi.crc32 {
                            assert_eq!(crate::deps::hash::crc32::crc32(&got, 0), crc);
                        }
                    }
                    match open_member(&r, fi.handle, Read_Options::default()) {
                        Ok(mut mm) => {
                            let (streamed, read_err) = read_stream_partial(mm.as_mut(), 4096);
                            assert_eq!(read_err.is_none(), err.is_ok());
                            if read_err.is_none() && err.is_ok() {
                                assert_eq!(streamed, got);
                            }
                            close_member(mm);
                        }
                        Err(_) => assert!(err.is_err()),
                    }
                }
                iterator_destroy(&mut it);
                close_reader(&mut r);
            }
            flip += 1;
        }
        mi += 1;
    }
}

struct Hiccup_Stream {
    data: Vec<u8>,
    pos: i64,
    hiccups: i32,
    pending: i32,
    stall_at: i64,
    stall_end: i64,
    read_at: bool,
    seekable: bool,
}

#[derive(Clone)]
struct Hiccup_Handle(Rc<RefCell<Hiccup_Stream>>);

impl Stream for Hiccup_Handle {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, Io_Error> {
        let mut h = self.0.borrow_mut();
        let at = h.pos;
        if h.stall_at > 0 && at >= h.stall_at && at < h.stall_end {
            return Ok(0);
        }
        if h.pending < h.hiccups {
            h.pending += 1;
            return Ok(0);
        }
        h.pending = 0;
        if at < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        if at >= h.data.len() as i64 {
            return Err(Io_Error::EOF);
        }
        let mut end = h.data.len() as i64;
        if at + 7 < end {
            end = at + 7;
        }
        if h.stall_at > 0 && at < h.stall_at && end > h.stall_at {
            end = h.stall_at;
        }
        let mut n = (end - at) as usize;
        if n > p.len() {
            n = p.len();
        }
        let start = at as usize;
        let mut i: usize = 0;
        while i < n {
            p[i] = h.data[start + i];
            i += 1;
        }
        h.pos += n as i64;
        return Ok(n);
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        let mut h = self.0.borrow_mut();
        if !h.seekable {
            return Err(Io_Error::Unsupported);
        }
        let target = match whence {
            Seek_From::Start => offset,
            Seek_From::Current => h.pos + offset,
            Seek_From::End => h.data.len() as i64 + offset,
        };
        if target < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        h.pos = target;
        return Ok(target);
    }

    fn size(&mut self) -> Result<i64, Io_Error> {
        let h = self.0.borrow();
        if !h.seekable {
            return Err(Io_Error::Unsupported);
        }
        return Ok(h.data.len() as i64);
    }

    fn read_at(&mut self, p: &mut [u8], offset: i64) -> Result<usize, Io_Error> {
        let mut h = self.0.borrow_mut();
        if !h.read_at {
            return Err(Io_Error::Unsupported);
        }
        let at = offset;
        if h.stall_at > 0 && at >= h.stall_at && at < h.stall_end {
            return Ok(0);
        }
        if h.pending < h.hiccups {
            h.pending += 1;
            return Ok(0);
        }
        h.pending = 0;
        if at < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        if at >= h.data.len() as i64 {
            return Err(Io_Error::EOF);
        }
        let mut end = h.data.len() as i64;
        if at + 7 < end {
            end = at + 7;
        }
        if h.stall_at > 0 && at < h.stall_at && end > h.stall_at {
            end = h.stall_at;
        }
        let mut n = (end - at) as usize;
        if n > p.len() {
            n = p.len();
        }
        let start = at as usize;
        let mut i: usize = 0;
        while i < n {
            p[i] = h.data[start + i];
            i += 1;
        }
        return Ok(n);
    }
}

fn hiccup_stream(h: &Rc<RefCell<Hiccup_Stream>>) -> Box<dyn Stream> {
    return Box::new(Hiccup_Handle(Rc::clone(h)));
}

fn is_no_progress(err: &Error) -> bool {
    match err {
        Error::Io(inner) => return *inner == Io_Error::No_Progress,
        Error::Compress(inner) => match inner {
            Compress_Error::General(g) => {
                return *g == Compress_General_Error::Incompatible_Options
            }
            Compress_Error::BCJ2(_) => return false,
        },
        Error::General(_) => return false,
        Error::SevenZ(_) => return false,
        Error::Os(_) => return false,
    }
}

fn read_all_hiccup(stream: Box<dyn Stream>, want: &[u8]) -> (Vec<Error>, Option<Error>) {
    let mut r = Reader::default();
    let open_res = open_from_stream(
        &mut r,
        stream,
        Compress_Options::default(),
        Read_Options::default(),
    );
    match open_res {
        Ok(()) => {}
        Err(err) => return (Vec::new(), Some(err)),
    }
    let mut it = iterator_create(&r);
    let mut results: Vec<Error> = Vec::new();
    loop {
        let next = iterate(&mut it);
        let entry = match next {
            Some(v) => v,
            None => break,
        };
        let _ = entry;
        let mut got: Vec<u8> = Vec::new();
        let err = extract_current_to_dynamic(&mut it, &mut got, Read_Options::default());
        if err.is_ok() && got != want {
            results.push(Error::SevenZ(SevenZ_Error::Truncated));
        } else {
            match err {
                Ok(()) => results.push(Error::General(General_Error::None)),
                Err(e) => results.push(e),
            }
        }
    }
    let (_, it_err) = iterator_error(&it);
    iterator_destroy(&mut it);
    close_reader(&mut r);
    if let Some(err) = it_err {
        results.push(err);
    } else {
        results.push(Error::General(General_Error::None));
    }
    return (results, None);
}

#[test]
fn test_read_hiccups_ports() {
    let text = write_text();
    let (st, mem) = memory_file();
    let mut sw = Writer::default();
    assert!(create_from_stream(
        &mut sw,
        Box::new(st),
        Writer_Options {
            solid: false,
            ..Writer_Options::default()
        }
    )
    .is_ok());
    assert!(write_entry_named(&mut sw, "lzma.txt", &text, Entry_Options::default()).is_ok());
    let mut op = Entry_Options::default();
    op.method = Method::Store;
    assert!(write_entry_named(&mut sw, "copy.txt", &text, op).is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let data = mem.borrow().data.clone();

    let hiccups_list = [0i32, 3, 100, 101, i32::MAX];
    let mut read_at_i: usize = 0;
    while read_at_i < 2 {
        let read_at = read_at_i == 1;
        let mut hi: usize = 0;
        while hi < hiccups_list.len() {
            let hiccups = hiccups_list[hi];
            let h = Rc::new(RefCell::new(Hiccup_Stream {
                data: data.clone(),
                pos: 0,
                hiccups,
                pending: 0,
                stall_at: 0,
                stall_end: 0,
                read_at,
                seekable: true,
            }));
            let mut r = Reader::default();
            let res = open_from_stream(
                &mut r,
                hiccup_stream(&h),
                Compress_Options::default(),
                Read_Options::default(),
            );
            if hiccups > 100 {
                assert!(
                    res.is_err() && is_no_progress(&res.err().unwrap()),
                    "open read_at {} hiccups {}: {:?}",
                    read_at,
                    hiccups,
                    res
                );
            } else {
                assert_eq!(res, Ok(()), "open read_at {} hiccups {}", read_at, hiccups);
                close_reader(&mut r);
            }
            let h2 = Rc::new(RefCell::new(Hiccup_Stream {
                data: data.clone(),
                pos: 0,
                hiccups,
                pending: 0,
                stall_at: 0,
                stall_end: 0,
                read_at,
                seekable: true,
            }));
            let (results, open_err) = read_all_hiccup(hiccup_stream(&h2), &text);
            if hiccups > 100 {
                assert!(
                    open_err.is_some() && is_no_progress(&open_err.unwrap()),
                    "read_all read_at {} hiccups {}: {:?}",
                    read_at,
                    hiccups,
                    open_err
                );
            } else {
                assert!(open_err.is_none());
                assert_eq!(
                    results.len(),
                    3,
                    "read_at {} hiccups {} results {:?}",
                    read_at,
                    hiccups,
                    results
                );
            }
            hi += 1;
        }
        // Find stored second copy index.
        let mut stored: i64 = 0;
        let mut idx: usize = 32;
        while idx + text.len() <= data.len() {
            if &data[idx..idx + text.len()] == &text[..] {
                stored = idx as i64;
                break;
            }
            idx += 1;
        }
        stored += 100;
        let windows = [(40i64, 48i64), (stored, stored + 8)];
        let mut wi: usize = 0;
        while wi < windows.len() {
            let h = Rc::new(RefCell::new(Hiccup_Stream {
                data: data.clone(),
                pos: 0,
                hiccups: 0,
                pending: 0,
                stall_at: windows[wi].0,
                stall_end: windows[wi].1,
                read_at,
                seekable: true,
            }));
            let (results, open_err) = read_all_hiccup(hiccup_stream(&h), &text);
            let mut ok = open_err.is_none() && results.len() == 3;
            if ok {
                let stalled = if wi == 0 { 0 } else { 1 };
                ok = is_no_progress(&results[stalled])
                    && results[1 - stalled] == Error::General(General_Error::None);
            }
            assert!(
                ok,
                "read_at {} stall window {} open {:?} results {:?}",
                read_at, wi, open_err, results
            );
            wi += 1;
        }
        read_at_i += 1;
    }
}

#[test]
fn test_write_read_hiccups_ports() {
    let text = write_text();
    let hiccups_list = [0i32, 3, 100, 101, i32::MAX];
    let mut hi: usize = 0;
    while hi < hiccups_list.len() {
        let hiccups = hiccups_list[hi];
        let mut sized_i: usize = 0;
        while sized_i < 2 {
            let sized = sized_i == 1;
            let (st, mem) = memory_file();
            let mut sw = Writer::default();
            assert!(create_from_stream(&mut sw, Box::new(st), Writer_Options::default()).is_ok());
            let h = Rc::new(RefCell::new(Hiccup_Stream {
                data: text.clone(),
                pos: 0,
                hiccups,
                pending: 0,
                stall_at: 0,
                stall_end: 0,
                read_at: false,
                seekable: false,
            }));
            let mut fi = File_Info::default();
            fi.path = "a.txt".to_string();
            fi.r#type = Entry_Type::Regular;
            fi.size = if sized { text.len() as i64 } else { -1 };
            let mut reader = Hiccup_Handle(Rc::clone(&h));
            let mut err = write_entry_info(
                &mut sw,
                fi,
                Entry_Data::Reader(&mut reader),
                Entry_Options::default(),
            );
            if err.is_ok() {
                err = commit(&mut sw);
            }
            close_writer(&mut sw);
            if hiccups > 100 {
                assert!(
                    err.is_err() && is_no_progress(&err.err().unwrap()),
                    "hiccups {} sized {}: {:?}",
                    hiccups,
                    sized,
                    err
                );
                sized_i += 1;
                continue;
            }
            assert_eq!(err, Ok(()), "hiccups {} sized {}", hiccups, sized);
            let data = mem.borrow().data.clone();
            let back = Rc::new(RefCell::new(Hiccup_Stream {
                data,
                pos: 0,
                hiccups: 0,
                pending: 0,
                stall_at: 0,
                stall_end: 0,
                read_at: true,
                seekable: true,
            }));
            let (results, open_err) = read_all_hiccup(hiccup_stream(&back), &text);
            assert!(
                open_err.is_none()
                    && results.len() == 2
                    && results[0] == Error::General(General_Error::None)
                    && results[1] == Error::General(General_Error::None),
                "hiccups {} sized {} read back {:?} {:?}",
                hiccups,
                sized,
                open_err,
                results
            );
            sized_i += 1;
        }
        hi += 1;
    }
}

#[test]
fn test_encrypt_key_limit_and_password_options() {
    let text = write_text();
    let names = ["0.txt", "1.txt", "2.txt", "3.txt", "4.txt", "5.txt"];
    let passwords = [
        "Limit-Heron-0",
        "Limit-Heron-1",
        "Limit-Heron-2",
        "Limit-Heron-3",
        "Limit-Heron-4",
        "Limit-Heron-5",
    ];
    let (st, mem) = memory_file();
    let mut sw = Writer::default();
    assert!(create_from_stream(
        &mut sw,
        Box::new(st),
        Writer_Options {
            kdf_power: 1,
            ..Writer_Options::default()
        }
    )
    .is_ok());
    let mut i: usize = 0;
    while i < names.len() {
        let mut op = Entry_Options::default();
        op.password = Some(passwords[i].to_string());
        assert!(write_entry_named(&mut sw, names[i], &text, op).is_ok());
        i += 1;
    }
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let data = mem.borrow().data.clone();
    assert_eq!(count_folders(&data, "Limit-Heron-0"), 6);

    let mut r = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut r,
            &data,
            Compress_Options::default(),
            Read_Options {
                password: String::new(),
                max_key_derivations: -1
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let steps: [(usize, Option<Error>, &str); 10] = [
        (0, None, "step0"),
        (1, None, "step1"),
        (2, None, "step2"),
        (3, None, "step3"),
        (4, None, "step4"),
        (4, None, "step4 repeat"),
        (5, None, "step5"),
        (
            0,
            Some(Error::General(General_Error::Limit_Exceeded)),
            "step0 limit",
        ),
        (
            1,
            Some(Error::General(General_Error::Limit_Exceeded)),
            "step1 limit",
        ),
        (2, None, "step2 cache"),
    ];
    assert_eq!(
        open_from_bytes(
            &mut r,
            &data,
            Compress_Options::default(),
            Read_Options {
                password: String::new(),
                max_key_derivations: 6
            }
        ),
        Ok(())
    );
    let mut si: usize = 0;
    while si < steps.len() {
        let step = steps[si];
        let fi = find_default(&r, names[step.0]);
        let mut out: Vec<u8> = Vec::new();
        let ro = Read_Options {
            password: passwords[step.0].to_string(),
            max_key_derivations: 0,
        };
        let err = extract_to_dynamic(&r, fi.handle, &mut out, ro);
        match step.1 {
            None => {
                assert_eq!(err, Ok(()), "{}", step.2);
                assert_eq!(out, text, "{}", step.2);
            }
            Some(expected) => assert_eq!(err, Err(expected), "{}", step.2),
        }
        si += 1;
    }
    close_reader(&mut r);

    // Default limit: exactly 16 derivations.
    assert_eq!(
        open_from_bytes(
            &mut r,
            &data,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let mut extracted: usize = 0;
    let mut err = Ok(());
    while err.is_ok() && extracted <= 2 * 16 {
        let idx = extracted % names.len();
        let fi = find_default(&r, names[idx]);
        let mut out: Vec<u8> = Vec::new();
        let ro = Read_Options {
            password: passwords[idx].to_string(),
            max_key_derivations: 0,
        };
        err = extract_to_dynamic(&r, fi.handle, &mut out, ro);
        if err.is_ok() {
            extracted += 1;
        }
    }
    assert_eq!(extracted, 16);
    assert_eq!(err, Err(Error::General(General_Error::Limit_Exceeded)));
    close_reader(&mut r);

    // Password options and deterministic conflicts.
    let (st2, mem2) = memory_file();
    let mut sw2 = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut sw2,
            Box::new(st2),
            Writer_Options {
                password: WRITE_PASSWORD.to_string(),
                deterministic: true,
                ..Writer_Options::default()
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let _ = mem2;
    let (st3, mem3) = memory_file();
    let mut sw3 = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut sw3,
            Box::new(st3),
            Writer_Options {
                kdf_power: -1,
                ..Writer_Options::default()
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let _ = mem3;
    let (st4, mem4) = memory_file();
    let mut sw4 = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut sw4,
            Box::new(st4),
            Writer_Options {
                kdf_power: 25,
                ..Writer_Options::default()
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let _ = mem4;
    let (st5, mem5) = memory_file();
    let mut sw5 = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut sw5,
            Box::new(st5),
            Writer_Options {
                kdf_power: 24,
                password: WRITE_PASSWORD.to_string(),
                ..Writer_Options::default()
            }
        ),
        Ok(())
    );
    close_writer(&mut sw5);
    let _ = mem5;

    let (st6, mem6) = memory_file();
    let mut sw6 = Writer::default();
    assert!(create_from_stream(
        &mut sw6,
        Box::new(st6),
        Writer_Options {
            deterministic: true,
            ..Writer_Options::default()
        }
    )
    .is_ok());
    let mut op = Entry_Options::default();
    op.password = Some(WRITE_PASSWORD.to_string());
    assert_eq!(
        write_entry_named(&mut sw6, "a.txt", &text, op.clone()),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut dfi = File_Info::default();
    dfi.path = "dir".to_string();
    dfi.r#type = Entry_Type::Directory;
    assert_eq!(
        write_entry_info(&mut sw6, dfi, Entry_Data::None, op.clone()),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        write_directory(&mut sw6, "/does-not-exist", "", op.clone()),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert!(write_entry_named(&mut sw6, "b.txt", &text, Entry_Options::default()).is_ok());
    assert!(commit(&mut sw6).is_ok());
    close_writer(&mut sw6);
    let _ = mem6;

    // kdf_power 3 writes power 3; 0 writes 19; salts differ between archives; IVs differ between streams of one archive.
    let powers = [3i32, 0];
    let mut salts: [Vec<u8>; 2] = [Vec::new(), Vec::new()];
    let mut pi: usize = 0;
    while pi < 2 {
        let power = powers[pi];
        let (stp, memp) = memory_file();
        let mut swp = Writer::default();
        assert!(create_from_stream(
            &mut swp,
            Box::new(stp),
            Writer_Options {
                password: WRITE_PASSWORD.to_string(),
                kdf_power: power,
                ..Writer_Options::default()
            }
        )
        .is_ok());
        assert!(write_entry_named(&mut swp, "a.txt", &text, Entry_Options::default()).is_ok());
        let mut op = Entry_Options::default();
        op.method = Method::Store;
        assert!(write_entry_named(&mut swp, "b.txt", &text, op).is_ok());
        assert!(commit(&mut swp).is_ok());
        close_writer(&mut swp);
        let out = memp.borrow().data.clone();
        let mut rp = Reader::default();
        assert_eq!(
            open_from_bytes(
                &mut rp,
                &out,
                Compress_Options::default(),
                Read_Options {
                    password: WRITE_PASSWORD.to_string(),
                    max_key_derivations: 0
                }
            ),
            Ok(())
        );
        let mut props_list: Vec<Vec<u8>> = Vec::new();
        let mut fi: usize = 0;
        while fi < rp.streams.folders.len() {
            let f = &rp.streams.folders[fi];
            let mut ci: usize = 0;
            while ci < f.coder_count as usize {
                let c = &rp.streams.coders[f.first_coder as usize + ci];
                if c.kind == Coder_Kind::AES {
                    props_list.push(c.properties.clone());
                }
                ci += 1;
            }
            fi += 1;
        }
        close_reader(&mut rp);
        assert_eq!(props_list.len(), 2, "power {} AES coders", power);
        let want_power = if power == 0 { 19u8 } else { power as u8 };
        let mut k: usize = 0;
        while k < props_list.len() {
            let p = &props_list[k];
            assert_eq!(p.len(), 34);
            assert_eq!(p[0], want_power | 0xC0);
            assert_eq!(p[1], 0xFF);
            k += 1;
        }
        assert_eq!(
            &props_list[0][2..18],
            &props_list[1][2..18],
            "salt differs between folders"
        );
        assert_ne!(
            &props_list[0][18..34],
            &props_list[1][18..34],
            "repeated IV"
        );
        salts[pi] = props_list[0][2..18].to_vec();
        pi += 1;
    }
    assert_ne!(salts[0], salts[1], "two archives share a salt");
}

#[test]
fn test_vfs_read_only_solid_port() {
    let text = write_text();
    let (st, mem) = memory_file();
    let mut sw = Writer::default();
    assert!(create_from_stream(
        &mut sw,
        Box::new(st),
        Writer_Options {
            solid: true,
            method: Method::LZMA2,
            level: Some(1),
            ..Writer_Options::default()
        }
    )
    .is_ok());
    assert!(write_entry_named(
        &mut sw,
        "hello.txt",
        b"hello world",
        Entry_Options::default()
    )
    .is_ok());
    assert!(write_entry_named(
        &mut sw,
        "sub/nested.txt",
        b"nested payload",
        Entry_Options::default()
    )
    .is_ok());
    assert!(write_entry_named(
        &mut sw,
        "sub/deep/leaf.txt",
        b"leaf",
        Entry_Options::default()
    )
    .is_ok());
    assert!(commit(&mut sw).is_ok());
    close_writer(&mut sw);
    let data = mem.borrow().data.clone();

    let mut r = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut r,
            &data,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let sfs = vfs_reader_or_panic(&r, Read_Options::default());
    assert_eq!(sfs.state.borrow().writable, false);
    assert!(sfs.is_dir());
    let mut root_copy = sfs.clone();
    assert_eq!(root_copy.close(), Ok(()));
    assert!(sfs.is_dir(), "closing VFS root is a no-op");

    assert_eq!(
        sfs.read_entire_file("sub/deep/leaf.txt"),
        Ok(b"leaf".to_vec())
    );
    assert_eq!(
        sfs.read_entire_file("hello.txt"),
        Ok(b"hello world".to_vec())
    );
    assert_eq!(
        sfs.read_entire_file("sub/nested.txt"),
        Ok(b"nested payload".to_vec())
    );
    let meta = match sfs.stat("sub/deep/leaf.txt") {
        Ok(value) => value,
        Err(_) => Vfs_Metadata::default(),
    };
    assert_eq!(meta.name, "leaf.txt");
    assert_eq!(meta.path, "/sub/deep/leaf.txt");
    assert_eq!(meta.size, 4);
    assert_eq!(meta.kind, Entry_Type::Regular);
    let root_names = match sfs.read_dir_names(".") {
        Ok(value) => value,
        Err(_) => Vec::new(),
    };
    assert_eq!(root_names.len(), 2);
    assert_eq!(root_names[0], "hello.txt");
    assert_eq!(root_names[1], "sub");
    assert_eq!(sfs.walk_count(), Ok(5));

    let mut f = vfs_open_or_panic(&sfs, "hello.txt");
    let mut buf = [0u8; 5];
    assert_eq!(f.read_at(&mut buf, 0), Ok(5));
    assert_eq!(&buf, b"hello");
    assert_eq!(f.read_at(&mut buf, 6), Ok(5));
    assert_eq!(&buf, b"world");
    assert_eq!(f.read_at(&mut buf, 0), Err(Io_Error::Unsupported));
    assert_eq!(
        sfs.write_entire_file("new.txt", b"nope"),
        Err(Io_Error::Permission_Denied)
    );
    let sub = vfs_open_or_panic(&sfs, "sub");
    assert_eq!(
        sub.open("../hello.txt").err(),
        Some(Io_Error::Permission_Denied)
    );
    assert_eq!(
        sfs.stat("/hello.txt").err(),
        Some(Io_Error::Permission_Denied)
    );

    // Existing handle is closed when the reader closes.
    let mut keep = vfs_open_or_panic(&sfs, "hello.txt");
    close_reader(&mut r);
    let mut tmp = [0u8; 3];
    assert_eq!(keep.read(&mut tmp), Err(Io_Error::Closed));
    assert_eq!(
        reader_to_file(&r, Read_Options::default()).err(),
        Some(Error::Io(Io_Error::Closed))
    );
    let _ = text;
}

#[test]
fn test_vfs_create_and_verify_port() {
    let dir = update_temp_dir("vfs-create");
    let archive = format!("{}/created.7z", dir);
    let mut w = Writer::default();
    assert_eq!(
        create_from_path(
            &mut w,
            &archive,
            Writer_Options {
                solid: true,
                method: Method::LZMA2,
                level: Some(1),
                ..Writer_Options::default()
            }
        ),
        Ok(())
    );
    let sfs = vfs_writer_or_panic(&mut w, Read_Options::default());
    assert_eq!(sfs.make_directory_all("dir/sub"), Ok(()));
    assert_eq!(sfs.write_entire_file("root.txt", b"root data"), Ok(()));
    assert_eq!(
        sfs.write_entire_file("dir/sub/item.txt", b"sub data"),
        Ok(())
    );
    let mut f = vfs_create_or_panic(&sfs, "streamed.txt");
    assert_eq!(f.write(b"abcdef"), Ok(6));
    assert_eq!(f.zero_range(1, 1), Ok(()));
    assert_eq!(f.truncate(4), Ok(()));
    assert_eq!(f.close(), Ok(()));
    assert_eq!(
        sfs.read_entire_file("streamed.txt"),
        Ok(b"a\x00cd".to_vec())
    );
    assert_eq!(commit(&mut w), Ok(()));
    close_writer(&mut w);

    let mut r = Reader::default();
    assert_eq!(
        open_from_path(
            &mut r,
            &archive,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let rfs = vfs_reader_or_panic(&r, Read_Options::default());
    assert_eq!(rfs.read_entire_file("root.txt"), Ok(b"root data".to_vec()));
    assert_eq!(
        rfs.read_entire_file("dir/sub/item.txt"),
        Ok(b"sub data".to_vec())
    );
    assert_eq!(
        rfs.read_entire_file("streamed.txt"),
        Ok(b"a\x00cd".to_vec())
    );
    close_reader(&mut r);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_vfs_update_path_and_stream_port() {
    let dir = update_temp_dir("vfs-update");
    let archive = format!("{}/update.7z", dir);
    let initial = make_archive(
        &[
            update_entry("hello.txt", b"hello world"),
            update_entry("sub/nested.txt", b"nested payload"),
            update_entry("sub/deep/leaf.txt", b"leaf"),
        ],
        Writer_Options {
            solid: true,
            method: Method::LZMA2,
            level: Some(1),
            ..Writer_Options::default()
        },
    );
    assert!(std::fs::write(&archive, &initial).is_ok());

    let mut w = Writer::default();
    assert_eq!(
        update_from_path(
            &mut w,
            &archive,
            Writer_Options {
                method: Method::LZMA2,
                level: Some(1),
                ..Writer_Options::default()
            }
        ),
        Ok(())
    );
    let sfs = vfs_writer_or_panic(&mut w, Read_Options::default());
    assert_eq!(sfs.write_entire_file("hello.txt", b"updated hello"), Ok(()));
    assert_eq!(sfs.write_entire_file("added.txt", b"brand new"), Ok(()));
    assert_eq!(sfs.remove("sub/deep/leaf.txt"), Ok(()));
    assert_eq!(sfs.rename("sub", "moved"), Ok(()));
    assert_eq!(commit(&mut w), Ok(()));
    close_writer(&mut w);

    let mut r = Reader::default();
    assert_eq!(
        open_from_path(
            &mut r,
            &archive,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let rfs = vfs_reader_or_panic(&r, Read_Options::default());
    assert_eq!(
        rfs.read_entire_file("hello.txt"),
        Ok(b"updated hello".to_vec())
    );
    assert_eq!(rfs.read_entire_file("added.txt"), Ok(b"brand new".to_vec()));
    assert_eq!(
        rfs.read_entire_file("sub/deep/leaf.txt").err(),
        Some(Io_Error::EOF)
    );
    assert_eq!(
        rfs.read_entire_file("sub/nested.txt").err(),
        Some(Io_Error::EOF)
    );
    assert_eq!(
        rfs.read_entire_file("moved/nested.txt"),
        Ok(b"nested payload".to_vec())
    );
    close_reader(&mut r);

    // Update stream: appending allowed, removal unsupported.
    let stream_archive = format!("{}/stream.7z", dir);
    assert!(std::fs::write(&stream_archive, &initial).is_ok());
    let (st, mem) = memory_file();
    mem.borrow_mut().data = initial.clone();
    let mut sw = Writer::default();
    assert_eq!(
        update_from_stream(
            &mut sw,
            Box::new(st),
            Writer_Options {
                method: Method::LZMA2,
                level: Some(1),
                ..Writer_Options::default()
            }
        ),
        Ok(())
    );
    let ssfs = vfs_writer_or_panic(&mut sw, Read_Options::default());
    assert_eq!(ssfs.write_entire_file("appended.txt", b"appended"), Ok(()));
    assert_eq!(ssfs.remove("hello.txt"), Err(Io_Error::Unsupported));
    assert_eq!(commit(&mut sw), Ok(()));
    close_writer(&mut sw);
    let bytes = mem.borrow().data.clone();
    let mut sr = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut sr,
            &bytes,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let srfs = vfs_reader_or_panic(&sr, Read_Options::default());
    assert_eq!(
        srfs.read_entire_file("hello.txt"),
        Ok(b"hello world".to_vec())
    );
    assert_eq!(
        srfs.read_entire_file("appended.txt"),
        Ok(b"appended".to_vec())
    );
    close_reader(&mut sr);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_vfs_read_only_handle_and_links_and_encryption_port() {
    let dir = update_temp_dir("vfs-misc");
    let archive = format!("{}/links.7z", dir);
    let (st, mem) = memory_file();
    let mut sw = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut sw,
            Box::new(st),
            Writer_Options {
                method: Method::LZMA2,
                level: Some(1),
                ..Writer_Options::default()
            }
        ),
        Ok(())
    );
    assert_eq!(
        write_entry_named(&mut sw, "target.txt", b"target", Entry_Options::default()),
        Ok(())
    );
    let mut lfi = File_Info::default();
    lfi.path = "link".to_string();
    lfi.r#type = Entry_Type::Symlink;
    lfi.link_target = "target.txt".to_string();
    assert_eq!(
        write_entry_info(&mut sw, lfi, Entry_Data::None, Entry_Options::default()),
        Ok(())
    );
    assert_eq!(commit(&mut sw), Ok(()));
    close_writer(&mut sw);
    let bytes = mem.borrow().data.clone();
    assert!(std::fs::write(&archive, &bytes).is_ok());

    let mut w = Writer::default();
    assert_eq!(
        update_from_path(
            &mut w,
            &archive,
            Writer_Options {
                method: Method::LZMA2,
                level: Some(1),
                ..Writer_Options::default()
            }
        ),
        Ok(())
    );
    let sfs = vfs_writer_or_panic(&mut w, Read_Options::default());
    let ro = vfs_open_or_panic(&sfs, "target.txt");
    assert_eq!(ro.read_entire_file("target.txt"), Ok(b"target".to_vec()));
    assert_eq!(ro.open_create("x").err(), Some(Io_Error::Permission_Denied));
    assert_eq!(sfs.rename("link", "moved_link"), Ok(()));
    assert_eq!(commit(&mut w), Ok(()));
    close_writer(&mut w);

    let mut r = Reader::default();
    assert_eq!(
        open_from_path(
            &mut r,
            &archive,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let moved = find_default(&r, "moved_link");
    assert_eq!(moved.r#type, Entry_Type::Symlink);
    assert_eq!(
        find(&r, "link").err(),
        Some(Error::General(General_Error::Not_Found))
    );
    let rfs = vfs_reader_or_panic(&r, Read_Options::default());
    let mut f = vfs_open_or_panic(&rfs, "target.txt");
    close_reader(&mut r);
    let mut buf = [0u8; 3];
    assert_eq!(f.read(&mut buf), Err(Io_Error::Closed));
    assert_eq!(rfs.read_entire_file("target.txt"), Err(Io_Error::Closed));
    let _ = std::fs::remove_dir_all(&dir);

    // Encrypted VFS needs the password before the member becomes readable.
    let (est, emem) = memory_file();
    let mut ew = Writer::default();
    assert_eq!(
        create_from_stream(
            &mut ew,
            Box::new(est),
            Writer_Options {
                password: "secret".to_string(),
                kdf_power: 4,
                unencrypted_header: true,
                method: Method::LZMA2,
                level: Some(1),
                ..Writer_Options::default()
            }
        ),
        Ok(())
    );
    assert_eq!(
        write_entry_named(
            &mut ew,
            "secret.txt",
            b"top secret 7z",
            Entry_Options::default()
        ),
        Ok(())
    );
    assert_eq!(commit(&mut ew), Ok(()));
    close_writer(&mut ew);
    let edata = emem.borrow().data.clone();
    let mut r_ok = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut r_ok,
            &edata,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let okfs = vfs_reader_or_panic(
        &r_ok,
        Read_Options {
            password: "secret".to_string(),
            max_key_derivations: 0,
        },
    );
    assert_eq!(
        okfs.read_entire_file("secret.txt"),
        Ok(b"top secret 7z".to_vec())
    );
    close_reader(&mut r_ok);
    let mut r_no = Reader::default();
    assert_eq!(
        open_from_bytes(
            &mut r_no,
            &edata,
            Compress_Options::default(),
            Read_Options::default()
        ),
        Ok(())
    );
    let nofs = vfs_reader_or_panic(&r_no, Read_Options::default());
    let no_res = nofs.read_entire_file("secret.txt");
    assert!(no_res.is_err(), "read without password must fail");
    close_reader(&mut r_no);
}

#[test]
fn test_sfx_update_port() {
    let dir = update_temp_dir("sfx-update");
    let archive = format!("{}/sfx.exe", dir);
    let all = [
        update_entry("a.txt", b"hello world"),
        update_entry("b.txt", b"payload"),
        update_entry("c.txt", b"appended"),
    ];
    let inner = make_archive(
        &all[..2],
        Writer_Options {
            solid: false,
            ..Writer_Options::default()
        },
    );
    let stub = sfx_build(b"\x7fELF\x02\x01\x01", 5000, &inner);
    assert!(std::fs::write(&archive, &stub).is_ok());

    let mut sw = Writer::default();
    match update_from_path(&mut sw, &archive, Writer_Options::default()) {
        Ok(()) => {}
        Err(err) => panic!("sfx update: {:?}", err),
    }
    assert_eq!(
        write_entry_named(&mut sw, "c.txt", b"appended", Entry_Options::default()),
        Ok(())
    );
    assert_eq!(commit(&mut sw), Ok(()));
    close_writer(&mut sw);

    let data = fs_read_default(&archive);
    assert!(
        data.len() > 5000 && &data[..5000] == &stub[..5000],
        "stub stays"
    );
    check_path_entries(&archive, &update_expect(&all), "");
    let _ = std::fs::remove_dir_all(&dir);
}
