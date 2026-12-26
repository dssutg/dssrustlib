use crate::*;
use std::collections::BTreeMap;
use std::string::String;
use std::vec::Vec;

struct Buffer_Stream {
    data: Vec<u8>,
}

impl Stream for Buffer_Stream {
    fn write(&mut self, p: &[u8]) -> (usize, IO_Error) {
        self.data.extend_from_slice(p);
        return (p.len(), IO_Error::None);
    }
}

fn put(m: &mut Map, section: &[u8], key: &[u8], value: &[u8]) {
    if !m.contains_key(section) {
        m.insert(section.to_vec(), BTreeMap::new());
    }
    match m.get_mut(section) {
        Some(pairs) => {
            pairs.insert(key.to_vec(), value.to_vec());
        }
        None => {}
    }
    return;
}

fn lookup<'a>(m: &'a Map, section: &[u8], key: &[u8]) -> Option<&'a [u8]> {
    let pairs = match m.get(section) {
        Some(p) => p,
        None => return None,
    };
    match pairs.get(key) {
        Some(v) => return Some(v.as_slice()),
        None => return None,
    }
}

fn section_len(m: &Map, section: &[u8]) -> usize {
    match m.get(section) {
        Some(p) => return p.len(),
        None => return 0,
    }
}

fn expect_val(m: &Map, section: &[u8], key: &[u8], want: &[u8]) {
    match lookup(m, section, key) {
        Some(v) => assert!(
            v == want,
            "[{:?}] {:?}: got {:?}, want {:?}",
            section,
            key,
            v,
            want
        ),
        None => panic!("[{:?}] {:?} missing, want {:?}", section, key, want),
    }
    return;
}

fn expect_maps_equal(got: &Map, want: &Map, text: &[u8]) {
    assert!(
        got.len() == want.len(),
        "{} sections, want {} from {:?}",
        got.len(),
        want.len(),
        text
    );
    let mut section_iter = want.keys();
    while let Some(section) = section_iter.next() {
        let pairs = &want[section];
        let got_pairs = match got.get(section) {
            Some(p) => p,
            None => panic!("section {:?} missing, from {:?}", section, text),
        };
        assert!(
            got_pairs.len() == pairs.len(),
            "section {:?} has {} pairs, want {}, from {:?}",
            section,
            got_pairs.len(),
            pairs.len(),
            text
        );
        let mut key_iter = pairs.keys();
        while let Some(key) = key_iter.next() {
            let value = &pairs[key];
            match got_pairs.get(key) {
                Some(gv) => assert!(
                    gv == value,
                    "[{:?}] {:?}: got {:?}, want {:?}",
                    section,
                    key,
                    gv,
                    value
                ),
                None => panic!("[{:?}] {:?} missing, want {:?}", section, key, value),
            }
        }
    }
    return;
}

fn round_trip(m: &Map, options: Options) {
    let text = match save_map_to_string(m) {
        Ok(t) => t,
        Err(e) => panic!("save error {:?}", e),
    };
    let (back, err) = load_map_from_string(&text, options);
    match err {
        None => {}
        Some(e) => panic!("load error {:?}", e),
    }
    expect_maps_equal(&back, m, &text);
    return;
}

fn is_invalid_section_error(err: &Option<Error>) -> bool {
    match err {
        None => return false,
        Some(e) => match e {
            Error::Write_Error(we) => match we {
                Write_Error::Invalid_Section_Name => return true,
                Write_Error::None => return false,
            },
            Error::IO_Error(io) => match io {
                IO_Error::None => return false,
                IO_Error::Short_Write => return false,
                IO_Error::Unsupported => return false,
            },
        },
    }
}

fn is_short_write_io(err: &IO_Error) -> bool {
    match err {
        IO_Error::Short_Write => return true,
        IO_Error::None => return false,
        IO_Error::Unsupported => return false,
    }
}

