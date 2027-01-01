#[path = "ArgumentRecovery.rs"]
mod Arguments;
#[path = "CastType.rs"]
mod CastType;
#[path = "KeywordRecovery.rs"]
mod Recovery;
#[path = "SwitchSubject.rs"]
mod SwitchSubject;

use crate::Rules;
use Entities::{Analysis, DiagnosticRule, Finding, Token, TokenKind};

const ScopeLimit: usize = 1024;

// The lexer has already separated Swift operators from names, literals and trivia.
// Accept custom operators as well as the standard ones.
fn isOperator(kind: TokenKind, spelling: &str) -> bool {
    kind == TokenKind::symbol
        && !spelling.starts_with('#')
        && !matches!(
            spelling,
            "" | "." | "," | ":" | ";" | "(" | ")" | "[" | "]" | "{" | "}" | "@" | "->"
        )
}

// A comma or whitespace on the left gives an operator prefix spacing only when
// the next operand touches it. Assignment and optional syntax have their own roles.
fn isPrefixOperator(token: &Token, spelling: &str, source: &str) -> bool {
    let right = &source[token.span.end()..];
    !matches!(spelling, "=" | "?")
        && isOperator(token.kind, spelling)
        && !right.is_empty()
        && !right.starts_with(char::is_whitespace)
        && !right.starts_with([',', ';', ':', ')', ']', '}'])
        && !right.starts_with("//")
        && !right.starts_with("/*")
}

// Swift uses the last scalar before an operator for left binding.
// A nonbreaking space separates it. Other skipped non-ASCII scalars
// such as a byte order mark keep it attached during recovery.
fn isLeftBound(gap: &str) -> bool {
    gap.chars()
        .next_back()
        .is_none_or(|last| !last.is_ascii() && last != '\u{a0}')
}

