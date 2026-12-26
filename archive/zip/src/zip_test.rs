//!

use crate::*;
use std::sync::{Arc, Mutex};

const WRITE_TEXT: &str =
    "The central directory lists every member, and each local header repeats its name and sizes.\n";
const AES_PASSWORD: &str = "Ostrich-Sesame-42";

struct Memory_File {
    data: Vec<u8>,
    position: usize,
    seekable: bool,
}

impl Memory_File {
    fn new(seekable: bool) -> Memory_File {
        return Memory_File {
            data: Vec::new(),
            position: 0,
            seekable,
        };
    }
}

impl Stream for Memory_File {
    fn query(&mut self) -> Stream_Mode_Set {
        let mut set = Stream_Mode_Set::empty();
        if self.seekable {
            set.insert(Stream_Mode::Read);
            set.insert(Stream_Mode::Read_At);
            set.insert(Stream_Mode::Write);
            set.insert(Stream_Mode::Seek);
            set.insert(Stream_Mode::Size);
            set.insert(Stream_Mode::Flush);
            set.insert(Stream_Mode::Query);
        } else {
            set.insert(Stream_Mode::Write);
            set.insert(Stream_Mode::Flush);
            set.insert(Stream_Mode::Query);
        }
        return set;
    }
    fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        if self.position >= self.data.len() {
            return (0, Io_Error::EOF);
        }
        let mut n = p.len();
        if n > self.data.len() - self.position {
            n = self.data.len() - self.position;
        }
        p[..n].copy_from_slice(&self.data[self.position..self.position + n]);
        self.position += n;
        return (n, Io_Error::None);
    }
    fn read_at(&mut self, p: &mut [u8], offset: i64) -> (usize, Io_Error) {
        if offset < 0 {
            return (0, Io_Error::Invalid_Offset);
        }
        let start = offset as usize;
        if start >= self.data.len() {
            return (0, Io_Error::EOF);
        }
        let mut n = p.len();
        if n > self.data.len() - start {
            n = self.data.len() - start;
        }
        p[..n].copy_from_slice(&self.data[start..start + n]);
        return (n, Io_Error::None);
    }
    fn write(&mut self, p: &[u8]) -> (usize, Io_Error) {
        let end = self.position + p.len();
        if end > self.data.len() {
            self.data.resize(end, 0);
        }
        self.data[self.position..end].copy_from_slice(p);
        self.position = end;
        return (p.len(), Io_Error::None);
    }
    fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, Io_Error) {
        if !self.seekable {
            return (0, Io_Error::Unsupported);
        }
        let base = match whence {
            Seek_From::Start => 0,
            Seek_From::Current => self.position as i64,
            Seek_From::End => self.data.len() as i64,
        };
        let target = base + offset;
        if target < 0 {
            return (0, Io_Error::Invalid_Offset);
        }
        self.position = target as usize;
        return (target, Io_Error::None);
    }
    fn size(&mut self) -> (i64, Io_Error) {
        if !self.seekable {
            return (0, Io_Error::Unsupported);
        }
        return (self.data.len() as i64, Io_Error::None);
    }
}

struct Non_Seekable<'a> {
    inner: Slice_Stream<'a>,
}

impl<'a> Stream for Non_Seekable<'a> {
    fn query(&mut self) -> Stream_Mode_Set {
        let mut set = Stream_Mode_Set::empty();
        set.insert(Stream_Mode::Read);
        set.insert(Stream_Mode::Query);
        return set;
    }
    fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        return self.inner.read(p);
    }
}

struct Hiccup_Stream {
    data: Vec<u8>,
    pos: i64,
    hiccups: i64,
    pending: i64,
    stall_at: i64,
    stall_end: i64,
    read_at: bool,
    seekable: bool,
}

impl Stream for Hiccup_Stream {
    fn query(&mut self) -> Stream_Mode_Set {
        let mut set = Stream_Mode_Set::empty();
        set.insert(Stream_Mode::Read);
        set.insert(Stream_Mode::Query);
        if self.read_at {
            set.insert(Stream_Mode::Read_At);
        }
        if self.seekable {
            set.insert(Stream_Mode::Seek);
            set.insert(Stream_Mode::Size);
        }
        return set;
    }
    fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        return self.read_at_or_stream(p, self.pos, false);
    }
    fn read_at(&mut self, p: &mut [u8], offset: i64) -> (usize, Io_Error) {
        if !self.read_at {
            return (0, Io_Error::Unsupported);
        }
        return self.read_at_or_stream(p, offset, true);
    }
    fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, Io_Error) {
        if !self.seekable {
            return (0, Io_Error::Unsupported);
        }
        let base = match whence {
            Seek_From::Start => 0,
            Seek_From::Current => self.pos,
            Seek_From::End => self.data.len() as i64,
        };
        let target = base + offset;
        if target < 0 {
            return (0, Io_Error::Invalid_Offset);
        }
        self.pos = target;
        return (target, Io_Error::None);
    }
    fn size(&mut self) -> (i64, Io_Error) {
        if !self.seekable {
            return (0, Io_Error::Unsupported);
        }
        return (self.data.len() as i64, Io_Error::None);
    }
}

impl Hiccup_Stream {
    fn read_at_or_stream(&mut self, p: &mut [u8], at: i64, is_at: bool) -> (usize, Io_Error) {
        if self.stall_at > 0 && at >= self.stall_at && at < self.stall_end {
            return (0, Io_Error::None);
        }
        if self.pending < self.hiccups {
            self.pending += 1;
            return (0, Io_Error::None);
        }
        self.pending = 0;
        if at < 0 {
            return (0, Io_Error::Invalid_Offset);
        }
        if at >= self.data.len() as i64 {
            return (0, Io_Error::EOF);
        }
        let mut end = at + 7;
        if end > self.data.len() as i64 {
            end = self.data.len() as i64;
        }
        if self.stall_at > 0 && at < self.stall_at && end > self.stall_at {
            end = self.stall_at;
        }
        let mut n = (end - at) as usize;
        if n > p.len() {
            n = p.len();
            end = at + n as i64;
        }
        p[..n].copy_from_slice(&self.data[at as usize..end as usize]);
        if !is_at {
            self.pos += n as i64;
        }
        return (n, Io_Error::None);
    }
}

struct Hiccup_Reader {
    data: Vec<u8>,
    pos: usize,
    hiccups: i64,
    pending: i64,
}

