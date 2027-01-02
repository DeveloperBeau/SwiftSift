use super::{Attributes::Attribute, CastType, Context, Recovery::Resume, Scope};
use Entities::{Token, TokenKind};

#[derive(Clone, Copy, PartialEq)]
enum Place {
    statement,
    value,
    binding,
    parameter,
    possibleTypeArgument,
    typeName,
    typeAttribute,
    isolation(CastType::TypePrefix),
    signature,
    macroRole,
    typeAlias,
    member,
    availability,
}

#[derive(Default)]
pub(super) struct Locations {
    isTypeAttribute: bool,
    modifier: Option<CastType::TypePrefix>,
    levels: Vec<Place>,
}

impl Locations {
    fn initial(&self, scope: Option<Scope>) -> Place {
        use self::Place::*;
        match scope {
            Some(Scope::members | Scope::enumeration) => member,
            Some(Scope::parameters) => parameter,
            Some(Scope::arguments | Scope::subscripts | Scope::collection)
                if matches!(
                    self.levels.last(),
                    Some(
                        Place::typeName
                            | Place::typeAttribute
                            | Place::isolation(_)
                            | Place::parameter
                            | Place::typeAlias
                            | Place::member
                            | Place::availability
                    )
                ) =>
            {
                typeName
            }
            Some(
                Scope::arguments | Scope::subscripts | Scope::collection | Scope::interpolation,
            ) => value,
            _ => statement,
        }
    }

    // A second binding after a comma is still part of the same switch label.
    fn startsPattern(context: &Context<'_>, before: &str) -> bool {
        matches!(before, "case" | "catch")
            || before == ","
                && matches!(
                    context.currentHeader(),
                    Some(Resume::caseBody | Resume::catchBody)
                )
            || matches!(before, "(" | "," | ":")
                && context.scopes.last() == Some(&Scope::arguments)
                && context.headers.last().is_some_and(|header| {
                    header.depth < context.scopes.len()
                        && matches!(
                            header.kind,
                            Resume::ifBody | Resume::body | Resume::caseBody | Resume::catchBody
                        )
                })
    }

    // A type or a function signature cannot supply a postfix base. A group in
    // the compilation condition can still have an inner role on the stack.
    pub(super) fn endsDeclaration(&self, depth: usize) -> bool {
        matches!(
            self.levels.get(depth),
            Some(Place::typeName | Place::typeAlias | Place::signature)
        )
    }

    pub(super) fn opensParameters(&self, context: &Context<'_>) -> bool {
        let previous = context.previous;
        match self.levels.get(context.scopes.len()) {
            Some(Place::signature) => {
                context.followsFunctionName
                    || matches!(previous, "init" | "subscript" | "?" | "!")
                    || previous.starts_with('>')
            }
            Some(Place::binding) => context.earlier != "." && matches!(previous, "let" | "var"),
            _ => false,
        }
    }

    fn startsStatement(
        place: Place,
        expectsType: bool,
        context: &Context<'_>,
        token: &Token,
        text: &str,
        next: Option<&Token>,
        source: &str,
    ) -> bool {
        use self::Place::*;
        let previous = context.previous;
        if token.kind == TokenKind::symbol && text == ";" {
            return true;
        }
        let inType = matches!(place, typeName | typeAlias);
        if !inType && context.introducesOperand(token, text, source)
            || text == ":"
            || token.kind == TokenKind::symbol && matches!(text, "{" | "->")
            || matches!(place, typeAttribute | isolation(_))
            || matches!(place, signature | typeName | typeAlias)
                && matches!(text, "async" | "throws" | "rethrows")
                && (text != "async"
                    || next.is_some_and(|n| {
                        matches!(
                            n.span.text(source),
                            Some("throws" | "rethrows" | "->" | "where")
                        )
                    }))
            || place == signature && text == "("
        {
            return false;
        }
        // The cast parser has already consumed this token. A type or a
        // type attribute still in progress cannot begin a statement.
        if !matches!(
            context.cast,
            CastType::Tail::absent | CastType::Tail::missingType
        ) {
            return false;
        }
        if inType && expectsType {
            return false;
        }
        (context.endsValue
            || context.earlier == "operator"
            || (inType || context.endsType)
                && previous.starts_with('>')
                && CastType::closingAngles(previous).is_some())
            && source[context.previousEnd..token.span.start()].contains(['\r', '\n'])
            && !context.continuesExpression(token, text, source)
    }

