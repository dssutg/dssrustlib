# AGENTS.md

Guidance for coding agents working in this repository.

## What this repository is

Pure Rust, zero external crates (standard library only). Two targets:

* the `tinyjson` library (`src/lib.rs` and the modules under `src/`),
* the `jsonfmt` one-pass formatter binary (`src/bin/jsonfmt/`).

Unsafe code is forbidden (`#![forbid(unsafe_code)]` in `src/lib.rs`), and
the library is documented with `#![warn(missing_docs)]`.

## Commands

```console
cargo build                      # library + jsonfmt
cargo test                       # unit + integration + doc + fuzz tests
cargo clippy --all-targets       # expected clean of warnings
cargo fmt --check                # rustfmt-enforced formatting
scripts/coverage                 # enforce the 100% line-coverage rule
```

## Coverage (100% of instrumented lines, enforced)

`scripts/coverage` enforces that **every instrumented line of `src/` runs at
least once somewhere in the test suite** — across unit tests, integration
tests, doc tests and the `jsonfmt` binary under test. The metric is llvm-cov's
own per-line data (the `DA:line,hits` rows of its LCOV trace): a line fails
the gate when every test binary that contains it executed it zero times.
There are no file exclusion regexes, no per-file thresholds and no other
reliefs; regenerating test fixtures to satisfy the gate instead of fixing the
code is not acceptable either.

* Run `scripts/coverage` to enforce, `scripts/coverage --list` to see any
  uncovered lines, both on the stable toolchain.
* Modules do NOT keep `#[cfg(test)]` mods inside `src/`: unit tests live in
  `tests/unit_*.rs` integration files instead, so the coverage gate measures
  the production code only. (llvm-cov would otherwise also measure the test
  code itself, whose match-arm regions can be counted oddly.) The helper
  functions those tests need are `pub` (`utf8::len1`, `utf8::decode_rune`).
* **Do not chase llvm-cov's table summary for this rule.** Its file-level
  "lines missed" column merges generic-function instantiations in a way that
  can report phantom misses for lines demonstrably executed elsewhere (and
  occasionally skips ones); the per-line rendering (the LCOV `DA` rows, or
  `cargo llvm-cov --all-targets --text`) with counts merged across all test
  binaries is the ground truth the gate consumes -- a line counts as covered
  when at least one binary executed it.
* **Provably-unreachable code** (an invariant the type system cannot express,
  a `?`-failure arm nothing can provoke, defensive `expect`/`unreachable!`)
  is allowed to exist, but must either be restructured so it has no
  unexecuted lines, or annotated directly above with the nightly-only
  attribute so coverage ignores exactly it:

  ```rust
  // Unreachable because <the exact proof>; kept because <why the code
  // must exist>. Reviewed when the proof changes.
  #[cfg_attr(coverage_nightly, coverage(off))]
  fn defensive_guard(x: Foo) -> ! {
      unreachable!("...")
  }
  ```

  The attribute only applies to functions, methods, closures and modules —
  a dead `match` arm or `if` branch must be moved into such a helper, be
  given a `debug_assert!`-style restructuring, or removed. Each annotation
  must state (a) the proof of unreachability and (b) why the code is kept;
  annotations without both do not pass review, and adding one requires the
  `scripts/coverage --nightly` run (annotation-gated code is inert on
  stable, which keeps ordinary builds and tests unaffected). The repository
  currently contains **no** such annotations: every instrumented line is
  genuinely covered by tests.
* **Fuzzing** (`tests/fuzz.rs`, `tests/fuzz_jsonfmt.rs`) is part of the test
  suite the gate runs. The fuzzers are deterministic (seeded xorshift, fixed
  iteration bounds; `TINYJSON_FUZZ_SEED` and `TINYJSON_FUZZ_SCALE` widen a
  run), check robustness (*no panics, no aborts, sane exit codes*) and
  round-trip properties (print→reparse preserves values; the formatter's
  output is a fixed point for whitespace indents). When fuzzing finds a real
  counterexample: fix the bug, then pin the exact input as a regression test
  next to the fuzz suite and note it in the commit message.

## Layout map

