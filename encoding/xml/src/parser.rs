//!

use crate::entity::{self, XML_Decode_Options};
use crate::tokenizer::{
    advance_rune, expect, expect_no_space, index_byte, index_byte_from, index_sub, is_space,
    jump_to, new as tokenizer_new, peek, scan, scan_comment, scan_string, skip_whitespace,
    starts_with, Token_Kind, Tokenizer, COMMENT_END, COMMENT_START,
};
use crate::{
    bytes_to_string, Attribute, Document, Element, Element_ID, Element_Kind, Encoding, Error,
    Error_Handler, Option_Flag, Option_Flags, Options, Pos, Value, RUNE_ERROR,
};
use std::collections::HashSet;
use std::format;
use std::string::String;
use std::vec::Vec;

/// Decodes one UTF-8 rune from `b`, returning `(rune, width)`.
fn decode_rune(b: &[u8]) -> (i32, usize) {
    if b.is_empty() {
        return (RUNE_ERROR, 0);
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
        return (RUNE_ERROR, 1);
    }
    if b.len() < need + 1 {
        return (RUNE_ERROR, 1);
    }
    let mut cp: u32 = cp_init;
    let mut i = 1usize;
    while i <= need {
        let c = b[i];
        if c < 0x80 || c > 0xbf {
            return (RUNE_ERROR, 1);
        }
        cp = (cp << 6) | ((c & 0x3f) as u32);
        i += 1;
    }
    if need == 2 && cp < 0x800 {
        return (RUNE_ERROR, 1);
    }
    if need == 3 && cp < 0x10000 {
        return (RUNE_ERROR, 1);
    }
    if cp > 0x10ffff || (cp >= 0xd800 && cp <= 0xdfff) {
        return (RUNE_ERROR, 1);
    }
    return (cp as i32, need + 1);
}

/// Counts byte `c` in `s`.
fn count_byte(s: &[u8], c: u8) -> usize {
    let mut count = 0usize;
    let mut i = 0usize;
    while i < s.len() {
        if s[i] == c {
            count += 1;
        }
        i += 1;
    }
    return count;
}

/// Finds the last occurrence of byte `c` in `s` or -1.
fn last_index_byte(s: &[u8], c: u8) -> i32 {
    let mut i = s.len();
    while i > 0 {
        i -= 1;
        if s[i] == c {
            return i as i32;
        }
    }
    return -1;
}

/// Normalizes line endings and validates XML input characters in place.
fn normalize_input(buf: &mut [u8]) -> (usize, i32, bool) {
    let mut w = 0usize;
    let mut r = 0usize;
    let n = buf.len();
    while r < n {
        let c = buf[r];
        if (c >= 0x20 && c < 0x80) || c == b'\n' || c == b'\t' {
            if w != r {
                buf[w] = c;
            }
            r += 1;
            w += 1;
        } else if c == b'\r' {
            buf[w] = b'\n';
            r += 1;
            w += 1;
            if r < n && buf[r] == b'\n' {
                r += 1;
            }
        } else if c < 0x20 {
            return (w, c as i32, false);
        } else {
            let (ch, size) = decode_rune(&buf[r..]);
            if (ch == RUNE_ERROR && size == 1) || ch == 0xfffe || ch == 0xffff {
                return (w, ch, false);
            }
            if w != r {
                let mut k = 0usize;
                while k < size {
                    buf[w + k] = buf[r + k];
                    k += 1;
                }
            }
            r += size;
            w += size;
        }
    }
    return (w, 0, true);
}

/// Reports an illegal character found during normalization.
fn report_illegal_input(
    handler: &mut dyn Error_Handler,
    path: &str,
    normalized: &[u8],
    illegal: i32,
) {
    let text = normalized;
    let line_start = last_index_byte(text, b'\n') + 1;
    let pos = Pos {
        file: path.to_string(),
        offset: text.len() as i32,
        line: count_byte(text, b'\n') as i32 + 1,
        column: (text.len() as i32 - line_start) + 1,
    };
    if illegal == RUNE_ERROR {
        handler.handle(pos, "Invalid UTF-8 encoding\n");
    } else {
        handler.handle(
            pos,
            format!("Illegal character U+{:04X}\n", illegal as u32).as_str(),
        );
    }
    return;
}