impl Rules {
    /// Reports a selected keyword check in source order with no proposed edits.
    pub fn diagnosticAnalysis(
        &self,
        source: &str,
        tokens: &[Token],
        rule: DiagnosticRule,
    ) -> Result<Analysis, String> {
        crate::selectedContent(source, tokens, true)?;
        let (keyword, message) = match rule {
            DiagnosticRule::forceCast => ("as", "Force casts should be avoided"),
            DiagnosticRule::forceTry => ("try", "Force tries should be avoided"),
            DiagnosticRule::fallthrough => ("fallthrough", "Fallthrough should be avoided"),
        };
        let mut findings = Vec::new();
        let mut context = Context::default();
        let mut code = tokens
            .iter()
            // Swift skips an unrecognized non-ASCII scalar as trivia.
            // A key path or other ASCII punctuation still has a role.
            .filter(|token| match token.kind {
                TokenKind::whitespace | TokenKind::comment => false,
                TokenKind::unknown => token
                    .span
                    .text(source)
                    .is_some_and(|text| text.is_ascii() || text.chars().nth(1).is_some()),
                _ => true,
            })
            .peekable();
        while let Some(token) = code.next() {
            let text = token.span.text(source).expect("validated token");
            let next = code.peek().copied();
            context.prepare(source, token);
            let skipped = context.skipsKeyword(token, text, next, source, code.clone());
            if !skipped
                && token.kind == TokenKind::word
                && text == keyword
                && context.matches(rule, token, next, source)
            {
                if findings.len() >= crate::ReportLimit {
                    return Err("Too many lint findings".into());
                }
                findings.push(Finding {
                    ruleID: rule.identifier().into(),
                    message: message.into(),
                    span: token.span,
                });
            }
            context.advance(token, text, next, source)?;
        }
        Ok(Analysis {
            findings,
            edits: Vec::new(),
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    arguments,
    interpolation,
    subscripts,
    parameters,
    collection,
    enumeration,
    members,
    block,
    repeatBody,
    doBody,
    trailingBlock,
}

// A postfix compilation block must start with a member access, possibly in a nested block.
#[derive(Clone, Copy, PartialEq)]
enum Conditional {
    statements,
    afterValue,
    nested,
    postfix,
}

// Each pending case or body belongs to a single nesting depth.
struct Header {
    depth: usize,
    kind: Recovery::Resume,
    producesValue: bool,
    hasBody: bool,
    continuesSubject: bool,
    subjectType: Option<SwitchSubject::SubjectType>,
    patternEnd: usize,
    outerQuestions: usize,
}

#[derive(Default)]
struct Context<'a> {
    previous: &'a str,
    earlier: &'a str,
    scopes: Vec<Scope>,
    conditions: Vec<Conditional>,
    canNameActor: bool,
    followsFunctionName: bool,
    nextBody: Option<Scope>,
    isInCompilationCondition: bool,
    endsValue: bool,
    hasCastOperand: bool,
    expectsOperand: bool,
    isStatementCast: bool,
    openAngles: usize,
    followsTypeArguments: bool,
    previousEnd: usize,
    recovery: Option<(usize, Recovery::Resume)>,
    headers: Vec<Header>,
    cast: CastType::Tail,
    arguments: Arguments::ArgumentRecovery,
    closedBlock: Option<Scope>,
}

impl<'a> Context<'a> {
    // Optional chaining and forced unwraps can touch the next token. Other
    // postfix operators need a gap or the end of the input on the right.
    fn isPostfix(&self, token: &Token, spelling: &str, next: Option<&Token>) -> bool {
        self.endsValue
            && self.previousEnd == token.span.start()
            && (matches!(spelling, "!" | "?")
                || next.is_none_or(|value| value.span.start() > token.span.end()))
            && !matches!(
                spelling,
                "(" | "[" | "{" | "," | ":" | ";" | "." | "@" | "="
            )
    }

    // A conditional compilation expression ends at the first line break outside its tokens.
    fn prepare(&mut self, source: &str, token: &Token) {
        if self.isInCompilationCondition
            && source[self.previousEnd..token.span.start()].contains(['\r', '\n'])
        {
            if let Some(state @ Conditional::afterValue) = self.conditions.last_mut() {
                *state = match (token.kind, token.span.text(source)) {
                    (TokenKind::symbol, Some(".")) => Conditional::postfix,
                    (TokenKind::symbol, Some("#if")) => Conditional::nested,
                    _ => Conditional::statements,
                };
            }
            self.isInCompilationCondition = false;
            self.endsValue = false;
            self.hasCastOperand = false;
            self.expectsOperand = false;
            self.isStatementCast = false;
            self.followsFunctionName = false;
            self.canNameActor = false;
            self.previous = "";
            self.earlier = "";
        }
    }

    fn matches(
        &self,
        rule: DiagnosticRule,
        token: &Token,
        next: Option<&Token>,
        source: &str,
    ) -> bool {
        use self::Scope::*;
        let scope = self.scopes.last();
        let previous = self.previous;
        // A keyword in a declaration or after a member period names something.
        let startsConditionalBinding = matches!(self.earlier, "if" | "guard" | "while" | "case")
            && matches!(previous, "let" | "var");
        let isSeparatedMember =
            previous == "." && source[self.previousEnd..token.span.start()].contains(['\r', '\n']);
        if previous == "." && !isSeparatedMember
            || self.earlier != "."
                && !startsConditionalBinding
                && matches!(
                    previous,
                    "func"
                        | "var"
                        | "let"
                        | "typealias"
                        | "struct"
                        | "class"
                        | "enum"
                        | "protocol"
                        | "for"
                )
            || matches!(scope, Some(members | enumeration))
                && (rule == DiagnosticRule::fallthrough
                    || previous == "{"
                    || self.earlier == "{" && self.endsValue)
            || scope == Some(&enumeration) && matches!(previous, "case" | ",")
            || scope == Some(&parameters) && matches!(previous, "(" | "," | "_")
        {
            return false;
        }
        let following = next
            .filter(|next| next.kind == TokenKind::symbol)
            .and_then(|next| next.span.text(source));
        if rule == DiagnosticRule::fallthrough {
            // A generic signature can end in a closing angle before the parameter list.
            let hasParameterName = matches!(
                scope,
                Some(arguments | interpolation | subscripts | parameters)
            ) && next.is_some_and(|next| next.kind == TokenKind::word);
            return !(self.isInCompilationCondition
                || hasParameterName
                || following == Some(":")
                    && (matches!(
                        scope,
                        Some(arguments | interpolation | subscripts | parameters)
                    ) || previous == "}")
                || previous == "," && following == Some("="));
        }
        if matches!(previous, "subscript" | "->" | "as") && self.earlier != "." {
            return false;
        }
        // Comments and whitespace between the keyword and bang change the expression.
        if following != Some("!")
            || next.is_none_or(|next| !isLeftBound(&source[token.span.end()..next.span.start()]))
        {
            return false;
        }
        if rule == DiagnosticRule::forceCast {
            return self.endsValue
                || self.hasCastOperand
                || previous == "!" && token.span.start() == self.previousEnd
                || isSeparatedMember
                || matches!(previous, "(" | "[")
                || matches!(
                    scope,
                    Some(arguments | interpolation | subscripts | collection)
                ) && matches!(previous, "," | ":");
        }
        true
    }

    // A contextual actor name can also finish an expression before a closure or label.
    fn canStartDeclaration(&self, source: &str, token: &Token) -> bool {
        let previous = self.previous;
        matches!(
            previous,
            "" | "{"
                | "}"
                | ";"
                | "public"
                | "private"
                | "internal"
                | "fileprivate"
                | "package"
                | "distributed"
                | "final"
                | "#else"
                | "#endif"
        ) || self.endsValue
            && previous != "await"
            && source[self.previousEnd..token.span.start()].contains(['\r', '\n'])
    }

    // Only a chain of member accesses can carry a value across a closing directive.
    fn advanceCondition(&mut self, spelling: &str) -> Result<bool, String> {
        let mut closesPostfix = false;
        if matches!(spelling, "#if" | "#elseif") {
            self.isInCompilationCondition = true;
        }
        if spelling == "#if" {
            if self.conditions.len() >= 1024 {
                return Err("Lint condition limit".into());
            }
            let extendsValue =
                self.endsValue || self.conditions.last() == Some(&Conditional::nested);
            self.conditions.push(if extendsValue {
                Conditional::afterValue
            } else {
                Conditional::statements
            });
        } else if spelling == "#endif" {
            closesPostfix = self.conditions.pop() == Some(Conditional::postfix);
            if let Some(parent @ Conditional::nested) = self.conditions.last_mut() {
                *parent = if closesPostfix {
                    Conditional::postfix
                } else {
                    Conditional::statements
                };
            }
        }
        Ok(closesPostfix)
    }

    // A subscript can follow nested generic arguments with no intervening space.
    // Track only the possible angle balance. The scanner can group several closes in one operator.
    fn closesTypeArguments(&mut self, spelling: &str) -> bool {
        // In an expression the fused tilde is an operator, even before a subscript.
        if CastType::opensArguments(spelling) && spelling != "<~" && self.endsValue {
            self.openAngles += 1;
        } else if matches!(
            spelling,
            ";" | "{" | "}" | "=" | "#if" | "#else" | "#elseif" | "#endif"
        ) {
            self.openAngles = 0;
        } else if self.openAngles > 0 && spelling.starts_with('>') {
            let Some(closes) = CastType::closingAngles(spelling) else {
                return false;
            };
            let paired = closes <= self.openAngles;
            self.openAngles = self.openAngles.saturating_sub(closes);
            return paired;
        }
        false
    }

    fn advance(
        &mut self,
        token: &Token,
        text: &'a str,
        next: Option<&Token>,
        source: &str,
    ) -> Result<(), String> {
        use self::Scope::*;
        // Conditional expressions can nest before their first opening brace.
        if self.headers.len() > ScopeLimit
            || self
                .headers
                .last()
                .and_then(|header| header.subjectType.as_ref())
                .is_some_and(SwitchSubject::SubjectType::exceedsNestingLimit)
        {
            return Err("Lint nesting limit".into());
        }
        let kind = token.kind;
        let previous = self.previous;
        // Literal contents cannot open a scope, end a declaration or name a member.
        let spelling = match kind {
            TokenKind::word | TokenKind::symbol => text,
            _ => "",
        };
        // A type header needs a name. Parameter and argument labels can use the same words.
        if kind == TokenKind::word
            && !matches!(
                self.scopes.last(),
                Some(arguments | interpolation | subscripts | parameters | collection)
            )
        {
            if previous == "do" && self.earlier != "." && spelling == "throws" {
                self.nextBody.get_or_insert(doBody);
            } else if matches!(spelling, "func" | "let" | "var" | "subscript" | "init") {
                self.nextBody = None;
            } else if !matches!(self.earlier, "." | "import") {
                match previous {
                    "enum" => self.nextBody = Some(enumeration),
                    "struct" | "protocol" | "class" | "extension" => self.nextBody = Some(members),
                    "actor"
                        if self.canNameActor
                            && isActorName(spelling)
                            && matches!(
                                next.and_then(|item| item.span.text(source)),
                                Some("{" | ":" | "<" | "where")
                            ) =>
                    {
                        self.nextBody = Some(members)
                    }
                    _ => (),
                }
            }
        }
        self.canNameActor = spelling == "actor" && self.canStartDeclaration(source, token);
        self.closedBlock = if spelling == "}" {
            self.scopes.last().copied()
        } else {
            None
        };
        let mut closesPostfix = false;
        if kind == TokenKind::symbol {
            closesPostfix = self.advanceCondition(spelling)?;
            let opened = match spelling {
                "(" if self.followsFunctionName
                    || self.earlier != "."
                        && matches!(previous, "init" | "subscript" | "let" | "var") =>
                {
                    Some(parameters)
                }
                "(" if previous.is_empty()
                    && source[..token.span.start()]
                        .trim_end_matches('#')
                        .ends_with('\\') =>
                {
                    Some(interpolation)
                }
                "(" => Some(arguments),
                "[" if previous == "."
                    || (self.endsValue || self.followsTypeArguments)
                        && !source[self.previousEnd..token.span.start()].contains(['\r', '\n']) =>
                {
                    Some(subscripts)
                }
                "[" => Some(collection),
                // A pending type owns this brace even when a label resembles a statement.
                "{" if self.nextBody.is_some() => self.nextBody.take(),
                "{" if previous == "repeat" && self.earlier != "." => Some(repeatBody),
                "{" if previous == "do" && self.earlier != "."
                    || self.currentHeader() == Some(Recovery::Resume::catchBody)
                        && (previous == "catch" || self.endsValue && !self.expectsOperand) =>
                {
                    Some(doBody)
                }
                "{" if (self.endsValue && !self.expectsOperand || previous == "else")
                    && self.currentHeader().is_some() =>
                {
                    Some(trailingBlock)
                }
                "{" => Some(block),
                ")" | "]" | "}" => {
                    self.closeScope(spelling);
                    None
                }
                _ => None,
            };
            if let Some(scope) = opened {
                if self.scopes.len() >= ScopeLimit {
                    return Err("Lint nesting limit".into());
                }
                self.scopes.push(scope);
            }
        }
        self.followsTypeArguments = kind == TokenKind::symbol && self.closesTypeArguments(spelling);
        // A left-attached postfix operator can finish the value before a cast.
        let isPostfix = self.isPostfix(token, spelling, next);
        // Recovery can attach a cast to an incomplete attempt or cast. Neither can end a statement.
        self.hasCastOperand = match (kind, spelling) {
            (TokenKind::word, "as") => self.endsValue,
            (TokenKind::symbol, "!" | "?") => {
                previous == "try" || previous == "as" && self.hasCastOperand
            }
            _ => false,
        };
        self.previousEnd = token.span.end();
        self.endsValue = match kind {
            TokenKind::word => {
                previous == "."
                    || !matches!(
                        spelling,
                        "case"
                            | "catch"
                            | "defer"
                            | "do"
                            | "else"
                            | "fallthrough"
                            | "guard"
                            | "if"
                            | "import"
                            | "in"
                            | "is"
                            | "let"
                            | "return"
                            | "switch"
                            | "throw"
                            | "try"
                            | "var"
                            | "where"
                            | "while"
                            | "as"
                    )
            }
            TokenKind::literal | TokenKind::patternDelimiter | TokenKind::stringDelimiter => true,
            TokenKind::symbol => closesPostfix || matches!(spelling, ")" | "]" | "}") || isPostfix,
            _ => false,
        };
        // The colon's role is known only before consuming its matching question.
        if spelling != ":" {
            self.expectsOperand = previous != "."
                && matches!(spelling, "return" | "throw" | "try" | "await" | "yield")
                || matches!(spelling, "(" | "[" | ",")
                || !self.endsValue && isOperator(kind, spelling);
        }
        self.followsFunctionName = previous == "func" && self.earlier != "." && spelling != ":";
        self.earlier = previous;
        self.previous = spelling;
        Ok(())
    }
}

// Swift accepts contextual and quoted names here. A reserved word starts another construct.
fn isActorName(spelling: &str) -> bool {
    !matches!(
        spelling,
        "Any"
            | "Self"
            | "_"
            | "as"
            | "associatedtype"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "continue"
            | "default"
            | "defer"
            | "deinit"
            | "do"
            | "else"
            | "enum"
            | "extension"
            | "fallthrough"
            | "false"
            | "fileprivate"
            | "for"
            | "func"
            | "guard"
            | "if"
            | "import"
            | "in"
            | "init"
            | "inout"
            | "internal"
            | "is"
            | "let"
            | "nil"
            | "operator"
            | "precedencegroup"
            | "private"
            | "protocol"
            | "public"
            | "repeat"
            | "rethrows"
            | "return"
            | "self"
            | "static"
            | "struct"
            | "subscript"
            | "super"
            | "switch"
            | "throw"
            | "throws"
            | "true"
            | "try"
            | "typealias"
            | "var"
            | "where"
            | "while"
    )
}

#[cfg(test)]
mod Tests {
    use super::isActorName;

    #[test]
    fn actorNamesDistinguishReservedWordsFromQuotedAndContextualNames() {
        for reserved in [
            "Any",
            "Self",
            "_",
            "as",
            "associatedtype",
            "break",
            "case",
            "catch",
            "class",
            "continue",
            "default",
            "defer",
            "deinit",
            "do",
            "else",
            "enum",
            "extension",
            "fallthrough",
            "false",
            "fileprivate",
            "for",
            "func",
            "guard",
            "if",
            "import",
            "in",
            "init",
            "inout",
            "internal",
            "is",
            "let",
            "nil",
            "operator",
            "precedencegroup",
            "private",
            "protocol",
            "public",
            "repeat",
            "rethrows",
            "return",
            "self",
            "static",
            "struct",
            "subscript",
            "super",
            "switch",
            "throw",
            "throws",
            "true",
            "try",
            "typealias",
            "var",
            "where",
            "while",
        ] {
            assert!(!isActorName(reserved), "{reserved}");
            assert!(isActorName(&format!("`{reserved}`")), "{reserved}");
        }
        for name in [
            "open", "await", "actor", "async", "get", "any", "package", "Return", "_name", "雪",
        ] {
            assert!(isActorName(name), "{name}");
        }
    }
}
