//! Reader and writer for comma-separated values (`CSV`) files, per [RFC 4180](https://tools.ietf.org/html/rfc4180.html).
#![allow(non_camel_case_types, non_upper_case_globals)]
#![warn(missing_docs)]

use std::boxed::Box;
use std::vec::Vec;

/// Capacity reserved for the reader's internal record buffer.
pub const DEFAULT_RECORD_BUFFER_CAPACITY: usize = 256;

/// Minimal I/O error set used by the CSV reader and writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IO_Error {
    /// The input ended.
    EOF,
    /// The underlying stream failed.
    Unknown,
    /// The stream does not support the requested operation.
    Unsupported,
    /// A write made no progress.
    No_Progress,
    /// The stream accepted only part of a write.
    Short_Write,
}

///
pub trait Stream {
    /// Reads up to `p.len()` bytes, returning bytes read or an error.
    fn read(&mut self, p: &mut [u8]) -> Result<usize, IO_Error>;
    /// Writes bytes, returning bytes written or an error.
    fn write(&mut self, p: &[u8]) -> Result<usize, IO_Error>;
    /// Flushes buffered output.
    fn flush(&mut self) -> Result<(), IO_Error>;
}

/// Empty placeholder stream used by a default-constructed [`Reader`].
struct Null_Stream;

impl Stream for Null_Stream {
    fn read(&mut self, _p: &mut [u8]) -> Result<usize, IO_Error> {
        return Err(IO_Error::Unsupported);
    }

    fn write(&mut self, _p: &[u8]) -> Result<usize, IO_Error> {
        return Err(IO_Error::Unsupported);
    }

    fn flush(&mut self) -> Result<(), IO_Error> {
        return Err(IO_Error::Unsupported);
    }
}

/// In-memory stream over a byte vector, used by the string entry points.
struct Slice_Stream {
    data: Vec<u8>,
    pos: usize,
}

impl Stream for Slice_Stream {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, IO_Error> {
        if self.pos >= self.data.len() {
            return Err(IO_Error::EOF);
        }
        let mut count = p.len();
        let remaining = self.data.len() - self.pos;
        if count > remaining {
            count = remaining;
        }
        let mut i = 0;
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
        return Ok(());
    }
}

/// Reason a record could not be parsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reader_Error_Kind {
    /// A double quote appeared in an unquoted field.
    Bare_Quote,
    /// A quoted field has an extra or missing quote.
    Quote,
    /// A record has the wrong number of fields.
    Field_Count,
    /// The configured comma or comment delimiter is invalid.
    Invalid_Delim,
}

/// Parse error with source position and optional field-count details.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reader_Error {
    /// What kind of parse error occurred.
    pub kind: Reader_Error_Kind,
    /// Line on which the record started.
    pub start_line: i32,
    /// Current line.
    pub line: i32,
    /// Column where the error was found.
    pub column: i32,
    /// Expected field count for [`Reader_Error_Kind::Field_Count`].
    pub expected: i32,
    /// Actual field count for [`Reader_Error_Kind::Field_Count`].
    pub got: i32,
}

/// CSV error: either a record parse error or an I/O error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A record could not be parsed.
    Reader_Error(Reader_Error),
    /// The underlying stream failed.
    IO_Error(IO_Error),
}

/// Returns whether `err` is the specific I/O error `io_err`.
pub fn is_io_error(err: &Error, io_err: IO_Error) -> bool {
    match err {
        Error::IO_Error(e) => return *e == io_err,
        Error::Reader_Error(_) => return false,
    }
}

/// Reader for records from a CSV-encoded stream, following RFC 4180.
pub struct Reader {
    /// Field delimiter. `reader_init` sets a zero delimiter to `','`.
    pub comma: i32,
    /// Comment character; lines beginning with it are ignored. Zero disables.
    pub comment: i32,
    /// Expected fields per record: >0 requires that count, 0 adopts the first record's count, <0 disables checking.
    pub fields_per_record: i32,
    /// Ignore leading whitespace in every field.
    pub trim_leading_space: bool,
    /// Allow quotes in unquoted fields and non-doubled quotes in quoted ones.
    pub lazy_quotes: bool,
    /// Retain the last returned record list for reuse.
    pub reuse_record: bool,
    /// Retain and reuse field backing storage.
    pub reuse_record_buffer: bool,

