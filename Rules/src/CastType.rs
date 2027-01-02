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
    prefixed(TypePrefix),
    isolationArgument {
        attached: bool,
        prefix: TypePrefix,
    },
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

/// The position of a modifier in the type before its name.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum TypePrefix {
    ordinary,
    afterAttribute,
    afterIsolation,
}

impl TypePrefix {
    /// Returns the position after an isolation argument in this type.
    pub(super) fn afterIsolationArgument(self) -> Self {
        match self {
            Self::ordinary => Self::ordinary,
            _ => Self::afterIsolation,
        }
    }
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
        _ => beforeType(token, next, source, prefixed(TypePrefix::afterAttribute)),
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
        _ => Tail::prefixed(TypePrefix::afterAttribute),
    }
}

// A suffix attached directly to an attribute has no type to qualify.
// Swift discards that operand until the next statement.
fn beforeType(token: &Token, next: Option<&Token>, source: &str, expected: Tail) -> Tail {
    match next.and_then(|item| item.span.text(source)) {
        Some("!" | "?") if next.is_some_and(|item| item.span.start() == token.span.end()) => {
            Tail::pendingSuffix
        }
        Some("/") => Tail::complete,
        _ => expected,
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
fn canModifyType(spelling: &str, previous: &str, prefix: TypePrefix) -> bool {
    if matches!(previous, "." | "any" | "some" | "each" | "~") || previous.ends_with('&') {
        return false;
    }
    match prefix {
        TypePrefix::ordinary => isTypeModifier(spelling),
        TypePrefix::afterAttribute if spelling == "nonisolated" => true,
        _ => matches!(spelling, "some" | "any" | "each"),
    }
}

// Swift accepts `nonisolated` as the name of a type. A line break ends that name.
fn isDetachedIsolation(spelling: &str, next: &Token, end: usize, source: &str) -> bool {
    spelling == "nonisolated" && source[end..next.span.start()].contains(['\r', '\n'])
}

pub(super) fn isModifier(
    spelling: &str,
    previous: &str,
    prefix: TypePrefix,
    token: &Token,
    next: Option<&Token>,
    source: &str,
) -> bool {
    if !canModifyType(spelling, previous, prefix) {
        return false;
    }
    next.is_some_and(|item| match item.kind {
        _ if isDetachedIsolation(spelling, item, token.span.end(), source) => false,
        TokenKind::word => item.span.text(source).is_some_and(|name| {
            super::isOrdinaryName(name) || matches!(name, "Any" | "Self" | "inout" | "repeat" | "_")
        }),
        TokenKind::symbol if item.span.text(source) == Some("~") => {
            // A contextual ownership word can name the left operand of a binary tilde.
            matches!(spelling, "some" | "any" | "each" | "repeat" | "inout")
                || !super::isLeftBound(&source[token.span.end()..item.span.start()])
                    && super::isPrefixOperator(item, "~", source)
        }
        TokenKind::symbol => {
            matches!(item.span.text(source), Some("(" | "[" | "@"))
        }
        _ => false,
    })
}

// A group, a suffix, a previous specialization or a metatype cannot take
// another set of type arguments. A following angle starts a comparison.
pub(super) fn startsTypeComparison(previous: &str, earlier: &str) -> bool {
    previous.starts_with(['>', ')', ']', '!', '?'])
        || earlier == "." && matches!(previous, "Type" | "Protocol")
}

// A type attribute can contain expressions with casts of their own.
// The saved state belongs to the matching parenthesis at this depth.
pub(super) struct OuterCast {
    depth: usize,
    tail: Tail,
    isPackElement: bool,
    isStatement: bool,
}

impl Context<'_> {
    pub(super) fn resumeOuterCast(&mut self, token: &Token, source: &str) {
        let depth = self.scopes.len();
        while self
            .outerCasts
            .last()
            .is_some_and(|outer| outer.depth > depth)
        {
            self.outerCasts.pop();
        }
        if self
            .outerCasts
            .last()
            .is_some_and(|outer| outer.depth == depth)
            && token.kind == TokenKind::symbol
            && token.span.text(source) == Some(")")
        {
            let outer = self.outerCasts.pop().expect("saved cast");
            self.cast = outer.tail;
            self.isPackElement = outer.isPackElement;
            self.isStatementCast = outer.isStatement;
        }
    }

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
        if self.startsAttributeArguments(token, spelling)
            && matches!(
                self.cast,
                attributeArguments(_) | arguments(_, _) | group(_)
            )
        {
            self.outerCasts.push(OuterCast {
                depth: depth + 1,
                tail: std::mem::take(&mut self.cast),
                isPackElement: std::mem::take(&mut self.isPackElement),
                isStatement: std::mem::take(&mut self.isStatementCast),
            });
            return false;
        }
        let mut slash = false;
        let (tail, prefix) = match self.cast {
            prefixed(prefix) => (name, prefix),
            tail => (tail, TypePrefix::ordinary),
        };
        self.cast = match (tail, spelling) {
            (group(level), ")" | "]") if depth == level => complete,
            (group(level), _) if depth >= level => group(level),
            (_, "as" | "is") if previous != "." => marker,
            // An attributed type can itself be a subject or a comparison
            // operand. It cannot accept a trailing closure.
            (absent, "@")
                if self
                    .currentHeader()
                    .is_some_and(|owner| owner != super::Recovery::Resume::caseBody) =>
            {
                attribute
            }
            (absent, "inout" | "any")
                if previous != "."
                    && (spelling == "inout"
                        || next.is_some_and(|item| {
                            (item.kind == TokenKind::word || item.span.text(source) == Some("~"))
                                && !source[token.span.end()..item.span.start()]
                                    .contains(['\r', '\n'])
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
            (attributeArguments(level), ")") if depth == level => {
                // In @Actor(T) -> U the parentheses contain the parameter
                // types. In @convention(c) (T) -> U they name the convention.
                if matches!(
                    next.and_then(|item| item.span.text(source)),
                    Some("->" | "async" | "throws" | "rethrows" | "&")
                ) {
                    complete
                } else {
                    beforeType(token, next, source, prefixed(TypePrefix::afterAttribute))
                }
            }
            (marker | name, "~") => name,
            (name, "(") if self.prefix().opensIsolation(next, source) => isolationArgument {
                attached: self.previousEnd == token.span.start(),
                prefix,
            },
            (isolationArgument { .. }, "nonsending") => self.cast,
            (isolationArgument { attached, prefix }, ")") => {
                // A spaced group can be a tuple type. A declaration keyword
                // after the group instead supplies the name of the type.
                if attached
                    || next.is_some_and(|item| {
                        matches!(
                            item.span.text(source),
                            Some("actor" | "macro" | "@" | "nonisolated")
                        )
                    })
                {
                    beforeType(
                        token,
                        next,
                        source,
                        prefixed(prefix.afterIsolationArgument()),
                    )
                } else {
                    complete
                }
            }
            (marker | name, _)
                if kind == TokenKind::word
                    && isModifier(spelling, previous, prefix, token, next, source) =>
            {
                // A pack element ends before a binary ampersand. Member names,
                // generic arguments and optional suffixes still belong to it.
                self.isPackElement = spelling == "each";
                prefixed(prefix)
            }
            (marker | name, "false" | "true" | "nil" | "try" | "self") if previous != "." => absent,
            (marker | name, "(" | "[") => group(depth + 1),
            (marker | name, _) if kind == TokenKind::word => complete,
            (complete, "!" | "?") if token.span.start() == self.previousEnd => complete,
            (complete, "&")
                if !self.isPackElement
                    && (self.previousEnd == token.span.start()
                        || !super::isPrefixOperator(token, spelling, source)) =>
            {
                name
            }
            (complete, "->") => name,
            (complete, "async" | "throws" | "rethrows")
                if next.is_some_and(|item| match item.span.text(source) {
                    Some("->" | "throws" | "rethrows") => true,
                    Some("(") => spelling != "async",
                    _ => false,
                }) =>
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
                    Some(count) if count == level && closes.ends_with('&') => {
                        if self.isPackElement { absent } else { name }
                    }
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
        // An arrow inside a group or a generic argument belongs to that inner type.
        if matches!(self.cast, absent | marker) || spelling == "->" && matches!(self.cast, name) {
            self.isPackElement = false;
        }
        slash
    }
}
