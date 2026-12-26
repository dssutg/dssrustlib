//! The parser checks well-formedness of names, declarations, comments, CDATA sections, processing instructions, references and the legal character range, and decodes bodies and attribute values per the specification.
//! The named entity table inlined privately in `entity` is derived from W3C `unicode.xml` and is Copyright David Carlisle 1999-2025 under the W3C Software Notice and License.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![warn(missing_docs)]

mod entity;
mod parser;
pub mod tokenizer;

use std::string::String;
use std::vec::Vec;

pub use parser::{load_from_file, parse_bytes, parse_string};
pub use tokenizer::{
    advance_rune, error, expect, init, is_letter, is_valid_identifier_rune, new, offset_to_pos,
    peek, peek_byte, scan, scan_comment, scan_identifier, scan_string, skip_cdata, skip_whitespace,
    Token, Token_Kind, Tokenizer, CDATA_END, CDATA_START, COMMENT_END, COMMENT_START,
};

/// Unicode replacement rune for invalid UTF-8 decoding.
pub(crate) const RUNE_ERROR: i32 = 0xfffd;
/// First byte requiring UTF-8 decoding.
pub(crate) const RUNE_SELF: u8 = 0x80;

/// Converts valid UTF-8 bytes to a `String`.
pub(crate) fn bytes_to_string(bytes: &[u8]) -> String {
    let owned = bytes.to_vec();
    let res = String::from_utf8(owned);
    match res {
        Ok(s) => return s,
        Err(_) => return String::from_utf8_lossy(bytes).to_string(),
    }
}

/// Source position reported with diagnostics.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pos {
    /// Source file name.
    pub file: String,
    /// Byte offset starting at 0.
    pub offset: i32,
    /// Line number starting at 1.
    pub line: i32,
    /// Column number starting at 1.
    pub column: i32,
}

/// Diagnostic callback boundary.
pub trait Error_Handler {
    /// Reports a message at a source position.
    fn handle(&mut self, pos: Pos, msg: &str);
}

/// Default handler printing diagnostics to stderr.
pub struct Default_Error_Handler;

impl Error_Handler for Default_Error_Handler {
    fn handle(&mut self, pos: Pos, msg: &str) {
        eprintln!("{}({}:{}) {}", pos.file, pos.line, pos.column, msg);
        return;
    }
}

/// Handler used by tests and callers that want no diagnostics.
pub struct Silent_Handler;

impl Error_Handler for Silent_Handler {
    fn handle(&mut self, _pos: Pos, _msg: &str) {
        return;
    }
}

/// Parser and writer error codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None,
    /// A token was not where the grammar expected one.
    Unexpected_Token,
    /// The input contains an invalid token or character.
    Invalid_Token,
    /// A file could not be read.
    File_Error,
    /// Input ended too early.
    Premature_EOF,
    /// A required XML declaration is missing.
    No_Prolog,
    /// The XML declaration is malformed or misplaced.
    Invalid_Prolog,
    /// More than one XML declaration was found.
    Too_Many_Prologs,
    /// A required DOCTYPE is missing.
    No_DocType,
    /// More than one DOCTYPE was found.
    Too_Many_DocTypes,
    /// A DOCTYPE appeared after elements.
    DocType_Must_Preceed_Elements,
    /// The root element does not match the DOCTYPE.
    Invalid_DocType,
    /// A tag or attribute value is malformed.
    Invalid_Tag_Value,
    /// A closing tag does not match the open element.
    Mismatched_Closing_Tag,
    /// A comment was not terminated.
    Unclosed_Comment,
    /// A comment contains an illegal `--` sequence.
    Invalid_Sequence_In_Comment,
    /// The XML version is unsupported.
    Unsupported_Version,
    /// An unsupported `<!...` construct was encountered.
    Unhandled_Bang,
    /// The same attribute name appeared twice.
    Duplicate_Attribute,
    /// Conflicting option flags were supplied.
    Conflicting_Options,
    /// Allocation failed (retained for API parity).
    Allocation_Failed,
    /// A named entity is unknown.
    Unknown_Entity,
}

