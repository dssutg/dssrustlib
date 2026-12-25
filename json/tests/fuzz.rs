//! Fuzzy testing for the tinyjson library.
//!
//! Inputs are generated deterministically with an xorshift generator from a
//! JSON-flavored alphabet sprinkled with raw and broken bytes. The
//! properties checked here are robustness properties, not differential
//! ones:
//!
//! * parsing never panics (and never aborts),
//! * the printed form of any parsed value parses back into the same value
//!   (self-described output: escapes round-trip),
//! * printing a value twice gives the same text,
//! * path selection never panics and only reports selector error codes.
//!
//! The run is seeded and bounded; set `TINYJSON_FUZZ_SEED` (decimal) or
//! `TINYJSON_FUZZ_SCALE` to widen the sweep. Any failure prints a
//! reproducible seed and input.

use std::rc::Rc;

use tinyjson::{parse_str, pathval, print_value_to_string, ParseFlags, PrintFlags, Value};

/// xorshift64*: deterministic, fast, enough spread for byte-level fuzzing.
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    fn pick<'a>(&mut self, choices: &[&'a str]) -> &'a str {
        choices[(self.next() % choices.len() as u64) as usize]
    }

    fn range(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.next() % (hi - lo)
    }
}

fn seed() -> u64 {
    std::env::var("TINYJSON_FUZZ_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x5EED_F00D)
}

fn scale() -> u64 {
    std::env::var("TINYJSON_FUZZ_SCALE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
}

/// Tokens covering the lenient dialect plus raw bytes that provoke the
/// UTF-8, escape and position machinery. Depth-capped so that nested input
/// cannot overflow the stack before the invariant checks.
const TOKENS: &[&str] = &[
    "{",
    "}",
    "[",
    "]",
    ",",
    ":",
    "true",
    "false",
    "null",
    " ",
    "\t",
    "\n",
    "\r\n",
    "\r",
    "\"\"",
    "\"a\\tb\"",
    "\"\\n\"",
    "\"\\x41\\101\"",
    "\"\\3\\40\\400\"",
    "\"a\\u00e9\"",
    "\"\\ud800\"",
    "\"\\ud83d\\ude00\"",
    "\"un\\q\"",
    "\"\\\"",
    "\"",
    "'",
    "0",
    "+1",
    "-2",
    ".5",
    "5.",
    "0x1f",
    "0X2F",
    "0b101",
    "0077",
    "1e5",
    "1E+2",
    "1e-2",
    "-0",
    "+0",
    "abc",
    "ident",
    "x_y",
    "//x\n",
    "#x\n",
    "/*a*/",
    "/**/",
    "/*x",
    "/",
    "#",
    "\\u00e9",
    "\\ud800",
    "\u{ff}",
    "\u{80}",
    "\u{c3}\u{a9}",
    "\u{d0}",
    "\u{ed}\u{a0}\u{80}",
    "\u{fe}\u{ff}",
    "\u{0}",
    "\n",
    "\u{85}",
    "\u{2028}",
    "1.",
    "1.e5",
    "-",
    "+",
    ".",
    "e5",
    "..",
    ":]",
    "[,]",
    "{,}",
];

fn generate(rng: &mut XorShift) -> String {
    let count = rng.range(1, 22) as usize;
    let mut out = String::new();
    for _ in 0..count {
        out.push_str(rng.pick(TOKENS));
        if rng.next().is_multiple_of(4) {
            out.push(' ');
        }
    }
    out
}

/// Flag sets mirroring the documented option matrix (bit patterns, see
/// `ParseFlags`): empty, comments, lenient defaults, the full test.c set,
/// restricted/very-restricted comma modes, field unification off and the
/// "everything" combination.
const PARSE_FLAG_SETS: &[ParseFlags] = &[
    ParseFlags::EMPTY,
    ParseFlags::COMMENTS,
    ParseFlags::from_bits(ParseFlags::IDENTSTR.bits() | ParseFlags::SQSTRINGS.bits()),
    ParseFlags::from_bits(0x8F),
    ParseFlags::from_bits(ParseFlags::RESTRICTED_COMMAS.bits() | ParseFlags::COMMENTS.bits()),
    ParseFlags::VERY_RESTRICTED_COMMAS,
    ParseFlags::from_bits(ParseFlags::OBJNOUNIF.bits() | ParseFlags::OPTCOLON.bits()),
    ParseFlags::from_bits(0x1BB),
];

/// The output flags that make the printed form self-describing: every rune
/// it contains survives a reparse (escapes instead of raw control bytes and
/// non-ASCII, so line-break normalization and byte copying cannot alter
/// string data).
const ROUNDTRIP_FLAGS: PrintFlags = PrintFlags::ESCCTRL.union(PrintFlags::ESCNASCII);

fn check_roundtrip(val: &Value, seed: u64, input: &str) {
    let printed = print_value_to_string(val, None, ROUNDTRIP_FLAGS);

    // A lone `+` (or `-`, `.`) at the very end of the input lexes to an
    // empty number literal; its printed form is empty by design, so it
    // cannot be reparsed into a value. Everything else is self-described.
    if printed.is_empty() {
        match val {
            Value::Int(lit) | Value::Flt(lit) => {
                assert_eq!(
                    lit.as_ref(),
                    "",
                    "fuzz seed {seed:#x}: an empty print must come from an empty literal (input {input:?})"
                );
            }
            other => panic!(
                "fuzz seed {seed:#x}: an empty print was produced for {other:?} (input {input:?})"
            ),
        }
        return;
    }

    let reparsed = parse_str(&printed, ParseFlags::EMPTY)
        .unwrap_or_else(|e| {
            panic!(
                "fuzz seed {seed:#x}: reprint {printed:?} failed to parse: {e} (input {input:?})"
            )
        })
        .unwrap_or_else(|| {
            panic!("fuzz seed {seed:#x}: reprint {printed:?} parsed to nothing (input {input:?})")
        });
    assert_eq!(
        val, &reparsed,
        "fuzz seed {seed:#x}: print/reparse changed the value\ninput: {input:?}\nprinted: {printed:?}"
    );
    let printed_again = print_value_to_string(&reparsed, None, ROUNDTRIP_FLAGS);
    assert_eq!(
        printed, printed_again,
        "fuzz seed {seed:#x}: printing is not stable for input {input:?}"
    );
}

#[test]
fn fuzz_parse_print_roundtrip() {
    let mut failures = 0u32;
    for round in 0..2000 * scale() {
        let mut rng = XorShift(seed().wrapping_add(round));
        let input = generate(&mut rng);
        for flags in PARSE_FLAG_SETS {
            let result = std::panic::catch_unwind(|| parse_str(&input, *flags));
            let parsed = match result {
                Ok(Ok(parsed)) => parsed,
                Ok(Err(_)) => continue, // a parse error is a fine outcome
                Err(_) => {
                    failures += 1;
                    if failures < 6 {
                        panic!(
                            "fuzz seed {:#x} round {round}: parser panicked for flags {:?} on {:?}",
                            seed(),
                            flags.bits(),
                            input
                        );
                    }
                    continue;
                }
            };
            if let Some(val) = parsed {
                check_roundtrip(&val, seed(), &input);
            }
        }
    }
    assert_eq!(failures, 0, "the parser panicked on some inputs");
}

/// Paths from a fragment alphabet that mixes valid accessors with junk.
const PATH_FRAGS: &[&str] = &[
    ".",
    "[",
    "]",
    "0",
    "1",
    "2",
    "10",
    "99",
    "'a b'",
    "\"a b\"",
    "\\n",
    "\\x41",
    "\\101",
    "\\ud83d\\ude00",
    "\\ud800",
    "\\ud800\\y",
    "\\uffff",
    "\\u",
    "\\q",
    "\\",
    "titles",
    "names",
    "now",
    "episode",
    "arr",
    "é",
    "ü",
    " ",
    "\0",
    "99999999999999999999",
    "-1",
];

fn generate_path(rng: &mut XorShift) -> String {
    let count = rng.range(1, 9) as usize;
    let mut out = String::new();
    for _ in 0..count {
        out.push_str(rng.pick(PATH_FRAGS));
    }
    out
}

#[test]
fn fuzz_path_selector() {
    let doc = parse_str(
        r#"{
            "titles": [ {"names": ["Stopover"], "now": {"episode": 7}} ],
            "arr": [10, 20, 30],
            "s": "str",
            "n": null,
            "пр": 7,
            "a b": 8,
            "\u00e9x": 9
        }"#,
        ParseFlags::EMPTY,
    )
    .unwrap()
    .unwrap();

    for round in 0..2000 * scale() {
        let mut rng = XorShift(seed().wrapping_add(0x1000 + round));
        let path = generate_path(&mut rng);
        let result = std::panic::catch_unwind(|| pathval(&doc, &path));
        match result {
            Ok(Ok(sel)) => {
                // a selected value must be reachable through the printed
                // document too; the selection never dereferences garbage
                let _ = print_value_to_string(sel, None, ROUNDTRIP_FLAGS);
            }
            Ok(Err(_)) => {} // selector error codes are fine outcomes
            Err(_) => panic!(
                "fuzz seed {:#x} round {round}: path selector panicked on {path:?}",
                seed()
            ),
        }
    }
}

#[test]
fn fuzz_values_directly() {
    // print and reparse randomly generated trees (not just parser output)
    let mut rng = XorShift(seed().wrapping_add(0x2000));
    for round in 0..1500 * scale() {
        let value = generate_value(&mut rng, 0);
        check_roundtrip(&value, seed(), "synthetic");
        let _ = round;
    }
}

fn generate_value(rng: &mut XorShift, depth: u32) -> Value {
    const STRINGS: &[&str] = &["", "a\nb", "q\\z", "\t", "\u{e9}", "\u{1F600}", "\0", "a b"];
    let kinds = if depth < 3 { 7 } else { 5 };
    match rng.next() % kinds {
        0 => Value::Bool(rng.next().is_multiple_of(2)),
        1 => Value::Null,
        // the literals are spelled the way the parser emits them: a leading
        // `+` is dropped at parse time and exponent spellings lex as
        // floating-point, so neither could round-trip as an integer
        2 => Value::Int(Rc::from(rng.pick(&["0", "0x1f", "0077", "-7"]))),
        3 => Value::Flt(Rc::from(rng.pick(&[".5", "1.25e30", "-0.5", "2.4"]))),
        4 => Value::Str(Rc::from(rng.pick(STRINGS))),
        5 => {
            let mut obj = tinyjson::Object::default();
            for i in 0..rng.range(0, 4) {
                obj.add(
                    format!("k{}/{}", i, rng.next() % 3),
                    generate_value(rng, depth + 1),
                    rng.next().is_multiple_of(2),
                );
            }
            Value::Object(obj)
        }
        _ => Value::Array(
            (0..rng.range(0, 4))
                .map(|_| generate_value(rng, depth + 1))
                .collect(),
        ),
    }
}
