//! The reader is zero-copy over the input; the writer builds an owned [Value] tree and encodes it canonically.

use crate::x509::time::{self, Time};

/// Class is the tag class from the identifier octet (X.690 8.1.2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Universal class.
    Universal = 0,
    /// Application class.
    Application = 1,
    /// Context-specific class.
    Context_Specific = 2,
    /// Private class.
    Private = 3,
}

/// Tag_Number enumerates the UNIVERSAL tag numbers relevant to DER/PKIX.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag_Number {
    /// BOOLEAN.
    Boolean = 1,
    /// INTEGER.
    Integer = 2,
    /// BIT STRING.
    Bit_String = 3,
    /// OCTET STRING.
    Octet_String = 4,
    /// NULL.
    Null = 5,
    /// OBJECT IDENTIFIER.
    Object_Identifier = 6,
    /// ENUMERATED.
    Enumerated = 10,
    /// UTF8String.
    UTF8_String = 12,
    /// SEQUENCE.
    Sequence = 16,
    /// SET.
    Set = 17,
    /// NumericString.
    Numeric_String = 18,
    /// PrintableString.
    Printable_String = 19,
    /// TeletexString.
    Teletex_String = 20,
    /// IA5String.
    IA5_String = 22,
    /// UTCTime.
    UTC_Time = 23,
    /// GeneralizedTime.
    Generalized_Time = 24,
    /// VisibleString.
    Visible_String = 26,
    /// BMPString.
    BMP_String = 30,
}

/// Tag is a decoded DER tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tag {
    /// class is the tag class.
    pub class: Class,
    /// constructed is true for constructed tags.
    pub constructed: bool,
    /// number is the tag number (up to 30).
    pub number: u32,
}

/// Error is a DER reader/writer error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// None is success.
    None,
    /// Truncated input.
    Truncated,
    /// High-tag-number form is not supported.
    Invalid_Tag,
    /// Invalid or unsupported length encoding.
    Invalid_Length,
    /// A different tag than required was found.
    Unexpected_Tag,
    /// Invalid BOOLEAN content.
    Invalid_Boolean,
    /// Invalid INTEGER content.
    Invalid_Integer,
    /// INTEGER does not fit the requested integer type.
    Integer_Overflow,
    /// Negative INTEGER where an unsigned value was required.
    Negative_Integer,
    /// Invalid BIT STRING content.
    Invalid_Bit_String,
    /// Invalid NULL content.
    Invalid_Null,
    /// Invalid OBJECT IDENTIFIER content.
    Invalid_Object_Identifier,
    /// Invalid UTCTime/GeneralizedTime.
    Invalid_Time,
    /// Leftover bytes after a structure.
    Leftover_Bytes,
    /// OBJECT IDENTIFIER arc exceeds u64.
    Arc_Overflow,
    /// Allocation failed.
    Allocation_Failed,
    /// Destination buffer too small.
    Buffer_Too_Small,
}

/// universal builds a UNIVERSAL-class tag.
pub fn universal(number: Tag_Number, constructed: bool) -> Tag {
    return Tag {
        class: Class::Universal,
        constructed,
        number: number as u32,
    };
}

/// context_specific builds a CONTEXT-SPECIFIC-class tag.
pub fn context_specific(number: u32, constructed: bool) -> Tag {
    return Tag {
        class: Class::Context_Specific,
        constructed,
        number,
    };
}

/// Cursor is a position into DER input.
#[derive(Clone, Copy, Debug)]
pub struct Cursor<'a> {
    /// data is the complete input slice.
    pub data: &'a [u8],
    /// pos is the current byte offset.
    pub pos: usize,
}

/// cursor_init points a Cursor at `data` and rewinds it.
pub fn cursor_init<'a>(r: &mut Cursor<'a>, data: &'a [u8]) {
    r.data = data;
    r.pos = 0;
    return;
}

/// remaining returns the number of unconsumed bytes.
pub fn remaining(r: &Cursor<'_>) -> usize {
    return r.data.len() - r.pos;
}

/// is_empty reports whether the Cursor has been fully consumed.
pub fn is_empty(r: &Cursor<'_>) -> bool {
    return r.pos >= r.data.len();
}

/// done returns Leftover_Bytes if input remains.
pub fn done(r: &Cursor<'_>) -> Error {
    if r.pos < r.data.len() {
        return Error::Leftover_Bytes;
    }
    return Error::None;
}

fn read_tag(r: &mut Cursor<'_>) -> Result<Tag, Error> {
    if is_empty(r) {
        return Err(Error::Truncated);
    }
    let b = r.data[r.pos];
    r.pos += 1;
    if b & 0x1F == 0x1F {
        return Err(Error::Invalid_Tag);
    }
    let class = match b >> 6 {
        0 => Class::Universal,
        1 => Class::Application,
        2 => Class::Context_Specific,
        3 => Class::Private,
        _ => Class::Universal,
    };
    return Ok(Tag {
        class,
        constructed: b & 0x20 != 0,
        number: (b & 0x1F) as u32,
    });
}

