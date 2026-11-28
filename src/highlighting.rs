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
        TokenKind::T6
        | TokenKind::T10
        | TokenKind::T14
        | TokenKind::T17
        | TokenKind::T18
        | TokenKind::T19
        | TokenKind::T20
        | TokenKind::T21
        | TokenKind::T22
        | TokenKind::T24
        | TokenKind::T25
        | TokenKind::T26
        | TokenKind::T27
        | TokenKind::T28
        | TokenKind::T39
        | TokenKind::T40 => push(Group::Keyword),
        // "<", "{", "}", "(", ",", ")", "=", ";", ".", "!", "-", "*", "/", "+", ">",
        // ">=", "<=", "==", "!="
        TokenKind::T7
        | TokenKind::T8
        | TokenKind::T9
        | TokenKind::T11
        | TokenKind::T12
        | TokenKind::T13
        | TokenKind::T15
        | TokenKind::T16
        | TokenKind::T23
        | TokenKind::T29
        | TokenKind::T30
        | TokenKind::T31
        | TokenKind::T32
        | TokenKind::T33
        | TokenKind::T34
        | TokenKind::T35
        | TokenKind::T36
        | TokenKind::T37
        | TokenKind::T38 => push(Group::Operator),
        // Layout, one token of the whitespace and the comments between two
        // tokens.
        TokenKind::T5 => {
            let comments = without_whitespace_ends(token.span(), input);
            if !comments.is_empty() {
                highlights.push(Highlight::new(comments, Group::Comment));
            }
        }
        // Number
        TokenKind::T3 => push(Group::Number),
        // String
        TokenKind::T4 => push(Group::String),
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
            (TokenKind::T3, "Number"),
            (TokenKind::T4, "String"),
            (TokenKind::T5, "Layout"),
            (TokenKind::T6, r#""class""#),
            (TokenKind::T7, r#""<""#),
            (TokenKind::T8, r#""{""#),
            (TokenKind::T9, r#""}""#),
            (TokenKind::T10, r#""fun""#),
            (TokenKind::T11, r#""(""#),
            (TokenKind::T12, r#"",""#),
            (TokenKind::T13, r#"")""#),
            (TokenKind::T14, r#""var""#),
            (TokenKind::T15, r#""=""#),
            (TokenKind::T16, r#"";""#),
            (TokenKind::T17, r#""for""#),
            (TokenKind::T18, r#""if""#),
            (TokenKind::T19, r#""else""#),
            (TokenKind::T20, r#""print""#),
            (TokenKind::T21, r#""return""#),
            (TokenKind::T22, r#""while""#),
            (TokenKind::T23, r#"".""#),
            (TokenKind::T24, r#""true""#),
            (TokenKind::T25, r#""false""#),
            (TokenKind::T26, r#""nil""#),
            (TokenKind::T27, r#""this""#),
            (TokenKind::T28, r#""super""#),
            (TokenKind::T29, r#""!""#),
            (TokenKind::T30, r#""-""#),
            (TokenKind::T31, r#""*""#),
            (TokenKind::T32, r#""/""#),
            (TokenKind::T33, r#""+""#),
            (TokenKind::T34, r#"">""#),
            (TokenKind::T35, r#"">=""#),
            (TokenKind::T36, r#""<=""#),
            (TokenKind::T37, r#""==""#),
            (TokenKind::T38, r#""!=""#),
            (TokenKind::T39, r#""and""#),
            (TokenKind::T40, r#""or""#),
        ];
        for (kind, name) in names {
            assert_eq!(kind.name(), name);
        }
    }
}
