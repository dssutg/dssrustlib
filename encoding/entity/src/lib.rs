//! # entity
//! - SGML/XML/HTML named entities - decimal character references, `&#<decimal>;` - hexadecimal character references, `&#x<hexadecimal>;` - `&<entity name>;` lookup through the generated `unicode.xml` tables - URL percent encoding and decoding, `%hex`
//! References:
//! - W3C XML entities: <https://www.w3.org/2003/entities/2007xml/unicode.xml> - Percent encoding: RFC 3986 section 2.1
//! The named entity tables are generated from the W3C `unicode.xml` dataset; see [`generated`](generated.rs) for the attribution and license notice.
//! Because the decoder validates UTF-8 and the percent/escape helpers must preserve arbitrary bytes, this crate takes `&[u8]` and returns owned `Vec<u8>` buffers. `Percent_Error` remains as an alias of [`Error`] for the remaining invalid-encoding error. The result is still written into and returned from the caller's buffer.
#![allow(non_camel_case_types, non_upper_case_globals)]
// ORTHODOX-RUST requires explicit trailing returns; standard clippy prefers the opposite, so that style lint is silenced here.
#![allow(clippy::needless_return)]

mod generated;
mod utf8;

pub use generated::named_xml_entity_to_rune;
pub use generated::XML_NAME_TO_RUNE_MAX_LENGTH;
pub use generated::XML_NAME_TO_RUNE_MIN_LENGTH;

use generated::is_html5_legacy_entity_name;
use generated::is_non_html5_entity_name;
use generated::HTML5_LEGACY_NAME_MAX_LENGTH;

/// The maximum Unicode code point, `U+10FFFF`.
pub const MAX_RUNE_CODEPOINT: i32 = 0x10FFFF;

/// The CDATA opening delimiter.
pub const CDATA_START: &[u8] = b"<![CDATA[";

/// The CDATA closing delimiter.
pub const CDATA_END: &[u8] = b"]]>";

/// The comment opening delimiter.
pub const COMMENT_START: &[u8] = b"<!--";

/// The comment closing delimiter.
pub const COMMENT_END: &[u8] = b"-->";

/// Appends a UTF-8 encoded rune to a byte buffer and returns the number of bytes written.
pub fn write_rune(buf: &mut Vec<u8>, r: i32) -> usize {
    if r < utf8::RUNE_SELF {
        buf.push(r as u8);
        return 1;
    }
    let encoded = utf8::encode_rune(r);
    let bytes = encoded.0;
    let n = encoded.1;
    buf.extend_from_slice(&bytes[..n]);
    return n;
}

/// Appends bytes to a byte buffer and returns the number of bytes written.
pub fn write_string(buf: &mut Vec<u8>, s: &[u8]) -> usize {
    buf.extend_from_slice(s);
    return s.len();
}

/// The error kind returned by the entity decoder and related routines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None = 0,
    ///
    Tokenizer_Is_Nil,
    /// A NUL byte appeared in input.
    Illegal_NUL_Character,
    /// The input contained malformed UTF-8.
    Illegal_UTF_Encoding,
    /// A CDATA section was not closed by `]]>`.
    CDATA_Not_Terminated,
    /// A comment was not closed by `-->`.
    Comment_Not_Terminated,
    /// A character reference or percent escape was malformed.
    Invalid_Entity_Encoding,
    /// A named entity was not known.
    Unknown_Entity,
    /// The output would not fit in the caller's in-place buffer.
    Buffer_Too_Small,
}

/// The error kind returned by percent decoding.
pub type Percent_Error = Error;

/// Options controlling how [`decode_xml`] handles markup and whitespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XML_Decode_Option {
    /// Keep comments in the output.
    Keep_Comments,
    /// Turn each literal tab, LF and CR into a space, as XML does for CDATA attribute values (section 3.3.3).
    Normalize_Attribute,
    /// Like [`XML_Decode_Option::Normalize_Attribute`], then collapse runs of spaces and trim, as XML does for other attribute types.
    Collapse_Whitespace,
    /// Also decode the HTML, MathML and ISO 8879 names from `unicode.xml`.
    HTML_Entities,
    /// Keep unknown names as they are instead of returning [`Error::Unknown_Entity`].
    Keep_Unknown_Entities,
}

/// A bit set of [`XML_Decode_Option`] values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct XML_Decode_Options(u8);