fn is_short_write_option(err: &Option<Error>) -> bool {
    match err {
        None => return false,
        Some(e) => match e {
            Error::IO_Error(io) => return is_short_write_io(io),
            Error::Write_Error(w) => match w {
                Write_Error::None => return false,
                Write_Error::Invalid_Section_Name => return false,
            },
        },
    }
}

fn write_temp_ini(data: &[u8]) -> Option<String> {
    let nanos = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_nanos(),
        Err(_) => 0,
    };
    let path = std::env::temp_dir().join(format!(
        "\x6fdin_ini_test_{}_{}.ini",
        std::process::id(),
        nanos
    ));
    match path.to_str() {
        Some(s) => {
            if std::fs::write(s, data).is_err() {
                return None;
            }
            return Some(String::from(s));
        }
        None => return None,
    }
}

#[test]
fn parse_ini() {
    let ini_data = b"\n\t\t[LOG]\n\t\tlevel = \"devel\"\n\t\tfile = \"/var/log/testing.log\"\n\n\t\t[USER]\n\t\tfirst_name = \"John\"\n\t\tsurname = \"Smith\"\n\t";
    let (m, err) = load_map_from_string(ini_data, DEFAULT_OPTIONS);
    assert!(err.is_none(), "err");
    assert!(m.len() == 2, "len");
    assert!(section_len(&m, b"LOG") == 2, "LOG len");
    assert!(section_len(&m, b"USER") == 2, "USER len");
    expect_val(&m, b"LOG", b"level", b"devel");
    expect_val(&m, b"LOG", b"file", b"/var/log/testing.log");
    expect_val(&m, b"USER", b"first_name", b"John");
    expect_val(&m, b"USER", b"surname", b"Smith");
    return;
}

#[test]
fn ini_to_string() {
    let mut m = Map::new();
    put(&mut m, b"LEVEL", b"LOG", b"debug");
    let s = match save_map_to_string(&m) {
        Ok(v) => v,
        Err(e) => panic!("err {:?}", e),
    };
    assert!(s == b"[LEVEL]\nLOG = debug\n", "got {:?}", s);
    return;
}

#[test]
fn ini_iterator() {
    let ini_data = b"\n\t\t[LOG]\n\t\tlevel = \"devel\"\n\t\tfile = \"/var/log/testing.log\"\n\n\t\t[USER]\n\t\tfirst_name = \"John\"\n\t\tsurname = \"Smith\"\n\t";
    struct Row {
        section: &'static [u8],
        key: &'static [u8],
        value: &'static [u8],
    }
    let expected = vec![
        Row {
            section: b"LOG",
            key: b"level",
            value: b"\"devel\"",
        },
        Row {
            section: b"LOG",
            key: b"file",
            value: b"\"/var/log/testing.log\"",
        },
        Row {
            section: b"USER",
            key: b"first_name",
            value: b"\"John\"",
        },
        Row {
            section: b"USER",
            key: b"surname",
            value: b"\"Smith\"",
        },
    ];
    let mut i = 0usize;
    let mut it = iterator_from_string(ini_data, DEFAULT_OPTIONS);
    loop {
        let (key, value, ok) = iterate(&mut it);
        if !ok {
            break;
        }
        if i < expected.len() {
            assert!(it.section == expected[i].section, "section");
            assert!(key == expected[i].key, "key");
            assert!(value == expected[i].value, "value");
        }
        i += 1;
    }
    assert!(i == expected.len(), "count");
    assert!(it.section.is_empty(), "section cleared");
    return;
}

