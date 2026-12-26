use crate::*;
use std::vec::Vec;

struct Vec_Stream {
    data: Vec<u8>,
}

impl Stream for Vec_Stream {
    fn read(&mut self, _p: &mut [u8]) -> Result<usize, IO_Error> {
        return Err(IO_Error::Unsupported);
    }

    fn write(&mut self, p: &[u8]) -> Result<usize, IO_Error> {
        self.data.extend_from_slice(p);
        return Ok(p.len());
    }

    fn flush(&mut self) -> Result<(), IO_Error> {
        return Ok(());
    }
}

struct Failing_Stream {
    data: Vec<u8>,
    pos: usize,
}

impl Stream for Failing_Stream {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, IO_Error> {
        if self.pos >= self.data.len() {
            return Err(IO_Error::Unknown);
        }
        let mut count = p.len();
        if count > self.data.len() - self.pos {
            count = self.data.len() - self.pos;
        }
        let mut i = 0usize;
        while i < count {
            p[i] = self.data[self.pos + i];
            i += 1;
        }
        self.pos += count;
        return Ok(count);
    }

    fn write(&mut self, _p: &[u8]) -> Result<usize, IO_Error> {
        return Err(IO_Error::Unsupported);
    }

    fn flush(&mut self) -> Result<(), IO_Error> {
        return Err(IO_Error::Unsupported);
    }
}

fn rec(fields: &[&[u8]]) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::with_capacity(fields.len());
    let mut i = 0usize;
    while i < fields.len() {
        out.push(fields[i].to_vec());
        i += 1;
    }
    return out;
}

fn clip(s: &[u8]) -> Vec<u8> {
    let n = if s.len() < 40 { s.len() } else { 40 };
    return s[..n].to_vec();
}

fn expect_records(got: &[Vec<Vec<u8>>], want: &[Vec<Vec<u8>>], input: &[u8]) {
    if got.len() != want.len() {
        panic!(
            "input {:?}: {} records, want {}",
            clip(input),
            got.len(),
            want.len()
        );
    }
    let mut i = 0usize;
    while i < want.len() {
        let rec_w = &want[i];
        if got[i].len() != rec_w.len() {
            panic!(
                "input {:?}, record {}: {} fields, want {}",
                clip(input),
                i,
                got[i].len(),
                rec_w.len()
            );
        }
        let mut j = 0usize;
        while j < rec_w.len() {
            if got[i][j] != rec_w[j] {
                panic!(
                    "input {:?}, record {}, field {}: got {:?}, want {:?}",
                    clip(input),
                    i,
                    j,
                    clip(&got[i][j]),
                    clip(&rec_w[j])
                );
            }
            j += 1;
        }
        i += 1;
    }
    return;
}

fn read_records_cfg(input: &[u8], mut reader: Reader) -> (Vec<Vec<Vec<u8>>>, Option<Error>) {
    reader_init_with_string(&mut reader, input);
    let (records, err) = read_all(&mut reader);
    reader_destroy(&mut reader);
    return (records, err);
}

fn read_records(input: &[u8]) -> (Vec<Vec<Vec<u8>>>, Option<Error>) {
    let mut r = Reader::default();
    r.fields_per_record = -1;
    return read_records_cfg(input, r);
}

fn write_records(
    records: &[Vec<Vec<u8>>],
    comma: i32,
    use_crlf: bool,
) -> (Vec<u8>, Option<IO_Error>) {
    let mut stream = Vec_Stream { data: Vec::new() };
    let err: Option<IO_Error>;
    {
        let mut w = Writer::default();
        w.comma = comma;
        w.use_crlf = use_crlf;
        writer_init(&mut w, &mut stream);
        err = write_all(&mut w, records);
    }
    return (stream.data, err);
}

fn unwrap_reader_error(err: Option<Error>, input: &[u8]) -> Reader_Error {
    match err {
        None => panic!("input {:?}: no error", clip(input)),
        Some(e) => match e {
            Error::Reader_Error(re) => return re,
            Error::IO_Error(io) => panic!("input {:?}: IO {:?}", clip(input), io),
        },
    }
}

fn expect_no_error(err: Option<Error>, input: &[u8]) {
    match err {
        None => return,
        Some(e) => panic!("input {:?}: {:?}", clip(input), e),
    }
}

#[test]
fn test_fix_multi_line_fields() {
    struct Case<'a> {
        input: &'a [u8],
        want: Vec<Vec<Vec<u8>>>,
    }
    let cases: Vec<Case> = vec![
        Case {
            input: b"\"a\"\"\nb\"\n",
            want: vec![rec(&[b"a\"\nb"])],
        },
        Case {
            input: b"\"a\"\",\nb\"\n",
            want: vec![rec(&[b"a\",\nb"])],
        },
        Case {
            input: b"\"a,\",b\nc,d\n",
            want: vec![rec(&[b"a,", b"b"]), rec(&[b"c", b"d"])],
        },
        Case {
            input: b"\xff,b\n",
            want: vec![rec(&[b"\xff", b"b"])],
        },
        Case {
            input: b"\"a\r\nb\"\r\n",
            want: vec![rec(&[b"a\nb"])],
        },
        Case {
            input: b"\"a\nb\",c\r\nd,\"e\r\nf\"\r\n",
            want: vec![rec(&[b"a\nb", b"c"]), rec(&[b"d", b"e\nf"])],
        },
        Case {
            input: b"\"a\nb\",c",
            want: vec![rec(&[b"a\nb", b"c"])],
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let input = c.input;
        let want = &c.want;
        let (got, err) = read_records(input);
        expect_no_error(err, input);
        expect_records(&got, want, input);
        ci += 1;
    }

    let (_got, err) = read_records(b"a\n\"b\n");
    let e = unwrap_reader_error(err, b"a\n\"b\n");
    assert!(e.kind == Reader_Error_Kind::Quote, "kind");
    assert!(e.start_line == 2 && e.line == 3, "lines");
    return;
}