    /// Input stream. The reader owns the stream and consumes it.
    input: Box<dyn Stream>,
    /// Lookahead buffer filled from the stream.
    pending: Vec<u8>,
    /// First unread byte in `pending`.
    pending_pos: usize,
    /// Terminal stream status once reached.
    terminal: Option<IO_Error>,
    /// Current line number, used by iterator indices and errors.
    line_count: i32,
    /// Growable record field data.
    record_buffer: Vec<u8>,
    /// End offset of every parsed field in `record_buffer`.
    field_indices: Vec<usize>,
    /// Last record when `reuse_record` is set.
    last_record: Vec<Vec<u8>>,
    /// Number of input bytes consumed into lines so far.
    consumed: usize,
    /// Error that stopped the last iterator step.
    last_iterator_error: Option<Error>,
}

impl Default for Reader {
    fn default() -> Reader {
        return Reader {
            comma: 0,
            comment: 0,
            fields_per_record: 0,
            trim_leading_space: false,
            lazy_quotes: false,
            reuse_record: false,
            reuse_record_buffer: false,
            input: Box::new(Null_Stream),
            pending: Vec::new(),
            pending_pos: 0,
            terminal: None,
            line_count: 0,
            record_buffer: Vec::with_capacity(DEFAULT_RECORD_BUFFER_CAPACITY),
            field_indices: Vec::new(),
            last_record: Vec::new(),
            consumed: 0,
            last_iterator_error: None,
        };
    }
}

/// Initializes a reader from `r`; a zero comma is replaced by `','`.
pub fn reader_init<S: Stream + 'static>(reader: &mut Reader, r: S) {
    match reader.comma {
        0x00 | 0x0a | 0x0d | 0xfffd => reader.comma = ',' as i32,
        _ => {}
    }
    reader.input = Box::new(r);
    reader.pending.clear();
    reader.pending_pos = 0;
    reader.terminal = None;
    reader.consumed = 0;
    if reader.record_buffer.capacity() < DEFAULT_RECORD_BUFFER_CAPACITY {
        reader
            .record_buffer
            .reserve(DEFAULT_RECORD_BUFFER_CAPACITY - reader.record_buffer.capacity());
    }
    reader.record_buffer.clear();
    reader.field_indices.clear();
    reader.last_record.clear();
    reader.last_iterator_error = None;
    return;
}

/// Initializes a reader from a byte string.
pub fn reader_init_with_string(reader: &mut Reader, s: &[u8]) {
    let stream = Slice_Stream {
        data: s.to_vec(),
        pos: 0,
    };
    reader_init(reader, stream);
    return;
}

/// Releases a reader's internal buffers and stream.
pub fn reader_destroy(r: &mut Reader) {
    r.input = Box::new(Null_Stream);
    r.pending.clear();
    r.pending_pos = 0;
    r.terminal = None;
    r.record_buffer.clear();
    r.field_indices.clear();
    r.last_record.clear();
    return;
}

/// Returns the next record and the zero-based index of the line it ends on.
/// Iteration stops at the first error, including end of input (`EOF`); the returned `bool` reports whether another record is available.
pub fn iterator_next(r: &mut Reader) -> (Vec<Vec<u8>>, i32, Option<Error>, bool) {
    let (record, err) = read(r);
    r.last_iterator_error = err;
    let more = err.is_none();
    return (record, r.line_count - 1, err, more);
}

/// Returns the error that ended the last iterator loop.
pub fn iterator_last_error(r: &Reader) -> Option<Error> {
    return r.last_iterator_error;
}

/// Reads a single record of fields from `r`.
pub fn read(r: &mut Reader) -> (Vec<Vec<u8>>, Option<Error>) {
    let (record, err) = read_record_mut(r);
    if r.reuse_record {
        r.last_record = record.clone();
    }
    return (record, err);
}

/// Reads all remaining records, treating end of input as success.
pub fn read_all(r: &mut Reader) -> (Vec<Vec<Vec<u8>>>, Option<Error>) {
    let mut records: Vec<Vec<Vec<u8>>> = Vec::new();
    loop {
        let (record, err) = read_record_mut(r);
        let mut is_eof = false;
        if let Some(e) = err {
            is_eof = is_io_error(&e, IO_Error::EOF);
        }
        if is_eof {
            return (records, None);
        }
        if let Some(e) = err {
            if !record.is_empty() {
                records.push(record);
            }
            return (records, Some(e));
        }
        records.push(record);
    }
}

