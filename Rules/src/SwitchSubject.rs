use super::{CastType::Tail, Context, Prefix, Recovery::Resume, Types::TypeArguments};
use Entities::{Token, TokenKind};

impl TypeArguments {
    // The root is a type. After a period Swift can read <~ as a binary
    // operator. A separate tilde can still suppress a type constraint.
    pub(super) fn continues(
        &mut self,
        token: &Token,
        spelling: &str,
        prefix: Prefix<'_>,
        isQuestion: bool,
        next: Option<&Token>,
        source: &str,
    ) -> bool {
        let kind = token.kind;
        // A separated operator can introduce a closure or an implicit member.
        // Attached optional components still belong to the subject.
        if self.atSubjectLevel()
            && (spelling == ","
                || matches!(spelling, "in" | "where") && prefix.previous != "."
                || token.span.start() > prefix.end
                    && spelling.starts_with(['!', '?'])
                    && next.is_some_and(|item| {
                        self.angles == 0 || matches!(item.span.text(source), Some("{" | "."))
                    }))
        {
            return false;
        }
        if self.angles > 0 || super::CastType::opensArguments(spelling) {
            if !self.accept(token, spelling, prefix, next, source) {
                return false;
            }
            // The next word is an operand, even after the final angle.
            return self.angles > 0
                || !spelling.ends_with('&')
                    && !next.is_some_and(|item| {
                        matches!(
                            item.kind,
                            TokenKind::word
                                | TokenKind::literal
                                | TokenKind::patternDelimiter
                                | TokenKind::stringDelimiter
                        ) || item.kind == TokenKind::symbol
                            && (item.span.text(source) == Some("#")
                                || matches!(item.span.text(source), Some("(" | "["))
                                    && source[token.span.end()..item.span.start()]
                                        .contains(['\r', '\n']))
                    });
        }
        let previous = prefix.previous;
        match spelling {
            "." => self.isExpression = true,
            ":" => return false,
            "as" | "is" | "else" if previous != "." => return false,
            // Attached marks are key path components. The check above ends the
            // path at a separated mark.
            operator if super::isOperator(kind, operator) => {
                return !isQuestion && operator.bytes().all(|byte| matches!(byte, b'!' | b'?'));
            }
            _ => (),
        }
        true
    }
}

impl Context<'_> {
    pub(super) fn recordSubject(
        &mut self,
        token: &Token,
        spelling: &str,
        next: Option<&Token>,
        source: &str,
        isQuestion: bool,
    ) {
        let prefix = self.prefix();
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
            header.subjectType = Some(TypeArguments::default());
        } else if !isNested
            && spelling == "("
            && header.subjectType.is_none()
            && prefix.opensIsolation(next, source)
        {
            // A following tuple or collection must be a type. Reuse the
            // argument recognizer with a level for this candidate.
            header.subjectType = Some(TypeArguments::isolationSpecifier());
        } else if let Some(path) = &mut header.subjectType
            && !path.continues(token, spelling, prefix, isQuestion, next, source)
        {
            header.subjectType = None;
        }
        if isNested {
            return;
        }
        // The closing parenthesis is inside the condition. Only a brace
        // immediately after that group can be its body.
        if spelling != "{" {
            header.isAvailability =
                spelling == "(" && matches!(self.previous, "#available" | "#unavailable");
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
            header.hasBody |= header.isAvailability
                || header.subjectType.is_some()
                || matches!(self.cast, Tail::complete)
                || self.earlier != "."
                    && (matches!(self.previous, "true" | "false" | "nil")
                        || self.endsValue && self.previous.is_empty()
                        || header.patternEnd == self.previousEnd);
        }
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
    pub(super) fn hasSwitchBoundary(
        &self,
        following: impl Iterator<Item = Token>,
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

#[cfg(test)]
mod Tests {
    use super::{Prefix, Token, TokenKind, TypeArguments};
    use Entities::Span;

    #[test]
    fn subjectKeywordsEndThePathUnlessTheyNameAMember() {
        for (previous, spelling, expected) in [
            (".", "else", true),
            ("}", "else", false),
            ("}", "elsewhere", true),
            ("}", "as", false),
            (".", "as", true),
            ("}", "is", false),
            (".", "is", true),
            ("}", "else", false),
        ] {
            let source = format!("{previous}{spelling}");
            let token = Token {
                kind: TokenKind::word,
                span: Span::new(&source, previous.len(), source.len()).unwrap(),
            };
            let prefix = Prefix {
                previous,
                earlier: "",
                end: previous.len(),
            };
            assert_eq!(
                TypeArguments::default().continues(&token, spelling, prefix, false, None, &source),
                expected,
                "{source}",
            );
        }
    }

    #[test]
    fn aClosureOperandAfterAnIsolatedTypeRequiresASeparatedOperator() {
        for (suffix, keepsType) in [
            (" ?? {", false),
            ("?? {", true),
            (" !! {", false),
            ("!! {", true),
            (" ?? ,", true),
            (" !! .", false),
            ("!! .", true),
            (" ?! .", false),
            ("?! .", true),
            (" ?? {", false),
        ] {
            let base = "nonisolated(nonsending) () -> T";
            let source = format!("{base}{suffix}");
            let token = |kind, a, b| Token {
                kind,
                span: Span::new(&source, a, b).unwrap(),
            };
            let mut subject = TypeArguments::isolationSpecifier();
            let mut prefix = Prefix {
                previous: "(",
                earlier: "nonisolated",
                end: 12,
            };
            for (kind, start, end) in [
                (TokenKind::word, 12, 22),
                (TokenKind::symbol, 22, 23),
                (TokenKind::symbol, 24, 25),
                (TokenKind::symbol, 25, 26),
                (TokenKind::symbol, 27, 29),
                (TokenKind::word, 30, 31),
            ] {
                let part = token(kind, start, end);
                let spelling = part.span.text(&source).unwrap();
                assert!(subject.continues(&part, spelling, prefix, false, None, &source));
                prefix = Prefix {
                    previous: spelling,
                    earlier: prefix.previous,
                    end,
                };
            }
            let start = source.len() - 4;
            let op = token(TokenKind::symbol, start, start + 2);
            let name = op.span.text(&source).unwrap();
            let next = token(TokenKind::symbol, start + 3, start + 4);
            assert_eq!(
                subject.continues(&op, name, prefix, false, Some(&next), &source),
                keepsType,
                "{suffix}",
            );
            let mut keyPath = TypeArguments::default();
            assert_eq!(
                keyPath.continues(&op, name, prefix, false, Some(&next), &source),
                keepsType && !suffix.starts_with(' '),
                "{suffix}",
            );
        }
    }
}