#[test]
fn test_fix_buffer_allocator() {
    // The long-line behaviour is preserved.
    let mut long: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < 5000 {
        long.push(b'x');
        i += 1;
    }
    let mut input: Vec<u8> = Vec::new();
    input.extend_from_slice(b"first,second,third\n");
    input.extend_from_slice(&long);
    input.extend_from_slice(
        b"\nAAAAAAAAAAAAAAAAAAAAAAAA,BBBBBBBBBBBBBBBBBBBBBBBB,CCCCCCCCCCCCCCCCCCCCCCCC\n",
    );
    let want: Vec<Vec<Vec<u8>>> = vec![
        rec(&[b"first", b"second", b"third"]),
        rec(&[long.as_slice()]),
        rec(&[
            b"AAAAAAAAAAAAAAAAAAAAAAAA",
            b"BBBBBBBBBBBBBBBBBBBBBBBB",
            b"CCCCCCCCCCCCCCCCCCCCCCCC",
        ]),
    ];
    let mut r = Reader::default();
    r.reuse_record = true;
    r.fields_per_record = -1;
    reader_init_with_string(&mut r, &input);
    let mut wi = 0usize;
    while wi < want.len() {
        let (got, err) = read(&mut r);
        match err {
            None => {}
            Some(e) => panic!("read: {:?}", e),
        }
        let wrap: Vec<Vec<Vec<u8>>> = vec![got];
        let want_one: Vec<Vec<Vec<u8>>> = vec![want[wi].clone()];
        expect_records(&wrap, &want_one, &input);
        wi += 1;
    }
    reader_destroy(&mut r);
    return;
}

#[test]
fn test_fix_read_from_string_n() {
    let mut long_field: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < 5000 {
        long_field.push(b'x');
        i += 1;
    }
    let mut long_quoted: Vec<u8> = Vec::new();
    i = 0;
    while i < 3000 {
        long_quoted.extend_from_slice(b"ab\n");
        i += 1;
    }
    let mut input_long: Vec<u8> = Vec::new();
    input_long.extend_from_slice(&long_field);
    input_long.extend_from_slice(b",b\nc\n");
    let mut input_quoted: Vec<u8> = Vec::new();
    input_quoted.push(b'"');
    input_quoted.extend_from_slice(&long_quoted);
    input_quoted.extend_from_slice(b"\",z\nrest\n");

    struct Case<'a> {
        input: &'a [u8],
        want_n: usize,
        want: Vec<Vec<u8>>,
    }
    let cases: Vec<Case> = vec![
        Case {
            input: b"a,b\nc\n",
            want_n: 4,
            want: rec(&[b"a", b"b"]),
        },
        Case {
            input: b"a,b",
            want_n: 3,
            want: rec(&[b"a", b"b"]),
        },
        Case {
            input: b"a,b\r\nc\r\n",
            want_n: 5,
            want: rec(&[b"a", b"b"]),
        },
        Case {
            input: b"\n\na,b\nc\n",
            want_n: 6,
            want: rec(&[b"a", b"b"]),
        },
        Case {
            input: b"\"x\ny\",z\nnext\n",
            want_n: 8,
            want: rec(&[b"x\ny", b"z"]),
        },
        Case {
            input: input_long.as_slice(),
            want_n: 5003,
            want: rec(&[long_field.as_slice(), b"b"]),
        },
        Case {
            input: input_quoted.as_slice(),
            want_n: 9005,
            want: rec(&[long_quoted.as_slice(), b"z"]),
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let input = c.input;
        let want_n = c.want_n;
        let want = &c.want;
        let (got, n, err) = read_from_string(input);
        expect_no_error(err, input);
        assert!(
            n == want_n,
            "input {:?}: n = {}, want {}",
            clip(input),
            n,
            want_n
        );
        let got_wrap: Vec<Vec<Vec<u8>>> = vec![got];
        let want_wrap: Vec<Vec<Vec<u8>>> = vec![want.clone()];
        expect_records(&got_wrap, &want_wrap, input);
        ci += 1;
    }

    let (_got, n, err) = read_from_string(b"a\"b,c\nd\n");
    let e = unwrap_reader_error(err, b"a\"b,c\nd\n");
    assert!(e.kind == Reader_Error_Kind::Bare_Quote, "bare quote");
    assert!(n == 6, "n = {}, want 6", n);
    return;
}