/// Reads one record from `input` and returns the bytes it consumed.
pub fn read_from_string(input: &[u8]) -> (Vec<Vec<u8>>, usize, Option<Error>) {
    let mut r = Reader::default();
    reader_init_with_string(&mut r, input);
    let (record, err) = read(&mut r);
    let n = r.consumed;
    reader_destroy(&mut r);
    return (record, n, err);
}

/// Reads all records from `input`.
pub fn read_all_from_string(input: &[u8]) -> (Vec<Vec<Vec<u8>>>, Option<Error>) {
    let mut r = Reader::default();
    reader_init_with_string(&mut r, input);
    let (records, err) = read_all(&mut r);
    reader_destroy(&mut r);
    return (records, err);
}

/// Decodes one UTF-8 rune from the start of `b`, returning `(rune, width)`.
fn decode_rune(b: &[u8]) -> (i32, usize) {
    if b.is_empty() {
        return (0xfffd, 0);
    }
    let c0 = b[0];
    if c0 < 0x80 {
        return (c0 as i32, 1);
    }
    let need: usize;
    let cp_init: u32;
    if c0 >= 0xc2 && c0 <= 0xdf {
        need = 1;
        cp_init = (c0 & 0x1f) as u32;
    } else if c0 >= 0xe0 && c0 <= 0xef {
        need = 2;
        cp_init = (c0 & 0x0f) as u32;
    } else if c0 >= 0xf0 && c0 <= 0xf4 {
        need = 3;
        cp_init = (c0 & 0x07) as u32;
    } else {
        return (0xfffd, 1);
    }
    let mut cp: u32 = cp_init;
    if b.len() < need + 1 {
        return (0xfffd, 1);
    }
    let mut i = 1usize;
    while i <= need {
        let c = b[i];
        if c < 0x80 || c > 0xbf {
            return (0xfffd, 1);
        }
        cp = (cp << 6) | ((c & 0x3f) as u32);
        i += 1;
    }
    if need == 2 && cp < 0x800 {
        return (0xfffd, 1);
    }
    if need == 3 && cp < 0x10000 {
        return (0xfffd, 1);
    }
    if cp > 0x10ffff || (cp >= 0xd800 && cp <= 0xdfff) {
        return (0xfffd, 1);
    }
    return (cp as i32, need + 1);
}

/// Encodes one rune into `out`, returning its byte width.
fn encode_rune(r: i32, out: &mut [u8; 4]) -> usize {
    if r < 0 || r > 0x10ffff || (r >= 0xd800 && r <= 0xdfff) {
        out[0] = 0xef;
        out[1] = 0xbf;
        out[2] = 0xbd;
        return 3;
    }
    let cp = r as u32;
    if cp < 0x80 {
        out[0] = cp as u8;
        return 1;
    }
    if cp < 0x800 {
        out[0] = (0xc0 | (cp >> 6)) as u8;
        out[1] = (0x80 | (cp & 0x3f)) as u8;
        return 2;
    }
    if cp < 0x10000 {
        out[0] = (0xe0 | (cp >> 12)) as u8;
        out[1] = (0x80 | ((cp >> 6) & 0x3f)) as u8;
        out[2] = (0x80 | (cp & 0x3f)) as u8;
        return 3;
    }
    out[0] = (0xf0 | (cp >> 18)) as u8;
    out[1] = (0x80 | ((cp >> 12) & 0x3f)) as u8;
    out[2] = (0x80 | ((cp >> 6) & 0x3f)) as u8;
    out[3] = (0x80 | (cp & 0x3f)) as u8;
    return 4;
}

/// Width in bytes of a valid rune encoding.
fn rune_size(r: i32) -> usize {
    if r < 0 {
        return 0;
    }
    if r <= 0x7f {
        return 1;
    }
    if r <= 0x7ff {
        return 2;
    }
    if r >= 0xd800 && r <= 0xdfff {
        return 0;
    }
    if r <= 0xffff {
        return 3;
    }
    if r <= 0x10ffff {
        return 4;
    }
    return 0;
}

/// Reports whether `r` is a valid Unicode scalar value.
fn valid_rune(r: i32) -> bool {
    if r < 0 {
        return false;
    }
    if r >= 0xd800 && r <= 0xdfff {
        return false;
    }
    if r > 0x10ffff {
        return false;
    }
    return true;
}

