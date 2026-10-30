// File helpers.
//
// Port of `utils/file.odin`. Port adaptations:
// - `os`/`core:os` file operations map onto `std::fs`/`std::io`; `os.Error`
//   becomes `std::io::Error`.
// - `read_json_file`/`write_json_file` rely on `core:encoding/json`; the
//   needed surface (a JSON value plus parse/marshal) is ported in-file below
//   (like the `jsonc` crate does), so the pretty vs compact marshal output is
//   identical to `core:encoding/json` (tab-indented pretty mode, empty
//   containers emitting "[\n\n]", 'f'-format floats with 16 fraction digits).
// - The aligned whole-file readers allocate via `std::alloc::Layout` to keep
//   honoring the alignment argument.

use std::fs;
use std::io::Read;

use crate::string::{is_ascii_control, string_collapse_spaces, truncate_string_bytes};

// Json_Read_File_Error describes an error that occurred while reading a JSON file.
#[derive(Debug)]
pub enum Json_Read_File_Error {
    os_Error(std::io::Error),
    json_Unmarshal_Error(json::Unmarshal_Error),
}

// Json_Write_File_Error describes an error that occurred while writing a JSON file.
#[derive(Debug)]
pub enum Json_Write_File_Error {
    os_Error(std::io::Error),
    json_Marshal_Error(json::Marshal_Error),
}

// read_json_file reads a JSON file at path and unmarshals it into ptr.
// Returns a Json_Read_File_Error on failure.
pub fn read_json_file(path: &str) -> Result<json::Value, Json_Read_File_Error> {
    // data := os.read_entire_file(path, allocator = allocator) or_return
    let data = fs::read(path).map_err(Json_Read_File_Error::os_Error)?;
    // (the deferred `delete(data)` is the Vec's Drop)
    // return json.unmarshal(data, ptr, spec, allocator = allocator)
    json::parse(&data).map_err(Json_Read_File_Error::json_Unmarshal_Error)
}