/// Checks option conflicts.
fn validate_options(options: Options) -> Result<Options, Error> {
    if options.flags.contains(Option_Flag::Error_On_Unsupported)
        && options.flags.contains(Option_Flag::Ignore_Unsupported)
    {
        return Err(Error::Conflicting_Options);
    }
    return Ok(options);
}

/// Parses XML from a mutable byte buffer, optionally modifying it in place.
pub fn parse_bytes(
    data: &mut [u8],
    options: Options,
    path: &str,
    error_handler: &mut dyn Error_Handler,
) -> (Option<Document>, Error) {
    let opts = match validate_options(options) {
        Ok(v) => v,
        Err(e) => return (None, e),
    };
    let own_input = !opts.flags.contains(Option_Flag::Input_May_Be_Modified);
    if own_input {
        let mut buf = data.to_vec();
        let (length, illegal, valid) = normalize_input(&mut buf);
        if !valid {
            report_illegal_input(error_handler, path, &buf[..length], illegal);
            let mut doc = Document::new(opts);
            doc.input = buf;
            return (Some(doc), Error::Invalid_Token);
        }
        buf.truncate(length);
        return parse_normalized(buf, opts, path, error_handler, true);
    }
    let (length, illegal, valid) = normalize_input(data);
    if !valid {
        report_illegal_input(error_handler, path, &data[..length], illegal);
        return (Some(Document::new(opts)), Error::Invalid_Token);
    }
    let buf = data[..length].to_vec();
    return parse_normalized(buf, opts, path, error_handler, false);
}

/// Parses XML from an immutable string, always copying into the document.
pub fn parse_string(
    data: &str,
    options: Options,
    path: &str,
    error_handler: &mut dyn Error_Handler,
) -> (Option<Document>, Error) {
    let mut opts = options;
    opts.flags.remove(Option_Flag::Input_May_Be_Modified);
    let mut buf = data.as_bytes().to_vec();
    return parse_bytes(&mut buf, opts, path, error_handler);
}

/// Loads and parses an XML file.
pub fn load_from_file(
    filename: &str,
    options: Options,
    error_handler: &mut dyn Error_Handler,
) -> (Option<Document>, Error) {
    let read_res = std::fs::read(filename);
    let mut data: Vec<u8>;
    match read_res {
        Ok(v) => data = v,
        Err(_) => return (None, Error::File_Error),
    }
    let mut opts = options;
    opts.flags.insert(Option_Flag::Input_May_Be_Modified);
    let (doc, err) = parse_bytes(&mut data, opts, filename, error_handler);
    match doc {
        Some(d) => {
            let mut owned = d;
            owned.input = data;
            return (Some(owned), err);
        }
        None => return (None, err),
    }
}

/// Parses already-normalized input.
fn parse_normalized(
    normalized: Vec<u8>,
    opts: Options,
    path: &str,
    error_handler: &mut dyn Error_Handler,
    own_input: bool,
) -> (Option<Document>, Error) {
    let mut doc = Document::new(opts.clone());
    let err: Error;
    {
        let mut t = tokenizer_new(&normalized, path, error_handler);
        err = parse_document(&mut doc, &mut t, &opts);
    }
    if own_input {
        doc.input = normalized;
    }
    return (Some(doc), err);
}

/// Allocates the next element id, pushing a default element.
fn new_element(doc: &mut Document) -> Element_ID {
    let id = doc.element_count;
    doc.element_count += 1;
    if doc.elements.len() <= id as usize {
        doc.elements.push(Element::default());
    }
    return id;
}

/// Builds entity decoding options from parser flags and DOCTYPE state.
fn entity_options(flags: Option_Flags, doctype_rest: &str) -> XML_Decode_Options {
    let mut options = XML_Decode_Options(0);
    if flags.contains(Option_Flag::Decode_SGML_Entities) {
        options.insert(XML_Decode_Options::HTML_ENTITIES);
    }
    if flags.contains(Option_Flag::Ignore_Unsupported) && !doctype_rest.is_empty() {
        options.insert(XML_Decode_Options::KEEP_UNKNOWN_ENTITIES);
    }
    return options;
}