#[test]
fn test_fix_writer_flush() {
    let records = vec![rec(&[b"a", b"b"])];
    let (out, err) = write_records(&records, 0, false);
    assert!(err.is_none(), "write error");
    assert!(out == b"a,b\n", "out {:?}", out);

    let mut stream = Vec_Stream { data: Vec::new() };
    {
        let mut w = Writer::default();
        writer_init(&mut w, &mut stream);
        let records = vec![rec(&[b"c"])];
        assert!(write_all(&mut w, &records).is_none(), "write_all");
        assert!(writer_flush(&mut w).is_none(), "flush");
    }
    assert!(stream.data == b"c\n", "data {:?}", stream.data);
    return;
}

#[test]
fn test_fix_writer_lone_cr() {
    struct Case<'a> {
        field: &'a [u8],
        crlf: &'a [u8],
        lf: &'a [u8],
    }
    let cases: Vec<Case> = vec![
        Case {
            field: b"a\rb",
            crlf: b"\"a\rb\"\r\n",
            lf: b"\"a\rb\"\n",
        },
        Case {
            field: b"\r",
            crlf: b"\"\r\"\r\n",
            lf: b"\"\r\"\n",
        },
        Case {
            field: b"a\r\nb",
            crlf: b"\"a\r\nb\"\r\n",
            lf: b"\"a\r\nb\"\n",
        },
        Case {
            field: b"a\r\r\nb",
            crlf: b"\"a\r\r\nb\"\r\n",
            lf: b"\"a\r\r\nb\"\n",
        },
        Case {
            field: b"a\n",
            crlf: b"\"a\r\n\"\r\n",
            lf: b"\"a\n\"\n",
        },
        Case {
            field: b"a\r",
            crlf: b"\"a\r\"\r\n",
            lf: b"\"a\r\"\n",
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let field = c.field;
        let crlf = c.crlf;
        let lf = c.lf;
        let records = vec![rec(&[field])];
        let (out, err) = write_records(&records, 0, true);
        assert!(err.is_none(), "wr err");
        assert!(
            out == crlf,
            "{:?} with use_crlf: got {:?}, want {:?}",
            field,
            out,
            crlf
        );
        let (out2, err2) = write_records(&records, 0, false);
        assert!(err2.is_none(), "wr err");
        assert!(out2 == lf, "{:?}: got {:?}, want {:?}", field, out2, lf);
        ci += 1;
    }
    return;
}

#[test]
fn test_fix_writer_lone_empty_field() {
    let records = vec![rec(&[b"x"]), rec(&[b""]), rec(&[b"", b""]), rec(&[b"y"])];
    let (out, err) = write_records(&records, 0, false);
    assert!(err.is_none(), "err");
    assert!(out == b"x\n\"\"\n,\ny\n", "out {:?}", out);
    let (back, rerr) = read_records(&out);
    expect_no_error(rerr, &out);
    expect_records(&back, &records, &out);

    let one = vec![rec(&[b""])];
    let (out2, err2) = write_records(&one, 0, true);
    assert!(err2.is_none(), "err");
    assert!(out2 == b"\"\"\r\n", "out {:?}", out2);
    return;
}

#[test]
fn read_final_record() {
    struct Case<'a> {
        input: &'a [u8],
        last0: &'a [u8],
        last1: &'a [u8],
    }
    let cases: Vec<Case> = vec![
        Case {
            input: b"first,second\nthird,fourth",
            last0: b"third",
            last1: b"fourth",
        },
        Case {
            input: b"first,second\nthird,fourth\n",
            last0: b"third",
            last1: b"fourth",
        },
        Case {
            input: b"first,second\r\nthird,fourth\r\n",
            last0: b"third",
            last1: b"fourth",
        },
        Case {
            input: b"first,second\n\"third\nfourth\",last",
            last0: b"third\nfourth",
            last1: b"last",
        },
        Case {
            input: b"first,second\n\"\",last",
            last0: b"",
            last1: b"last",
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let input = c.input;
        let last0 = c.last0;
        let last1 = c.last1;
        let mut r = Reader::default();
        r.reuse_record = true;
        r.reuse_record_buffer = true;
        reader_init_with_string(&mut r, input);
        let (record, err) = read(&mut r);
        assert!(err.is_none(), "first err");
        assert!(record.len() == 2, "first len");
        assert!(record[0] == b"first", "first 0");
        assert!(record[1] == b"second", "first 1");
        let (record2, err2) = read(&mut r);
        expect_no_error(err2, input);
        assert!(record2.len() == 2, "second len");
        assert!(record2[0] == last0, "second 0 {:?}", record2[0]);
        assert!(record2[1] == last1, "second 1 {:?}", record2[1]);
        let (record3, err3) = read(&mut r);
        match err3 {
            Some(e) => assert!(is_io_error(&e, IO_Error::EOF), "EOF"),
            None => panic!("expected EOF"),
        }
        assert!(record3.is_empty(), "third empty");
        reader_destroy(&mut r);
        ci += 1;
    }
    return;
}

#[test]
fn read_empty_input() {
    let mut r = Reader::default();
    reader_init_with_string(&mut r, b"");
    let (record, err) = read(&mut r);
    match err {
        Some(e) => assert!(is_io_error(&e, IO_Error::EOF), "EOF"),
        None => panic!("expected EOF"),
    }
    assert!(record.is_empty(), "empty");
    reader_destroy(&mut r);
    return;
}

