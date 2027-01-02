use super::{CastType::Tail, Context, Header, Scope};
use Entities::{Token, TokenKind};

/// The point where Swift can resume a statement after an unexpected attached slash.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Resume {
    statement,
    body,
    ifBody,
    catchBody,
    caseBody,
    switchBody,
    enclosingEnd,
}

impl Resume {
    fn afterHeader(spelling: &str) -> Option<Self> {
        match spelling {
            "for" | "while" | "guard" => Some(Self::body),
            "if" => Some(Self::ifBody),
            "catch" => Some(Self::catchBody),
            "switch" => Some(Self::switchBody),
            "case" => Some(Self::caseBody),
            _ => None,
        }
    }

    // A transfer can start a statement at this depth. A switch still needs its subject.
    pub(super) fn resumes(&mut self, spelling: &str, gap: &str, continues: bool) -> bool {
        use self::Resume::*;
        let onNewLine = gap.contains(['\r', '\n']);
        let statementHead = matches!(
            spelling,
            "break"
                | "continue"
                | "defer"
                | "do"
                | "fallthrough"
                | "for"
                | "guard"
                | "if"
                | "repeat"
                | "return"
                | "switch"
                | "throw"
                | "while"
                | "class"
                | "enum"
                | "extension"
                | "func"
                | "import"
                | "let"
                | "protocol"
                | "struct"
                | "typealias"
                | "var"
        );
        match self {
            enclosingEnd => false,
            caseBody if spelling == ":" && onNewLine => {
                *self = statement;
                false
            }
            switchBody if statementHead || matches!(spelling, "case" | "default") => {
                *self = enclosingEnd;
                false
            }
            switchBody => spelling == "{",
            _ => {
                statementHead
                    || matches!(spelling, ";" | "#if")
                    || matches!(self, body | ifBody | catchBody) && spelling == "{"
                    || *self == caseBody && spelling == ":"
                    || !continues && spelling != "," && onNewLine
            }
        }
    }
}

fn endsBranch(spelling: &str) -> bool {
    matches!(spelling, "#else" | "#elseif" | "#endif")
}

impl Scope {
    pub(super) fn closesWith(self, spelling: &str) -> bool {
        use super::Scope::*;
        match spelling {
            ")" => matches!(self, arguments | interpolation | parameters),
            "]" => matches!(self, collection | subscripts),
            "}" => matches!(
                self,
                block | repeatBody | doBody | trailingBlock | members | enumeration
            ),
            _ => false,
        }
    }
}

