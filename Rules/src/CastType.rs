use super::Context;
use Entities::{Token, TokenKind};

// The scanner joins a generic opener to a suppressed constraint or a negative integer.
pub(super) fn opensArguments(spelling: &str) -> bool {
    matches!(spelling, "<" | "<~" | "<-")
}

// Swift permits integer values as generic arguments. An e in a hexadecimal
// integer is a digit. A fractional point or an exponent indicates a float.
pub(super) fn isIntegerArgument(token: &Token, source: &str) -> bool {
    token.kind == TokenKind::literal
        && token.span.text(source).is_some_and(|text| {
            text.starts_with(|c: char| c.is_ascii_digit())
                && !text.contains(['.', 'p', 'P'])
                && (text.starts_with("0x") || !text.contains(['e', 'E']))
        })
}

// One operator can contain several generic closers and optional type suffixes.
pub(super) fn closingAngles(spelling: &str) -> Option<usize> {
    let mut count = 0;
    for byte in spelling.bytes() {
        match byte {
            b'>' => count += 1,
            b'?' | b'!' => (),
            _ => return None,
        }
    }
    Some(count)
}

/// The part of a cast type that can be followed by a slash.
#[derive(Clone, Copy, Default)]
pub(super) enum Tail {
    #[default]
    absent,
    marker,
    name,
    attribute,
    attributeArguments(usize),
    builtIn,
    pendingSuffix,
    missingType,
    complete,
    group(usize),
    arguments(usize, GenericOwner),
}

/// The name to resume after the last generic argument.
#[derive(Clone, Copy)]
pub(super) enum GenericOwner {
    attribute,
    builtIn,
    typeName,
}

// A qualified attribute can have type arguments on any component.
// An attached argument list belongs to the attribute or to a function type.
fn afterAttribute(token: &Token, next: Option<&Token>, source: &str, depth: usize) -> Tail {
    use self::Tail::*;
    match next.and_then(|item| item.span.text(source)) {
        Some(text) if text == "." || opensArguments(text) => attribute,
        Some("(") if next.is_some_and(|item| item.span.start() == token.span.end()) => {
            attributeArguments(depth + 1)
        }
        _ => beforeType(token, next, source),
    }
}

// A built-in function type attribute can take a suffix of its own.
// Its following group still belongs to the function type.
fn afterBuiltIn(token: &Token, next: Option<&Token>, source: &str) -> Tail {
    match next.and_then(|item| item.span.text(source)) {
        Some(text) if text == "." || opensArguments(text) => Tail::builtIn,
        Some("!" | "?") if next.is_some_and(|suffix| suffix.span.start() == token.span.end()) => {
            Tail::builtIn
        }
        Some("/") => Tail::complete,
        _ => Tail::name,
    }
}

// A suffix attached directly to an attribute has no type to qualify.
// Swift discards that operand until the next statement.
fn beforeType(token: &Token, next: Option<&Token>, source: &str) -> Tail {
    match next.and_then(|item| item.span.text(source)) {
        Some("!" | "?") if next.is_some_and(|item| item.span.start() == token.span.end()) => {
            Tail::pendingSuffix
        }
        Some("/") => Tail::complete,
        _ => Tail::name,
    }
}

// Cast types and key path type arguments use the same contextual spellings.
pub(super) fn isTypeModifier(spelling: &str) -> bool {
    matches!(
        spelling,
        "any"
            | "some"
            | "each"
            | "repeat"
            | "borrowing"
            | "consuming"
            | "sending"
            | "inout"
            | "isolated"
            | "nonisolated"
            | "__owned"
            | "__shared"
            | "_const"
    )
}

// A contextual modifier can itself be the last name in a type.
fn isModifier(spelling: &str, previous: &str, next: Option<&Token>, source: &str) -> bool {
    if matches!(previous, "." | "&" | "any" | "some") || !isTypeModifier(spelling) {
        return false;
    }
    next.is_some_and(|item| match item.kind {
        TokenKind::word => !matches!(item.span.text(source), Some("as" | "is" | "where")),
        TokenKind::symbol => matches!(item.span.text(source), Some("(" | "[" | "~" | "@")),
        _ => false,
    })
}

// A group, a suffix, a previous specialization or a metatype cannot take
// another set of type arguments. A following angle starts a comparison.
pub(super) fn startsTypeComparison(previous: &str, earlier: &str) -> bool {
    previous.starts_with(['>', ')', ']', '!', '?'])
        || earlier == "." && matches!(previous, "Type" | "Protocol")
}