#[test]
fn read_unterminated_quote() {
    let mut r = Reader::default();
    r.reuse_record = true;
    r.reuse_record_buffer = true;
    reader_init_with_string(&mut r, b"\"unfinished");
    let (_record, err) = read(&mut r);
    let e = unwrap_reader_error(err, b"\"unfinished");
    assert!(e.kind == Reader_Error_Kind::Quote, "kind");
    reader_destroy(&mut r);
    return;
}

#[test]
fn test_review_rfc4180() {
    struct Case<'a> {
        input: &'a [u8],
        want: Vec<Vec<Vec<u8>>>,
    }
    let cases: Vec<Case> = vec![
        Case {
            input: b"a,b,c\n",
            want: vec![rec(&[b"a", b"b", b"c"])],
        },
        Case {
            input: b"a,b,c",
            want: vec![rec(&[b"a", b"b", b"c"])],
        },
        Case {
            input: b"a,b,c\r\nd,e,f\r\n",
            want: vec![rec(&[b"a", b"b", b"c"]), rec(&[b"d", b"e", b"f"])],
        },
        Case {
            input: b"\"a\",\"b\"\n",
            want: vec![rec(&[b"a", b"b"])],
        },
        Case {
            input: b"\"a,b\",c\n",
            want: vec![rec(&[b"a,b", b"c"])],
        },
        Case {
            input: b"\"a\"\"b\"\n",
            want: vec![rec(&[b"a\"b"])],
        },
        Case {
            input: b"\"\"\n",
            want: vec![rec(&[b""])],
        },
        Case {
            input: b",\n",
            want: vec![rec(&[b"", b""])],
        },
        Case {
            input: b"a,\"\"\n",
            want: vec![rec(&[b"a", b""])],
        },
        Case {
            input: b",,\n",
            want: vec![rec(&[b"", b"", b""])],
        },
        Case {
            input: b"a\n\nb\n",
            want: vec![rec(&[b"a"]), rec(&[b"b"])],
        },
        Case {
            input: b"\n\n",
            want: vec![],
        },
        Case {
            input: b"\r\n\r\n",
            want: vec![],
        },
        Case {
            input: b"",
            want: vec![],
        },
        Case {
            input: b" a , b \n",
            want: vec![rec(&[b" a ", b" b "])],
        },
        Case {
            input: b"\"a\nb\"\n",
            want: vec![rec(&[b"a\nb"])],
        },
        Case {
            input: b"\"a\r\nb\"",
            want: vec![rec(&[b"a\nb"])],
        },
        Case {
            input: b"a\rb\n",
            want: vec![rec(&[b"a\rb"])],
        },
        Case {
            input: b"a,b\r",
            want: vec![rec(&[b"a", b"b"])],
        },
        Case {
            input: b"\xc3\xa9,\xc3\xbc\n",
            want: vec![rec(&[b"\xc3\xa9", b"\xc3\xbc"])],
        },
        Case {
            input: b"\xff\xfe,x\n",
            want: vec![rec(&[b"\xff\xfe", b"x"])],
        },
        Case {
            input: b"\"a\n\nb\"\n",
            want: vec![rec(&[b"a\n\nb"])],
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let input = c.input;
        let want = &c.want;
        let (got, err) = read_records(input);
        expect_no_error(err, input);
        expect_records(&got, want, input);
        ci += 1;
    }
    return;
}

fn bare_quote_err(start: i32, line: i32, col: i32) -> Reader_Error {
    return Reader_Error {
        kind: Reader_Error_Kind::Bare_Quote,
        start_line: start,
        line: line,
        column: col,
        expected: 0,
        got: 0,
    };
}

fn quote_err(start: i32, line: i32, col: i32) -> Reader_Error {
    return Reader_Error {
        kind: Reader_Error_Kind::Quote,
        start_line: start,
        line: line,
        column: col,
        expected: 0,
        got: 0,
    };
}

fn field_count_err(start: i32, line: i32, expected: i32, got: i32) -> Reader_Error {
    return Reader_Error {
        kind: Reader_Error_Kind::Field_Count,
        start_line: start,
        line: line,
        column: 0,
        expected: expected,
        got: got,
    };
}

fn invalid_delim_err() -> Reader_Error {
    return Reader_Error {
        kind: Reader_Error_Kind::Invalid_Delim,
        start_line: 0,
        line: 0,
        column: 0,
        expected: 0,
        got: 0,
    };
}