/// Reports whether `r` is acceptable as a field or comment delimiter.
fn is_valid_delim(r: i32) -> bool {
    match r {
        0 | 34 | 13 | 10 | 0xfffd => return false,
        _ => {}
    }
    return valid_rune(r);
}

/// Finds the first occurrence of byte `c` in `s`.
fn index_byte(s: &[u8], c: u8) -> i32 {
    let mut i = 0usize;
    while i < s.len() {
        if s[i] == c {
            return i as i32;
        }
        i += 1;
    }
    return -1;
}

/// Finds the first occurrence of rune `r` in `s`.
fn index_rune(s: &[u8], r: i32) -> i32 {
    if r >= 0 && r < 0x80 {
        return index_byte(s, r as u8);
    }
    if r == 0xfffd {
        let mut i = 0usize;
        while i < s.len() {
            let (ch, w) = decode_rune(&s[i..]);
            if ch == 0xfffd {
                return i as i32;
            }
            if w == 0 {
                i += 1;
            } else {
                i += w;
            }
        }
        return -1;
    }
    if !valid_rune(r) {
        return -1;
    }
    let mut enc = [0u8; 4];
    let w = encode_rune(r, &mut enc);
    let mut i = 0usize;
    while i + w <= s.len() {
        let mut j = 0usize;
        let mut same = true;
        while j < w {
            if s[i + j] != enc[j] {
                same = false;
                break;
            }
            j += 1;
        }
        if same {
            return i as i32;
        }
        i += 1;
    }
    return -1;
}

///
fn rune_count(s: &[u8]) -> i32 {
    let mut count = 0i32;
    let mut i = 0usize;
    while i < s.len() {
        let (_, w) = decode_rune(&s[i..]);
        if w == 0 {
            i += 1;
        } else {
            i += w;
        }
        count += 1;
    }
    return count;
}

///
fn is_space_rune(r: i32) -> bool {
    if r < 0x2000 {
        match r {
            0x09 | 0x0a | 0x0b | 0x0c | 0x0d | 0x20 | 0x85 | 0xa0 | 0x1680 => return true,
            _ => return false,
        }
    }
    if r <= 0x200a {
        return true;
    }
    match r {
        0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 => return true,
        _ => return false,
    }
}

///
fn trim_left_space(s: &[u8]) -> &[u8] {
    let mut i = 0usize;
    while i < s.len() {
        let (r, w) = decode_rune(&s[i..]);
        if w == 0 {
            break;
        }
        if !is_space_rune(r) {
            break;
        }
        i += w;
    }
    return &s[i..];
}

///
fn length_newline(b: &[u8]) -> usize {
    if !b.is_empty() && b[b.len() - 1] == b'\n' {
        return 1;
    }
    return 0;
}

/// Reads one physical line from the input, normalizing CRLF to LF.
fn read_line(r: &mut Reader) -> (Vec<u8>, Option<IO_Error>) {
    let mut line: Vec<u8> = Vec::new();
    let mut terminal: Option<IO_Error> = None;
    loop {
        if r.pending_pos < r.pending.len() {
            let mut idx = r.pending_pos;
            while idx < r.pending.len() && r.pending[idx] != b'\n' {
                idx += 1;
            }
            if idx < r.pending.len() {
                line.extend_from_slice(&r.pending[r.pending_pos..idx + 1]);
                r.pending_pos = idx + 1;
                break;
            }
            line.extend_from_slice(&r.pending[r.pending_pos..]);
            r.pending_pos = r.pending.len();
        }
        if let Some(t) = r.terminal {
            terminal = Some(t);
            break;
        }
        let mut tmp = [0u8; 4096];
        let res = r.input.read(&mut tmp);
        match res {
            Ok(0) => {
                r.terminal = Some(IO_Error::EOF);
            }
            Ok(n) => {
                r.pending.clear();
                r.pending_pos = 0;
                r.pending.extend_from_slice(&tmp[..n]);
            }
            Err(e) => {
                r.terminal = Some(e);
            }
        }
    }
    r.consumed += line.len();
    if r.pending_pos >= r.pending.len() {
        r.pending.clear();
        r.pending_pos = 0;
    }
    if let Some(t) = terminal {
        if t == IO_Error::EOF && !line.is_empty() {
            terminal = None;
            if line[line.len() - 1] == b'\r' {
                line.pop();
            }
        }
    }
    r.line_count += 1;
    if line.len() >= 2 && line[line.len() - 2] == b'\r' && line[line.len() - 1] == b'\n' {
        let idx = line.len() - 2;
        line[idx] = b'\n';
        line.pop();
    }
    return (line, terminal);
}

