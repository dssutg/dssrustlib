// Conversion and formatting routines.
//
// Port of `utils/conv.odin`. Port adaptations:
// - `strconv.parse_u64_of_base`/`parse_i64_of_base` are ported below with the
//   same sign/`_` handling and wrapping overflow (Odin integer arithmetic is
//   unchecked); the typed `parse_decimal_*` wrappers add the same bit-size
//   range checks.
// - `strconv.write_float` with the 'f' format and shortest representation
//   maps onto Rust's `Display` for f32/f64, which also never uses an exponent.
// - Allocator-returning procs return owned `String`.

// bool_to_string converts boolean to its lowercase string representation.
pub fn bool_to_string(b: bool) -> &'static str {
    if b {
        "true"
    } else {
        "false"
    }
}

// string_to_bool converts common string representations to bool.
// Returns true for: "1", "t", "true", "y", "yes", "on" (case-insensitive).
// Any other value returns false.
pub fn string_to_bool(s: &str) -> bool {
    match s.len() {
        1 => {
            // "t", "y", or "1"
            match s.as_bytes()[0] {
                b'T' | b't' | b'Y' | b'y' | b'1' => true,
                _ => false,
            }
        }
        2 => {
            // "on"
            let b = s.as_bytes();
            (b[0] == b'O' || b[0] == b'o') && (b[1] == b'N' || b[1] == b'n')
        }
        3 => {
            // "yes"
            let b = s.as_bytes();
            (b[0] == b'Y' || b[0] == b'y')
                && (b[1] == b'E' || b[1] == b'e')
                && (b[2] == b'S' || b[2] == b's')
        }
        4 => {
            // "true"
            let b = s.as_bytes();
            (b[0] == b'T' || b[0] == b't')
                && (b[1] == b'R' || b[1] == b'r')
                && (b[2] == b'U' || b[2] == b'u')
                && (b[3] == b'E' || b[3] == b'e')
        }
        _ => false,
    }
}

// parse_u64_of_base is the core:strconv.parse_u64_of_base: an optional '+'
// sign is allowed, '_' separators are skipped, the scan stops at the first
// non-digit and the trailing garbage makes the result invalid.
pub fn parse_u64_of_base(s: &str, base: i64) -> (u64, bool) {
    let mut value: u64 = 0;
    let mut s = s.as_bytes();

    if s.is_empty() {
        return (value, false);
    }

    if s.len() > 1 && s[0] == b'+' {
        s = &s[1..];
    }

    let mut i: usize = 0;
    for &r in s {
        if r == b'_' {
            i += 1;
            continue;
        }
        let v = digit_value(r) as u64;
        if v >= base as u64 {
            break;
        }
        value = value.wrapping_mul(base as u64);
        value = value.wrapping_add(v);
        i += 1;
    }
    s = &s[i..];

    let ok = s.is_empty();
    (value, ok)
}

// parse_i64_of_base is the core:strconv.parse_i64_of_base.
pub fn parse_i64_of_base(s: &str, base: i64) -> (i64, bool) {
    let mut value: i64 = 0;
    let mut s = s.as_bytes();

    if s.is_empty() {
        return (value, false);
    }

    let mut neg = false;
    if s.len() > 1 {
        match s[0] {
            b'-' => {
                neg = true;
                s = &s[1..];
            }
            b'+' => {
                s = &s[1..];
            }
            _ => {}
        }
    }

    let mut i: usize = 0;
    for &r in s {
        if r == b'_' {
            i += 1;
            continue;
        }
        let v = digit_value(r) as i64;
        if v >= base {
            break;
        }
        value = value.wrapping_mul(base);
        value = value.wrapping_add(v);
        i += 1;
    }
    s = &s[i..];

    if neg {
        value = -value;
    }
    let ok = s.is_empty();
    (value, ok)
}

// digit_value is the core:strconv._digit_value ('0'..'9' -> 0..9,
// 'a'..'z' -> 10..35, 'A'..'Z' -> 10..35, otherwise 16, which aborts decimal
// parsing since 16 >= base).
pub fn digit_value(r: u8) -> u8 {
    match r {
        b'0'..=b'9' => r - b'0',
        b'a'..=b'z' => r - b'a' + 10,
        b'A'..=b'Z' => r - b'A' + 10,
        _ => 16,
    }
}

