use super::Prefix;
use Entities::{Token, TokenKind};

// An angle can be a comparison. Look through the next candidate once, and
// extend the expression only through a closing angle. A nested complete
// clause can also occur on the right of an unmatched comparison.
#[derive(Default)]
pub(super) struct ArgumentClause {
    examined: usize,
    openers: Vec<usize>,
    ranges: Vec<std::ops::Range<usize>>,
}

impl ArgumentClause {
    pub(super) fn contains(&self, token: &Token) -> bool {
        let offset = token.span.start();
        let index = self.ranges.partition_point(|range| range.end <= offset);
        self.ranges
            .get(index)
            .is_some_and(|range| range.start <= offset)
    }

    pub(super) fn examine<'b>(
        &mut self,
        opener: &Token,
        mut prefix: Prefix<'b>,
        following: impl Iterator<Item = Token>,
        source: &'b str,
    ) {
        if opener.span.start() < self.examined {
            return;
        }
        self.openers.clear();
        self.ranges.clear();
        let mut tokens = std::iter::once(*opener).chain(following).peekable();
        let mut syntax = TypeArguments::default();
        let mut endedName = false;
        while let Some(token) = tokens.next() {
            let text = token.span.text(source).expect("validated token");
            let spelling = if matches!(token.kind, TokenKind::word | TokenKind::symbol) {
                text
            } else {
                ""
            };
            // An unrelated name on the next line cannot complete an open
            // comparison using an angle from the following declaration.
            if endedName
                && token.kind == TokenKind::word
                && syntax.attributes.last() != Some(&syntax.angles)
                && !super::CastType::isTypeModifier(prefix.previous)
                && !matches!(prefix.previous, "of" | "async")
                && !matches!(spelling, "of" | "async" | "throws" | "rethrows")
                && source[prefix.end..token.span.start()].contains(['\r', '\n'])
            {
                break;
            }
            let before = syntax.angles;
            let (part, _) = closingParts(spelling, before);
            if !syntax.accept(&token, part, prefix, tokens.peek(), source)
                || syntax.angles > super::ScopeLimit
                || syntax.groups.len() > super::ScopeLimit
            {
                break;
            }
            endedName = token.kind == TokenKind::word || syntax.angles < before;
            self.examined = token.span.end();
            if syntax.angles > before {
                self.openers.push(token.span.start());
            } else if syntax.angles < before {
                // Only a matched pair owns its commas. A comparison can contain
                // several separate clauses without owning the space between them.
                let start = self.openers[syntax.angles];
                self.openers.truncate(syntax.angles);
                while self.ranges.last().is_some_and(|range| range.start > start) {
                    self.ranges.pop();
                }
                self.ranges.push(start..self.examined);
                if syntax.angles == 0 {
                    break;
                }
            }
            prefix = Prefix {
                previous: spelling,
                earlier: prefix.previous,
                end: self.examined,
            };
        }
    }
}

// The last angle can share an operator token with the expression that follows.
// Inner optional types can also separate two closing angles in the same token.
pub(super) fn closingParts(text: &str, mut remaining: usize) -> (&str, &str) {
    if remaining == 0 || !text.starts_with('>') {
        return (text, "");
    }
    let mut end = 0;
    for (offset, byte) in text.bytes().enumerate() {
        match byte {
            b'>' => remaining -= 1,
            b'?' | b'!' => continue,
            _ => break,
        }
        end = offset + 1;
        if remaining == 0 {
            return text.split_at(end);
        }
    }
    // An inner composition keeps its ampersand in the outer type grammar.
    (text, &text[end..])
}

/// The nested arguments of a possible type in a cast, call or key path.
#[derive(Default)]
pub(super) struct TypeArguments {
    pub(super) angles: usize,
    pub(super) isExpression: bool,
    isolation: Option<Isolation>,
    startsWithName: bool,
    groups: Vec<(usize, bool)>,
    attributes: Vec<usize>,
    attributeParentheses: usize,
}

// A generic clause can end the specifier. A standalone type expression
// ends at the comparison operator instead.
#[derive(Clone, Copy, PartialEq)]
enum Isolation {
    standalone,
    argument,
}

