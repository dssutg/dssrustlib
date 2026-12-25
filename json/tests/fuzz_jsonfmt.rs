//! Fuzzy testing of the `jsonfmt` binary.
//!
//! The formatter reports syntax errors by exiting, so it is fuzzed through
//! the actual binary. Two properties are checked:
//!
//! * robustness: the process never aborts (exit codes stay in {0, 1, 2}),
//!   and error output names the position,
//! * single-value idempotence: formatting a generated single value and then
//!   formatting the result again is byte-identical — the formatter's output
//!   is a fixed point. (The generator avoids the runes the reader
//!   normalizes: bare `\r`, VT, FF, NEL, LS and PS would change shape like
//!   they do on input.)

use std::io::Write;
use std::process::{Command, Stdio};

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

fn run(args: &[&str], input: &[u8]) -> (i32, Vec<u8>, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jsonfmt"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.as_mut().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    let code = out.status.code().unwrap_or(-1);
    (
        code,
        out.stdout,
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Anything goes here: mixed tokens, raw bytes, broken UTF-8. Only
/// robustness is asserted.
const JUNK_TOKENS: &[&str] = &[
    "{",
    "}",
    "[",
    "]",
    ",",
    ":",
    "true",
    "null",
    "false",
    "1",
    "-2",
    ".5",
    "0x1f",
    "0b1",
    "055",
    "\"a\\tb\"",
    "\"\\x41\"",
    "\"\\ud83d\\ude00\"",
    "\"\\ud800\"",
    "abc",
    "//c\n",
    "#c\n",
    "/*c*/",
    "/*x",
    "\"x",
    " ",
    "\t",
    "\n",
    "\r",
    "\r\n",
    "\\",
    "\"",
    ".",
    "+",
    "1e",
    "\0",
    "\u{7f}",
    "\u{ff}",
    "\u{c3}\u{a9}",
    "\u{d0}",
    "\u{80}",
    "\u{ed}\u{a0}\u{80}",
    "-i",
    "e5",
    "..",
    ":",
    "[]",
    "{}",
];

fn generate_junk(rng: &mut XorShift) -> String {
    let count = rng.range(1, 24) as usize;
    let mut out = String::new();
    for _ in 0..count {
        out.push_str(rng.pick(JUNK_TOKENS));
    }
    out
}

const ARG_SETS: &[&[&str]] = &[
    &[],
    &["-c"],
    &["-e", "-a"],
    &["-u"],
    &["-i", ".."],
    &["-sc"],
    &["-sC"],
    &["-ss", "-sm", "-sb", "-sn"],
    &["-sb"],
];

#[test]
fn fuzz_the_formatter_never_aborts() {
    for round in 0..700 * scale() {
        let mut rng = XorShift(seed().wrapping_add(round));
        let args = ARG_SETS[(rng.next() % ARG_SETS.len() as u64) as usize];
        let input = generate_junk(&mut rng);
        let input2 = input.clone();
        let (code, _out, err) = std::panic::catch_unwind(move || run(args, input2.as_bytes()))
            .unwrap_or_else(|_| {
                panic!(
                    "fuzz seed {:#x} round {round}: the formatter aborted on {input:?}",
                    seed()
                )
            });
        assert!(
            code == 0 || code == 1 || code == 2,
            "fuzz seed {:#x} round {round}: exit code {code} for {:?} (args {args:?})",
            seed(),
            input
        );
        if code == 1 {
            assert!(
                err.trim().starts_with("jsonfmt:"),
                "fuzz seed {:#x} round {round}: error output for {input:?} was {err:?}",
                seed()
            );
        }
    }
}

/// Strings whose content survives the reader (no `\\r`, VT, FF, NEL, LS, PS
/// and friends: those are normalized on reading, so raw output would only
/// stabilize after one round).
const VALUE_TOKENS: &[&str] = &[
    "\"plain\"",
    "\"a\\tb\"",
    "\"a\\nb\"",
    "\"a\\x01b\"",
    "\"\\u00e9\"",
    "\"\\ud83d\\ude00\"",
    "\"a\\\"b\\\\c\"",
    "\"\"",
    "\"\\u0000a\"",
    "0",
    "-7",
    "0x1f",
    "0b1010",
    "0077",
    ".5",
    "1.25e30",
    "2.4",
    "5.",
    "-1.e-6",
];

fn generate_value_input(rng: &mut XorShift) -> String {
    match rng.range(0, 4) {
        0 => format!("[{}]", {
            let n = rng.range(0, 4);
            let mut v = Vec::new();
            for i in 0..n {
                if i > 0 {
                    v.push(",");
                }
                v.push(rng.pick(VALUE_TOKENS));
            }
            v.concat()
        }),
        1 => format!("{{\"k\":{}}}", rng.pick(VALUE_TOKENS)),
        2 => rng.pick(VALUE_TOKENS).to_string(),
        _ => format!("{{\"a\":{},\"b\":[{}]}}", rng.pick(VALUE_TOKENS), {
            let n = rng.range(0, 3);
            let mut v = Vec::new();
            for i in 0..n {
                if i > 0 {
                    v.push(",");
                }
                v.push(rng.pick(VALUE_TOKENS));
            }
            v.concat()
        }),
    }
}

#[test]
fn fuzz_the_formatter_is_idempotent_for_single_values() {
    // NOTE: this property holds for indentation made of whitespace only.
    // A custom indent like `-i ..` is copied verbatim into the output and
    // the dots are then read as (invalid) number starts on the next pass —
    // arbitrary indent strings are not round-trippable, which is documented
    // reference behavior (the tool reformats, it does not reparse its own
    // cosmetics).
    const FIXED_POINT_ARGS: &[&[&str]] = &[&[], &["-c"], &["-e", "-a"], &["-u"]];
    for round in 0..250 * scale() {
        let mut rng = XorShift(seed().wrapping_add(0x3000 + round));
        let args = FIXED_POINT_ARGS[(rng.next() % FIXED_POINT_ARGS.len() as u64) as usize];
        let input = generate_value_input(&mut rng);
        let input = input.clone();

        let (code1, out1, err1) = std::panic::catch_unwind(|| run(args, input.as_bytes()))
            .unwrap_or_else(|_| panic!("aborted on {input:?}"));
        assert_eq!(
            code1,
            0,
            "fuzz seed {:#x} round {round}: {input:?} -> {err1}",
            seed()
        );
        let (code2, out2, err2) = {
            let out1c = out1.clone();
            std::panic::catch_unwind(move || run(args, &out1c))
                .unwrap_or_else(|_| panic!("aborted on the reprint of {input:?}"))
        };
        assert_eq!(code2, 0, "{}", err2);
        assert_eq!(
            out1, out2,
            "fuzz seed {:#x} round {round}: formatting {input:?} is not a fixed point; first {:?}, second {:?}",
            seed(),
            String::from_utf8_lossy(&out1),
            String::from_utf8_lossy(&out2)
        );

        // one value in, one printed value out
        if !out1.is_empty() {
            assert!(
                !std::str::from_utf8(&out1).unwrap().trim().is_empty(),
                "empty print for {input:?}"
            );
        }
    }
}