// write_json_file marshals v as pretty-printed JSON and writes it to the file
// at path. Returns a Json_Write_File_Error on failure.
//
// The Odin defaulted parameters:
// - `perm` is os.Permissions_Read_All | {.Write_User}, i.e. 0o644;
// - `truncate` is true.
pub fn write_json_file(
    path: &str,
    v: &json::Value,
    perm: u32,
    truncate: bool,
) -> Result<(), Json_Write_File_Error> {
    // opt := json.Marshal_Options { pretty = true }
    let opt = json::Marshal_Options {
        pretty: true,
        ..Default::default()
    };
    // flags := os.File_Flags{.Write, .Create}; if truncate { flags |= {.Trunc} }
    let mut flags = fs::OpenOptions::new();
    flags.write(true).create(true);
    if truncate {
        flags.truncate(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        flags.mode(perm);
    }
    // f := os.open(path, flags, perm) or_return
    let mut f = flags.open(path).map_err(Json_Write_File_Error::os_Error)?;
    // (the deferred `os.close(f)` is the File's Drop)
    // return json.marshal_to_writer(os.to_writer(f), v, &opt)
    json::marshal_to_writer(&mut f, v, &opt).map_err(Json_Write_File_Error::json_Marshal_Error)
}

// remove_filename_extension returns the filename without its file extension.
pub fn remove_filename_extension(filename: &str) -> &str {
    // strings.trim_suffix(filename, filepath.ext(filename))
    let ext = filepath_ext(filename);
    if filename.ends_with(ext) && !ext.is_empty() {
        &filename[..filename.len() - ext.len()]
    } else {
        filename
    }
}

// core:path/filepath.ext (core:os.ext): the suffix beginning at the final dot
// in the final slash-separated element of the path.
fn filepath_ext(path: &str) -> &str {
    let bytes = path.as_bytes();
    let mut i = bytes.len() as i64 - 1;
    while i >= 0 && bytes[i as usize] != b'/' {
        if bytes[i as usize] == b'.' {
            return &path[i as usize..];
        }
        i -= 1;
    }
    ""
}

// is_filename_windows_reserved reports whether the provided filename
// is a reserved name on Windows. Such a name is not allowed to be used
// as filename. The provided name must be a trimmed base name only (no path),
// no trailing spaces/dots.
//
// The check is case-insensitive for these names:
//   - CON, PRN, AUX, NUL
//   - COM1, COM2, COM3, COM4, COM5, COM6, COM7, COM8, COM9
//   - LPT1, LPT2, LPT3, LPT4, LPT5, LPT6, LPT7, LPT8, LPT9
pub fn is_filename_windows_reserved(name: &str) -> bool {
    // Match the filename as fast as possible. This is not pretty but fast.
    // It can be even faster though if we utilized SIMD and bit tricks.
    let b = name.as_bytes();
    match b.len() {
        3 => {
            match b[0] {
                b'c' | b'C' => {
                    // CON
                    return (b[1] == b'o' || b[1] == b'O') && (b[2] == b'n' || b[2] == b'N');
                }
                b'p' | b'P' => {
                    // PRN
                    return (b[1] == b'r' || b[1] == b'R') && (b[2] == b'n' || b[2] == b'N');
                }
                b'a' | b'A' => {
                    // AUX
                    return (b[1] == b'u' || b[1] == b'U') && (b[2] == b'x' || b[2] == b'X');
                }
                b'n' | b'N' => {
                    // NUL
                    return (b[1] == b'u' || b[1] == b'U') && (b[2] == b'l' || b[2] == b'L');
                }
                _ => {}
            }
            false
        }
        4 => {
            match b[0] {
                b'c' | b'C' => {
                    // COM1 .. COM9
                    return (b[1] == b'o' || b[1] == b'O')
                        && (b[2] == b'm' || b[2] == b'M')
                        && (b[3] >= b'1' && b[3] <= b'9');
                }
                b'l' | b'L' => {
                    // LPT1 .. LPT9
                    return (b[1] == b'p' || b[1] == b'P')
                        && (b[2] == b't' || b[2] == b'T')
                        && (b[3] >= b'1' && b[3] <= b'9');
                }
                _ => {}
            }
            false
        }
        _ => false,
    }
}

// is_illegal_windows_filename_char reports whether the provided
// character cannot be part of filename on Windows.
// The invalid characters are:
// '/', '\\', '<', '>', ':', '"', '|', '?', '*'.
pub fn is_illegal_windows_filename_char(c: char) -> bool {
    match c {
        '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*' => true,
        _ => false,
    }
}

// sanitize_string_to_filename converts s to filename with appended extension.
// The final name is at most 255 bytes. If the sanitied name is empty,
// "file" is returned. The extension must be a valid non-empty ASCII string
// that starts with dot.
pub fn sanitize_string_to_filename(s: &str, extension: &str) -> String {
    let mut b = String::with_capacity(s.len());

    for r in s.chars() {
        if is_ascii_control(r) {
            continue;
        } else if is_illegal_windows_filename_char(r) {
            b.push(' ');
        } else {
            b.push(r);
        }
    }

    let collapsed = string_collapse_spaces(&b);

    let collapsed = truncate_string_bytes(&collapsed, 255 - extension.len() as i64);

    let collapsed_owned = if collapsed == "" {
        String::from("file")
    } else {
        collapsed.to_string()
    };

    // strings.concatenate(components, allocator = allocator)
    format!("{}{}", collapsed_owned, extension)
}

// Writes the file only if its on-disk content differs from data,
// preserving its modification time otherwise and avoiding wearing
// out the disk.
// The Odin `err: os.Error` result maps onto `Option<std::io::Error>`.
pub fn write_entire_file_if_content_differs(
    filename: &str,
    data: &[u8],
) -> (bool, Option<std::io::Error>) {
    // If cannot get the file metadata,
    // for example it doesn't exist, then write.
    let info = match fs::metadata(filename) {
        Ok(info) => info,
        Err(_) => return (true, write_entire_file(filename, data)),
    };
    // (the deferred `os.file_info_delete` is Rust's Drop)

    // Fast path for different file sizes. The file content
    // is definitely different if the size differs.
    if info.len() != data.len() as u64 {
        return (true, write_entire_file(filename, data));
    }

    // If the size is the same, ensure it's the same contents.
    // If there's any read errors or the content is different,
    // then force write.
    let existing = match fs::read(filename) {
        Ok(existing) => existing,
        Err(_) => return (true, write_entire_file(filename, data)),
    };
    // (the deferred `delete(existing)` is the Vec's Drop)
    if existing != data {
        return (true, write_entire_file(filename, data));
    }

    // All difference tests passed, the content is
    // the same - no write needed.
    (false, None)
}

// core:os.write_entire_file: writes the data to the file, truncating it.
fn write_entire_file(filename: &str, data: &[u8]) -> Option<std::io::Error> {
    fs::write(filename, data).err()
}

// The Odin `read_entire_file_aligned :: proc{read_entire_file_from_path_aligned,
// read_entire_file_from_file_aligned}` overload has no Rust equivalent; both
// variants are provided as separate functions.

// read_entire_file_from_path_aligned does the same as os.read_entire_file_from_path
// but accepts an optional alignment.
pub fn read_entire_file_from_path_aligned(
    name: &str,
    alignment: usize,
) -> Result<Aligned_ByteBuffer, std::io::Error> {
    // f := os.open(name) or_return
    let mut f = fs::File::open(name)?;
    read_entire_file_from_file_aligned(&mut f, alignment)
}

// read_entire_file_from_file_aligned does the same as os.read_entire_file_from_file
// but accepts an optional alignment.
pub fn read_entire_file_from_file_aligned(
    f: &mut fs::File,
    alignment: usize,
) -> Result<Aligned_ByteBuffer, std::io::Error> {
    // size: int; has_size := false
    let mut has_size = false;
    let mut size: usize = 0;
    if let Ok(meta) = f.metadata() {
        let size64 = meta.len();
        if size64 <= usize::MAX as u64 {
            has_size = true;
            size = size64 as usize;
        }
    }

    if has_size && size > 0 {
        let mut data = Aligned_ByteBuffer::with_capacity(size, alignment)?;
        let mut total: usize = 0;
        while total < data.capacity() {
            let n = match f.read(&mut data.buffer_mut()[total..]) {
                Ok(n) => n,
                Err(e) => {
                    // Odin: on a read error the partial data is returned
                    // alongside the error; the port surfaces the error.
                    return Err(e);
                }
            };
            total += n;
            if n == 0 {
                // err == .EOF: err = nil
                break;
            }
        }
        data.resize(total);
        Ok(data)
    } else {
        // buffer: [1024]byte
        //
        // Workaround to allocate an aligned dynamic array.
        let mut out_buffer = Aligned_ByteBuffer::with_capacity(1024, alignment)?;

        loop {
            // The Odin loop appends each read chunk into the allocator-backed
            // dynamic array, growing it as needed; the aligned block grows too.
            if out_buffer.capacity() - out_buffer.len() < 1024 {
                out_buffer.grow(1024)?;
            }
            let len = out_buffer.len();
            let n = f.read(&mut out_buffer.buffer_mut()[len..])?;
            out_buffer.resize(len + n);
            if n == 0 {
                // err == .EOF || err == .Broken_Pipe: err = nil
                break;
            }
        }

        Ok(out_buffer)
    }
}

// Aligned_ByteBuffer is the Rust stand-in for the aligned []byte allocations
// the two readers above produce: a heap block allocated with the requested
// alignment, freed on Drop.
pub struct Aligned_ByteBuffer {
    ptr: std::ptr::NonNull<u8>,
    len: usize,
    cap: usize,
    layout: std::alloc::Layout,
}

impl Aligned_ByteBuffer {
    fn layout(cap: usize, alignment: usize) -> Result<std::alloc::Layout, std::io::Error> {
        // Odin's make_aligned treats an alignment of 0 (or below the type
        // alignment) as the default.
        let alignment = if alignment == 0 { 1 } else { alignment };
        std::alloc::Layout::from_size_align(cap.max(0), alignment)
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "bad layout"))
    }

    // with_capacity allocates an uninitialized aligned block of `cap` bytes.
    pub fn with_capacity(cap: usize, alignment: usize) -> Result<Self, std::io::Error> {
        let layout = Self::layout(cap, alignment)?;
        if cap == 0 {
            return Ok(Aligned_ByteBuffer {
                ptr: std::ptr::NonNull::dangling(),
                len: 0,
                cap: 0,
                layout: std::alloc::Layout::from_size_align(0, 1).unwrap(),
            });
        }
        // Safety: layout has non-zero size.
        let ptr = unsafe { std::alloc::alloc(layout) };
        let ptr = match std::ptr::NonNull::new(ptr) {
            Some(p) => p,
            None => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::OutOfMemory,
                    "aligned allocation failed",
                ))
            }
        };
        Ok(Aligned_ByteBuffer {
            ptr,
            len: 0,
            cap,
            layout,
        })
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    pub fn resize(&mut self, len: usize) {
        self.len = len.min(self.cap);
    }

    pub fn buffer(&self) -> &[u8] {
        if self.cap == 0 {
            return &[];
        }
        // Safety: ptr is a valid allocation of `cap` bytes.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.cap) }
    }

    pub fn buffer_mut(&mut self) -> &mut [u8] {
        if self.cap == 0 {
            return &mut [];
        }
        // Safety: ptr is a valid allocation of `cap` bytes.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.cap) }
    }

    // grow extends the block by `extra` bytes, preserving the contents and the
    // alignment (the allocator-backed growth of the Odin dynamic array).
    fn grow(&mut self, extra: usize) -> Result<(), std::io::Error> {
        let new_cap = self.cap + extra;
        let new_layout = Self::layout(new_cap, self.layout.align())?;
        // Safety: new_layout has non-zero size; self.cap may be zero (dangling ptr).
        let new_ptr = if self.cap == 0 {
            unsafe { std::alloc::alloc(new_layout) }
        } else {
            // Safety: old block was allocated with `self.layout`, new size
            // covers `self.len` bytes.
            unsafe { std::alloc::realloc(self.ptr.as_ptr(), self.layout, new_layout.size()) }
        };
        let new_ptr = match std::ptr::NonNull::new(new_ptr) {
            Some(p) => p,
            None => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::OutOfMemory,
                    "aligned allocation failed",
                ))
            }
        };
        self.ptr = new_ptr;
        self.cap = new_cap;
        self.layout = new_layout;
        Ok(())
    }

    // into_vec copies the contents into a standard byte vector.
    pub fn into_vec(self) -> Vec<u8> {
        self.buffer()[..self.len].to_vec()
    }
}

