use super::{CastType::Tail, Context, Recovery::Resume};
use Entities::{Token, TokenKind};

/// The type or key path that can end one switch subject.
#[derive(Default)]
pub(super) struct SubjectType {
    angles: usize,
    isMember: bool,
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

// The spelling and spacing before the current token.
struct Prefix<'a> {
    previous: &'a str,
    earlier: &'a str,
    end: usize,
}

impl SubjectType {
    // An attribute can own another attribute inside a type argument
    // without opening a parenthesis, bracket or brace.
    pub(super) fn exceedsNestingLimit(&self) -> bool {
        self.attributes.len() > super::ScopeLimit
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

    // The root is a type. After a period Swift can read <~ as a binary
    // operator. A separate tilde can still suppress a type constraint.
    fn continues(
        &mut self,
        token: &Token,
        spelling: &str,
        prefix: Prefix<'_>,
        isQuestion: bool,
        next: Option<&Token>,
        source: &str,
    ) -> bool {
        let kind = token.kind;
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
        if self.angles > 0 && self.consumesAttribute(spelling, previous) {
            return true;
        }
        if self.isMember && followsAttribute && spelling == "nonisolated" {
            return false;
        }
        // An isolation specifier needs a following type. A qualified
        // contextual name still denotes a member, even if it takes a call.
        if self.isMember
            && previous == ")"
            && prefix.earlier == "nonsending"
            && followsAttribute
            && matches!(spelling, ">" | "," | ")" | "]")
        {
            return false;
        }
        if self.isMember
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
                && (!self.isMember || previous != "nonisolated")
            || previous == "of" && self.groups.last() == Some(&(self.angles, true)) && !isQualified
            || matches!(previous, "<" | "<~" | "~" | "," | "(" | "[" | ":" | "->");
        match spelling {
            "<-" if !next
                .is_some_and(|value| super::CastType::isIntegerArgument(value, source)) =>
            {
                return false;
            }
            "<~" if self.isMember => return false,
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
                    return self.isolation.take() != Some(Isolation::standalone)
                        && suffix.is_none()
                        && !next.is_some_and(|item| {
                            matches!(
                                item.kind,
                                TokenKind::word
                                    | TokenKind::literal
                                    | TokenKind::patternDelimiter
                                    | TokenKind::stringDelimiter
                            ) || item.kind == TokenKind::symbol
                                && (matches!(item.span.text(source), Some("??" | "#"))
                                    || self.isMember
                                        && closes.ends_with('>')
                                        && item
                                            .span
                                            .text(source)
                                            .is_some_and(|text| text.starts_with('!'))
                                    || matches!(item.span.text(source), Some("(" | "["))
                                        && source[token.span.end()..item.span.start()]
                                            .contains(['\r', '\n']))
                        });
                }
            }
            "{" if self.angles > 0 => return false,
            "(" if self.angles > 0
                && previous == "nonisolated"
                && !isQualified
                && next.is_some_and(|item| item.span.text(source) == Some("nonsending")) =>
            {
                if self.isMember && self.angles == 1 && self.groups.is_empty() {
                    self.isolation.get_or_insert(Isolation::argument);
                }
                self.attributes.push(self.angles);
                self.attributeParentheses = 1;
            }
            "(" | "[" if self.angles > 0 => {
                if !startsType && previous != "throws" {
                    return false;
                }
                self.groups.push((self.angles, spelling == "["));
            }
            ")" | "]" if self.angles > 0 => {
                return previous != "[" && self.groups.pop().is_some();
            }
            ":" if self.angles > 0 && previous == "[" => return false,
            "," if self.groups.last() == Some(&(self.angles, true)) => return false,
            // A sign starts an integer argument. A subtraction after a
            // name belongs to an expression between two comparisons.
            "-" if self.angles > 0 && previous == "[" => {
                return next.is_some_and(|value| super::CastType::isIntegerArgument(value, source));
            }
            "-" if self.angles > 0 => {
                return matches!(previous, "<" | ",")
                    && self.isArgumentLevel()
                    && next.is_some_and(|value| super::CastType::isIntegerArgument(value, source));
            }
            "~" if self.angles > 0 => {
                return startsType
                    && (!self.isMember
                        || token.span.start() > prefix.end
                        || matches!(previous, "(" | "[" | ":" | ","));
            }
            "..." if self.groups.last() == Some(&(self.angles, false)) => {
                return !matches!(previous, "(" | ",")
                    && next.is_some_and(|item| matches!(item.span.text(source), Some(")" | ",")));
            }
            "." if self.angles > 0 => {
                return !matches!(previous, "<" | "," | "(" | "[" | ":" | "->")
                    && !(previous.ends_with('?') && token.span.start() > prefix.end);
            }
            "#" if self.angles > 0 => return false,
            operator if self.angles > 0 && super::isOperator(kind, operator) => {
                return operator == "&" && !startsType
                    || operator.bytes().all(|byte| matches!(byte, b'!' | b'?'))
                        && !next.is_some_and(|item| {
                            matches!(item.kind, TokenKind::word | TokenKind::literal)
                        });
            }
            "some" | "any" | "each" if self.angles > 0 && previous != "." => {
                return next.is_some_and(|item| {
                    item.kind == TokenKind::word
                        || matches!(item.span.text(source), Some("~" | "(" | "[" | "@"))
                });
            }
            _ if self.angles > 0 => {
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
            "." => self.isMember = true,
            ":" | "," => return false,
            "as" | "is" if previous != "." => return false,
            // A spaced run of ? and ! can still be key path components.
            // A ternary question or another operator starts a new operand.
            operator if super::isOperator(kind, operator) => {
                return !isQuestion && operator.bytes().all(|byte| matches!(byte, b'!' | b'?'));
            }
            _ => (),
        }
        true
    }
}