/// Option flags accepted by [`Options`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Option_Flag {
    /// Parse in the caller's buffer instead of a copy.
    Input_May_Be_Modified = 0,
    /// Require an XML declaration.
    Must_Have_Prolog = 1,
    /// Require a DOCTYPE.
    Must_Have_DocType = 2,
    /// Intern comments in the document.
    Intern_Comments = 3,
    /// Return an error for unsupported constructs.
    Error_On_Unsupported = 4,
    /// Ignore unsupported constructs.
    Ignore_Unsupported = 5,
    /// Decode HTML/MathML/ISO entity names.
    Decode_SGML_Entities = 6,
    /// Keep comments inside tag bodies.
    Keep_Tag_Body_Comments = 7,
    /// Trim/collapse whitespace in bodies and attributes.
    Trim_Whitespace = 8,
}

impl Option_Flag {
    /// Alias for [`Option_Flag::Error_On_Unsupported`].
    pub const Error_on_Unsupported: Option_Flag = Option_Flag::Error_On_Unsupported;
}

/// Bit set of [`Option_Flag`] values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Option_Flags(pub u16);

impl Option_Flags {
    /// Empty flag set.
    pub const EMPTY: Option_Flags = Option_Flags(0);

    /// Builds a flag set from a slice of flags.
    pub fn new(flags: &[Option_Flag]) -> Option_Flags {
        let mut bits = 0u16;
        let mut i = 0usize;
        while i < flags.len() {
            bits |= 1u16 << (flags[i] as u16);
            i += 1;
        }
        return Option_Flags(bits);
    }

    /// Reports whether `flag` is present.
    pub fn contains(&self, flag: Option_Flag) -> bool {
        return (self.0 & (1u16 << (flag as u16))) != 0;
    }

    /// Adds `flag` to the set.
    pub fn insert(&mut self, flag: Option_Flag) {
        self.0 |= 1u16 << (flag as u16);
        return;
    }

    /// Removes `flag` from the set.
    pub fn remove(&mut self, flag: Option_Flag) {
        self.0 &= !(1u16 << (flag as u16));
        return;
    }

    /// Returns the raw bit mask.
    pub fn bits(&self) -> u16 {
        return self.0;
    }
}

/// Parser options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// Option flags.
    pub flags: Option_Flags,
    /// Required root/DOCTYPE identifier, or empty for none.
    pub expected_doctype: String,
}

/// Default parser options: ignore unsupported constructs.
pub fn default_options() -> Options {
    return Options {
        flags: Option_Flags::new(&[Option_Flag::Ignore_Unsupported]),
        expected_doctype: String::new(),
    };
}

/// Document text encoding recorded from the XML declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// No declaration or unrecognized encoding.
    Unknown,
    /// UTF-8 (the only supported input encoding).
    UTF_8,
    /// ISO 8859-1 (recorded only; input must still be UTF-8).
    ISO_8859_1,
}

impl Encoding {
    /// Alias for [`Encoding::ISO_8859_1`].
    pub const LATIN_1: Encoding = Encoding::ISO_8859_1;
}

/// Element identifier/index into [`Document::elements`].
pub type Element_ID = u32;

/// Kind of an [`Element`] entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element_Kind {
    /// A normal XML element.
    Element,
    /// An interned comment element.
    Comment,
}

impl Default for Element_Kind {
    fn default() -> Element_Kind {
        return Element_Kind::Element;
    }
}

/// Child value in an element body: text or a child element id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// Text value.
    String(String),
    /// Reference to a child element.
    Element_ID(Element_ID),
}

/// XML attribute key/value pair.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attribute {
    /// Attribute name.
    pub key: String,
    /// Attribute value.
    pub val: String,
}

/// List of attributes.
pub type Attributes = Vec<Attribute>;

/// DOCTYPE name and skipped remainder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DocType {
    /// Document type name.
    pub ident: String,
    /// Remainder of the DOCTYPE declaration (internal subset/external ID).
    pub rest: String,
}

/// Parsed XML element or interned comment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Element {
    /// Element name.
    pub ident: String,
    /// Body values.
    pub value: Vec<Value>,
    /// Attributes.
    pub attribs: Attributes,
    /// Element or comment kind.
    pub kind: Element_Kind,
    /// Parent element id.
    pub parent: Element_ID,
}

