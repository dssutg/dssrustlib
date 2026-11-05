//! Tests for the parser: the parse trees it builds, the language details the
//! original accepts or tolerates (free whitespace, escapes, empty names and
//! terminals, ignored trailing text, carriage returns outside `<space>`), and
//! the exact error messages including positions.

use super::*;

// Builders for the expected trees, so the tests read like the grammar.

fn terminal(text: &str) -> Term {
    Term::Terminal(Terminal {
        text: text.to_string(),
    })
}

fn nonterminal(text: &str) -> Term {
    Term::Nonterminal(Nonterminal {
        text: text.to_string(),
    })
}

fn expression(terms: &[Term]) -> Expression {
    Expression {
        terms: terms.to_vec(),
    }
}

fn production(lhs: &str, alternatives: &[&[Term]]) -> Production {
    Production {
        lhs: Nonterminal {
            text: lhs.to_string(),
        },
        rhs: alternatives.iter().map(|terms| expression(terms)).collect(),
    }
}

fn grammar(productions: &[Production]) -> Grammar {
    Grammar {
        productions: productions.to_vec(),
    }
}

// Parses every alternative shape the grammar allows once.
#[test]
fn test_parses_a_grammar() {
    let input = "<start> ::= <expr>;\n<expr> ::= <term> \"op\" <expr> | <term>;\n<term> ::= \"x\";";
    let got = parse_bnf(input);
    assert!(got.is_ok(), "grammar parses: {:?}", got.err());
    let got = got.unwrap();

    let want = grammar(&[
        production("start", &[&[nonterminal("expr")]]),
        production(
            "expr",
            &[
                &[nonterminal("term"), terminal("op"), nonterminal("expr")],
                &[nonterminal("term")],
            ],
        ),
        production("term", &[&[terminal("x")]]),
    ]);

    assert!(got == want, "parse tree:\n got {:?}\nwant {:?}", got, want);
}

// Whitespace is free between every piece of a production and between
// productions; it is consumed and never reaches the tree.
#[test]
fn test_whitespace_between_pieces_is_free() {
    let input = "<a>\t\n ::=\n \t\"a\" <b>  |  \n\"c\"  \t  ;\t<a> ::= \"b\";\n";
    let got = parse_bnf(input);
    assert!(got.is_ok(), "whitespace is free: {:?}", got.err());
    let got = got.unwrap();

    let want = grammar(&[
        production("a", &[&[terminal("a"), nonterminal("b")], &[terminal("c")]]),
        production("a", &[&[terminal("b")]]),
    ]);

    assert!(got == want, "parse tree:\n got {:?}\nwant {:?}", got, want);
}

// <escaped> decodes the two-character pairs to what they stand for.
#[test]
fn test_escapes() {
    let input = r#"<a> ::= "a\"b\\c\n\td";"#;
    let got = parse_bnf(input);
    assert!(got.is_ok(), "escapes parse: {:?}", got.err());
    let got = got.unwrap();

    let want = grammar(&[production("a", &[&[terminal("a\"b\\c\n\td")]])]);

    assert!(got == want, "parse tree:\n got {:?}\nwant {:?}", got, want);
}

// Terminal text takes `<` and `>` beyond the <char> set, and the full
// character class (including `/`, `(`, `)`, which the <delim> comment does
// not list).
#[test]
fn test_terminal_text_accepts_angle_brackets_and_the_char_set() {
    let input = r#"<a> ::= "0<1>_a-|:=(;) /09";"#;
    let got = parse_bnf(input);
    assert!(got.is_ok(), "terminal text parses: {:?}", got.err());
    let got = got.unwrap();

    let want = grammar(&[production("a", &[&[terminal("0<1>_a-|:=(;) /09")]])]);

    assert!(got == want, "parse tree:\n got {:?}\nwant {:?}", got, want);
}