#[test]
fn test_review_errors() {
    struct Case {
        input: &'static [u8],
        reader: Reader,
        before: Vec<Vec<Vec<u8>>>,
        want: Reader_Error,
    }
    let mut cases: Vec<Case> = Vec::new();
    {
        let mut r = Reader::default();
        r.fields_per_record = -1;
        cases.push(Case {
            input: b"a\"b\n",
            reader: r,
            before: vec![],
            want: bare_quote_err(1, 1, 1),
        });
    }
    {
        let mut r = Reader::default();
        r.fields_per_record = -1;
        cases.push(Case {
            input: b"x,a\"b\n",
            reader: r,
            before: vec![rec(&[b"x"])],
            want: bare_quote_err(1, 1, 3),
        });
    }
    {
        let mut r = Reader::default();
        r.fields_per_record = -1;
        cases.push(Case {
            input: b"\"a\"b\n",
            reader: r,
            before: vec![],
            want: quote_err(1, 1, 2),
        });
    }
    {
        let mut r = Reader::default();
        r.fields_per_record = -1;
        cases.push(Case {
            input: b"\"abc\n",
            reader: r,
            before: vec![],
            want: quote_err(1, 2, 0),
        });
    }
    {
        let mut r = Reader::default();
        r.fields_per_record = -1;
        cases.push(Case {
            input: b"a,b\n\"c",
            reader: r,
            before: vec![rec(&[b"a", b"b"])],
            want: quote_err(2, 3, 0),
        });
    }
    {
        let mut r = Reader::default();
        r.fields_per_record = -1;
        cases.push(Case {
            input: b"a\n\"b\nc\"d\n",
            reader: r,
            before: vec![rec(&[b"a"])],
            want: quote_err(2, 3, 1),
        });
    }
    {
        let mut r = Reader::default();
        r.fields_per_record = 2;
        cases.push(Case {
            input: b"a,b\nc\nd,e\n",
            reader: r,
            before: vec![rec(&[b"a", b"b"]), rec(&[b"c"])],
            want: field_count_err(2, 2, 2, 1),
        });
    }
    cases.push(Case {
        input: b"a,b\nc\n",
        reader: Reader::default(),
        before: vec![rec(&[b"a", b"b"]), rec(&[b"c"])],
        want: field_count_err(2, 2, 2, 1),
    });
    {
        let mut r = Reader::default();
        r.comma = '"' as i32;
        cases.push(Case {
            input: b"a\n",
            reader: r,
            before: vec![],
            want: invalid_delim_err(),
        });
    }
    {
        let mut r = Reader::default();
        r.comma = ';' as i32;
        r.comment = ';' as i32;
        cases.push(Case {
            input: b"a\n",
            reader: r,
            before: vec![],
            want: invalid_delim_err(),
        });
    }
    {
        let mut r = Reader::default();
        r.comment = '\r' as i32;
        cases.push(Case {
            input: b"a\n",
            reader: r,
            before: vec![],
            want: invalid_delim_err(),
        });
    }
    {
        let mut r = Reader::default();
        r.comma = 0x110000;
        cases.push(Case {
            input: b"a\n",
            reader: r,
            before: vec![],
            want: invalid_delim_err(),
        });
    }
    {
        let mut r = Reader::default();
        r.comma = 0xd800;
        cases.push(Case {
            input: b"a\n",
            reader: r,
            before: vec![],
            want: invalid_delim_err(),
        });
    }
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let r_copy = Reader {
            comma: c.reader.comma,
            comment: c.reader.comment,
            fields_per_record: c.reader.fields_per_record,
            trim_leading_space: c.reader.trim_leading_space,
            lazy_quotes: c.reader.lazy_quotes,
            reuse_record: c.reader.reuse_record,
            reuse_record_buffer: c.reader.reuse_record_buffer,
            ..Reader::default()
        };
        let (got, err) = read_records_cfg(c.input, r_copy);
        let e = unwrap_reader_error(err, c.input);
        assert!(
            e == c.want,
            "input {:?}: got {:?}, want {:?}",
            c.input,
            e,
            c.want
        );
        expect_records(&got, &c.before, c.input);
        ci += 1;
    }
    return;
}