/// Reads a single record, building owned field byte vectors.
fn read_record_mut(r: &mut Reader) -> (Vec<Vec<u8>>, Option<Error>) {
    if r.comma == r.comment
        || !is_valid_delim(r.comma)
        || (r.comment != 0 && !is_valid_delim(r.comment))
    {
        let err = Reader_Error {
            kind: Reader_Error_Kind::Invalid_Delim,
            start_line: 0,
            line: r.line_count,
            column: 0,
            expected: 0,
            got: 0,
        };
        return (Vec::new(), Some(Error::Reader_Error(err)));
    }

    let mut line: Vec<u8> = Vec::new();
    let mut full_line: Vec<u8> = Vec::new();
    let mut err_read: Option<IO_Error> = None;
    loop {
        if err_read.is_some() {
            break;
        }
        let (next_line, next_err) = read_line(r);
        line = next_line;
        err_read = next_err;
        if r.comment != 0 {
            let (first_rune, _) = decode_rune(&line);
            if first_rune == r.comment {
                line.clear();
                continue;
            }
        }
        if err_read.is_none() && line.len() == length_newline(&line) {
            line.clear();
            continue;
        }
        full_line = line.clone();
        break;
    }

    if let Some(e) = err_read {
        if e == IO_Error::EOF {
            return (Vec::new(), Some(Error::IO_Error(e)));
        }
    }

    let mut err: Option<Error> = None;
    let quote_len = 1usize;
    let comma_len = rune_size(r.comma);
    let record_line = r.line_count;
    r.record_buffer.clear();
    r.field_indices.clear();
    let mut line_start = 0usize;

    'parse_field: loop {
        if r.trim_leading_space {
            let trimmed = trim_left_space(&line[line_start..]);
            line_start = line.len() - trimmed.len();
        }
        let cur = &line[line_start..];
        if cur.is_empty() || cur[0] != b'"' {
            let i = index_rune(cur, r.comma);
            let field: &[u8];
            if i >= 0 {
                field = &cur[..i as usize];
            } else {
                field = &cur[..cur.len() - length_newline(cur)];
            }
            if !r.lazy_quotes {
                let j = index_byte(field, b'"');
                if j >= 0 {
                    let prefix_len = full_line.len() - (cur.len() - j as usize);
                    let column = rune_count(&full_line[..prefix_len]);
                    let re = Reader_Error {
                        kind: Reader_Error_Kind::Bare_Quote,
                        start_line: record_line,
                        line: r.line_count,
                        column: column,
                        expected: 0,
                        got: 0,
                    };
                    err = Some(Error::Reader_Error(re));
                    break 'parse_field;
                }
            }
            r.record_buffer.extend_from_slice(field);
            r.field_indices.push(r.record_buffer.len());
            if i >= 0 {
                line_start += i as usize + comma_len;
                continue 'parse_field;
            }
            break 'parse_field;
        } else {
            line_start += quote_len;
            loop {
                let cur = &line[line_start..];
                let i = index_byte(cur, b'"');
                if i >= 0 {
                    let iu = i as usize;
                    r.record_buffer.extend_from_slice(&cur[..iu]);
                    line_start += iu + quote_len;
                    let after = &line[line_start..];
                    let (ch, _) = decode_rune(after);
                    if ch == 34 {
                        r.record_buffer.push(b'"');
                        line_start += quote_len;
                    } else if ch == r.comma {
                        line_start += comma_len;
                        r.field_indices.push(r.record_buffer.len());
                        continue 'parse_field;
                    } else if length_newline(after) == after.len() {
                        r.field_indices.push(r.record_buffer.len());
                        break 'parse_field;
                    } else if r.lazy_quotes {
                        r.record_buffer.push(b'"');
                    } else {
                        let rest_len = line.len() - line_start;
                        let prefix_len = full_line.len() - rest_len - quote_len;
                        let column = rune_count(&full_line[..prefix_len]);
                        let re = Reader_Error {
                            kind: Reader_Error_Kind::Quote,
                            start_line: record_line,
                            line: r.line_count,
                            column: column,
                            expected: 0,
                            got: 0,
                        };
                        err = Some(Error::Reader_Error(re));
                        break 'parse_field;
                    }
                } else if !cur.is_empty() {
                    r.record_buffer.extend_from_slice(cur);
                    if err_read.is_some() {
                        break 'parse_field;
                    }
                    let (next_line, next_err) = read_line(r);
                    line = next_line;
                    line_start = 0;
                    err_read = next_err;
                    if let Some(e) = err_read {
                        if e == IO_Error::EOF {
                            err_read = None;
                        }
                    }
                    full_line = line.clone();
                } else {
                    if !r.lazy_quotes && err_read.is_none() {
                        let column = rune_count(&full_line);
                        let re = Reader_Error {
                            kind: Reader_Error_Kind::Quote,
                            start_line: record_line,
                            line: r.line_count,
                            column: column,
                            expected: 0,
                            got: 0,
                        };
                        err = Some(Error::Reader_Error(re));
                        break 'parse_field;
                    }
                    r.field_indices.push(r.record_buffer.len());
                    break 'parse_field;
                }
            }
        }
    }

    if err.is_none() {
        if let Some(e) = err_read {
            err = Some(Error::IO_Error(e));
        }
    }

    let count = r.field_indices.len();
    let mut dst: Vec<Vec<u8>> = Vec::with_capacity(count);
    let mut pre_idx = 0usize;
    let mut i = 0usize;
    while i < count {
        let idx = r.field_indices[i];
        let field = r.record_buffer[pre_idx..idx].to_vec();
        dst.push(field);
        pre_idx = idx;
        i += 1;
    }

    if r.fields_per_record > 0 {
        if dst.len() as i32 != r.fields_per_record && err.is_none() {
            let re = Reader_Error {
                kind: Reader_Error_Kind::Field_Count,
                start_line: record_line,
                line: r.line_count,
                column: 0,
                expected: r.fields_per_record,
                got: dst.len() as i32,
            };
            err = Some(Error::Reader_Error(re));
        }
    } else if r.fields_per_record == 0 {
        r.fields_per_record = dst.len() as i32;
    }
    return (dst, err);
}

