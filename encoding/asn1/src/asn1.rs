//! Strict DER reader and writer bodies.

use crate::time as time_support;
use crate::Time;

/// The tag class from the identifier octet (X.690 section 8.1.2.2).
#[repr(u8)]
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

/// UNIVERSAL tag numbers relevant to DER as used by PKIX.
/// Context-specific tags carry their number directly in [`Tag::number`].
#[repr(u32)]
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

/// A decoded identifier octet; tag numbers above 30 are not read or written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tag {
    /// Tag class.
    pub class: Class,
    /// Whether the constructed bit is set.
    pub constructed: bool,
    /// Tag number (0..=30 on the wire).
    pub number: u32,
}

/// The result code returned by the DER reader and writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None,
    /// The element (or its header) extends past the end of the input.
    Truncated,
    /// A tag number above 30 (the high-tag-number form).
    Invalid_Tag,
    /// Indefinite length, non-minimal length encoding, or a length beyond the supported limit.
    Invalid_Length,
    /// An `expect_*`/`read_*` function found a different tag than required.
    Unexpected_Tag,
    /// BOOLEAN content was not exactly one octet of 0x00 or 0xFF.
    Invalid_Boolean,
    /// INTEGER content was empty or not minimally encoded.
    Invalid_Integer,
    /// INTEGER does not fit the requested machine type.
    Integer_Overflow,
    /// INTEGER was negative where an unsigned value was required.
    Negative_Integer,
    /// BIT STRING content violated X.690 sections 8.6/11.2.
    Invalid_Bit_String,
    /// NULL with non-empty content.
    Invalid_Null,
    /// OBJECT IDENTIFIER content was empty or not minimally encoded.
    Invalid_Object_Identifier,
    /// UTCTime/GeneralizedTime outside the RFC 5280 DER profile or impossible date.
    Invalid_Time,
    /// `done()` was called with input remaining.
    Leftover_Bytes,
    /// An OBJECT IDENTIFIER arc exceeds `u64`.
    Arc_Overflow,
    /// Allocation failed (kept for API compatibility; Rust allocation does not report failure).
    Allocation_Failed,
    /// `encode` destination slice is shorter than `encoded_len`.
    Buffer_Too_Small,
}

impl Error {
    /// Returns whether this error is [`Error::None`].
    pub fn is_none(self) -> bool {
        return self == Error::None;
    }
}

fn tag_zero() -> Tag {
    return Tag {
        class: Class::Universal,
        constructed: false,
        number: 0,
    };
}

/// Builds a UNIVERSAL-class tag.
pub fn universal(number: Tag_Number, constructed: bool) -> Tag {
    return Tag {
        class: Class::Universal,
        constructed,
        number: number as u32,
    };
}

/// Builds a CONTEXT-SPECIFIC-class tag ("[n]").
pub fn context_specific(number: u32, constructed: bool) -> Tag {
    return Tag {
        class: Class::Context_Specific,
        constructed,
        number,
    };
}

/// A position into DER input, advanced by the `read_*` functions.
#[derive(Clone, Copy, Debug)]
pub struct Cursor<'a> {
    /// The complete input slice.
    pub data: &'a [u8],
    /// Current byte offset.
    pub pos: usize,
}

/// Points a cursor at `data` and rewinds it to the start.
pub fn cursor_init<'a>(r: &mut Cursor<'a>, data: &'a [u8]) {
    r.data = data;
    r.pos = 0;
    return;
}

/// Returns the number of unconsumed bytes.
pub fn remaining(r: &Cursor<'_>) -> usize {
    return r.data.len() - r.pos;
}

/// Reports whether the cursor has been fully consumed.
pub fn is_empty(r: &Cursor<'_>) -> bool {
    return r.pos >= r.data.len();
}

/// Returns [`Error::Leftover_Bytes`] if input remains.
pub fn done(r: &Cursor<'_>) -> Error {
    if r.pos < r.data.len() {
        return Error::Leftover_Bytes;
    }
    return Error::None;
}

fn read_tag(r: &mut Cursor<'_>) -> (Tag, Error) {
    if is_empty(r) {
        return (tag_zero(), Error::Truncated);
    }
    let b = r.data[r.pos];
    r.pos += 1;
    if b & 0x1f == 0x1f {
        return (tag_zero(), Error::Invalid_Tag);
    }
    let class: Class;
    match b >> 6 {
        0 => class = Class::Universal,
        1 => class = Class::Application,
        2 => class = Class::Context_Specific,
        _ => class = Class::Private,
    }
    return (
        Tag {
            class,
            constructed: b & 0x20 != 0,
            number: (b & 0x1f) as u32,
        },
        Error::None,
    );
}