// parse_decimal_uint8 is a type-safe wrapper around strconv.parse_u64_of_base
// with the bit-size range check.
pub fn parse_decimal_uint8(s: &str) -> (u8, bool) {
    let (x, ok) = parse_u64_of_base(s, 10);
    if !ok || x > u64::from(u8::MAX) {
        return (0, false);
    }
    (x as u8, ok)
}

// parse_decimal_int8 is a type-safe wrapper around strconv.parse_i64_of_base
// with the bit-size range check.
pub fn parse_decimal_int8(s: &str) -> (i8, bool) {
    let (x, ok) = parse_i64_of_base(s, 10);
    if !ok || x < i8::MIN as i64 || x > i8::MAX as i64 {
        return (0, false);
    }
    (x as i8, ok)
}

// parse_decimal_uint16 is a type-safe wrapper around strconv.parse_u64_of_base
// with the bit-size range check.
pub fn parse_decimal_uint16(s: &str) -> (u16, bool) {
    let (x, ok) = parse_u64_of_base(s, 10);
    if !ok || x > u64::from(u16::MAX) {
        return (0, false);
    }
    (x as u16, ok)
}

// parse_decimal_int16 is a type-safe wrapper around strconv.parse_i64_of_base
// with the bit-size range check.
pub fn parse_decimal_int16(s: &str) -> (i16, bool) {
    let (x, ok) = parse_i64_of_base(s, 10);
    if !ok || x < i16::MIN as i64 || x > i16::MAX as i64 {
        return (0, false);
    }
    (x as i16, ok)
}

// parse_decimal_uint32 is a type-safe wrapper around strconv.parse_u64_of_base
// with the bit-size range check.
pub fn parse_decimal_uint32(s: &str) -> (u32, bool) {
    let (x, ok) = parse_u64_of_base(s, 10);
    if !ok || x > u64::from(u32::MAX) {
        return (0, false);
    }
    (x as u32, ok)
}

// parse_decimal_int32 is a type-safe wrapper around strconv.parse_i64_of_base
// with the bit-size range check.
pub fn parse_decimal_int32(s: &str) -> (i32, bool) {
    let (x, ok) = parse_i64_of_base(s, 10);
    if !ok || x < i32::MIN as i64 || x > i32::MAX as i64 {
        return (0, false);
    }
    (x as i32, ok)
}

// format_float32 is a type-safe wrapper around strconv.write_float
// with the 'f' format, shortest representation, and 32-bit size.
// The returned string is allocated with allocator, so the caller must delete it.
//
// The Odin 'f'+shortest format prefixes non-negative values with '+' (as
// produced by strconv.write_float); Rust's `Display` never has a sign, so it
// is added here.
pub fn format_float32(x: f32) -> String {
    plus_prefixed(format!("{}", x))
}

// format_float64 is a type-safe wrapper around strconv.write_float
// with the 'f' format, shortest representation, and 64-bit size.
// The returned string is allocated with allocator, so the caller must delete it.
pub fn format_float64(x: f64) -> String {
    plus_prefixed(format!("{}", x))
}

fn plus_prefixed(s: String) -> String {
    if s.starts_with('-') || s.starts_with('+') {
        s
    } else {
        format!("+{}", s)
    }
}