fn read_length(r: &mut Cursor<'_>) -> Result<usize, Error> {
    if is_empty(r) {
        return Err(Error::Truncated);
    }
    let b = r.data[r.pos];
    r.pos += 1;
    if b & 0x80 == 0 {
        return Ok(b as usize);
    }
    let n = (b & 0x7F) as usize;
    if n == 0 {
        return Err(Error::Invalid_Length);
    }
    if n > 4 {
        return Err(Error::Invalid_Length);
    }
    if remaining(r) < n {
        return Err(Error::Truncated);
    }
    let mut value: u64 = 0;
    let mut i = 0usize;
    while i < n {
        value = (value << 8) | (r.data[r.pos + i] as u64);
        i += 1;
    }
    r.pos += n;
    if r.data[r.pos - n] == 0 || value < 0x80 {
        return Err(Error::Invalid_Length);
    }
    if value > usize::MAX as u64 {
        return Err(Error::Invalid_Length);
    }
    return Ok(value as usize);
}

/// read_any reads one complete TLV element of any tag.
pub fn read_any<'a>(r: &mut Cursor<'a>) -> Result<(Tag, &'a [u8]), Error> {
    let tag = match read_tag(r) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let length = match read_length(r) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if length > remaining(r) {
        return Err(Error::Truncated);
    }
    let content = &r.data[r.pos..r.pos + length];
    r.pos += length;
    return Ok((tag, content));
}

/// peek_tag decodes the next element's tag without consuming anything.
pub fn peek_tag(r: &Cursor<'_>) -> Result<Tag, Error> {
    let mut tmp = *r;
    return read_tag(&mut tmp);
}

/// skip consumes one complete element of any tag.
pub fn skip(r: &mut Cursor<'_>) -> Error {
    match read_any(r) {
        Ok(_) => return Error::None,
        Err(e) => return e,
    }
}

/// expect reads one element and requires its tag to match exactly.
pub fn expect<'a>(r: &mut Cursor<'a>, tag: Tag) -> Result<&'a [u8], Error> {
    let pair = match read_any(r) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let got = pair.0;
    let content = pair.1;
    if got != tag {
        return Err(Error::Unexpected_Tag);
    }
    return Ok(content);
}

fn enter<'a>(r: &mut Cursor<'a>, tag: Tag) -> Result<Cursor<'a>, Error> {
    let content = match expect(r, tag) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let mut inner = Cursor {
        data: content,
        pos: 0,
    };
    let _ = &mut inner;
    return Ok(Cursor {
        data: content,
        pos: 0,
    });
}

/// read_sequence enters a SEQUENCE, returning a sub-cursor over its content.
pub fn read_sequence<'a>(r: &mut Cursor<'a>) -> Result<Cursor<'a>, Error> {
    return enter(r, universal(Tag_Number::Sequence, true));
}

/// read_set enters a SET, returning a sub-cursor over its content.
pub fn read_set<'a>(r: &mut Cursor<'a>) -> Result<Cursor<'a>, Error> {
    return enter(r, universal(Tag_Number::Set, true));
}

/// read_explicit handles `[number] EXPLICIT ... OPTIONAL`.
pub fn read_explicit<'a>(r: &mut Cursor<'a>, number: u32) -> Result<(Cursor<'a>, bool), Error> {
    if is_empty(r) {
        return Ok((
            Cursor {
                data: r.data,
                pos: r.pos,
            },
            false,
        ));
    }
    let tag = match peek_tag(r) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if tag != context_specific(number, true) {
        return Ok((
            Cursor {
                data: r.data,
                pos: r.pos,
            },
            false,
        ));
    }
    let inner = match enter(r, tag) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    return Ok((inner, true));
}

/// read_boolean reads a DER BOOLEAN.
pub fn read_boolean(r: &mut Cursor<'_>) -> Result<bool, Error> {
    let content = match expect(r, universal(Tag_Number::Boolean, false)) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if content.len() != 1 {
        return Err(Error::Invalid_Boolean);
    }
    if content[0] == 0x00 {
        return Ok(false);
    }
    if content[0] == 0xFF {
        return Ok(true);
    }
    return Err(Error::Invalid_Boolean);
}

fn check_integer(content: &[u8]) -> Error {
    if content.is_empty() {
        return Error::Invalid_Integer;
    }
    if content.len() == 1 {
        return Error::None;
    }
    if content[0] == 0x00 && content[1] & 0x80 == 0 {
        return Error::Invalid_Integer;
    }
    if content[0] == 0xFF && content[1] & 0x80 != 0 {
        return Error::Invalid_Integer;
    }
    return Error::None;
}

/// read_integer_bytes reads an INTEGER and returns its validated content octets.
pub fn read_integer_bytes<'a>(r: &mut Cursor<'a>) -> Result<&'a [u8], Error> {
    let content = match expect(r, universal(Tag_Number::Integer, false)) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let e = check_integer(content);
    if e != Error::None {
        return Err(e);
    }
    return Ok(content);
}

/// read_i64 reads an INTEGER that must fit in an i64.
pub fn read_i64(r: &mut Cursor<'_>) -> Result<i64, Error> {
    let content = match read_integer_bytes(r) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if content.len() > 8 {
        return Err(Error::Integer_Overflow);
    }
    let mut value: i64 = 0;
    if content[0] & 0x80 != 0 {
        value = -1;
    }
    let mut i = 0usize;
    while i < content.len() {
        value = (value << 8) | (content[i] as i64);
        i += 1;
    }
    return Ok(value);
}

