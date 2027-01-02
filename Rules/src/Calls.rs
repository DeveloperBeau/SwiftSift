#[path = "CallArguments.rs"]
mod Arguments;
#[path = "CallSpecializations.rs"]
mod Generics;

use self::Arguments::CallArguments;
use self::Generics::Specializations;
use super::{BlockPrefix, Context, Recovery::Resume, Reports, isOperator, visit};
use Entities::{Analysis, DiagnosticRule, Span, Token, TokenKind};

fn message(rule: DiagnosticRule) -> &'static str {
    use Entities::DiagnosticRule::*;
    match rule {
        legacyRandom => "Prefer using `type.random(in:)` over legacy functions",
        legacyUigraphicsFunction => "Prefer using `UIGraphicsImageRenderer` over legacy functions",
        xctfailMessage => "An XCTFail call should include a description of the assertion",
        fatalErrorMessage => "A fatalError call should have a message",
        discouragedAssert => {
            "Prefer `assertionFailure()` and/or `preconditionFailure()` over `assert(false)`"
        }
        nslocalizedstringKey => {
            "Static strings should be used as key/comment in NSLocalizedString in order for genstrings to work"
        }
        nslocalizedstringRequireBundle => {
            "Calls to NSLocalizedString should specify the bundle which contains the strings file"
        }
        forceCast | forceTry | fallthrough => unreachable!("call rule required"),
    }
}

fn accepts(rule: DiagnosticRule, name: &str) -> bool {
    use Entities::DiagnosticRule::*;
    match rule {
        legacyRandom => matches!(name, "arc4random" | "arc4random_uniform" | "drand48"),
        legacyUigraphicsFunction => matches!(
            name,
            "UIGraphicsBeginImageContext"
                | "UIGraphicsBeginImageContextWithOptions"
                | "UIGraphicsEndImageContext"
                | "UIGraphicsGetImageFromCurrentImageContext"
        ),
        xctfailMessage => name == "XCTFail",
        fatalErrorMessage => name == "fatalError",
        discouragedAssert => name == "assert",
        nslocalizedstringKey | nslocalizedstringRequireBundle => name == "NSLocalizedString",
        forceCast | forceTry | fallthrough => false,
    }
}

enum Form {
    arguments(CallArguments),
    block(BlockPrefix),
}

struct Call {
    depth: usize,
    name: Span,
    form: Form,
    inCondition: bool,
}

// An opening brace after a name can be the body of an if, loop or switch.
// Check the following token only when the header still permits a trailing closure.
fn continuesCondition(end: usize, next: Option<&Token>, source: &str) -> bool {
    let Some(token) = next else { return false };
    let text = token.span.text(source).expect("validated token");
    if token.kind == TokenKind::symbol && matches!(text, "{" | ",")
        || token.kind == TokenKind::word && text == "where"
    {
        return true;
    }
    if source[end..token.span.start()].contains(['\r', '\n']) {
        return false;
    }
    match token.kind {
        TokenKind::symbol => matches!(text, ":" | "." | "(" | "[") || isOperator(token.kind, text),
        TokenKind::word => matches!(text, "as" | "is"),
        _ => false,
    }
}

impl Call {
    fn start(
        depth: usize,
        name: Span,
        end: usize,
        next: Option<&Token>,
        source: &str,
        inCondition: bool,
    ) -> Option<Self> {
        let token = next.filter(|token| token.kind == TokenKind::symbol)?;
        let form = match token.span.text(source) {
            Some("(") if !source[end..token.span.start()].contains(['\r', '\n']) => {
                Form::arguments(CallArguments::default())
            }
            Some("{") => Form::block(BlockPrefix::first),
            _ => return None,
        };
        Some(Self {
            depth,
            name,
            form,
            inCondition,
        })
    }

    fn finish(
        self,
        end: usize,
        next: Option<&Token>,
        source: &str,
        reports: &mut Reports,
    ) -> Result<Option<Self>, String> {
        match self.form {
            Form::arguments(list) if list.isReference() => {
                return Ok(Self::start(
                    self.depth,
                    self.name,
                    end,
                    next,
                    source,
                    self.inCondition,
                ));
            }
            Form::arguments(list) => list.report(self.name, reports)?,
            Form::block(_) if continuesCondition(end, next, source) => {
                CallArguments::default().report(self.name, reports)?;
            }
            Form::block(_) => (),
        }
        Ok(None)
    }
}