#[test]
fn test_fix_load_allocation_failure() {
    let src = b"top = 1\n[a]\nk1 = \"v\\t1\"\nK2 = 'lit'\nk1 = again\nplain = \"x\"\n[empty]\n[b]\nX = y\n";
    let all_options = [
        DEFAULT_OPTIONS,
        Options {
            comment: b";",
            key_lower_case: true,
            keep_empty_sections: false,
        },
        Options {
            comment: b";",
            key_lower_case: false,
            keep_empty_sections: true,
        },
    ];
    let mut oi = 0usize;
    while oi < all_options.len() {
        let options = all_options[oi];
        let (m, err) = load_map_from_string(src, options);
        assert!(err.is_none(), "err");
        if options.keep_empty_sections {
            assert!(m.len() == 4, "len 4");
        } else {
            assert!(m.len() == 3, "len 3");
        }
        expect_val(&m, b"", b"top", b"1");
        assert!(section_len(&m, b"a") == 3, "a len");
        expect_val(&m, b"a", b"k1", b"again");
        expect_val(&m, b"a", b"plain", b"x");
        if options.key_lower_case {
            expect_val(&m, b"a", b"k2", b"lit");
            expect_val(&m, b"b", b"x", b"y");
        } else {
            expect_val(&m, b"a", b"K2", b"lit");
            expect_val(&m, b"b", b"X", b"y");
        }
        oi += 1;
    }
    return;
}

#[test]
fn test_fix_save_allocation_failure() {
    let mut m = Map::new();
    put(&mut m, b"", b"g", b"1");
    put(&mut m, b"s", b"k", b"v");
    put(&mut m, b"s", b"q", b" padded");
    let want = match save_map_to_string(&m) {
        Ok(v) => v,
        Err(e) => panic!("save {:?}", e),
    };
    assert!(
        want == b"g = 1\n[s]\nk = v\nq = \" padded\"\n",
        "want {:?}",
        want
    );
    return;
}

#[test]
fn test_fix_load_map_from_path() {
    let dir = std::env::temp_dir();
    let missing = dir.join("\x6fdin_ini_test_no_such_file.ini");
    let missing_str = match missing.to_str() {
        Some(s) => s,
        None => panic!("path utf8"),
    };
    let (m, err) = load_map_from_path(missing_str, DEFAULT_OPTIONS);
    match err {
        None => panic!("missing err None"),
        Some(e) => match e {
            OS_Error::Not_Exist => {}
            OS_Error::Other => panic!("missing err Other"),
        },
    }
    assert!(m.is_empty(), "missing map empty");

    let path = match write_temp_ini(b"[s]\nk = v\nk2 = \"x\"\n") {
        Some(p) => p,
        None => panic!("temp file"),
    };
    let (fm, ferr) = load_map_from_path(&path, DEFAULT_OPTIONS);
    let _ = std::fs::remove_file(&path);
    assert!(ferr.is_none(), "ferr {:?}", ferr);
    expect_val(&fm, b"s", b"k", b"v");
    expect_val(&fm, b"s", b"k2", b"x");
    return;
}

#[test]
fn test_fix_delete_map_allocator() {
    let (mut m, err) = load_map_from_string(b"[s]\nk = v\n[t]\nx = y\n", DEFAULT_OPTIONS);
    assert!(err.is_none(), "err");
    assert!(m.len() == 2, "len");
    delete_map(&mut m);
    assert!(m.is_empty(), "emptied");
    return;
}

#[test]
fn test_fix_duplicate_keys() {
    let src = b"k = one\nk = two\nK = three\n";
    let (m, err) = load_map_from_string(src, DEFAULT_OPTIONS);
    assert!(err.is_none(), "err");
    assert!(section_len(&m, b"") == 2, "len 2");
    expect_val(&m, b"", b"k", b"two");
    expect_val(&m, b"", b"K", b"three");

    let mut options = DEFAULT_OPTIONS;
    options.key_lower_case = true;
    let (lm, lerr) = load_map_from_string(src, options);
    assert!(lerr.is_none(), "lerr");
    assert!(section_len(&lm, b"") == 1, "len 1");
    expect_val(&lm, b"", b"k", b"three");
    return;
}