// Both kinds of text may be empty: `""` and `<>` parse.
#[test]
fn test_empty_terminal_and_nonterminal() {
    let input = r#"<a> ::= "" <>;"#;
    let got = parse_bnf(input);
    assert!(got.is_ok(), "empty pieces parse: {:?}", got.err());
    let got = got.unwrap();

    let want = grammar(&[production("a", &[&[terminal(""), nonterminal("")]])]);

    assert!(got == want, "parse tree:\n got {:?}\nwant {:?}", got, want);
}

// The grammar rule starts with <production>, so nothing skips whitespace in
// front of the first `<`.
#[test]
fn test_leading_whitespace_is_a_syntax_error() {
    let err = parse_bnf(" <a> ::= \"b\";").unwrap_err();
    assert!(
        err.message == "Expected `<`, got ` ` at 1:0",
        "got {}",
        err.message
    );
}

// The grammar loop restarts only on `<`, and `parse` never checks what is
// left after the last production: trailing text is silently ignored.
#[test]
fn test_trailing_input_is_ignored() {
    let got = parse_bnf(r#"<a> ::= "b"; and now something else"#);
    assert!(got.is_ok(), "trailing input ignored: {:?}", got.err());
    let got = got.unwrap();

    let want = grammar(&[production("a", &[&[terminal("b")]])]);

    assert!(
        got == want,
        "single production:\n got {:?}\nwant {:?}",
        got,
        want
    );
}

// <space> is `" " | "\n" | "\t"` only: after a carriage return the loop stops,
// so a CRLF grammar parses to its first production and the rest of the text
// is ignored as trailing input.
#[test]
fn test_carriage_return_is_not_whitespace() {
    let got = parse_bnf("<a> ::= \"b\";\r\n<c> ::= \"d\";");
    assert!(got.is_ok(), "parses past the \\r: {:?}", got.err());
    let got = got.unwrap();

    let want = grammar(&[production("a", &[&[terminal("b")]])]);

    assert!(
        got == want,
        "only the first production:\n got {:?}\nwant {:?}",
        got,
        want
    );
}

// Characters outside the class stop the term text and surface as the
// "Expected `\"`" error of the quote that should follow — for example `.` and
// `,` cannot appear in a terminal.
#[test]
fn test_terminal_text_stops_at_disallowed_characters() {
    let err = parse_bnf("<a> ::= \"a.b\"").unwrap_err();
    assert!(
        err.message == "Expected `\"`, got `.` at 1:10",
        "got {}",
        err.message
    );
}

// Errors keep the original's `msg at line:column` shape, with the `-1`
// sentinel standing for the end of input.
#[test]
fn test_error_messages() {
    let err = parse_bnf("").unwrap_err();
    assert!(
        err.message == "Expected `<`, got `-1` at 1:0",
        "got {}",
        err.message
    );

    let err = parse_bnf("<a").unwrap_err();
    assert!(
        err.message == "Expected `>`, got `-1` at 1:2",
        "got {}",
        err.message
    );

    let err = parse_bnf("<a> ::= \"b\"").unwrap_err();
    assert!(
        err.message == "Expected `;`, got `-1` at 1:11",
        "got {}",
        err.message
    );

    let err = parse_bnf("<a> ::= \"b").unwrap_err();
    assert!(
        err.message == "Expected `\"`, got `-1` at 1:10",
        "got {}",
        err.message
    );

    let err = parse_bnf("<a> ::= \"\\x\"").unwrap_err();
    assert!(
        err.message == "Invalid escape sequence: \\x at 1:10",
        "got {}",
        err.message
    );
}

// The reported column is 0-based from the start of its line: the offending
// `;` below is the 9th character (index 8) of line 3. The original reported
// one column too far on every line after the first — see the [fix] comment in
// `ws`.
#[test]
fn test_error_reports_line_and_column() {
    let err = parse_bnf("<a> ::= \"b\";\n\n<b> ::= ;").unwrap_err();
    assert!(
        err.message == "Expected `\"`, got `;` at 3:8",
        "got {}",
        err.message
    );
}
