//! Built-in CBOR tags and concrete tag wrappers.
//! Rust has no runtime type reflection and the workspace style forbids global mutable state, so the same behaviour is represented by concrete wrapper types: [`Epoch`] (tag 1), [`Big_Int`] (tags 2/3), [`Raw_Cbor`] (tag 24) and [`Base64`] (tag 34). Custom tags can be encoded/decoded through [`crate::Value`] and the [`crate::Tag`] struct.

use crate::base64::{base64_decode, base64_encode, Base64_Error};
use crate::bigint::Big_Int;
use crate::coding::{bytes_to_text, decode_bytes_for_tag, Decoder, Decoder_Flag};
use crate::marshal::Cbor_Marshal;
use crate::unmarshal::{
    is_nil_header, read_float_header_as_f64, unmarshal_container_len, unmarshal_map_key,
    unmarshal_next_header, unmarshal_skip_next, Cbor_Unmarshal,
};
use crate::value::{
    decode_to_unmarshal_err, header_split, Add, Bytes, Decode_Data_Error, Encode_Data_Error,
    Header, Major, Map, Map_Entry, Marshal_Error, Negative_U64, Tag, Unmarshal_Data_Error,
    Unmarshal_Error, Value, MAX_DEPTH,
};
use std::any::TypeId;

/// CBOR tag 1: UTC epoch time in seconds.
pub const TAG_EPOCH_TIME_NR: u64 = 1;
/// String id for tag 1.
pub const TAG_EPOCH_TIME_ID: &str = "epoch";

/// CBOR tag 2: unsigned bignum.
pub const TAG_UNSIGNED_BIG_NR: u64 = 2;
/// CBOR tag 3: negative bignum.
pub const TAG_NEGATIVE_BIG_NR: u64 = 3;

/// CBOR tag 24: embedded CBOR data item.
pub const TAG_CBOR_NR: u64 = 24;
/// String id for tag 24.
pub const TAG_CBOR_ID: &str = "cbor";

/// CBOR tag 34: base64-encoded content.
pub const TAG_BASE64_NR: u64 = 34;
/// String id for tag 34.
pub const TAG_BASE64_ID: &str = "base64";

/// CBOR tag 55799: self-described CBOR.
pub const TAG_SELF_DESCRIBED_CBOR: u64 = 55799;

/// CBOR tag 1010: object type marker used for unions.
pub const TAG_OBJECT_TYPE: u64 = 1010;

/// A concrete timestamp with nanosecond precision since the Unix epoch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Time {
    /// Nanoseconds since `1970-01-01T00:00:00Z`.
    pub nsec: i64,
}

impl Time {
    /// Creates a time from nanoseconds since the Unix epoch.
    pub fn from_nanoseconds(nsec: i64) -> Self {
        return Time { nsec };
    }

    /// Creates a time from Unix seconds and additional nanoseconds.
    pub fn unix(sec: i64, nsec: i64) -> Self {
        return Time {
            nsec: sec.wrapping_mul(1_000_000_000).wrapping_add(nsec),
        };
    }

    /// Returns seconds since the Unix epoch, rounding toward negative infinity.
    pub fn unix_seconds(&self) -> i64 {
        return self.nsec.div_euclid(1_000_000_000);
    }
}

impl Cbor_Marshal for Time {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let nsec_value = match self.nsec.cbor_marshal() {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let entry = Map_Entry {
            key: Value::Text("_nsec".to_string()),
            value: nsec_value,
        };
        return Ok(Value::Map(Map::new(vec![entry])));
    }
}