impl Drop for Aligned_ByteBuffer {
    fn drop(&mut self) {
        if self.cap != 0 {
            // Safety: block was allocated with `self.layout`.
            unsafe { std::alloc::dealloc(self.ptr.as_ptr(), self.layout) }
        }
    }
}

impl std::ops::Deref for Aligned_ByteBuffer {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.buffer()[..self.len]
    }
}

impl std::ops::DerefMut for Aligned_ByteBuffer {
    fn deref_mut(&mut self) -> &mut [u8] {
        let len = self.len;
        &mut self.buffer_mut()[..len]
    }
}

// The minimal JSON layer used by read_json_file/write_json_file, mirroring the
// parts of core:encoding/json the Odin source calls (Value, parse, marshal
// with the pretty/compact output; DEFAULT_SPECIFICATION is JSON5 there, the
// ported parser accepts standard JSON).
pub mod json {
    use std::io::Write;

    /// Value is the core:encoding/json.Value mirror:
    /// Null :: distinct rawptr, Integer :: i64, Float :: f64, Boolean :: bool,
    /// String :: string, Array :: distinct [dynamic]Value, Object :: distinct
    /// map[string]Value. The Object is a pair list to preserve file order
    /// (Odin's map iteration order is unspecified); duplicate keys replace the
    /// earlier entry like the Odin map would.
    #[derive(Clone, Debug, PartialEq)]
    pub enum Value {
        Null,
        Integer(i64),
        Float(f64),
        Boolean(bool),
        String(String),
        Array(Vec<Value>),
        Object(Vec<(String, Value)>),
    }