fn read_length(r: &mut Cursor<'_>) -> (usize, Error) {
    if is_empty(r) {
        return (0, Error::Truncated);
    }
    let b = r.data[r.pos];
    r.pos += 1;

    if b & 0x80 == 0 {
        return (b as usize, Error::None);
    }

    let n = (b & 0x7f) as usize;
    if n == 0 {
        // 0x80: indefinite length, BER only.
        return (0, Error::Invalid_Length);
    }
    if n > 4 {
        // Lengths of 2^32 and up: more than this implementation supports.
        return (0, Error::Invalid_Length);
    }
    if remaining(r) < n {
        return (0, Error::Truncated);
    }

    let mut value: u64 = 0;
    let mut i: usize = 0;
    while i < n {
        value = (value << 8) | r.data[r.pos + i] as u64;
        i += 1;
    }
    r.pos += n;

    // DER minimality: no leading zero octet, long form only for >= 128.
    if r.data[r.pos - n] == 0 || value < 0x80 {
        return (0, Error::Invalid_Length);
    }
    if value > usize::MAX as u64 {
        return (0, Error::Invalid_Length);
    }
    return (value as usize, Error::None);
}

/// Reads one complete TLV element of any tag, returning the tag and a view of its content octets.
pub fn read_any<'a>(r: &mut Cursor<'a>) -> (Tag, &'a [u8], Error) {
    let tag_res = read_tag(r);
    let tag = tag_res.0;
    if tag_res.1 != Error::None {
        return (tag_zero(), &r.data[..0], tag_res.1);
    }
    let len_res = read_length(r);
    let length = len_res.0;
    if len_res.1 != Error::None {
        return (tag_zero(), &r.data[..0], len_res.1);
    }
    if length > remaining(r) {
        return (tag_zero(), &r.data[..0], Error::Truncated);
    }
    let content = &r.data[r.pos..r.pos + length];
    r.pos += length;
    return (tag, content, Error::None);
}

/// Decodes the next element's tag without consuming anything.
pub fn peek_tag(r: &Cursor<'_>) -> (Tag, Error) {
    let mut tmp = Cursor {
        data: r.data,
        pos: r.pos,
    };
    return read_tag(&mut tmp);
}

/// Consumes one complete element of any tag.
pub fn skip(r: &mut Cursor<'_>) -> Error {
    let res = read_any(r);
    return res.2;
}

/// Reads one element and requires its tag to match exactly.
pub fn expect<'a>(r: &mut Cursor<'a>, tag: Tag) -> (&'a [u8], Error) {
    let res = read_any(r);
    let got = res.0;
    let content = res.1;
    if res.2 != Error::None {
        return (&r.data[..0], res.2);
    }
    if got != tag {
        return (content, Error::Unexpected_Tag);
    }
    return (content, Error::None);
}

fn enter<'a>(r: &mut Cursor<'a>, tag: Tag) -> (Cursor<'a>, Error) {
    let res = expect(r, tag);
    if res.1 != Error::None {
        return (
            Cursor {
                data: &r.data[..0],
                pos: 0,
            },
            res.1,
        );
    }
    return (
        Cursor {
            data: res.0,
            pos: 0,
        },
        Error::None,
    );
}

/// Enters a SEQUENCE, returning a sub-cursor over its content.
pub fn read_sequence<'a>(r: &mut Cursor<'a>) -> (Cursor<'a>, Error) {
    return enter(r, universal(Tag_Number::Sequence, true));
}

/// Enters a SET, returning a sub-cursor over its content.
/// DER requires SET OF contents to be sorted; this cursor does not verify ordering.
pub fn read_set<'a>(r: &mut Cursor<'a>) -> (Cursor<'a>, Error) {
    return enter(r, universal(Tag_Number::Set, true));
}

/// Handles `[number] EXPLICIT ... OPTIONAL`: if the next element is the given constructed context-specific tag, it is consumed and a sub-cursor over its content is returned with `present = true`. Otherwise nothing is consumed.
pub fn read_explicit<'a>(r: &mut Cursor<'a>, number: u32) -> (Cursor<'a>, bool, Error) {
    let empty_cursor = Cursor {
        data: &r.data[..0],
        pos: 0,
    };
    if is_empty(r) {
        return (empty_cursor, false, Error::None);
    }
    let peek = peek_tag(r);
    if peek.1 != Error::None {
        return (empty_cursor, false, peek.1);
    }
    if peek.0 != context_specific(number, true) {
        return (empty_cursor, false, Error::None);
    }
    let inner = enter(r, peek.0);
    if inner.1 != Error::None {
        return (empty_cursor, false, inner.1);
    }
    return (inner.0, true, Error::None);
}

/// Reads a BOOLEAN. DER requires exactly one octet, 0x00 or 0xFF.
pub fn read_boolean(r: &mut Cursor<'_>) -> (bool, Error) {
    let res = expect(r, universal(Tag_Number::Boolean, false));
    if res.1 != Error::None {
        return (false, res.1);
    }
    let content = res.0;
    if content.len() != 1 {
        return (false, Error::Invalid_Boolean);
    }
    if content[0] == 0x00 {
        return (false, Error::None);
    }
    if content[0] == 0xFF {
        return (true, Error::None);
    }
    return (false, Error::Invalid_Boolean);
}