impl XML_Decode_Options {
    ///
    pub const NONE: XML_Decode_Options = XML_Decode_Options(0);
    /// Keep comments.
    pub const KEEP_COMMENTS: XML_Decode_Options =
        XML_Decode_Options(1 << XML_Decode_Option::Keep_Comments as u8);
    /// Normalize literal attribute whitespace.
    pub const NORMALIZE_ATTRIBUTE: XML_Decode_Options =
        XML_Decode_Options(1 << XML_Decode_Option::Normalize_Attribute as u8);
    /// Collapse and trim attribute whitespace.
    pub const COLLAPSE_WHITESPACE: XML_Decode_Options =
        XML_Decode_Options(1 << XML_Decode_Option::Collapse_Whitespace as u8);
    /// Decode HTML/MathML/ISO names.
    pub const HTML_ENTITIES: XML_Decode_Options =
        XML_Decode_Options(1 << XML_Decode_Option::HTML_Entities as u8);
    /// Keep unknown named entities verbatim.
    pub const KEEP_UNKNOWN_ENTITIES: XML_Decode_Options =
        XML_Decode_Options(1 << XML_Decode_Option::Keep_Unknown_Entities as u8);

    /// Reports whether this option set contains `option`.
    pub fn contains(&self, option: XML_Decode_Option) -> bool {
        return (self.0 & (1 << option as u8)) != 0;
    }

    /// Reports whether this option set contains `option` (alias of [`XML_Decode_Options::contains`]).
    pub fn has(&self, option: XML_Decode_Option) -> bool {
        return self.contains(option);
    }

    /// Returns a copy of this option set with `option` added.
    pub fn with(&self, option: XML_Decode_Option) -> XML_Decode_Options {
        let mut result: XML_Decode_Options = *self;
        result.0 |= 1 << option as u8;
        return result;
    }

    /// Adds `option` to this option set in place.
    pub fn add(&mut self, option: XML_Decode_Option) {
        self.0 |= 1 << option as u8;
        return;
    }

    /// Builds an option set from a list of individual options.
    pub fn from_options(options: &[XML_Decode_Option]) -> XML_Decode_Options {
        let mut result: XML_Decode_Options = XML_Decode_Options::NONE;
        let mut i: usize = 0;
        while i < options.len() {
            result.add(options[i]);
            i += 1;
        }
        return result;
    }
}

///
pub struct Tokenizer<'a> {
    /// The current decoded rune, or `-1` at end of input.
    pub r: i32,
    /// The byte width of the current rune.
    pub w: usize,
    /// The source bytes.
    pub src: &'a [u8],
    /// The byte offset of the current rune.
    pub offset: usize,
    /// The byte offset just past the current rune, or the next read position.
    pub read_offset: usize,
}

/// Advances the tokenizer to the next rune.
/// Returns [`Error::Illegal_NUL_Character`] on a NUL byte and [`Error::Illegal_UTF_Encoding`] on malformed UTF-8. At end of input `r` becomes `-1` and the offset becomes the source length.
pub fn advance(t: &mut Tokenizer<'_>) -> Error {
    // The Tokenizer_Is_Nil variant is retained in the public Error enum.
    if t.read_offset < t.src.len() {
        t.offset = t.read_offset;
        t.r = t.src[t.read_offset] as i32;
        t.w = 1;
        if t.r == 0 {
            return Error::Illegal_NUL_Character;
        }
        if t.r >= utf8::RUNE_SELF {
            let decoded = utf8::decode_rune_in_string(&t.src[t.read_offset..]);
            t.r = decoded.0;
            t.w = decoded.1;
            if t.r == utf8::RUNE_ERROR && t.w == 1 {
                return Error::Illegal_UTF_Encoding;
            }
        }
        t.read_offset += t.w;
        return Error::None;
    } else {
        t.offset = t.src.len();
        t.r = -1;
        return Error::None;
    }
}

/// Decodes the body of a character or named entity reference.
/// `entity` is the text between `&` and `;` (for example `amp`, `#65` or `#x41`). Returns the decoded runes, their count and whether the reference was valid. The second rune slot is zero when only one rune is decoded.
pub fn xml_decode_entity(entity: &[u8]) -> ([i32; 2], usize, bool) {
    if entity.is_empty() {
        return ([0, 0], 0, false);
    }

    if entity[0] == b'#' {
        let mut base: i64 = 10;
        let mut val: i64 = 0;
        let rest: &[u8] = &entity[1..];
        let mut pos: usize = 0;

        if rest.is_empty() {
            return ([0, 0], 0, false);
        }

        if rest[0] == b'x' || rest[0] == b'X' {
            base = 16;
            pos = 1;
            if pos >= rest.len() {
                return ([0, 0], 0, false);
            }
        }

        while pos < rest.len() {
            let r: u8 = rest[pos];
            let digit: i64 = if r.is_ascii_digit() {
                (r - b'0') as i64
            } else if (b'a'..=b'f').contains(&r) {
                if base == 10 {
                    return ([0, 0], 0, false);
                }
                (r - b'a') as i64 + 10
            } else if (b'A'..=b'F').contains(&r) {
                if base == 10 {
                    return ([0, 0], 0, false);
                }
                (r - b'A') as i64 + 10
            } else {
                return ([0, 0], 0, false);
            };
            val = val * base + digit;
            if val > MAX_RUNE_CODEPOINT as i64 {
                return ([0, 0], 0, false);
            }
            pos += 1;
        }
        let codepoint: i32 = val as i32;
        if !is_xml_char(codepoint) {
            return ([0, 0], 0, false);
        }
        return ([codepoint, 0], 1, true);
    }

    // Named entity.
    return named_xml_entity_to_rune(entity);
}