/// Decodes a body/attribute text span and maps decoder errors.
fn decode_in_place(
    t: &mut Tokenizer,
    start: usize,
    text: &[u8],
    options: XML_Decode_Options,
) -> (String, Error) {
    let (decoded, err, err_offset) = entity::decode_xml_with_offset(text, options);
    if err == entity::Error::None {
        return (decoded, Error::None);
    }
    if err == entity::Error::Unknown_Entity {
        let off = start + err_offset;
        crate::tokenizer::error(t, off, "Unknown entity\n");
        return (bytes_to_string(text), Error::Unknown_Entity);
    }
    let off = start + err_offset;
    crate::tokenizer::error(
        t,
        off,
        format!("Invalid entity reference: {:?}\n", err).as_str(),
    );
    return (bytes_to_string(text), Error::Invalid_Token);
}

/// Decodes an attribute value if it contains references or needs whitespace normalization.
fn decode_attribute_value(
    flags: Option_Flags,
    doctype_rest: &str,
    t: &mut Tokenizer,
    raw: &[u8],
    start: usize,
) -> (String, Error) {
    let collapse = flags.contains(Option_Flag::Trim_Whitespace);
    let mut needs = index_byte(raw, b'&') >= 0;
    if !needs {
        let mut i = 0usize;
        while i < raw.len() {
            let c = raw[i];
            if c == b'\t' || c == b'\n' || c == b'\r' || (collapse && c == b' ') {
                needs = true;
                break;
            }
            i += 1;
        }
    }
    if !needs {
        return (bytes_to_string(raw), Error::None);
    }
    let mut options = entity_options(flags, doctype_rest);
    if collapse {
        options.insert(XML_Decode_Options::COLLAPSE_WHITESPACE);
    } else {
        options.insert(XML_Decode_Options::NORMALIZE_ATTRIBUTE);
    }
    return decode_in_place(t, start, raw, options);
}

/// Scans one attribute, returning key, raw value, value start and key offset.
fn scan_attribute(t: &mut Tokenizer) -> (String, Vec<u8>, usize, usize, Error) {
    let (key_token, e1) = expect(t, Token_Kind::Ident, false);
    if e1 != Error::None {
        return (String::new(), Vec::new(), 0, 0, e1);
    }
    let (_eq, e2) = expect(t, Token_Kind::Eq, false);
    if e2 != Error::None {
        return (String::new(), Vec::new(), 0, 0, e2);
    }
    skip_whitespace(t);
    let key = key_token.text;
    let key_offset = key_token.pos.offset as usize;
    let quote = t.ch;
    if quote != b'"' as i32 && quote != b'\'' as i32 {
        crate::tokenizer::error(t, t.offset, "Expected a quoted attribute value\n");
        return (key, Vec::new(), 0, key_offset, Error::Unexpected_Token);
    }
    let start = t.offset + 1;
    let end = index_byte_from(t.src, start, quote as u8);
    if end < 0 {
        crate::tokenizer::error(t, t.offset, "Attribute value was not terminated\n");
        return (key, Vec::new(), 0, key_offset, Error::Premature_EOF);
    }
    let endu = end as usize;
    let value = t.src[start..endu].to_vec();
    let lt = index_byte(&value, b'<');
    if lt >= 0 {
        jump_to(t, start + lt as usize);
        crate::tokenizer::error(t, t.offset, "`<` is not allowed in an attribute value\n");
        return (key, value, start, key_offset, Error::Invalid_Tag_Value);
    }
    jump_to(t, endu + 1);
    return (key, value, start, key_offset, Error::None);
}

