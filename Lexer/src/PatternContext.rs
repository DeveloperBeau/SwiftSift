use Entities::TokenKind;

/// The role of the previous significant token when a slash might be a binary operator.
#[derive(Clone, Copy)]
pub(super) enum PatternContext {
    value,
    argument,
    operand,
    member,
    afterTry,
    operatorName,
}

impl PatternContext {
    /// The context after reading a significant token, ignoring any intervening comments.
    pub(super) fn after(self, kind: TokenKind, spelling: &str, isAttached: bool) -> Self {
        use PatternContext::*;
        match (kind, spelling) {
            (TokenKind::word, _) if matches!(self, member) => operand,
            (TokenKind::word, "func" | "operator") => operatorName,
            (TokenKind::word, "try") => afterTry,
            // Swift 6 accepts a pattern after await. A member named await is still an operand.
            (
                TokenKind::word,
                "as" | "await" | "associatedtype" | "break" | "case" | "catch" | "class"
                | "continue" | "default" | "defer" | "deinit" | "do" | "else" | "enum"
                | "extension" | "fallthrough" | "fileprivate" | "for" | "guard" | "if" | "import"
                | "in" | "init" | "inout" | "internal" | "is" | "let" | "precedencegroup"
                | "private" | "protocol" | "public" | "repeat" | "rethrows" | "return" | "static"
                | "struct" | "subscript" | "switch" | "throw" | "throws" | "typealias" | "var"
                | "where" | "while",
            ) => value,
            (TokenKind::symbol, "(" | "," | ":") => argument,
            (TokenKind::symbol, ".") => member,
            (
                TokenKind::symbol,
                ")" | "]" | "}" | "->" | "@" | "#available" | "#unavailable" | "#sourceLocation",
            ) => operand,
            (TokenKind::symbol, "!" | "?") if matches!(self, afterTry) => value,
            (TokenKind::symbol, "[" | "{" | ";" | "=" | "#if" | "#else" | "#elseif" | "#endif") => {
                value
            }
            // With a gap on the right, an operator attached to the left is postfix.
            (TokenKind::symbol, _) if !isAttached => value,
            _ => operand,
        }
    }
}