/// Writer for CSV records.
pub struct Writer<'a> {
    /// Field delimiter. `writer_init` sets a zero delimiter to `','`.
    pub comma: i32,
    /// Use `\r\n` as the line terminator and in quoted newlines.
    pub use_crlf: bool,
    /// Destination stream, set by [`writer_init`].
    w: Option<&'a mut dyn Stream>,
}

impl<'a> Default for Writer<'a> {
    fn default() -> Writer<'a> {
        return Writer {
            comma: 0,
            use_crlf: false,
            w: None,
        };
    }
}

/// Initializes `writer` to write to `w`; a zero comma becomes `','`.
pub fn writer_init<'a>(writer: &mut Writer<'a>, w: &'a mut dyn Stream) {
    match writer.comma {
        0x00 | 0x0a | 0x0d | 0xfffd => writer.comma = ',' as i32,
        _ => {}
    }
    writer.w = Some(w);
    return;
}

/// Writes `data` in one stream call, mirroring `io.write`.
fn stream_write(w: &mut dyn Stream, data: &[u8]) -> Option<IO_Error> {
    let res = w.write(data);
    match res {
        Ok(_) => return None,
        Err(e) => return Some(e),
    }
}

/// Writes one byte to the stream.
fn write_byte(w: &mut dyn Stream, c: u8) -> Option<IO_Error> {
    let buf = [c];
    return stream_write(w, &buf);
}

/// Writes a rune encoded as UTF-8 to the stream.
fn write_rune(w: &mut dyn Stream, r: i32) -> Option<IO_Error> {
    let mut enc = [0u8; 4];
    let n = encode_rune(r, &mut enc);
    return stream_write(w, &enc[..n]);
}