impl TypeArguments {
    // An attribute can own another attribute inside a type argument
    // without opening a parenthesis, bracket or brace.
    pub(super) fn exceedsNestingLimit(&self) -> bool {
        self.attributes.len() > super::ScopeLimit
    }

    pub(super) fn allowsCall(&self) -> bool {
        self.attributeParentheses > 0
    }

    // A tuple or collection type can contain another generic argument list.
    // Only the latter accepts integer arguments. Collection types contain
    // one element type or a key and value, never a list of expressions.
    fn isArgumentLevel(&self) -> bool {
        self.groups
            .last()
            .is_none_or(|&(level, _)| level < self.angles)
    }

    // An attribute can take expression arguments before the type itself.
    fn consumesAttribute(&mut self, spelling: &str, previous: &str) -> bool {
        if self.attributeParentheses > 0 {
            match spelling {
                "(" => self.attributeParentheses += 1,
                ")" => self.attributeParentheses -= 1,
                _ => (),
            }
            return true;
        }
        if spelling == "@" {
            if self.attributes.last() != Some(&self.angles) {
                self.attributes.push(self.angles);
            }
            return true;
        }
        if self.attributes.last() != Some(&self.angles) {
            return false;
        }
        if matches!(previous, "@" | ".") || spelling == "." {
            return true;
        }
        if spelling == "(" && previous != ")" {
            self.attributeParentheses = 1;
            return true;
        }
        if !super::CastType::opensArguments(spelling) {
            self.attributes.pop();
        }
        false
    }

    // The isolation specifier owns a synthetic angle level until its type ends.
    // Its nested type arguments and attribute arguments still own their commas.
    pub(super) fn atSubjectLevel(&self) -> bool {
        self.angles == 0
            || self.isolation == Some(Isolation::standalone)
                && self.angles == 1
                && self.groups.is_empty()
                && self.attributeParentheses == 0
    }

    pub(super) fn isolationSpecifier() -> Self {
        Self {
            isExpression: true,
            isolation: Some(Isolation::standalone),
            angles: 1,
            attributes: vec![1],
            attributeParentheses: 1,
            ..Self::default()
        }
    }

    pub(super) fn forCall(isType: bool) -> Self {
        Self {
            isExpression: !isType,
            ..Self::default()
        }
    }