/// Escapes the five HTML special characters in `s`.
/// The replacements are `&` to `&amp;`, `'` to `&#39;`, `<` to `&lt;`, `>` to `&gt;`, and `"` to `&#34;`.
pub fn escape_html(s: &[u8]) -> (Vec<u8>, bool) {
    /*
        & -> &amp;
        ' -> &#39; // &#39; is shorter than &apos; (NOTE: &apos; was not available until HTML 5)
        < -> &lt;
        > -> &gt;
        " -> &#34; // &#34; is shorter than &quot;
    */
    let mut extra_bytes_needed: usize = 0;
    let mut i: usize = 0;
    while i < s.len() {
        match s[i] {
            b'&' => {
                extra_bytes_needed += 4;
            }
            b'\'' => {
                extra_bytes_needed += 4;
            }
            b'<' => {
                extra_bytes_needed += 3;
            }
            b'>' => {
                extra_bytes_needed += 3;
            }
            b'"' => {
                extra_bytes_needed += 4;
            }
            _ => {}
        }
        i += 1;
    }

    if extra_bytes_needed == 0 {
        let mut output: Vec<u8> = Vec::with_capacity(s.len());
        output.extend_from_slice(s);
        return (output, false);
    }

    let mut output: Vec<u8> = Vec::with_capacity(s.len() + extra_bytes_needed);
    i = 0;
    while i < s.len() {
        match s[i] {
            b'&' => {
                output.extend_from_slice(b"&amp;");
            }
            b'\'' => {
                output.extend_from_slice(b"&#39;");
            }
            b'<' => {
                output.extend_from_slice(b"&lt;");
            }
            b'>' => {
                output.extend_from_slice(b"&gt;");
            }
            b'"' => {
                output.extend_from_slice(b"&#34;");
            }
            _ => {
                output.push(s[i]);
            }
        }
        i += 1;
    }
    return (output, true);
}

/// Finding helper matching `strings.index_byte`, returning `-1` when absent.
fn index_byte(s: &[u8], needle: u8) -> isize {
    let mut i: usize = 0;
    while i < s.len() {
        if s[i] == needle {
            return i as isize;
        }
        i += 1;
    }
    return -1;
}

/// Finding helper matching `strings.index`, returning `-1` when absent.
fn find_bytes(haystack: &[u8], needle: &[u8]) -> isize {
    if needle.is_empty() {
        return 0;
    }
    if needle.len() > haystack.len() {
        return -1;
    }
    let mut i: usize = 0;
    while i + needle.len() <= haystack.len() {
        let mut k: usize = 0;
        let mut matched: bool = true;
        while k < needle.len() {
            if haystack[i + k] != needle[k] {
                matched = false;
                break;
            }
            k += 1;
        }
        if matched {
            return i as isize;
        }
        i += 1;
    }
    return -1;
}

/// Decodes an HTML/XML entity reference starting at `s[amp_idx]`.
/// When `write` is false the function only measures the result length; when true it appends to `buf`. The return value is the output byte count.
fn unescape_html_do_append(s: &[u8], amp_idx: usize, buf: &mut Vec<u8>, write: bool) -> usize {
    let mut n: usize = 0;
    n += amp_idx;
    if write {
        buf.extend_from_slice(&s[..amp_idx]);
    }
    let mut pos: usize = amp_idx;
    while pos < s.len() {
        let decoded = unescape_entity(&s[pos..]);
        let bytes = decoded.0;
        let w = decoded.1;
        let j = decoded.2;
        n += w;
        if write {
            buf.extend_from_slice(&bytes[..w]);
        }
        pos += j;

        let next = index_byte(&s[pos..], b'&');
        if next < 0 {
            n += s.len() - pos;
            if write {
                buf.extend_from_slice(&s[pos..]);
            }
            break;
        }
        let amp: usize = next as usize;
        n += amp;
        if write {
            buf.extend_from_slice(&s[pos..pos + amp]);
        }
        pos += amp;
    }
    return n;
}

/// Unescapes HTML entities in `s`.
/// The Rust buffer is always owned.
pub fn unescape_html(s: &[u8]) -> (Vec<u8>, bool) {
    let amp_idx: isize = index_byte(s, b'&');
    if amp_idx < 0 {
        let mut output: Vec<u8> = Vec::with_capacity(s.len());
        output.extend_from_slice(s);
        return (output, false);
    }

    let mut measure_buf: Vec<u8> = Vec::new();
    let bytes_required: usize =
        unescape_html_do_append(s, amp_idx as usize, &mut measure_buf, false);

    let mut buf: Vec<u8> = Vec::with_capacity(bytes_required);
    let written: usize = unescape_html_do_append(s, amp_idx as usize, &mut buf, true);
    debug_assert!(written == bytes_required);
    debug_assert!(buf.len() == bytes_required);
    return (buf, true);
}

