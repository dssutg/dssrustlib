//!

use crate::*;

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
        set.insert(Stream_Mode::Write);
        set.insert(Stream_Mode::Flush);
        set.insert(Stream_Mode::Query);
        if self.seekable {
            set.insert(Stream_Mode::Read);
            set.insert(Stream_Mode::Read_At);
            set.insert(Stream_Mode::Seek);
            set.insert(Stream_Mode::Size);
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

struct Unsized {
    data: Vec<u8>,
    pos: usize,
    hiccups: i64,
    pending: i64,
}

impl Stream for Unsized {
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
    return "\x4fdin tar writer. ".repeat(300).into_bytes();
}

#[derive(Clone)]
struct Written {
    info: File_Info,
    data: Vec<u8>,
}

fn write_entries() -> Vec<Written> {
    let stamp = 1_700_000_000i64 * 1_000_000_000;
    let mut entries: Vec<Written> = Vec::new();
    let add = |entries: &mut Vec<Written>,
               path: &str,
               kind: Entry_Type,
               data: &str,
               stamp: i64,
               mode: u32| {
        let mut fi = File_Info::default();
        fi.path = path.to_string();
        fi.r#type = kind;
        fi.size = data.len() as i64;
        fi.unix_mode = mode;
        fi.modification_time = stamp;
        fi.uid = 1000;
        fi.gid = 100;
        fi.user = "\x6fdin".to_string();
        fi.group = "users".to_string();
        entries.push(Written {
            info: fi,
            data: data.as_bytes().to_vec(),
        });
    };
    let long_dir = "d".repeat(120);
    let long_name = format!("{}/{}", long_dir, "f".repeat(90));
    let huge_name = format!("{}end.txt", "x/".repeat(200));
    let text = String::from_utf8(write_text()).unwrap();
    add(&mut entries, "dir", Entry_Type::Directory, "", stamp, 0o755);
    add(
        &mut entries,
        "dir/small.txt",
        Entry_Type::Regular,
        "hello",
        stamp,
        0o644,
    );
    add(
        &mut entries,
        "dir/empty.txt",
        Entry_Type::Regular,
        "",
        stamp,
        0o644,
    );
    add(
        &mut entries,
        "dir/block.bin",
        Entry_Type::Regular,
        &"B".repeat(512),
        stamp,
        0o644,
    );
    add(
        &mut entries,
        "dir/text.txt",
        Entry_Type::Regular,
        &text,
        stamp,
        0o600,
    );
    add(
        &mut entries,
        &long_name,
        Entry_Type::Regular,
        "split into prefix and name",
        stamp,
        0o644,
    );
    add(
        &mut entries,
        &huge_name,
        Entry_Type::Regular,
        "pax path",
        stamp,
        0o644,
    );
    add(
        &mut entries,
        "dir/Ünïcödé ε 日本.txt",
        Entry_Type::Regular,
        "non-ASCII",
        stamp,
        0o644,
    );
    add(
        &mut entries,
        "dir/frac.txt",
        Entry_Type::Regular,
        "fraction",
        1_700_000_000_250_000_000,
        0o644,
    );
    add(
        &mut entries,
        "dir/old.txt",
        Entry_Type::Regular,
        "before 1970",
        -86_400i64 * 365 * 1_000_000_000,
        0o644,
    );
    let mut ids = Written {
        info: File_Info::default(),
        data: b"ids".to_vec(),
    };
    ids.info = entries[0].info.clone();
    ids.info.path = "dir/ids.txt".to_string();
    ids.info.size = 3;
    ids.info.unix_mode = 0o644;
    ids.info.uid = 3_000_000;
    ids.info.gid = 2_500_000;
    ids.info.user = "ünïcödé".to_string();
    ids.info.group = "g".repeat(40);
    entries.push(ids);
    let mut link = Written {
        info: entries[1].info.clone(),
        data: Vec::new(),
    };
    link.info.path = "dir/link".to_string();
    link.info.r#type = Entry_Type::Symlink;
    link.info.link_target = "small.txt".to_string();
    link.info.size = 0;
    link.info.unix_mode = 0o777;
    entries.push(link);
    let mut long_link = Written {
        info: entries[1].info.clone(),
        data: Vec::new(),
    };
    long_link.info.path = "dir/long-link".to_string();
    long_link.info.r#type = Entry_Type::Symlink;
    long_link.info.link_target = huge_name;
    long_link.info.size = 0;
    long_link.info.unix_mode = 0o777;
    entries.push(long_link);
    let mut hard = Written {
        info: entries[1].info.clone(),
        data: Vec::new(),
    };
    hard.info.path = "dir/hard".to_string();
    hard.info.r#type = Entry_Type::Hard_Link;
    hard.info.link_target = "dir/small.txt".to_string();
    hard.info.size = 0;
    hard.info.unix_mode = 0o644;
    entries.push(hard);
    let mut fifo = Written {
        info: entries[1].info.clone(),
        data: Vec::new(),
    };
    fifo.info.path = "dir/fifo".to_string();
    fifo.info.r#type = Entry_Type::Named_Pipe;
    fifo.info.size = 0;
    fifo.info.unix_mode = 0o644;
    entries.push(fifo);
    let mut dev = Written {
        info: entries[1].info.clone(),
        data: Vec::new(),
    };
    dev.info.path = "dir/null".to_string();
    dev.info.r#type = Entry_Type::Character_Device;
    dev.info.size = 0;
    dev.info.device = [1, 3];
    dev.info.unix_mode = 0o666;
    entries.push(dev);
    return entries;
}

fn write_archive(
    entries: &[Written],
    options: Writer_Options,
    source: usize,
) -> Result<Vec<u8>, Error> {
    let mut out = Memory_File::new(true);
    let mut tw = match create_from_stream(&mut out, options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut i: usize = 0;
    while i < entries.len() {
        let e = &entries[i];
        let data: Entry_Data;
        let mut r1: Unsized;
        let mut r2: Memory_File;
        let mut fi = e.info.clone();
        if e.info.r#type == Entry_Type::Regular {
            match source {
                0 => data = Entry_Data::Bytes(&e.data),
                1 => {
                    r2 = Memory_File::new(true);
                    r2.data = e.data.clone();
                    data = Entry_Data::Reader(&mut r2);
                }
                _ => {
                    r1 = Unsized {
                        data: e.data.clone(),
                        pos: 0,
                        hiccups: 0,
                        pending: 0,
                    };
                    fi.size = -1;
                    data = Entry_Data::Reader(&mut r1);
                }
            }
        } else {
            data = Entry_Data::None;
        }
        match tw.write_entry_with_info(&fi, data) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        i += 1;
    }
    match tw.commit() {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    tw.close();
    return Ok(out.data);
}

fn check_written(
    data: &[u8],
    entries: &[Written],
    deterministic: bool,
    compression: Method,
    source: usize,
) {
    let mut r = open_from_bytes(data, Compress_Options::default()).expect("open");
    let want_comp = if compression == Method::Unknown {
        Method::Store
    } else {
        compression
    };
    assert_eq!(r.compression, want_comp);
    let mut count: usize = 0;
    {
        let mut it = r.iterator_create();
        loop {
            let (fi, _, ok) = iterate(&mut it);
            if !ok {
                break;
            }
            assert!(count < entries.len(), "extra member {}", fi.path);
            let want = &entries[count].info;
            let label = &want.path;
            count += 1;
            assert_eq!(fi.path, want.path, "path");
            assert_eq!(fi.r#type, want.r#type, "{} type", label);
            assert_eq!(fi.unix_mode & 0o7777, want.unix_mode, "{} mode", label);
            assert_eq!(fi.link_target, want.link_target, "{} link", label);
            if deterministic {
                assert_eq!(fi.uid, 0, "{} uid", label);
                assert_eq!(fi.gid, 0, "{} gid", label);
                assert_eq!(fi.user, "", "{} user", label);
                assert_eq!(fi.group, "", "{} group", label);
                assert_eq!(fi.modification_time, 0, "{} mtime", label);
            } else {
                assert_eq!(fi.uid, want.uid, "{} uid", label);
                assert_eq!(fi.gid, want.gid, "{} gid", label);
                assert_eq!(fi.user, want.user, "{} user", label);
                assert_eq!(fi.group, want.group, "{} group", label);
                assert_eq!(
                    fi.modification_time, want.modification_time,
                    "{} mtime",
                    label
                );
            }
            if want.r#type == Entry_Type::Character_Device {
                assert_eq!(fi.device, want.device, "{} device", label);
            }
            if want.r#type == Entry_Type::Regular {
                let mut got = Vec::new();
                extract_current_to_dynamic(&mut it, &mut got).expect("extract");
                assert_eq!(got, entries[count - 1].data, "{} data", label);
            }
        }
        let (_, err) = iterator_error(&it);
        assert_eq!(err, Error::Tar(Tar_Error::None), "iter err src {}", source);
    }
    assert_eq!(count, entries.len(), "member count");
    let _ = r;
}

#[test]
fn test_write_round_trip() {
    let entries = write_entries();
    let compressions = [
        Method::Store,
        Method::Deflate,
        Method::BZip2,
        Method::LZ4,
        Method::LZMA,
        Method::XZ,
        Method::Lzip,
    ];
    for method in compressions {
        for source in 0..3 {
            let mut options = Writer_Options::default();
            options.compression = method;
            match write_archive(&entries, options, source) {
                Ok(data) => {
                    if method == Method::Store {
                        assert_eq!(data.len() % (20 * BLOCK_SIZE), 0);
                    }
                    check_written(&data, &entries, false, method, source);
                }
                Err(err) => {
                    println!(
                        "write fail method={:?} source={} err={:?}",
                        method, source, err
                    );
                    assert!(false);
                }
            }
        }
    }
}

#[test]
fn test_write_deterministic() {
    let mut entries = write_entries();
    let first = write_archive(
        &entries,
        Writer_Options {
            deterministic: true,
            ..Writer_Options::default()
        },
        0,
    )
    .unwrap();
    for e in entries.iter_mut() {
        if let Some(stamp) = Some(1_234_567_890i64 * 1_000_000_000 + 123) {
            e.info.modification_time = stamp;
        }
        e.info.uid = 4242;
        e.info.user = "someone".to_string();
    }
    let second = write_archive(
        &entries,
        Writer_Options {
            deterministic: true,
            ..Writer_Options::default()
        },
        0,
    )
    .unwrap();
    assert_eq!(first, second);
    let mut check = write_entries();
    check_written(&first, &check, true, Method::Store, 0);
    let _ = &mut check;
}

#[test]
fn test_write_gnu() {
    let mut entries = write_entries();
    for e in entries.iter_mut() {
        if e.info.group.len() > 32 {
            e.info.group = e.info.group[..32].to_string();
        }
        e.info.modification_time = floor_seconds(e.info.modification_time) * 1_000_000_000;
    }
    for source in 0..3 {
        let data = write_archive(
            &entries,
            Writer_Options {
                format: Write_Format::GNU,
                ..Writer_Options::default()
            },
            source,
        )
        .unwrap();
        let want = entries.clone();
        check_written(&data, &want, false, Method::Store, source);
    }
}

#[test]
fn test_write_ustar() {
    let entries = write_entries();
    let mut out = Memory_File::new(true);
    let mut tw = create_from_stream(
        &mut out,
        Writer_Options {
            format: Write_Format::Ustar,
            ..Writer_Options::default()
        },
    )
    .unwrap();
    let mut fits = Vec::new();
    let mut rejected = 0;
    for e in &entries {
        let data = if e.info.r#type == Entry_Type::Regular {
            Entry_Data::Bytes(&e.data)
        } else {
            Entry_Data::None
        };
        match tw.write_entry_with_info(&e.info, data) {
            Ok(()) => {
                let mut kept = e.clone();
                kept.info.modification_time =
                    floor_seconds(kept.info.modification_time) * 1_000_000_000;
                fits.push(kept);
            }
            Err(err) => {
                assert_eq!(
                    err,
                    Error::General(General_Error::Incompatible_Options),
                    "{}",
                    e.info.path
                );
                rejected += 1;
            }
        }
    }
    tw.commit().unwrap();
    tw.close();
    assert_eq!(rejected, 5);
    assert_eq!(fits.len(), entries.len() - 5);
    check_written(&out.data, &fits, false, Method::Store, 0);
}