/// Reports whether a field must be quoted on output.
fn field_needs_quoting(comma: i32, field: &[u8]) -> bool {
    if field.is_empty() {
        return false;
    }
    if field == b"\\." {
        return true;
    }
    if comma < 0x80 {
        let comma_byte = comma as u8;
        let mut i = 0usize;
        while i < field.len() {
            let c = field[i];
            if c == b'\n' || c == b'\r' || c == b'"' || c == comma_byte {
                return true;
            }
            i += 1;
        }
    } else {
        if index_rune(field, comma) >= 0 {
            return true;
        }
        let mut i = 0usize;
        while i < field.len() {
            let c = field[i];
            if c == b'\n' || c == b'\r' || c == b'"' {
                return true;
            }
            i += 1;
        }
    }
    let (first, _) = decode_rune(field);
    return is_space_rune(first);
}

/// Finds the first byte of `field` that is one of `\n`, `\r`, or `"`.
fn index_char_set(field: &[u8]) -> i32 {
    let mut i = 0usize;
    while i < field.len() {
        let c = field[i];
        if c == b'\n' || c == b'\r' || c == b'"' {
            return i as i32;
        }
        i += 1;
    }
    return -1;
}

/// Reports whether `field` starts with `\n`.
fn has_prefix_lf(s: &[u8]) -> bool {
    if s.is_empty() {
        return false;
    }
    return s[0] == b'\n';
}

/// Writes a single CSV record with any necessary quoting.
pub fn write(writer: &mut Writer, record: &[Vec<u8>]) -> Option<IO_Error> {
    if !is_valid_delim(writer.comma) {
        return Some(IO_Error::No_Progress);
    }
    let comma = writer.comma;
    let use_crlf = writer.use_crlf;
    let stream = match writer.w.as_mut() {
        Some(s) => &mut **s,
        None => return Some(IO_Error::Unsupported),
    };
    let lone_empty = record.len() == 1 && record[0].is_empty();
    let mut field_idx = 0usize;
    while field_idx < record.len() {
        let field = &record[field_idx];
        if field_idx > 0 {
            let e = write_rune(stream, comma);
            if e.is_some() {
                return e;
            }
        }
        if !lone_empty && !field_needs_quoting(comma, field) {
            let e = stream_write(stream, field);
            if e.is_some() {
                return e;
            }
            field_idx += 1;
            continue;
        }
        let e = write_byte(stream, b'"');
        if e.is_some() {
            return e;
        }
        let mut pos = 0usize;
        while pos < field.len() {
            let i = index_char_set(&field[pos..]);
            let mut end = field.len() - pos;
            if i >= 0 {
                end = i as usize;
            }
            let e = stream_write(stream, &field[pos..pos + end]);
            if e.is_some() {
                return e;
            }
            pos += end;
            if pos < field.len() {
                let c = field[pos];
                if c == b'\r' {
                    if !use_crlf || !has_prefix_lf(&field[pos + 1..]) {
                        let e = write_byte(stream, b'\r');
                        if e.is_some() {
                            return e;
                        }
                    }
                } else if c == b'\n' {
                    if use_crlf {
                        let e = stream_write(stream, b"\r\n");
                        if e.is_some() {
                            return e;
                        }
                    } else {
                        let e = write_byte(stream, b'\n');
                        if e.is_some() {
                            return e;
                        }
                    }
                } else if c == b'"' {
                    let e = stream_write(stream, b"\"\"");
                    if e.is_some() {
                        return e;
                    }
                }
                pos += 1;
            }
        }
        let e = write_byte(stream, b'"');
        if e.is_some() {
            return e;
        }
        field_idx += 1;
    }
    if use_crlf {
        return stream_write(stream, b"\r\n");
    }
    return write_byte(stream, b'\n');
}

/// Writes multiple records, then flushes the underlying stream.
pub fn write_all(w: &mut Writer, records: &[Vec<Vec<u8>>]) -> Option<IO_Error> {
    let mut i = 0usize;
    while i < records.len() {
        let e = write(w, &records[i]);
        if e.is_some() {
            return e;
        }
        i += 1;
    }
    return writer_flush(w);
}

/// Flushes the underlying stream; an unsupported flush is treated as success.
pub fn writer_flush(w: &mut Writer) -> Option<IO_Error> {
    let stream = match w.w.as_mut() {
        Some(s) => &mut **s,
        None => return None,
    };
    let res = stream.flush();
    match res {
        Ok(()) => return None,
        Err(IO_Error::Unsupported) => return None,
        Err(e) => return Some(e),
    }
}

#[cfg(test)]
mod csv_test;
