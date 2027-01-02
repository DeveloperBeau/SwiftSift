use super::{Context, Recovery::Resume, Scope, ScopeLimit};
use Entities::{Token, TokenKind};

// A comma can start a binding, an argument or a condition. A standalone expression ends there.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Continuation {
    binding,
    list,
    end,
}

struct Expression {
    depth: usize,
    isBinding: bool,
    questions: usize,
}

#[derive(Default)]
struct Window {
    hiddenUntil: usize,
    depth: usize,
    patternsUntil: usize,
    isPattern: bool,
    stopAt: Option<usize>,
}

/// A bounded record of the expressions around a postfix slash in an argument list.
#[derive(Default)]
pub(super) struct ArgumentRecovery {
    expressions: Vec<Expression>,
    closureBoundary: usize,
    window: Window,
}

impl ArgumentRecovery {
    pub(super) fn leaveScope(&mut self, depth: usize) {
        while self
            .expressions
            .last()
            .is_some_and(|entry| entry.depth > depth)
        {
            self.expressions.pop();
        }
    }

    pub(super) fn endExpression(&mut self, depth: usize) {
        if self.active(depth).is_some() {
            self.expressions.pop();
        }
    }

    fn active(&self, depth: usize) -> Option<&Expression> {
        self.expressions.last().filter(|entry| entry.depth == depth)
    }

    pub(super) fn discardQuestions(&mut self, depth: usize) {
        self.keepQuestions(depth, 0);
    }

    pub(super) fn keepQuestions(&mut self, depth: usize, maximum: usize) {
        if let Some(entry) = self
            .expressions
            .last_mut()
            .filter(|entry| entry.depth == depth)
        {
            entry.questions = entry.questions.min(maximum);
        }
    }

    pub(super) fn questionCount(&self, depth: usize) -> usize {
        self.active(depth).map_or(0, |entry| entry.questions)
    }

    pub(super) fn isBinding(&self, depth: usize) -> bool {
        self.active(depth).is_some_and(|entry| entry.isBinding)
    }

    pub(super) fn hasQuestion(&self, depth: usize) -> bool {
        self.questionCount(depth) > 0
    }

    // Reuse a single record for every condition at the same depth.
    pub(super) fn record(
        &mut self,
        depth: usize,
        spelling: &str,
        startsItem: bool,
        isBinding: bool,
        isQuestion: bool,
        outerQuestions: usize,
    ) {
        if startsItem || matches!(spelling, ";" | "}") {
            self.endExpression(depth);
        }
        if self.active(depth).is_none() && (isBinding || isQuestion) {
            self.expressions.push(Expression {
                depth,
                isBinding: false,
                questions: 0,
            });
        }
        if let Some(entry) = self
            .expressions
            .last_mut()
            .filter(|entry| entry.depth == depth)
        {
            entry.isBinding |= isBinding;
            if isQuestion {
                entry.questions += 1;
            } else if spelling == ":" && entry.questions > outerQuestions {
                entry.questions -= 1;
            } else if spelling == "," {
                entry.questions = entry.questions.min(outerQuestions);
            }
        }
    }
}

impl Context<'_> {
    pub(super) fn ignoresArgument(&mut self, offset: usize, spelling: &str) -> bool {
        let window = &mut self.arguments.window;
        // A newline can resume a standalone expression before the next argument.
        // The next comma at this depth ends that expression again.
        if offset >= self.arguments.closureBoundary {
            window.stopAt = None;
        }
        if window.stopAt == Some(offset)
            || spelling == ","
                && self.scopes.len() == window.depth
                && window.stopAt.is_some_and(|start| start < offset)
        {
            self.recovery = Some((self.scopes.len(), Resume::statement));
        }
        // A declaration can contain several tuple patterns. A trailing closure before
        // the matching parenthesis instead starts an expression.
        if offset < window.patternsUntil && self.scopes.len() == window.depth {
            window.isPattern = self.previous == "," && spelling == "(";
        }
        offset < window.hiddenUntil || offset < window.patternsUntil && window.isPattern
    }

    fn continuation(&self, outer: usize) -> Continuation {
        if self
            .headers
            .last()
            .is_some_and(|header| header.depth == outer)
            || matches!(
                self.scopes[..outer].last(),
                Some(
                    Scope::arguments | Scope::subscripts | Scope::interpolation | Scope::collection
                )
            )
        {
            Continuation::list
        } else if self.arguments.isBinding(outer) {
            Continuation::binding
        } else {
            Continuation::end
        }
    }

    // Only the first slash can use a boundary. Each lookahead visits a different suffix.
    pub(super) fn closureFollows(
        &mut self,
        offset: usize,
        following: impl Iterator<Item = Token>,
        source: &str,
    ) -> bool {
        if offset < self.arguments.closureBoundary {
            return false;
        }
        let target = if self.scopes.last() == Some(&Scope::arguments) {
            ")"
        } else {
            "]"
        };
        let mut scan = Lookahead::new(self.continuation(self.scopes.len() - 1), target);
        let mut previousEnd = offset;
        for (index, item) in following.enumerate() {
            let text = item.span.text(source).expect("validated token");
            let symbol = item.kind == TokenKind::symbol;
            self.arguments.closureBoundary = item.span.end();
            if symbol && matches!(text, "{" | "}" | ";") {
                if text == "{" {
                    scan.window.depth = self.scopes.len();
                    self.arguments.window = scan.window;
                }
                return text == "{";
            }
            // A missing close can only be supplied by a group on the same line.
            if scan.pending.is_some()
                && source[previousEnd..item.span.start()].contains(['\r', '\n'])
            {
                scan.crossesLine = true;
            }
            previousEnd = item.span.end();
            if !scan.accepts(&item, text, index == 0, source) {
                return false;
            }
        }
        self.arguments.closureBoundary = source.len();
        false
    }
}

