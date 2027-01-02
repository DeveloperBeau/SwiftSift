#[path = "ArgumentRecovery.rs"]
mod Arguments;
#[path = "Attribute.rs"]
mod Attributes;
#[path = "Calls.rs"]
mod Calls;
#[path = "CastType.rs"]
mod CastType;
#[path = "ClosureParameters.rs"]
mod Closures;
#[path = "KeywordRecovery.rs"]
mod Recovery;
#[path = "CallRoles.rs"]
mod Roles;
#[path = "SwitchSubject.rs"]
mod SwitchSubject;
#[path = "TypeArguments.rs"]
mod Types;

use crate::Rules;
use Entities::{Analysis, DiagnosticRule, Finding, Span, Token, TokenKind};

const ScopeLimit: usize = 1024;

fn isColon(token: Option<&Token>, source: &str) -> bool {
    token.is_some_and(|item| item.kind == TokenKind::symbol && item.span.text(source) == Some(":"))
}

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
    /// Reports a selected lint check in source order without proposing edits.
    pub fn diagnosticAnalysis(
        &self,
        source: &str,
        tokens: &[Token],
        rule: DiagnosticRule,
    ) -> Result<Analysis, String> {
        use Entities::DiagnosticRule::*;
        crate::selectedContent(source, tokens, true)?;
        let (keyword, message) = match rule {
            forceCast => ("as", "Force casts should be avoided"),
            forceTry => ("try", "Force tries should be avoided"),
            fallthrough => ("fallthrough", "Fallthrough should be avoided"),
            _ => return Calls::analyze(source, tokens, rule),
        };
        let mut reports = Reports::new(rule, message);
        visit(source, tokens, |context, _, token, text, next, skipped| {
            if !skipped
                && token.kind == TokenKind::word
                && text == keyword
                && context.matches(rule, token, next, source)
            {
                reports.record(token.span)?;
            }
            Ok(())
        })?;
        Ok(reports.analysis())
    }
}

fn significant<'a>(
    tokens: &'a [Token],
    source: &'a str,
) -> impl Iterator<Item = &'a Token> + Clone {
    tokens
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
}

// The lexer keeps the two colons separate. In a module selector they belong
// to the following name. Keep the whole range for diagnostics and the last
// component for call matching. Every lookahead sees the same combined token.
fn references<'a>(
    tokens: &'a [Token],
    source: &'a str,
) -> impl Iterator<Item = (Token, &'a str)> + Clone {
    let mut code = significant(tokens, source).peekable();
    std::iter::from_fn(move || {
        let mut token = *code.next()?;
        let mut name = token.span.text(source).expect("validated token");
        if token.kind == TokenKind::word && isColon(code.peek().copied(), source) {
            let mut candidate = code.clone();
            let first = candidate.next().expect("first colon");
            if let Some(second) = candidate.next()
                && first.span.end() == second.span.start()
                && isColon(Some(second), source)
                && let Some(selected) = candidate.peek().copied()
                && selected.kind == TokenKind::word
            {
                // A missing selection leaves the name on the next line for recovery.
                let endsLine =
                    source[second.span.end()..selected.span.start()].contains(['\r', '\n']);
                let end = if endsLine { second } else { selected };
                token.span = Span::new(source, token.span.start(), end.span.end())
                    .expect("validated selector");
                name = if endsLine {
                    token.span.text(source).expect("validated prefix")
                } else {
                    candidate.next();
                    selected.span.text(source).expect("validated name")
                };
                code = candidate;
            }
        }
        Some((token, name))
    })
}