/// Encodes up to two runes into `b` and returns the byte count.
fn encode_runes(b: &mut [u8; 8], r: [i32; 2], n: usize) -> usize {
    let mut w: usize = 0;
    let mut i: usize = 0;
    while i < n {
        let encoded = utf8::encode_rune(r[i]);
        let bytes = encoded.0;
        let w1 = encoded.1;
        let mut k: usize = 0;
        while k < w1 {
            b[w + k] = bytes[k];
            k += 1;
        }
        w += w1;
        i += 1;
    }
    return w;
}

/// Reports whether `c` is an ASCII letter or digit.
fn is_ascii_alphanumeric(c: u8) -> bool {
    return c.is_ascii_digit() || c.is_ascii_lowercase() || c.is_ascii_uppercase();
}

/// Returns an unescaped entity at the start of `s`.
/// The result is the decoded bytes (up to eight), the number of valid bytes, and the number of input bytes consumed. A leading `&` that does not form an entity is consumed as a literal `&`.
pub fn unescape_entity(s: &[u8]) -> ([u8; 8], usize, usize) {
    let mut b: [u8; 8] = [0; 8];
    if s.is_empty() || s[0] != b'&' {
        return (b, 0, 0);
    }
    b[0] = b'&';
    let mut w: usize = 1;
    let mut j: usize = 1;

    if s.len() > 1 && s[1] == b'#' {
        // Scan a decimal or hexadecimal numeric character reference.
        let mut i: usize = 2;
        let mut hex: bool = false;
        if i < s.len() && (s[i] == b'x' || s[i] == b'X') {
            hex = true;
            i += 1;
        }

        let digits_start: usize = i;
        let mut x: i64 = 0;
        while i < s.len() {
            let c: u8 = s[i];
            let mut digit: i64 = 0;
            let mut is_digit: bool = true;
            if c.is_ascii_digit() {
                digit = (c - b'0') as i64;
            } else if hex && (b'a'..=b'f').contains(&c) {
                digit = (c - b'a') as i64 + 10;
            } else if hex && (b'A'..=b'F').contains(&c) {
                digit = (c - b'A') as i64 + 10;
            } else {
                is_digit = false;
            }
            if !is_digit {
                break;
            }
            if x <= MAX_RUNE_CODEPOINT as i64 {
                let base: i64 = if hex { 16 } else { 10 };
                x = base * x + digit;
            }
            i += 1;
        }

        if i == digits_start {
            return (b, w, j);
        }
        if i < s.len() && s[i] == b';' {
            i += 1;
        }

        // Windows-1252 -> UTF-8 replacement table for 0x80..0x9F.
        let windows_1252_replacement_table: [i32; 0xA0 - 0x80] = [
            0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160,
            0x2039, 0x0152, 0x008D, 0x017D, 0x008F, 0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022,
            0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D, 0x017E, 0x0178,
        ];

        if (0x80..0xA0).contains(&x) {
            x = windows_1252_replacement_table[(x - 0x80) as usize] as i64;
        } else if x == 0 || (0xD800..=0xDFFF).contains(&x) || x > MAX_RUNE_CODEPOINT as i64 {
            x = utf8::RUNE_ERROR as i64;
        }

        let encoded = utf8::encode_rune(x as i32);
        let bytes = encoded.0;
        let w1 = encoded.1;
        let mut k: usize = 0;
        while k < w1 {
            b[k] = bytes[k];
            k += 1;
        }
        w = w1;
        j = i;
        return (b, w, j);
    }

    // Lookup by entity names.
    let mut name_end: usize = 1;
    while name_end < s.len() && is_ascii_alphanumeric(s[name_end]) {
        name_end += 1;
    }
    let name: &[u8] = &s[1..name_end];

    if name_end < s.len() && s[name_end] == b';' && !is_non_html5_entity_name(name) {
        let named = named_xml_entity_to_rune(name);
        let runes = named.0;
        let n = named.1;
        let ok = named.2;
        if ok {
            w = encode_runes(&mut b, runes, n);
            j = name_end + 1;
            return (b, w, j);
        }
    }

    let mut l: usize = name.len();
    if l > HTML5_LEGACY_NAME_MAX_LENGTH {
        l = HTML5_LEGACY_NAME_MAX_LENGTH;
    }
    while l >= 2 {
        if is_html5_legacy_entity_name(&name[..l]) {
            let named = named_xml_entity_to_rune(&name[..l]);
            let runes = named.0;
            let n = named.1;
            w = encode_runes(&mut b, runes, n);
            j = 1 + l;
            return (b, w, j);
        }
        l -= 1;
    }

    return (b, w, j);
}