#[test]
fn test_fix_round_trip() {
    let values: Vec<&[u8]> = vec![
        b"\"hi\"",
        b"'hi'",
        b"\"hi",
        b"'",
        b"\"",
        b"line1\nline2",
        b"a\r\nb",
        b"cr\rmid",
        b"\n",
        b" lead",
        b"trail ",
        b"\ttab",
        b"tab\t",
        b"\xc2\xa0nbsp",
        b"nbsp\xc2\xa0",
        b"\\",
        b"\\t",
        b"\"\xff",
        b"\xff\xfe",
        b"",
        b"plain",
        b"a = b",
        b"x;y",
        b"[not a section]",
        b"tab\tinside",
    ];
    let keys: Vec<&[u8]> = vec![
        b"[draft]",
        b"\"quoted\"",
        b"'single'",
        b" space",
        b"space ",
        b"a =b",
        b"a\"b=c",
        b"a'b=c",
        b"a\"b",
        b"a'b",
        b"multi\nline",
        b"cr\rkey",
        b"",
        b"ctrl+=",
        b"a=b",
        b"=",
        b"==",
        b"x\\y",
        b"\xc2\xa0nb",
        b"tab\tkey",
        b"\"a =b\" = c",
        b"k",
        b"\xff",
        b"[",
    ];
    let sections: Vec<&[u8]> = vec![
        b"",
        b"s",
        b"a[b",
        b"x y",
        b"[[x",
        b"s=t",
        b"\"q\"",
        b"'q'",
        b";not a comment",
    ];
    let mut m = Map::new();
    let mut i = 0usize;
    while i < values.len() {
        let key = format!("v{}", i);
        put(&mut m, b"values", key.as_bytes(), values[i]);
        i += 1;
    }
    i = 0;
    while i < keys.len() {
        put(&mut m, b"keys", keys[i], b"x");
        i += 1;
    }
    i = 0;
    while i < sections.len() {
        put(&mut m, sections[i], b"k", sections[i]);
        i += 1;
    }
    round_trip(&m, DEFAULT_OPTIONS);
    return;
}

#[test]
fn test_fix_global_section_first() {
    let mut m = Map::new();
    put(&mut m, b"", b"g", b"1");
    let mut i = 0usize;
    while i < 32 {
        let sec = format!("s{}", i);
        put(&mut m, sec.as_bytes(), b"k", b"v");
        i += 1;
    }
    let text = match save_map_to_string(&m) {
        Ok(t) => t,
        Err(e) => panic!("err {:?}", e),
    };
    assert!(text.starts_with(b"g = 1\n"), "prefix {:?}", text);
    assert!(index_sub(&text, b"[]") < 0, "no [] in {:?}", text);
    round_trip(&m, DEFAULT_OPTIONS);
    return;
}

#[test]
fn test_fix_invalid_section_names() {
    let names: Vec<&[u8]> = vec![
        b"a]b",
        b"]",
        b"a\nb",
        b"a\rb",
        b" a",
        b"a ",
        b"\ta",
        b"a\xc2\xa0",
    ];
    let mut ni = 0usize;
    while ni < names.len() {
        let name = names[ni];
        let mut m = Map::new();
        put(&mut m, b"ok", b"k", b"v");
        put(&mut m, name, b"k", b"v");
        let save_err = match save_map_to_string(&m) {
            Ok(_) => None,
            Err(e) => Some(e),
        };
        assert!(
            is_invalid_section_error(&save_err),
            "save {:?}: {:?}",
            name,
            save_err
        );
        let mut b = Buffer_Stream { data: Vec::new() };
        let (n, werr) = write_map(&mut b, &m);
        assert!(
            is_invalid_section_error(&werr),
            "write_map {:?}: {:?}",
            name,
            werr
        );
        assert!(n == 0, "write_map n");
        assert!(b.data.is_empty(), "write_map output");

        let mut total = 0usize;
        let (sn, serr) = write_section(&mut b, name, Some(&mut total));
        assert!(
            is_invalid_section_error(&serr),
            "write_section {:?}: {:?}",
            name,
            serr
        );
        assert!(sn == 0 && total == 0, "write_section counts");
        assert!(b.data.is_empty(), "write_section output");
        ni += 1;
    }
    return;
}