/// read_unsigned_integer_bytes reads a non-negative INTEGER and strips any leading 0x00 sign octet from the returned magnitude.
pub fn read_unsigned_integer_bytes<'a>(r: &mut Cursor<'a>) -> Result<&'a [u8], Error> {
    let content = match read_integer_bytes(r) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if content[0] & 0x80 != 0 {
        return Err(Error::Negative_Integer);
    }
    if content.len() > 1 && content[0] == 0x00 {
        return Ok(&content[1..]);
    }
    return Ok(content);
}

/// read_bit_string reads a BIT STRING, returning payload octets and unused bits.
pub fn read_bit_string<'a>(r: &mut Cursor<'a>) -> Result<(&'a [u8], usize), Error> {
    let content = match expect(r, universal(Tag_Number::Bit_String, false)) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if content.is_empty() {
        return Err(Error::Invalid_Bit_String);
    }
    let unused = content[0] as usize;
    let bits = &content[1..];
    if unused > 7 {
        return Err(Error::Invalid_Bit_String);
    }
    if bits.is_empty() && unused != 0 {
        return Err(Error::Invalid_Bit_String);
    }
    if unused > 0 {
        let mask = (1u8 << unused) - 1;
        if bits[bits.len() - 1] & mask != 0 {
            return Err(Error::Invalid_Bit_String);
        }
    }
    return Ok((bits, unused));
}

/// read_bit_string_octets reads a BIT STRING with no unused bits.
pub fn read_bit_string_octets<'a>(r: &mut Cursor<'a>) -> Result<&'a [u8], Error> {
    let pair = match read_bit_string(r) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let bits = pair.0;
    let unused = pair.1;
    if unused != 0 {
        return Err(Error::Invalid_Bit_String);
    }
    return Ok(bits);
}

/// read_octet_string reads an OCTET STRING.
pub fn read_octet_string<'a>(r: &mut Cursor<'a>) -> Result<&'a [u8], Error> {
    return expect(r, universal(Tag_Number::Octet_String, false));
}

/// read_null reads a NULL.
pub fn read_null(r: &mut Cursor<'_>) -> Error {
    match expect(r, universal(Tag_Number::Null, false)) {
        Ok(content) => {
            if !content.is_empty() {
                return Error::Invalid_Null;
            }
            return Error::None;
        }
        Err(e) => return e,
    }
}

fn check_oid(raw: &[u8]) -> Error {
    if raw.is_empty() {
        return Error::Invalid_Object_Identifier;
    }
    let mut expect_start = true;
    let mut i = 0usize;
    while i < raw.len() {
        let b = raw[i];
        if expect_start && b == 0x80 {
            return Error::Invalid_Object_Identifier;
        }
        expect_start = b & 0x80 == 0;
        i += 1;
    }
    if !expect_start {
        return Error::Invalid_Object_Identifier;
    }
    return Error::None;
}

/// read_oid reads an OBJECT IDENTIFIER and returns its content octets.
pub fn read_oid<'a>(r: &mut Cursor<'a>) -> Result<&'a [u8], Error> {
    let raw = match expect(r, universal(Tag_Number::Object_Identifier, false)) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let e = check_oid(raw);
    if e != Error::None {
        return Err(e);
    }
    return Ok(raw);
}

fn time_from_unix(secs: i64) -> Time {
    const NS_PER_SEC: i64 = 1_000_000_000;
    if secs > i64::MAX / NS_PER_SEC {
        return Time { nsec: i64::MAX };
    }
    if secs < i64::MIN / NS_PER_SEC {
        return Time { nsec: i64::MIN };
    }
    return Time {
        nsec: secs.wrapping_mul(NS_PER_SEC),
    };
}

fn two_digits(b: &[u8]) -> Option<(i64, bool)> {
    if b.len() < 2 {
        return Some((0, false));
    }
    if b[0] < b'0' || b[0] > b'9' || b[1] < b'0' || b[1] > b'9' {
        return Some((0, false));
    }
    return Some(((b[0] - b'0') as i64 * 10 + (b[1] - b'0') as i64, true));
}

fn unix_from_fields(year: i64, fields: &[u8]) -> Result<i64, Error> {
    if fields.len() < 10 {
        return Err(Error::Invalid_Time);
    }
    let mo = two_digits(&fields[0..2]);
    let da = two_digits(&fields[2..4]);
    let ho = two_digits(&fields[4..6]);
    let mi = two_digits(&fields[6..8]);
    let se = two_digits(&fields[8..10]);
    let month: i64;
    let day: i64;
    let hour: i64;
    let minute: i64;
    let second: i64;
    match mo {
        Some(v) => {
            if !v.1 {
                return Err(Error::Invalid_Time);
            }
            month = v.0;
        }
        None => return Err(Error::Invalid_Time),
    }
    match da {
        Some(v) => {
            if !v.1 {
                return Err(Error::Invalid_Time);
            }
            day = v.0;
        }
        None => return Err(Error::Invalid_Time),
    }
    match ho {
        Some(v) => {
            if !v.1 {
                return Err(Error::Invalid_Time);
            }
            hour = v.0;
        }
        None => return Err(Error::Invalid_Time),
    }
    match mi {
        Some(v) => {
            if !v.1 {
                return Err(Error::Invalid_Time);
            }
            minute = v.0;
        }
        None => return Err(Error::Invalid_Time),
    }
    match se {
        Some(v) => {
            if !v.1 {
                return Err(Error::Invalid_Time);
            }
            second = v.0;
        }
        None => return Err(Error::Invalid_Time),
    }
    if !time::validate_date(year, month, day) || !time::validate_time(hour, minute, second) {
        return Err(Error::Invalid_Time);
    }
    let days = time::days_from_civil(year, month, day);
    return Ok(days * 86_400 + hour * 3600 + minute * 60 + second);
}