// A binding can start with a name or a suppressed type. A literal and a prefix
// expression already supply a value. An infix after a value belongs to that expression.
#[derive(Clone, Copy, Eq, PartialEq)]
enum BindingHead {
    pattern,
    tilde,
    typeName,
    value,
}

impl BindingHead {
    fn record(&mut self, item: &Token, text: &str, first: bool, source: &str) {
        use self::BindingHead::*;
        use Entities::TokenKind::*;
        if *self == tilde {
            *self = if item.kind == word && !matches!(text, "true" | "false" | "nil") {
                typeName
            } else {
                value
            };
        } else if first && super::isPrefixOperator(item, text, source) {
            *self = if text == "~" { tilde } else { value };
        } else if first && matches!(item.kind, literal | stringDelimiter)
            || item.kind == symbol && (text == "=" || *self == pattern && text == ".")
        {
            *self = value;
        }
    }
}

struct Lookahead {
    continuation: Continuation,
    target: &'static str,
    groups: Vec<(&'static str, bool)>,
    pending: Option<&'static str>,
    crossesLine: bool,
    beginsExpression: bool,
    head: BindingHead,
    afterComma: bool,
    wasComma: bool,
    window: Window,
}

impl Lookahead {
    fn new(continuation: Continuation, target: &'static str) -> Self {
        Self {
            continuation,
            target,
            groups: Vec::new(),
            pending: None,
            crossesLine: false,
            beginsExpression: false,
            head: BindingHead::pattern,
            afterComma: false,
            wasComma: false,
            window: Window::default(),
        }
    }

    fn accepts(&mut self, item: &Token, text: &str, first: bool, source: &str) -> bool {
        use Entities::TokenKind::*;
        if first {
            self.beginsExpression =
                matches!(item.kind, literal | stringDelimiter | patternDelimiter)
                    || item.kind == word && !matches!(text, "as" | "is");
        }
        if self.groups.is_empty() {
            // A recovered close in an interpolation can leave its ending quote
            // outside the parsed group. The next argument then starts a new item.
            if item.kind == stringDelimiter
                && text.starts_with('"')
                && self.window.hiddenUntil == item.span.start()
            {
                self.window.stopAt.get_or_insert(item.span.start());
            }
            if item.kind == symbol && text == "," {
                self.afterComma = true;
                self.wasComma = true;
                self.head = BindingHead::pattern;
                if self.continuation == Continuation::end
                    || self.beginsExpression && self.window.hiddenUntil == 0
                {
                    self.window.stopAt.get_or_insert(item.span.start());
                }
                return true;
            }
            if self.afterComma && self.continuation == Continuation::binding {
                self.head.record(item, text, self.wasComma, source);
                if self.endsBinding(item, text, source) {
                    self.window.stopAt.get_or_insert(item.span.start());
                }
            }
        }
        if self.groups.len() == 1
            && !self.groups[0].1
            && (matches!(item.kind, literal | stringDelimiter)
                || item.kind == word && matches!(text, "true" | "false" | "nil" | "try"))
        {
            self.head = BindingHead::value;
        }
        let accepted = item.kind != symbol || self.balances(text, item);
        self.wasComma = false;
        accepted
    }

    fn endsBinding(&self, item: &Token, text: &str, source: &str) -> bool {
        match item.kind {
            _ if matches!(self.head, BindingHead::tilde | BindingHead::value) => false,
            TokenKind::symbol if self.head == BindingHead::typeName && text == "?" => false,
            TokenKind::word => {
                matches!(text, "try" | "as" | "is")
                    && (!self.wasComma || source[item.span.end()..].starts_with(['!', '?']))
            }
            TokenKind::symbol => super::isOperator(item.kind, text),
            _ => false,
        }
    }

    // The parser can recover a missing close after the first nested group.
    // Still balance all groups so the search cannot enter another argument list.
    fn balances(&mut self, text: &str, item: &Token) -> bool {
        match text {
            "(" | "[" => {
                if self.groups.len() >= ScopeLimit {
                    return false;
                }
                let closer = if text == "(" { ")" } else { "]" };
                self.pending.get_or_insert(closer);
                let pattern =
                    self.wasComma && text == "(" && self.continuation == Continuation::binding;
                self.groups.push((closer, pattern));
            }
            ")" | "]" => {
                let Some((expected, pattern)) = self.groups.pop() else {
                    return false;
                };
                if text != expected {
                    return false;
                }
                if self.pending == Some(text)
                    && (text != self.target
                        || self.groups.last().is_none_or(|group| group.0 == text))
                {
                    self.pending = None;
                } else if self.pending.is_none()
                    && !self.crossesLine
                    && text == self.target
                    && self.window.hiddenUntil == 0
                {
                    if !self.groups.is_empty() {
                        return false;
                    }
                    self.window.hiddenUntil = item.span.end();
                    // A recovered group consumes any earlier binding separator with it.
                    if self.continuation == Continuation::binding {
                        self.window.stopAt = None;
                    }
                }
                if pattern {
                    self.window.patternsUntil = item.span.end();
                }
            }
            _ => (),
        }
        true
    }
}