/// Parsed XML document.
#[derive(Clone, Debug)]
pub struct Document {
    /// Flat array of elements; id 0 is the root element when present.
    pub elements: Vec<Element>,
    /// Number of active elements.
    pub element_count: Element_ID,
    /// XML declaration attributes.
    pub prologue: Attributes,
    /// Recorded encoding.
    pub encoding: Encoding,
    /// DOCTYPE information.
    pub doctype: DocType,
    /// Pre-root comments when `.Intern_Comments` is set.
    pub comments: Vec<String>,
    /// Options used for the parse.
    pub options: Options,
    /// Owned input buffer when the parser made the copy.
    pub input: Vec<u8>,
}

impl Document {
    /// Creates an empty document with the given options.
    pub(crate) fn new(options: Options) -> Document {
        return Document {
            elements: Vec::new(),
            element_count: 0,
            prologue: Vec::new(),
            encoding: Encoding::Unknown,
            doctype: DocType::default(),
            comments: Vec::new(),
            options: options,
            input: Vec::new(),
        };
    }
}

/// Frees a document.
pub fn destroy(_doc: Option<Document>) {
    return;
}

/// Returns the encoding's display name used by diagnostics.
pub(crate) fn encoding_name(e: Encoding) -> &'static str {
    match e {
        Encoding::Unknown => return "Unknown",
        Encoding::UTF_8 => return "UTF_8",
        Encoding::ISO_8859_1 => return "ISO_8859_1",
    }
}

/// Finds the `nth` (zero-based) child element of `parent_id` named `ident`.
pub fn find_child_by_ident(
    doc: &Document,
    parent_id: Element_ID,
    ident: &str,
    nth: i32,
) -> (Element_ID, bool) {
    let tag = &doc.elements[parent_id as usize];
    let mut count = 0i32;
    let mut i = 0usize;
    while i < tag.value.len() {
        match &tag.value[i] {
            Value::String(_) => {}
            Value::Element_ID(child_id) => {
                let child = &doc.elements[*child_id as usize];
                if child.kind == Element_Kind::Element && child.ident == ident {
                    if count == nth {
                        return (*child_id, true);
                    }
                    count += 1;
                }
            }
        }
        i += 1;
    }
    return (0, false);
}

/// Finds an attribute value by key on `parent_id`.
pub fn find_attribute_val_by_key<'a>(
    doc: &'a Document,
    parent_id: Element_ID,
    key: &str,
) -> (&'a str, bool) {
    let tag = &doc.elements[parent_id as usize];
    let mut i = 0usize;
    while i < tag.attribs.len() {
        if tag.attribs[i].key == key {
            return (&tag.attribs[i].val, true);
        }
        i += 1;
    }
    return ("", false);
}

/// Minimal I/O error set for the debug printer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IO_Error {
    /// No error.
    None,
    /// The writer accepted only part of the output.
    Short_Write,
    /// Writing is unsupported.
    Unsupported,
}

/// Writer boundary used by [`print()`].
pub trait Writer {
    /// Writes bytes, returning bytes accepted and an error status.
    fn write(&mut self, p: &[u8]) -> (usize, IO_Error);
}

/// Writes one string, accumulating `written`.
fn write_str(writer: &mut dyn Writer, written: &mut usize, s: &str) -> IO_Error {
    let res = writer.write(s.as_bytes());
    *written += res.0;
    return res.1;
}

/// Writes all `parts`, stopping on the first error.
fn write_strings(writer: &mut dyn Writer, written: &mut usize, parts: &[&str]) -> IO_Error {
    let mut i = 0usize;
    while i < parts.len() {
        let e = write_str(writer, written, parts[i]);
        if e != IO_Error::None {
            return e;
        }
        i += 1;
    }
    return IO_Error::None;
}

///
fn print_tab(writer: &mut dyn Writer, written: &mut usize, indent: usize) -> IO_Error {
    let mut i = 0usize;
    while i <= indent {
        let e = write_str(writer, written, "\t");
        if e != IO_Error::None {
            return e;
        }
        i += 1;
    }
    return IO_Error::None;
}

