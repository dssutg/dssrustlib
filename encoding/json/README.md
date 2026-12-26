# tinyjson

A tiny JSON library: a parser, a printer/serializer and a path selector,
plus the `jsonfmt` one-pass formatting tool. Written in pure Rust with no
external dependencies.

```text
[package]
tinyjson      -- the library
jsonfmt       -- the formatter binary
```

## Features

* A streaming parser over any [`std::io::Read`] input with a recursive
  descent implementation. The document model keeps object field order and
  number literals exactly as written (`0x1f`, `0b1010`, `0077`, `1e+5`,
  `.5`, `-0` round-trip verbatim).
* A configurable printer: indentation styles, custom indent strings,
  control-character and non-ASCII escaping, quote elision for identifiers.
* A path selector to reach values inside parsed trees by short expressions
  like `.titles[0]` or `.'quoted name'[3]`.
* Lenient input parsing options: C-like comments, optional commas, single
  quoted strings, bare identifiers as strings, optional colons and
  case-insensitive object field unification.
* Careful UTF-8 stream reading: broken sequences either fail the parse or
  are replaced by U+FFFD with the stream resynchronized, so input positions
  stay meaningful.
* The `jsonfmt` binary formats JSON inputs in a single pass: it reads one
  value after another and prints them out immediately, without keeping the
  whole tree in memory.

## Library usage

```rust
use tinyjson::{print_value_to_string, ParseFlags, PrintFlags};

let src = r#"{"name": "bob", "petnames": ["first", "second"]}"#;
let val = tinyjson::parse_str(src, ParseFlags::EMPTY)
    .expect("a parse error")
    .expect("nonempty input");

// one of the petnames:
let petname = tinyjson::pathval(&val, ".petnames[0]").unwrap();

// format it back
let printed = print_value_to_string(&val, Some("  "), PrintFlags::OPTIMIZE_STRS);
```

Reading from a file and selecting inside the tree:

```rust
use tinyjson::{pathval, print_value, ParseFlags, PrintFlags};

let file = std::fs::File::open("doc.json")?;
let val = tinyjson::parse_reader(file, ParseFlags::COMMENTS | ParseFlags::USEREPCHR)?
    .expect("nonempty input");
let title = pathval(&val, ".titles[0].names[0]")?;
let mut out = std::io::stdout().lock();
print_value(&mut out, title, 0, Some("\t"), PrintFlags::EMPTY)?;
```

Errors carry their source position:

```rust
use tinyjson::ParseFlags;

if let Err(err) = tinyjson::parse_str("{}", ParseFlags::EMPTY) {
    eprintln!("error: {}", err); // e.g. "expected value near line 2, column 8"
}
```

## Parser options

Flags combine with `|`; several may be passed at once. Without them the
parser accepts plain JSON with a small extra set of defaults described by
each option.

| Flag | Meaning |
| ---- | ------- |
| `ParseFlags::COMMENTS` | Allow C-like multi-line and single-line comments. |
| `ParseFlags::OPTCOMMA` | Accept optional commas at the end of array and object lists. |
| `ParseFlags::USEREPCHR` | Use replacement characters for bad runes; broken UTF-8 sequences are resynchronized as well. Without this flag a broken sequence fails the parse. |
| `ParseFlags::IDENTSTR` | Use unknown identifiers (not keywords) as string literals. |
| `ParseFlags::SQSTRINGS` | Allow single quoted strings. |
| `ParseFlags::RESTRICTED_COMMAS` | Basic restriction on commas: lists need commas between elements; optional (trailing) commas are still allowed. |
| `ParseFlags::VERY_RESTRICTED_COMMAS` | All restrictions on commas: no optional commas at all. |
| `ParseFlags::OPTCOLON` | The `:` token is optional. It is always required otherwise. |
| `ParseFlags::OBJNOUNIF` | No field unification: repeated keys in one object are kept as separate pairs. Fields are unified by default, so the last value of a repeated key wins. |

Number literals keep their spelling: a leading `+` and the exponent `+` are
normalized away, the exponent marker and hexadecimal digits are normalized
to lower case (`1E+6` becomes `1e6`), while prefixes like `0x`, `0b`, extra
leading zeros and missing leading digits (`.5`, `5.`) are preserved as
written. Raw control characters are also allowed inside string literals,
and line breaks inside them are normalized to `\n`.

Reported positions count the newline runes consumed so far and the runes
consumed since the last newline, so an error detected right after a line
break is attributed to the start of the next line.