// Each selected check sees the same lexical scope, recovery and conditional compilation limits.
fn visit(
    source: &str,
    tokens: &[Token],
    mut inspect: impl FnMut(
        &Context<'_>,
        &Roles::Locations,
        &Token,
        &str,
        Option<&Token>,
        bool,
    ) -> Result<(), String>,
) -> Result<(), String> {
    let mut context = Context::default();
    let mut locations = Roles::Locations::default();
    let mut closures = Closures::ClosureParameters::default();
    let mut code = references(tokens, source).peekable();
    while let Some((ref token, name)) = code.next() {
        let text = token.span.text(source).expect("validated token");
        let next = code.peek().map(|&(item, _)| item);
        let next = next.as_ref();
        context.prepare(source, token, &locations);
        context.referenceName = name;
        let following = code.clone().map(|(item, _)| item);
        let skipped = context.skipsKeyword(token, text, next, source, following.clone());
        let startsStatement = locations.advance(&context, token, text, next, source);
        // A shorthand conditional binding can finish with an annotation
        // and no initializer. Its type cannot take a trailing closure.
        if token.kind == TokenKind::symbol
            && text == "{"
            && let Some(header) = context.headers.last_mut()
            && header.depth == context.scopes.len()
            && matches!(
                header.kind,
                Recovery::Resume::ifBody | Recovery::Resume::body
            )
        {
            header.hasBody |= locations.finishBinding();
        }
        inspect(&context, &locations, token, text, next, skipped)?;
        let canNameDeclaration = matches!(text, "actor" | "macro")
            && !locations.isTypeName()
            && !matches!(context.cast, CastType::Tail::complete)
            && context.canStartDeclaration(startsStatement);
        let opensParameters = token.kind == TokenKind::symbol
            && text == "("
            && (locations.opensParameters(&context)
                || !context.startsAttributeArguments(token, text)
                    && closures.contains(&context, token, following, source));
        context.advance(
            token,
            text,
            next,
            source,
            canNameDeclaration,
            opensParameters,
        )?;
    }
    Ok(())
}

struct Reports {
    rule: DiagnosticRule,
    message: &'static str,
    findings: Vec<Finding>,
}

impl Reports {
    fn new(rule: DiagnosticRule, message: &'static str) -> Self {
        Self {
            rule,
            message,
            findings: Vec::new(),
        }
    }

    fn record(&mut self, span: Span) -> Result<(), String> {
        if self.findings.len() >= crate::ReportLimit {
            return Err("Too many lint findings".into());
        }
        self.findings.push(Finding {
            ruleID: self.rule.identifier().into(),
            message: self.message.into(),
            span,
        });
        Ok(())
    }

    fn analysis(self) -> Analysis {
        Analysis {
            findings: self.findings,
            edits: Vec::new(),
        }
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

// The spelling and spacing before the current token.
#[derive(Clone, Copy)]
struct Prefix<'a> {
    previous: &'a str,
    earlier: &'a str,
    end: usize,
}

impl Prefix<'_> {
    // A qualified member with the same name keeps its ordinary argument list.
    fn opensIsolation(self, next: Option<&Token>, source: &str) -> bool {
        self.previous == "nonisolated"
            && self.earlier != "."
            && next.is_some_and(|item| item.span.text(source) == Some("nonsending"))
    }
}

// Accessor recognition uses simple attributes. A qualified or generic
// attribute can instead introduce the parameters of a trailing closure.
#[derive(Clone, Copy)]
enum BlockPrefix {
    first,
    attribute,
    name,
    afterArguments,
    inactive,
}

impl BlockPrefix {
    fn startsBody(&mut self, kind: TokenKind, text: &str) -> Option<bool> {
        use self::BlockPrefix::*;
        use Entities::TokenKind::*;
        *self = match (*self, kind, text) {
            (inactive, _, _) => return None,
            (first, word, "case") => return Some(true),
            (attribute, word, _) if !text.contains("::") => name,
            (attribute, _, _) => return self.closure(),
            (name, symbol, "(") => afterArguments,
            (_, symbol, "@") => attribute,
            (_, word, "didSet" | "willSet" | "init") => return Some(true),
            _ => return self.closure(),
        };
        None
    }

    fn closure(&mut self) -> Option<bool> {
        *self = Self::inactive;
        Some(false)
    }
}