fn check_integer(content: &[u8]) -> Error {
    if content.len() == 0 {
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

/// Reads an INTEGER and returns its validated, minimally encoded two's-complement content octets.
pub fn read_integer_bytes<'a>(r: &mut Cursor<'a>) -> (&'a [u8], Error) {
    let res = expect(r, universal(Tag_Number::Integer, false));
    if res.1 != Error::None {
        return (&r.data[..0], res.1);
    }
    let check = check_integer(res.0);
    if check != Error::None {
        return (&r.data[..0], check);
    }
    return (res.0, Error::None);
}

/// Reads an INTEGER that must fit in an `i64`.
pub fn read_i64(r: &mut Cursor<'_>) -> (i64, Error) {
    let res = read_integer_bytes(r);
    if res.1 != Error::None {
        return (0, res.1);
    }
    let content = res.0;
    if content.len() > 8 {
        return (0, Error::Integer_Overflow);
    }
    let mut value: i64 = 0;
    if content[0] & 0x80 != 0 {
        value = -1; // sign-extend
    }
    let mut i: usize = 0;
    while i < content.len() {
        value = (value << 8) | content[i] as i64;
        i += 1;
    }
    return (value, Error::None);
}

/// Reads a non-negative INTEGER and returns its magnitude octets with any leading 0x00 sign octet stripped.
pub fn read_unsigned_integer_bytes<'a>(r: &mut Cursor<'a>) -> (&'a [u8], Error) {
    let res = read_integer_bytes(r);
    if res.1 != Error::None {
        return (&r.data[..0], res.1);
    }
    let content = res.0;
    if content[0] & 0x80 != 0 {
        return (&r.data[..0], Error::Negative_Integer);
    }
    if content.len() > 1 && content[0] == 0x00 {
        return (&content[1..], Error::None);
    }
    return (content, Error::None);
}

/// Reads a BIT STRING, returning the payload octets and the count of unused trailing bits in the final octet.
pub fn read_bit_string<'a>(r: &mut Cursor<'a>) -> (&'a [u8], usize, Error) {
    let res = expect(r, universal(Tag_Number::Bit_String, false));
    if res.1 != Error::None {
        return (&r.data[..0], 0, res.1);
    }
    let content = res.0;
    if content.len() < 1 {
        return (&r.data[..0], 0, Error::Invalid_Bit_String);
    }
    let unused = content[0] as usize;
    let bits = &content[1..];
    if unused > 7 {
        return (&r.data[..0], 0, Error::Invalid_Bit_String);
    }
    if bits.len() == 0 && unused != 0 {
        return (&r.data[..0], 0, Error::Invalid_Bit_String);
    }
    if unused > 0 {
        let mask = ((1u16 << unused) - 1) as u8;
        if bits[bits.len() - 1] & mask != 0 {
            return (&r.data[..0], 0, Error::Invalid_Bit_String);
        }
    }
    return (bits, unused, Error::None);
}

/// Reads a BIT STRING that must be a whole number of octets (`unused == 0`).
pub fn read_bit_string_octets<'a>(r: &mut Cursor<'a>) -> (&'a [u8], Error) {
    let res = read_bit_string(r);
    if res.2 != Error::None {
        return (&r.data[..0], res.2);
    }
    if res.1 != 0 {
        return (&r.data[..0], Error::Invalid_Bit_String);
    }
    return (res.0, Error::None);
}

/// Reads an OCTET STRING (primitive form only).
pub fn read_octet_string<'a>(r: &mut Cursor<'a>) -> (&'a [u8], Error) {
    return expect(r, universal(Tag_Number::Octet_String, false));
}

/// Reads a NULL (content must be empty).
pub fn read_null(r: &mut Cursor<'_>) -> Error {
    let res = expect(r, universal(Tag_Number::Null, false));
    if res.1 != Error::None {
        return res.1;
    }
    if res.0.len() != 0 {
        return Error::Invalid_Null;
    }
    return Error::None;
}

fn check_oid(raw: &[u8]) -> Error {
    if raw.len() == 0 {
        return Error::Invalid_Object_Identifier;
    }
    let mut expect_start = true;
    let mut i: usize = 0;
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

/// Reads an OBJECT IDENTIFIER and returns a view of its content octets, validated for minimal base-128 encoding.
pub fn read_oid<'a>(r: &mut Cursor<'a>) -> (&'a [u8], Error) {
    let res = expect(r, universal(Tag_Number::Object_Identifier, false));
    if res.1 != Error::None {
        return (&r.data[..0], res.1);
    }
    let check = check_oid(res.0);
    if check != Error::None {
        return (&r.data[..0], check);
    }
    return (res.0, Error::None);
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
        nsec: secs * NS_PER_SEC,
    };
}