fn decode_epoch_time(time: &mut Time, decoder: &mut Decoder<'_>) -> Result<(), Unmarshal_Error> {
    let hdr = match unmarshal_next_header(decoder) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let split = header_split(hdr);
    let maj = split.0;
    let add = split.1;
    let bad_tag = Unmarshal_Error::Decode_Data(Decode_Data_Error::Bad_Tag_Value);
    if maj == Major::Other && (add.0 == 25 || add.0 == 26 || add.0 == 27) {
        let f = match read_float_header_as_f64(decoder, add) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if !f.is_finite() {
            return Err(bad_tag);
        }
        let whole = f.trunc();
        let fract = f - whole;
        if whole.abs() >= 18446744073709551616.0 {
            return Err(bad_tag);
        }
        let nsecs: i128 = (whole as i128) * 1_000_000_000 + (fract * 1_000_000_000.0) as i128;
        if nsecs < i64::MIN as i128 || nsecs > i64::MAX as i128 {
            return Err(bad_tag);
        }
        time.nsec = nsecs as i64;
        return Ok(());
    }
    if maj == Major::Unsigned || maj == Major::Negative {
        let mut secs: i128 = 0;
        let result = secs.cbor_unmarshal(decoder, hdr, 0);
        match result {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let nsecs_result = secs.checked_mul(1_000_000_000);
        let nsecs = match nsecs_result {
            Some(value) => value,
            None => return Err(bad_tag.clone()),
        };
        if nsecs < i64::MIN as i128 || nsecs > i64::MAX as i128 {
            return Err(bad_tag);
        }
        time.nsec = nsecs as i64;
        return Ok(());
    }
    return Err(bad_tag);
}

impl Cbor_Unmarshal for Time {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            *self = Time::default();
            return Ok(());
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let nr_result = crate::coding::decode_uint_as_u64(decoder, add);
                let nr = match nr_result {
                    Ok(value) => value,
                    Err(err) => return Err(decode_to_unmarshal_err(err)),
                };
                if nr == TAG_EPOCH_TIME_NR {
                    return decode_epoch_time(self, decoder);
                }
                if nr == TAG_OBJECT_TYPE {
                    return Err(crate::unmarshal::unsupported::<Time>(header, add));
                }
                let next = match unmarshal_next_header(decoder) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                return self.cbor_unmarshal(decoder, next, depth + 1);
            }
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result = unmarshal_container_len(decoder, add, std::mem::size_of::<Time>());
                let len_info = match len_result {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let allow_dup = decoder.flags.contains(Decoder_Flag::Allow_Duplicate_Fields);
                let mut seen = false;
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                    if key == "_nsec" {
                        if seen {
                            if !allow_dup {
                                return Err(Unmarshal_Error::Unmarshal_Data(
                                    Unmarshal_Data_Error::Multiple_Use_Field,
                                ));
                            }
                            let skip_result = unmarshal_skip_next(decoder, depth + 1);
                            match skip_result {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                            idx += 1;
                            continue;
                        }
                        seen = true;
                        let value_hdr = match unmarshal_next_header(decoder) {
                            Ok(value) => value,
                            Err(err) => return Err(err),
                        };
                        let r = self.nsec.cbor_unmarshal(decoder, value_hdr, depth + 1);
                        match r {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    } else {
                        let skip_result = unmarshal_skip_next(decoder, depth + 1);
                        match skip_result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(crate::unmarshal::unsupported::<Time>(header, add)),
            Major::Negative => return Err(crate::unmarshal::unsupported::<Time>(header, add)),
            Major::Bytes => return Err(crate::unmarshal::unsupported::<Time>(header, add)),
            Major::Text => return Err(crate::unmarshal::unsupported::<Time>(header, add)),
            Major::Array => return Err(crate::unmarshal::unsupported::<Time>(header, add)),
            Major::Other => return Err(crate::unmarshal::unsupported::<Time>(header, add)),
        }
    }
}

/// Wrapper encoding a [`Time`] with CBOR tag 1 (epoch seconds).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Epoch(pub Time);

impl Cbor_Marshal for Epoch {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let secs = self.0.unix_seconds();
        let inner = if secs >= 0 {
            Value::U64(secs as u64)
        } else {
            let n = (!secs) as u64;
            Value::Negative_U64(Negative_U64(n))
        };
        let tag = Tag {
            number: TAG_EPOCH_TIME_NR,
            value: inner,
        };
        return Ok(Value::Tag(Box::new(tag)));
    }
}

impl Cbor_Unmarshal for Epoch {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return self.0.cbor_unmarshal(decoder, header, depth);
    }
}

/// A target type whose value can be viewed as raw bytes by tags 24 and 34.
pub trait Cbor_Bytes_Target: Sized + 'static {
    /// Returns the raw byte content of the value.
    fn cbor_raw_bytes(&self) -> Result<Vec<u8>, Marshal_Error>;

    /// Replaces the value's content with raw bytes.
    fn cbor_set_raw_bytes(&mut self, bytes: &[u8]) -> Result<(), Unmarshal_Error>;
}