    pub(super) fn advance(
        &mut self,
        context: &Context<'_>,
        token: &Token,
        text: &str,
        next: Option<&Token>,
        source: &str,
    ) -> bool {
        use self::Place::*;
        let depth = context.scopes.len();
        let scope = context.scopes.last().copied();
        let symbol = token.kind == TokenKind::symbol;
        let previous = context.previous;
        self.levels.truncate(depth + 1);
        if self.levels.len() == depth {
            self.levels.push(self.initial(scope));
        }
        let place = &mut self.levels[depth];
        let allowsDeclarations = matches!(
            scope,
            None | Some(
                Scope::block
                    | Scope::doBody
                    | Scope::trailingBlock
                    | Scope::repeatBody
                    | Scope::enumeration
                    | Scope::members
            )
        );
        // A declaration ends with its body, even when the next statement
        // starts with a closure or an implicit member.
        let endedDeclaration =
            previous == "}" && matches!(*place, typeName | typeAlias | signature);
        // A declaration can start after a branch or transfer without
        // following an expression. Keep its entire attribute list together.
        let startsDeclaration = symbol
            && text == "@"
            && (previous == ":" && context.isCaseColon
                || matches!(previous, "" | "fallthrough" | "return" | "#else" | "#endif")
                || previous == "in" && context.currentHeader() != Some(Resume::body));
        let startsStatement = allowsDeclarations
            && (endedDeclaration
                || context.startsStatementBranch
                || startsDeclaration
                || Self::startsStatement(
                    *place,
                    self.modifier.is_some(),
                    context,
                    token,
                    text,
                    next,
                    source,
                ));
        if startsStatement {
            *place = if matches!(scope, Some(Scope::members | Scope::enumeration)) {
                member
            } else {
                statement
            };
        }
        // The first name in a macro role list belongs to the declaration.
        // Nested arguments are ordinary expressions.
        if *place == macroRole && previous != "(" {
            *place = value;
        }
        // Only a declaration owns the result up to its body. An arrow in a cast
        // can precede a comma or an operator and another call at the same depth.
        if context.followsFunctionName
            || (previous == "subscript" && text != ":"
                || previous == "init" && matches!(text, "(" | "<" | "!" | "?"))
                && context.earlier != "."
        {
            *place = signature;
        }
        let isAttributeArgument = context.startsAttributeArguments(token, text);
        let followsAttribute = *place == typeAttribute
            && !isAttributeArgument
            && matches!(context.attribute, Attribute::absent);
        let prefix = if followsAttribute {
            *place = typeName;
            CastType::TypePrefix::afterAttribute
        } else if let isolation(prefix) = *place {
            *place = typeName;
            prefix.afterIsolationArgument()
        } else {
            CastType::TypePrefix::ordinary
        };
        let previousModifier = self.modifier.take();
        if matches!(*place, typeName | typeAlias)
            && token.kind == TokenKind::word
            && CastType::isModifier(text, previous, prefix, token, next, source)
        {
            self.modifier = Some(prefix);
        }
        // A colon can precede a value in a list or a ternary. Only a
        // statement label can take the condition out of that value.
        let followsLabel = previous == ":" && !context.expectsOperand;
        if previous != "." && !context.isLabel {
            match (token.kind, text) {
                (TokenKind::word, _) if previous == "#" && *place == member => *place = value,
                // A label after the first closure continues the same call.
                (TokenKind::symbol, ":") if context.isTrailingLabelColon(text, next, source) => {
                    *place = value
                }
                (TokenKind::word, "where") if *place == signature => *place = typeName,
                (TokenKind::word, "where") | (TokenKind::symbol, ":")
                    if matches!(context.nextBody, Some(Scope::members | Scope::enumeration))
                        && allowsDeclarations =>
                {
                    *place = typeName
                }
                (TokenKind::symbol, end)
                    if *place == possibleTypeArgument && end.starts_with('>') =>
                {
                    *place = value
                }
                (TokenKind::symbol, ":") if *place == possibleTypeArgument => *place = typeName,
                (TokenKind::symbol, "->") if *place == signature => *place = typeName,
                (TokenKind::word, "typealias" | "associatedtype") => *place = typeAlias,
                // An operator name can absorb the opening angle before an integer parameter.
                (TokenKind::word, "let") if *place == signature => {}
                (TokenKind::word, "let" | "var") if !Self::startsPattern(context, previous) => {
                    *place = binding
                }
                (TokenKind::word, "case" | "default")
                    if matches!(scope, Some(Scope::members | Scope::enumeration))
                        && context.currentHeader().is_none() =>
                {
                    *place = member
                }
                (TokenKind::word, "case" | "default" | "return" | "throw" | "in") => *place = value,
                (TokenKind::word, "switch" | "if" | "while" | "do" | "for" | "guard")
                    if followsLabel =>
                {
                    *place = statement
                }
                (TokenKind::word, "repeat")
                    if followsLabel && next.is_some_and(|n| n.span.text(source) == Some("{")) =>
                {
                    *place = statement
                }
                (TokenKind::symbol, ":") if context.earlier == "operator" => *place = value,
                (TokenKind::symbol, ":") if matches!(*place, binding | statement | parameter) => {
                    *place = typeName
                }
                (TokenKind::symbol, "=") if *place != typeAlias => *place = value,
                (TokenKind::symbol, "?") if token.span.start() > context.previousEnd => {
                    *place = value
                }
                (TokenKind::symbol, ",")
                    if context.isInCondition() && !context.clause.contains(token) =>
                {
                    *place = value
                }
                // A comma after an angle may separate types or begin another binding.
                // An annotation introduces a type in the latter case.
                (TokenKind::symbol, ",")
                    if matches!(*place, value | possibleTypeArgument)
                        && matches!(
                            scope,
                            Some(Scope::members | Scope::enumeration | Scope::parameters)
                        )
                        && (context.clause.contains(token)
                            || scope != Some(Scope::parameters) && context.openAngles > 0) =>
                {
                    *place = possibleTypeArgument
                }
                (TokenKind::symbol, ",")
                    if matches!(*place, typeName | typeAlias | signature)
                        && (scope != Some(Scope::parameters) || context.clause.contains(token)) => {
                }
                (TokenKind::symbol, ",") if scope == Some(Scope::parameters) => *place = parameter,
                (TokenKind::symbol, ",")
                    if matches!(scope, Some(Scope::members | Scope::enumeration)) =>
                {
                    *place = member
                }
                _ => (),
            }
        }
        // Special declaration attributes take ordinary expressions on a type.
        if symbol && text == "@" {
            if matches!(*place, typeName | typeAlias) {
                *place = typeAttribute;
            }
            self.isTypeAttribute = !(previous == ":" && context.isCaseColon)
                && (matches!(*place, typeAttribute | possibleTypeArgument)
                    || *place == signature && context.openAngles > 0
                    || *place == value
                    || matches!(previous, ":" | "as" | "is" | "<" | "->")
                    || context.earlier == "as" && matches!(previous, "!" | "?"));
        }
        if symbol && text == "(" {
            if let Some(prefix) = previousModifier
                && matches!(*place, typeName | typeAlias)
                && context.prefix().opensIsolation(next, source)
            {
                *place = isolation(prefix);
            }
            let declaration = context.earlier == "@" && !self.isTypeAttribute;
            if matches!(previous, "#available" | "#unavailable")
                || declaration && previous == "available"
            {
                self.levels.push(availability);
            } else if declaration
                && matches!(
                    previous,
                    "_implements"
                        | "_dynamicReplacement"
                        | "_specialize"
                        | "derivative"
                        | "transpose"
                )
            {
                // A target such as f() names a declaration. A nested
                // attribute can still carry an ordinary argument expression.
                self.levels.push(typeName);
            } else if isAttributeArgument {
                self.levels.push(
                    if declaration && matches!(previous, "attached" | "freestanding") {
                        macroRole
                    } else {
                        value
                    },
                );
            }
        }
        startsStatement
    }