impl Context<'_> {
    pub(super) fn recordSwitchSubject(
        &mut self,
        token: &Token,
        spelling: &str,
        next: Option<&Token>,
        source: &str,
        isQuestion: bool,
    ) {
        let Some(header) = self.headers.last_mut() else {
            return;
        };
        let isNested = header.depth < self.scopes.len();
        if isNested
            && header
                .subjectType
                .as_ref()
                .is_none_or(|path| path.angles == 0)
        {
            return;
        }
        // Type arguments in a key path can include commas, compositions and
        // suppressed constraints. Their angles belong to this subject alone.
        if !isNested && token.kind == TokenKind::unknown && token.span.text(source) == Some("\\") {
            header.subjectType = Some(SubjectType::default());
        } else if !isNested
            && spelling == "("
            && self.previous == "nonisolated"
            && self.earlier != "."
            && header.subjectType.is_none()
            && next.is_some_and(|item| item.span.text(source) == Some("nonsending"))
        {
            // A following tuple or collection must be a type. Reuse the
            // argument recognizer with a level for this candidate.
            header.subjectType = Some(SubjectType {
                isMember: true,
                isolation: Some(Isolation::standalone),
                angles: 1,
                attributes: vec![1],
                attributeParentheses: 1,
                ..SubjectType::default()
            });
        } else if let Some(path) = &mut header.subjectType {
            let prefix = Prefix {
                previous: self.previous,
                earlier: self.earlier,
                end: self.previousEnd,
            };
            if !path.continues(token, spelling, prefix, isQuestion, next, source) {
                header.subjectType = None;
            }
        }
        if isNested {
            return;
        }
        // The scanner emits a bare pattern as slash, literal and slash.
        // A prefix can touch the opening slash. A dividend cannot.
        if spelling == "/"
            && (!self.endsValue || token.span.start() > self.previousEnd)
            && let Some(item) = next
            && item.kind == TokenKind::literal
            && item.span.start() == token.span.end()
            && source[item.span.end()..].starts_with('/')
        {
            header.patternEnd = item.span.end() + 1;
        }
        if spelling == "{" {
            // A scalar literal, regex, key path or type cannot take a trailing
            // closure. Collections, tuples and members such as x.true can.
            header.hasBody |= header.subjectType.is_some()
                || matches!(self.cast, Tail::complete)
                || self.earlier != "."
                    && (matches!(self.previous, "true" | "false" | "nil")
                        || self.endsValue && self.previous.is_empty()
                        || header.patternEnd == self.previousEnd);
        }
    }

    // Only a question inside the subject can claim the next colon.
    pub(super) fn hasSubjectQuestion(&self) -> bool {
        self.headers
            .last()
            .is_some_and(|entry| self.arguments.questionCount(entry.depth) > entry.outerQuestions)
    }

    pub(super) fn separatesSubject(&self, spelling: &str) -> bool {
        matches!(spelling, "," | "where") || spelling == ":" && !self.hasSubjectQuestion()
    }

    pub(super) fn beginSwitchRecovery(&mut self, spelling: &str) {
        let depth = self.scopes.len();
        if spelling != "where" || !self.hasSubjectQuestion() {
            self.arguments.discardQuestions(depth);
        }
        self.recovery = Some((depth, Resume::switchBody));
    }

    // A malformed switch can consume unexpected text up to a brace. At
    // file scope a fresh statement or the end of input can leave the text
    // for the surrounding expression. Each scan starts after a closing brace
    // and stops at the next brace, so the scanned ranges do not overlap.
    pub(super) fn hasSwitchBoundary<'a>(
        &self,
        following: impl Iterator<Item = &'a Token>,
        source: &str,
    ) -> bool {
        if self.scopes.iter().rev().any(|scope| scope.closesWith("}")) {
            return true;
        }
        let mut resume = Resume::switchBody;
        for item in following {
            if !matches!(item.kind, TokenKind::word | TokenKind::symbol) {
                continue;
            }
            let text = item.span.text(source).expect("validated token");
            if matches!(text, "{" | "}") {
                return true;
            }
            resume.resumes(text, "", false);
            if resume == Resume::enclosingEnd {
                break;
            }
        }
        false
    }
}