## Printer options

| Flag | Meaning |
| ---- | ------- |
| `PrintFlags::ALLMAN` | Put `[` and `{` according to Eric Allman's style. |
| `PrintFlags::ESCCTRL` | Escape ASCII control characters. |
| `PrintFlags::ESCNASCII` | Escape all non-ASCII characters with `\u` using UTF-16. |
| `PrintFlags::ESCUPPER` | Escape with upper case hexadecimal digits; the default is lower case. |
| `PrintFlags::OPTCOLONS` | Do not print the `:` token; a space is printed instead when printing without indentation. |
| `PrintFlags::ARROPTCOMMAS` | Print `,` at the end of each array list. It is not printed by default. |
| `PrintFlags::OBJOPTCOMMAS` | Print `,` at the end of each key-pair list. It is not printed by default. |
| `PrintFlags::OPTIMIZE_STRS` | Avoid quote marks as much as possible: strings that are valid identifiers are printed unquoted. |
| `PrintFlags::ARRNOCOMMAS` | Never print `,` between array elements; a space is printed instead when printing without indentation. |
| `PrintFlags::OBJNOCOMMAS` | Never print `,` between key-value pairs; a space is printed instead when printing without indentation. |

Indentation is `Some(indent string)`: each nesting level repeats the string.
`None` prints the whole value on one line.

## Path selector

Paths are made of `.`-separated field names and `[index]` array elements.
Names may be bare identifiers or quoted strings (single or double quotes)
with C-style escapes: `\n`, `\t`, `\a`, `\v`, `\b`, `\r`, `\f`, `\e`,
`\xNN`, octal `\ooo` and `\uXXXX` (including surrogate pairs). An empty
path selects the root value itself.

```rust
let value = tinyjson::pathval(&tree, ".icons[0].src")?;
let name = tinyjson::pathval(&tree, ".'quoted field'")?;
```

The call returns one of the selector errors (`key not found`,
`index out of bounds`, `attempt to index non-array` and so on) when the
path does not match the tree.

## The jsonfmt tool

`jsonfmt` reads values from the standard input and prints them formatted to
the standard output in a single pass:

```console
$ echo '{"list": ["a", "b",]}' | jsonfmt
{
	"list": [
		"a",
		"b"
	]
}
$ echo '{"list": ["a", "b",]}' | jsonfmt -c
{"list":["a","b"]}
```

Options:

* `-i <indent>` -- set the indentation string (default: a tab)
* `-c` -- do not print newlines (compact output)
* `-e` -- escape ASCII control characters
* `-a` -- escape all non-ASCII characters with `\u` using UTF-16
* `-u` -- escape with upper case hexadecimal digits
* `-sc` -- basic restriction on commas: no missing commas
* `-sC` -- all restrictions on commas: no optional commas
* `-ss` -- single-quoted strings not allowed
* `-sm` -- comments not allowed
* `-sb` -- extra closing braces and brackets are not skipped
* `-sn` -- `:` is required after every key

Input may repeat values back to back: each one is formatted and printed on
its own line.

## Repository layout

```text
src/utf8.rs        rune level UTF-8 helpers and rune classification
src/stream.rs      UTF-8 stream reader with position tracking
src/value.rs       the document model (Value, Object, Pair)
src/error.rs       error codes and reported errors
src/flags.rs       parser and printer option flags
src/lexer.rs       the lexical analyzer
src/parser.rs      the recursive descent parser
src/printer.rs     the printer/serializer
src/selector.rs    the path selector
src/bin/jsonfmt/   the one-pass formatter binary
tests/             test data and expected outputs (see AGENTS.md)
```

## Building and testing

```console
$ cargo build --release          # the library and jsonfmt
$ cargo test                     # unit, integration, doc and fuzz tests
$ scripts/coverage               # enforce 100% instrumented-line coverage
$ cargo clippy --all-targets
$ cargo fmt --check
```

The fuzz suites (`tests/fuzz.rs`, `tests/fuzz_jsonfmt.rs`) are deterministic
and bounded; `TINYJSON_FUZZ_SEED=<n> TINYJSON_FUZZ_SCALE=<n> cargo test
--test fuzz` widens a sweep at will. `scripts/coverage --list` prints any
source lines that did not run in a test. See `AGENTS.md` for what the
coverage rule covers and how it is defined.

## License

MIT, see `LICENSE`.