#[test]
fn test_write_errors() {
    let mut out = Memory_File::new(true);
    assert_eq!(
        create_from_stream(
            &mut out,
            Writer_Options {
                compression: Method::LZMA2,
                ..Writer_Options::default()
            }
        )
        .err(),
        Some(Error::General(General_Error::Unsupported_Method))
    );
    assert_eq!(
        create_from_stream(
            &mut out,
            Writer_Options {
                compression: Method::LZMA,
                level: Some(10),
                ..Writer_Options::default()
            }
        )
        .err(),
        Some(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        create_from_stream(
            &mut out,
            Writer_Options {
                compression: Method::Lzip,
                level: Some(10),
                ..Writer_Options::default()
            }
        )
        .err(),
        Some(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        create_from_stream(
            &mut out,
            Writer_Options {
                compression: Method::XZ,
                level: Some(-1),
                ..Writer_Options::default()
            }
        )
        .err(),
        Some(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        create_from_stream(
            &mut out,
            Writer_Options {
                compression: Method::XZ,
                options: Compress_Options {
                    max_memory: 1024,
                    ..Compress_Options::default()
                },
                ..Writer_Options::default()
            }
        )
        .err(),
        Some(Error::Compress(Compress_Error::General(
            Compress_General_Error::Memory_Limit_Exceeded
        )))
    );
    assert_eq!(out.data.len(), 0);
    assert_eq!(
        create_from_stream(
            &mut out,
            Writer_Options {
                compression: Method::BZip2,
                level: Some(0),
                ..Writer_Options::default()
            }
        )
        .err(),
        Some(Error::General(General_Error::Incompatible_Options))
    );
    assert_eq!(
        create_from_stream(
            &mut out,
            Writer_Options {
                level: Some(1),
                ..Writer_Options::default()
            }
        )
        .err(),
        Some(Error::General(General_Error::Incompatible_Options))
    );
    let mut tw = create_from_stream(
        &mut out,
        Writer_Options {
            options: Compress_Options {
                max_memory: 100,
                ..Compress_Options::default()
            },
            ..Writer_Options::default()
        },
    )
    .unwrap();
    assert_eq!(
        tw.write_entry("../escape", Entry_Data::Bytes(&[1])),
        Err(Error::General(General_Error::Unsafe_Path))
    );
    assert_eq!(
        tw.write_entry("/", Entry_Data::Bytes(&[1])),
        Err(Error::Tar(Tar_Error::Invalid_Name))
    );
    let mut link = File_Info::default();
    link.path = "link".to_string();
    link.r#type = Entry_Type::Symlink;
    assert_eq!(
        tw.write_entry_with_info(&link, Entry_Data::None),
        Err(Error::General(General_Error::Incompatible_Options))
    );
    let big = vec![0u8; 200];
    let mut unsized_src = Unsized {
        data: big.clone(),
        pos: 0,
        hiccups: 0,
        pending: 0,
    };
    assert_eq!(
        tw.write_entry("big", Entry_Data::Reader(&mut unsized_src)),
        Err(Error::Compress(Compress_Error::General(
            Compress_General_Error::Memory_Limit_Exceeded
        )))
    );
    // Buffered writer with Rust borrow does not allow inspecting out yet.
    tw.write_entry("ok", Entry_Data::Bytes(&[1, 2, 3])).unwrap();
    let mut short = File_Info::default();
    short.path = "short".to_string();
    short.r#type = Entry_Type::Regular;
    short.size = 10;
    let mut unsized2 = Unsized {
        data: big[..4].to_vec(),
        pos: 0,
        hiccups: 0,
        pending: 0,
    };
    assert_eq!(
        tw.write_entry_with_info(&short, Entry_Data::Reader(&mut unsized2)),
        Err(Error::Tar(Tar_Error::Size_Mismatch))
    );
    assert_eq!(
        tw.write_entry("after", Entry_Data::Bytes(&[1])),
        Err(Error::Tar(Tar_Error::Size_Mismatch))
    );
}

#[test]
fn test_write_read_hiccups() {
    let text = "Empty reads between every chunk of this member.".to_string();
    for hiccups in [0i64, 3, 100, 101, i64::MAX / 2] {
        for sized in [false, true] {
            let mut out = Memory_File::new(true);
            let mut tw = create_from_stream(&mut out, Writer_Options::default()).unwrap();
            let mut fi = File_Info::default();
            fi.path = "a.txt".to_string();
            fi.r#type = Entry_Type::Regular;
            fi.size = if sized { text.len() as i64 } else { -1 };
            let mut src = Unsized {
                data: text.as_bytes().to_vec(),
                pos: 0,
                hiccups,
                pending: 0,
            };
            let err = tw.write_entry_with_info(&fi, Entry_Data::Reader(&mut src));
            if hiccups > 100 {
                assert_eq!(err, Err(Error::Io(Io_Error::No_Progress)));
                tw.close();
                continue;
            }
            assert_eq!(err, Ok(()), "{} hiccups sized {}", hiccups, sized);
            tw.commit().unwrap();
            tw.close();
            let mut r = open_from_bytes(&out.data, Compress_Options::default()).unwrap();
            let mut it = r.iterator_create();
            let mut count = 0;
            loop {
                let (_, _, ok) = iterate(&mut it);
                if !ok {
                    break;
                }
                let mut got = Vec::new();
                extract_current_to_dynamic(&mut it, &mut got).unwrap();
                assert_eq!(String::from_utf8(got).unwrap(), text);
                count += 1;
            }
            assert_eq!(count, 1);
        }
    }
}

struct Progress_Log {
    calls: std::sync::Mutex<usize>,
    last_in: std::sync::Mutex<i64>,
    monotonic: std::sync::Mutex<bool>,
    cancel_at: usize,
}

impl Progress_Handler for Progress_Log {
    fn progress(&self, p: &Progress) -> bool {
        let mut calls = self.calls.lock().unwrap();
        *calls += 1;
        let mut mono = self.monotonic.lock().unwrap();
        let mut last = self.last_in.lock().unwrap();
        if p.archive_in < *last || p.bytes_in > p.total_in {
            *mono = false;
        }
        *last = p.archive_in;
        return self.cancel_at != 0 && *calls >= self.cancel_at;
    }
}

#[test]
fn test_write_progress() {
    let mut data: Vec<u8> = Vec::with_capacity(10000);
    let mut di: usize = 0;
    while di < 10000 {
        data.push((di * 7) as u8);
        di += 1;
    }
    for cancel in [0usize, 3] {
        let log = std::sync::Arc::new(Progress_Log {
            calls: std::sync::Mutex::new(0),
            last_in: std::sync::Mutex::new(0),
            monotonic: std::sync::Mutex::new(true),
            cancel_at: cancel,
        });
        let mut out = Memory_File::new(true);
        let options = Writer_Options {
            options: Compress_Options {
                progress: Some(log.clone()),
                progress_interval: 1000,
                ..Compress_Options::default()
            },
            ..Writer_Options::default()
        };
        let mut tw = create_from_stream(&mut out, options).unwrap();
        let err = tw.write_entry("a", Entry_Data::Bytes(&data));
        if cancel == 0 {
            assert_eq!(err, Ok(()));
            assert_eq!(tw.write_entry("b", Entry_Data::Bytes(&data[..10])), Ok(()));
            assert_eq!(tw.commit(), Ok(()));
            assert_eq!(*log.calls.lock().unwrap(), 11);
            assert_eq!(*log.last_in.lock().unwrap(), 10010);
        } else {
            assert_eq!(
                err,
                Err(Error::Compress(Compress_Error::General(
                    Compress_General_Error::Canceled
                )))
            );
            assert_eq!(*log.calls.lock().unwrap(), 3);
        }
        assert!(*log.monotonic.lock().unwrap());
        tw.close();
    }
}

#[test]
fn test_reader_pax_and_clean_paths() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test_data");
    if !fixture.exists() {
        return;
    }
    let files = [
        "gnu-posix.tar",
        "gnu-posix.tar.gz",
        "gnu-posix.tar.bz2",
        "gnu-posix.tar.lzma",
        "gnu-posix.tar.xz",
    ];
    for name in files {
        let data = std::fs::read(fixture.join(name)).unwrap();
        let mut r = open_from_bytes(&data, Compress_Options::default()).unwrap();
        let fi = r.find("tree/TEXT.TXT").unwrap();
        assert_eq!(fi.size, 80_000, "{}", name);
        let mut out = Vec::new();
        r.extract_to_dynamic(fi.handle, &mut out).unwrap();
        assert_eq!(out.len(), 80_000, "{}", name);
    }
}

fn fixture(name: &str) -> String {
    return format!("{}/test_data/{}", env!("CARGO_MANIFEST_DIR"), name);
}

fn list_tar(data: &[u8], source: usize) -> Result<Vec<(File_Info, Vec<u8>)>, Error> {
    let open_res = match source {
        0 => open_from_bytes(data, Compress_Options::default()),
        1 => {
            struct Owned {
                data: Vec<u8>,
                pos: usize,
            }
            impl Stream for Owned {
                fn query(&mut self) -> Stream_Mode_Set {
                    let mut s = Stream_Mode_Set::empty();
                    s.insert(Stream_Mode::Read);
                    s.insert(Stream_Mode::Seek);
                    s.insert(Stream_Mode::Size);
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
                fn seek(&mut self, off: i64, w: Seek_From) -> (i64, Io_Error) {
                    let b = match w {
                        Seek_From::Start => 0,
                        Seek_From::Current => self.pos as i64,
                        Seek_From::End => self.data.len() as i64,
                    };
                    let t = b + off;
                    if t < 0 {
                        return (0, Io_Error::Invalid_Offset);
                    }
                    self.pos = t as usize;
                    return (t, Io_Error::None);
                }
                fn size(&mut self) -> (i64, Io_Error) {
                    return (self.data.len() as i64, Io_Error::None);
                }
            }
            open_from_stream(
                Box::new(Owned {
                    data: data.to_vec(),
                    pos: 0,
                }),
                Compress_Options::default(),
            )
        }
        _ => {
            struct Pipe {
                data: Vec<u8>,
                pos: usize,
            }
            impl Stream for Pipe {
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
            open_from_stream(
                Box::new(Pipe {
                    data: data.to_vec(),
                    pos: 0,
                }),
                Compress_Options::default(),
            )
        }
    };
    let mut r = match open_res {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut out = Vec::new();
    {
        let mut it = r.iterator_create();
        loop {
            let (fi, _, ok) = iterate(&mut it);
            if !ok {
                break;
            }
            let mut data_out = Vec::new();
            if fi.r#type == Entry_Type::Regular && fi.supported {
                match extract_current_to_dynamic(&mut it, &mut data_out) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(err);
                    }
                }
            }
            out.push((fi, data_out));
        }
        let (_, err) = iterator_error(&it);
        if err != Error::Tar(Tar_Error::None) {
            return Err(err);
        }
    }
    r.close();
    return Ok(out);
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
fn test_fixture_tree_archives() {
    let files = [
        "gnu-b1.tar",
        "gnu-gnu.tar",
        "gnu-gnu.tar.gz",
        "gnu-incremental.tar",
        "gnu-label.tar",
        "gnu-oldgnu.tar",
        "gnu-posix-global.tar",
        "gnu-posix-members.tar.gz",
        "gnu-posix.tar",
        "gnu-posix.tar.bz2",
        "gnu-posix.tar.gz",
        "gnu-posix.tar.xz",
        "gnu-posix.tar.lzma",
        "gnu-ustar.tar",
        "gnu-v7.tar",
        "bsd-mac-default.tar",
        "bsd-mac-gnutar.tar",
        "bsd-mac-pax.tar",
        "bsd-mac-ustar.tar",
        "bsd-mac-v7.tar",
        "bsd-mac.tar.bz2",
        "bsd-mac.tar.gz",
        "bsd-mac.tar.xz",
        "bsd-win-default.tar",
        "bsd-win-gnutar.tar",
        "bsd-win-pax.tar",
        "bsd-win-ustar.tar",
        "bsd-win-v7.tar",
        "bsd-win.tar.gz",
        "pax-mac-tar.tar",
        "pax-mac-ustar.tar",
    ];
    for name in files {
        let data = std::fs::read(fixture(name)).unwrap();
        for source in 0..3 {
            let members = match list_tar(&data, source) {
                Ok(m) => m,
                Err(err) => panic!("{} src {}: {:?}", name, source, err),
            };
            let mut readme: Option<&(File_Info, Vec<u8>)> = None;
            let mut hard: Option<&(File_Info, Vec<u8>)> = None;
            let mut text: Option<&(File_Info, Vec<u8>)> = None;
            let mut one: Option<&(File_Info, Vec<u8>)> = None;
            let mut empty: Option<&(File_Info, Vec<u8>)> = None;
            let mut emptydir: Option<&(File_Info, Vec<u8>)> = None;
            let mut run: Option<&(File_Info, Vec<u8>)> = None;
            let mut license: Option<&(File_Info, Vec<u8>)> = None;
            let mut link: Option<&(File_Info, Vec<u8>)> = None;
            let mut jp = false;
            let mut i: usize = 0;
            while i < members.len() {
                let m = &members[i];
                match m.0.path.as_str() {
                    "tree/README.TXT" => readme = Some(m),
                    "tree/hard.txt" => hard = Some(m),
                    "tree/TEXT.TXT" => text = Some(m),
                    "tree/ONE.TXT" => one = Some(m),
                    "tree/EMPTY.TXT" => empty = Some(m),
                    "tree/emptydir" => emptydir = Some(m),
                    "tree/run.sh" => run = Some(m),
                    "tree/sub/deep/LICENSE" => license = Some(m),
                    "tree/link.txt" => link = Some(m),
                    "tree/日本語.TXT" => jp = true,
                    _ => {}
                }
                i += 1;
            }
            let bsd_win = name.starts_with("bsd-win");
            match (readme, hard) {
                (Some(a), Some(b)) => {
                    let (file, linkm) = if a.0.r#type == Entry_Type::Hard_Link {
                        (b, a)
                    } else {
                        (a, b)
                    };
                    assert!(
                        file.0.r#type == Entry_Type::Regular
                            && file.0.size == 250
                            && crc32_ref(&file.1, 0) == 0x917123cb,
                        "{} file",
                        name
                    );
                    assert!(
                        linkm.0.r#type == Entry_Type::Hard_Link && linkm.0.size == 0,
                        "{} hard",
                        name
                    );
                }
                _ => panic!("{} missing readme/hard", name),
            }
            let t = text.expect("TEXT.TXT");
            assert!(
                t.0.r#type == Entry_Type::Regular
                    && t.0.size == 80_000
                    && crc32_ref(&t.1, 0) == 0x61c54dab,
                "{} TEXT",
                name
            );
            let o = one.expect("ONE");
            assert!(o.0.size == 1 && crc32_ref(&o.1, 0) == crc32_ref(b"A", 0));
            let e = empty.expect("EMPTY");
            assert!(e.0.size == 0 && e.1.is_empty());
            let d = emptydir.expect("emptydir");
            assert!(
                d.0.r#type == Entry_Type::Directory
                    && (bsd_win || (d.0.unix_mode & 0o777) == 0o700)
            );
            let rsh = run.expect("run.sh");
            assert!(
                rsh.0.r#type == Entry_Type::Regular
                    && (bsd_win || (rsh.0.unix_mode & 0o777) == 0o755)
            );
            let lic = license.expect("LICENSE");
            assert!(
                lic.0.r#type == Entry_Type::Regular
                    && (bsd_win || (lic.0.unix_mode & 0o777) == 0o600)
                    && !lic.1.is_empty()
            );
            if !bsd_win {
                let l = link.expect("link.txt");
                assert!(l.0.r#type == Entry_Type::Symlink && l.0.link_target == "README.TXT");
                assert!(jp);
            }
        }
    }
}

#[test]
fn test_fixture_sparse_and_crafted() {
    for name in [
        "gnu-sparse.tar",
        "gnu-sparse-posix-0.0.tar",
        "gnu-sparse-posix-0.1.tar",
        "gnu-sparse-posix-1.0.tar",
    ] {
        let data = std::fs::read(fixture(name)).unwrap();
        let members = list_tar(&data, 0).unwrap();
        let mut found = false;
        let mut i: usize = 0;
        while i < members.len() {
            if members[i].0.path == "sparse/sparse.bin" {
                found = true;
                assert_eq!(members[i].0.size, 4_194_304);
                assert_eq!(members[i].1.len(), 4_194_304);
                assert_eq!(crc32_ref(&members[i].1, 0), 0xd714bd47);
            }
            i += 1;
        }
        assert!(found, "{}", name);
    }
    let crafted = [
        ("crafted-after-end.tar", 1, ""),
        ("crafted-no-end.tar", 1, "a.txt"),
        ("crafted-one-end-block.tar", 1, "a.txt"),
        ("crafted-pax-newline.tar", 1, "two\nlines.txt"),
        ("crafted-signed-checksum.tar", 1, ""),
        ("crafted-v7-spaces.tar", 1, "v7.txt"),
        ("crafted-xstar.tar", 1, ""),
    ];
    for item in crafted {
        let data = std::fs::read(fixture(item.0)).unwrap();
        let members = list_tar(&data, 0).unwrap();
        assert_eq!(members.len(), item.1, "{}", item.0);
        if !item.2.is_empty() {
            assert_eq!(members[0].0.path, item.2, "{}", item.0);
        }
    }
}

#[test]
fn test_fixture_hostile_errors() {
    let cases = [
        ("hostile-checksum.tar", Tar_Error::Invalid_Checksum),
        ("hostile-octal-garbage.tar", Tar_Error::Invalid_Number),
        ("hostile-pax-badlength.tar", Tar_Error::Invalid_Pax_Record),
        ("hostile-pax-length.tar", Tar_Error::Invalid_Pax_Record),
        ("hostile-pax-noequals.tar", Tar_Error::Invalid_Pax_Record),
        ("hostile-nul-path.tar", Tar_Error::Invalid_Pax_Record),
        ("hostile-pax-huge.tar", Tar_Error::Header_Too_Large),
        ("hostile-size-base256.tar", Tar_Error::Invalid_Size),
        ("hostile-size-negative.tar", Tar_Error::Invalid_Size),
        ("hostile-longname-huge.tar", Tar_Error::Header_Too_Large),
        ("hostile-sparse-map.tar", Tar_Error::Invalid_Sparse_Map),
        ("hostile-truncated-data.tar", Tar_Error::Truncated),
        ("hostile-truncated-header.tar", Tar_Error::Truncated),
    ];
    for c in cases {
        let data = std::fs::read(fixture(c.0)).unwrap();
        let err = list_tar(&data, 0).err();
        assert_eq!(err, Some(Error::Tar(c.1)), "{}", c.0);
    }
}

#[test]
fn test_fixture_ids_and_label() {
    let data = std::fs::read(fixture("gnu-ids.tar")).unwrap();
    let members = list_tar(&data, 0).unwrap();
    assert_eq!(members.len(), 4);
    let mut i: usize = 0;
    while i < members.len() {
        if members[i].0.path == "ids/big-ids.txt" {
            assert_eq!(members[i].0.uid, 3_000_000);
            assert_eq!(members[i].0.gid, 3_000_001);
        }
        if members[i].0.path == "ids/1960.txt" {
            assert_eq!(members[i].0.modification_time / 1_000_000_000, -315_619_200);
        }
        i += 1;
    }
    let data = std::fs::read(fixture("gnu-label.tar")).unwrap();
    let mut r = open_from_bytes(&data, Compress_Options::default()).unwrap();
    assert_eq!(r.info().comment, "");
    let mut count = 0;
    {
        let mut it = r.iterator_create();
        loop {
            let (_, _, ok) = iterate(&mut it);
            if !ok {
                break;
            }
            count += 1;
        }
    }
    assert_eq!(count, 14);
    assert_eq!(r.info().comment, "\x4fDIN");
    assert_eq!(r.info().member_count, 14);
}

#[test]
fn test_fixture_long_names_and_pax() {
    let data = std::fs::read(fixture("gnu-posix-global.tar")).unwrap();
    let members = list_tar(&data, 0).unwrap();
    let mut i: usize = 0;
    while i < members.len() {
        assert_eq!(members[i].0.comment, "Made for \x4fdin");
        i += 1;
    }
    let data = std::fs::read(fixture("gnu-posix-xattrs.tar")).unwrap();
    let members = list_tar(&data, 0).unwrap();
    assert_eq!(members.len(), 2);
    let data = std::fs::read(fixture("bsd-win-pax.tar")).unwrap();
    let members = list_tar(&data, 0).unwrap();
    let mut created = 0;
    let mut text_access = 0i64;
    let mut i: usize = 0;
    while i < members.len() {
        if members[i].0.creation_time / 1_000_000_000 != 0 {
            created += 1;
        }
        if members[i].0.path == "tree/TEXT.TXT" {
            text_access = members[i].0.access_time;
        }
        i += 1;
    }
    assert_eq!(created, 1);
    assert!(text_access % 1_000_000_000 != 0);
}