/// Parses all attributes of the currently opened element.
fn parse_attributes(
    doc: &mut Document,
    element: Element_ID,
    t: &mut Tokenizer,
    opts: &Options,
) -> Error {
    let flags = opts.flags;
    let doctype_rest = doc.doctype.rest.clone();
    let map_from = 32usize;
    let mut keys: HashSet<String> = HashSet::new();
    loop {
        let space = is_space(t.ch);
        if peek(t).kind != Token_Kind::Ident {
            break;
        }
        if !space {
            crate::tokenizer::error(t, t.offset, "Expected whitespace before an attribute\n");
            return Error::Unexpected_Token;
        }
        let (key, raw, value_start, key_offset, attr_err) = scan_attribute(t);
        if attr_err != Error::None {
            return attr_err;
        }
        let mut duplicate = false;
        let existing_len = doc.elements[element as usize].attribs.len();
        if existing_len < map_from {
            let mut ai = 0usize;
            while ai < existing_len {
                if doc.elements[element as usize].attribs[ai].key == key {
                    duplicate = true;
                    break;
                }
                ai += 1;
            }
        } else {
            if keys.is_empty() {
                let mut ai = 0usize;
                while ai < existing_len {
                    keys.insert(doc.elements[element as usize].attribs[ai].key.clone());
                    ai += 1;
                }
            }
            let inserted = keys.insert(key.clone());
            if !inserted {
                duplicate = true;
            }
        }
        if duplicate {
            crate::tokenizer::error(
                t,
                key_offset,
                format!("Duplicate attribute: {}\n", key).as_str(),
            );
            return Error::Duplicate_Attribute;
        }
        let (decoded, decode_err) =
            decode_attribute_value(flags, &doctype_rest, t, &raw, value_start);
        if decode_err != Error::None {
            return decode_err;
        }
        doc.elements[element as usize].attribs.push(Attribute {
            key: key,
            val: decoded,
        });
    }
    skip_whitespace(t);
    return Error::None;
}

/// Lowercases ASCII bytes.
fn ascii_lower(s: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(s.len());
    let mut i = 0usize;
    while i < s.len() {
        let c = s[i];
        if c >= b'A' && c <= b'Z' {
            out.push(c + 32);
        } else {
            out.push(c);
        }
        i += 1;
    }
    return out;
}

/// Reports whether a version number has the supported `1.<digits>` shape.
fn is_version_num(s: &[u8]) -> bool {
    if s.len() < 3 || s[0] != b'1' || s[1] != b'.' {
        return false;
    }
    let mut i = 2usize;
    while i < s.len() {
        if s[i] < b'0' || s[i] > b'9' {
            return false;
        }
        i += 1;
    }
    return true;
}

/// Reports whether an encoding name uses legal XML encoding characters.
fn is_encoding_name(s: &[u8]) -> bool {
    if s.is_empty() {
        return false;
    }
    let mut i = 0usize;
    while i < s.len() {
        let c = s[i];
        if (c >= b'A' && c <= b'Z') || (c >= b'a' && c <= b'z') {
            i += 1;
            continue;
        }
        if (c >= b'0' && c <= b'9') || c == b'.' || c == b'_' || c == b'-' {
            if i == 0 {
                return false;
            }
            i += 1;
            continue;
        }
        return false;
    }
    return true;
}

/// Parses an `<?xml ... ?>` declaration body after the target name.
fn parse_prologue(doc: &mut Document, t: &mut Tokenizer, opts: &Options) -> Error {
    let _ = opts;
    let offset = t.offset;
    let mut step = 0i32;
    loop {
        let space = is_space(t.ch);
        skip_whitespace(t);
        if t.ch == b'?' as i32 {
            break;
        }
        if !space {
            crate::tokenizer::error(t, t.offset, "[parse_prologue] Expected whitespace\n");
            return Error::Invalid_Prolog;
        }
        let (key, raw, _value_start, key_offset, attr_err) = scan_attribute(t);
        if attr_err != Error::None {
            return attr_err;
        }
        if key == "version" && step == 0 {
            if !is_version_num(&raw) {
                crate::tokenizer::error(
                    t,
                    key_offset,
                    format!(
                        "[parse_prologue] Unsupported XML version: {}\n",
                        bytes_to_string(&raw)
                    )
                    .as_str(),
                );
                return Error::Unsupported_Version;
            }
            step = 1;
        } else if key == "encoding" && step == 1 {
            if !is_encoding_name(&raw) {
                crate::tokenizer::error(
                    t,
                    key_offset,
                    format!(
                        "[parse_prologue] Invalid encoding name: {}\n",
                        bytes_to_string(&raw)
                    )
                    .as_str(),
                );
                return Error::Invalid_Prolog;
            }
            let lower = ascii_lower(&raw);
            if lower == b"utf-8" || lower == b"utf8" {
                doc.encoding = Encoding::UTF_8;
            } else if lower == b"latin-1" || lower == b"latin1" || lower == b"iso-8859-1" {
                doc.encoding = Encoding::ISO_8859_1;
            } else {
                crate::tokenizer::error(
                    t,
                    offset,
                    format!(
                        "[parse_prologue] Warning: Unrecognized encoding: {}\n",
                        bytes_to_string(&raw)
                    )
                    .as_str(),
                );
            }
            step = 2;
        } else if key == "standalone" && (step == 1 || step == 2) {
            if raw != b"yes" && raw != b"no" {
                crate::tokenizer::error(
                    t,
                    key_offset,
                    format!(
                        "[parse_prologue] Invalid standalone value: {}\n",
                        bytes_to_string(&raw)
                    )
                    .as_str(),
                );
                return Error::Invalid_Prolog;
            }
            step = 3;
        } else {
            crate::tokenizer::error(
                t,
                key_offset,
                format!("[parse_prologue] Unexpected {}\n", key).as_str(),
            );
            return Error::Invalid_Prolog;
        }
        doc.prologue.push(Attribute {
            key: key,
            val: bytes_to_string(&raw),
        });
    }
    if step == 0 {
        crate::tokenizer::error(t, offset, "[parse_prologue] Missing version\n");
        return Error::Invalid_Prolog;
    }
    let (_q, e1) = expect(t, Token_Kind::Question, false);
    if e1 != Error::None {
        return e1;
    }
    let e2 = expect_no_space(t);
    if e2 != Error::None {
        return e2;
    }
    let (_gt, e3) = expect(t, Token_Kind::Gt, false);
    if e3 != Error::None {
        return e3;
    }
    return Error::None;
}