    // The caller decides whether the token after the final angle permits
    // a specialization. Every caller shares the same argument grammar.
    pub(super) fn accept(
        &mut self,
        token: &Token,
        spelling: &str,
        prefix: Prefix<'_>,
        next: Option<&Token>,
        source: &str,
    ) -> bool {
        let kind = token.kind;
        let spelling = if matches!(kind, TokenKind::word | TokenKind::symbol) {
            spelling
        } else {
            ""
        };
        let followsAttribute = self.attributes.last() == Some(&self.angles);
        if self.isolation.is_some() {
            if spelling == "{" {
                return (self.angles == 1 || self.startsWithName)
                    && self.groups.is_empty()
                    && self.attributeParentheses == 0
                    && self.attributes.is_empty();
            }
            if self.angles == 1
                && super::CastType::opensArguments(spelling)
                && super::CastType::startsTypeComparison(prefix.previous, prefix.earlier)
            {
                return false;
            }
            if followsAttribute
                && self.angles == 1
                && self.attributeParentheses == 0
                && prefix.previous == ")"
                && prefix.earlier == "nonsending"
            {
                // A name after the specifier is unexpected when its type
                // argument list is incomplete. Swift resumes at the body.
                // A group can instead be a call followed by a comparison.
                self.startsWithName = kind == TokenKind::word;
                if !self.startsWithName && !matches!(spelling, "(" | "[" | "@" | "~") {
                    return false;
                }
            }
        }
        let previous = prefix.previous;
        let isQualified = prefix.earlier == ".";
        if self.consumesAttribute(spelling, previous) {
            return true;
        }
        if self.isExpression && followsAttribute && spelling == "nonisolated" {
            return false;
        }
        // An isolation specifier needs a following type. A qualified
        // contextual name still denotes a member, even if it takes a call.
        if self.isExpression
            && previous == ")"
            && prefix.earlier == "nonsending"
            && followsAttribute
            && matches!(spelling, ">" | "," | ")" | "]")
        {
            return false;
        }
        if self.isExpression
            && self.angles > 0
            && !followsAttribute
            && previous.starts_with('>')
            && previous.ends_with('>')
            && kind == TokenKind::word
            && !matches!(spelling, "of" | "async" | "throws")
        {
            return false;
        }
        let startsType = followsAttribute
            || previous.ends_with('&')
            || !isQualified
                && super::CastType::isTypeModifier(previous)
                && (!self.isExpression || previous != "nonisolated")
            || previous == "of" && self.groups.last() == Some(&(self.angles, true)) && !isQualified
            || matches!(previous, "<" | "<~" | "~" | "," | "(" | "[" | ":" | "->");
        match spelling {
            "<-" if !next
                .is_some_and(|value| super::CastType::isIntegerArgument(value, source)) =>
            {
                return false;
            }
            "<~" if self.isExpression => return false,
            opener if super::CastType::opensArguments(opener) => self.angles += 1,
            closes if closes.starts_with('>') => {
                // A composition inside nested type arguments can share a
                // token with the inner closing angles. A final & is infix.
                let suffix = closes.strip_suffix('&');
                let Some(left) = super::CastType::closingAngles(suffix.unwrap_or(closes))
                    .and_then(|count| self.angles.checked_sub(count))
                else {
                    return false;
                };
                // A comparison inside a group cannot finish an outer type.
                if self.groups.last().is_some_and(|&(level, _)| left < level) {
                    return false;
                }
                self.angles = left;
                if left == 0 {
                    return self.isolation.take() != Some(Isolation::standalone);
                }
            }
            "{" => return false,
            "(" if prefix.opensIsolation(next, source) => {
                if self.isExpression && self.angles == 1 && self.groups.is_empty() {
                    self.isolation.get_or_insert(Isolation::argument);
                }
                self.attributes.push(self.angles);
                self.attributeParentheses = 1;
            }
            "(" | "[" => {
                if !startsType && previous != "throws" {
                    return false;
                }
                self.groups.push((self.angles, spelling == "["));
            }
            ")" | "]" => {
                return previous != "[" && self.groups.pop().is_some();
            }
            ":" if previous == "[" || self.isArgumentLevel() => return false,
            "," if self.groups.last() == Some(&(self.angles, true)) => return false,
            // A sign starts an integer argument. A subtraction after a
            // name belongs to an expression between two comparisons.
            "-" if previous == "[" => {
                return next.is_some_and(|value| super::CastType::isIntegerArgument(value, source));
            }
            "-" => {
                return matches!(previous, "<" | ",")
                    && self.isArgumentLevel()
                    && next.is_some_and(|value| super::CastType::isIntegerArgument(value, source));
            }
            "~" => {
                return startsType
                    && (!self.isExpression
                        || token.span.start() > prefix.end
                        || matches!(previous, "(" | "[" | ":" | ","));
            }
            "..." if self.groups.last() == Some(&(self.angles, false)) => {
                return !matches!(previous, "(" | ",")
                    && next.is_some_and(|item| matches!(item.span.text(source), Some(")" | ",")));
            }
            "." => {
                return !matches!(previous, "<" | "," | "(" | "[" | ":" | "->")
                    && !(previous.ends_with('?') && token.span.start() > prefix.end);
            }
            "#" => return false,
            operator if super::isOperator(kind, operator) => {
                return operator == "&" && !startsType
                    || operator.bytes().all(|byte| matches!(byte, b'!' | b'?'))
                        && !next.is_some_and(|item| {
                            matches!(item.kind, TokenKind::word | TokenKind::literal)
                        });
            }
            "some" | "any" | "each"
                if !matches!(previous, "." | "any" | "some" | "each" | "~" | "<~")
                    && !previous.ends_with('&') =>
            {
                return next.is_some_and(|item| {
                    item.kind == TokenKind::word
                        || matches!(item.span.text(source), Some("~" | "(" | "[" | "@"))
                });
            }
            _ => {
                return match kind {
                    TokenKind::literal => {
                        (self.isArgumentLevel() && matches!(previous, "<" | "<-" | "," | "-")
                            || matches!(previous, "[" | "-")
                                && next.is_some_and(|item| item.span.text(source) == Some("of")))
                            && super::CastType::isIntegerArgument(token, source)
                    }
                    TokenKind::word => {
                        previous == "."
                            || !matches!(previous, "copy" | "consume" | "await")
                                && !matches!(
                                    spelling,
                                    "as" | "is"
                                        | "true"
                                        | "false"
                                        | "self"
                                        | "super"
                                        | "nil"
                                        | "try"
                                )
                    }
                    TokenKind::symbol => true,
                    _ => false,
                };
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{ArgumentClause, Isolation, Prefix, Token, TokenKind, TypeArguments};
    use Entities::Span;

    #[test]
    fn onlyAnOuterSubjectCanReleaseAConditionSeparator() {
        let mut syntax = TypeArguments::default();
        assert!(syntax.atSubjectLevel(), "key path");
        syntax.angles = 1;
        assert!(!syntax.atSubjectLevel(), "generic argument");
        syntax.isolation = Some(Isolation::argument);
        assert!(
            !syntax.atSubjectLevel(),
            "specifier inside a generic argument"
        );
        syntax = TypeArguments::isolationSpecifier();
        assert!(!syntax.atSubjectLevel(), "specifier parentheses");
        syntax.attributeParentheses = 0;
        assert!(syntax.atSubjectLevel(), "outer type");
        syntax.groups.push((1, false));
        assert!(!syntax.atSubjectLevel(), "tuple elements");
        syntax.groups.pop();
        syntax.angles = 2;
        assert!(!syntax.atSubjectLevel(), "nested arguments");
        syntax.angles = 1;
        syntax.attributeParentheses = 2;
        assert!(!syntax.atSubjectLevel(), "nested attribute arguments");
        syntax.attributeParentheses = 0;
        assert!(syntax.atSubjectLevel(), "next condition");
    }

    fn tokens(source: &str) -> Vec<Token> {
        source
            .bytes()
            .enumerate()
            .map(|(i, byte)| Token {
                kind: if byte.is_ascii_alphabetic() {
                    TokenKind::word
                } else {
                    TokenKind::symbol
                },
                span: Span::new(source, i, i + 1).unwrap(),
            })
            .collect()
    }

    fn examine(clause: &mut ArgumentClause, source: &str, tokens: &[Token], start: usize) -> usize {
        let mut visits = 0;
        let prefix = Prefix {
            earlier: "",
            previous: "A",
            end: start,
        };
        let following = tokens[start + 1..].iter().copied().inspect(|_| visits += 1);
        clause.examine(&tokens[start], prefix, following, source);
        visits
    }

    #[test]
    fn aNestedClauseOnlyReadsItsTokensOnceAndStopsBeforeTheNextComparison() {
        let source = "A<B<C,D>,E>+F<G";
        let input = tokens(source);
        let mut clause = ArgumentClause::default();
        assert!(examine(&mut clause, source, &input, 1) > 0);
        assert!(clause.contains(&input[10]));
        assert!(!clause.contains(&input[11]));
        assert_eq!(examine(&mut clause, source, &input, 3), 0);
        assert!(examine(&mut clause, source, &input, 13) > 0);
        assert!(!clause.contains(&input[14]));
    }

    #[test]
    fn aComparisonCanContainAClosedClauseWithoutOwningTheRestOfTheExpression() {
        let source = "A<B<C,D>+E<F,G>";
        let input = tokens(source);
        let mut clause = ArgumentClause::default();
        examine(&mut clause, source, &input, 1);
        assert!(clause.contains(&input[7]));
        assert!(!clause.contains(&input[8]));
        assert_eq!(examine(&mut clause, source, &input, 3), 0);
        assert!(examine(&mut clause, source, &input, 10) > 0);
        assert!(clause.contains(&input[14]));
    }

    #[test]
    fn onlyMatchedAnglesOwnCommasAroundSiblingSpecializations() {
        for (source, expected) in [
            ("A<B,C<D,E>,F<G,H>", &[7, 14][..]),
            ("A<B,C<D,E>,F<G,H>>", &[3, 7, 10, 14]),
            ("A<B,C<D,E>,F<G,H", &[7]),
            ("A<B,C<D,E>,F<G,H>", &[7, 14]),
        ] {
            let input = tokens(source);
            let mut clause = ArgumentClause::default();
            examine(&mut clause, source, &input, 1);
            let commas = input
                .iter()
                .enumerate()
                .filter_map(|(index, token)| {
                    (token.span.text(source) == Some(",") && clause.contains(token))
                        .then_some(index)
                })
                .collect::<Vec<_>>();
            assert_eq!(commas, expected, "{source}");
            assert_eq!(examine(&mut clause, source, &input, 5), 0);
        }
    }

    #[test]
    fn aNewClauseReleasesOpenComparisonsAndNestedRanges() {
        let source = "X<Y,A<B,C>+F<G<H,I>,J>";
        let input = tokens(source);
        let mut clause = ArgumentClause::default();
        examine(&mut clause, source, &input, 1);
        assert_eq!(clause.openers, [1]);
        assert_eq!(clause.ranges.len(), 1);
        assert_eq!(clause.ranges[0], 5..10);
        examine(&mut clause, source, &input, 12);
        assert!(clause.openers.is_empty());
        assert_eq!(clause.ranges.len(), 1);
        assert_eq!(clause.ranges[0], 12..22);
        assert!(!clause.contains(&input[7]));
        assert!(clause.contains(&input[19]));
    }

    #[test]
    fn aNewNameCannotBorrowTheNextDeclarationsClosingAngle() {
        for separator in ["\n", "\r", "\r\n", " \n "] {
            let source = format!("A<B{separator}C<D>");
            let mut input = tokens(&source);
            input.retain(|token| !token.span.text(&source).unwrap().trim().is_empty());
            let mut clause = ArgumentClause::default();
            examine(&mut clause, &source, &input, 1);
            assert_eq!(clause.examined, 3, "{separator:?}");
            assert!(!clause.contains(&input[3]));
            assert!(!clause.contains(&input[6]));
            assert!(examine(&mut clause, &source, &input, 4) > 0);
            assert!(clause.contains(&input[6]));
        }
    }

    #[test]
    fn aWrappedTypeContinuesThroughAttributesModifiersAndEffects() {
        for parts in [
            &["@", "Sendable", "\n", "T"][..],
            &["any", "\n", "P"],
            &["repeat", "\n", "each", "\n", "T"],
            &["[", "N", "\n", "of", "\n", "T", "]"],
            &["(", ")", "async", "\n", "throws", "->", "T"],
            &["(", ")", "async", "\n", "rethrows", "->", "T"],
        ] {
            let source = format!("A<{}>", parts.join(" "));
            let mut input = tokens("A<");
            let mut start = 2;
            for part in parts {
                if *part != "\n" {
                    input.push(Token {
                        kind: if part.as_bytes()[0].is_ascii_alphabetic() {
                            TokenKind::word
                        } else {
                            TokenKind::symbol
                        },
                        span: Span::new(&source, start, start + part.len()).unwrap(),
                    });
                }
                start += part.len() + 1;
            }
            input.push(Token {
                kind: TokenKind::symbol,
                span: Span::new(&source, source.len() - 1, source.len()).unwrap(),
            });
            let mut clause = ArgumentClause::default();
            examine(&mut clause, &source, &input, 1);
            assert!(clause.contains(input.last().unwrap()), "{source}");
        }
    }

    #[test]
    fn lookaheadStopsAtTheLimitForAnglesAndGroups() {
        for depth in [1, 2, 7, 1024, 1025, 1024, 1] {
            let angles = format!("{}T{}", "A<".repeat(depth), ">".repeat(depth));
            let groups = format!("A<{}T{}>", "(".repeat(depth), ")".repeat(depth));
            for source in [angles, groups] {
                let input = tokens(&source);
                let mut clause = ArgumentClause::default();
                let visits = examine(&mut clause, &source, &input, 1);
                assert_eq!(
                    clause.contains(input.last().unwrap()),
                    depth <= 1024,
                    "depth {depth}"
                );
                if depth > 1024 {
                    assert!(visits < source.len() - depth, "depth {depth}");
                }
            }
        }
    }
}