fn unsupported_bytes_target<T: 'static>() -> Unmarshal_Error {
    return Unmarshal_Error::Unsupported(crate::value::Unsupported_Type_Error {
        id: TypeId::of::<T>(),
        hdr: Header(0),
        add: Add(0),
    });
}

impl Cbor_Bytes_Target for String {
    fn cbor_raw_bytes(&self) -> Result<Vec<u8>, Marshal_Error> {
        return Ok(self.as_bytes().to_vec());
    }

    fn cbor_set_raw_bytes(&mut self, bytes: &[u8]) -> Result<(), Unmarshal_Error> {
        *self = bytes_to_text(bytes.to_vec());
        return Ok(());
    }
}

impl Cbor_Bytes_Target for Bytes {
    fn cbor_raw_bytes(&self) -> Result<Vec<u8>, Marshal_Error> {
        return Ok(self.data.clone());
    }

    fn cbor_set_raw_bytes(&mut self, bytes: &[u8]) -> Result<(), Unmarshal_Error> {
        self.data.clear();
        self.data.extend_from_slice(bytes);
        return Ok(());
    }
}

impl<const N: usize> Cbor_Bytes_Target for [u8; N] {
    fn cbor_raw_bytes(&self) -> Result<Vec<u8>, Marshal_Error> {
        let mut out: Vec<u8> = Vec::with_capacity(N);
        let mut i: usize = 0;
        while i < N {
            out.push(self[i]);
            i += 1;
        }
        return Ok(out);
    }

    fn cbor_set_raw_bytes(&mut self, bytes: &[u8]) -> Result<(), Unmarshal_Error> {
        if bytes.len() > N {
            return Err(unsupported_bytes_target::<[u8; N]>());
        }
        let mut i: usize = 0;
        while i < N {
            self[i] = 0;
            i += 1;
        }
        let mut j: usize = 0;
        while j < bytes.len() {
            self[j] = bytes[j];
            j += 1;
        }
        return Ok(());
    }
}

/// Wrapper encoding a byte-target value with CBOR tag 24 (embedded CBOR data).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Raw_Cbor<T>(pub T);

impl<T: Cbor_Bytes_Target> Cbor_Marshal for Raw_Cbor<T> {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let raw = match self.0.cbor_raw_bytes() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let tag = Tag {
            number: TAG_CBOR_NR,
            value: Value::Bytes(Bytes::new(raw)),
        };
        return Ok(Value::Tag(Box::new(tag)));
    }
}

impl<T: Cbor_Bytes_Target> Cbor_Unmarshal for Raw_Cbor<T> {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            let empty: [u8; 0] = [];
            return self.0.cbor_set_raw_bytes(&empty);
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let nr_result = crate::coding::decode_uint_as_u64(decoder, add);
                let nr = match nr_result {
                    Ok(value) => value,
                    Err(err) => return Err(decode_to_unmarshal_err(err)),
                };
                if nr == TAG_CBOR_NR {
                    let content_hdr = match unmarshal_next_header(decoder) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                    let csplit = header_split(content_hdr);
                    if csplit.0 != Major::Bytes {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Tag_Value,
                        ));
                    }
                    let result = decode_bytes_for_tag(decoder, csplit.1, Major::Bytes);
                    let raw = match result {
                        Ok(value) => value,
                        Err(err) => return Err(decode_to_unmarshal_err(err)),
                    };
                    return self.0.cbor_set_raw_bytes(&raw);
                }
                if nr == TAG_OBJECT_TYPE {
                    return Err(crate::unmarshal::unsupported::<Raw_Cbor<T>>(header, add));
                }
                let next = match unmarshal_next_header(decoder) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                return self.cbor_unmarshal(decoder, next, depth + 1);
            }
            Major::Bytes => {
                let result = decode_bytes_for_tag(decoder, add, Major::Bytes);
                let raw = match result {
                    Ok(value) => value,
                    Err(err) => return Err(decode_to_unmarshal_err(err)),
                };
                return self.0.cbor_set_raw_bytes(&raw);
            }
            Major::Unsigned => {
                return Err(crate::unmarshal::unsupported::<Raw_Cbor<T>>(header, add))
            }
            Major::Negative => {
                return Err(crate::unmarshal::unsupported::<Raw_Cbor<T>>(header, add))
            }
            Major::Text => return Err(crate::unmarshal::unsupported::<Raw_Cbor<T>>(header, add)),
            Major::Array => return Err(crate::unmarshal::unsupported::<Raw_Cbor<T>>(header, add)),
            Major::Map => return Err(crate::unmarshal::unsupported::<Raw_Cbor<T>>(header, add)),
            Major::Other => return Err(crate::unmarshal::unsupported::<Raw_Cbor<T>>(header, add)),
        }
    }
}