// Each pending case or body belongs to a single nesting depth.
struct Header {
    depth: usize,
    kind: Recovery::Resume,
    producesValue: bool,
    hasBody: bool,
    openingEnd: usize,
    blockPrefix: BlockPrefix,
    continuesSubject: bool,
    subjectType: Option<Types::TypeArguments>,
    isAvailability: bool,
    patternEnd: usize,
    outerQuestions: usize,
}

#[derive(Default)]
struct Context<'a> {
    referenceName: &'a str,
    isLabel: bool,
    previous: &'a str,
    earlier: &'a str,
    scopes: Vec<Scope>,
    conditions: Vec<Conditional>,
    lastDirectiveEnd: usize,
    attribute: Attributes::Attribute,
    followsAttribute: bool,
    isCaseColon: bool,
    canNameDeclaration: bool,
    followsFunctionName: bool,
    nextBody: Option<Scope>,
    isInCompilationCondition: bool,
    startsStatementBranch: bool,
    endsValue: bool,
    hasInfixBang: bool,
    canSpecialize: bool,
    hasMemberBase: bool,
    endsType: bool,
    isPackElement: bool,
    hasCastOperand: bool,
    expectsOperand: bool,
    isStatementCast: bool,
    openAngles: usize,
    clause: Types::ArgumentClause,
    followsTypeArguments: bool,
    previousEnd: usize,
    recovery: Option<(usize, Recovery::Resume)>,
    headers: Vec<Header>,
    cast: CastType::Tail,
    outerCasts: Vec<CastType::OuterCast>,
    arguments: Arguments::ArgumentRecovery,
    closedBlock: Option<Scope>,
}