/// Prints an element subtree for debugging.
pub fn print_element(
    writer: &mut dyn Writer,
    doc: &Document,
    element_id: Element_ID,
    indent: usize,
) -> (usize, IO_Error) {
    let mut written = 0usize;
    let e = print_tab(writer, &mut written, indent);
    if e != IO_Error::None {
        return (written, e);
    }
    let element = &doc.elements[element_id as usize];
    if element.kind == Element_Kind::Element {
        let e = write_strings(writer, &mut written, &["<", &element.ident, ">\n"]);
        if e != IO_Error::None {
            return (written, e);
        }
        let mut i = 0usize;
        while i < element.value.len() {
            match &element.value[i] {
                Value::String(v) => {
                    let e = print_tab(writer, &mut written, indent + 1);
                    if e != IO_Error::None {
                        return (written, e);
                    }
                    let e = write_strings(writer, &mut written, &["[Value] ", v, "\n"]);
                    if e != IO_Error::None {
                        return (written, e);
                    }
                }
                Value::Element_ID(id) => {
                    let res = print_element(writer, doc, *id, indent + 1);
                    written += res.0;
                    if res.1 != IO_Error::None {
                        return (written, res.1);
                    }
                }
            }
            i += 1;
        }
        let mut ai = 0usize;
        while ai < element.attribs.len() {
            let attr = &element.attribs[ai];
            let e = print_tab(writer, &mut written, indent + 1);
            if e != IO_Error::None {
                return (written, e);
            }
            let e = write_strings(
                writer,
                &mut written,
                &["[Attr] ", &attr.key, ": ", &attr.val, "\n"],
            );
            if e != IO_Error::None {
                return (written, e);
            }
            ai += 1;
        }
    } else if element.kind == Element_Kind::Comment {
        let e = write_str(writer, &mut written, "[COMMENT] ");
        if e != IO_Error::None {
            return (written, e);
        }
        let mut i = 0usize;
        while i < element.value.len() {
            match &element.value[i] {
                Value::String(text) => {
                    let e = write_str(writer, &mut written, text);
                    if e != IO_Error::None {
                        return (written, e);
                    }
                }
                Value::Element_ID(_) => {}
            }
            i += 1;
        }
        let e = write_str(writer, &mut written, "\n");
        if e != IO_Error::None {
            return (written, e);
        }
    }
    return (written, IO_Error::None);
}

/// Prints a document tree for debugging.
pub fn print(writer: &mut dyn Writer, doc: Option<&Document>) -> (usize, IO_Error) {
    let mut written = 0usize;
    let d = match doc {
        Some(v) => v,
        None => return (0, IO_Error::None),
    };
    let mut e = write_str(writer, &mut written, "[XML Prolog]\n");
    if e != IO_Error::None {
        return (written, e);
    }
    let mut i = 0usize;
    while i < d.prologue.len() {
        let attr = &d.prologue[i];
        e = write_strings(
            writer,
            &mut written,
            &["\t", &attr.key, ": ", &attr.val, "\n"],
        );
        if e != IO_Error::None {
            return (written, e);
        }
        i += 1;
    }
    e = write_strings(
        writer,
        &mut written,
        &["[Encoding] ", encoding_name(d.encoding), "\n"],
    );
    if e != IO_Error::None {
        return (written, e);
    }
    if !d.doctype.ident.is_empty() {
        e = write_strings(
            writer,
            &mut written,
            &["[DOCTYPE]  ", &d.doctype.ident, "\n"],
        );
        if e != IO_Error::None {
            return (written, e);
        }
        if !d.doctype.rest.is_empty() {
            e = write_strings(writer, &mut written, &["\t", &d.doctype.rest, "\n"]);
            if e != IO_Error::None {
                return (written, e);
            }
        }
    }
    i = 0;
    while i < d.comments.len() {
        e = write_strings(
            writer,
            &mut written,
            &["[Pre-root comment]  ", &d.comments[i], "\n"],
        );
        if e != IO_Error::None {
            return (written, e);
        }
        i += 1;
    }
    if !d.elements.is_empty() {
        e = write_str(writer, &mut written, " --- \n");
        if e != IO_Error::None {
            return (written, e);
        }
        let res = print_element(writer, d, 0, 0);
        written += res.0;
        if res.1 != IO_Error::None {
            return (written, res.1);
        }
        e = write_str(writer, &mut written, " --- \n");
        if e != IO_Error::None {
            return (written, e);
        }
    }
    return (written, IO_Error::None);
}

#[cfg(test)]
mod xml_test;