fn two_digits(b: &[u8]) -> (i64, bool) {
    if b.len() < 2 {
        return (0, false);
    }
    if b[0] < b'0' || b[0] > b'9' || b[1] < b'0' || b[1] > b'9' {
        return (0, false);
    }
    return ((b[0] - b'0') as i64 * 10 + (b[1] - b'0') as i64, true);
}

fn unix_from_fields(year: i64, fields: &[u8]) -> (i64, Error) {
    if fields.len() < 10 {
        return (0, Error::Invalid_Time);
    }
    let mo = two_digits(&fields[0..2]);
    let da = two_digits(&fields[2..4]);
    let ho = two_digits(&fields[4..6]);
    let mi = two_digits(&fields[6..8]);
    let se = two_digits(&fields[8..10]);
    if !mo.1 || !da.1 || !ho.1 || !mi.1 || !se.1 {
        return (0, Error::Invalid_Time);
    }
    if !time_support::validate_date(year, mo.0, da.0)
        || !time_support::validate_time(ho.0, mi.0, se.0)
    {
        return (0, Error::Invalid_Time);
    }
    let days = time_support::days_from_civil(year, mo.0, da.0);
    let secs = days * 86_400 + ho.0 * 3600 + mi.0 * 60 + se.0;
    return (secs, Error::None);
}

/// Reads a UTCTime in the RFC 5280 DER profile: `YYMMDDHHMMSSZ`, with the sliding century window (00-49 -> 20xx, 50-99 -> 19xx).
pub fn read_utc_time(r: &mut Cursor<'_>) -> (Time, Error) {
    let res = expect(r, universal(Tag_Number::UTC_Time, false));
    if res.1 != Error::None {
        return (Time { nsec: 0 }, res.1);
    }
    let content = res.0;
    if content.len() != 13 || content[12] != b'Z' {
        return (Time { nsec: 0 }, Error::Invalid_Time);
    }
    let yy_res = two_digits(&content[0..2]);
    if !yy_res.1 {
        return (Time { nsec: 0 }, Error::Invalid_Time);
    }
    let yy = yy_res.0;
    let mut year = 2000 + yy;
    if yy >= 50 {
        year = 1900 + yy;
    }
    let secs_res = unix_from_fields(year, &content[2..12]);
    if secs_res.1 != Error::None {
        return (Time { nsec: 0 }, secs_res.1);
    }
    return (time_from_unix(secs_res.0), Error::None);
}

/// Reads a GeneralizedTime in the RFC 5280 DER profile: `YYYYMMDDHHMMSSZ`, Zulu only, no fractional seconds.
pub fn read_generalized_time(r: &mut Cursor<'_>) -> (Time, Error) {
    let res = expect(r, universal(Tag_Number::Generalized_Time, false));
    if res.1 != Error::None {
        return (Time { nsec: 0 }, res.1);
    }
    let content = res.0;
    if content.len() != 15 || content[14] != b'Z' {
        return (Time { nsec: 0 }, Error::Invalid_Time);
    }
    let hi_res = two_digits(&content[0..2]);
    let lo_res = two_digits(&content[2..4]);
    if !hi_res.1 || !lo_res.1 {
        return (Time { nsec: 0 }, Error::Invalid_Time);
    }
    let year = hi_res.0 * 100 + lo_res.0;
    let secs_res = unix_from_fields(year, &content[4..14]);
    if secs_res.1 != Error::None {
        return (Time { nsec: 0 }, secs_res.1);
    }
    return (time_from_unix(secs_res.0), Error::None);
}

/// Reads either time form; PKIX uses UTCTime through 2049 and GeneralizedTime from 2050 on.
pub fn read_time(r: &mut Cursor<'_>) -> (Time, Error) {
    let peek = peek_tag(r);
    if peek.1 != Error::None {
        return (Time { nsec: 0 }, peek.1);
    }
    if peek.0 == universal(Tag_Number::Generalized_Time, false) {
        return read_generalized_time(r);
    }
    return read_utc_time(r);
}

struct Oid_Arcs<'a> {
    raw: &'a [u8],
    pos: usize,
    second: Option<u64>,
    err: Error,
}

fn next_arc(it: &mut Oid_Arcs<'_>) -> (u64, bool) {
    match it.second {
        Some(value) => {
            it.second = None;
            return (value, true);
        }
        None => {}
    }
    if it.pos == it.raw.len() {
        return (0, false);
    }
    let first = it.pos == 0;
    let mut arc: u64 = 0;
    loop {
        let b = it.raw[it.pos];
        it.pos += 1;
        if arc > u64::MAX >> 7 {
            it.err = Error::Arc_Overflow;
            return (0, false);
        }
        arc = (arc << 7) | (b & 0x7f) as u64;
        if b & 0x80 == 0 {
            break;
        }
    }
    if first {
        // X.690 section 8.19.4: the first subidentifier encodes the first two arcs as arc1*40 + arc2 (arc1 limited to 0..2; arc2 unbounded only when arc1 == 2).
        let mut arc1 = arc / 40;
        if arc1 > 2 {
            arc1 = 2;
        }
        it.second = Some(arc - arc1 * 40);
        return (arc1, true);
    }
    return (arc, true);
}