/// Skips a balanced `<...>` construct (DOCTYPE remainder, unsupported `<!...`).
fn skip_element(t: &mut Tokenizer) -> Error {
    let len = t.src.len();
    let mut i = t.offset;
    let mut close = 1i32;
    while i < len {
        let c = t.src[i];
        if c == b'"' || c == b'\'' {
            let end = index_byte_from(t.src, i + 1, c);
            if end < 0 {
                break;
            }
            i = end as usize + 1;
            continue;
        }
        if c == b'<' {
            if starts_with(&t.src[i..], COMMENT_START) {
                let end = index_sub(t.src, i + COMMENT_START.len(), COMMENT_END);
                if end < 0 {
                    break;
                }
                i = end as usize + COMMENT_END.len();
                continue;
            }
            if starts_with(&t.src[i..], b"<?") {
                let end = index_sub(t.src, i + 2, b"?>");
                if end < 0 {
                    break;
                }
                i = end as usize + 2;
                continue;
            }
            close += 1;
        } else if c == b'>' {
            close -= 1;
            if close == 0 {
                jump_to(t, i + 1);
                return Error::None;
            }
        }
        i += 1;
    }
    jump_to(t, len);
    crate::tokenizer::error(t, t.offset, "[skip_element] Premature EOF\n");
    return Error::Premature_EOF;
}

/// Skips a processing instruction up to `?>`.
fn skip_pi(t: &mut Tokenizer) -> Error {
    let end = index_sub(t.src, t.offset, b"?>");
    if end < 0 {
        jump_to(t, t.src.len());
        crate::tokenizer::error(t, t.offset, "[skip_pi] Premature EOF\n");
        return Error::Premature_EOF;
    }
    jump_to(t, end as usize + 2);
    return Error::None;
}

///
fn internal_subset_closed(rest: &[u8]) -> bool {
    let mut i = 0usize;
    while i < rest.len() {
        let c = rest[i];
        if c == b'"' || c == b'\'' {
            let end = index_byte_from(rest, i + 1, c);
            if end < 0 {
                return true;
            }
            i = end as usize;
        } else if c == b'[' {
            let mut end = rest.len();
            while end > 0 {
                let b = rest[end - 1];
                if b == b' ' || b == b'\t' || b == b'\r' || b == b'\n' {
                    end -= 1;
                } else {
                    break;
                }
            }
            if end == 0 || rest[end - 1] != b']' {
                return false;
            }
            return true;
        }
        i += 1;
    }
    return true;
}