| Path | Contents |
| ---- | -------- |
| `src/utf8.rs` | Rune helpers: validity rules, the whitespace/newline rune sets, hex/octal digit values, identifier character classes. |
| `src/stream.rs` | `RuneSource`: byte-level UTF-8 decoding with lookahead-byte resynchronization of broken sequences, single-rune pushback, line/column counting. The subtlest part of the codebase — read its notes before touching it. |
| `src/value.rs` | `Value` (array/bool/null/int/float/object/string), `Object` (ordered pairs), pair unification and removal helpers. |
| `src/error.rs` | `ErrorCode` with its human-readable messages, `Error` (code + line + column). Do not change message strings without updating the test fixtures. |
| `src/flags.rs` | `ParseFlags` and `PrintFlags` bitsets. |
| `src/lexer.rs` | Tokenizer: numbers (hex/bin/octal prefixes, `+`/`-`/`.` starts), strings (escapes incl. `\uXXXX` surrogate pairs and octal), keywords/identifiers, comments. |
| `src/parser.rs` | Recursive descent parser: values, lists with the `list_sep` comma policy, key/pair parsing, error position recording. |
| `src/printer.rs` | Serializer with all `PrintFlags` layout and escaping behavior. |
| `src/selector.rs` | Path expression lexer and evaluator (`pathval`). |
| `src/bin/jsonfmt/main.rs` | CLI argument parsing for `jsonfmt`. |
| `src/bin/jsonfmt/fmt.rs` | The one-pass formatter engine (its own lenient lexer, brace-level tracking, printing). |
| `tests/*.rs` | Integration tests; `tests/fuzz.rs` and `tests/fuzz_jsonfmt.rs` are the fuzz suites. |
| `tests/*.json` | Shared input documents used by tests. |
| `tests/expected/` | Expected output fixtures (see below). |
| `scripts/coverage` | Enforces the 100% instrumented-line coverage rule. |
| `scripts/uncovered.py` | Lists uncovered source lines from an LCOV trace (dev helper). |

## Test data and fixtures

`tests/expected/*.print`, `*.fmt` (and their flag-suffixed variants like
`.fmt.eau`, `.fmt.compact`, `.fmt.i2`) and `*.replaced` are byte-exact
reference outputs for the corresponding input in `tests/`. They pin the
exact bytes of both the parser/printer pipeline and the `jsonfmt` binary,
including error messages, positions and exit codes (asserted in
`tests/jsonfmt_cli.rs`). If a change legitimately alters output, regenerate
the fixtures and explain the change in the commit message; do not tweak a
fixture to make a failing test pass silently.

`tests/simple_err.json` and `tests/error1.json`/`error2.json` are *meant*
to exercise error paths. Several other inputs are intentionally lenient to
parse (missing commas, comments, duplicate keys, broken UTF-8) depending on
the flags used by each test.

## Behavior notes

* Error positions: line/column counters count *runes consumed* (newlines
  for the line counter), not 1-based line numbers; an error right after a
  line break is attributed to the start of that next line. Zero counters
  are clamped to one when reported. This is asserted by tests.
* Number literals are stored as text (`Value::Int`/`Value::Flt` hold the
  lexeme); a leading `+` is dropped and the exponent marker/hex digits are
  normalized to lower case, everything else round-trips verbatim.
* The stream reader replays the bytes of broken UTF-8 sequences (after the
  lead byte) through a lookahead buffer; with `ParseFlags::USEREPCHR` a
  U+FFFD replacement is produced per broken sequence, otherwise
  `ErrorCode::BadRune` is reported. Do not "simplify" the lead-byte
  handling: the exact split of which bytes are replayed and which are
  dropped is pinned by unit tests and fixtures.
* Strings inside the lexer are built as valid UTF-8 (`String`); embedded
  NUL and odd escapes all go through the same path.
* `list_sep` implements three comma policies (lenient, restricted,
  very restricted) — it is shared by the parser's array and object lists.

## Conventions

* Keep the zero-dependency rule: nothing from crates.io, and no unsafe.
* Unit tests live in `tests/unit_*.rs` (not inside `src/`), so the coverage
  gate measures only production code; cross-module behavior tests belong in
  their own `tests/*.rs` files.
* Formatting is rustfmt; keep clippy clean.
* Keep comments meaningful and current: position/counter semantics, escape
  quirks and normalization rules are the parts most worth documenting.