#[test]
fn test_review_options() {
    struct Case {
        input: &'static [u8],
        reader: Reader,
        want: Vec<Vec<Vec<u8>>>,
    }
    let mut cases: Vec<Case> = Vec::new();
    {
        let mut r = Reader::default();
        r.lazy_quotes = true;
        cases.push(Case {
            input: b"a\"b,\"c\"d\",e\n",
            reader: r,
            want: vec![rec(&[b"a\"b", b"c\"d", b"e"])],
        });
    }
    {
        let mut r = Reader::default();
        r.lazy_quotes = true;
        cases.push(Case {
            input: b"\"abc",
            reader: r,
            want: vec![rec(&[b"abc"])],
        });
    }
    {
        let mut r = Reader::default();
        r.lazy_quotes = true;
        cases.push(Case {
            input: b"\"abc\n",
            reader: r,
            want: vec![rec(&[b"abc\n"])],
        });
    }
    {
        let mut r = Reader::default();
        r.comment = '#' as i32;
        cases.push(Case {
            input: b"#x,\"y\na,b\n# c\n",
            reader: r,
            want: vec![rec(&[b"a", b"b"])],
        });
    }
    {
        let mut r = Reader::default();
        r.comment = '#' as i32;
        cases.push(Case {
            input: b" #x\n",
            reader: r,
            want: vec![rec(&[b" #x"])],
        });
    }
    {
        let mut r = Reader::default();
        r.comment = '#' as i32;
        cases.push(Case {
            input: b"\"a\n#b\"\n",
            reader: r,
            want: vec![rec(&[b"a\n#b"])],
        });
    }
    {
        let mut r = Reader::default();
        r.trim_leading_space = true;
        cases.push(Case {
            input: b"  a,\t\"b\", c\n",
            reader: r,
            want: vec![rec(&[b"a", b"b", b"c"])],
        });
    }
    {
        let mut r = Reader::default();
        r.comma = '\t' as i32;
        r.trim_leading_space = true;
        cases.push(Case {
            input: b"a\t\tb\n",
            reader: r,
            want: vec![rec(&[b"a", b"b"])],
        });
    }
    {
        let mut r = Reader::default();
        r.comma = '\t' as i32;
        cases.push(Case {
            input: b"a\t\tb\n",
            reader: r,
            want: vec![rec(&[b"a", b"", b"b"])],
        });
    }
    {
        let mut r = Reader::default();
        r.comma = ';' as i32;
        cases.push(Case {
            input: b"a;b,c\n",
            reader: r,
            want: vec![rec(&[b"a", b"b,c"])],
        });
    }
    {
        let mut r = Reader::default();
        r.comma = 0xa6;
        cases.push(Case {
            input: b"a\xc2\xa6\"b\xc2\xa6c\"\xc2\xa6d\n",
            reader: r,
            want: vec![rec(&[b"a", b"b\xc2\xa6c", b"d"])],
        });
    }
    {
        let mut r = Reader::default();
        r.comma = 0x1f600;
        cases.push(Case {
            input: b"a\xf0\x9f\x98\x80b\n",
            reader: r,
            want: vec![rec(&[b"a", b"b"])],
        });
    }
    {
        let mut r = Reader::default();
        r.fields_per_record = -1;
        cases.push(Case {
            input: b"a,b\nc\n",
            reader: r,
            want: vec![rec(&[b"a", b"b"]), rec(&[b"c"])],
        });
    }
    {
        let mut r = Reader::default();
        r.fields_per_record = 1;
        cases.push(Case {
            input: b"a\nb\n",
            reader: r,
            want: vec![rec(&[b"a"]), rec(&[b"b"])],
        });
    }
    {
        let mut r = Reader::default();
        r.comma = 0;
        cases.push(Case {
            input: b"a\n",
            reader: r,
            want: vec![rec(&[b"a"])],
        });
    }
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let r_copy = Reader {
            comma: c.reader.comma,
            comment: c.reader.comment,
            fields_per_record: c.reader.fields_per_record,
            trim_leading_space: c.reader.trim_leading_space,
            lazy_quotes: c.reader.lazy_quotes,
            reuse_record: c.reader.reuse_record,
            reuse_record_buffer: c.reader.reuse_record_buffer,
            ..Reader::default()
        };
        let (got, err) = read_records_cfg(c.input, r_copy);
        expect_no_error(err, c.input);
        expect_records(&got, &c.want, c.input);
        ci += 1;
    }
    return;
}

#[test]
fn test_review_long_lines() {
    let mut long: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < 10000 {
        long.push(b'x');
        i += 1;
    }
    let mut spread: Vec<u8> = Vec::new();
    i = 0;
    while i < 3000 {
        spread.extend_from_slice(b"ab\n");
        i += 1;
    }
    let mut input1: Vec<u8> = Vec::new();
    input1.extend_from_slice(&long);
    input1.extend_from_slice(b"\nb\n");
    let mut input2: Vec<u8> = Vec::new();
    input2.extend_from_slice(&long);
    input2.push(b',');
    input2.extend_from_slice(&long);
    input2.extend_from_slice(b"\r\nb\r\n");
    let mut input3: Vec<u8> = Vec::new();
    input3.push(b'"');
    input3.extend_from_slice(&spread);
    input3.extend_from_slice(b"\",z\n");
    let mut input4: Vec<u8> = Vec::new();
    input4.push(b'"');
    input4.extend_from_slice(&long);
    input4.extend_from_slice(b"\r\n");
    input4.extend_from_slice(&long);
    input4.extend_from_slice(b"\"\r\n");
    let mut long_nl_long: Vec<u8> = Vec::new();
    long_nl_long.extend_from_slice(&long);
    long_nl_long.push(b'\n');
    long_nl_long.extend_from_slice(&long);
    let mut input5: Vec<u8> = Vec::new();
    input5.extend_from_slice(&long);
    input5.push(b'\r');

    struct Case<'a> {
        input: &'a [u8],
        want: Vec<Vec<Vec<u8>>>,
    }
    let cases: Vec<Case> = vec![
        Case {
            input: input1.as_slice(),
            want: vec![rec(&[long.as_slice()]), rec(&[b"b"])],
        },
        Case {
            input: input2.as_slice(),
            want: vec![rec(&[long.as_slice(), long.as_slice()]), rec(&[b"b"])],
        },
        Case {
            input: input3.as_slice(),
            want: vec![rec(&[spread.as_slice(), b"z"])],
        },
        Case {
            input: input4.as_slice(),
            want: vec![rec(&[long_nl_long.as_slice()])],
        },
        Case {
            input: input5.as_slice(),
            want: vec![rec(&[long.as_slice()])],
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let input = c.input;
        let want = &c.want;
        let (got, err) = read_records(input);
        expect_no_error(err, input);
        expect_records(&got, want, input);
        ci += 1;
    }
    return;
}