impl Context<'_> {
    pub(super) fn startsTypeComparison(&self) -> bool {
        startsTypeComparison(self.previous, self.earlier)
    }

    // The lexer has already separated names and punctuation. Consume a type
    // only while the next token can still be part of that type.
    pub(super) fn consumeCastType(
        &mut self,
        token: &Token,
        spelling: &str,
        next: Option<&Token>,
        source: &str,
    ) -> bool {
        use self::Tail::*;
        let kind = token.kind;
        let previous = self.previous;
        let depth = self.scopes.len();
        let mut slash = false;
        self.cast = match (self.cast, spelling) {
            (group(level), ")" | "]") if depth == level => complete,
            (group(level), _) if depth >= level => group(level),
            (_, "as") if previous != "." && !matches!(self.cast, attributeArguments(_)) => marker,
            (_, "is")
                if previous != "."
                    && self.currentHeader() == Some(super::Recovery::Resume::switchBody) =>
            {
                marker
            }
            // An attributed type can itself be a switch subject or a
            // comparison operand. It cannot accept a trailing closure.
            (absent, "@") if self.currentHeader() == Some(super::Recovery::Resume::switchBody) => {
                attribute
            }
            (absent, "inout" | "any")
                if self.currentHeader() == Some(super::Recovery::Resume::switchBody)
                    && previous != "."
                    && (spelling == "inout"
                        || next.is_some_and(|item| {
                            item.kind == TokenKind::word || item.span.text(source) == Some("~")
                        })) =>
            {
                name
            }
            (pendingSuffix, _) => missingType,
            (marker, "!" | "?") | (complete, ".") => name,
            (marker | name, "@") => attribute,
            (attribute, ".") => attribute,
            (attribute, "Sendable" | "escaping" | "autoclosure" | "preconcurrency")
                if previous == "@" =>
            {
                afterBuiltIn(token, next, source)
            }
            (builtIn, ".") => builtIn,
            (builtIn, text) if opensArguments(text) => arguments(1, GenericOwner::builtIn),
            (builtIn, _) => afterBuiltIn(token, next, source),
            (attribute, _) if kind == TokenKind::word => afterAttribute(token, next, source, depth),
            (attributeArguments(level), "(") if depth + 1 == level => attributeArguments(level),
            (attributeArguments(level), ")") if depth == level => {
                // In @Actor(T) -> U the parentheses contain the parameter
                // types. In @convention(c) (T) -> U they name the convention.
                if matches!(
                    next.and_then(|item| item.span.text(source)),
                    Some("->" | "async" | "throws" | "rethrows" | "&")
                ) {
                    complete
                } else {
                    beforeType(token, next, source)
                }
            }
            (attributeArguments(level), _) if depth >= level => attributeArguments(level),
            (marker | name, "~") => name,
            (marker | name, _)
                if kind == TokenKind::word && isModifier(spelling, previous, next, source) =>
            {
                if spelling == "nonisolated" {
                    afterAttribute(token, next, source, depth)
                } else {
                    name
                }
            }
            (marker | name, "false" | "true" | "nil" | "try" | "self") if previous != "." => absent,
            (marker | name, "(" | "[") => group(depth + 1),
            (marker | name, _) if kind == TokenKind::word => complete,
            (complete, "!" | "?") => complete,
            (complete, "&")
                if self.previousEnd == token.span.start()
                    || !super::isPrefixOperator(token, spelling, source) =>
            {
                name
            }
            (complete, "->") => name,
            (complete, "async" | "throws" | "rethrows")
                if matches!(
                    next.and_then(|item| item.span.text(source)),
                    Some("->" | "throws" | "rethrows" | "(")
                ) =>
            {
                complete
            }
            (complete, "(") if self.earlier != "." && matches!(previous, "throws" | "rethrows") => {
                group(depth + 1)
            }
            (complete, text) if opensArguments(text) && !self.startsTypeComparison() => {
                arguments(1, GenericOwner::typeName)
            }
            (attribute, text) if opensArguments(text) => arguments(1, GenericOwner::attribute),
            (arguments(level, owner), text) if opensArguments(text) => arguments(level + 1, owner),
            (arguments(_, _), ";" | "{" | "}" | "=") => absent,
            (arguments(level, owner), closes) if closes.starts_with('>') => {
                // An ampersand can join types inside a type argument or after the whole cast.
                let suffix = closes.strip_suffix('/');
                let angles = suffix
                    .or_else(|| closes.strip_suffix('&'))
                    .unwrap_or(closes);
                match closingAngles(angles) {
                    Some(count) if count < level && suffix.is_none() => {
                        arguments(level - count, owner)
                    }
                    // The last angle and a suffix can share one operator token.
                    // A generic attribute still needs its underlying type.
                    Some(count)
                        if count == level
                            && matches!(owner, GenericOwner::attribute)
                            && angles.ends_with(['?', '!']) =>
                    {
                        missingType
                    }
                    Some(count) if count == level && suffix.is_some() => {
                        slash = true;
                        absent
                    }
                    Some(count) if count == level && closes.ends_with('&') => name,
                    Some(count) if count == level => match owner {
                        GenericOwner::attribute => afterAttribute(token, next, source, depth),
                        GenericOwner::builtIn => afterBuiltIn(token, next, source),
                        GenericOwner::typeName => complete,
                    },
                    _ => absent,
                }
            }
            (arguments(_, _), _) => self.cast,
            (complete, "/") => {
                slash = true;
                absent
            }
            _ => absent,
        };
        slash
    }
}