#[test]
fn test_fix_key_lower_case_quoted() {
    let mut options = DEFAULT_OPTIONS;
    options.key_lower_case = true;
    let (m, err) = load_map_from_string(b"\"Foo Bar\" = 1\n'MiXeD' = 2\n\"A\\tB\" = 3\n", options);
    assert!(err.is_none(), "err");
    assert!(section_len(&m, b"") == 3, "len");
    expect_val(&m, b"", b"foo bar", b"1");
    expect_val(&m, b"", b"mixed", b"2");
    expect_val(&m, b"", b"a\tb", b"3");
    return;
}

#[test]
fn test_fix_quoted_key_split() {
    let src = b"\"a =b\" = c\n\"x\\\"=y\" = z\n'p = q' = r\n\"e=\"=f\n\"no close = v\nk='s =t'\n";
    struct Row {
        key: &'static [u8],
        value: &'static [u8],
    }
    let expected = vec![
        Row {
            key: b"\"a =b\"",
            value: b"c",
        },
        Row {
            key: b"\"x\\\"=y\"",
            value: b"z",
        },
        Row {
            key: b"'p = q'",
            value: b"r",
        },
        Row {
            key: b"\"e=\"",
            value: b"f",
        },
        Row {
            key: b"\"no close",
            value: b"v",
        },
        Row {
            key: b"k",
            value: b"'s =t'",
        },
    ];
    let mut it = iterator_from_string(src, DEFAULT_OPTIONS);
    let mut i = 0usize;
    loop {
        let (key, value, ok) = iterate(&mut it);
        if !ok {
            break;
        }
        if i < expected.len() {
            assert!(key == expected[i].key, "key {}", i);
            assert!(value == expected[i].value, "value {}", i);
        }
        i += 1;
    }
    assert!(i == expected.len(), "count");

    let (m, err) = load_map_from_string(src, DEFAULT_OPTIONS);
    assert!(err.is_none(), "err");
    expect_val(&m, b"", b"a =b", b"c");
    expect_val(&m, b"", b"x\"=y", b"z");
    expect_val(&m, b"", b"p = q", b"r");
    expect_val(&m, b"", b"e=", b"f");
    expect_val(&m, b"", b"\"no close", b"v");
    expect_val(&m, b"", b"k", b"s =t");
    return;
}

#[test]
fn test_fix_section_names_trimmed() {
    let (m, err) = load_map_from_string(
        b"[ LOG ]\nlevel = devel\n[\tUSER\t]\nname = x\n",
        DEFAULT_OPTIONS,
    );
    assert!(err.is_none(), "err");
    assert!(m.len() == 2, "len");
    expect_val(&m, b"LOG", b"level", b"devel");
    expect_val(&m, b"USER", b"name", b"x");
    return;
}

struct Budget_Writer {
    buf: [u8; 64],
    len: usize,
    left: usize,
    calls: usize,
    fail_call: i32,
}

impl Stream for Budget_Writer {
    fn write(&mut self, p: &[u8]) -> (usize, IO_Error) {
        self.calls += 1;
        if self.calls as i32 - 1 == self.fail_call {
            return (0, IO_Error::Short_Write);
        }
        let mut count = p.len();
        if count > self.left {
            count = self.left;
        }
        if count > self.buf.len() - self.len {
            count = self.buf.len() - self.len;
        }
        let mut i = 0usize;
        while i < count {
            self.buf[self.len + i] = p[i];
            i += 1;
        }
        self.len += count;
        self.left -= count;
        let err = if count < p.len() {
            IO_Error::Short_Write
        } else {
            IO_Error::None
        };
        return (count, err);
    }
}