    /// Marshal_Options mirrors the marshal options the ported paths touch.
    #[derive(Clone, Copy, Debug)]
    pub struct Marshal_Options {
        pub pretty: bool,
        // Use spaces for indentation instead of tabs
        pub use_spaces: bool,
        // Given use_spaces true, use this many spaces per indent level. 0 means 4 spaces.
        pub spaces: usize,
    }

    impl Default for Marshal_Options {
        fn default() -> Self {
            Marshal_Options {
                pretty: false,
                use_spaces: false,
                spaces: 0,
            }
        }
    }

    /// Unmarshal_Error mirrors json.Unmarshal_Error for the value layer.
    #[derive(Clone, Debug, PartialEq)]
    pub enum Unmarshal_Error {
        Invalid_Syntax(String),
        Unexpected_EOF(String),
    }

    /// Marshal_Error mirrors json.Marshal_Error for the value layer (every
    /// Value is marshallable, so this is produced only defensively).
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Marshal_Error {
        Unsupported_Type,
    }

    /// parse parses data into a Value (standard JSON).
    pub fn parse(data: &[u8]) -> Result<Value, Unmarshal_Error> {
        let mut p = Parser { data, pos: 0 };
        p.skip_whitespace();
        let v = p.parse_value()?;
        p.skip_whitespace();
        if p.pos < p.data.len() {
            return Err(Unmarshal_Error::Invalid_Syntax(format!(
                "trailing data at byte {}",
                p.pos
            )));
        }
        Ok(v)
    }