/// Reports whether `c` is unreserved in RFC 3986.
fn is_unreserved(c: u8) -> bool {
    return is_ascii_alphanumeric(c) || c == b'-' || c == b'.' || c == b'_' || c == b'~';
}

/// Percent-encodes `s`, escaping every unreserved byte as `%XX`.
/// Unlike `net.percent_encode`, this encodes bytes rather than runes, so invalid UTF-8 survives a round trip instead of turning into `%EF%BF%BD`.
pub fn percent_encode(s: &[u8]) -> (Vec<u8>, bool) {
    let mut escaped: usize = 0;
    let mut i: usize = 0;
    while i < s.len() {
        if !is_unreserved(s[i]) {
            escaped += 1;
        }
        i += 1;
    }
    if escaped == 0 {
        let mut output: Vec<u8> = Vec::with_capacity(s.len());
        output.extend_from_slice(s);
        return (output, false);
    }

    let mut output: Vec<u8> = Vec::with_capacity(s.len() + 2 * escaped);
    let hex_upper: &[u8] = b"0123456789ABCDEF";
    i = 0;
    while i < s.len() {
        if is_unreserved(s[i]) {
            output.push(s[i]);
        } else {
            output.push(b'%');
            output.push(hex_upper[(s[i] >> 4) as usize]);
            output.push(hex_upper[(s[i] & 0x0F) as usize]);
        }
        i += 1;
    }
    return (output, true);
}

/// Returns the value of an ASCII hex digit, or `-1` when not a hex digit.
fn hex_digit(c: u8) -> i32 {
    if c.is_ascii_digit() {
        return (c - b'0') as i32;
    }
    if (b'a'..=b'f').contains(&c) {
        return (c - b'a') as i32 + 10;
    }
    if (b'A'..=b'F').contains(&c) {
        return (c - b'A') as i32 + 10;
    }
    return -1;
}

/// Reports whether `s` is exactly a pair of hex digits.
fn is_hex_pair(s: &[u8]) -> bool {
    if s.len() != 2 {
        return false;
    }
    return hex_digit(s[0]) >= 0 && hex_digit(s[1]) >= 0;
}

/// Percent-decodes `s`.
/// Unlike `net.percent_decode`, `%%` is [`Error::Invalid_Entity_Encoding`] instead of `%`.
pub fn percent_decode(s: &[u8]) -> Result<(Vec<u8>, bool), Percent_Error> {
    let mut escaped: usize = 0;
    let mut i: usize = 0;
    while i < s.len() {
        if s[i] == b'%' {
            let mut end: usize = i + 3;
            if end > s.len() {
                end = s.len();
            }
            if !is_hex_pair(&s[i + 1..end]) {
                return Err(Error::Invalid_Entity_Encoding);
            }
            escaped += 1;
            i += 3;
        } else {
            i += 1;
        }
    }
    if escaped == 0 {
        let mut output: Vec<u8> = Vec::with_capacity(s.len());
        output.extend_from_slice(s);
        return Ok((output, false));
    }

    let mut output: Vec<u8> = Vec::with_capacity(s.len() - 2 * escaped);
    i = 0;
    while i < s.len() {
        if s[i] == b'%' {
            let high: i32 = hex_digit(s[i + 1]);
            let low: i32 = hex_digit(s[i + 2]);
            output.push(((high as u8) << 4) | (low as u8));
            i += 3;
        } else {
            output.push(s[i]);
            i += 1;
        }
    }
    return Ok((output, true));
}

/// Where a decode sink writes its output.
enum Sink_Output<'a> {
    /// Measure only: count output and record whether it fits.
    Measure,
    /// Append to an owned builder vector.
    Builder(&'a mut Vec<u8>),
    /// Write into a caller-supplied in-place buffer.
    Buffer(&'a mut [u8]),
}

/// Decoder state shared by the measure, builder and in-place passes.
struct Sink<'a> {
    /// Output destination.
    output: Sink_Output<'a>,
    /// Total output bytes written (or measured).
    w: usize,
    /// Normalize literal attribute whitespace.
    normalize: bool,
    /// Collapse whitespace runs and trim.
    collapse: bool,
    /// A pending collapsed space.
    space: bool,
    /// At least one non-whitespace content unit has been emitted.
    started: bool,
    /// Any transformation changed the input.
    changed: bool,
    /// An in-place reference expanded past its source length.
    grows: bool,
    /// Offset of the first expanding reference.
    grow_offset: usize,
}

/// Creates a decoder sink with the default state.
fn make_sink<'a>(output: Sink_Output<'a>) -> Sink<'a> {
    return Sink {
        output,
        w: 0,
        normalize: false,
        collapse: false,
        space: false,
        started: false,
        changed: false,
        grows: false,
        grow_offset: 0,
    };
}

