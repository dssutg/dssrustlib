# bnf

Parser and serializer for BNF grammars (no EBNF extensions): a grammar is a
list of productions `<name> ::= <alternatives>;`, alternatives are
`<expr> | <expr> | ...`, and an expression is a sequence of terminals
(`"text"`) and nonterminals (`<name>`). The API is flat: `parse_bnf` returns
`Result`, and `serialize_bnf` writes a canonical form.

## Layout

- `src/lib.rs` — crate root.
- `src/node.rs` — parse tree types: `terminal`, `nonterminal`, `expression`,
  `production`, and `grammar`, with `<term>` as a variant enum.
- `src/parser.rs` — recursive descent, one private method per grammar rule with
  the rule repeated as a comment above it; `BNFParser` stays module-private
  behind `parse_bnf`.
- `src/serializer.rs` — one function per node type plus the `escape` helper.
- `src/parser_test.rs`, `src/serializer_test.rs` — the tests.

## Behaviour contracts (do not break)

- Whitespace (` `, `\n`, `\t`) is free between the pieces of a production and
  between productions, consumed and never stored; the serializer writes it
  canonically (single space between terms, ` | ` between alternatives, `\n`
  between productions, no trailing newline). `serialize(parse(x))` therefore
  may not equal `x`; it always equals `serialize(parse(serialize(parse(x))))`.
- The input must literally begin with `<` — the grammar rule starts with
  `<production>` and nothing consumes whitespace in front of it.
- Terminal text takes `<` and `>` beyond the `<char>` set; `<char>` is a
  letter, digit, or `-`, `_`, `|`, `:`, `=`, `;`, ` `, `/`, `(`, `)` (the
  character class accepts the last three beyond the `<delim>` comment), or an
  escape.
- Escapes are exactly `\n`, `\t`, `\"`, `\\` (backslash plus one character);
  anything else after a backslash is a syntax error. `escape` writes them in
  the equivalent per-character order (backslash, quote, newline, tab).
- Errors surface as `Syntax_Error` with a `msg at line:column` message shape;
  the end of input prints as `-1`. Columns below line 1 are 0-based, with the
  newline column offset corrected (see the `[fix]` comment in `ws`).
- Trailing input after the last production is silently ignored — the grammar
  loop only restarts on `<`. Likewise a `\r` (not a `<space>`) ends the parse:
  a CRLF grammar parses to its first production.

## Design notes

- `[fix]` comments mark behaviour corrections around error positions; the parse
  itself is preserved as specified above.
- The quirks listed as behaviour contracts are kept on purpose, and their
  tests carry a comment saying so.

## Test conventions

- Tests build whole expected trees through small local `terminal`,
  `nonterminal`, `expression`, `production`, `grammar` helpers and compare
  with `==` (plus a `got/want` message), rather than spot-checking fields.
- Error tests compare against the full message text, so a position change
  fails loudly.
- Round-trip tests pin the parser and serializer together:
  `parse(serialize(tree)) == tree` and `serialize(parse(x)) == x` (for inputs
  already in canonical form).
- Run with `cargo test -p bnf`.
