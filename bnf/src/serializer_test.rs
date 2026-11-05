//! Tests for the serializer: the canonical spacing it writes, the escaping of
//! characters the grammar cannot carry literally (also for hand-built nodes),
//! and the agreement between the parser and the serializer around a full
//! round trip.

use super::*;

// Same builders as in `parser_test.rs`, for the nodes the serializer is fed.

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

// Terms join with single spaces, alternatives with ` | `, productions with
// `\n`: whatever whitespace the parser met is written canonically.
#[test]
fn test_serializes_a_grammar_canonically() {
    let canonical = "<a> ::= \"x\" | <b> <c>;\n<b> ::= \"y\";";

    let sloppy = "<a>\n\t::=\n\"x\"  |  <b><c> ;\n\n\n<b>\t::= \"y\";\n";
    let parsed = parse_bnf(sloppy);
    assert!(parsed.is_ok(), "sloppy grammar parses: {:?}", parsed.err());
    let serialized = serialize_bnf(&parsed.unwrap());
    assert!(
        serialized == canonical,
        "canonical form:\n got {:?}\nwant {:?}",
        serialized,
        canonical
    );

    // The canonical form round trips to itself.
    let reparsed = parse_bnf(&canonical).expect("canonical grammar parses back");
    assert!(
        serialize_bnf(&reparsed) == canonical,
        "canonical form is stable"
    );
}

// Every input the parser accepts serializes back to the same text and parses
// to the same tree again.
#[test]
fn test_round_trips_through_the_parser() {
    for input in [
        r#"<a> ::= "x";"#,
        "<a> ::= \"x\";\n<b> ::= \"y\";",
        r#"<a> ::= "x" | <b> <c> | "y";"#,
        r#"<a> ::= "a\"b\\c\n\td" <>;"#,
        r#"<a> ::= "\"\\n";"#,
        r#"<a> ::= "-_|:=;()/09";"#,
        r#"<a> ::= "a<b>c";"#,
    ] {
        let tree = parse_bnf(input).expect("input parses");

        let serialized = serialize_bnf(&tree);
        assert!(
            serialized == input,
            "serialize(parse({input:?})):\n got {serialized:?}"
        );

        let tree_again = parse_bnf(&serialized).expect("serialized form parses");
        assert!(
            tree_again == tree,
            "{input:?} parses to the same tree both ways:\n got {:?}\nwant {:?}",
            tree_again,
            tree
        );
    }
}

// Characters the parser reads as escape pairs are written back as escape
// sequences, in the order they appear.
#[test]
fn test_escapes_every_special_character() {
    let text: String = ['\\', '"', '\n', '\t'].into_iter().collect();

    let serialized = serialize_term(&Term::Terminal(Terminal { text }));
    let want = r#""\\\"\n\t""#;
    assert!(serialized == want, "got {:?}", serialized);
}

// A nonterminal's text is escaped too. The parser could never produce a name
// carrying a quote, a backslash, a newline or a tab, but a hand-built node
// may, and the serializer keeps it valid BNF: the backslash doubles (`\\`)
// and the quote is written as `\"`.
#[test]
fn test_escapes_nonterminal_text() {
    let text: String = ['\\', '"'].into_iter().collect();

    let serialized = serialize_nonterminal(&Nonterminal { text });

    // `<` + `\\` (the doubled backslash) + `\"` (the escaped quote) + `>`
    let want: String = ['<', '\\', '\\', '\\', '"', '>'].into_iter().collect();
    assert!(serialized == want, "got {:?}", serialized);
}

// The production shape: `<lhs> ::= <rhs1> | <rhs2>;`
#[test]
fn test_serializes_production_shape() {
    let serialized = serialize_bnf(&grammar(&[production(
        "a",
        &[&[terminal("x"), terminal("y")], &[nonterminal("b")]],
    )]));

    let want = r#"<a> ::= "x" "y" | <b>;"#;
    assert!(serialized == want, "got {:?}", serialized);
}

// Productions join with `\n` and nothing trails the output; an empty grammar
// serializes to an empty string.
#[test]
fn test_no_trailing_newline_and_empty_grammar() {
    let serialized = serialize_bnf(&grammar(&[
        production("a", &[&[terminal("x")]]),
        production("b", &[&[terminal("y")]]),
    ]));
    let want = "<a> ::= \"x\";\n<b> ::= \"y\";";
    assert!(serialized == want, "got {:?}", serialized);
    assert!(!serialized.ends_with('\n'), "no trailing newline");

    assert!(serialize_bnf(&grammar(&[])).is_empty(), "empty grammar");
}

// `serialize_term` and the per-type functions cover the node shapes the
// original's switch handled: terminal, nonterminal, term.
#[test]
fn test_serialize_term_covers_both_leaves() {
    // the terminal leaf, with a hand-built quote-backslash pair
    let serialized = serialize_term(&Term::Terminal(Terminal {
        text: "\"\\".to_string(),
    }));
    let want = r#""\"\\""#;
    assert!(serialized == want, "got {:?}", serialized);

    // the nonterminal leaf
    let serialized = serialize_term(&nonterminal("a"));
    let want = "<a>";
    assert!(serialized == want, "got {:?}", serialized);
}

// The pieces that serialize_terminal and serialize_nonterminal are built on
// are reachable by themselves for each node type.
#[test]
fn test_serialize_leaf_nodes() {
    let serialized = serialize_terminal(&Terminal {
        text: "a<b>".to_string(),
    });
    let want = r#""a<b>""#;
    assert!(serialized == want, "got {:?}", serialized);

    let serialized = serialize_nonterminal(&Nonterminal {
        text: "b\"".to_string(),
    });
    let want = "<b\\\">";
    assert!(serialized == want, "got {:?}", serialized);
}