/// Emits raw output bytes to the sink.
fn emit(s: &mut Sink<'_>, text: &[u8]) {
    let start: usize = s.w;
    match &mut s.output {
        Sink_Output::Measure => {}
        Sink_Output::Builder(builder) => {
            builder.extend_from_slice(text);
        }
        Sink_Output::Buffer(buffer) => {
            let end: usize = start + text.len();
            if end <= buffer.len() {
                buffer[start..end].copy_from_slice(text);
            }
        }
    }
    s.w += text.len();
    return;
}

/// Emits content, handling collapse-mode pending spaces.
fn emit_content(s: &mut Sink<'_>, text: &[u8]) {
    if text.is_empty() {
        return;
    }
    if s.collapse {
        if s.space && s.started {
            emit(s, b" ");
        }
        s.space = false;
        s.started = true;
    }
    emit(s, text);
    return;
}

/// Emits a whitespace transformation according to normalize/collapse mode.
fn emit_whitespace(s: &mut Sink<'_>, c: u8) {
    if s.collapse {
        s.space = true;
        s.changed = true;
    } else if s.normalize {
        emit(s, b" ");
        s.changed = s.changed || c != b' ';
    } else {
        emit(s, b"\n");
        s.changed = true;
    }
    return;
}

/// Configures and runs a full decode pass.
fn decode(src: &[u8], options: XML_Decode_Options, s: &mut Sink<'_>) -> (Error, usize) {
    s.collapse = options.contains(XML_Decode_Option::Collapse_Whitespace);
    s.normalize = s.collapse || options.contains(XML_Decode_Option::Normalize_Attribute);
    return decode_span(s, src, 0, src.len(), true, options);
}

/// Decodes the span `src[from..to]`.
fn decode_span(
    s: &mut Sink<'_>,
    src: &[u8],
    from: usize,
    to: usize,
    markup: bool,
    options: XML_Decode_Options,
) -> (Error, usize) {
    let mut i: usize = from;
    let mut run: usize = from;
    while i < to {
        let c: u8 = src[i];
        match c {
            b'&' => {
                if !markup {
                    i += 1;
                    continue;
                }
                emit_content(s, &src[run..i]);
                let parsed = parse_reference(&src[i..to], options);
                let decoded = parsed.0;
                let count = parsed.1;
                let length = parsed.2;
                let ref_err = parsed.3;
                if ref_err != Error::None {
                    return (ref_err, i);
                }
                if count == 0 {
                    emit_content(s, &src[i..i + length]);
                } else {
                    s.changed = true;
                    let mut written: usize = 0;
                    let mut k: usize = 0;
                    while k < count {
                        let r: i32 = decoded[k];
                        let mut skipped: bool = false;
                        if s.collapse && r == b' ' as i32 {
                            s.space = true;
                            skipped = true;
                        }
                        if !skipped {
                            let encoded = utf8::encode_rune(r);
                            let bytes = encoded.0;
                            let n = encoded.1;
                            written += n;
                            emit_content(s, &bytes[..n]);
                        }
                        k += 1;
                    }
                    if written > length && !s.grows {
                        s.grows = true;
                        s.grow_offset = i;
                    }
                }
                i += length;
                run = i;
            }
            b'<' => {
                if !markup {
                    i += 1;
                    continue;
                }
                let rest: &[u8] = &src[i..to];
                if rest.starts_with(CDATA_START) {
                    emit_content(s, &src[run..i]);
                    let start: usize = i + CDATA_START.len();
                    let end: isize = find_bytes(&src[start..to], CDATA_END);
                    if end < 0 {
                        return (Error::CDATA_Not_Terminated, i);
                    }
                    s.changed = true;
                    let end_len: usize = end as usize;
                    let span_result: (Error, usize) =
                        decode_span(s, src, start, start + end_len, false, options);
                    if span_result.0 != Error::None {
                        return (span_result.0, span_result.1);
                    }
                    i = start + end_len + CDATA_END.len();
                    run = i;
                } else if rest.starts_with(COMMENT_START) {
                    emit_content(s, &src[run..i]);
                    let end: isize = find_bytes(&src[i + COMMENT_START.len()..to], COMMENT_END);
                    if end < 0 {
                        return (Error::Comment_Not_Terminated, i);
                    }
                    let next: usize = i + COMMENT_START.len() + (end as usize) + COMMENT_END.len();
                    if options.contains(XML_Decode_Option::Keep_Comments) {
                        let span_result: (Error, usize) =
                            decode_span(s, src, i, next, false, options);
                        if span_result.0 != Error::None {
                            return (span_result.0, span_result.1);
                        }
                    } else {
                        s.changed = true;
                        let span_result: (Error, usize) = validate_span(src, i, next);
                        if span_result.0 != Error::None {
                            return (span_result.0, span_result.1);
                        }
                    }
                    i = next;
                    run = i;
                } else {
                    i += 1;
                }
            }
            b'\r' => {
                emit_content(s, &src[run..i]);
                s.changed = true;
                if i + 1 < to && src[i + 1] == b'\n' {
                    i += 1;
                    run = i;
                    continue;
                }
                emit_whitespace(s, b'\n');
                i += 1;
                run = i;
            }
            b'\t' | b'\n' | b' ' => {
                if !s.normalize || (c == b' ' && !s.collapse) {
                    i += 1;
                    continue;
                }
                emit_content(s, &src[run..i]);
                emit_whitespace(s, c);
                i += 1;
                run = i;
            }
            0 => {
                return (Error::Illegal_NUL_Character, i);
            }
            128..=255 => {
                let decoded = utf8::decode_rune_in_string(&src[i..to]);
                let r: i32 = decoded.0;
                let w: usize = decoded.1;
                if r == utf8::RUNE_ERROR && w == 1 {
                    return (Error::Illegal_UTF_Encoding, i);
                }
                i += w;
            }
            _ => {
                i += 1;
            }
        }
    }
    emit_content(s, &src[run..to]);
    return (Error::None, 0);
}

