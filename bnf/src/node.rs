// The node types of the parse tree.
//
// The original tagged plain JavaScript objects with a `type` string field
// (`terminal`, `nonterminal`, `expression`, `production`, `grammar` — the tag
// names are kept in the doc comments below); each tag maps to one type here,
// so the parser builds exactly the shapes the grammar allows and the
// serializer cannot receive an unknown tag (the original's fall-through
// "Unknown node type" error is unreachable in the port).

/// A `terminal` node: the text between the quotes of a `"..."` terminal.
///
/// <terminal> ::= "\"" <terminal_text> "\"";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terminal {
    /// The text as the grammar sees it: escape sequences (`\n`, `\t`, `\"`,
    /// `\\`) are already decoded, so a terminal's text is whatever the
    /// terminal stands for, never its source spelling.
    pub text: String,
}

/// A `nonterminal` node: the text between the angle brackets of a `<...>`.
///
/// <nonterminal> ::= "<" <text> ">";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nonterminal {
    pub text: String,
}

/// <term> ::= <terminal> | <nonterminal>;
///
/// The original does not materialize this union — its `expression.terms` just
/// holds terminal and nonterminal nodes as they are; the port wraps them so a
/// term sequence is uniformly typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    Terminal(Terminal),
    Nonterminal(Nonterminal),
}

/// An `expression` node: a sequence of terms.
///
/// <expression> ::= <term> <ws> <expression> | <term> <ws>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expression {
    pub terms: Vec<Term>,
}

/// A `production` node: the left-hand side nonterminal and the list of
/// alternative expressions.
///
/// <production> ::= <nonterminal> <ws> "::=" <ws> <expressions> ";";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Production {
    /// The head of the production; the only node kind the grammar allows
    /// here, so unlike the original's free-form `lhs` node it is a
    /// `Nonterminal` and not a tagged value.
    pub lhs: Nonterminal,
    pub rhs: Vec<Expression>,
}

/// A `grammar` node: the list of productions.
///
/// <grammar> ::= <production> <ws> <grammar> | <production> <ws>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grammar {
    pub productions: Vec<Production>,
}
