use super::super::{
    CastType, Context, ScopeLimit,
    Types::{TypeArguments, closingParts},
    isPrefixOperator,
};
use super::Arguments::CallArguments;
use Entities::{Token, TokenKind};

// The comma in a < x, y > z separates arguments. The one in A<X, Y>.key
// belongs to a specialization. Keep the direct arguments until the next
// token after the closing angle resolves the ambiguity.
struct Candidate {
    depth: usize,
    first: usize,
    syntax: TypeArguments,
}

#[derive(Default)]
pub(super) struct Specializations {
    pending: Vec<Candidate>,
    snapshots: Vec<CallArguments>,
}

impl Specializations {
    pub(super) fn leave(&mut self, depth: usize) {
        while self.pending.last().is_some_and(|entry| entry.depth > depth) {
            self.discard();
        }
    }

    // An attribute can take a call as a value. A direct call in a
    // tuple or a collection makes the candidate an expression instead.
    pub(super) fn beginCall(&mut self) {
        if self
            .pending
            .last()
            .is_some_and(|entry| !entry.syntax.allowsCall())
        {
            self.discard();
        }
    }

    fn discard(&mut self) {
        if let Some(candidate) = self.pending.pop() {
            self.snapshots.truncate(candidate.first);
        }
    }

    // The contents of a tuple or array can rule out a type. Their commas
    // are never direct arguments and therefore need no snapshots.
    pub(super) fn inspectGroup(
        &mut self,
        owner: usize,
        context: &Context<'_>,
        token: &Token,
        text: &str,
        next: Option<&Token>,
        source: &str,
    ) -> Result<(), String> {
        if let Some(candidate) = self.pending.last_mut()
            && candidate.depth == owner
        {
            if !candidate
                .syntax
                .accept(token, text, context.prefix(), next, source)
            {
                self.discard();
            } else if candidate.syntax.angles > ScopeLimit {
                return Err("Lint nesting limit".into());
            }
        }
        Ok(())
    }

    pub(super) fn accept(
        &mut self,
        arguments: &mut CallArguments,
        context: &Context<'_>,
        token: &Token,
        text: &str,
        next: Option<&Token>,
        source: &str,
    ) -> Result<(), String> {
        let depth = context.scopes.len();
        let hasColon = super::super::isColon(next, source);
        let typePosition = arguments.expectsTypeArguments(token, text, context);
        arguments.accept(token, text, hasColon, context);
        if self.pending.last().is_none_or(|entry| entry.depth != depth) {
            if token.kind != TokenKind::symbol
                || !CastType::opensArguments(text)
                || !context.endsValue
            {
                return Ok(());
            }
            // A completed group, literal or specialization is the left operand of a comparison.
            // An ordinary member named Type can still take arguments outside a type position.
            let isType = typePosition || matches!(context.cast, CastType::Tail::arguments(_, _));
            // A detached opening angle can introduce a prefix operator
            // after a contextual keyword. In a type it still opens arguments.
            if !isType
                && token.span.start() != context.previousEnd
                && context.introducesOperand(token, text, source)
            {
                return Ok(());
            }
            if !context.canSpecialize || typePosition && context.startsTypeComparison() {
                return Ok(());
            }
            self.pending.push(Candidate {
                depth,
                first: self.snapshots.len(),
                syntax: TypeArguments::forCall(isType),
            });
        }
        let candidate = self.pending.last_mut().expect("active candidate");
        let before = candidate.syntax.angles;
        let (spelling, suffix) = closingParts(text, before);
        if !candidate
            .syntax
            .accept(token, spelling, context.prefix(), next, source)
        {
            self.discard();
            return Ok(());
        }
        let after = candidate.syntax.angles;
        if after > before {
            if self.snapshots.len() >= ScopeLimit {
                return Err("Lint nesting limit".into());
            }
            self.snapshots.push(arguments.clone());
        } else if after < before {
            let specializes =
                !candidate.syntax.isExpression || disambiguates(token, suffix, next, source);
            for _ in after..before {
                if self.snapshots.len() == candidate.first {
                    break;
                }
                let saved = self.snapshots.pop().expect("saved argument list");
                if specializes {
                    *arguments = saved;
                }
            }
            if after == 0 {
                if specializes && !suffix.is_empty() {
                    arguments.expectsTypeArguments(token, suffix, context);
                }
                self.discard();
            }
        }
        Ok(())
    }
}

fn disambiguates(token: &Token, suffix: &str, next: Option<&Token>, source: &str) -> bool {
    if suffix.starts_with(['?', '!']) {
        return true;
    }
    let Some(next) = next else {
        return suffix.is_empty();
    };
    if !suffix.is_empty() {
        return suffix == "&" && next.span.start() == token.span.end();
    }
    if next.kind != TokenKind::symbol {
        return false;
    }
    match next.span.text(source) {
        Some("(" | "[") => !source[token.span.end()..next.span.start()].contains(['\r', '\n']),
        Some("&") => !isPrefixOperator(next, "&", source),
        Some(")" | "]" | "}" | "{" | "." | "," | ";" | ":") => true,
        _ => false,
    }
}