impl Stream for Hiccup_Reader {
    fn query(&mut self) -> Stream_Mode_Set {
        let mut set = Stream_Mode_Set::empty();
        set.insert(Stream_Mode::Read);
        set.insert(Stream_Mode::Query);
        return set;
    }
    fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        if self.pending < self.hiccups {
            self.pending += 1;
            return (0, Io_Error::None);
        }
        self.pending = 0;
        if self.pos >= self.data.len() {
            return (0, Io_Error::EOF);
        }
        let mut n = p.len().min(7);
        if n > self.data.len() - self.pos {
            n = self.data.len() - self.pos;
        }
        p[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
        self.pos += n;
        return (n, Io_Error::None);
    }
}

fn write_text() -> Vec<u8> {
    let mut s = String::new();
    let mut i: usize = 0;
    while i < 64 {
        s.push_str(WRITE_TEXT);
        i += 1;
    }
    return s.into_bytes();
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

fn read_all_stream(mut s: impl Stream, chunk_size: usize) -> (Vec<u8>, Io_Error) {
    let mut out = Vec::new();
    let mut buf = vec![0u8; chunk_size];
    loop {
        let r = s.read(&mut buf);
        out.extend_from_slice(&buf[..r.0]);
        if r.1 == Io_Error::EOF {
            return (out, Io_Error::None);
        }
        if r.1 != Io_Error::None {
            return (out, r.1);
        }
    }
}

fn extract_current(it: &Iterator<'_>, options: Read_Options) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    match extract_current_to_dynamic(it, &mut out, &options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(out);
}

#[test]
fn test_write_methods_round_trip() {
    let methods = [
        Method::Store,
        Method::Deflate,
        Method::Deflate64,
        Method::BZip2,
        Method::LZMA,
        Method::PPMd_I,
        Method::XZ,
    ];
    let text = write_text();
    let random = write_random(40_000, 1);
    let mut mi: usize = 0;
    while mi < methods.len() {
        let method = methods[mi];
        let mut mode: usize = 0;
        while mode < 2 {
            let streaming = mode == 1;
            let mut out = Memory_File::new(!streaming);
            let options = Writer_Options {
                method,
                comment: "archive comment ✓".to_string(),
                ..Writer_Options::default()
            };
            let mut zw = create_from_stream(&mut out, options).expect("create");
            zw.write_entry("empty.txt", Entry_Data::None, Entry_Options::default())
                .expect("empty");
            zw.write_entry(
                "text.txt",
                Entry_Data::Bytes(&text),
                Entry_Options::default(),
            )
            .expect("text");
            zw.write_entry(
                "random.bin",
                Entry_Data::Bytes(&random),
                Entry_Options::default(),
            )
            .expect("random");
            let mut reader = Hiccup_Reader {
                data: text.clone(),
                pos: 0,
                hiccups: 0,
                pending: 0,
            };
            zw.write_entry(
                "known.txt",
                Entry_Data::Reader(&mut reader),
                Entry_Options::default(),
            )
            .expect("known");
            let mut unknown = Non_Seekable {
                inner: Slice_Stream::new(text.as_slice()),
            };
            zw.write_entry_with_info(
                &File_Info {
                    path: "unknown.txt".to_string(),
                    r#type: Entry_Type::Regular,
                    size: -1,
                    ..File_Info::default()
                },
                Entry_Data::Reader(&mut unknown),
                Entry_Options::default(),
            )
            .expect("unknown");
            let mut dir_fi = File_Info::default();
            dir_fi.path = "dir".to_string();
            dir_fi.r#type = Entry_Type::Directory;
            zw.write_entry_with_info(&dir_fi, Entry_Data::None, Entry_Options::default())
                .expect("dir");
            let mut link_fi = File_Info::default();
            link_fi.path = "dir/link".to_string();
            link_fi.r#type = Entry_Type::Symlink;
            link_fi.link_target = "../text.txt".to_string();
            zw.write_entry_with_info(&link_fi, Entry_Data::None, Entry_Options::default())
                .expect("link");
            let mut owned = File_Info::default();
            owned.path = "owned.txt".to_string();
            owned.r#type = Entry_Type::Regular;
            owned.uid = 1000;
            owned.gid = 1001;
            owned.unix_mode = 0o750;
            owned.modification_time = 1_700_000_000 * 1_000_000_000;
            owned.access_time = 1_600_000_000 * 1_000_000_000;
            owned.creation_time = 1_500_000_000 * 1_000_000_000;
            zw.write_entry_with_info(&owned, Entry_Data::Bytes(&text), Entry_Options::default())
                .expect("owned");
            zw.commit().expect("commit");
            zw.close();
            let data = out.data.clone();
            let r = open_from_bytes(&data, Compress_Options::default()).expect("open");
            assert_eq!(r.info().comment, "archive comment ✓");
            let mut it = r.iterator_create();
            let expected_names = [
                "empty.txt",
                "text.txt",
                "random.bin",
                "known.txt",
                "unknown.txt",
                "dir",
                "dir/link",
                "owned.txt",
            ];
            let expected_methods = [
                Method::Store,
                method,
                Method::Store,
                method,
                method,
                Method::Store,
                Method::Store,
                method,
            ];
            let mut index: i32 = 0;
            loop {
                let (fi, idx, ok) = iterate(&mut it);
                if !ok {
                    break;
                }
                assert_eq!(idx, index);
                let ui = index as usize;
                assert_eq!(fi.path, expected_names[ui]);
                assert_eq!(fi.method, expected_methods[ui], "method index {}", ui);
                let entry = current_entry(&it).unwrap().clone();
                if streaming {
                    if index == 3 || index == 4 {
                        assert!(entry.flags.contains(Flags::Data_Descriptor));
                    }
                }
                let content = extract_current(&it, Read_Options::default()).expect("extract");
                match index {
                    0 => assert!(content.is_empty()),
                    1 | 3 | 4 | 7 => assert_eq!(content, text),
                    2 => assert_eq!(content, random),
                    5 => assert!(content.is_empty()),
                    6 => assert_eq!(content, b"../text.txt"),
                    _ => {}
                }
                if index == 6 {
                    let target = read_link(&it, &Read_Options::default()).expect("link");
                    assert_eq!(target, "../text.txt");
                }
                index += 1;
            }
            assert_eq!(index as usize, expected_names.len());
            let (p, e) = iterator_error(&it);
            assert_eq!(e, Error::Zip(Zip_Error::None));
            assert!(p.is_empty());
            mode += 1;
        }
        mi += 1;
    }
}

#[test]
fn test_write_options() {
    let text = write_text();
    let mut out = Memory_File::new(true);
    let mut zw = create_from_stream(
        &mut out,
        Writer_Options {
            method: Method::BZip2,
            level: Some(1),
            ..Writer_Options::default()
        },
    )
    .expect("create");
    zw.write_entry(
        "default.txt",
        Entry_Data::Bytes(&text),
        Entry_Options::default(),
    )
    .unwrap();
    zw.write_entry(
        "lzma.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            method: Method::LZMA,
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.write_entry(
        "level.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            level: Some(9),
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.write_entry(
        "fastest.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            method: Method::Deflate,
            level: Some(1),
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.write_entry(
        "fast.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            method: Method::Deflate,
            level: Some(2),
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.write_entry(
        "normal.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            method: Method::Deflate,
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.write_entry(
        "best.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            method: Method::Deflate,
            level: Some(99),
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.write_entry(
        "store.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            method: Method::Store,
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.commit().unwrap();
    zw.close();
    let data = out.data.clone();
    let r = open_from_bytes(&data, Compress_Options::default()).unwrap();
    let mut it = r.iterator_create();
    let cases = [
        ("default.txt", Method::BZip2, Flags(0), "BZh1"),
        ("lzma.txt", Method::LZMA, Flags::Option_1, ""),
        ("level.txt", Method::BZip2, Flags(0), "BZh9"),
        (
            "fastest.txt",
            Method::Deflate,
            Flags(Flags::Option_1.0 | Flags::Option_2.0),
            "",
        ),
        ("fast.txt", Method::Deflate, Flags::Option_2, ""),
        ("normal.txt", Method::Deflate, Flags(0), ""),
        ("best.txt", Method::Deflate, Flags::Option_1, ""),
        ("store.txt", Method::Store, Flags(0), ""),
    ];
    let mut index = 0;
    loop {
        let (fi, _, ok) = iterate(&mut it);
        if !ok {
            break;
        }
        let c = &cases[index];
        let entry = current_entry(&it).unwrap();
        assert_eq!(fi.path, c.0);
        assert_eq!(entry.method, c.1);
        assert_eq!(entry.flags, c.2);
        if !c.3.is_empty() {
            let off = entry.data_offset as usize;
            assert_eq!(&data[off..off + c.3.len()], c.3.as_bytes());
        }
        let content = extract_current(&it, Read_Options::default()).unwrap();
        assert_eq!(content, text);
        index += 1;
    }
    assert_eq!(index, cases.len());
}

#[test]
fn test_write_errors() {
    let text = write_text();
    let mut out = Memory_File::new(true);
    let mut zw = create_from_stream(&mut out, Writer_Options::default()).unwrap();
    assert_eq!(
        zw.write_entry("", Entry_Data::Bytes(&text), Entry_Options::default()),
        Err(Error::Zip(Zip_Error::Invalid_Name))
    );
    assert_eq!(
        zw.write_entry("/", Entry_Data::Bytes(&text), Entry_Options::default()),
        Err(Error::Zip(Zip_Error::Invalid_Name))
    );
    assert_eq!(
        zw.write_entry("./", Entry_Data::Bytes(&text), Entry_Options::default()),
        Err(Error::Zip(Zip_Error::Invalid_Name))
    );
    assert_eq!(
        zw.write_entry("a\0b", Entry_Data::Bytes(&text), Entry_Options::default()),
        Err(Error::Zip(Zip_Error::Invalid_Name))
    );
    assert_eq!(
        zw.write_entry("../x", Entry_Data::Bytes(&text), Entry_Options::default()),
        Err(Error::General(General_Error::Unsafe_Path))
    );
    assert_eq!(
        zw.write_entry("a/../b", Entry_Data::Bytes(&text), Entry_Options::default()),
        Err(Error::General(General_Error::Unsafe_Path))
    );
    let long_name = "n".repeat(0x10000);
    assert_eq!(
        zw.write_entry(
            &long_name,
            Entry_Data::Bytes(&text),
            Entry_Options::default()
        ),
        Err(Error::Zip(Zip_Error::Field_Too_Long))
    );
    assert_eq!(
        zw.write_entry(
            "x",
            Entry_Data::Bytes(&text),
            Entry_Options {
                method: Method::Implode,
                ..Entry_Options::default()
            },
        ),
        Err(Error::General(General_Error::Unsupported_Method))
    );
    assert_eq!(
        zw.write_entry(
            "x",
            Entry_Data::Bytes(&text),
            Entry_Options {
                method: Method::PPMd_H,
                ..Entry_Options::default()
            },
        ),
        Err(Error::General(General_Error::Unsupported_Method))
    );
    let mut pipe_fi = File_Info::default();
    pipe_fi.path = "p".to_string();
    pipe_fi.r#type = Entry_Type::Named_Pipe;
    assert_eq!(
        zw.write_entry_with_info(&pipe_fi, Entry_Data::None, Entry_Options::default()),
        Err(Error::General(General_Error::Unsupported_Entry))
    );
    let mut dir_fi = File_Info::default();
    dir_fi.path = "d".to_string();
    dir_fi.r#type = Entry_Type::Directory;
    assert_eq!(
        zw.write_entry_with_info(&dir_fi, Entry_Data::Bytes(&text), Entry_Options::default()),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let mut link_fi = File_Info::default();
    link_fi.path = "l".to_string();
    link_fi.r#type = Entry_Type::Symlink;
    assert_eq!(
        zw.write_entry_with_info(&link_fi, Entry_Data::None, Entry_Options::default()),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let short_data = &text[..5];
    let mut short = Slice_Stream::new(short_data);
    assert_eq!(
        zw.write_entry_with_info(
            &File_Info {
                path: "short".to_string(),
                r#type: Entry_Type::Regular,
                size: 10,
                ..File_Info::default()
            },
            Entry_Data::Reader(&mut short),
            Entry_Options::default(),
        ),
        Err(Error::Zip(Zip_Error::Size_Mismatch))
    );
    zw.write_entry("ok.txt", Entry_Data::Bytes(&text), Entry_Options::default())
        .unwrap();
}

#[test]
fn test_read_hiccups() {
    let text = write_text();
    let mut m = Memory_File::new(true);
    let mut zw = create_from_stream(&mut m, Writer_Options::default()).unwrap();
    zw.write_entry(
        "deflated.txt",
        Entry_Data::Bytes(&text),
        Entry_Options::default(),
    )
    .unwrap();
    zw.write_entry(
        "stored.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            method: Method::Store,
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.commit().unwrap();
    zw.close();
    let archive = m.data.clone();
    for read_at in [false, true] {
        for hiccups in [0i64, 3, 100, 101, i64::MAX / 2] {
            let mut h = Hiccup_Stream {
                data: archive.clone(),
                pos: 0,
                hiccups,
                pending: 0,
                stall_at: 0,
                stall_end: 0,
                read_at,
                seekable: true,
            };
            let open_result = open_from_stream(Box::new(h), Compress_Options::default());
            if hiccups > 100 {
                assert_eq!(open_result.err(), Some(Error::Io(Io_Error::No_Progress)));
                continue;
            }
            let r = open_result.expect("open");
            let mut it = r.iterator_create();
            let mut count = 0;
            loop {
                let (_, _, ok) = iterate(&mut it);
                if !ok {
                    break;
                }
                let content = extract_current(&it, Read_Options::default()).unwrap();
                assert_eq!(
                    content, text,
                    "read_at {} hiccups {} idx {}",
                    read_at, hiccups, count
                );
                count += 1;
            }
            assert_eq!(count, 2);
        }
    }
}

#[test]
fn test_extract_errors_and_limits() {
    let text = write_text();
    let mut m = Memory_File::new(true);
    let mut zw = create_from_stream(&mut m, Writer_Options::default()).unwrap();
    zw.write_entry("a.txt", Entry_Data::Bytes(&text), Entry_Options::default())
        .unwrap();
    zw.commit().unwrap();
    zw.close();
    let data = m.data.clone();
    let r = open_from_bytes(
        &data,
        Compress_Options {
            max_output_size: 1000,
            ..Compress_Options::default()
        },
    )
    .unwrap();
    let fi = r.find("a.txt").unwrap();
    let mut out = Vec::new();
    let err = r.extract_to_dynamic(fi.handle, &mut out, &Read_Options::default());
    assert!(err.is_err());
    assert!(out.is_empty());
    assert_eq!(
        r.find("missing"),
        Err(Error::General(General_Error::Not_Found))
    );
    let bad_handle = Handle {
        index: -1,
        generation: fi.handle.generation,
    };
    assert_eq!(
        r.extract_to_dynamic(bad_handle, &mut out, &Read_Options::default()),
        Err(Error::General(General_Error::Not_Found))
    );
}

#[test]
fn test_deterministic_and_directories() {
    let text = write_text();
    let mut outputs: Vec<Vec<u8>> = Vec::new();
    let mut round = 0;
    while round < 2 {
        let mut out = Memory_File::new(true);
        let mut zw = create_from_stream(
            &mut out,
            Writer_Options {
                deterministic: true,
                ..Writer_Options::default()
            },
        )
        .unwrap();
        let mut fi = File_Info::default();
        fi.path = "owned.txt".to_string();
        fi.r#type = Entry_Type::Regular;
        fi.uid = 1000 + round;
        fi.gid = 1000;
        fi.modification_time = (1_700_000_000i64 + round) * 1_000_000_000;
        fi.access_time = 1_700_000_000i64 * 1_000_000_000;
        fi.creation_time = 1_700_000_000i64 * 1_000_000_000;
        zw.write_entry(
            "simple.txt",
            Entry_Data::Bytes(&text),
            Entry_Options::default(),
        )
        .unwrap();
        zw.write_entry_with_info(&fi, Entry_Data::Bytes(&text), Entry_Options::default())
            .unwrap();
        zw.commit().unwrap();
        zw.close();
        outputs.push(out.data.clone());
        round += 1;
    }
    assert_eq!(outputs[0], outputs[1]);
    let r = open_from_bytes(&outputs[0], Compress_Options::default()).unwrap();
    let fi = r.find("owned.txt").unwrap();
    assert_eq!(fi.modification_time, DOS_EPOCH * 1_000_000_000);
    assert_eq!(fi.uid, 0);
    assert_eq!(fi.gid, 0);
}

struct Progress_Log {
    calls: Mutex<usize>,
    last_in: Mutex<i64>,
    last_out: Mutex<i64>,
    member: Mutex<i32>,
    cancel_at: usize,
}

impl Progress_Handler for Progress_Log {
    fn progress(&self, p: &Progress) -> bool {
        let mut calls = self.calls.lock().unwrap();
        *calls += 1;
        *self.last_in.lock().unwrap() = p.bytes_in;
        *self.last_out.lock().unwrap() = p.bytes_out;
        *self.member.lock().unwrap() = p.member_index;
        return self.cancel_at > 0 && *calls >= self.cancel_at;
    }
}

#[test]
fn test_write_progress() {
    let text = write_text();
    let log = Arc::new(Progress_Log {
        calls: Mutex::new(0),
        last_in: Mutex::new(0),
        last_out: Mutex::new(0),
        member: Mutex::new(-1),
        cancel_at: 0,
    });
    let mut m = Memory_File::new(true);
    let options = Writer_Options {
        options: Compress_Options {
            progress: Some(log.clone()),
            progress_interval: 1024,
            ..Compress_Options::default()
        },
        ..Writer_Options::default()
    };
    let mut zw = create_from_stream(&mut m, options).unwrap();
    zw.write_entry("a.txt", Entry_Data::Bytes(&text), Entry_Options::default())
        .unwrap();
    assert_eq!(*log.calls.lock().unwrap(), 1);
    assert_eq!(*log.last_in.lock().unwrap(), text.len() as i64);
    let mut unknown = Non_Seekable {
        inner: Slice_Stream::new(text.as_slice()),
    };
    zw.write_entry_with_info(
        &File_Info {
            path: "b.txt".to_string(),
            r#type: Entry_Type::Regular,
            size: -1,
            ..File_Info::default()
        },
        Entry_Data::Reader(&mut unknown),
        Entry_Options::default(),
    )
    .unwrap();
    assert_eq!(*log.calls.lock().unwrap(), 3);
    assert_eq!(*log.last_in.lock().unwrap(), text.len() as i64);
    let lo = *log.last_out.lock().unwrap();
    assert!(lo > 0 && lo < text.len() as i64);
    assert_eq!(*log.member.lock().unwrap(), 1);
    zw.commit().unwrap();
    zw.close();
}

fn crc32_ref(data: &[u8], seed: u32) -> u32 {
    let mut crc = !seed;
    let mut i: usize = 0;
    while i < data.len() {
        crc ^= data[i] as u32;
        let mut k: usize = 0;
        while k < 8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
            k += 1;
        }
        i += 1;
    }
    return !crc;
}

#[test]
fn test_aes_write_round_trip() {
    let text = write_text();
    let plain = {
        let mut s = String::new();
        let mut i: usize = 0;
        while i < 16 {
            s.push_str("This member is written without a password, next to encrypted ones.\n");
            i += 1;
        }
        s.into_bytes()
    };
    let random = write_random(40_000, 7);
    let big_random = write_random(20_000, 8);
    let methods = [
        Method::Store,
        Method::Deflate,
        Method::Deflate64,
        Method::BZip2,
        Method::LZMA,
        Method::PPMd_I,
        Method::XZ,
    ];
    for method in methods {
        for seekable in [true, false] {
            let mut out = Memory_File::new(seekable);
            let mut zw = create_from_stream(
                &mut out,
                Writer_Options {
                    method,
                    password: AES_PASSWORD.to_string(),
                    ..Writer_Options::default()
                },
            )
            .unwrap();
            zw.write_entry("empty.txt", Entry_Data::None, Entry_Options::default())
                .unwrap();
            zw.write_entry(
                "text.txt",
                Entry_Data::Bytes(&text),
                Entry_Options::default(),
            )
            .unwrap();
            zw.write_entry(
                "random.bin",
                Entry_Data::Bytes(&random),
                Entry_Options::default(),
            )
            .unwrap();
            zw.write_entry(
                "big.bin",
                Entry_Data::Bytes(&big_random),
                Entry_Options::default(),
            )
            .unwrap();
            let mut dir_fi = File_Info::default();
            dir_fi.path = "dir".to_string();
            dir_fi.r#type = Entry_Type::Directory;
            zw.write_entry_with_info(&dir_fi, Entry_Data::None, Entry_Options::default())
                .unwrap();
            let mut link_fi = File_Info::default();
            link_fi.path = "dir/link".to_string();
            link_fi.r#type = Entry_Type::Symlink;
            link_fi.link_target = "../text.txt".to_string();
            zw.write_entry_with_info(&link_fi, Entry_Data::None, Entry_Options::default())
                .unwrap();
            zw.write_entry(
                "plain.txt",
                Entry_Data::Bytes(&plain),
                Entry_Options {
                    password: Some(String::new()),
                    ..Entry_Options::default()
                },
            )
            .unwrap();
            zw.write_entry(
                "other.txt",
                Entry_Data::Bytes(&text),
                Entry_Options {
                    password: Some("Pelican-Quartz-77".to_string()),
                    ..Entry_Options::default()
                },
            )
            .unwrap();
            zw.commit().unwrap();
            zw.close();
            let data = out.data.clone();
            let r = open_from_bytes(&data, Compress_Options::default()).unwrap();
            let mut it = r.iterator_create();
            let want_names = [
                "empty.txt",
                "text.txt",
                "random.bin",
                "big.bin",
                "dir",
                "dir/link",
                "plain.txt",
                "other.txt",
            ];
            let mut index = 0;
            loop {
                let (fi, _, ok) = iterate(&mut it);
                if !ok {
                    break;
                }
                assert_eq!(fi.path, want_names[index]);
                let entry = current_entry(&it).unwrap();
                if index == 0 || index == 4 || index == 5 {
                    assert_eq!(fi.method, Method::Store);
                }
                if idx_encrypted(index) {
                    assert!(entry.flags.contains(Flags::Encrypted));
                    assert_eq!(entry.method, Method::Unknown);
                    let mut locked = Vec::new();
                    assert_eq!(
                        extract_current_to_dynamic(&it, &mut locked, &Read_Options::default()),
                        Err(Error::General(General_Error::Encrypted))
                    );
                    let wrong = Read_Options {
                        password: "wrong".to_string(),
                        ..Read_Options::default()
                    };
                    let mut wrong_out = Vec::new();
                    let err = extract_current_to_dynamic(&it, &mut wrong_out, &wrong);
                    assert!(
                        err == Err(Error::General(General_Error::Wrong_Password))
                            || err == Err(Error::General(General_Error::Authentication_Failed))
                    );
                    assert!(wrong_out.is_empty());
                }
                let password = if index == 7 {
                    "Pelican-Quartz-77".to_string()
                } else {
                    AES_PASSWORD.to_string()
                };
                let opts = Read_Options {
                    password,
                    ..Read_Options::default()
                };
                let content = extract_current(&it, opts).unwrap();
                match index {
                    0 => assert!(content.is_empty()),
                    1 | 7 => assert_eq!(content, text),
                    2 => assert_eq!(content, random),
                    3 => assert_eq!(content, big_random),
                    4 => assert!(content.is_empty()),
                    5 => {
                        assert_eq!(content, b"../text.txt");
                        assert_eq!(
                            read_link(
                                &it,
                                &Read_Options {
                                    password: AES_PASSWORD.to_string(),
                                    ..Read_Options::default()
                                }
                            )
                            .unwrap(),
                            "../text.txt"
                        );
                    }
                    6 => assert_eq!(content, plain),
                    _ => {}
                }
                index += 1;
            }
            assert_eq!(index, want_names.len());
        }
    }
}

fn idx_encrypted(index: usize) -> bool {
    return index == 0 || index == 1 || index == 2 || index == 3 || index == 5 || index == 7;
}

#[test]
fn test_aes_password_limits() {
    let text = write_text();
    let longest = "a".repeat(AES_PASSWORD_MAX);
    let rejected = [
        longest.clone() + "a",
        "Ostrich-Sesame-é".to_string(),
        "\u{80}".to_string(),
        "Ostrich\u{ff}".to_string(),
    ];
    for password in rejected {
        let mut out = Memory_File::new(true);
        let err = create_from_stream(
            &mut out,
            Writer_Options {
                password: password.clone(),
                ..Writer_Options::default()
            },
        )
        .err();
        assert_eq!(err, Some(Error::Zip(Zip_Error::Unsupported_Password)));
    }
    let mut out = Memory_File::new(true);
    let mut zw = create_from_stream(&mut out, Writer_Options::default()).unwrap();
    for password in [longest.clone() + "a", "é".to_string()] {
        assert_eq!(
            zw.write_entry(
                "x",
                Entry_Data::Bytes(&text),
                Entry_Options {
                    password: Some(password),
                    ..Entry_Options::default()
                }
            ),
            Err(Error::Zip(Zip_Error::Unsupported_Password))
        );
    }
    zw.write_entry(
        "longest.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            password: Some(longest.clone()),
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.commit().unwrap();
    zw.close();
    let data = out.data.clone();
    let r = open_from_bytes(&data, Compress_Options::default()).unwrap();
    let fi = r.find("longest.txt").unwrap();
    let mut buf = Vec::new();
    r.extract_to_dynamic(
        fi.handle,
        &mut buf,
        &Read_Options {
            password: longest,
            ..Read_Options::default()
        },
    )
    .unwrap();
    assert_eq!(buf, text);
}

fn build_simple_archive(text: &[u8], comment: &str) -> Vec<u8> {
    let mut m = Memory_File::new(true);
    let mut zw = create_from_stream(
        &mut m,
        Writer_Options {
            comment: comment.to_string(),
            ..Writer_Options::default()
        },
    )
    .unwrap();
    zw.write_entry("a.txt", Entry_Data::Bytes(text), Entry_Options::default())
        .unwrap();
    zw.write_entry(
        "b.txt",
        Entry_Data::Bytes(text),
        Entry_Options {
            method: Method::Store,
            ..Entry_Options::default()
        },
    )
    .unwrap();
    zw.commit().unwrap();
    zw.close();
    return m.data;
}

#[test]
fn test_update_append_stream_and_path() {
    let text = write_text();
    let fresh = write_random(3000, 14);
    let old = build_simple_archive(&text, "kept");
    let mut m = Memory_File::new(true);
    m.data = old.clone();
    m.position = old.len();
    let mut zw = update_from_stream(
        &mut m,
        Writer_Options {
            deterministic: true,
            ..Writer_Options::default()
        },
    )
    .unwrap();
    zw.write_entry(
        "new.txt",
        Entry_Data::Bytes(&fresh),
        Entry_Options::default(),
    )
    .unwrap();
    zw.commit().unwrap();
    zw.commit().unwrap();
    zw.close();
    assert_eq!(&m.data[..old.len()], &old[..]);
    let r = open_from_bytes(&m.data.clone(), Compress_Options::default()).unwrap();
    assert_eq!(r.info().comment, "kept");
    assert_eq!(r.info().member_count, 3);
    let fi = r.find("new.txt").unwrap();
    let mut out = Vec::new();
    r.extract_to_dynamic(fi.handle, &mut out, &Read_Options::default())
        .unwrap();
    assert_eq!(out, fresh);

    // Path append and rewrite.
    let dir = std::env::temp_dir().join(format!("zip_test_update_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("u.zip");
    let p = path.to_string_lossy().into_owned();
    std::fs::write(&path, &old).unwrap();
    let mut zw = update_from_path(&p, Writer_Options::default()).unwrap();
    assert_eq!(
        zw.write_entry("a.txt", Entry_Data::Bytes(&fresh), Entry_Options::default()),
        Err(Error::General(General_Error::Exists))
    );
    zw.write_entry("c.txt", Entry_Data::Bytes(&fresh), Entry_Options::default())
        .unwrap();
    zw.commit().unwrap();
    zw.close();
    let data = std::fs::read(&path).unwrap();
    assert_eq!(&data[..old.len()], &old[..]);
    let r = open_from_bytes(&data, Compress_Options::default()).unwrap();
    assert_eq!(r.info().member_count, 3);

    // Rewrite: remove, rename, replace.
    let mut zw = update_from_path(&p, Writer_Options::default()).unwrap();
    assert_eq!(
        zw.remove_entry("missing"),
        Err(Error::General(General_Error::Not_Found))
    );
    zw.remove_entry("b.txt").unwrap();
    zw.rename_entry("a.txt", "renamed.txt").unwrap();
    assert_eq!(
        zw.rename_entry("c.txt", "renamed.txt"),
        Err(Error::General(General_Error::Exists))
    );
    zw.write_entry(
        "c.txt",
        Entry_Data::Bytes(&text),
        Entry_Options {
            replace: true,
            ..Entry_Options::default()
        },
    )
    .unwrap();
    assert_eq!(
        zw.write_entry(
            "c.txt",
            Entry_Data::Bytes(&text),
            Entry_Options::replace_default()
        ),
        Err(Error::General(General_Error::Exists))
    );
    zw.commit().unwrap();
    zw.close();
    let data = std::fs::read(&path).unwrap();
    let r = open_from_bytes(&data, Compress_Options::default()).unwrap();
    assert_eq!(r.info().member_count, 2);
    assert!(r.find("b.txt").is_err());
    assert!(r.find("renamed.txt").is_ok());
    let fi = r.find("c.txt").unwrap();
    let mut out = Vec::new();
    r.extract_to_dynamic(fi.handle, &mut out, &Read_Options::default())
        .unwrap();
    assert_eq!(out, text);

    // Stream update refuses remove/rename/replace.
    let mut m = Memory_File::new(true);
    m.data = old.clone();
    m.position = old.len();
    let mut zw = update_from_stream(&mut m, Writer_Options::default()).unwrap();
    assert_eq!(
        zw.remove_entry("a.txt"),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        zw.rename_entry("a.txt", "z.txt"),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        zw.write_entry(
            "a.txt",
            Entry_Data::Bytes(&fresh),
            Entry_Options {
                replace: true,
                ..Entry_Options::default()
            }
        ),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    zw.close();
    let _ = std::fs::remove_dir_all(&dir);
}

trait EntryOptionsExt {
    fn replace_default() -> Entry_Options;
}

impl EntryOptionsExt for Entry_Options {
    fn replace_default() -> Entry_Options {
        return Entry_Options::default();
    }
}

fn fixture(name: &str) -> String {
    return format!("{}/test_data/{}", env!("CARGO_MANIFEST_DIR"), name);
}

#[test]
fn test_fixture_corpus() {
    let corpus = [
        ("archives/7z-aes128.zip", 6, 6),
        ("archives/7z-aes192-stored.zip", 6, 6),
        ("archives/7z-aes256.zip", 6, 6),
        ("archives/7z-bzip2.zip", 6, 0),
        ("archives/7z-deflate64.zip", 13, 0),
        ("archives/7z-lzma.zip", 6, 0),
        ("archives/7z-ppmd.zip", 6, 0),
        ("archives/7z-store.zip", 13, 0),
        ("archives/7z-utf8.zip", 7, 0),
        ("archives/7z-xz-code.zip", 2, 0),
        ("archives/7z-xz.zip", 4, 0),
        ("archives/7z-zipcrypto.zip", 6, 6),
        ("archives/ditto-utf8.zip", 13, 0),
        ("archives/ditto.zip", 12, 0),
        ("archives/explorer-cp437.zip", 9, 0),
        ("archives/iz-nodirs-9.zip", 10, 0),
        ("archives/iz-store.zip", 14, 0),
        ("archives/iz-stream-zip64.zip", 4, 0),
        ("archives/iz-stream.zip", 6, 0),
        ("archives/iz-unix.zip", 9, 0),
        ("archives/iz-utf8.zip", 7, 0),
        ("archives/iz-zip64.zip", 6, 0),
        ("archives/iz-zipcrypto.zip", 14, 10),
        ("archives/libarchive-mac-aes256.zip", 14, 8),
        ("archives/libarchive-mac-deflate.zip", 14, 0),
        ("archives/libarchive-mac-store.zip", 14, 0),
        ("archives/libarchive-mac-zipcrypto.zip", 14, 8),
        ("archives/libarchive-win-aes256.zip", 12, 7),
        ("archives/libarchive-win-deflate.zip", 12, 0),
        ("archives/libarchive-win-store.zip", 12, 0),
        ("archives/libarchive-win-zipcrypto.zip", 12, 7),
        ("archives/pkzip110-sfx.exe", 2, 0),
        ("archives/pkzip110-zipcrypto-implode.zip", 4, 4),
        ("archives/pkzip110-zipcrypto-shrink.zip", 4, 4),
        ("archives/pkzip204-comment-fake-signatures.zip", 2, 0),
        ("archives/pkzip204-comments.zip", 2, 0),
        ("archives/pkzip204-paths.zip", 6, 0),
        ("archives/pkzip204-sfx.exe", 2, 0),
        ("archives/pkzip204-zipcrypto-deflate.zip", 5, 5),
        ("archives/pkzip204-zipcrypto-store.zip", 5, 5),
        ("archives/powershell51.zip", 11, 0),
        ("archives/pwsh7.zip", 11, 0),
        ("archives/xz-bcj.zip", 3, 0),
        ("archives/xz-sha256-multiblock.zip", 1, 0),
        ("pkzip-legacy.zip", 40, 0),
        ("deflate.zip", 39, 0),
    ];
    for entry in corpus {
        let data = std::fs::read(fixture(entry.0)).unwrap();
        for by_path in [false, true] {
            let r = if by_path {
                open_from_path(&fixture(entry.0), Compress_Options::default()).expect("open path")
            } else {
                open_from_bytes(&data, Compress_Options::default()).expect("open bytes")
            };
            let mut it = r.iterator_create();
            let mut members = 0;
            let mut encrypted = 0;
            loop {
                let (fi, _, ok) = iterate(&mut it);
                if !ok {
                    break;
                }
                members += 1;
                assert!(fi.supported, "{} {} unsupported", entry.0, fi.path);
                let mut options = Read_Options::default();
                if fi.encrypted {
                    encrypted += 1;
                    let mut locked = Vec::new();
                    assert_eq!(
                        extract_current_to_dynamic(&it, &mut locked, &options),
                        Err(Error::General(General_Error::Encrypted))
                    );
                    options.password = "\x4fDIN".to_string();
                }
                let mut out = Vec::new();
                match extract_current_to_dynamic(&it, &mut out, &options) {
                    Ok(()) => {}
                    Err(e) => panic!("{} {}: {:?}", entry.0, fi.path, e),
                }
                assert_eq!(out.len() as i64, fi.size, "{} {}", entry.0, fi.path);
                if let Some(crc) = fi.crc32 {
                    assert_eq!(crc32_ref(&out, 0), crc, "{} {} crc", entry.0, fi.path);
                }
            }
            let (_, err) = iterator_error(&it);
            assert_eq!(err, Error::Zip(Zip_Error::None));
            assert_eq!(members, entry.1, "{} members", entry.0);
            assert_eq!(encrypted, entry.2, "{} encrypted", entry.0);
        }
    }
}

#[test]
fn test_fixture_names_and_structure() {
    let names = [
        ("archives/7z-utf8.zip", "unicode/日本語のファイル.txt"),
        ("archives/7z-utf8.zip", "unicode/emoji 😀 file.txt"),
        ("archives/iz-utf8.zip", "unicode/café naïve résumé.txt"),
        ("archives/ditto-utf8.zip", "unicode/Ωμέγα αλφα.txt"),
        (
            "archives/explorer-cp437.zip",
            "Explorer/café naïve résumé.txt",
        ),
        (
            "archives/explorer-cp437.zip",
            "Explorer/Sub folder/Ünïcödé ß.txt",
        ),
        ("archives/libarchive-win-deflate.zip", "tree/ÜBER.TXT"),
        ("archives/powershell51.zip", "tree/sub/deep/LICENSE"),
        ("archives/powershell51.zip", "tree/日本語.TXT"),
        ("archives/pwsh7.zip", "tree/sub/deep/LICENSE"),
    ];
    for item in names {
        let r = open_from_path(&fixture(item.0), Compress_Options::default()).unwrap();
        let fi = match r.find(item.1) {
            Ok(v) => v,
            Err(e) => panic!("{} {}: {:?}", item.0, item.1, e),
        };
        assert_eq!(fi.path, item.1);
    }
    let r = open_from_path(
        &fixture("archives/powershell51.zip"),
        Compress_Options::default(),
    )
    .unwrap();
    let fi = r.find("tree/sub/deep/LICENSE").unwrap();
    assert!(fi.raw_path.contains(&b'\\'));
    let r = open_from_path(
        &fixture("archives/pkzip204-comments.zip"),
        Compress_Options::default(),
    )
    .unwrap();
    assert_eq!(r.info().comment, "ZIP file with file + archive comments");
    let r = open_from_path(
        &fixture("archives/iz-split.zip"),
        Compress_Options::default(),
    );
    assert_eq!(r.err(), Some(Error::Zip(Zip_Error::Split_Archive)));
    let r = open_from_path(
        &fixture("archives/iz-split.z01"),
        Compress_Options::default(),
    );
    assert_eq!(r.err(), Some(Error::Zip(Zip_Error::End_Not_Found)));
    let r = open_from_path(
        &fixture("archives/pkzip204-comment-fake-signatures.zip"),
        Compress_Options::default(),
    )
    .unwrap();
    assert!(r.info().comment.starts_with("Archive comment with a fake"));
    assert!(r.info().comment.contains("PK\x05\x06"));
}

#[test]
fn test_fixture_unix_and_times() {
    let mut r = open_from_path(
        &fixture("archives/iz-unix.zip"),
        Compress_Options::default(),
    )
    .unwrap();
    let mut it = r.iterator_create();
    let mut seen = 0;
    loop {
        let (fi, _, ok) = iterate(&mut it);
        if !ok {
            break;
        }
        assert_eq!(fi.uid, 501);
        assert_eq!(fi.gid, 20);
        assert!(fi.extended_metadata);
        if fi.path == "unix/bin/run.sh" {
            seen += 1;
            assert_eq!(fi.r#type, Entry_Type::Regular);
            assert_eq!(fi.unix_mode, 0o100755);
        }
        if fi.path == "unix" {
            seen += 1;
            assert_eq!(fi.r#type, Entry_Type::Directory);
            assert_eq!(fi.unix_mode, 0o40755);
            assert_eq!(fi.raw_path, b"unix/");
        }
        if fi.r#type == Entry_Type::Symlink {
            let target = read_link(&it, &Read_Options::default()).unwrap();
            if fi.path == "unix/link-inside" {
                seen += 1;
                assert_eq!(target, "LICENSE");
                assert_eq!(fi.unix_mode, 0o120755);
            }
        }
        let entry = current_entry(&it).unwrap().clone();
        assert!(entry.has_local);
        let extra_slice = entry.local_extra.as_slice();
        let mut extra = extra_slice;
        let mut ids = Vec::new();
        loop {
            let (id, _, ok) = next_extra(&mut extra);
            if !ok {
                break;
            }
            ids.push(id);
        }
        if entry.local_extra.len() > 0 {
            assert!(ids.len() == 2 && ids[0] == Extra_ID::Timestamp && ids[1] == Extra_ID::Unix);
        }
    }
    assert!(seen >= 3);
    let fi = r.find("unix/LICENSE").unwrap();
    assert_eq!(fi.modification_time, 1_794_014_097_000_000_000);
    let r2 = open_from_path(
        &fixture("archives/7z-utf8.zip"),
        Compress_Options::default(),
    )
    .unwrap();
    let fi2 = r2.find("unicode/emoji 😀 file.txt").unwrap();
    assert_eq!(fi2.modification_time, 1_794_014_043_022_204_500);
}

#[test]
fn test_corruption_cases() {
    let data = std::fs::read(fixture("archives/7z-store.zip")).unwrap();
    assert_eq!(
        open_from_bytes(&data[..data.len() - 30], Compress_Options::default()).err(),
        Some(Error::Zip(Zip_Error::End_Not_Found))
    );
    assert_eq!(
        open_from_bytes(&data[..10], Compress_Options::default()).err(),
        Some(Error::Zip(Zip_Error::End_Not_Found))
    );
    let needle = b"tree/TEXT.TXT";
    let mut text_pos = 0usize;
    while text_pos + needle.len() <= data.len() {
        if &data[text_pos..text_pos + needle.len()] == needle {
            break;
        }
        text_pos += 1;
    }
    let local = text_pos - 30;
    let mut flipped = data.clone();
    let name_length = u16::from_le_bytes([data[local + 26], data[local + 27]]) as usize;
    let extra_length = u16::from_le_bytes([data[local + 28], data[local + 29]]) as usize;
    let flip_at = local + 30 + name_length + extra_length + 1000;
    flipped[flip_at] ^= 0x55;
    let r = open_from_bytes(&flipped, Compress_Options::default()).unwrap();
    let fi = r.find("tree/TEXT.TXT").unwrap();
    let mut out = Vec::new();
    assert_eq!(
        r.extract_to_dynamic(fi.handle, &mut out, &Read_Options::default()),
        Err(Error::Zip(Zip_Error::CRC_Mismatch))
    );
    let mut m = r.open_member(fi.handle, &Read_Options::default()).unwrap();
    let mut buf = [0u8; 4096];
    let mut err = Io_Error::None;
    loop {
        let rr = m.read(&mut buf);
        if rr.1 == Io_Error::EOF {
            break;
        }
        if rr.1 != Io_Error::None {
            err = rr.1;
            break;
        }
    }
    assert_eq!(err, Io_Error::Unknown);
    let mut bad = data.clone();
    bad[local] = b'X';
    let r = open_from_bytes(&bad, Compress_Options::default()).unwrap();
    let fi = r.find("tree/TEXT.TXT").unwrap();
    assert_eq!(
        r.extract_to_dynamic(fi.handle, &mut out, &Read_Options::default()),
        Err(Error::Zip(Zip_Error::Invalid_Local_Header))
    );
    struct NonSeekable {
        data: Vec<u8>,
        pos: usize,
    }
    impl Stream for NonSeekable {
        fn query(&mut self) -> Stream_Mode_Set {
            let mut s = Stream_Mode_Set::empty();
            s.insert(Stream_Mode::Read);
            s.insert(Stream_Mode::Query);
            return s;
        }
        fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
            if self.pos >= self.data.len() {
                return (0, Io_Error::EOF);
            }
            let n = p.len().min(self.data.len() - self.pos);
            p[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            return (n, Io_Error::None);
        }
    }
    let ns = NonSeekable {
        data: data.clone(),
        pos: 0,
    };
    assert_eq!(
        open_from_stream(Box::new(ns), Compress_Options::default()).err(),
        Some(Error::General(General_Error::Not_Seekable))
    );
    let mut r = open_from_path(
        &fixture("archives/7z-lzma.zip"),
        Compress_Options::default(),
    )
    .unwrap();
    let fi = r.find("TEXT.TXT").unwrap();
    let mut stale = fi.handle;
    stale.generation += 1;
    assert_eq!(
        r.extract_to_dynamic(stale, &mut out, &Read_Options::default()),
        Err(Error::General(General_Error::Not_Found))
    );
}