/// read_utc_time reads a UTCTime in the RFC 5280 DER profile.
pub fn read_utc_time(r: &mut Cursor<'_>) -> Result<Time, Error> {
    let content = match expect(r, universal(Tag_Number::UTC_Time, false)) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if content.len() != 13 || content[12] != b'Z' {
        return Err(Error::Invalid_Time);
    }
    let yy_opt = two_digits(&content[0..2]);
    let yy: i64;
    match yy_opt {
        Some(v) => {
            if !v.1 {
                return Err(Error::Invalid_Time);
            }
            yy = v.0;
        }
        None => return Err(Error::Invalid_Time),
    }
    let mut year = 2000 + yy;
    if yy >= 50 {
        year = 1900 + yy;
    }
    let secs = match unix_from_fields(year, &content[2..12]) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    return Ok(time_from_unix(secs));
}

/// read_generalized_time reads a GeneralizedTime in the RFC 5280 DER profile.
pub fn read_generalized_time(r: &mut Cursor<'_>) -> Result<Time, Error> {
    let content = match expect(r, universal(Tag_Number::Generalized_Time, false)) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if content.len() != 15 || content[14] != b'Z' {
        return Err(Error::Invalid_Time);
    }
    let hi_opt = two_digits(&content[0..2]);
    let lo_opt = two_digits(&content[2..4]);
    let hi: i64;
    let lo: i64;
    match hi_opt {
        Some(v) => {
            if !v.1 {
                return Err(Error::Invalid_Time);
            }
            hi = v.0;
        }
        None => return Err(Error::Invalid_Time),
    }
    match lo_opt {
        Some(v) => {
            if !v.1 {
                return Err(Error::Invalid_Time);
            }
            lo = v.0;
        }
        None => return Err(Error::Invalid_Time),
    }
    let secs = match unix_from_fields(hi * 100 + lo, &content[4..14]) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    return Ok(time_from_unix(secs));
}

/// read_time reads either UTCTime or GeneralizedTime.
pub fn read_time(r: &mut Cursor<'_>) -> Result<Time, Error> {
    let tag = match peek_tag(r) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if tag == universal(Tag_Number::Generalized_Time, false) {
        return read_generalized_time(r);
    }
    return read_utc_time(r);
}

fn oid_next_arc(
    raw: &[u8],
    pos: &mut usize,
    second: &mut Option<u64>,
) -> Result<Option<u64>, Error> {
    match second.take() {
        Some(v) => return Ok(Some(v)),
        None => {}
    }
    if *pos == raw.len() {
        return Ok(None);
    }
    let first = *pos == 0;
    let mut arc: u64 = 0;
    loop {
        let b = raw[*pos];
        *pos += 1;
        if arc > u64::MAX >> 7 {
            return Err(Error::Arc_Overflow);
        }
        arc = (arc << 7) | ((b & 0x7F) as u64);
        if b & 0x80 == 0 {
            break;
        }
    }
    if first {
        let mut arc1 = arc / 40;
        if arc1 > 2 {
            arc1 = 2;
        }
        *second = Some(arc - arc1 * 40);
        return Ok(Some(arc1));
    }
    return Ok(Some(arc));
}

/// oid_components decodes OID content octets into their integer arcs.
pub fn oid_components(raw: &[u8]) -> Result<Vec<u64>, Error> {
    let e = check_oid(raw);
    if e != Error::None {
        return Err(e);
    }
    let mut count = 1usize;
    let mut i = 0usize;
    while i < raw.len() {
        if raw[i] & 0x80 == 0 {
            count += 1;
        }
        i += 1;
    }
    let mut out = Vec::with_capacity(count);
    let mut pos = 0usize;
    let mut second: Option<u64> = None;
    loop {
        match oid_next_arc(raw, &mut pos, &mut second) {
            Ok(Some(arc)) => {
                out.push(arc);
            }
            Ok(None) => break,
            Err(err) => return Err(err),
        }
    }
    return Ok(out);
}

/// oid_to_string renders OID content octets in dotted-decimal form.
pub fn oid_to_string(raw: &[u8]) -> Result<String, Error> {
    let e = check_oid(raw);
    if e != Error::None {
        return Err(e);
    }
    let mut out = String::new();
    let mut pos = 0usize;
    let mut second: Option<u64> = None;
    let mut first_arc = true;
    loop {
        let arc_opt;
        match oid_next_arc(raw, &mut pos, &mut second) {
            Ok(v) => arc_opt = v,
            Err(err) => return Err(err),
        }
        let arc;
        match arc_opt {
            Some(v) => arc = v,
            None => break,
        }
        if !first_arc {
            out.push('.');
        }
        first_arc = false;
        out.push_str(&arc.to_string());
    }
    return Ok(out);
}

