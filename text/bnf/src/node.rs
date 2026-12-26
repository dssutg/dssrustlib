// The node types of the parse tree.

/// A `terminal` node: the text between the quotes of a `"..."` terminal.
/// <terminal> ::= "\"" <terminal_text> "\"";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terminal {
    /// The text as the grammar sees it: escape sequences (`\n`, `\t`, `\"`, `\\`) are already decoded, so a terminal's text is whatever the terminal stands for, never its source spelling.
    pub text: String,
}

/// A `nonterminal` node: the text between the angle brackets of a `<...>`.
/// <nonterminal> ::= "<" <text> ">";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nonterminal {
    pub text: String,
}

/// <term> ::= <terminal> | <nonterminal>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    Terminal(Terminal),
    Nonterminal(Nonterminal),
}

/// An `expression` node: a sequence of terms.
/// <expression> ::= <term> <ws> <expression> | <term> <ws>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expression {
    pub terms: Vec<Term>,
}

/// A `production` node: the left-hand side nonterminal and the list of alternative expressions.
/// <production> ::= <nonterminal> <ws> "::=" <ws> <expressions> ";";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Production {
    ///
    pub lhs: Nonterminal,
    pub rhs: Vec<Expression>,
}

/// A `grammar` node: the list of productions.
/// <grammar> ::= <production> <ws> <grammar> | <production> <ws>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grammar {
    pub productions: Vec<Production>,
}
