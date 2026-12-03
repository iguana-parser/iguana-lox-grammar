//! The highlighting rules of Lox (`iguana_runtime::highlight`). The generated
//! `lib.rs` declares this file as the module `highlighting`.

use iguana_runtime::{
    highlight::Highlight,
    input::{Input, Span},
    serde::Serialize,
};

use crate::parse_tree::{Declaration, Expr, Function, Opt0, ParseTree, Token, TokenKind, VarDecl};

/// The highlight groups of Lox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(crate = "iguana_runtime::serde", rename_all = "lowercase")]
pub enum Group {
    Keyword,
    Operator,
    Comment,
    Number,
    String,
    Type,
    Function,
    Variable,
}

/// Pushes the highlights of `token` from its terminal alone, for
/// `lexical_highlight` and for each token in `rules`.
///
/// A token kind is the id of its terminal. The test
/// `the_token_kinds_are_the_terminals_of_the_rules` checks their names.
pub fn token_rules(token: Token, input: &Input, highlights: &mut Vec<Highlight<Group>>) {
    let mut push = |group: Group| highlights.push(Highlight::new(token.span(), group));
    match token.kind {
        // "class", "fun", "var", "for", "if", "else", "print", "return", "while",
        // "true", "false", "nil", "this", "super", "and", "or"
        TokenKind::T5
        | TokenKind::T9
        | TokenKind::T13
        | TokenKind::T16
        | TokenKind::T17
        | TokenKind::T18
        | TokenKind::T19
        | TokenKind::T20
        | TokenKind::T21
        | TokenKind::T23
        | TokenKind::T24
        | TokenKind::T25
        | TokenKind::T26
        | TokenKind::T27
        | TokenKind::T38
        | TokenKind::T39 => push(Group::Keyword),
        // "<", "{", "}", "(", ",", ")", "=", ";", ".", "!", "-", "*", "/", "+", ">",
        // ">=", "<=", "==", "!="
        TokenKind::T6
        | TokenKind::T7
        | TokenKind::T8
        | TokenKind::T10
        | TokenKind::T11
        | TokenKind::T12
        | TokenKind::T14
        | TokenKind::T15
        | TokenKind::T22
        | TokenKind::T28
        | TokenKind::T29
        | TokenKind::T30
        | TokenKind::T31
        | TokenKind::T32
        | TokenKind::T33
        | TokenKind::T34
        | TokenKind::T35
        | TokenKind::T36
        | TokenKind::T37 => push(Group::Operator),
        // Layout, one token of the whitespace and the comments between two
        // tokens.
        TokenKind::T4 => {
            let comments = without_whitespace_ends(token.span(), input);
            if !comments.is_empty() {
                highlights.push(Highlight::new(comments, Group::Comment));
            }
        }
        // Number
        TokenKind::T2 => push(Group::Number),
        // String
        TokenKind::T3 => push(Group::String),
        _ => {}
    }
}

/// Pushes the highlights of `node` of a parse tree.
pub fn rules(node: ParseTree<'_>, input: &Input, highlights: &mut Vec<Highlight<Group>>) {
    let mut push = |token: &Token, group: Group| {
        highlights.push(Highlight::new(token.span(), group));
    };
    match node {
        ParseTree::Token(token) => token_rules(token, input, highlights),
        // A class and its superclass.
        ParseTree::Declaration(Declaration::Alt0 { id, opt_0, .. }) => {
            push(id, Group::Type);
            if let Opt0::Alt0 { id, .. } = opt_0 {
                push(id, Group::Type);
            }
        }
        // A function and its parameters.
        ParseTree::Function(Function::Alt0 { id_0, ids_4, .. }) => {
            push(id_0, Group::Function);
            // `ids` yields every token of the list: the parameters, the
            // commas, and the layout between them.
            let parameters = ids_4
                .ids()
                .filter(|token| matches!(token.kind, TokenKind::T0));
            for parameter in parameters {
                push(&parameter, Group::Variable);
            }
        }
        ParseTree::VarDecl(VarDecl::Alt0 { id, .. }) => push(id, Group::Variable),
        ParseTree::Expr(expr) => {
            if let Some(name) = name(expr) {
                push(name, Group::Variable);
            }
            // The call is above its callee in the tree, so its rule runs
            // later and overrides `Variable`.
            if let Expr::Alt0 { expr_0: callee, .. } = expr
                && let Some(name) = name(callee)
            {
                push(name, Group::Function);
            }
        }
        _ => {}
    }
}

/// `span` without the whitespace at its ends.
fn without_whitespace_ends(span: Span, input: &Input) -> Span {
    let text = input.chars(span);
    let start = text.iter().take_while(|c| c.is_whitespace()).count();
    let end = text.len()
        - text[start..]
            .iter()
            .rev()
            .take_while(|c| c.is_whitespace())
            .count();
    Span::new(
        span.left_extent + start as u32,
        span.left_extent + end as u32,
    )
}

/// The name that `expr` ends with, if it is a name, `a.name`, or
/// `super.name`.
fn name<'e>(expr: &'e Expr<'_>) -> Option<&'e Token> {
    match expr {
        Expr::Alt8 { id, .. } | Expr::Alt1 { id, .. } | Expr::Alt10 { id, .. } => Some(id),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_token_kinds_are_the_terminals_of_the_rules() {
        let names = [
            (TokenKind::T0, "Id"),
            (TokenKind::T2, "Number"),
            (TokenKind::T3, "String"),
            (TokenKind::T4, "Layout"),
            (TokenKind::T5, r#""class""#),
            (TokenKind::T6, r#""<""#),
            (TokenKind::T7, r#""{""#),
            (TokenKind::T8, r#""}""#),
            (TokenKind::T9, r#""fun""#),
            (TokenKind::T10, r#""(""#),
            (TokenKind::T11, r#"",""#),
            (TokenKind::T12, r#"")""#),
            (TokenKind::T13, r#""var""#),
            (TokenKind::T14, r#""=""#),
            (TokenKind::T15, r#"";""#),
            (TokenKind::T16, r#""for""#),
            (TokenKind::T17, r#""if""#),
            (TokenKind::T18, r#""else""#),
            (TokenKind::T19, r#""print""#),
            (TokenKind::T20, r#""return""#),
            (TokenKind::T21, r#""while""#),
            (TokenKind::T22, r#"".""#),
            (TokenKind::T23, r#""true""#),
            (TokenKind::T24, r#""false""#),
            (TokenKind::T25, r#""nil""#),
            (TokenKind::T26, r#""this""#),
            (TokenKind::T27, r#""super""#),
            (TokenKind::T28, r#""!""#),
            (TokenKind::T29, r#""-""#),
            (TokenKind::T30, r#""*""#),
            (TokenKind::T31, r#""/""#),
            (TokenKind::T32, r#""+""#),
            (TokenKind::T33, r#"">""#),
            (TokenKind::T34, r#"">=""#),
            (TokenKind::T35, r#""<=""#),
            (TokenKind::T36, r#""==""#),
            (TokenKind::T37, r#""!=""#),
            (TokenKind::T38, r#""and""#),
            (TokenKind::T39, r#""or""#),
        ];
        for (kind, name) in names {
            assert_eq!(kind.name(), name);
        }
    }
}