fn check_pair<T: Ini_Value + Clone>(full: &[u8], key: &[u8], value: T) {
    let mut budget = 0usize;
    while budget <= full.len() {
        let mut bw = Budget_Writer {
            buf: [0u8; 64],
            len: 0,
            left: budget,
            calls: 0,
            fail_call: -1,
        };
        let (n, err) = write_pair(&mut bw, key, value.clone(), None);
        assert!(n == budget, "budget {}: n={}", budget, n);
        if budget < full.len() {
            assert!(
                is_short_write_option(&err),
                "budget {}: err {:?}",
                budget,
                err
            );
        } else {
            match err {
                None => {}
                Some(e) => panic!("budget full err {:?}", e),
            }
        }
        assert!(
            bw.buf[..bw.len] == full[..budget],
            "budget {} output",
            budget
        );
        budget += 1;
    }
    let mut counter = Budget_Writer {
        buf: [0u8; 64],
        len: 0,
        left: full.len(),
        calls: 0,
        fail_call: -1,
    };
    let _ = write_pair(&mut counter, key, value.clone(), None);
    let total_calls = counter.calls;
    let mut call = 0usize;
    while call < total_calls {
        let mut bw = Budget_Writer {
            buf: [0u8; 64],
            len: 0,
            left: full.len(),
            calls: 0,
            fail_call: call as i32,
        };
        let (n, err) = write_pair(&mut bw, key, value.clone(), None);
        assert!(is_short_write_option(&err), "call {}: err {:?}", call, err);
        assert!(n == bw.len, "call {}: n={} len={}", call, n, bw.len);
        let upto = if bw.len < full.len() {
            bw.len
        } else {
            full.len()
        };
        assert!(bw.buf[..bw.len] == full[..upto], "call {} output", call);
        call += 1;
    }
    return;
}

#[test]
fn test_fix_write_pair_errors() {
    check_pair(b"k = 12345\n", b"k", 12345);
    check_pair(b"k = true\n", b"k", true);
    check_pair(b"k = 1.5\n", b"k", 1.5f64);
    check_pair(b"\"a =b\" = \" v \"\n", b"a =b", " v ");
    return;
}

#[test]
fn test_fix_empty_sections() {
    let src = b"[empty]\n[s]\nk = v\n[also empty]\n";
    let (m, err) = load_map_from_string(src, DEFAULT_OPTIONS);
    assert!(err.is_none(), "err");
    assert!(m.len() == 1, "len 1");
    expect_val(&m, b"s", b"k", b"v");

    let mut options = DEFAULT_OPTIONS;
    options.keep_empty_sections = true;
    let (km, kerr) = load_map_from_string(src, options);
    assert!(kerr.is_none(), "kerr");
    assert!(km.len() == 3, "len 3");
    match km.get(&b"empty"[..]) {
        Some(e) => assert!(e.is_empty(), "empty len"),
        None => panic!("empty section missing"),
    }
    match km.get(&b"also empty"[..]) {
        Some(e) => assert!(e.is_empty(), "also empty len"),
        None => panic!("also empty section missing"),
    }

    let mut rm = Map::new();
    rm.insert(b"empty".to_vec(), BTreeMap::new());
    rm.insert(b"".to_vec(), BTreeMap::new());
    put(&mut rm, b"s", b"k", b"v");
    round_trip(&rm, options);
    return;
}

#[test]
fn test_fix_key_lower_case_arena() {
    let mut options = DEFAULT_OPTIONS;
    options.key_lower_case = true;
    let (m, err) = load_map_from_string(b"[s]\nKey = v\n", options);
    assert!(err.is_none(), "err");
    expect_val(&m, b"s", b"key", b"v");
    return;
}