    struct Parser<'a> {
        data: &'a [u8],
        pos: usize,
    }

    impl<'a> Parser<'a> {
        fn peek(&self) -> Option<u8> {
            self.data.get(self.pos).copied()
        }

        fn skip_whitespace(&mut self) {
            while let Some(c) = self.peek() {
                match c {
                    b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                    _ => break,
                }
            }
        }

        fn expect(&mut self, c: u8) -> Result<(), Unmarshal_Error> {
            if self.peek() == Some(c) {
                self.pos += 1;
                Ok(())
            } else {
                Err(Unmarshal_Error::Invalid_Syntax(format!(
                    "expected '{}' at byte {}",
                    c as char, self.pos
                )))
            }
        }

        fn parse_value(&mut self) -> Result<Value, Unmarshal_Error> {
            match self.peek() {
                None => Err(Unmarshal_Error::Unexpected_EOF("value".to_string())),
                Some(b'{') => self.parse_object(),
                Some(b'[') => self.parse_array(),
                Some(b'"') => Ok(Value::String(self.parse_string()?)),
                Some(b't') => self.parse_literal("true", Value::Boolean(true)),
                Some(b'f') => self.parse_literal("false", Value::Boolean(false)),
                Some(b'n') => self.parse_literal("null", Value::Null),
                Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_number(),
                Some(_) => Err(Unmarshal_Error::Invalid_Syntax(format!(
                    "unexpected byte {} at {}",
                    self.peek().unwrap(),
                    self.pos
                ))),
            }
        }

        fn parse_literal(&mut self, lit: &str, v: Value) -> Result<Value, Unmarshal_Error> {
            if self.data.len() - self.pos >= lit.len()
                && &self.data[self.pos..self.pos + lit.len()] == lit.as_bytes()
            {
                self.pos += lit.len();
                Ok(v)
            } else {
                Err(Unmarshal_Error::Invalid_Syntax(format!(
                    "invalid literal at byte {}",
                    self.pos
                )))
            }
        }

        fn parse_object(&mut self) -> Result<Value, Unmarshal_Error> {
            self.expect(b'{')?;
            let mut out: Vec<(String, Value)> = Vec::new();
            self.skip_whitespace();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return Ok(Value::Object(out));
            }
            loop {
                self.skip_whitespace();
                let key = self.parse_string()?;
                self.skip_whitespace();
                self.expect(b':')?;
                self.skip_whitespace();
                let value = self.parse_value()?;
                // map[string]Value semantics: the last key wins.
                if let Some(entry) = out.iter_mut().find(|(k, _)| *k == key) {
                    entry.1 = value;
                } else {
                    out.push((key, value));
                }
                self.skip_whitespace();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b'}') => {
                        self.pos += 1;
                        return Ok(Value::Object(out));
                    }
                    _ => {
                        return Err(Unmarshal_Error::Invalid_Syntax(format!(
                            "expected ',' or '}}' at byte {}",
                            self.pos
                        )))
                    }
                }
            }
        }

        fn parse_array(&mut self) -> Result<Value, Unmarshal_Error> {
            self.expect(b'[')?;
            let mut out: Vec<Value> = Vec::new();
            self.skip_whitespace();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(Value::Array(out));
            }
            loop {
                self.skip_whitespace();
                let value = self.parse_value()?;
                out.push(value);
                self.skip_whitespace();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b']') => {
                        self.pos += 1;
                        return Ok(Value::Array(out));
                    }
                    _ => {
                        return Err(Unmarshal_Error::Invalid_Syntax(format!(
                            "expected ',' or ']' at byte {}",
                            self.pos
                        )))
                    }
                }
            }
        }

        fn parse_string(&mut self) -> Result<String, Unmarshal_Error> {
            self.expect(b'"')?;
            let mut out = String::new();
            loop {
                let c = match self.peek() {
                    None => return Err(Unmarshal_Error::Unexpected_EOF("string".to_string())),
                    Some(c) => c,
                };
                self.pos += 1;
                match c {
                    b'"' => return Ok(out),
                    b'\\' => {
                        let esc = match self.peek() {
                            None => {
                                return Err(Unmarshal_Error::Unexpected_EOF("escape".to_string()))
                            }
                            Some(e) => e,
                        };
                        self.pos += 1;
                        match esc {
                            b'"' => out.push('"'),
                            b'\\' => out.push('\\'),
                            b'/' => out.push('/'),
                            b'b' => out.push('\u{0008}'),
                            b'f' => out.push('\u{000C}'),
                            b'n' => out.push('\n'),
                            b'r' => out.push('\r'),
                            b't' => out.push('\t'),
                            b'u' => {
                                let hi = self.parse_hex4()?;
                                let r = if (0xD800..=0xDBFF).contains(&hi) {
                                    // High surrogate: expect the low surrogate.
                                    if self.pos + 2 <= self.data.len()
                                        && self.data[self.pos] == b'\\'
                                        && self.data[self.pos + 1] == b'u'
                                    {
                                        self.pos += 2;
                                        let lo = self.parse_hex4()?;
                                        if !(0xDC00..=0xDFFF).contains(&lo) {
                                            return Err(Unmarshal_Error::Invalid_Syntax(
                                                "invalid low surrogate".to_string(),
                                            ));
                                        }
                                        0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                                    } else {
                                        return Err(Unmarshal_Error::Invalid_Syntax(
                                            "unpaired surrogate".to_string(),
                                        ));
                                    }
                                } else if (0xDC00..=0xDFFF).contains(&hi) {
                                    return Err(Unmarshal_Error::Invalid_Syntax(
                                        "unpaired low surrogate".to_string(),
                                    ));
                                } else {
                                    hi
                                };
                                match char::from_u32(r as u32) {
                                    Some(ch) => out.push(ch),
                                    None => {
                                        return Err(Unmarshal_Error::Invalid_Syntax(
                                            "invalid unicode escape".to_string(),
                                        ))
                                    }
                                }
                            }
                            _ => {
                                return Err(Unmarshal_Error::Invalid_Syntax(format!(
                                    "invalid escape byte {}",
                                    esc
                                )))
                            }
                        }
                    }
                    c if c < 0x20 => {
                        return Err(Unmarshal_Error::Invalid_Syntax(format!(
                            "unescaped control byte {} in string",
                            c
                        )))
                    }
                    _ => {
                        // Copy the full UTF-8 sequence: `data` is a valid byte
                        // stream by construction here, so advance to the next
                        // char boundary.
                        let start = self.pos - 1;
                        let width = utf8_seq_width(c);
                        if start + width > self.data.len() {
                            return Err(Unmarshal_Error::Invalid_Syntax(
                                "truncated UTF-8 sequence".to_string(),
                            ));
                        }
                        match std::str::from_utf8(&self.data[start..start + width]) {
                            Ok(s) => out.push_str(s),
                            Err(_) => {
                                return Err(Unmarshal_Error::Invalid_Syntax(
                                    "invalid UTF-8 in string".to_string(),
                                ))
                            }
                        }
                        self.pos = start + width;
                    }
                }
            }
        }

        fn parse_hex4(&mut self) -> Result<u32, Unmarshal_Error> {
            if self.pos + 4 > self.data.len() {
                return Err(Unmarshal_Error::Unexpected_EOF(
                    "unicode escape".to_string(),
                ));
            }
            let mut v: u32 = 0;
            for i in 0..4 {
                let c = self.data[self.pos + i];
                let d = match c {
                    b'0'..=b'9' => (c - b'0') as u32,
                    b'a'..=b'f' => (c - b'a' + 10) as u32,
                    b'A'..=b'F' => (c - b'A' + 10) as u32,
                    _ => {
                        return Err(Unmarshal_Error::Invalid_Syntax(format!(
                            "invalid hex digit at byte {}",
                            self.pos + i
                        )))
                    }
                };
                v = v * 16 + d;
            }
            self.pos += 4;
            Ok(v)
        }

        fn parse_number(&mut self) -> Result<Value, Unmarshal_Error> {
            let start = self.pos;
            if self.peek() == Some(b'-') {
                self.pos += 1;
            }
            // integer part
            if self.peek() == Some(b'0') {
                self.pos += 1;
            } else if matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                    self.pos += 1;
                }
            } else {
                return Err(Unmarshal_Error::Invalid_Syntax(format!(
                    "invalid number at byte {}",
                    start
                )));
            }
            // fraction
            if self.peek() == Some(b'.') {
                self.pos += 1;
                if !matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                    return Err(Unmarshal_Error::Invalid_Syntax(format!(
                        "invalid number fraction at byte {}",
                        self.pos
                    )));
                }
                while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                    self.pos += 1;
                }
            }
            // exponent
            if matches!(self.peek(), Some(b'e') | Some(b'E')) {
                self.pos += 1;
                if matches!(self.peek(), Some(b'+') | Some(b'-')) {
                    self.pos += 1;
                }
                if !matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                    return Err(Unmarshal_Error::Invalid_Syntax(format!(
                        "invalid number exponent at byte {}",
                        self.pos
                    )));
                }
                while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                    self.pos += 1;
                }
            }

            let text = std::str::from_utf8(&self.data[start..self.pos])
                .map_err(|_| Unmarshal_Error::Invalid_Syntax("invalid number".to_string()))?;
            if text.contains('.') || text.contains('e') || text.contains('E') {
                // core:strconv.parse_f64 (decimal only)
                let f = text
                    .parse::<f64>()
                    .map_err(|_| Unmarshal_Error::Invalid_Syntax("invalid number".to_string()))?;
                Ok(Value::Float(f))
            } else {
                // core:strconv.parse_i64; overflow produces the wrapping value,
                // mirroring Odin's unchecked integer arithmetic.
                Ok(Value::Integer(wrapping_parse_i64(text)))
            }
        }
    }

    fn utf8_seq_width(first: u8) -> usize {
        if first < 0x80 {
            1
        } else if first >> 5 == 0b110 {
            2
        } else if first >> 4 == 0b1110 {
            3
        } else {
            4
        }
    }

    // strconv_parse_i64 with wrapping overflow (like jsonc's port of
    // strconv.parse_i64, whose ok=false result maps onto 0).
    fn wrapping_parse_i64(s: &str) -> i64 {
        let mut value: i64 = 0;
        let bytes = s.as_bytes();
        let mut idx = 0;
        if bytes.first() == Some(&b'-') || bytes.first() == Some(&b'+') {
            idx = 1;
        }
        for &c in &bytes[idx..] {
            if c == b'_' {
                continue;
            }
            if !c.is_ascii_digit() {
                break;
            }
            value = value.wrapping_mul(10).wrapping_add((c - b'0') as i64);
        }
        if s.starts_with('-') {
            value = -value;
        }
        value
    }

    /// marshal serializes the value to a byte vector.
    pub fn marshal(v: &Value, opt: &Marshal_Options) -> Result<Vec<u8>, Marshal_Error> {
        let mut out: Vec<u8> = Vec::new();
        marshal_to_writer(&mut out, v, opt)?;
        Ok(out)
    }

    /// marshal_to_writer marshals the value to w according to opt, mirroring
    /// core:encoding/json's marshal output. Pretty mode inserts a newline and
    /// tab indentation after '{'/''[' starts and before the closing brace;
    /// empty containers therefore emit "[\n\n]"; keys are followed by ": " in
    /// pretty mode and ":" in compact mode.
    pub fn marshal_to_writer<W: Write>(
        w: &mut W,
        v: &Value,
        opt: &Marshal_Options,
    ) -> Result<(), Marshal_Error> {
        let mut m = Marshaler {
            w,
            opt,
            indentation: 0,
        };
        m.marshal_value(v)
    }

    struct Marshaler<'a, W: Write> {
        w: &'a mut W,
        opt: &'a Marshal_Options,
        indentation: usize,
    }

    impl<'a, W: Write> Marshaler<'a, W> {
        fn write_string(&mut self, s: &str) -> Result<(), Marshal_Error> {
            self.w.write_all(s.as_bytes()).map_err(io_err)?;
            Ok(())
        }

        fn write_byte(&mut self, b: u8) -> Result<(), Marshal_Error> {
            self.w.write_all(&[b]).map_err(io_err)?;
            Ok(())
        }

        // opt_write_start: insert start byte and increase indentation on pretty
        fn opt_write_start(&mut self, c: u8) -> Result<(), Marshal_Error> {
            self.write_byte(c)?;
            self.indentation += 1;
            if self.opt.pretty {
                self.write_byte(b'\n')?;
            }
            Ok(())
        }

        // opt_write_iteration: insert comma separation and write indentations
        fn opt_write_iteration(&mut self, first_iteration: bool) -> Result<(), Marshal_Error> {
            if !first_iteration {
                self.write_byte(b',')?;
                if self.opt.pretty {
                    self.write_byte(b'\n')?;
                }
            }
            self.opt_write_indentation()?;
            Ok(())
        }

        // opt_write_end: decrease indent, write spacing and insert end byte
        fn opt_write_end(&mut self, c: u8) -> Result<(), Marshal_Error> {
            self.indentation -= 1;

            if self.opt.pretty {
                self.write_byte(b'\n')?;
                self.opt_write_indentation()?;
            }

            self.write_byte(c)?;
            Ok(())
        }

        // opt_write_indentation: writes current indentation level based on options
        fn opt_write_indentation(&mut self) -> Result<(), Marshal_Error> {
            if !self.opt.pretty {
                return Ok(());
            }

            if self.opt.use_spaces {
                let spaces = if self.opt.spaces == 0 {
                    4
                } else {
                    self.opt.spaces
                };
                for _ in 0..self.indentation * spaces {
                    self.write_byte(b' ')?;
                }
            } else {
                for _ in 0..self.indentation {
                    self.write_byte(b'\t')?;
                }
            }

            Ok(())
        }

        // opt_write_key: write key as quoted string
        fn opt_write_key(&mut self, name: &str) -> Result<(), Marshal_Error> {
            write_quoted_string(self.w, name).map_err(io_err)?;
            if self.opt.pretty {
                self.write_string(": ")?;
            } else {
                self.write_string(":")?;
            }
            Ok(())
        }

        fn marshal_value(&mut self, v: &Value) -> Result<(), Marshal_Error> {
            match v {
                Value::Null => self.write_string("null"),
                Value::Boolean(b) => self.write_string(if *b { "true" } else { "false" }),
                Value::Integer(i) => self.write_string(&i.to_string()),
                Value::Float(f) => self.write_string(&fmt_float(*f)),
                Value::String(s) => {
                    write_quoted_string(self.w, s).map_err(io_err)?;
                    Ok(())
                }
                Value::Array(items) => {
                    self.opt_write_start(b'[')?;
                    for (i, item) in items.iter().enumerate() {
                        self.opt_write_iteration(i == 0)?;
                        self.marshal_value(item)?;
                    }
                    self.opt_write_end(b']')
                }
                Value::Object(fields) => {
                    self.opt_write_start(b'{')?;
                    for (i, (name, value)) in fields.iter().enumerate() {
                        self.opt_write_iteration(i == 0)?;
                        self.opt_write_key(name)?;
                        self.marshal_value(value)?;
                    }
                    self.opt_write_end(b'}')
                }
            }
        }
    }

    fn io_err(_: std::io::Error) -> Marshal_Error {
        Marshal_Error::Unsupported_Type
    }

    // io.write_f64: the 'f' format with 16 fraction digits, no exponent;
    // NaN and the infinities print as "NaN"/"Inf"/"-Inf" like io.write_f64.
    fn fmt_float(v: f64) -> String {
        if v.is_nan() {
            return "NaN".to_string();
        }
        if v.is_infinite() {
            return if v > 0.0 { "Inf" } else { "-Inf" }.to_string();
        }
        format!("{:.16}", v)
    }

    // core:io.write_quoted_string(str, '"', for_json = true): escapes the
    // quote and backslash, keeps printable ASCII and the printable Latin-1
    // range raw, emits \b\f\n\r\t and \u00xx for control bytes, and \uXXXX
    // (with surrogate pairs for astral runes) for everything else.
    fn write_quoted_string(w: &mut impl Write, s: &str) -> std::io::Result<()> {
        w.write_all(b"\"")?;
        for r in s.chars() {
            write_escaped_rune(w, r, b'"', false, true)?;
        }
        w.write_all(b"\"")
    }

    fn is_printable(r: char) -> bool {
        if (r as u32) <= 0xff {
            match r as u32 {
                0x20..=0x7e => return true,
                0xa1..=0xff => {
                    return r != '\u{ad}'; // ¡ through ÿ except for the soft hyphen
                }
                _ => {}
            }
        }

        false
    }

    fn write_escaped_rune(
        w: &mut impl Write,
        r: char,
        quote: u8,
        html_safe: bool,
        for_json: bool,
    ) -> std::io::Result<()> {
        // html_safe is core:io's option; the JSON marshal path passes false.
        let _ = html_safe;

        const DIGITS_LOWER: &[u8; 16] = b"0123456789abcdef";

        if r == (quote as char) || r == '\\' {
            w.write_all(&[b'\\', r as u8])?;
            return Ok(());
        } else if is_printable(r) {
            let mut buf = [0u8; 4];
            w.write_all(r.encode_utf8(&mut buf).as_bytes())?;
            return Ok(());
        }
        if (r as u32) < 32 && for_json {
            match r {
                '\u{0008}' => w.write_all(b"\\b")?,
                '\u{000C}' => w.write_all(b"\\f")?,
                '\n' => w.write_all(b"\\n")?,
                '\r' => w.write_all(b"\\r")?,
                '\t' => w.write_all(b"\\t")?,
                _ => w.write_all(&[
                    b'\\',
                    b'u',
                    b'0',
                    b'0',
                    DIGITS_LOWER[(((r as u32) >> 4) & 0xf) as usize],
                    DIGITS_LOWER[((r as u32) & 0xf) as usize],
                ])?,
            }
            return Ok(());
        }
        // c < ' ' is covered by the control path above; c > utf8.MAX_RUNE
        // cannot happen for a Rust char.
        if (r as u32) < 0x10000 {
            let c = r as u32;
            w.write_all(b"\\u")?;
            let mut s: i32 = 12;
            while s >= 0 {
                let d = (c >> s) as u8 & 0xf;
                w.write_all(&[DIGITS_LOWER[d as usize]])?;
                s -= 4;
            }
            Ok(())
        } else {
            // for_json: UTF-16 surrogate pairs
            let mut buf = [0u16; 2];
            let len = r.encode_utf16(&mut buf).len(); // subslice-filled variant
            for &bc in &buf[..len] {
                w.write_all(b"\\u")?;
                let mut s: i32 = 12;
                while s >= 0 {
                    let d = ((bc >> s) & 0xf) as u8;
                    w.write_all(&[DIGITS_LOWER[d as usize]])?;
                    s -= 4;
                }
            }
            Ok(())
        }
    }
}