/// Parses a DOCTYPE declaration after the `<!` tokens.
fn parse_doctype(doc: &mut Document, t: &mut Tokenizer, opts: &Options) -> Error {
    let _ = opts;
    let (tok, e1) = expect(t, Token_Kind::Ident, false);
    if e1 != Error::None {
        return e1;
    }
    doc.doctype.ident = tok.text;
    if !is_space(t.ch) && t.ch != b'[' as i32 && t.ch != b'>' as i32 {
        crate::tokenizer::error(
            t,
            t.offset,
            "[parse_doctype] Expected whitespace, `[` or `>` after the DOCTYPE name\n",
        );
        return Error::Unexpected_Token;
    }
    skip_whitespace(t);
    let offset = t.offset;
    let e2 = skip_element(t);
    if e2 != Error::None {
        return e2;
    }
    if t.offset < 1 || offset > t.offset - 1 {
        doc.doctype.rest = String::new();
    } else {
        doc.doctype.rest = bytes_to_string(&t.src[offset..t.offset - 1]);
    }
    if !internal_subset_closed(doc.doctype.rest.as_bytes()) {
        let off = t.offset - 1;
        crate::tokenizer::error(
            t,
            off,
            "[parse_doctype] Internal subset not closed with `]`\n",
        );
        return Error::Unexpected_Token;
    }
    return Error::None;
}

/// Parses a text/CDATA/comment body span for `element`.
fn parse_body(doc: &mut Document, t: &mut Tokenizer, element: Element_ID, opts: &Options) -> Error {
    let start = t.offset;
    let stop_at_comments = opts.flags.contains(Option_Flag::Intern_Comments)
        && !opts.flags.contains(Option_Flag::Keep_Tag_Body_Comments);
    let (_lit, scan_err) = scan_string(t, start, b'<' as i32, false, true, stop_at_comments);
    if scan_err != Error::None {
        return scan_err;
    }
    let mut body_end = t.offset;
    if opts.flags.contains(Option_Flag::Trim_Whitespace) {
        while body_end > start {
            let c = t.src[body_end - 1];
            if c == b' ' || c == b'\t' || c == b'\r' || c == b'\n' {
                body_end -= 1;
            } else {
                break;
            }
        }
    }
    let raw = &t.src[start..body_end];
    let body_text: String;
    if index_byte(raw, b'&') >= 0 || index_byte(raw, b'<') >= 0 {
        let doctype_rest = doc.doctype.rest.clone();
        let mut decode_opts = entity_options(opts.flags, &doctype_rest);
        if opts.flags.contains(Option_Flag::Keep_Tag_Body_Comments) {
            decode_opts.insert(XML_Decode_Options::KEEP_COMMENTS);
        }
        let (decoded, decode_err) = decode_in_place(t, start, raw, decode_opts);
        if decode_err != Error::None {
            return decode_err;
        }
        body_text = decoded;
    } else {
        body_text = bytes_to_string(raw);
    }
    doc.elements[element as usize]
        .value
        .push(Value::String(body_text));
    return Error::None;
}