#[test]
fn test_review_iterator_lines() {
    let mut r = Reader::default();
    r.reuse_record = true;
    r.reuse_record_buffer = true;
    r.fields_per_record = -1;
    reader_init_with_string(&mut r, b"a\n\nb\n\"c\nd\"\ne\n\"f");
    let mut lines: Vec<i32> = Vec::new();
    let mut fields: Vec<Vec<u8>> = Vec::new();
    loop {
        let (record, line, _err, more) = iterator_next(&mut r);
        if !more {
            break;
        }
        lines.push(line);
        fields.push(record[0].clone());
    }
    let want_lines = [0i32, 2, 4, 5];
    let want_fields: Vec<&[u8]> = vec![b"a", b"b", b"c\nd", b"e"];
    assert!(lines.len() == 4, "len lines");
    let mut i = 0usize;
    while i < want_lines.len() {
        assert!(lines[i] == want_lines[i], "line {}", i);
        assert!(fields[i] == want_fields[i], "field {}", i);
        i += 1;
    }
    let last_err = iterator_last_error(&r);
    let e = unwrap_reader_error(last_err, b"iterator");
    assert!(
        e.kind == Reader_Error_Kind::Quote && e.start_line == 7,
        "err"
    );
    reader_destroy(&mut r);

    let mut r2 = Reader::default();
    reader_init_with_string(&mut r2, b"a\n");
    loop {
        let (_record, _line, _err, more) = iterator_next(&mut r2);
        if !more {
            break;
        }
    }
    match iterator_last_error(&r2) {
        Some(e) => assert!(is_io_error(&e, IO_Error::EOF), "EOF"),
        None => panic!("expected EOF"),
    }
    reader_destroy(&mut r2);
    return;
}

#[test]
fn test_review_reuse() {
    let mut r = Reader::default();
    r.reuse_record = true;
    r.reuse_record_buffer = true;
    reader_init_with_string(&mut r, b"a,b\nc,d\n");
    let (first, err) = read(&mut r);
    expect_no_error(err, b"a,b");
    expect_records(&[first], &[rec(&[b"a", b"b"])], b"a,b");
    let (second, err2) = read(&mut r);
    expect_no_error(err2, b"c,d");
    expect_records(&[second], &[rec(&[b"c", b"d"])], b"c,d");
    reader_destroy(&mut r);

    let mut r2 = Reader::default();
    reader_init_with_string(&mut r2, b"a,b\nc,d\n");
    let (one, _) = read(&mut r2);
    let (two, _) = read(&mut r2);
    expect_records(
        &[one, two],
        &[rec(&[b"a", b"b"]), rec(&[b"c", b"d"])],
        b"a,b",
    );
    reader_destroy(&mut r2);
    return;
}

#[test]
fn test_review_stream_error() {
    struct Case<'a> {
        data: &'a [u8],
        want_fields: Vec<&'a [u8]>,
    }
    let cases: Vec<Case> = vec![
        Case {
            data: b"a,b",
            want_fields: vec![b"a", b"b"],
        },
        Case {
            data: b"\"ab\"\"",
            want_fields: vec![b"ab\""],
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let data = c.data;
        let want_fields = &c.want_fields;
        let stream = Failing_Stream {
            data: data.to_vec(),
            pos: 0,
        };
        let mut r = Reader::default();
        reader_init(&mut r, stream);
        let (got, err) = read(&mut r);
        match err {
            Some(e) => assert!(is_io_error(&e, IO_Error::Unknown), "input {:?}", data),
            None => panic!("input {:?}: expected error", data),
        }
        let want_rec = vec![rec(want_fields)];
        expect_records(&[got], &want_rec, data);
        reader_destroy(&mut r);
        ci += 1;
    }
    return;
}