    // A conditional binding ends at its body even in a list or interpolation.
    // Return the annotation decision before restoring the expression role.
    pub(super) fn finishBinding(&mut self) -> bool {
        let isTyped = self.isTypeName();
        if let Some(place) = self.levels.last_mut()
            && (isTyped || *place == Place::binding)
        {
            *place = Place::value;
        }
        isTyped
    }

    pub(super) fn isTypeName(&self) -> bool {
        matches!(
            self.levels.last(),
            Some(Place::typeAlias | Place::typeName | Place::typeAttribute | Place::isolation(_))
        )
    }

    pub(super) fn allowsCall(
        &self,
        context: &Context<'_>,
        token: &Token,
        next: Option<&Token>,
        source: &str,
    ) -> bool {
        if !matches!(
            self.levels.last(),
            Some(Place::value | Place::statement | Place::binding)
        ) {
            return false;
        }
        let previous = context.previous;
        let isKeyPathRoot = context.followsBackslash(source);
        if isKeyPathRoot
            || matches!(previous, "." | "#" | "@" | "\\")
            || previous.ends_with("::")
                && matches!(
                    context.scopes.last(),
                    Some(
                        Scope::arguments
                            | Scope::subscripts
                            | Scope::collection
                            | Scope::interpolation
                    )
                )
        {
            return false;
        }
        if matches!(context.cast, CastType::Tail::complete) {
            return false;
        }
        if context.earlier == "." {
            return true;
        }
        match previous {
            "actor" | "macro" => !context.canNameDeclaration,
            "func" | "class" | "struct" | "protocol" | "enum" | "extension" | "import"
            | "typealias" | "associatedtype" | "precedencegroup" => false,
            "let" | "var" => {
                Self::startsPattern(context, context.earlier)
                    && next.and_then(|n| n.span.text(source)) == Some("(")
            }
            "!" if context.earlier != "try"
                && !context.hasInfixBang
                && !context.endsValue
                && token.span.start() > context.previousEnd =>
            {
                false
            }
            _ => true,
        }
    }
}