struct Walk {
    calls: Vec<Call>,
    generics: Specializations,
    reports: Reports,
}

impl Walk {
    fn inspect(
        &mut self,
        context: &Context<'_>,
        token: &Token,
        text: &str,
        next: Option<&Token>,
        isCall: bool,
        source: &str,
    ) -> Result<(), String> {
        let depth = context.scopes.len();
        let symbol = token.kind == TokenKind::symbol;
        self.generics.leave(depth);
        // A malformed closer can abandon argument groups. Never reuse their frames.
        while self.calls.last().is_some_and(|call| {
            call.depth > depth && !(call.depth == depth + 1 && symbol && matches!(text, "(" | "{"))
        }) {
            self.calls.pop();
        }
        // A nested call owns its entire argument list, including invalid
        // comparisons. Resume the enclosing type at the end of that list.
        if let Some(call) = self.calls.last()
            && call.depth < depth
        {
            self.generics
                .inspectGroup(call.depth, context, token, text, next, source)?;
        }
        // Only visit the direct contents of the block. Nested argument
        // groups and calls have their own depth and cannot end its prefix.
        if let Some(call) = self.calls.last_mut()
            && call.depth == depth
            && let Form::block(prefix) = &mut call.form
            && !call.inCondition
            && let Some(isBody) = prefix.startsBody(token.kind, text)
        {
            let finished = self.calls.pop().expect("pending block");
            if !isBody {
                CallArguments::default().report(finished.name, &mut self.reports)?;
            }
        }
        if let Some(call) = self.calls.last_mut().filter(|call| call.depth == depth) {
            let isClose = symbol
                && matches!(
                    (&call.form, text),
                    (Form::arguments(_), ")") | (Form::block(_), "}")
                );
            if isClose {
                self.generics.leave(depth - 1);
                let finished = self.calls.pop().expect("active call");
                if matches!(finished.form, Form::block(_)) && context.isBodyAt(depth - 1) {
                    return Ok(());
                }
                if let Some(nextCall) =
                    finished.finish(token.span.end(), next, source, &mut self.reports)?
                {
                    self.calls.push(nextCall);
                }
            } else if let Form::arguments(list) = &mut call.form {
                self.generics
                    .accept(list, context, token, text, next, source)?;
            }
        }
        if isCall
            && let Some(call) = Call::start(
                depth + 1,
                token.span,
                token.span.end(),
                next,
                source,
                context
                    .currentHeader()
                    .is_some_and(|kind| kind != Resume::caseBody),
            )
        {
            self.generics.beginCall();
            self.calls.push(call);
        }
        Ok(())
    }
}

pub(super) fn analyze(
    source: &str,
    tokens: &[Token],
    rule: DiagnosticRule,
) -> Result<Analysis, String> {
    let mut walk = Walk {
        calls: Vec::new(),
        generics: Specializations::default(),
        reports: Reports::new(rule, message(rule)),
    };
    visit(
        source,
        tokens,
        |context, locations, token, text, next, skipped| {
            let isCall = !skipped
                && token.kind == TokenKind::word
                && accepts(rule, context.referenceName)
                && locations.allowsCall(context, token, next, source);
            walk.inspect(context, token, text, next, isCall, source)
        },
    )?;
    for call in walk.calls {
        match call.form {
            Form::arguments(list) => list.report(call.name, &mut walk.reports)?,
            Form::block(_) if !call.inCondition => {
                CallArguments::default().report(call.name, &mut walk.reports)?;
            }
            Form::block(_) => (),
        }
    }
    // A nested call can finish before the enclosing call contributes its first finding.
    walk.reports
        .findings
        .sort_unstable_by_key(|finding| finding.span.start());
    Ok(walk.reports.analysis())
}

#[cfg(test)]
mod tests {
    use super::{Call, Span, Token, TokenKind};

    #[test]
    fn onlyPunctuationCanReserveTheNextCallScope() {
        for input in ["drand48(", "drand48{"] {
            let name = Span::new(input, 0, 7).unwrap();
            for (kind, expected) in [
                (TokenKind::symbol, true),
                (TokenKind::literal, false),
                (TokenKind::stringSegment, false),
                (TokenKind::symbol, true),
            ] {
                let next = Token {
                    kind,
                    span: Span::new(input, 7, 8).unwrap(),
                };
                let call = Call::start(1, name, 7, Some(&next), input, false);
                assert_eq!(call.is_some(), expected, "{kind:?} in {input}");
            }
        }
    }
}
