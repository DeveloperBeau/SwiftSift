use super::{Context, Scope, ScopeLimit};
use Entities::{Token, TokenKind};

#[derive(Default)]
struct Group {
    start: usize,
    signature: Option<usize>,
}

/// The parenthesized parameter lists at the start of Swift closures.
#[derive(Default)]
pub(super) struct ClosureParameters {
    examined: usize,
    groups: Vec<usize>,
    pending: Vec<Group>,
}

impl ClosureParameters {
    pub(super) fn contains(
        &mut self,
        context: &Context<'_>,
        opener: &Token,
        rest: impl Iterator<Item = Token>,
        source: &str,
    ) -> bool {
        if !matches!(
            context.scopes.last(),
            Some(Scope::block | Scope::trailingBlock)
        ) || !matches!(context.previous, "{" | "]" | ")") && !context.followsAttribute
        {
            return false;
        }
        let start = opener.span.start();
        if start >= self.examined {
            // Swift can recover a broken signature at a later in token
            // when an expression begins with a closure. The same words
            // after an ordinary statement can start an independent loop.
            let recoversSignature = context.previous == "{"
                && context.scopes.last() == Some(&Scope::block)
                && matches!(context.earlier, "=" | "return" | "(" | "[" | ":" | ",");
            self.scan(*opener, rest, source, recoversSignature);
        }
        self.groups.binary_search(&start).is_ok()
    }

    // A parameter attribute can itself contain a closure. Record nested
    // matches during the outer scan so each token is examined only once.
    fn scan(
        &mut self,
        opener: Token,
        rest: impl Iterator<Item = Token>,
        source: &str,
        recoversSignature: bool,
    ) {
        self.groups.clear();
        self.pending.clear();
        let mut outer = Group::default();
        let mut braces = 0usize;
        let mut followsGroup = false;
        let mut tokens = std::iter::once(opener).chain(rest).peekable();
        while let Some(token) = tokens.next() {
            self.examined = token.span.end();
            match (token.kind, token.span.text(source)) {
                (TokenKind::symbol, Some("(")) => {
                    if self.pending.len() >= ScopeLimit {
                        break;
                    }
                    self.pending.push(Group {
                        start: token.span.start(),
                        signature: None,
                    });
                }
                (TokenKind::symbol, Some(")")) => {
                    let Some(group) = self.pending.pop() else {
                        break;
                    };
                    if matches!(
                        tokens.peek().and_then(|next| next.span.text(source)),
                        Some("in" | "async" | "throws" | "->")
                    ) {
                        // A return type can be a function. Its arrow cannot
                        // replace the original parameters at the same depth.
                        self.pending
                            .last_mut()
                            .unwrap_or(&mut outer)
                            .signature
                            .get_or_insert(group.start);
                    }
                }
                // A standalone async call may precede a loop or a member named in.
                // Only an effect followed by another effect, an arrow or in
                // can extend a well-formed signature.
                (TokenKind::word, Some("async"))
                    if followsGroup
                        && (!recoversSignature || !self.pending.is_empty())
                        && !matches!(
                            tokens.peek().and_then(|item| item.span.text(source)),
                            Some("throws" | "->" | "in")
                        ) =>
                {
                    self.pending.last_mut().unwrap_or(&mut outer).signature = None;
                }
                (TokenKind::word, Some("in")) => {
                    if let Some(start) = self
                        .pending
                        .last_mut()
                        .unwrap_or(&mut outer)
                        .signature
                        .take()
                    {
                        self.groups.push(start);
                    }
                }
                (TokenKind::symbol, Some("{" | "}" | ";")) => {
                    self.pending.last_mut().unwrap_or(&mut outer).signature = None;
                    // A return type attribute may contain a closure with
                    // statements. Only an unmatched end stops the search.
                    if self.pending.len() == 1
                        && token.span.text(source) != Some("{")
                        && braces == 0
                    {
                        break;
                    }
                    match token.span.text(source) {
                        Some("{") => braces += 1,
                        Some("}") => braces = braces.saturating_sub(1),
                        _ => (),
                    }
                }
                _ => (),
            }
            followsGroup = token.kind == TokenKind::symbol && token.span.text(source) == Some(")");
            if self.pending.is_empty() && outer.signature.is_none() {
                break;
            }
        }
        self.groups.sort_unstable();
    }
}

#[cfg(test)]
mod tests {
    use super::{ClosureParameters, Context, Scope, Token, TokenKind};
    use Entities::Span;

    fn tokens(parts: &[&str]) -> (String, Vec<Token>) {
        let source = parts.concat();
        let mut offset = 0;
        let values = parts
            .iter()
            .map(|part| {
                let start = offset;
                offset += part.len();
                Token {
                    kind: if part.starts_with(char::is_alphabetic) {
                        TokenKind::word
                    } else {
                        TokenKind::symbol
                    },
                    span: Span::new(&source, start, offset).unwrap(),
                }
            })
            .collect();
        (source, values)
    }

    #[test]
    fn theOuterScanKeepsNestedSignaturesAndReleasesTheNextGroup() {
        let (source, values) = tokens(&[
            "(", "@", "A", "(", "{", "(", "x", ")", "in", "x", "}", ")", "p", ")", "async",
            "throws", "->", "(", ")", "->", "T", "in", "(", "x", ")", "async", "(", "y", ")", "}",
        ]);
        let mut group = ClosureParameters::default();
        let context = Context {
            scopes: vec![Scope::block],
            previous: "{",
            ..Context::default()
        };
        let mut visited = 0;
        let rest = values[1..].iter().copied().inspect(|_| visited += 1);
        assert!(group.contains(&context, &values[0], rest, &source));
        assert_eq!(visited, 21);
        assert_eq!(group.groups, [0, 5]);
        for (index, expected) in [(3, false), (5, true), (17, false), (5, true)] {
            let rest = values[index + 1..]
                .iter()
                .copied()
                .inspect(|_| visited += 1);
            assert_eq!(
                group.contains(&context, &values[index], rest, &source),
                expected,
                "{index}"
            );
            assert_eq!(visited, 21);
        }
        let rest = values[23..].iter().copied().inspect(|_| visited += 1);
        assert!(!group.contains(&context, &values[22], rest, &source));
        assert_eq!(visited, 25);
        assert!(group.groups.is_empty());
    }

    #[test]
    fn anUnfinishedListAndAnExcessiveDepthCannotClaimAnotherSignature() {
        for depth in [1, 2, 16, 1024, 1025, 1024, 2, 1] {
            let mut parts = vec!["("; depth];
            parts.extend(std::iter::repeat_n(")", depth));
            parts.push("in");
            let (source, values) = tokens(&parts);
            let mut group = ClosureParameters::default();
            group.scan(values[0], values[1..].iter().copied(), &source, false);
            assert_eq!(
                group.groups.as_slice(),
                if depth > 1024 { &[][..] } else { &[0][..] },
                "{depth}"
            );
            assert!(group.pending.len() <= 1024);
            group.scan(values[0], values[1..depth].iter().copied(), &source, false);
            assert!(group.groups.is_empty());
        }
        for end in ["}", ";", "}", ";"] {
            let (source, values) = tokens(&["(", "x", end, ")", "in"]);
            let mut group = ClosureParameters::default();
            group.scan(values[0], values[1..].iter().copied(), &source, false);
            assert_eq!(group.examined, 3);
            assert!(group.groups.is_empty());
        }
    }
}