/// Value is a node in a to-be-encoded DER tree.
#[derive(Clone, Debug)]
pub enum Value {
    /// Primitive is a primitive value with exact content octets.
    Primitive { tag: Tag, content: Vec<u8> },
    /// Raw is a complete pre-encoded element emitted verbatim.
    Raw(Vec<u8>),
    /// Integer_Magnitude is an unsigned big-endian magnitude.
    Integer_Magnitude(Vec<u8>),
    /// Integer_Raw is already-validated two's-complement INTEGER content.
    Integer_Raw(Vec<u8>),
    /// Octet_String is an OCTET STRING with content octets.
    Octet_String(Vec<u8>),
    /// Octet_String_Wrap is an OCTET STRING wrapping children's DER.
    Octet_String_Wrap(Vec<Value>),
    /// Sequence is a SEQUENCE of child values.
    Sequence(Vec<Value>),
    /// Set is a SET of child values in given order.
    Set(Vec<Value>),
    /// Boolean is a BOOLEAN.
    Boolean(bool),
    /// Null is a NULL.
    Null,
    /// Object_Identifier is an OBJECT IDENTIFIER with content octets.
    Object_Identifier(Vec<u8>),
    /// Bit_String_Octets is a whole-octet BIT STRING payload.
    Bit_String_Octets(Vec<u8>),
    /// Bit_String_Wrap is a whole-octet BIT STRING wrapping children's DER.
    Bit_String_Wrap(Vec<Value>),
    /// Utc_Time is a UTCTime.
    Utc_Time(Time),
    /// Generalized_Time is a GeneralizedTime.
    Generalized_Time(Time),
    /// Time is a UTCTime or GeneralizedTime chosen by RFC 5280 range.
    Time(Time),
    /// Context_Primitive is a primitive context-specific value.
    Context_Primitive { number: u32, content: Vec<u8> },
    /// Context_Explicit is a constructed context-specific wrapper.
    Context_Explicit { number: u32, children: Vec<Value> },
}

/// primitive builds a primitive value with `tag` and exact content.
pub fn primitive(tag: Tag, content: &[u8]) -> Value {
    return Value::Primitive {
        tag,
        content: content.to_vec(),
    };
}

/// raw builds a value emitted verbatim as a complete element.
pub fn raw(encoded: &[u8]) -> Value {
    return Value::Raw(encoded.to_vec());
}

/// boolean builds a BOOLEAN.
pub fn boolean(v: bool) -> Value {
    return Value::Boolean(v);
}

/// integer_unsigned builds an INTEGER from an unsigned big-endian magnitude.
pub fn integer_unsigned(magnitude: &[u8]) -> Value {
    return Value::Integer_Magnitude(magnitude.to_vec());
}

/// integer_raw builds an INTEGER from already-minimal two's-complement content.
pub fn integer_raw(content: &[u8]) -> Value {
    return Value::Integer_Raw(content.to_vec());
}

/// octet_string builds an OCTET STRING.
pub fn octet_string(content: &[u8]) -> Value {
    return Value::Octet_String(content.to_vec());
}

/// octet_string_wrap builds an OCTET STRING wrapping the DER of `children`.
pub fn octet_string_wrap(children: &[Value]) -> Value {
    return Value::Octet_String_Wrap(children.to_vec());
}

/// sequence builds a SEQUENCE from its child values.
pub fn sequence(children: &[Value]) -> Value {
    return Value::Sequence(children.to_vec());
}

/// set builds a SET from its child values in the given order.
pub fn set(children: &[Value]) -> Value {
    return Value::Set(children.to_vec());
}

fn der_less(a: &[u8], b: &[u8]) -> bool {
    let n = std::cmp::min(a.len(), b.len());
    let mut i = 0usize;
    while i < n {
        if a[i] != b[i] {
            return a[i] < b[i];
        }
        i += 1;
    }
    if a.len() < b.len() {
        i = n;
        while i < b.len() {
            if b[i] != 0 {
                return true;
            }
            i += 1;
        }
        return false;
    }
    i = n;
    while i < a.len() {
        if a[i] != 0 {
            return false;
        }
        i += 1;
    }
    return false;
}

/// set_of builds a DER SET OF whose children are sorted canonically.
pub fn set_of(mut children: Vec<Value>) -> Result<Value, Error> {
    let n = children.len();
    if n <= 1 {
        return Ok(Value::Set(children));
    }
    let mut encs: Vec<Vec<u8>> = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        let enc = match marshal(&children[i]) {
            Ok(v) => v,
            Err(e) => return Err(e),
        };
        encs.push(enc);
        i += 1;
    }
    i = 1;
    while i < n {
        let mut j = i;
        while j > 0 && der_less(&encs[j], &encs[j - 1]) {
            let tmp_e = encs[j].clone();
            encs[j] = encs[j - 1].clone();
            encs[j - 1] = tmp_e;
            let tmp_v = children[j].clone();
            children[j] = children[j - 1].clone();
            children[j - 1] = tmp_v;
            j -= 1;
        }
        i += 1;
    }
    return Ok(Value::Set(children));
}