impl Context<'_> {
    fn closesScope(&self, spelling: &str) -> bool {
        self.scopes
            .last()
            .is_some_and(|scope| scope.closesWith(spelling))
    }

    pub(super) fn closeScope(&mut self, spelling: &str) {
        if self.closesScope(spelling) {
            self.scopes.pop();
        } else if self.recovery.is_none() {
            // Stop at the enclosing block so a later statement keeps its scope.
            while matches!(
                self.scopes.last(),
                Some(
                    Scope::arguments
                        | Scope::interpolation
                        | Scope::parameters
                        | Scope::collection
                        | Scope::subscripts
                )
            ) {
                self.scopes.pop();
            }
            self.recovery = Some((self.scopes.len(), Resume::statement));
        }
        self.arguments.leaveScope(self.scopes.len());
        while self
            .headers
            .last()
            .is_some_and(|header| header.depth > self.scopes.len())
        {
            self.headers.pop();
        }
    }

    fn resumeCode(&mut self, keepsHeader: bool) {
        self.recovery = None;
        self.cast = Default::default();
        if !keepsHeader && self.currentHeader().is_some() {
            self.headers.pop();
        }
        self.previous = "";
        self.earlier = "";
        self.endsValue = false;
        self.canSpecialize = false;
        self.endsType = false;
        self.hasCastOperand = false;
        self.expectsOperand = false;
        self.isStatementCast = false;
        self.followsFunctionName = false;
        self.nextBody = None;
        self.openAngles = 0;
        self.followsTypeArguments = false;
        self.canNameDeclaration = false;
    }

    pub(super) fn currentHeader(&self) -> Option<Resume> {
        self.headers
            .last()
            .filter(|header| header.depth == self.scopes.len())
            .map(|header| header.kind)
    }

    // Conditions share a depth with their enclosing arguments or declarations.
    pub(super) fn isInCondition(&self) -> bool {
        matches!(self.currentHeader(), Some(Resume::ifBody | Resume::body))
    }

    fn outerQuestions(&self) -> usize {
        self.headers
            .last()
            .filter(|entry| entry.depth == self.scopes.len())
            .map_or(0, |entry| entry.outerQuestions)
    }

    // A question in the enclosing expression belongs to its own colon.
    pub(super) fn hasSubjectQuestion(&self) -> bool {
        self.arguments.questionCount(self.scopes.len()) > self.outerQuestions()
    }

    // A left-separated operator attached to its operand starts a prefix expression.
    // Assignment, ternary punctuation and member access have their own syntax.
    pub(super) fn continuesExpression(&self, token: &Token, spelling: &str, source: &str) -> bool {
        let attached = self.previousEnd == token.span.start();
        self.clause.contains(token)
            || self.isPostfixDirective(spelling)
            || matches!(spelling, "," | "." | "as" | "is" | "where")
            || matches!(spelling, "(" | "[")
                && (attached
                    || self.previous == "}"
                        && !source[self.previousEnd..token.span.start()].contains(['\r', '\n']))
            || super::isOperator(token.kind, spelling)
                && (attached || !super::isPrefixOperator(token, spelling, source))
    }

    pub(super) fn isTrailingLabelColon(
        &self,
        spelling: &str,
        next: Option<&Token>,
        source: &str,
    ) -> bool {
        spelling == ":"
            && self.previous != "default"
            && self.earlier == "}"
            && next.is_some_and(|item| {
                item.kind == TokenKind::symbol && item.span.text(source) == Some("{")
            })
    }

    // A nested condition must not replace its enclosing condition or survive its own scope.
    fn recordHeader(&mut self, token: &Token, spelling: &str, next: Option<&Token>, source: &str) {
        // A leading case or accessor fixes the block's role. Only its
        // direct tokens can end an attribute prefix.
        if let Some(header) = self.headers.last_mut()
            && header.depth + 1 == self.scopes.len()
            && !header.hasBody
            && header.blockPrefix.startsBody(token.kind, spelling) == Some(true)
        {
            header.hasBody = true;
        }
        let mut current = self.currentHeader();
        // A trailing closure label neither starts the next case nor ends
        // a pending ternary. The next brace still belongs to the expression.
        if self.isTrailingLabelColon(spelling, next, source)
            || self.previous == "}"
                && token.kind == TokenKind::word
                && super::isColon(next, source)
                && !matches!(spelling, "case" | "default")
                && !self.isBodyAt(self.scopes.len())
        {
            return;
        }
        // Recording the colon consumes its question, so decide its role before that step.
        // A binding annotation or another condition must leave a question
        // outside this header available to its own colon.
        let outerQuestions = self.outerQuestions();
        let isTernaryColon = spelling == ":" && self.hasSubjectQuestion();
        if spelling == ":" {
            self.isCaseColon = !isTernaryColon
                && (current == Some(Resume::caseBody)
                    || self.previous == "default" && self.earlier != ".");
            self.expectsOperand = isTernaryColon
                || matches!(
                    self.scopes.last(),
                    Some(
                        Scope::arguments
                            | Scope::subscripts
                            | Scope::collection
                            | Scope::interpolation
                    )
                );
        }
        let continues = isTernaryColon || self.continuesExpression(token, spelling, source);
        let onNewLine = source[self.previousEnd..token.span.start()].contains(['\r', '\n']);
        // A contextual prefix needs an operand. A member with the same name is a value.
        let needsOperand = self.earlier != "."
            && (matches!(self.previous, "for" | "await" | "repeat")
                || !onNewLine
                    && matches!(
                        self.previous,
                        "unsafe" | "consume" | "copy" | "borrow" | "each"
                    ));
        let startsItem = self.endsValue
            && !needsOperand
            && token.span.start() > self.previousEnd
            && (onNewLine || super::isOperator(token.kind, spelling))
            && spelling != ":"
            && !continues;
        let separatesStatements = self.startsStatementBranch
            || endsBranch(spelling) && !self.isPostfixDirective(spelling);
        if current.is_some()
            && (separatesStatements
                || startsItem && matches!(spelling, "case" | "let" | "var" | "(" | "["))
        {
            // A detached group cannot supply the missing switch body.
            if current == Some(Resume::switchBody)
                && self.previous != "}"
                && matches!(spelling, "(" | "[")
            {
                self.recovery = Some((self.scopes.len(), Resume::switchBody));
            }
            self.headers.pop();
            current = None;
        }
        // Classify a new binding only after the previous body has ended.
        if self.previous == "}"
            && current.is_some()
            && spelling != "else"
            && (self.headers.last().is_some_and(|header| header.hasBody)
                || !continues && spelling != "{")
        {
            self.headers.pop();
            current = None;
        }
        let isBinding =
            current.is_none() && self.previous != "." && matches!(spelling, "let" | "var");
        let isQuestion = spelling == "?"
            && (self.endsValue || self.endsType || self.followsTypeArguments)
            && token.span.start() > self.previousEnd;
        self.arguments.record(
            self.scopes.len(),
            spelling,
            startsItem || separatesStatements,
            isBinding,
            isQuestion,
            outerQuestions,
        );
        if self
            .headers
            .last()
            .is_some_and(|header| header.kind != Resume::caseBody)
        {
            self.recordSubject(token, spelling, next, source, isQuestion);
        }
        // A closure in a condition can end before the condition does. Wait for the
        // token after its matching brace to distinguish a continuation from a new statement.
        if spelling == "{"
            && (Resume::afterHeader(self.previous).is_none()
                || matches!(self.previous, "catch" | "guard"))
            && current.is_some()
        {
            // A closure used as an operand can take a trailing closure.
            // An else, a bare catch or a trailing closure already fixes
            // which block owns the next brace.
            if let Some(header) = self.headers.last_mut() {
                header.hasBody |= matches!(self.previous, "else" | "catch")
                    || self.previous == "}" && self.closedBlock != Some(Scope::block);
                header.continuesSubject = false;
            }
            return;
        }
        if matches!(spelling, "{" | "}" | ";")
            || spelling == ":" && !isTernaryColon && current == Some(Resume::caseBody)
        {
            if current.is_some() {
                self.headers.pop();
            }
            return;
        }
        let Some(header) = Resume::afterHeader(spelling) else {
            return;
        };
        if self.previous == "."
            || spelling == "catch" && self.closedBlock != Some(Scope::doBody)
            || spelling == "while" && self.closedBlock == Some(Scope::repeatBody)
            || self.isLabel
            || header == Resume::caseBody
                && matches!(
                    self.scopes.last(),
                    Some(Scope::enumeration | Scope::members)
                )
            || super::isColon(next, source)
            || header == Resume::caseBody && matches!(current, Some(Resume::body | Resume::ifBody))
        {
            return;
        }
        // A returned or assigned conditional can itself be a cast or infix operand.
        let producesValue = matches!(header, Resume::ifBody | Resume::switchBody)
            && (self.previous == "else"
                && current == Some(Resume::ifBody)
                && self.headers.last().is_some_and(|item| item.producesValue)
                || needsOperand
                || matches!(
                    self.previous,
                    "if" | "switch" | "guard" | "while" | "where" | "case"
                ) && self.earlier != "."
                // A closure signature ends at in. A loop still expects its sequence.
                || self.previous == "in" && current == Some(Resume::body) && self.earlier != "."
                || self.expectsOperand && (self.previous != "yield" || !onNewLine));
        // A nested expression borrows the same depth until its own body ends.
        if current.is_some() && (!producesValue || self.previous == "else") {
            self.headers.pop();
        }
        self.headers.push(Header {
            depth: self.scopes.len(),
            kind: header,
            producesValue,
            hasBody: false,
            openingEnd: 0,
            blockPrefix: super::BlockPrefix::inactive,
            continuesSubject: false,
            subjectType: None,
            isAvailability: false,
            patternEnd: 0,
            outerQuestions: self.arguments.questionCount(self.scopes.len()),
        });
    }

    // The call visitor reads the decision before the closing brace leaves
    // its scope. Skip only the inner headers that the brace will retire.
    // A nested directive can confirm the body without visiting each ancestor.
    pub(super) fn isBodyAt(&self, depth: usize) -> bool {
        self.headers
            .iter()
            .rev()
            .find(|header| header.depth <= depth)
            .is_some_and(|header| {
                header.depth == depth
                    && (header.hasBody
                        || header.openingEnd != 0 && self.lastDirectiveEnd > header.openingEnd)
            })
    }

    // A block after a value can already be the body. Swift keeps a following
    // comma or where clause across a line break. A closure literal has its own role.
    fn finishHeader(
        &mut self,
        token: &Token,
        spelling: &str,
        next: Option<&Token>,
        source: &str,
        following: impl Iterator<Item = Token>,
    ) {
        use self::Resume::*;
        if !matches!(self.closedBlock, Some(Scope::trailingBlock | Scope::doBody))
            || self.recovery.is_some()
        {
            return;
        }
        let current = self.currentHeader();
        let onNewLine = source[self.previousEnd..token.span.start()].contains(['\r', '\n']);
        let continues = self.continuesExpression(token, spelling, source);
        let hasBody = self.isBodyAt(self.scopes.len());
        if hasBody && let Some(header) = self.headers.last_mut() {
            header.hasBody = true;
        }
        // A comma or where clause can follow the block on the next line.
        // A colon on its own line belongs to the surrounding expression.
        if current == Some(switchBody) && !hasBody {
            let separates = self.separatesSubject(spelling) && (!onNewLine || spelling != ":");
            if (separates || !onNewLine && continues) && !self.hasSwitchBoundary(following, source)
            {
                self.headers.pop();
                if spelling == "where" {
                    self.recovery = Some((self.scopes.len(), statement));
                }
                return;
            }
            if separates {
                self.beginSwitchRecovery(spelling);
                return;
            }
        }
        // A postfix operator after a completed conditional does not consume
        // the next operand. It starts unexpected code even in an initializer.
        let isPostfix = super::isOperator(token.kind, spelling)
            && !matches!(spelling, "?" | "!")
            && self.isPostfix(token, spelling, next);
        if let Some(header) = self.headers.last().filter(|_| current.is_some())
            && header.producesValue
            && spelling != "else"
            && !isPostfix
            && (header.hasBody
                || (spelling == ":" || onNewLine && continues)
                    && header.outerQuestions > 0
                    && !self.hasSubjectQuestion())
        {
            // A brace immediately after a completed initializer can open an
            // accessor block. A brace on the next line starts another statement.
            if spelling == "{"
                && !onNewLine
                && self.arguments.isBinding(header.depth)
                && self
                    .headers
                    .iter()
                    .rev()
                    .nth(1)
                    .is_none_or(|outer| outer.depth != header.depth)
            {
                self.nextBody = Some(Scope::trailingBlock);
            }
            self.headers.pop();
            if self.currentHeader() == Some(switchBody)
                && let Some(outer) = self.headers.last_mut()
            {
                outer.continuesSubject = true;
            }
            return;
        }
        if !onNewLine && !hasBody && (current.is_some() || self.closedBlock != Some(Scope::doBody))
        {
            // On the same line an operator can extend the switch subject past a
            // trailing closure. The parser still expects a switch body afterwards.
            if current == Some(switchBody)
                && continues
                && let Some(entry) = self.headers.last_mut()
            {
                if isPostfix
                    && !next.is_some_and(|item| {
                        item.span.text(source) == Some("{")
                            || matches!(item.span.text(source), Some("(" | "[" | "."))
                                && !source[token.span.end()..item.span.start()]
                                    .contains(['\r', '\n'])
                    })
                {
                    self.recovery = Some((self.scopes.len(), switchBody));
                } else {
                    entry.continuesSubject = true;
                }
            }
            return;
        }
        let header = current.unwrap_or(body);
        if header == caseBody || matches!(spelling, "," | "where") {
            return;
        }
        let depth = self.scopes.len();
        if self.arguments.hasQuestion(depth) && !isPostfix {
            if spelling == ":" {
                self.arguments.discardQuestions(depth);
                if header == switchBody {
                    self.recovery = Some((depth, switchBody));
                }
            }
            return;
        }
        // Other new statements retire their header in recordHeader.
        if !continues || matches!(spelling, "(" | "[") {
            return;
        }
        if current.is_some()
            && self.headers.pop().is_some_and(|item| item.producesValue)
            && !isPostfix
        {
            return;
        }
        // A leading period can begin a fresh expression. A detached binary
        // operator and its operands are unexpected until the next statement.
        if spelling == "as" && matches!(header, ifBody | switchBody) {
            self.isStatementCast = true;
        } else if spelling != "." {
            // Recovery for a conditional value within a loop or condition
            // resumes at the body of that enclosing statement.
            self.recovery = Some((depth, self.currentHeader().unwrap_or(statement)));
        }
    }

    // Only a name can take type arguments. A metatype, a group and a type
    // with a suffix already finish the type at the left of a comparison.
    fn endsStatementCast(&self, token: &Token, spelling: &str, source: &str) -> bool {
        if matches!(spelling, "as" | "is") {
            return true;
        }
        if !super::isOperator(token.kind, spelling)
            || super::isPrefixOperator(token, spelling, source)
        {
            return false;
        }
        match spelling {
            "&" => false,
            "!" | "?" => self.previousEnd != token.span.start(),
            opener if super::CastType::opensArguments(opener) => self.startsTypeComparison(),
            _ => true,
        }
    }

    // Continue checking scope and directive limits even when the parser skips an expression.
    pub(super) fn skipsKeyword(
        &mut self,
        token: &Token,
        text: &str,
        next: Option<&Token>,
        source: &str,
        following: impl Iterator<Item = Token> + Clone,
    ) -> bool {
        use self::Resume::*;
        let depth = self.scopes.len();
        let spelling = if matches!(token.kind, TokenKind::word | TokenKind::symbol) {
            text
        } else {
            ""
        };
        // A parameter can have both an external and an internal name.
        // A real condition in its default value must still open a header.
        let scope = self.scopes.last();
        self.isLabel = token.kind == TokenKind::word
            && matches!(
                scope,
                Some(
                    Scope::arguments | Scope::parameters | Scope::subscripts | Scope::interpolation
                )
            )
            && (super::isColon(next, source)
                || matches!(scope, Some(Scope::arguments | Scope::parameters))
                    && !self.isInCondition()
                    && next.is_some_and(|name| name.kind == TokenKind::word)
                    && super::isColon(following.clone().nth(1).as_ref(), source));
        if self.endsValue && super::CastType::opensArguments(spelling) {
            self.clause
                .examine(token, self.prefix(), following.clone(), source);
        }
        if self.ignoresArgument(token.span.start(), spelling) {
            return true;
        }
        if self.closedBlock.is_some() {
            self.finishHeader(token, spelling, next, source, following.clone());
        }
        // A standalone conditional allows one cast. A following infix or a
        // second cast cannot extend it into a sequence of expressions.
        if self.isStatementCast
            && matches!(self.cast, Tail::complete)
            && self.endsStatementCast(token, spelling, source)
        {
            self.recovery = Some((depth, statement));
            self.isStatementCast = false;
        }
        if self.recovery.is_none()
            && self.endsValue
            && self
                .headers
                .last()
                .is_some_and(|header| header.depth == depth && header.continuesSubject)
            && (self.separatesSubject(spelling)
                || matches!(spelling, ")" | "]")
                || !matches!(spelling, "{" | "}" | ":")
                    && !self.continuesExpression(token, spelling, source)
                    && (spelling == ";"
                        || source[self.previousEnd..token.span.start()].contains(['\r', '\n'])))
        {
            self.beginSwitchRecovery(spelling);
        }
        if let Some((level, mut resume)) = self.recovery {
            if depth > level {
                // Case recovery can cross one group. A second close of the same kind
                // leaves the separator outside the recovered case label.
                if depth > level + 1 && self.scopes[level].closesWith(spelling) {
                    self.arguments.discardQuestions(level);
                    if resume == caseBody {
                        self.recovery = Some((level, statement));
                    }
                }
                return true;
            }
            if resume == caseBody && spelling == "{" {
                resume = statement;
            }
            // A missing switch body can absorb an enclosing argument or
            // collection or interpolation delimiter before the first brace.
            if resume == switchBody && matches!(spelling, ")" | "]") && self.closesScope(spelling) {
                // Recovery crossed a list boundary. The outer colon cannot
                // complete a question inside this switch subject.
                self.arguments.leaveScope(depth - 1);
                self.arguments.discardQuestions(depth - 1);
                self.recovery = Some((depth - 1, resume));
                return true;
            }
            let atEnd = depth < level || self.closesScope(spelling) || endsBranch(spelling);
            let gap = &source[self.previousEnd..token.span.start()];
            if spelling == ":" && gap.contains(['\r', '\n']) {
                self.arguments.discardQuestions(depth);
            }
            let resumesTernary =
                spelling == ":" && resume != enclosingEnd && self.arguments.hasQuestion(depth);
            let resumesBody =
                spelling == "{" && matches!(resume, ifBody | body | catchBody | switchBody);
            if !atEnd && !resumesTernary {
                let continues = spelling == ":"
                    || !matches!(spelling, "," | ".")
                        && self.continuesExpression(token, spelling, source);
                if !resume.resumes(spelling, gap, continues) {
                    self.recovery = Some((level, resume));
                    return true;
                }
                // A body completes its own questions, but an if or switch expression
                // may still be the first initializer in a list of bindings.
                if resumesBody {
                    self.arguments.keepQuestions(depth, self.outerQuestions());
                } else {
                    self.arguments.endExpression(depth);
                }
            }
            self.resumeCode(resumesTernary || resumesBody);
            if resumesBody {
                if let Some(header) = self.headers.last_mut().filter(|entry| entry.depth == depth) {
                    header.hasBody = true;
                    header.continuesSubject = false;
                }
                if resume == catchBody {
                    self.nextBody = Some(Scope::doBody);
                } else {
                    self.nextBody = Some(Scope::trailingBlock);
                }
            }
        }
        self.recordHeader(token, spelling, next, source);
        let header = self.currentHeader();
        // The immediate contents of a tuple or collection type have no
        // expression role. Deeper attribute arguments can still contain code.
        if matches!(self.cast, Tail::group(level) if level == depth)
            && matches!(spelling, "try" | "as")
        {
            return true;
        }
        let slashAfterCast = self.consumeCastType(token, spelling, next, source);
        if matches!(self.cast, Tail::missingType) {
            self.recovery = Some((depth, header.unwrap_or(statement)));
            return true;
        }
        if matches!(self.cast, Tail::absent) {
            self.isStatementCast = false;
        }
        if slashAfterCast
            && (spelling.starts_with('>')
                || super::isLeftBound(&source[self.previousEnd..token.span.start()]))
            && next.is_none_or(|item| {
                let punctuation = item.span.text(source);
                if punctuation == Some(":") {
                    return !self.arguments.hasQuestion(depth)
                        || source[token.span.end()..item.span.start()].contains(['\r', '\n']);
                }
                item.span.start() != token.span.end() || matches!(punctuation, Some("." | ","))
            })
        {
            if matches!(
                self.scopes.last(),
                Some(Scope::arguments | Scope::subscripts | Scope::collection)
            ) && self.closureFollows(token.span.end(), following, source)
            {
                // An open call can supply the missing close before a switch body.
                if let Some(outer) = self
                    .headers
                    .last_mut()
                    .filter(|entry| entry.depth + 1 == depth)
                {
                    outer.continuesSubject = false;
                }
                return false;
            }
            self.recovery = Some((depth, header.unwrap_or(statement)));
            return true;
        }
        if token.kind != TokenKind::symbol
            || !spelling.starts_with('/')
            || self.earlier == "."
            || !super::isLeftBound(&source[self.previousEnd..token.span.start()])
        {
            return false;
        }
        let resume = match self.previous {
            "case" => header.unwrap_or(caseBody),
            "while" | "catch" => header.unwrap_or(statement),
            "in" | "where" => header.unwrap_or(statement),
            "return" | "throw" | "fallthrough" => statement,
            _ => match Resume::afterHeader(self.previous) {
                Some(header) if self.previous != "for" => header,
                _ => return false,
            },
        };
        self.recovery = Some((depth, resume));
        true
    }
}