/// Wrapper encoding a byte-target value with CBOR tag 34 (base64 text).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Base64<T>(pub T);

impl<T: Cbor_Bytes_Target> Cbor_Marshal for Base64<T> {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let raw = match self.0.cbor_raw_bytes() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let encoded = base64_encode(&raw);
        let tag = Tag {
            number: TAG_BASE64_NR,
            value: Value::Text(encoded),
        };
        return Ok(Value::Tag(Box::new(tag)));
    }
}

impl<T: Cbor_Bytes_Target> Cbor_Unmarshal for Base64<T> {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            let empty: [u8; 0] = [];
            return self.0.cbor_set_raw_bytes(&empty);
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let nr_result = crate::coding::decode_uint_as_u64(decoder, add);
                let nr = match nr_result {
                    Ok(value) => value,
                    Err(err) => return Err(decode_to_unmarshal_err(err)),
                };
                if nr == TAG_BASE64_NR {
                    let content_hdr = match unmarshal_next_header(decoder) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                    let csplit = header_split(content_hdr);
                    if csplit.0 != Major::Text && csplit.0 != Major::Bytes {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Tag_Value,
                        ));
                    }
                    let result = decode_bytes_for_tag(decoder, csplit.1, csplit.0);
                    let bytes = match result {
                        Ok(value) => value,
                        Err(err) => return Err(decode_to_unmarshal_err(err)),
                    };
                    let text = match std::str::from_utf8(&bytes) {
                        Ok(value) => value,
                        Err(_) => {
                            return Err(Unmarshal_Error::Decode_Data(
                                Decode_Data_Error::Bad_Tag_Value,
                            ))
                        }
                    };
                    let decoded = match base64_decode(text) {
                        Ok(value) => value,
                        Err(Base64_Error::Invalid) => {
                            return Err(Unmarshal_Error::Decode_Data(
                                Decode_Data_Error::Bad_Tag_Value,
                            ))
                        }
                    };
                    return self.0.cbor_set_raw_bytes(&decoded);
                }
                if nr == TAG_OBJECT_TYPE {
                    return Err(crate::unmarshal::unsupported::<Base64<T>>(header, add));
                }
                let next = match unmarshal_next_header(decoder) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                return self.cbor_unmarshal(decoder, next, depth + 1);
            }
            Major::Text => {
                let result = decode_bytes_for_tag(decoder, add, Major::Text);
                let bytes = match result {
                    Ok(value) => value,
                    Err(err) => return Err(decode_to_unmarshal_err(err)),
                };
                let text = match std::str::from_utf8(&bytes) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Tag_Value,
                        ))
                    }
                };
                let decoded = match base64_decode(text) {
                    Ok(value) => value,
                    Err(Base64_Error::Invalid) => {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Tag_Value,
                        ))
                    }
                };
                return self.0.cbor_set_raw_bytes(&decoded);
            }
            Major::Bytes => {
                let result = decode_bytes_for_tag(decoder, add, Major::Bytes);
                let bytes = match result {
                    Ok(value) => value,
                    Err(err) => return Err(decode_to_unmarshal_err(err)),
                };
                let text = match std::str::from_utf8(&bytes) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Tag_Value,
                        ))
                    }
                };
                let decoded = match base64_decode(text) {
                    Ok(value) => value,
                    Err(Base64_Error::Invalid) => {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Tag_Value,
                        ))
                    }
                };
                return self.0.cbor_set_raw_bytes(&decoded);
            }
            Major::Unsigned => return Err(crate::unmarshal::unsupported::<Base64<T>>(header, add)),
            Major::Negative => return Err(crate::unmarshal::unsupported::<Base64<T>>(header, add)),
            Major::Array => return Err(crate::unmarshal::unsupported::<Base64<T>>(header, add)),
            Major::Map => return Err(crate::unmarshal::unsupported::<Base64<T>>(header, add)),
            Major::Other => return Err(crate::unmarshal::unsupported::<Base64<T>>(header, add)),
        }
    }
}