/// null builds a NULL value.
pub fn null() -> Value {
    return Value::Null;
}

/// object_identifier builds an OBJECT IDENTIFIER from content octets.
pub fn object_identifier(content: &[u8]) -> Value {
    return Value::Object_Identifier(content.to_vec());
}

/// bit_string_octets builds a whole-octet BIT STRING.
pub fn bit_string_octets(payload: &[u8]) -> Value {
    return Value::Bit_String_Octets(payload.to_vec());
}

/// bit_string_wrap builds a whole-octet BIT STRING wrapping children's DER.
pub fn bit_string_wrap(children: &[Value]) -> Value {
    return Value::Bit_String_Wrap(children.to_vec());
}

/// utc_time builds a UTCTime.
pub fn utc_time(at: Time) -> Value {
    return Value::Utc_Time(at);
}

/// generalized_time builds a GeneralizedTime.
pub fn generalized_time(at: Time) -> Value {
    return Value::Generalized_Time(at);
}

fn utc_time_holds(at: Time) -> bool {
    match time::time_to_datetime(at) {
        Some(c) => {
            if c.year >= 1950 && c.year <= 2049 {
                return true;
            }
            return false;
        }
        None => return false,
    }
}

/// time builds a UTCTime or GeneralizedTime per the RFC 5280 profile.
pub fn time(at: Time) -> Value {
    if utc_time_holds(at) {
        return utc_time(at);
    }
    return generalized_time(at);
}

/// context_primitive builds a primitive context-specific value.
pub fn context_primitive(number: u32, content: &[u8]) -> Value {
    return Value::Context_Primitive {
        number,
        content: content.to_vec(),
    };
}

/// context_explicit builds a constructed context-specific wrapper.
pub fn context_explicit(number: u32, children: &[Value]) -> Value {
    return Value::Context_Explicit {
        number,
        children: children.to_vec(),
    };
}

fn int_shape(mag: &[u8]) -> (usize, bool) {
    let mut start = 0usize;
    while start < mag.len() && mag[start] == 0x00 {
        start += 1;
    }
    if start == mag.len() {
        return (start, false);
    }
    return (start, mag[start] & 0x80 != 0);
}

fn length_len(length: u64) -> usize {
    if length < 0x80 {
        return 1;
    }
    let mut n = 1usize;
    let mut v = length;
    while v > 0 {
        v >>= 8;
        n += 1;
    }
    return n;
}

fn write_length(dst: &mut [u8], length: usize) -> usize {
    if length < 0x80 {
        dst[0] = length as u8;
        return 1;
    }
    let nbytes = length_len(length as u64) - 1;
    dst[0] = 0x80 | (nbytes as u8);
    let mut i = 0usize;
    while i < nbytes {
        dst[1 + i] = ((length >> (8 * (nbytes - 1 - i))) & 0xff) as u8;
        i += 1;
    }
    return 1 + nbytes;
}

fn tag_byte(tag: Tag) -> u8 {
    let mut b = (tag.class as u8) << 6;
    if tag.constructed {
        b |= 0x20;
    }
    b |= (tag.number & 0x1F) as u8;
    return b;
}

fn time_content_len(tag: Tag) -> usize {
    if tag.number == Tag_Number::Generalized_Time as u32 {
        return 15;
    }
    return 13;
}