#[test]
fn test_review_writer_quoting() {
    struct Case {
        record: Vec<Vec<u8>>,
        comma: i32,
        use_crlf: bool,
        want: &'static [u8],
    }
    let cases: Vec<Case> = vec![
        Case {
            record: rec(&[b"a", b"b"]),
            comma: 0,
            use_crlf: false,
            want: b"a,b\n",
        },
        Case {
            record: rec(&[b"a,b"]),
            comma: 0,
            use_crlf: false,
            want: b"\"a,b\"\n",
        },
        Case {
            record: rec(&[b"a\"b"]),
            comma: 0,
            use_crlf: false,
            want: b"\"a\"\"b\"\n",
        },
        Case {
            record: rec(&[b"a\nb"]),
            comma: 0,
            use_crlf: false,
            want: b"\"a\nb\"\n",
        },
        Case {
            record: rec(&[b"a\rb"]),
            comma: 0,
            use_crlf: false,
            want: b"\"a\rb\"\n",
        },
        Case {
            record: rec(&[b" a"]),
            comma: 0,
            use_crlf: false,
            want: b"\" a\"\n",
        },
        Case {
            record: rec(&[b"\ta"]),
            comma: 0,
            use_crlf: false,
            want: b"\"\ta\"\n",
        },
        Case {
            record: rec(&[b"a "]),
            comma: 0,
            use_crlf: false,
            want: b"a \n",
        },
        Case {
            record: rec(&[b"\\."]),
            comma: 0,
            use_crlf: false,
            want: b"\"\\.\"\n",
        },
        Case {
            record: rec(&[b"", b"x"]),
            comma: 0,
            use_crlf: false,
            want: b",x\n",
        },
        Case {
            record: rec(&[b"x", b""]),
            comma: 0,
            use_crlf: false,
            want: b"x,\n",
        },
        Case {
            record: rec(&[b"\xc3\xa9", b"\xc3\xbc"]),
            comma: 0,
            use_crlf: false,
            want: b"\xc3\xa9,\xc3\xbc\n",
        },
        Case {
            record: vec![],
            comma: 0,
            use_crlf: false,
            want: b"\n",
        },
        Case {
            record: rec(&[b"a,b", b"c\td"]),
            comma: '\t' as i32,
            use_crlf: false,
            want: b"a,b\t\"c\td\"\n",
        },
        Case {
            record: rec(&[b"a\xc2\xa6b", b"c\"d"]),
            comma: 0xa6,
            use_crlf: false,
            want: b"\"a\xc2\xa6b\"\xc2\xa6\"c\"\"d\"\n",
        },
        Case {
            record: rec(&[b"a\nb", b" c"]),
            comma: 0xa6,
            use_crlf: false,
            want: b"\"a\nb\"\xc2\xa6\" c\"\n",
        },
        Case {
            record: rec(&[b"a", b"b\nc"]),
            comma: 0,
            use_crlf: true,
            want: b"a,\"b\r\nc\"\r\n",
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        let (got, err) = write_records(&[c.record.clone()], c.comma, c.use_crlf);
        match err {
            None => {}
            Some(e) => panic!("err {:?}", e),
        }
        assert!(got == c.want, "got {:?}, want {:?}", got, c.want);
        ci += 1;
    }
    let bad = [b'"' as i32, 0xd800, 0x110000];
    let mut i = 0usize;
    while i < bad.len() {
        let (out, err) = write_records(&[rec(&[b"a"])], bad[i], false);
        match err {
            None => panic!("bad comma {}: no error out {:?}", bad[i], out),
            Some(e) => match e {
                IO_Error::No_Progress => {}
                IO_Error::EOF => panic!("bad comma {}: EOF", bad[i]),
                IO_Error::Unknown => panic!("bad comma {}: Unknown", bad[i]),
                IO_Error::Unsupported => panic!("bad comma {}: Unsupported", bad[i]),
                IO_Error::Short_Write => panic!("bad comma {}: Short_Write", bad[i]),
            },
        }
        i += 1;
    }
    return;
}

struct Rng {
    state: u64,
}

impl Rng {
    fn next(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        return (self.state >> 33) as u32;
    }

    fn int_max(&mut self, max: u32) -> u32 {
        return self.next() % max;
    }

    fn choice<'a>(&mut self, items: &'a [&'a [u8]]) -> &'a [u8] {
        let idx = self.int_max(items.len() as u32) as usize;
        return items[idx];
    }

    fn choice_i32(&mut self, items: &[i32]) -> i32 {
        let idx = self.int_max(items.len() as u32) as usize;
        return items[idx];
    }
}

#[test]
fn test_review_round_trip() {
    let tokens: Vec<&[u8]> = vec![
        b"a",
        b"b",
        b" ",
        b",",
        b";",
        b"\t",
        b"\"",
        b"\n",
        b"\r",
        b"\xc3\xa9",
        b"\xc2\xa6",
        b"\\.",
    ];
    let commas = [',' as i32, ';' as i32, '\t' as i32, 0xa6];
    let mut rng = Rng { state: 0x12345678 };
    let mut round = 0usize;
    while round < 2000 {
        let nrec = 1 + rng.int_max(6) as usize;
        let mut records: Vec<Vec<Vec<u8>>> = Vec::with_capacity(nrec);
        let mut ri = 0usize;
        while ri < nrec {
            let nf = 1 + rng.int_max(5) as usize;
            let mut record: Vec<Vec<u8>> = Vec::with_capacity(nf);
            let mut fi = 0usize;
            while fi < nf {
                let nt = rng.int_max(8) as usize;
                let mut field: Vec<u8> = Vec::new();
                let mut ti = 0usize;
                while ti < nt {
                    let tok = rng.choice(&tokens);
                    if tok == b"\n" && field.ends_with(b"\r") {
                        ti += 1;
                        continue;
                    }
                    field.extend_from_slice(tok);
                    ti += 1;
                }
                record.push(field);
                fi += 1;
            }
            records.push(record);
            ri += 1;
        }
        let comma = rng.choice_i32(&commas);
        let use_crlf = rng.int_max(2) == 0;
        let (out, err) = write_records(&records, comma, use_crlf);
        match err {
            None => {}
            Some(e) => panic!("write error {:?}", e),
        }
        let mut r = Reader::default();
        r.comma = comma;
        r.fields_per_record = -1;
        let (back, rerr) = read_records_cfg(&out, r);
        expect_no_error(rerr, &out);
        expect_records(&back, &records, &out);

        if comma == ',' as i32 {
            let mut rest: &[u8] = &out;
            let mut wi = 0usize;
            while wi < records.len() {
                let (got, n, serr) = read_from_string(rest);
                expect_no_error(serr, rest);
                expect_records(&[got], &[records[wi].clone()], rest);
                rest = &rest[n..];
                wi += 1;
            }
            assert!(rest.is_empty(), "left after last record: {:?}", rest);
        }
        round += 1;
    }
    return;
}