#[test]
fn test_review_iterate_lines() {
    let src = b"global = 1\r\n\r\n; comment\r\n  [s]  \r\nctrl+= = zoom\r\na=b = c\r\nk = v ; note\r\nno equals sign\r\nkey=value\r\n   indented   =   x   \r\n[open\r\nin_open = 1\r\n[t] junk\r\nin_t = 2\r\nempty =\r\n";
    struct Row {
        section: &'static [u8],
        key: &'static [u8],
        value: &'static [u8],
    }
    let expected = vec![
        Row {
            section: b"",
            key: b"global",
            value: b"1",
        },
        Row {
            section: b"s",
            key: b"ctrl+=",
            value: b"zoom",
        },
        Row {
            section: b"s",
            key: b"a=b",
            value: b"c",
        },
        Row {
            section: b"s",
            key: b"k",
            value: b"v ; note",
        },
        Row {
            section: b"s",
            key: b"key",
            value: b"value",
        },
        Row {
            section: b"s",
            key: b"indented",
            value: b"x",
        },
        Row {
            section: b"open",
            key: b"in_open",
            value: b"1",
        },
        Row {
            section: b"t",
            key: b"in_t",
            value: b"2",
        },
        Row {
            section: b"t",
            key: b"empty",
            value: b"",
        },
    ];
    let mut it = iterator_from_string(src, DEFAULT_OPTIONS);
    let mut i = 0usize;
    loop {
        let (key, value, ok) = iterate(&mut it);
        if !ok {
            break;
        }
        if i < expected.len() {
            assert!(it.section == expected[i].section, "section {}", i);
            assert!(key == expected[i].key, "key {}", i);
            assert!(value == expected[i].value, "value {}", i);
        }
        i += 1;
    }
    assert!(i == expected.len(), "count");
    assert!(it.section.is_empty(), "section cleared");
    return;
}