// format_hms_time returns the textual HH:MM:SS representation of the
// provided time in seconds.
// The returned string is allocated with allocator, so the caller must delete it.
pub fn format_hms_time(seconds: u64) -> String {
    // Buffer enough to hold the worst case when
    // seconds is 2^64-1, which is "5124095576030431:00:15".
    let mut buf = [0u8; 22];

    // Convert total seconds to hours (hh), minutes (mm), and seconds (ss).
    // Both mm and ss are always within 0..59 range, but hh maybe be larger.
    let mut ss = seconds;
    let mut mm = ss / 60;
    ss %= 60;
    let mut hh = mm / 60;
    mm %= 60;

    // Fast path for the two-digit hour.
    if hh <= 99 {
        buf[0] = (hh / 10) as u8 + b'0';
        buf[1] = (hh % 10) as u8 + b'0';
        buf[2] = b':';
        buf[3] = (mm / 10) as u8 + b'0';
        buf[4] = (mm % 10) as u8 + b'0';
        buf[5] = b':';
        buf[6] = (ss / 10) as u8 + b'0';
        buf[7] = (ss % 10) as u8 + b'0';
        return String::from_utf8_lossy(&buf[..8]).into_owned();
    }

    // Slower path for larger hours.
    // Build the string in reverse.
    let mut i = buf.len();

    // Format MM:SS:.
    buf[i - 1] = (ss % 10) as u8 + b'0';
    buf[i - 2] = (ss / 10) as u8 + b'0';
    buf[i - 3] = b':';
    buf[i - 4] = (mm % 10) as u8 + b'0';
    buf[i - 5] = (mm / 10) as u8 + b'0';
    buf[i - 6] = b':';

    // Format HH.
    i -= 7;
    while hh != 0 {
        buf[i] = (hh % 10) as u8 + b'0';
        hh /= 10;
        i -= 1;
    }

    // i is behind the first hour digit in the string, so add 1 to it.
    String::from_utf8_lossy(&buf[i as usize + 1..]).into_owned()
}

// format_hm_time returns the textual HH:MM representation of the
// provided time in seconds.
// The returned string is allocated with allocator, so the caller must delete it.
pub fn format_hm_time(seconds: u64) -> String {
    // Buffer enough to hold the worst case when
    // seconds is 2^64-1, which is "5124095576030431:00".
    let mut buf = [0u8; 19];

    // Convert total seconds to hours (hh), minutes (mm), and seconds (ss).
    // Both mm and ss are always within 0..59 range, but hh maybe be larger.
    let mut mm = seconds / 60;
    let mut hh = mm / 60;
    mm %= 60;

    // Fast path for the two-digit hour.
    if hh <= 99 {
        buf[0] = (hh / 10) as u8 + b'0';
        buf[1] = (hh % 10) as u8 + b'0';
        buf[2] = b':';
        buf[3] = (mm / 10) as u8 + b'0';
        buf[4] = (mm % 10) as u8 + b'0';
        return String::from_utf8_lossy(&buf[..5]).into_owned();
    }

    // Slower path for larger hours.
    // Build the string in reverse.
    let mut i = buf.len();

    // Format MM:.
    buf[i - 1] = (mm % 10) as u8 + b'0';
    buf[i - 2] = (mm / 10) as u8 + b'0';
    buf[i - 3] = b':';

    // Format HH.
    i -= 4;
    while hh != 0 {
        buf[i] = (hh % 10) as u8 + b'0';
        hh /= 10;
        i -= 1;
    }

    // i is behind the first hour digit in the string, so add 1 to it.
    String::from_utf8_lossy(&buf[i as usize + 1..]).into_owned()
}

// format_ipv4_octets returns the string representation of an IP address
// provided as 4 octets. The format is a.b.c.d (e.g., 127.0.0.1).
// The returned string is allocated with allocator, so the caller must delete it.
pub fn format_ipv4_octets(a: u8, b: u8, c: u8, d: u8) -> String {
    let mut sb = String::with_capacity(15); // enough to hold xxx.xxx.xxx.xxx

    sb.push_str(&a.to_string());
    sb.push('.');
    sb.push_str(&b.to_string());
    sb.push('.');
    sb.push_str(&c.to_string());
    sb.push('.');
    sb.push_str(&d.to_string());

    sb
}

// format_ipv4_octet_slice returns the string representation of an IP address
// provided as octets in the byte slice. The format is a.b.c.d (e.g., 127.0.0.1).
// The minimum slice length is assumed to be 4, or this function will panic.
// The returned string is allocated with allocator, so the caller must delete it.
pub fn format_ipv4_octet_slice(octets: &[u8]) -> String {
    let mut sb = String::with_capacity(15); // enough to hold xxx.xxx.xxx.xxx

    sb.push_str(&octets[0].to_string());
    sb.push('.');
    sb.push_str(&octets[1].to_string());
    sb.push('.');
    sb.push_str(&octets[2].to_string());
    sb.push('.');
    sb.push_str(&octets[3].to_string());

    sb
}