impl Cbor_Marshal for Big_Int {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        if self.is_special() {
            return Err(Marshal_Error::Encode_Data(Encode_Data_Error::Bad_Tag_Value));
        }
        if self.sign_for_cbor() >= 0 {
            if self.magnitude_fits_u64() {
                return Ok(Value::U64(self.magnitude_to_u64()));
            }
            let bytes = self.to_be_bytes();
            let tag = Tag {
                number: TAG_UNSIGNED_BIG_NR,
                value: Value::Bytes(Bytes::new(bytes)),
            };
            return Ok(Value::Tag(Box::new(tag)));
        }
        let n = self.abs_minus_one();
        if n.magnitude_fits_u64() {
            return Ok(Value::Negative_U64(Negative_U64(n.magnitude_to_u64())));
        }
        let bytes = n.to_be_bytes();
        let tag = Tag {
            number: TAG_NEGATIVE_BIG_NR,
            value: Value::Bytes(Bytes::new(bytes)),
        };
        return Ok(Value::Tag(Box::new(tag)));
    }
}

impl Cbor_Unmarshal for Big_Int {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            self.set_zero();
            return Ok(());
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let nr_result = crate::coding::decode_uint_as_u64(decoder, add);
                let nr = match nr_result {
                    Ok(value) => value,
                    Err(err) => return Err(decode_to_unmarshal_err(err)),
                };
                if nr == TAG_UNSIGNED_BIG_NR || nr == TAG_NEGATIVE_BIG_NR {
                    let content_hdr = match unmarshal_next_header(decoder) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                    let csplit = header_split(content_hdr);
                    if csplit.0 != Major::Bytes {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Tag_Value,
                        ));
                    }
                    let result = decode_bytes_for_tag(decoder, csplit.1, Major::Bytes);
                    let bytes = match result {
                        Ok(value) => value,
                        Err(err) => return Err(decode_to_unmarshal_err(err)),
                    };
                    let mut parsed = Big_Int::from_be_bytes(&bytes);
                    if nr == TAG_NEGATIVE_BIG_NR {
                        parsed.add_one();
                        parsed.set_sign_negative();
                    }
                    *self = parsed;
                    return Ok(());
                }
                if nr == TAG_OBJECT_TYPE {
                    return Err(crate::unmarshal::unsupported::<Big_Int>(header, add));
                }
                let next = match unmarshal_next_header(decoder) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                return self.cbor_unmarshal(decoder, next, depth + 1);
            }
            Major::Unsigned => {
                let n_result = crate::coding::decode_uint_as_u64(decoder, add);
                let n = match n_result {
                    Ok(value) => value,
                    Err(err) => return Err(decode_to_unmarshal_err(err)),
                };
                self.set_from_u64(n);
                return Ok(());
            }
            Major::Negative => {
                let n_result = crate::coding::decode_uint_as_u64(decoder, add);
                let n = match n_result {
                    Ok(value) => value,
                    Err(err) => return Err(decode_to_unmarshal_err(err)),
                };
                self.set_from_integer(-1 - n as i128);
                return Ok(());
            }
            Major::Bytes => return Err(crate::unmarshal::unsupported::<Big_Int>(header, add)),
            Major::Text => return Err(crate::unmarshal::unsupported::<Big_Int>(header, add)),
            Major::Array => return Err(crate::unmarshal::unsupported::<Big_Int>(header, add)),
            Major::Map => return Err(crate::unmarshal::unsupported::<Big_Int>(header, add)),
            Major::Other => return Err(crate::unmarshal::unsupported::<Big_Int>(header, add)),
        }
    }
}
