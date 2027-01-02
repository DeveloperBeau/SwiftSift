use super::{Context, Reports, isOperator};
use Entities::{Span, Token, TokenKind};

#[derive(Clone, Default, PartialEq)]
enum Label {
    #[default]
    absent,
    comment,
    bundle,
    other,
}

#[derive(Clone, Default, PartialEq)]
enum Value {
    #[default]
    start,
    falseLiteral,
    stringBody,
    stringEnd,
    afterOperator,
    expression,
}

#[derive(Clone, Default)]
enum TypePosition {
    #[default]
    expression,
    root,
    rootName,
    rootMember,
}

#[derive(Clone, Default)]
struct Argument {
    position: TypePosition,
    label: Label,
    start: Option<Span>,
    value: Value,
    hasContent: bool,
    layoutBreaks: usize,
}

impl Argument {
    fn accept(&mut self, token: &Token, text: &str, hasColon: bool) {
        use self::Value::*;
        use Entities::TokenKind::*;
        if self.start.is_none() {
            if token.kind == word && hasColon {
                self.label = match text {
                    "comment" => Label::comment,
                    "bundle" => Label::bundle,
                    _ => Label::other,
                };
                return;
            }
            if self.label != Label::absent && token.kind == symbol && text == ":" {
                return;
            }
            self.start = Some(token.span);
        }
        // Raw hashes belong to the same literal. An escaped interpolation is a value.
        if token.kind == stringDelimiter && text.starts_with('#') {
            return;
        }
        self.value = match (&self.value, token.kind, text) {
            (start, word, "false") => falseLiteral,
            (start | afterOperator, stringDelimiter, "\"" | "\"\"\"") => stringBody,
            (stringBody, stringDelimiter, "\"" | "\"\"\"") => stringEnd,
            (stringBody, stringSegment, _) => {
                self.hasContent = true;
                stringBody
            }
            (stringBody, stringLayout, _) => {
                // A continuation contributes one break. Indentation contributes none.
                self.layoutBreaks += usize::from(text.starts_with(['\r', '\n', '\\']));
                stringBody
            }
            (stringEnd, symbol, _)
                if isOperator(token.kind, text) && !matches!(text, "?" | "=") =>
            {
                self.hasContent = true;
                afterOperator
            }
            _ => expression,
        };
    }
}

// Only direct labels and the first relevant value of each kind belong to this call.
#[derive(Clone, Default)]
pub(super) struct CallArguments {
    argument: Argument,
    count: usize,
    isEmptyMessage: bool,
    isFalseAssertion: bool,
    hasKey: bool,
    hasComment: bool,
    hasBundle: bool,
    dynamicKey: Option<Span>,
    dynamicComment: Option<Span>,
}

impl CallArguments {
    // A key path root can end in a metatype. Later components are ordinary
    // member references. The cast parser owns the types after as and is.
    pub(super) fn expectsTypeArguments(
        &mut self,
        token: &Token,
        text: &str,
        context: &Context<'_>,
    ) -> bool {
        use self::TypePosition::*;
        let position = &mut self.argument.position;
        let expectsType = matches!(position, rootName);
        match (token.kind, text) {
            (TokenKind::unknown, "\\") => *position = root,
            (TokenKind::word, _) if matches!(position, root) => *position = rootName,
            (TokenKind::symbol, "(" | "[") if matches!(position, root) => *position = rootName,
            (TokenKind::symbol, ".") if matches!(position, rootName) => *position = rootMember,
            (TokenKind::word, _) if matches!(position, rootMember) => {
                *position = if super::super::CastType::startsTypeComparison(text, context.previous)
                {
                    rootName
                } else {
                    expression
                };
            }
            (TokenKind::symbol, "." | "&" | "[") if matches!(position, root | rootName) => {
                *position = expression
            }
            (TokenKind::symbol, "?") if context.previousEnd < token.span.start() => {
                *position = expression
            }
            (TokenKind::symbol, "<" | "<~" | "<-" | "&" | "~" | "?" | "!") => (),
            (TokenKind::symbol, _) if isOperator(token.kind, text) => *position = expression,
            _ => (),
        }
        expectsType
    }

    pub(super) fn accept(
        &mut self,
        token: &Token,
        text: &str,
        hasColon: bool,
        context: &Context<'_>,
    ) {
        if token.kind == TokenKind::symbol && text == "," && !context.isInCondition() {
            self.finishArgument();
        } else {
            self.argument.accept(token, text, hasColon);
        }
    }

    // A list of argument names alone is a function reference, such as name(_:file:).
    pub(super) fn isReference(&self) -> bool {
        self.count == 0 && self.argument.start.is_none() && self.argument.label != Label::absent
    }

    fn finishArgument(&mut self) {
        let argument = std::mem::take(&mut self.argument);
        let Some(start) = argument.start else { return };
        if self.count == 0 {
            // An empty single-line string has no breaks. One empty content line has two.
            self.isEmptyMessage = argument.value == Value::stringEnd
                && !argument.hasContent
                && matches!(argument.layoutBreaks, 0 | 2);
            self.isFalseAssertion =
                argument.label == Label::absent && argument.value == Value::falseLiteral;
        }
        self.count += 1;
        let dynamic = (argument.value != Value::stringEnd).then_some(start);
        match argument.label {
            Label::absent if !self.hasKey => {
                self.hasKey = true;
                self.dynamicKey = dynamic;
            }
            Label::comment if !self.hasComment => {
                self.hasComment = true;
                self.dynamicComment = dynamic;
            }
            Label::bundle => self.hasBundle = true,
            _ => (),
        }
    }

    pub(super) fn report(mut self, name: Span, reports: &mut Reports) -> Result<(), String> {
        use Entities::DiagnosticRule::*;
        self.finishArgument();
        let matches = match reports.rule {
            legacyRandom | legacyUigraphicsFunction => true,
            xctfailMessage | fatalErrorMessage => {
                self.count == 0 || self.count == 1 && self.isEmptyMessage
            }
            discouragedAssert => self.isFalseAssertion,
            nslocalizedstringRequireBundle => !self.hasBundle,
            nslocalizedstringKey => {
                for span in [self.dynamicKey, self.dynamicComment].into_iter().flatten() {
                    reports.record(span)?;
                }
                false
            }
            forceTry | forceCast | fallthrough => unreachable!("call rule required"),
        };
        if matches {
            reports.record(name)?;
        }
        Ok(())
    }
}