/// Validates a dropped comment span for NUL bytes and malformed UTF-8.
fn validate_span(src: &[u8], from: usize, to: usize) -> (Error, usize) {
    let mut i: usize = from;
    while i < to {
        let c: u8 = src[i];
        if c == 0 {
            return (Error::Illegal_NUL_Character, i);
        }
        if c >= 128 {
            let decoded = utf8::decode_rune_in_string(&src[i..to]);
            let r: i32 = decoded.0;
            let w: usize = decoded.1;
            if r == utf8::RUNE_ERROR && w == 1 {
                return (Error::Illegal_UTF_Encoding, i);
            }
            i += w;
        } else {
            i += 1;
        }
    }
    return (Error::None, 0);
}

/// Parses one reference beginning with `&` at `s[0]`.
/// Returns the decoded runes, rune count, consumed byte length and error. A count of zero with `Error::None` means the reference is kept verbatim (the `Keep_Unknown_Entities` option).
fn parse_reference(s: &[u8], options: XML_Decode_Options) -> ([i32; 2], usize, usize, Error) {
    debug_assert!(!s.is_empty() && s[0] == b'&');
    let mut i: usize = 1;
    if i < s.len() && s[i] == b'#' {
        i += 1;
        let hex: bool = i < s.len() && s[i] == b'x';
        if hex {
            i += 1;
        }
        let digits: usize = i;
        let mut scanning: bool = true;
        while i < s.len() && scanning {
            let c: u8 = s[i];
            let mut is_digit: bool = false;
            if c.is_ascii_digit() {
                is_digit = true;
            } else if (b'a'..=b'f').contains(&c) || (b'A'..=b'F').contains(&c) {
                if !hex {
                    break;
                }
                is_digit = true;
            }
            if !is_digit {
                scanning = false;
            } else {
                i += 1;
            }
        }
        if i == digits || i >= s.len() || s[i] != b';' {
            return ([0, 0], 0, 0, Error::Invalid_Entity_Encoding);
        }
        let decoded = xml_decode_entity(&s[1..i]);
        let runes = decoded.0;
        let rune_count = decoded.1;
        let ok = decoded.2;
        if !ok {
            return ([0, 0], 0, 0, Error::Invalid_Entity_Encoding);
        }
        return (runes, rune_count, i + 1, Error::None);
    }

    let first = utf8::decode_rune_in_string(&s[i..]);
    let r: i32 = first.0;
    let w: usize = first.1;
    if w == 0 || (r == utf8::RUNE_ERROR && w == 1) || !is_name_start_char(r) {
        return ([0, 0], 0, 0, Error::Invalid_Entity_Encoding);
    }
    i += w;
    while i < s.len() {
        let decoded = utf8::decode_rune_in_string(&s[i..]);
        let r2: i32 = decoded.0;
        let w2: usize = decoded.1;
        if (r2 == utf8::RUNE_ERROR && w2 == 1) || !is_name_char(r2) {
            break;
        }
        i += w2;
    }
    if i >= s.len() || s[i] != b';' {
        return ([0, 0], 0, 0, Error::Invalid_Entity_Encoding);
    }
    let length: usize = i + 1;
    let name: &[u8] = &s[1..i];

    if name == b"lt" {
        return ([b'<' as i32, 0], 1, length, Error::None);
    }
    if name == b"gt" {
        return ([b'>' as i32, 0], 1, length, Error::None);
    }
    if name == b"amp" {
        return ([b'&' as i32, 0], 1, length, Error::None);
    }
    if name == b"apos" {
        return ([b'\'' as i32, 0], 1, length, Error::None);
    }
    if name == b"quot" {
        return ([b'"' as i32, 0], 1, length, Error::None);
    }
    if options.contains(XML_Decode_Option::HTML_Entities) {
        let named = named_xml_entity_to_rune(name);
        let runes = named.0;
        let count = named.1;
        let ok = named.2;
        if ok {
            return (runes, count, length, Error::None);
        }
    }
    if options.contains(XML_Decode_Option::Keep_Unknown_Entities) {
        return ([0, 0], 0, length, Error::None);
    }
    return ([0, 0], 0, 0, Error::Unknown_Entity);
}