/// Main recursive-descent document parser.
fn parse_document(doc: &mut Document, t: &mut Tokenizer, opts: &Options) -> Error {
    let mut depth = 0i32;
    let doc_start = t.offset;
    let mut seen_xml = false;
    let mut expected_doctype = opts.expected_doctype.clone();
    let mut element: Element_ID = 0;
    let mut parent: Element_ID = 0;
    loop {
        if depth == 0 || opts.flags.contains(Option_Flag::Trim_Whitespace) {
            skip_whitespace(t);
        }
        let ch = t.ch;
        if ch == b'<' as i32 {
            let lt_offset = t.offset;
            advance_rune(t);
            let no_space = expect_no_space(t);
            if no_space != Error::None {
                return no_space;
            }
            let open = scan(t, false);
            if open.kind == Token_Kind::Ident {
                if doc.element_count > 0 && depth == 0 {
                    crate::tokenizer::error(
                        t,
                        lt_offset,
                        "A document can only have one root element\n",
                    );
                    return Error::Unexpected_Token;
                }
                let new_id = new_element(doc);
                element = new_id;
                if element == 0 {
                    parent = element;
                } else {
                    doc.elements[parent as usize]
                        .value
                        .push(Value::Element_ID(element));
                }
                doc.elements[element as usize].parent = parent;
                doc.elements[element as usize].ident = open.text.clone();
                let e = parse_attributes(doc, element, t, opts);
                if e != Error::None {
                    return e;
                }
                if element == 0 && !expected_doctype.is_empty() && expected_doctype != open.text {
                    crate::tokenizer::error(
                        t,
                        t.offset,
                        format!(
                            "Root Tag doesn't match DOCTYPE. Expected: {}, got: {}\n",
                            expected_doctype, open.text
                        )
                        .as_str(),
                    );
                    return Error::Invalid_DocType;
                }
                let end_token = scan(t, false);
                if end_token.kind == Token_Kind::Gt {
                    parent = element;
                    depth += 1;
                } else if end_token.kind == Token_Kind::Slash {
                    let e1 = expect_no_space(t);
                    if e1 != Error::None {
                        return e1;
                    }
                    let (_gt, e2) = expect(t, Token_Kind::Gt, false);
                    if e2 != Error::None {
                        return e2;
                    }
                    parent = doc.elements[element as usize].parent;
                    element = parent;
                } else {
                    crate::tokenizer::error(
                        t,
                        t.offset,
                        format!("Expected close tag, got: {:?}\n", end_token).as_str(),
                    );
                    return Error::Unexpected_Token;
                }
            } else if open.kind == Token_Kind::Slash {
                let e1 = expect_no_space(t);
                if e1 != Error::None {
                    return e1;
                }
                let (ident, e2) = expect(t, Token_Kind::Ident, false);
                if e2 != Error::None {
                    return e2;
                }
                let (_gt, e3) = expect(t, Token_Kind::Gt, false);
                if e3 != Error::None {
                    return e3;
                }
                if depth == 0 {
                    crate::tokenizer::error(
                        t,
                        lt_offset,
                        format!("Closing tag without a start tag: {}\n", ident.text).as_str(),
                    );
                    return Error::Mismatched_Closing_Tag;
                }
                let expected_ident = doc.elements[element as usize].ident.clone();
                if expected_ident != ident.text {
                    crate::tokenizer::error(
                        t,
                        t.offset,
                        format!(
                            "Mismatched Closing Tag. Expected {}, got {}\n",
                            expected_ident, ident.text
                        )
                        .as_str(),
                    );
                    return Error::Mismatched_Closing_Tag;
                }
                parent = doc.elements[element as usize].parent;
                element = parent;
                depth -= 1;
            } else if open.kind == Token_Kind::Exclaim {
                let e1 = expect_no_space(t);
                if e1 != Error::None {
                    return e1;
                }
                let next = scan(t, false);
                if next.kind == Token_Kind::Ident {
                    if next.text == "DOCTYPE" {
                        if !doc.doctype.ident.is_empty() {
                            return Error::Too_Many_DocTypes;
                        }
                        if doc.element_count > 0 {
                            return Error::DocType_Must_Preceed_Elements;
                        }
                        let e = parse_doctype(doc, t, opts);
                        if e != Error::None {
                            return e;
                        }
                        if !expected_doctype.is_empty() && expected_doctype != doc.doctype.ident {
                            crate::tokenizer::error(
                                t,
                                t.offset,
                                format!(
                                    "Invalid DOCTYPE. Expected: {}, got: {}\n",
                                    expected_doctype, doc.doctype.ident
                                )
                                .as_str(),
                            );
                            return Error::Invalid_DocType;
                        }
                        expected_doctype = doc.doctype.ident.clone();
                    } else {
                        if opts.flags.contains(Option_Flag::Error_On_Unsupported) {
                            crate::tokenizer::error(
                                t,
                                t.offset,
                                format!("Unhandled: <!{}\n", next.text).as_str(),
                            );
                            return Error::Unhandled_Bang;
                        }
                        let e = skip_element(t);
                        if e != Error::None {
                            return e;
                        }
                    }
                } else if next.kind == Token_Kind::Dash {
                    if !starts_with(&t.src[lt_offset..], COMMENT_START) {
                        crate::tokenizer::error(t, lt_offset, "Expected a comment after <!-\n");
                        return Error::Unexpected_Token;
                    }
                    jump_to(t, lt_offset + COMMENT_START.len());
                    let (comment, comment_err) = scan_comment(t);
                    if comment_err != Error::None {
                        return comment_err;
                    }
                    if opts.flags.contains(Option_Flag::Intern_Comments) {
                        if depth == 0 {
                            doc.comments.push(comment);
                        } else {
                            let el = new_element(doc);
                            doc.elements[el as usize].parent = element;
                            doc.elements[el as usize].kind = Element_Kind::Comment;
                            doc.elements[el as usize].value.push(Value::String(comment));
                            doc.elements[element as usize]
                                .value
                                .push(Value::Element_ID(el));
                        }
                    }
                } else if next.kind == Token_Kind::Open_Bracket {
                    if !starts_with(&t.src[lt_offset..], crate::CDATA_START) {
                        if opts.flags.contains(Option_Flag::Error_On_Unsupported) {
                            crate::tokenizer::error(t, lt_offset, "Unhandled: <![\n");
                            return Error::Unhandled_Bang;
                        }
                        let e = skip_element(t);
                        if e != Error::None {
                            return e;
                        }
                        continue;
                    }
                    if depth == 0 {
                        crate::tokenizer::error(t, lt_offset, "CDATA outside the root element\n");
                        return Error::Unexpected_Token;
                    }
                    t.read_offset = lt_offset;
                    advance_rune(t);
                    let e = parse_body(doc, t, element, opts);
                    if e != Error::None {
                        return e;
                    }
                } else {
                    crate::tokenizer::error(
                        t,
                        t.offset,
                        format!("Unexpected Token after <!: {:?}", next).as_str(),
                    );
                    return Error::Unexpected_Token;
                }
            } else if open.kind == Token_Kind::Question {
                let e1 = expect_no_space(t);
                if e1 != Error::None {
                    return e1;
                }
                let next = scan(t, false);
                if next.kind == Token_Kind::Ident {
                    if next.text.len() == 3 && next.text.eq_ignore_ascii_case("xml") {
                        if next.text != "xml" {
                            crate::tokenizer::error(
                                t,
                                lt_offset,
                                format!("Reserved processing instruction target: {}\n", next.text)
                                    .as_str(),
                            );
                            return Error::Invalid_Prolog;
                        }
                        if seen_xml {
                            crate::tokenizer::error(
                                t,
                                lt_offset,
                                "Only one XML declaration is allowed\n",
                            );
                            return Error::Too_Many_Prologs;
                        }
                        if lt_offset != doc_start {
                            crate::tokenizer::error(
                                t,
                                lt_offset,
                                "The XML declaration must come first\n",
                            );
                            return Error::Invalid_Prolog;
                        }
                        seen_xml = true;
                        let e = parse_prologue(doc, t, opts);
                        if e != Error::None {
                            return e;
                        }
                    } else {
                        if !is_space(t.ch) && !starts_with(&t.src[t.offset..], b"?>") {
                            crate::tokenizer::error(
                                t,
                                t.offset,
                                "Expected whitespace or ?> after the processing instruction target\n",
                            );
                            return Error::Unexpected_Token;
                        }
                        let e = skip_pi(t);
                        if e != Error::None {
                            return e;
                        }
                    }
                } else {
                    crate::tokenizer::error(
                        t,
                        t.offset,
                        format!("Expected \"<?xml\", got \"<?{}\".", next.text).as_str(),
                    );
                    return Error::Unexpected_Token;
                }
            } else {
                crate::tokenizer::error(
                    t,
                    t.offset,
                    format!("Invalid Token after <: {:?}\n", open).as_str(),
                );
                return Error::Unexpected_Token;
            }
        } else if ch == -1 {
            break;
        } else {
            if depth == 0 {
                crate::tokenizer::error(t, t.offset, "Text outside the root element\n");
                return Error::Unexpected_Token;
            }
            let e = parse_body(doc, t, element, opts);
            if e != Error::None {
                return e;
            }
        }
    }
    if doc.element_count == 0 {
        crate::tokenizer::error(t, t.offset, "No root element\n");
        return Error::Premature_EOF;
    }
    if depth > 0 {
        crate::tokenizer::error(
            t,
            t.offset,
            format!(
                "Unclosed element: {}\n",
                doc.elements[element as usize].ident
            )
            .as_str(),
        );
        return Error::Premature_EOF;
    }
    if opts.flags.contains(Option_Flag::Must_Have_Prolog) && doc.prologue.is_empty() {
        return Error::No_Prolog;
    }
    if opts.flags.contains(Option_Flag::Must_Have_DocType) && doc.doctype.ident.is_empty() {
        return Error::No_DocType;
    }
    doc.elements.truncate(doc.element_count as usize);
    return Error::None;
}