fn write_digits(dst: &mut [u8], value: i64, width: usize) -> usize {
    let mut x = value;
    let mut i = width;
    while i > 0 {
        i -= 1;
        dst[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    return width;
}

fn format_time(dst: &mut [u8], at: Time, generalized: bool) -> Result<usize, Error> {
    let c_opt = time::time_to_datetime(at);
    let c;
    match c_opt {
        Some(v) => c = v,
        None => return Err(Error::Invalid_Time),
    }
    let mut p = 0usize;
    if generalized {
        p += write_digits(&mut dst[p..], c.year, 4);
    } else {
        p += write_digits(&mut dst[p..], c.year % 100, 2);
    }
    p += write_digits(&mut dst[p..], c.month as i64, 2);
    p += write_digits(&mut dst[p..], c.day as i64, 2);
    p += write_digits(&mut dst[p..], c.hour, 2);
    p += write_digits(&mut dst[p..], c.minute, 2);
    p += write_digits(&mut dst[p..], c.second, 2);
    dst[p] = b'Z';
    p += 1;
    return Ok(p);
}

fn measure_children(children: &[Value]) -> Result<usize, Error> {
    let mut clen = 0usize;
    let mut i = 0usize;
    while i < children.len() {
        let cn = match measure(&children[i]) {
            Ok(v) => v,
            Err(e) => return Err(e),
        };
        clen += cn;
        if clen as u64 > u32::MAX as u64 {
            return Err(Error::Invalid_Length);
        }
        i += 1;
    }
    return Ok(clen);
}

fn measure(v: &Value) -> Result<usize, Error> {
    match v {
        Value::Raw(content) => return Ok(content.len()),
        Value::Primitive { tag, content } => {
            if tag.number > 30 {
                return Err(Error::Invalid_Tag);
            }
            let clen = content.len();
            if clen as u64 > u32::MAX as u64 {
                return Err(Error::Invalid_Length);
            }
            let total = clen + 1 + length_len(clen as u64);
            return Ok(total);
        }
        Value::Integer_Magnitude(mag) => {
            let (start, pad) = int_shape(mag);
            let mut clen: usize;
            if start == mag.len() {
                clen = 1;
            } else {
                clen = mag.len() - start;
                if pad {
                    clen += 1;
                }
            }
            if clen as u64 > u32::MAX as u64 {
                return Err(Error::Invalid_Length);
            }
            let total = clen + 1 + length_len(clen as u64);
            return Ok(total);
        }
        Value::Integer_Raw(content) => {
            let clen = content.len();
            let total = clen + 1 + length_len(clen as u64);
            return Ok(total);
        }
        Value::Octet_String(content) => {
            let clen = content.len();
            let total = clen + 1 + length_len(clen as u64);
            return Ok(total);
        }
        Value::Octet_String_Wrap(children) => {
            let clen = match measure_children(children) {
                Ok(v) => v,
                Err(e) => return Err(e),
            };
            return Ok(clen + 1 + length_len(clen as u64));
        }
        Value::Sequence(children) => {
            let clen = match measure_children(children) {
                Ok(v) => v,
                Err(e) => return Err(e),
            };
            return Ok(clen + 1 + length_len(clen as u64));
        }
        Value::Set(children) => {
            let clen = match measure_children(children) {
                Ok(v) => v,
                Err(e) => return Err(e),
            };
            return Ok(clen + 1 + length_len(clen as u64));
        }
        Value::Boolean(_) => {
            return Ok(1 + 1 + 1);
        }
        Value::Null => {
            return Ok(2);
        }
        Value::Object_Identifier(content) => {
            let clen = content.len();
            let total = clen + 1 + length_len(clen as u64);
            return Ok(total);
        }
        Value::Bit_String_Octets(content) => {
            let clen = 1 + content.len();
            let total = clen + 1 + length_len(clen as u64);
            return Ok(total);
        }
        Value::Bit_String_Wrap(children) => {
            let inner = match measure_children(children) {
                Ok(v) => v,
                Err(e) => return Err(e),
            };
            let clen = 1 + inner;
            return Ok(clen + 1 + length_len(clen as u64));
        }
        Value::Utc_Time(at) => {
            if !utc_time_holds(*at) {
                return Err(Error::Invalid_Time);
            }
            let clen = 13usize;
            return Ok(clen + 1 + length_len(clen as u64));
        }
        Value::Generalized_Time(_) => {
            let clen = 15usize;
            return Ok(clen + 1 + length_len(clen as u64));
        }
        Value::Time(at) => {
            let clen = if utc_time_holds(*at) {
                13usize
            } else {
                15usize
            };
            return Ok(clen + 1 + length_len(clen as u64));
        }
        Value::Context_Primitive { number: _, content } => {
            let clen = content.len();
            if clen as u64 > u32::MAX as u64 {
                return Err(Error::Invalid_Length);
            }
            return Ok(clen + 1 + length_len(clen as u64));
        }
        Value::Context_Explicit {
            number: _,
            children,
        } => {
            let clen = match measure_children(children) {
                Ok(v) => v,
                Err(e) => return Err(e),
            };
            return Ok(clen + 1 + length_len(clen as u64));
        }
    }
}

fn emit(v: &Value, dst: &mut [u8]) -> Result<usize, Error> {
    let is_raw = match v {
        Value::Raw(content) => {
            let n = content.len();
            let total = dst.len();
            dst[total - n..].copy_from_slice(content);
            return Ok(n);
        }
        Value::Primitive { tag: _, content: _ } => false,
        Value::Integer_Magnitude(_) => false,
        Value::Integer_Raw(_) => false,
        Value::Octet_String(_) => false,
        Value::Octet_String_Wrap(_) => false,
        Value::Sequence(_) => false,
        Value::Set(_) => false,
        Value::Boolean(_) => false,
        Value::Null => false,
        Value::Object_Identifier(_) => false,
        Value::Bit_String_Octets(_) => false,
        Value::Bit_String_Wrap(_) => false,
        Value::Utc_Time(_) => false,
        Value::Generalized_Time(_) => false,
        Value::Time(_) => false,
        Value::Context_Primitive {
            number: _,
            content: _,
        } => false,
        Value::Context_Explicit {
            number: _,
            children: _,
        } => false,
    };
    let _ = is_raw;
    let mut end = dst.len();
    let mut clen: usize;
    let tag: Tag;
    match v {
        Value::Primitive { tag: t, content } => {
            let n = content.len();
            end -= n;
            dst[end..end + n].copy_from_slice(content);
            clen = n;
            tag = *t;
        }
        Value::Integer_Magnitude(mag) => {
            let (start, pad) = int_shape(mag);
            tag = universal(Tag_Number::Integer, false);
            if start == mag.len() {
                end -= 1;
                dst[end] = 0x00;
                clen = 1;
            } else {
                let body = &mag[start..];
                let n = body.len();
                end -= n;
                dst[end..end + n].copy_from_slice(body);
                clen = n;
                if pad {
                    end -= 1;
                    dst[end] = 0x00;
                    clen += 1;
                }
            }
        }
        Value::Integer_Raw(content) => {
            let n = content.len();
            end -= n;
            dst[end..end + n].copy_from_slice(content);
            clen = n;
            tag = universal(Tag_Number::Integer, false);
        }
        Value::Octet_String(content) => {
            let n = content.len();
            end -= n;
            dst[end..end + n].copy_from_slice(content);
            clen = n;
            tag = universal(Tag_Number::Octet_String, false);
        }
        Value::Octet_String_Wrap(children)
        | Value::Sequence(children)
        | Value::Set(children)
        | Value::Bit_String_Wrap(children)
        | Value::Context_Explicit {
            number: _,
            children,
        } => {
            let start_end = end;
            let mut i = children.len();
            while i > 0 {
                i -= 1;
                let cn = match emit(&children[i], &mut dst[..end]) {
                    Ok(v) => v,
                    Err(e) => return Err(e),
                };
                end -= cn;
            }
            if matches!(v, Value::Bit_String_Wrap(_)) {
                end -= 1;
                dst[end] = 0x00;
            }
            clen = start_end - end;
            match v {
                Value::Octet_String_Wrap(_) => tag = universal(Tag_Number::Octet_String, false),
                Value::Sequence(_) => tag = universal(Tag_Number::Sequence, true),
                Value::Set(_) => tag = universal(Tag_Number::Set, true),
                Value::Bit_String_Wrap(_) => tag = universal(Tag_Number::Bit_String, false),
                Value::Context_Explicit {
                    number,
                    children: _,
                } => {
                    tag = context_specific(*number, true);
                }
                _ => tag = universal(Tag_Number::Null, false),
            }
        }
        Value::Boolean(b) => {
            end -= 1;
            dst[end] = if *b { 0xFF } else { 0x00 };
            clen = 1;
            tag = universal(Tag_Number::Boolean, false);
        }
        Value::Null => {
            clen = 0;
            tag = universal(Tag_Number::Null, false);
        }
        Value::Object_Identifier(content) => {
            let n = content.len();
            end -= n;
            dst[end..end + n].copy_from_slice(content);
            clen = n;
            tag = universal(Tag_Number::Object_Identifier, false);
        }
        Value::Bit_String_Octets(content) => {
            let n = content.len();
            end -= n;
            dst[end..end + n].copy_from_slice(content);
            end -= 1;
            dst[end] = 0x00;
            clen = n + 1;
            tag = universal(Tag_Number::Bit_String, false);
        }
        Value::Utc_Time(at) => {
            let mut tmp = [0u8; 15];
            let n = match format_time(&mut tmp, *at, false) {
                Ok(v) => v,
                Err(e) => return Err(e),
            };
            end -= n;
            dst[end..end + n].copy_from_slice(&tmp[..n]);
            clen = n;
            tag = universal(Tag_Number::UTC_Time, false);
        }
        Value::Generalized_Time(at) => {
            let mut tmp = [0u8; 15];
            let n = match format_time(&mut tmp, *at, true) {
                Ok(v) => v,
                Err(e) => return Err(e),
            };
            end -= n;
            dst[end..end + n].copy_from_slice(&tmp[..n]);
            clen = n;
            tag = universal(Tag_Number::Generalized_Time, false);
        }
        Value::Time(at) => {
            let gen = !utc_time_holds(*at);
            let mut tmp = [0u8; 15];
            let n = match format_time(&mut tmp, *at, gen) {
                Ok(v) => v,
                Err(e) => return Err(e),
            };
            end -= n;
            dst[end..end + n].copy_from_slice(&tmp[..n]);
            clen = n;
            if gen {
                tag = universal(Tag_Number::Generalized_Time, false);
            } else {
                tag = universal(Tag_Number::UTC_Time, false);
            }
        }
        Value::Context_Primitive { number, content } => {
            let n = content.len();
            end -= n;
            dst[end..end + n].copy_from_slice(content);
            clen = n;
            tag = context_specific(*number, false);
        }
        Value::Raw(_) => {
            return Ok(0);
        }
    }
    let mut len_buf = [0u8; 9];
    let lw = write_length(&mut len_buf, clen);
    end -= lw;
    dst[end..end + lw].copy_from_slice(&len_buf[..lw]);
    end -= 1;
    dst[end] = tag_byte(tag);
    return Ok(dst.len() - end);
}

/// encoded_len returns the encoded length of `v`.
pub fn encoded_len(v: &Value) -> Result<usize, Error> {
    return measure(v);
}

/// encode writes the DER encoding of `v` into `dst`.
pub fn encode(v: &Value, dst: &mut [u8]) -> Result<usize, Error> {
    let need = match measure(v) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if dst.len() < need {
        return Err(Error::Buffer_Too_Small);
    }
    // Measure gives exact size; emit from the tail of the exact region.
    let n = match emit(v, &mut dst[..need]) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    return Ok(n);
}

/// marshal encodes `v` into a freshly allocated slice.
pub fn marshal(v: &Value) -> Result<Vec<u8>, Error> {
    let n = match measure(v) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let mut buf = vec![0u8; n];
    let written = match emit(v, &mut buf) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if written != n {
        return Err(Error::Invalid_Length);
    }
    return Ok(buf);
}