/// Decodes XML/HTML entities and markup in `input`.
/// By default the five predefined XML entities and character references are decoded, CDATA is unboxed without decoding it, comments are dropped, and CRLF and lone CR become LF. See [`XML_Decode_Option`] for the flags.
pub fn decode_xml(input: &[u8], options: XML_Decode_Options) -> Result<Vec<u8>, Error> {
    let mut output: Vec<u8> = Vec::with_capacity(input.len());
    let err: Error;
    {
        let mut sink: Sink<'_> = make_sink(Sink_Output::Builder(&mut output));
        let result: (Error, usize) = decode(input, options, &mut sink);
        err = result.0;
    }
    if err != Error::None {
        return Err(err);
    }
    return Ok(output);
}

/// Decodes XML/HTML entities in `input`, appending to `builder`.
/// On success returns the newly appended slice of `builder`.
pub fn decode_xml_sb<'a>(
    builder: &'a mut Vec<u8>,
    input: &[u8],
    options: XML_Decode_Options,
) -> Result<&'a [u8], Error> {
    let start: usize = builder.len();
    if input.is_empty() {
        return Ok(&builder[start..]);
    }
    let err: Error;
    {
        let mut sink: Sink<'_> = make_sink(Sink_Output::Builder(&mut *builder));
        let result: (Error, usize) = decode(input, options, &mut sink);
        err = result.0;
    }
    if err != Error::None {
        return Err(err);
    }
    return Ok(&builder[start..]);
}

/// Decodes XML/HTML entities in place in `buf`.
/// Returns the decoded slice (borrowed from `buf`) and the error offset, or `Err(Error::Buffer_Too_Small)` with the offset of the first reference that would grow past the input if the input is too small. On error `buf` is left unchanged.
pub fn decode_xml_in_place(
    buf: &mut [u8],
    options: XML_Decode_Options,
) -> (Result<&[u8], Error>, usize) {
    let measure_changed: bool;
    let measure_grows: bool;
    let measure_grow_offset: usize;
    {
        let mut sink: Sink<'_> = make_sink(Sink_Output::Measure);
        let result: (Error, usize) = decode(buf, options, &mut sink);
        if result.0 != Error::None {
            return (Err(result.0), result.1);
        }
        measure_changed = sink.changed;
        measure_grows = sink.grows;
        measure_grow_offset = sink.grow_offset;
    }
    if measure_grows {
        return (Err(Error::Buffer_Too_Small), measure_grow_offset);
    }
    if !measure_changed {
        return (Ok(&buf[..]), 0);
    }

    // The decoded bytes still land in and borrow from `buf`.
    let source: Vec<u8> = buf.to_vec();
    let written: usize;
    let err: Error;
    let err_offset: usize;
    {
        let mut sink: Sink<'_> = make_sink(Sink_Output::Buffer(&mut *buf));
        let result: (Error, usize) = decode(&source, options, &mut sink);
        written = sink.w;
        err = result.0;
        err_offset = result.1;
    }
    if err != Error::None {
        return (Err(err), err_offset);
    }
    if written > buf.len() {
        return (Err(Error::Buffer_Too_Small), 0);
    }
    return (Ok(&buf[..written]), 0);
}

/// Reports whether `r` is a legal XML character.
fn is_xml_char(r: i32) -> bool {
    match r {
        0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

/// Reports whether `r` may start an XML entity name.
fn is_name_start_char(r: i32) -> bool {
    match r {
        0x41..=0x5A
        | 0x61..=0x7A
        | 0x5F
        | 0x3A
        | 0xC0..=0xD6
        | 0xD8..=0xF6
        | 0xF8..=0x2FF
        | 0x370..=0x37D
        | 0x37F..=0x1FFF
        | 0x200C..=0x200D
        | 0x2070..=0x218F
        | 0x2C00..=0x2FEF
        | 0x3001..=0xD7FF
        | 0xF900..=0xFDCF
        | 0xFDF0..=0xFFFD
        | 0x10000..=0xEFFFF => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

/// Reports whether `r` may continue an XML entity name.
fn is_name_char(r: i32) -> bool {
    match r {
        0x2D | 0x2E | 0x30..=0x39 | 0xB7 | 0x300..=0x36F | 0x203F..=0x2040 => {
            return true;
        }
        _ => {
            return is_name_start_char(r);
        }
    }
}

#[cfg(test)]
mod entity_test;