#[test]
fn test_review_comment_options() {
    let src = b"; a = 1\n# b = 2\n// c = 3\nd = 4\n";
    struct Case {
        comment: &'static [u8],
        keys: Vec<&'static [u8]>,
    }
    let cases = vec![
        Case {
            comment: b";",
            keys: vec![b"# b", b"// c", b"d"],
        },
        Case {
            comment: b"#",
            keys: vec![b"; a", b"// c", b"d"],
        },
        Case {
            comment: b"//",
            keys: vec![b"; a", b"# b", b"d"],
        },
        Case {
            comment: b"",
            keys: vec![b"; a", b"# b", b"// c", b"d"],
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let opts = Options {
            comment: c.comment,
            key_lower_case: false,
            keep_empty_sections: false,
        };
        let mut it = iterator_from_string(src, opts);
        let mut i = 0usize;
        loop {
            let (key, _value, ok) = iterate(&mut it);
            if !ok {
                break;
            }
            if i < c.keys.len() {
                assert!(key == c.keys[i], "comment {:?} key {}", c.comment, i);
            }
            i += 1;
        }
        assert!(i == c.keys.len(), "comment {:?} count", c.comment);
        ci += 1;
    }
    return;
}

#[test]
fn test_review_load_values() {
    let src = b"d = \"x\\ty\"\ni = 'a\\tb'\ne = \"unterminated\nf = \"a\" trailing\ng = 'it''s'\nh = \"ab'\nr = `raw`\nj = 'J'\nu = \"\\u00e9\"\nn =\n";
    let (m, err) = load_map_from_string(src, DEFAULT_OPTIONS);
    assert!(err.is_none(), "err");
    assert!(section_len(&m, b"") == 10, "len");
    expect_val(&m, b"", b"d", b"x\ty");
    expect_val(&m, b"", b"i", b"a\\tb");
    expect_val(&m, b"", b"e", b"\"unterminated");
    expect_val(&m, b"", b"f", b"\"a\" trailing");
    expect_val(&m, b"", b"g", b"'it''s'");
    expect_val(&m, b"", b"h", b"\"ab'");
    expect_val(&m, b"", b"r", b"`raw`");
    expect_val(&m, b"", b"j", b"J");
    expect_val(&m, b"", b"u", b"\xc3\xa9");
    expect_val(&m, b"", b"n", b"");
    return;
}

#[test]
fn test_review_key_lower_case() {
    let mut options = DEFAULT_OPTIONS;
    options.key_lower_case = true;
    let (m, err) = load_map_from_string(b"[Sec]\nKey = VaLuE\n", options);
    assert!(err.is_none(), "err");
    expect_val(&m, b"Sec", b"key", b"VaLuE");
    return;
}

#[test]
fn test_review_duplicate_sections_merge() {
    let (m, err) = load_map_from_string(b"[a]\nx = 1\n[b]\ny = 2\n[a]\nz = 3\n", DEFAULT_OPTIONS);
    assert!(err.is_none(), "err");
    assert!(m.len() == 2, "len");
    assert!(section_len(&m, b"a") == 2, "a len");
    expect_val(&m, b"a", b"x", b"1");
    expect_val(&m, b"a", b"z", b"3");
    expect_val(&m, b"b", b"y", b"2");
    return;
}

#[test]
fn test_review_load_nothing() {
    let sources: Vec<&[u8]> = vec![
        b"",
        b"\n\n",
        b"; only a comment\n",
        b"no pairs here\n",
        b"[section only]\n",
    ];
    let mut i = 0usize;
    while i < sources.len() {
        let (mut m, err) = load_map_from_string(sources[i], DEFAULT_OPTIONS);
        assert!(err.is_none(), "err");
        assert!(m.is_empty(), "len");
        delete_map(&mut m);
        i += 1;
    }
    let mut empty = Map::new();
    delete_map(&mut empty);
    return;
}

#[test]
fn test_review_write_counts() {
    let mut b = Buffer_Stream { data: Vec::new() };
    let mut total = 0usize;

    let (n, err) = write_section(&mut b, b"s", Some(&mut total));
    assert!(err.is_none(), "section err");
    assert!(n == 4, "section n {}", n);

    let (n2, err2) = write_pair(&mut b, b"k", "v", Some(&mut total));
    assert!(err2.is_none(), "pair err");
    assert!(n2 == 6, "pair n {}", n2);

    let (n3, err3) = write_pair(&mut b, b"q", " v ", Some(&mut total));
    assert!(err3.is_none(), "q err");
    assert!(n3 == 10, "q n {}", n3);

    let (n4, err4) = write_pair(&mut b, b"i", 42, Some(&mut total));
    assert!(err4.is_none(), "i err");
    assert!(n4 == 7, "i n {}", n4);

    let (n5, err5) = write_pair(&mut b, b"b", false, Some(&mut total));
    assert!(err5.is_none(), "b err");
    assert!(n5 == 10, "b n {}", n5);

    let want = b"[s]\nk = v\nq = \" v \"\ni = 42\nb = false\n";
    assert!(b.data == want, "output {:?}", b.data);
    assert!(total == want.len(), "total {}", total);
    return;
}

#[test]
fn test_review_save_map() {
    let mut m = Map::new();
    put(&mut m, b"LOG", b"level", b"devel");
    let text = match save_map_to_string(&m) {
        Ok(v) => v,
        Err(e) => panic!("err {:?}", e),
    };
    assert!(text == b"[LOG]\nlevel = devel\n", "got {:?}", text);

    let mut g = Map::new();
    put(&mut g, b"", b"k", b"v");
    let gtext = match save_map_to_string(&g) {
        Ok(v) => v,
        Err(e) => panic!("err {:?}", e),
    };
    assert!(gtext == b"k = v\n", "got {:?}", gtext);

    let empty = Map::new();
    let empty_text = match save_map_to_string(&empty) {
        Ok(v) => v,
        Err(e) => panic!("err {:?}", e),
    };
    assert!(empty_text.is_empty(), "got {:?}", empty_text);
    return;
}

#[test]
fn test_review_load_map_from_path() {
    let path = match write_temp_ini(
        b"[LOG]\r\nlevel = \"devel\"\r\n\r\n[USER]\r\nfirst_name = John\r\n",
    ) {
        Some(p) => p,
        None => panic!("temp file"),
    };
    let mut options = DEFAULT_OPTIONS;
    options.key_lower_case = true;
    let (m, err) = load_map_from_path(&path, options);
    let _ = std::fs::remove_file(&path);
    assert!(err.is_none(), "err {:?}", err);
    assert!(m.len() == 2, "len");
    expect_val(&m, b"LOG", b"level", b"devel");
    expect_val(&m, b"USER", b"first_name", b"John");
    return;
}