impl<'a> Context<'a> {
    fn prefix(&self) -> Prefix<'a> {
        Prefix {
            previous: self.previous,
            earlier: self.earlier,
            end: self.previousEnd,
        }
    }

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

    fn startsAttributeArguments(&self, token: &Token, spelling: &str) -> bool {
        token.kind == TokenKind::symbol
            && spelling == "("
            && self.followsAttribute
            && !(self.earlier == "@" && self.previous == "Sendable")
            && self.previousEnd == token.span.start()
    }

    // A conditional compilation expression ends at the first line break outside its tokens.
    fn prepare(&mut self, source: &str, token: &Token, locations: &Roles::Locations) {
        self.resumeOuterCast(token, source);
        self.followsAttribute = matches!(self.attribute, Attributes::Attribute::component);
        self.attribute
            .advance(token, token.span.text(source).expect("validated token"));
        self.startsStatementBranch = false;
        if self.isInCompilationCondition
            && source[self.previousEnd..token.span.start()].contains(['\r', '\n'])
        {
            if let Some(state @ Conditional::afterValue) = self.conditions.last_mut() {
                *state = match (token.kind, token.span.text(source)) {
                    _ if locations.endsDeclaration(self.scopes.len()) => Conditional::statements,
                    (TokenKind::symbol, Some(".")) => Conditional::postfix,
                    (TokenKind::symbol, Some("#if")) => Conditional::nested,
                    _ => Conditional::statements,
                };
            }
            self.startsStatementBranch = self.conditions.last() == Some(&Conditional::statements);
            self.isInCompilationCondition = false;
            self.endsValue = false;
            self.hasCastOperand = false;
            self.expectsOperand = false;
            self.isStatementCast = false;
            self.followsFunctionName = false;
            self.canNameDeclaration = false;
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
            || (scope == Some(&enumeration) && matches!(previous, "case" | ",")
                || scope == Some(&parameters) && matches!(previous, "(" | "," | "_"))
                && !self.isInCondition()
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

    // A key path starts with a backslash. The scanner retains it as an unknown token.
    fn followsBackslash(&self, source: &str) -> bool {
        self.previous.is_empty() && source[..self.previousEnd].ends_with('\\')
    }

    // A contextual prefix requires an operand. A member or type with the
    // same spelling can end the expression before the next line.
    fn introducesOperand(&self, token: &Token, spelling: &str, source: &str) -> bool {
        if self.earlier == "." || self.endsType {
            return false;
        }
        if matches!(self.previous, "repeat" | "await") {
            return true;
        }
        let detached = self.previousEnd != token.span.start();
        let canPrefix = self.previous == "unsafe" && spelling == "."
            || matches!(
                self.previous,
                "consume" | "copy" | "borrow" | "unsafe" | "each"
            ) && isPrefixOperator(token, spelling, source);
        detached
            && canPrefix
            && !source[self.previousEnd..token.span.start()].contains(['\r', '\n'])
    }

    // Attribute names and modifiers can immediately precede a declaration.
    // A contextual prefix or ternary colon can instead require a value.
    fn canStartDeclaration(&self, startsStatement: bool) -> bool {
        let previous = self.previous;
        self.followsAttribute
            || previous == ")"
            || previous == ":" && self.isCaseColon
            || previous == "in" && self.currentHeader() != Some(Recovery::Resume::body)
            || matches!(
                previous,
                "" | "{" | "}" | ";" | "return" | "fallthrough" | "#else" | "#endif"
            )
            || startsStatement
            || matches!(
                previous,
                "open"
                    | "public"
                    | "internal"
                    | "fileprivate"
                    | "package"
                    | "private"
                    | "lazy"
                    | "final"
                    | "static"
                    | "class"
                    | "dynamic"
                    | "override"
                    | "required"
                    | "optional"
                    | "indirect"
                    | "borrowing"
                    | "isolated"
                    | "nonisolated"
                    | "mutating"
                    | "nonmutating"
                    | "convenience"
                    | "distributed"
                    | "weak"
                    | "unowned"
                    | "prefix"
                    | "infix"
                    | "postfix"
                    | "async"
                    | "consuming"
                    | "__consuming"
                    | "_const"
            )
    }

    // The first branch confirms a member chain. Until then keep the value
    // that precedes the directive, including its condition and ternary role.
    fn isPostfixDirective(&self, spelling: &str) -> bool {
        match spelling {
            "#if" => self.endsValue || self.conditions.last() == Some(&Conditional::nested),
            "#elseif" | "#else" | "#endif" => self.conditions.last() == Some(&Conditional::postfix),
            _ => false,
        }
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
            let extendsValue = self.isPostfixDirective(spelling);
            // A nested block at the start of an alternate inherits a confirmed
            // member chain, even if its first branch is empty. After #elseif
            // the condition has already cleared the previous token.
            let inheritsBase = self.conditions.last() == Some(&Conditional::postfix)
                && (self.previous == "#else" || self.previous.is_empty() && !self.endsValue);
            self.conditions.push(if inheritsBase {
                Conditional::postfix
            } else if extendsValue {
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
        canNameDeclaration: bool,
        opensParameters: bool,
    ) -> Result<(), String> {
        use self::Scope::*;
        // Conditional expressions can nest before their first opening brace.
        if self.headers.len() > ScopeLimit
            || self
                .headers
                .last()
                .and_then(|header| header.subjectType.as_ref())
                .is_some_and(Types::TypeArguments::exceedsNestingLimit)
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
            } else if matches!(spelling, "func" | "let" | "var" | "subscript" | "init")
                // Integer generic parameters belong to the pending declaration.
                && !(spelling == "let" && self.openAngles > 0)
            {
                self.nextBody = None;
            } else if !matches!(self.earlier, "." | "import") {
                match previous {
                    "enum" => self.nextBody = Some(enumeration),
                    "struct" | "protocol" | "class" | "extension" => self.nextBody = Some(members),
                    "actor"
                        if self.canNameDeclaration
                            && isOrdinaryName(spelling)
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
        let namesMacro = previous == "macro"
            && self.canNameDeclaration
            && kind == TokenKind::word
            && next.is_some_and(|item| matches!(item.span.text(source), Some("(" | "<")));
        self.canNameDeclaration = canNameDeclaration;
        self.closedBlock = if spelling == "}" {
            self.scopes.last().copied()
        } else {
            None
        };
        let mut closesPostfix = false;
        if kind == TokenKind::symbol {
            closesPostfix = self.advanceCondition(spelling)?;
            if spelling == "#if" {
                self.lastDirectiveEnd = token.span.end();
            }
            let opened = match spelling {
                "(" if opensParameters => Some(parameters),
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
                        && !self.introducesOperand(token, spelling, source)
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
                // An operand closure cannot decide the role of the next
                // block in the condition. Only inspect a possible body.
                if matches!(scope, trailingBlock | doBody)
                    && let Some(header) = self.headers.last_mut()
                    && header.depth == self.scopes.len()
                {
                    header.openingEnd = token.span.end();
                    header.blockPrefix = BlockPrefix::first;
                    header.hasBody |= next.is_some_and(|item| {
                        source[header.openingEnd..item.span.start()].contains(['\r', '\n'])
                    });
                }
                self.scopes.push(scope);
            }
        }
        // Swift permits type arguments after a member with a base. The first
        // component of a key path can also specialize without an explicit root.
        if spelling == "." {
            self.hasMemberBase = self.followsTypeArguments
                || self.endsValue && !self.introducesOperand(token, spelling, source)
                || self.followsBackslash(source);
        }
        self.followsTypeArguments = kind == TokenKind::symbol && self.closesTypeArguments(spelling);
        // A left-attached postfix operator can finish the value before a cast.
        let isPostfix = self.isPostfix(token, spelling, next);
        self.hasInfixBang = spelling == "!"
            && (self.endsValue || self.endsType)
            && self.previousEnd < token.span.start()
            && !isPrefixOperator(token, spelling, source);
        // Recovery can attach a cast to an incomplete attempt or cast. Neither can end a statement.
        self.hasCastOperand = match (kind, spelling) {
            (TokenKind::word, "as") => self.endsValue,
            (TokenKind::symbol, "!" | "?") => {
                previous == "try" || previous == "as" && self.hasCastOperand
            }
            _ => false,
        };
        self.endsType = matches!(self.cast, CastType::Tail::complete)
            || kind == TokenKind::word && self.followsBackslash(source);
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
                            | "operator"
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
        self.followsFunctionName =
            namesMacro || previous == "func" && self.earlier != "." && spelling != ":";
        self.earlier = previous;
        self.previous = spelling;
        // A literal or the metatype at the end of a cast cannot take a type argument list.
        self.canSpecialize = kind == TokenKind::word
            && (previous != "." || self.hasMemberBase)
            && (previous == "."
                || !matches!(spelling, "false" | "true" | "nil" | "super" | "_" | "Any"))
            && !(matches!(self.cast, CastType::Tail::complete)
                && CastType::startsTypeComparison(spelling, previous));
        Ok(())
    }
}

// Swift accepts contextual and quoted names here. A reserved word starts another construct.
fn isOrdinaryName(spelling: &str) -> bool {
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
    use super::{Conditional, Context, isOrdinaryName};

    #[test]
    fn onlyAConfirmedAlternateCanInheritAPostfixBase() {
        use self::Conditional::*;
        for (parent, previous, endsValue, expected) in [
            (postfix, "#else", false, postfix),
            (postfix, "", false, postfix),
            (postfix, "", true, afterValue),
            (postfix, "{", false, statements),
            (postfix, "a", true, afterValue),
            (statements, "#else", false, statements),
            (statements, "", false, statements),
            (nested, "", false, afterValue),
            (postfix, "#else", false, postfix),
        ] {
            let mut context = Context {
                conditions: vec![parent],
                previous,
                endsValue,
                ..Context::default()
            };
            assert_eq!(context.advanceCondition("#if"), Ok(false));
            assert!(
                context.conditions == [parent, expected],
                "{previous:?} {endsValue}"
            );
        }
    }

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
            assert!(!isOrdinaryName(reserved), "{reserved}");
            assert!(isOrdinaryName(&format!("`{reserved}`")), "{reserved}");
        }
        for name in [
            "open", "await", "actor", "async", "get", "any", "package", "Return", "_name", "雪",
        ] {
            assert!(isOrdinaryName(name), "{name}");
        }
    }
}