fn decimal_len(v: u64) -> usize {
    let mut n: usize = 1;
    let mut x = v;
    while x >= 10 {
        x /= 10;
        n += 1;
    }
    return n;
}

fn push_u64_decimal(out: &mut String, v: u64) {
    let len = decimal_len(v);
    let mut buf = [0u8; 20];
    let mut x = v;
    let mut i = len;
    while i > 0 {
        i -= 1;
        buf[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    let mut j: usize = 0;
    while j < len {
        out.push(buf[j] as char);
        j += 1;
    }
    return;
}

/// Decodes validated OID content octets into their integer arcs, e.g. `{1, 2, 840, 113549, 1, 1, 1}`.
pub fn oid_components(raw: &[u8]) -> (Vec<u64>, Error) {
    let check = check_oid(raw);
    if check != Error::None {
        return (Vec::new(), check);
    }
    let mut count: usize = 1; // the first octet encodes two arcs
    let mut i: usize = 0;
    while i < raw.len() {
        if raw[i] & 0x80 == 0 {
            count += 1;
        }
        i += 1;
    }

    let mut out: Vec<u64> = Vec::with_capacity(count);
    let mut it = Oid_Arcs {
        raw,
        pos: 0,
        second: None,
        err: Error::None,
    };
    loop {
        let step = next_arc(&mut it);
        if !step.1 {
            break;
        }
        out.push(step.0);
    }
    if it.err != Error::None {
        return (Vec::new(), it.err);
    }
    return (out, Error::None);
}

/// Renders OID content octets in dotted-decimal form (`"1.2.840.113549.1.1.1"`).
pub fn oid_to_string(raw: &[u8]) -> (String, Error) {
    let check = check_oid(raw);
    if check != Error::None {
        return (String::new(), check);
    }
    let mut out = String::new();
    let mut it = Oid_Arcs {
        raw,
        pos: 0,
        second: None,
        err: Error::None,
    };
    let mut expected: usize = 0;
    loop {
        let step = next_arc(&mut it);
        if !step.1 {
            break;
        }
        if expected > 0 {
            out.push('.');
            expected += 1;
        }
        push_u64_decimal(&mut out, step.0);
        expected += decimal_len(step.0);
    }
    if it.err != Error::None {
        return (String::new(), it.err);
    }
    return (out, Error::None);
}

/// Selects how a [`Value`]'s content octets are produced when encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Primitive,
    Constructed,
    Integer_Magnitude,
    Bit_String_Octets,
    Bit_String_Wrapped,
    Time,
    Raw,
}

/// A node in a to-be-encoded DER tree.
/// Construct it with the helper functions rather than by hand; the fields are available for inspection.
#[derive(Clone, Debug)]
pub struct Value {
    /// The tag of this node.
    pub tag: Tag,
    form: Form,
    /// The primitive content octets (or complete raw element for raw values).
    pub content: Vec<u8>,
    /// The child values for constructed nodes.
    pub children: Vec<Value>,
    when: Time,
}

fn value_zero() -> Value {
    return Value {
        tag: tag_zero(),
        form: Form::Raw,
        content: Vec::new(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds a primitive value with `tag` and the exact `content` octets (emitted verbatim).
pub fn primitive(tag: Tag, content: &[u8]) -> Value {
    return Value {
        tag,
        form: Form::Primitive,
        content: content.to_vec(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds a value whose encoding is `encoded` verbatim, a complete already-DER-encoded element spliced in as-is.
pub fn raw(encoded: &[u8]) -> Value {
    return Value {
        tag: tag_zero(),
        form: Form::Raw,
        content: encoded.to_vec(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds a BOOLEAN (DER: 0x00 / 0xFF).
pub fn boolean(v: bool) -> Value {
    let content: Vec<u8> = if v { vec![0xFF] } else { vec![0x00] };
    return Value {
        tag: universal(Tag_Number::Boolean, false),
        form: Form::Primitive,
        content,
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds an INTEGER from an unsigned big-endian magnitude: leading zero octets are dropped and a 0x00 sign octet is inserted when the top bit would otherwise read as negative.
pub fn integer_unsigned(magnitude: &[u8]) -> Value {
    return Value {
        tag: universal(Tag_Number::Integer, false),
        form: Form::Integer_Magnitude,
        content: magnitude.to_vec(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds an INTEGER from content octets that are already a minimal two's-complement encoding.
pub fn integer_raw(content: &[u8]) -> Value {
    return Value {
        tag: universal(Tag_Number::Integer, false),
        form: Form::Primitive,
        content: content.to_vec(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds an OCTET STRING wrapping `content`.
pub fn octet_string(content: &[u8]) -> Value {
    return Value {
        tag: universal(Tag_Number::Octet_String, false),
        form: Form::Primitive,
        content: content.to_vec(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds an OCTET STRING whose content is the DER encoding of `children`.
pub fn octet_string_wrap(children: &[Value]) -> Value {
    return Value {
        tag: universal(Tag_Number::Octet_String, false),
        form: Form::Constructed,
        content: Vec::new(),
        children: children.to_vec(),
        when: Time { nsec: 0 },
    };
}

/// Builds a SEQUENCE from its sub-values.
pub fn sequence(children: &[Value]) -> Value {
    return Value {
        tag: universal(Tag_Number::Sequence, true),
        form: Form::Constructed,
        content: Vec::new(),
        children: children.to_vec(),
        when: Time { nsec: 0 },
    };
}

/// Builds a SET from its sub-values, emitted in the given order.
/// DER SET OF requires components sorted by their encoding; this constructor does not sort (use [`set_of`] for canonical SET OF).
pub fn set(children: &[Value]) -> Value {
    return Value {
        tag: universal(Tag_Number::Set, true),
        form: Form::Constructed,
        content: Vec::new(),
        children: children.to_vec(),
        when: Time { nsec: 0 },
    };
}

fn set_owned(children: Vec<Value>) -> Value {
    return Value {
        tag: universal(Tag_Number::Set, true),
        form: Form::Constructed,
        content: Vec::new(),
        children,
        when: Time { nsec: 0 },
    };
}

/// Compares two encodings as octet strings with the shorter padded at its trailing end with 0-octets (X.690 section 11.6 SET OF ordering).
fn der_less(a: &[u8], b: &[u8]) -> bool {
    let mut n = a.len();
    if b.len() < n {
        n = b.len();
    }
    let mut i: usize = 0;
    while i < n {
        if a[i] != b[i] {
            return a[i] < b[i];
        }
        i += 1;
    }
    if a.len() < b.len() {
        let mut k = n;
        while k < b.len() {
            if b[k] != 0x00 {
                return true;
            }
            k += 1;
        }
        return false;
    }
    let mut k = n;
    while k < a.len() {
        if a[k] != 0x00 {
            return false;
        }
        k += 1;
    }
    return false;
}

/// Builds a SET OF whose children are sorted into DER canonical order (X.690 section 11.6).
pub fn set_of(mut children: Vec<Value>) -> (Value, Error) {
    let n = children.len();
    if n <= 1 {
        return (set_owned(children), Error::None);
    }
    let mut encs: Vec<Vec<u8>> = Vec::with_capacity(n);
    let mut i: usize = 0;
    while i < n {
        let enc = marshal(&children[i]);
        if enc.1 != Error::None {
            return (value_zero(), enc.1);
        }
        encs.push(enc.0);
        i += 1;
    }
    // Insertion sort (n is small for a SET OF), keying children on their encodings.
    i = 1;
    while i < n {
        let mut j = i;
        while j > 0 && der_less(&encs[j], &encs[j - 1]) {
            encs.swap(j, j - 1);
            children.swap(j, j - 1);
            j -= 1;
        }
        i += 1;
    }
    return (set_owned(children), Error::None);
}

/// Builds a NULL (empty content).
pub fn null() -> Value {
    return Value {
        tag: universal(Tag_Number::Null, false),
        form: Form::Primitive,
        content: Vec::new(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds an OBJECT IDENTIFIER from already-encoded content octets.
pub fn object_identifier(content: &[u8]) -> Value {
    return Value {
        tag: universal(Tag_Number::Object_Identifier, false),
        form: Form::Primitive,
        content: content.to_vec(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds a BIT STRING from a whole-octet payload (unused-bits count 0).
pub fn bit_string_octets(payload: &[u8]) -> Value {
    return Value {
        tag: universal(Tag_Number::Bit_String, false),
        form: Form::Bit_String_Octets,
        content: payload.to_vec(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds a whole-octet BIT STRING whose payload is the DER encoding of `children`.
pub fn bit_string_wrap(children: &[Value]) -> Value {
    return Value {
        tag: universal(Tag_Number::Bit_String, false),
        form: Form::Bit_String_Wrapped,
        content: Vec::new(),
        children: children.to_vec(),
        when: Time { nsec: 0 },
    };
}

/// Builds a UTCTime (`YYMMDDHHMMSSZ`, RFC 5280 DER profile).
pub fn utc_time(at: Time) -> Value {
    return Value {
        tag: universal(Tag_Number::UTC_Time, false),
        form: Form::Time,
        content: Vec::new(),
        children: Vec::new(),
        when: at,
    };
}

/// Builds a GeneralizedTime (`YYYYMMDDHHMMSSZ`, RFC 5280 DER profile).
pub fn generalized_time(at: Time) -> Value {
    return Value {
        tag: universal(Tag_Number::Generalized_Time, false),
        form: Form::Time,
        content: Vec::new(),
        children: Vec::new(),
        when: at,
    };
}

fn utc_time_holds(at: Time) -> bool {
    let dt = time_support::time_to_datetime(at);
    return dt.year >= 1950 && dt.year <= 2049;
}

/// Builds a UTCTime or GeneralizedTime, auto-selecting the form per RFC 5280: UTCTime for instants in 1950..=2049, GeneralizedTime otherwise.
pub fn time(at: Time) -> Value {
    if utc_time_holds(at) {
        return utc_time(at);
    }
    return generalized_time(at);
}

/// Builds a primitive `[number]` IMPLICIT value carrying raw content octets.
pub fn context_primitive(number: u32, content: &[u8]) -> Value {
    return Value {
        tag: context_specific(number, false),
        form: Form::Primitive,
        content: content.to_vec(),
        children: Vec::new(),
        when: Time { nsec: 0 },
    };
}

/// Builds a constructed `[number]` EXPLICIT wrapper around `children`.
pub fn context_explicit(number: u32, children: &[Value]) -> Value {
    return Value {
        tag: context_specific(number, true),
        form: Form::Constructed,
        content: Vec::new(),
        children: children.to_vec(),
        when: Time { nsec: 0 },
    };
}

///
pub(crate) const INT_MAX: usize = isize::MAX as usize;

fn length_len(length: u64) -> usize {
    if length < 0x80 {
        return 1;
    }
    let mut n: usize = 1;
    let mut v = length;
    while v > 0 {
        v >>= 8;
        n += 1;
    }
    return n;
}

fn measure_total(clen: u64) -> (usize, Error) {
    if clen > u32::MAX as u64 {
        return (INT_MAX, Error::Invalid_Length);
    }
    let with_tag = match clen.checked_add(1) {
        Some(v) => v,
        None => return (INT_MAX, Error::Invalid_Length),
    };
    let total = match with_tag.checked_add(length_len(clen) as u64) {
        Some(v) => v,
        None => return (INT_MAX, Error::Invalid_Length),
    };
    if total > INT_MAX as u64 {
        return (INT_MAX, Error::Invalid_Length);
    }
    return (total as usize, Error::None);
}

#[cfg(test)]
pub(crate) fn measure_content_only(clen: u64) -> (usize, Error) {
    return measure_total(clen);
}

fn measure(v: &Value) -> (usize, Error) {
    if v.form == Form::Raw {
        return (v.content.len(), Error::None); // already a complete element
    }
    if v.tag.number > 30 {
        return (INT_MAX, Error::Invalid_Tag);
    }
    let mut clen: u64;
    match v.form {
        Form::Raw => return (v.content.len(), Error::None),
        Form::Primitive => {
            clen = v.content.len() as u64;
        }
        Form::Integer_Magnitude => {
            let shape = int_shape(&v.content);
            if shape.0 == v.content.len() {
                clen = 1; // zero encodes as a single 0x00 octet
            } else {
                let mut body_len = (v.content.len() - shape.0) as u64;
                if shape.1 {
                    body_len += 1;
                }
                clen = body_len;
            }
        }
        Form::Bit_String_Octets => {
            clen = match (v.content.len() as u64).checked_add(1) {
                Some(x) => x,
                None => return (INT_MAX, Error::Invalid_Length),
            };
        }
        Form::Bit_String_Wrapped | Form::Constructed => {
            if v.form == Form::Bit_String_Wrapped {
                clen = 1; // leading unused-bits octet (0x00)
            } else {
                clen = 0;
            }
            let mut child_clen = clen;
            let mut i: usize = 0;
            while i < v.children.len() {
                let child = measure(&v.children[i]);
                if child.1 != Error::None {
                    return (INT_MAX, child.1);
                }
                child_clen = match child_clen.checked_add(child.0 as u64) {
                    Some(x) => x,
                    None => return (INT_MAX, Error::Invalid_Length),
                };
                if child_clen > u32::MAX as u64 {
                    return (INT_MAX, Error::Invalid_Length);
                }
                i += 1;
            }
            clen = child_clen;
        }
        Form::Time => {
            if v.tag.number == Tag_Number::UTC_Time as u32 && !utc_time_holds(v.when) {
                return (INT_MAX, Error::Invalid_Time);
            }
            clen = time_content_len(v.tag) as u64;
        }
    }
    return measure_total(clen);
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

fn format_time(dst: &mut [u8], at: Time, generalized: bool) -> usize {
    let c = time_support::time_to_datetime(at);
    let mut p: usize = 0;
    if generalized {
        p += write_digits(&mut dst[p..], c.year, 4);
    } else {
        p += write_digits(&mut dst[p..], c.year % 100, 2);
    }
    p += write_digits(&mut dst[p..], c.month, 2);
    p += write_digits(&mut dst[p..], c.day, 2);
    p += write_digits(&mut dst[p..], c.hour, 2);
    p += write_digits(&mut dst[p..], c.minute, 2);
    p += write_digits(&mut dst[p..], c.second, 2);
    dst[p] = b'Z';
    p += 1;
    return p;
}

fn int_shape(mag: &[u8]) -> (usize, bool) {
    let mut start: usize = 0;
    while start < mag.len() && mag[start] == 0x00 {
        start += 1;
    }
    if start == mag.len() {
        return (start, false);
    }
    return (start, mag[start] & 0x80 != 0);
}

fn write_length(dst: &mut [u8], length: usize) -> usize {
    if length < 0x80 {
        dst[0] = length as u8;
        return 1;
    }
    let nbytes = length_len(length as u64) - 1;
    dst[0] = 0x80 | (nbytes as u8);
    let mut i: usize = 0;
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
    b |= (tag.number as u8) & 0x1f;
    return b;
}

fn emit(v: &Value, dst: &mut [u8]) -> usize {
    if v.form == Form::Raw {
        let n = v.content.len();
        let len = dst.len();
        dst[len - n..].copy_from_slice(&v.content);
        return n;
    }
    let mut end = dst.len();
    match v.form {
        Form::Raw => return 0,
        Form::Primitive => {
            let n = v.content.len();
            end -= n;
            dst[end..end + n].copy_from_slice(&v.content);
        }
        Form::Integer_Magnitude => {
            let shape = int_shape(&v.content);
            if shape.0 == v.content.len() {
                end -= 1;
                dst[end] = 0x00;
            } else {
                let body = &v.content[shape.0..];
                let n = body.len();
                end -= n;
                dst[end..end + n].copy_from_slice(body);
                if shape.1 {
                    end -= 1;
                    dst[end] = 0x00;
                }
            }
        }
        Form::Bit_String_Octets => {
            let n = v.content.len();
            end -= n;
            dst[end..end + n].copy_from_slice(&v.content);
            end -= 1;
            dst[end] = 0x00;
        }
        Form::Bit_String_Wrapped | Form::Constructed => {
            let mut i = v.children.len();
            while i > 0 {
                i -= 1;
                let cn = emit(&v.children[i], &mut dst[..end]);
                end -= cn;
            }
            if v.form == Form::Bit_String_Wrapped {
                end -= 1;
                dst[end] = 0x00;
            }
        }
        Form::Time => {
            let mut tmp = [0u8; 15];
            let generalized = v.tag.number == Tag_Number::Generalized_Time as u32;
            let n = format_time(&mut tmp, v.when, generalized);
            end -= n;
            dst[end..end + n].copy_from_slice(&tmp[..n]);
        }
    }
    let clen = dst.len() - end;
    let mut tmp = [0u8; 9];
    let lw = write_length(&mut tmp, clen);
    end -= lw;
    dst[end..end + lw].copy_from_slice(&tmp[..lw]);
    end -= 1;
    dst[end] = tag_byte(v.tag);
    return dst.len() - end;
}

/// Returns the number of bytes `encode`/`marshal` would write for `v`, including identifier and length octets, or `isize::MAX` (`max(int)`) for a value they reject.
pub fn encoded_len(v: &Value) -> usize {
    let res = measure(v);
    return res.0;
}

/// Writes the DER encoding of `v` into `dst` and returns the bytes written plus an error code.
/// `dst` must be at least `encoded_len(v)` bytes; if it is shorter, nothing is written and [`Error::Buffer_Too_Small`] is returned. Returns [`Error::Invalid_Tag`] for a tag number above 30, [`Error::Invalid_Time`] for a UTCTime outside 1950..=2049, and [`Error::Invalid_Length`] for a content length over `u32::MAX` or an encoding longer than `max(int)`.
pub fn encode(v: &Value, dst: &mut [u8]) -> (usize, Error) {
    let measured = measure(v);
    if measured.1 != Error::None {
        return (0, measured.1);
    }
    let need = measured.0;
    if dst.len() < need {
        return (0, Error::Buffer_Too_Small);
    }
    let written = emit(v, &mut dst[..need]);
    return (written, Error::None);
}

/// Encodes `v` into a freshly allocated byte vector, returning the same errors as [`encode`].
pub fn marshal(v: &Value) -> (Vec<u8>, Error) {
    let measured = measure(v);
    if measured.1 != Error::None {
        return (Vec::new(), measured.1);
    }
    let n = measured.0;
    let mut buf = vec![0u8; n];
    let written = emit(v, &mut buf);
    if written != n {
        return (Vec::new(), Error::Invalid_Length);
    }
    return (buf, Error::None);
}
