//! Borrowed Rust syntax events for repository tooling.
#[path = "SyntaxNode.rs"]
mod Events;
pub use crate::Events::SyntaxNode;
use crate::Events::SyntaxNode as Event;
// Skip literals and nested comments so examples in tests cannot become dependencies.
#[inline]
fn tokens(mut text: &str) -> Result<Vec<&str>, String> {
    let mut result = Vec::with_capacity(text.len() / 5);
    while !text.is_empty() {
        let skip = text
            .as_bytes()
            .iter()
            .take_while(|c| c.is_ascii_whitespace())
            .count();
        text = &text[skip..];
        if text.as_bytes().first().is_some_and(|b| !b.is_ascii()) {
            text = text.trim_start();
        }
        if text.is_empty() {
            break;
        }
        // Whitespace before an equals sign separates a range pattern from its initializer.
        if text.starts_with("..") {
            let width = if text.starts_with("..=") { 3 } else { 2 };
            result.push(&text[..width]);
            text = &text[width..];
            continue;
        }
        let firstByte = text.as_bytes()[0];
        if firstByte.is_ascii()
            && !firstByte.is_ascii_alphanumeric()
            && !matches!(firstByte, b'_' | b'/' | b'"' | b'\'')
        {
            result.push(&text[..1]);
            text = &text[1..];
            continue;
        }
        if firstByte.is_ascii_alphanumeric() && !matches!(firstByte, b'b' | b'c' | b'r') {
            let mut end = 1;
            let bytes = text.as_bytes();
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            if end == bytes.len() || bytes[end].is_ascii() {
                result.push(&text[..end]);
                text = &text[end..];
                continue;
            }
        }
        if text.starts_with("//") {
            text = text.split_once('\n').map_or("", |(_, rest)| rest);
            continue;
        }
        if let Some(mut rest) = text.strip_prefix("/*") {
            let mut depth = 1usize;
            while depth > 0 {
                if rest.is_empty() {
                    return Err("unclosed comment".into());
                }
                if let Some(next) = rest.strip_prefix("/*") {
                    depth += 1;
                    rest = next;
                } else if let Some(next) = rest.strip_prefix("*/") {
                    depth -= 1;
                    rest = next;
                } else {
                    rest = &rest[rest.chars().next().unwrap().len_utf8()..];
                }
            }
            text = rest;
            continue;
        }
        if let Some(rest) = text
            .strip_prefix("r#")
            .filter(|s| s.starts_with(|c: char| c.is_alphabetic() || c == '_'))
        {
            let size = rest
                .find(|c: char| !c.is_alphanumeric() && c != '_')
                .unwrap_or(rest.len());
            result.push(&text[..size + 2]);
            text = &rest[size..];
            continue;
        }
        let raw = text
            .strip_prefix("cr")
            .or_else(|| text.strip_prefix("br"))
            .or_else(|| text.strip_prefix('r'));
        if let Some(rest) = raw {
            let count = rest.bytes().take_while(|b| *b == b'#').count();
            if let Some(content) = rest[count..].strip_prefix('"') {
                let end = format!("\"{}", "#".repeat(count));
                result.push("<literal>");
                text = content.split_once(&end).ok_or("unclosed raw string")?.1;
                continue;
            }
        }
        let first = text.chars().next().unwrap();
        if first == '\''
            && text[1..].starts_with(|c: char| c.is_alphabetic() || c == '_')
            && text.chars().nth(2) != Some('\'')
        {
            let lifetime = text[1..].strip_prefix("r#").unwrap_or(&text[1..]);
            text = lifetime.trim_start_matches(|c: char| c.is_alphanumeric() || c == '_');
            if text.trim_start().starts_with(':') {
                result.push("<lifetime>");
            }
            continue;
        }
        if matches!(first, '"' | '\'') {
            let mut chars = text[1..].chars();
            loop {
                let c = chars.next().ok_or("unclosed literal")?;
                if c == first {
                    break;
                }
                if c == '\\' {
                    chars.next();
                }
            }
            result.push("<literal>");
            text = chars.as_str();
            continue;
        }
        let mut size = text
            .as_bytes()
            .iter()
            .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
            .count();
        if text.as_bytes().get(size).is_some_and(|b| !b.is_ascii()) {
            size = text
                .find(|c: char| !c.is_alphanumeric() && c != '_')
                .unwrap_or(text.len());
        }
        let (word, rest) = text.split_at(if size == 0 { first.len_utf8() } else { size });
        result.push(word);
        text = rest;
    }
    Ok(result)
}

fn inBounds(prefix: &[&str], includeWhere: bool) -> bool {
    let mut closed = 0;
    let mut nested = 0;
    for (index, token) in prefix.iter().enumerate().rev() {
        match *token {
            ")" | "]" | "}" => nested += 1,
            "(" | "[" | "{" if nested > 0 => nested -= 1,
            _ if nested > 0 => (),
            ">" if index > 0 && prefix[index - 1] == "-" => (),
            ">" => closed += 1,
            "<" if closed > 0 => closed -= 1,
            "<" => return true,
            "where" => return includeWhere,
            "{" | "(" | ";" => return false,
            _ => (),
        }
    }
    false
}

// Only feed tokens at the enum body depth. Each discriminant starts fresh,
// so an operator in another variant cannot close a type argument list here.
#[derive(Default)]
struct EnumScope {
    level: usize,
    angles: usize,
    expectsOperand: bool,
    inCast: bool,
    shiftTail: bool,
    lifetimeBinder: bool,
}

fn isAnnotation(words: &[&str], index: usize) -> bool {
    words.get(index) == Some(&":")
        && (words.get(index + 1) != Some(&":") || words.get(index + 2) == Some(&":"))
}

impl EnumScope {
    fn consume(&mut self, word: &str, prev: Option<&str>, next: Option<&str>, annotation: bool) {
        if self.angles > 0 {
            match word {
                "<" => self.angles += 1,
                ">" if prev != Some("-") => {
                    self.angles -= 1;
                    if self.angles == 0 && !self.lifetimeBinder && next != Some(":") {
                        self.inCast = false;
                    }
                }
                _ => (),
            }
            return;
        }
        if self.shiftTail {
            self.shiftTail = false;
            return;
        }
        match word {
            "<" if next != Some("=")
                && (self.expectsOperand || self.inCast || prev == Some(":")) =>
            {
                self.lifetimeBinder = prev == Some("for");
                self.angles = 1;
                self.expectsOperand = false;
            }
            "<" => {
                // The lexer borrows slices of one source. Only adjacent brackets form a shift.
                self.shiftTail = next.is_some_and(|token| {
                    token == "<" && word.as_bytes().as_ptr_range().end == token.as_ptr()
                });
                self.expectsOperand = true;
                self.inCast = false;
            }
            "as" | ">" if word == "as" || prev == Some("-") => {
                self.inCast = true;
                self.expectsOperand = false;
            }
            "&" | "*"
                if self.inCast
                    && matches!(prev, Some("as" | ">" | "&" | "mut" | "const" | ":")) => {}
            "mut" | "for" if self.inCast => (),
            ":" => {
                if prev != Some(":") && annotation {
                    self.inCast = true;
                }
                self.expectsOperand = false;
            }
            ".." | "..=" => {
                self.expectsOperand = true;
                self.inCast = false;
            }
            "const" if prev == Some("raw") => {
                self.expectsOperand = true;
                self.inCast = false;
            }
            "," | "=" | "@" | "let" | "for" | "mut" | "if" | "while" | "in" | "match"
            | "return" | "break" | "!" | "-" | "+" | "*" | "/" | "%" | "&" | "|" | "^" | ">" => {
                self.expectsOperand = true;
                self.inCast = false;
            }
            "_" | ")" | "]" | "}" => {
                self.expectsOperand = false;
                self.inCast = false;
            }
            _ => self.expectsOperand = false,
        }
    }
}

#[derive(Default)]
struct Header {
    level: usize,
    angles: usize,
    isEnum: bool,
    hasTarget: bool,
    inWhere: bool,
}

/// Visit declarations and dependency roots without retaining a tree for the entire package.
pub fn visit<'a>(
    source: &'a str,
    mut emit: impl FnMut(Event<'a>) -> Result<(), String>,
) -> Result<(), String> {
    let storage = tokens(source)?;
    let words = storage.as_slice();
    let closureBars = closureOpeners(words)?;
    let mut enumScopes = Vec::<EnumScope>::new();
    let mut depth = 0usize;

    let mut traitScopes = Vec::new();
    let mut headers = Vec::new();
    for (i, &word) in words.iter().enumerate() {
        let prev = i.checked_sub(1).map(|j| words[j]);
        let next = words.get(i + 1).copied();
        let tail = &words[i + 1..];
        if enumScopes.is_empty()
            && headers.is_empty()
            && word.len() == 1
            && matches!(
                word,
                ";" | "=" | "+" | "-" | ">" | "<" | ":" | "," | "." | "|" | "&" | "!" | "*"
            )
        {
            continue;
        }
        if word == "mod"
            && let Some(name) = next
        {
            emit(Event::module(identifier(name)))?;
        }
        if word == "extern" && next == Some("crate") {
            emit(Event::externalCrate)?;
        }
        if word == "use" && next != Some("<") {
            let root = tail
                .strip_prefix(&[":", ":"])
                .unwrap_or(tail)
                .first()
                .ok_or("missing import")?;
            emit(Event::import(identifier(root)))?;
        }
        if tail.starts_with(&[":", ":"]) && !isAnnotation(words, i + 1) && isPathSegment(word) {
            emit(Event::path(identifier(word)))?;
        }
        if word == "enum"
            || word == "impl"
                && matches!(
                    prev,
                    None | Some("{" | "}" | ";" | "]" | "unsafe" | "default")
                )
        {
            headers.push(Header {
                level: depth,
                isEnum: word == "enum",
                ..Header::default()
            });
        }
        if let Some(header) = headers.last_mut()
            && header.level == depth
        {
            match word {
                "<" => header.angles += 1,
                ">" if prev != Some("-") => header.angles = header.angles.saturating_sub(1),
                "where" if header.angles == 0 => header.inWhere = true,
                "for"
                    if header.angles == 0
                        && !header.inWhere
                        && !matches!(prev, Some("dyn" | "+")) =>
                {
                    header.hasTarget = true
                }
                ";" => {
                    headers.pop();
                }
                _ => (),
            }
        }
        if matches!(word, "{" | "(" | "[") {
            depth += 1;
            if word == "{"
                && headers
                    .last()
                    .is_some_and(|header| header.angles == 0 && header.level + 1 == depth)
                && let Some(header) = headers.pop()
            {
                if header.isEnum {
                    enumScopes.push(EnumScope {
                        level: depth,
                        ..EnumScope::default()
                    });
                } else if header.hasTarget {
                    traitScopes.push(depth);
                }
            }
        }
        if matches!(word, "}" | ")" | "]") {
            if traitScopes.last() == Some(&depth) {
                traitScopes.pop();
            }
            if enumScopes.last().is_some_and(|scope| scope.level == depth) {
                enumScopes.pop();
            }
            depth = depth.saturating_sub(1);
        }
        if let Some(scope) = enumScopes.last_mut()
            && scope.level == depth
        {
            scope.consume(word, prev, next, isAnnotation(words, i));
        }
        if !word.as_bytes()[0].is_ascii_alphabetic()
            && word.as_bytes()[0] != b'_'
            && word.is_ascii()
        {
            continue;
        }
        if enumScopes.is_empty()
            && !matches!(
                prev,
                Some(
                    "pub"
                        | "unsafe"
                        | "struct"
                        | "trait"
                        | "type"
                        | "union"
                        | "enum"
                        | "fn"
                        | "let"
                        | "static"
                        | "mut"
                        | "ref"
                        | "const"
                        | "for"
                        | "("
                        | ","
                        | "|"
                )
            )
            && next != Some(":")
        {
            continue;
        }
        let word = word.strip_prefix("r#").unwrap_or(word);
        if word == "_" || !word.starts_with(|c: char| c.is_alphabetic() || c == '_') {
            continue;
        }
        let isType = matches!(prev, Some("struct" | "enum" | "trait" | "type"))
            || (prev == Some("union")
                && !matches!(words[i], "as" | "if")
                && matches!(next, Some("{" | "<" | "where"))
                && (i == 1 || matches!(words[i - 2], "pub" | ")" | "]" | ";" | "{" | "}")));
        let inherited = traitScopes.last() == Some(&depth);
        // A type can start with an absolute path immediately after its annotation colon.
        let annotation = isAnnotation(words, i + 1);
        let genericParameter = prev == Some("const") && inBounds(&words[..i - 1], false);
        let constant = prev == Some("const")
            && (i < 2 || words[i - 2] != "*")
            && annotation
            && (!inherited || genericParameter);
        let method = prev == Some("fn") && !inherited;
        let prefix = words[..i].strip_suffix(&["mut"]).unwrap_or(&words[..i]);
        let introducer = prefix
            .strip_suffix(&["ref"])
            .unwrap_or(prefix)
            .last()
            .copied();
        let modified = matches!(prev, Some("mut" | "ref"));
        let binding = method
            || constant
            || (introducer == Some("static") && word != "mut")
            || (introducer == Some("let")
                && (next != Some(":") || annotation)
                && !matches!(word, "mut" | "ref")
                && (modified || !word.starts_with(|c: char| c.is_ascii_uppercase())))
            || (introducer == Some("for") && next == Some("in"))
            || (annotation
                && ((matches!(prev, Some("(" | ","))
                    && depth > 0
                    && !inBounds(&words[..i], true))
                    || (modified && !inBounds(&words[..i], true))
                    || (prev == Some("]") && !inBounds(&words[..i], true))
                    || matches!(prev, Some("{" | "pub" | ")"))))
            || (enumScopes
                .last()
                .is_some_and(|scope| scope.level == depth && scope.angles == 0)
                && matches!(prev, Some("{" | "," | "]")));
        let public = (i >= 2 && words[i - 2] == "pub")
            || (i >= 3 && words[i - 3..i - 1] == ["pub", "unsafe"]);
        if isType || binding || simplePattern(words, i, &closureBars) {
            emit(Event::declaration {
                name: word,
                isUpper: isType || constant,
                isPublicType: isType && public,
            })?;
        }
    }
    Ok(())
}

fn identifier(word: &str) -> &str {
    word.strip_prefix("r#").unwrap_or(word)
}

fn isPathSegment(word: &str) -> bool {
    word.starts_with(|c: char| c.is_alphabetic() || c == '_')
        && !matches!(
            word,
            "_" | "as"
                | "async"
                | "await"
                | "break"
                | "const"
                | "continue"
                | "dyn"
                | "else"
                | "enum"
                | "extern"
                | "false"
                | "fn"
                | "for"
                | "if"
                | "impl"
                | "in"
                | "let"
                | "loop"
                | "match"
                | "mod"
                | "move"
                | "mut"
                | "pub"
                | "ref"
                | "return"
                | "static"
                | "struct"
                | "trait"
                | "true"
                | "type"
                | "unsafe"
                | "use"
                | "where"
                | "while"
                | "yield"
        )
}

fn isLocalLet(words: &[&str], index: usize) -> bool {
    words[index] == "let" && (index == 0 || !matches!(words[index - 1], "if" | "while" | "&"))
}

// Rust requires parentheses around a let-else initializer ending in a closing brace.
fn hasFallback(words: &[&str], start: usize) -> bool {
    let mut depth = 0usize;
    for (index, token) in words.iter().enumerate().skip(start) {
        match *token {
            ";" | "}" if depth == 0 => return false,
            "else" if depth == 0 && words[index - 1] != "}" => return true,
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    false
}

fn isMacroGroup(words: &[&str], open: usize) -> bool {
    open >= 2 && words[open - 1] == "!" && isPathSegment(words[open - 2])
}

// Pair delimiters once so that every pattern scan can skip a complete nested group.
fn groupPartners(words: &[&str]) -> Result<Vec<usize>, String> {
    let mut stack = Vec::new();
    let mut pairs = (0..words.len()).collect::<Vec<_>>();
    for (i, &word) in words.iter().enumerate() {
        match word {
            "(" | "[" | "{" => stack.push(i),
            // Array and macro separators belong to the enclosing expression.
            ";" if let Some(&open) = stack.last()
                && (words[open] == "[" || isMacroGroup(words, open)) =>
            {
                pairs[i] = open;
            }
            ")" | "]" | "}" => {
                let start = stack.pop().ok_or("mismatched delimiter")?;
                if !matches!((words[start], word), ("(", ")") | ("[", "]") | ("{", "}")) {
                    return Err("mismatched delimiter".into());
                }
                pairs[start] = i;
                pairs[i] = start;
            }
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err("mismatched delimiter".into());
    }
    Ok(pairs)
}

// Commit a type argument list only when its closing angle is present.
fn angleEnd(words: &[&str], pairs: &[usize], start: usize, qualified: bool) -> Option<usize> {
    let mut index = start + 1;
    let mut depth = 1usize;
    while index < words.len() {
        match words[index] {
            "," if qualified && depth == 1 => break,
            "(" | "[" | "{" => index = pairs[index],
            ")" | "]" | "}" | ";" | "|" | "if" => break,
            "<" => depth += 1,
            ">" if words[index - 1] != "-" && words[index - 1] != "=" => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn opensQualifiedPath(words: &[&str], pairs: &[usize], start: usize) -> bool {
    if start > 0
        && !words[..start].ends_with(&["&", "raw", "const"])
        && !matches!(
            words[start - 1],
            "if" | "while"
                | "mut"
                | "for"
                | "let"
                | "@"
                | "match"
                | "return"
                | "as"
                | "in"
                | "else"
                | "break"
                | "yield"
                | "("
                | "["
                | "{"
                | ","
                | ";"
                | "="
                | "!"
                | "&"
                | "|"
                | "+"
                | "-"
                | "*"
                | "/"
                | "%"
                | "^"
                | "<"
                | ".."
                | "..="
                | ">"
        )
    {
        return false;
    }
    angleEnd(words, pairs, start, true).is_some_and(|end| words[end + 1..].starts_with(&[":", ":"]))
}

// Prefix operators belong to the type only before the first path segment.
fn typeEnd(
    words: &[&str],
    pairs: &[usize],
    mut i: usize,
    mut markAngle: impl FnMut(usize),
) -> usize {
    while i < words.len() {
        match words[i] {
            "&" | "*" | "mut" | "const" | "dyn" | "unsafe" | "extern" | "<literal>"
            | "<lifetime>" => i += 1,
            "fn" | "Fn" | "FnMut" | "FnOnce" if words.get(i + 1) == Some(&"(") => {
                i = pairs[i + 1] + 1;
                if !words[i..].starts_with(&["-", ">"]) {
                    break;
                }
                i += 2;
            }
            ":" if words.get(i + 1) == Some(&":") => i += 2,
            "_" | "!" => {
                i += 1;
                break;
            }
            "(" | "[" => {
                i = pairs[i] + 1;
                break;
            }
            word if word == "<" || word.starts_with(|c: char| c.is_alphabetic() || c == '_') => {
                if word != "<" {
                    i += 1;
                }
                if words.get(i) == Some(&"<") && words.get(i + 1) != Some(&"=") {
                    let Some(end) = angleEnd(words, pairs, i, false) else {
                        break;
                    };
                    markAngle(i);
                    i = end + 1;
                    if word == "for" {
                        continue;
                    }
                }
                if matches!(words.get(i..i + 2), Some(["!", "(" | "[" | "{"])) {
                    i = pairs[i + 1] + 1;
                    break;
                }
                if !words[i..].starts_with(&[":", ":"]) {
                    break;
                }
                i += 2;
            }
            _ => break,
        }
    }
    i
}

fn genericCommas(words: &[&str], pairs: &[usize]) -> Vec<bool> {
    let mut commas = vec![false; words.len()];
    let mut casts = vec![false; words.len()];
    let mut angles = 0usize;
    let mut groups = Vec::new();
    for (index, &word) in words.iter().enumerate() {
        match word {
            "(" | "[" | "{" => {
                groups.push(angles);
                angles = 0;
            }
            ")" | "]" | "}" => angles = groups.pop().unwrap_or_default(),
            ">" if words[..index].ends_with(&["|", "-"]) => {
                typeEnd(words, pairs, index + 1, |i| casts[i] = true);
            }
            "as" => {
                typeEnd(words, pairs, index + 1, |i| casts[i] = true);
            }
            "<" if angles > 0
                || words[..index].ends_with(&[":", ":"])
                || casts[index]
                || opensQualifiedPath(words, pairs, index) =>
            {
                angles += 1
            }
            ">" if !words[..index].ends_with(&["-"]) => angles = angles.saturating_sub(1),
            "," if angles > 0 => commas[index] = true,
            _ => {}
        }
    }
    commas
}

// Blocks used as generic arguments contain expressions even inside patterns.
fn markPattern(words: &[&str], pairs: &[usize], start: usize, end: usize, patterns: &mut [bool]) {
    let mut index = start;
    while index < end {
        if words[index] == ";" && pairs[index] != index {
            index = pairs[pairs[index]];
        } else if words[index] == "{"
            && index > 0
            && matches!(words[index - 1], "<" | "," | "const")
        {
            index = pairs[index];
        } else if words[index] == "|" {
            patterns[index] = true;
        }
        index += 1;
    }
}

// Only the pattern before a type annotation owns its bars.
fn markBindings(words: &[&str], pairs: &[usize], start: usize, end: usize, patterns: &mut [bool]) {
    let mut index = start;
    let mut inType = false;
    let mut angles = 0usize;
    while index < end {
        match words[index] {
            ":" if words[index - 1] != ":" && isAnnotation(words, index) => inType = true,
            "<" if inType => angles += 1,
            ">" if inType && words[index - 1] != "-" => angles = angles.saturating_sub(1),
            "," if angles == 0 => inType = false,
            "(" | "[" | "{" => {
                let close = pairs[index];
                if !inType {
                    markPattern(words, pairs, index, close, patterns);
                }
                index = close;
            }
            "|" if !inType => patterns[index] = true,
            _ => {}
        }
        index += 1;
    }
}

// Walk from the preceding arrow so a brace in the next pattern or guard cannot end its body.
fn afterArmBody(words: &[&str], pairs: &[usize], mut index: usize, end: usize) -> usize {
    let mut headers = 0usize;
    let mut closureBody = None;
    let mut operand = false;
    while index < end {
        match words[index] {
            "if" | "while" | "match" => {
                headers += 1;
                operand = true;
            }
            "|" if (operand
                || matches!(
                    words.get(index.wrapping_sub(1)),
                    Some(&"break" | &"move" | &"async" | &"..")
                ))
                && startsClosureExpression(words, index, closureBody == Some(index))
                && let Some(close) = boundaryIndex(words, pairs, index + 1, "|") =>
            {
                index = close;
                closureBody = Some(close + 1);
                operand = true;
            }
            "let" | "for" => {
                let separator = if words[index] == "for" { "in" } else { "=" };
                let Some(next) = boundaryIndex(words, pairs, index + 1, separator) else {
                    return end;
                };
                index = next;
                if words[index] == "in" {
                    headers += 1;
                }
                operand = true;
            }
            "(" | "[" => {
                index = pairs[index];
                operand = false;
            }
            "{" if headers > 0 && operand => {
                index = pairs[index];
                operand = false;
            }
            "{" => {
                index = pairs[index];
                headers = headers.saturating_sub(1);
                if words.get(index + 1) == Some(&"else") {
                    index += 1;
                    if words.get(index + 1) == Some(&"{") {
                        headers += 1;
                    }
                } else if headers == 0 {
                    return index + 1;
                }
                operand = false;
            }
            "loop" => {
                headers += 1;
                operand = false;
            }
            "unsafe" | "async" | "const" | "move" | "mut" => {}
            "return" | "yield" => operand = true,
            // A bare range or break leaves the next brace for the control flow body.
            "break" | ".." => {
                operand = matches!(words.get(index + 1), Some(&"unsafe" | &"async" | &"const"))
            }
            "raw"
                if index > 0
                    && words[index - 1] == "&"
                    && matches!(words.get(index + 1), Some(&"const" | &"mut")) =>
            {
                operand = true
            }
            "as" => {
                index = typeEnd(words, pairs, index + 1, |_| {}) - 1;
                operand = false;
            }
            "-" if words.get(index + 1) == Some(&">") && index > 0 && words[index - 1] == "|" => {
                index = typeEnd(words, pairs, index + 2, |_| {}) - 1;
                operand = true;
            }
            "<" if (words[..index].ends_with(&[":", ":"])
                || opensQualifiedPath(words, pairs, index))
                && let Some(close) = angleEnd(words, pairs, index, false) =>
            {
                index = close;
                operand = false;
            }
            "..=" => operand = true,
            "?" => operand = false,
            token => {
                operand = matches!(
                    token,
                    "=" | "&" | "|" | "!" | "+" | "-" | "*" | "/" | "%" | "^" | "<" | ">" | ":"
                )
            }
        }
        index += 1;
    }
    end
}

fn markArm(words: &[&str], end: usize, pairs: &[usize], commas: &[bool], patterns: &mut [bool]) {
    let mut start = end;
    let mut limit = end;
    while start > 0 {
        let index = start - 1;
        match words[index] {
            ")" | "]" | "}" => {
                start = pairs[index];
                continue;
            }
            "," if commas[index] => {}
            "(" | "[" | "{" | "," | ";" => break,
            ">" if index > 0 && words[index - 1] == "=" => {
                start = afterArmBody(words, pairs, index + 1, end);
                limit = end;
                let mut cursor = start;
                while cursor < end {
                    match words[cursor] {
                        "if" => {
                            limit = cursor;
                            break;
                        }
                        "(" | "[" | "{" => cursor = pairs[cursor],
                        _ => {}
                    }
                    cursor += 1;
                }
                break;
            }
            "if" => limit = index,
            _ => {}
        }
        start = index;
    }
    markPattern(words, pairs, start, limit, patterns);
}

// The second argument of matches! uses the same pattern and guard syntax as an arm.
fn markMatches(
    words: &[&str],
    pairs: &[usize],
    start: usize,
    commas: &[bool],
    patterns: &mut [bool],
) {
    let mut pattern = None;
    let mut index = start;
    while index < words.len() {
        match words[index] {
            "," if !commas[index] => {
                pattern.get_or_insert(index + 1);
            }
            "if" if pattern.is_some() => break,
            "(" | "[" | "{" => index = pairs[index],
            ")" | "]" | "}" => break,
            _ => {}
        }
        index += 1;
    }
    if let Some(first) = pattern {
        markPattern(words, pairs, first, index, patterns);
    }
}

fn boundaryIndex(
    words: &[&str],
    pairs: &[usize],
    mut index: usize,
    boundary: &str,
) -> Option<usize> {
    while index < words.len() {
        match words[index] {
            ";" if boundary == "=" => return Some(index),
            token if token == boundary => return Some(index),
            "<" if boundary == "in"
                && (words[..index].ends_with(&[":", ":"])
                    || opensQualifiedPath(words, pairs, index))
                && let Some(close) = angleEnd(words, pairs, index, false) =>
            {
                index = close
            }
            "{" if boundary == "in"
                && !matches!(words.get(pairs[index] + 1), Some(&"in" | &"|")) =>
            {
                break;
            }
            "(" | "[" | "{" => index = pairs[index],
            ")" | "]" | "}" | ";" => break,
            "=" if boundary != "|" || words.get(index + 1) == Some(&">") => break,
            "if" if boundary == "|" => break,
            _ => {}
        }
        index += 1;
    }
    None
}

fn markParameters(words: &[&str], pairs: &[usize], start: usize, patterns: &mut [bool]) {
    let mut angles = 0usize;
    let mut index = start;
    while index < words.len() {
        match words[index] {
            "(" if angles == 0 => {
                markBindings(words, pairs, index + 1, pairs[index], patterns);
                break;
            }
            "<" => angles += 1,
            ">" if words[index - 1] != "-" => angles = angles.saturating_sub(1),
            "(" | "[" | "{" if angles > 0 => index = pairs[index],
            "{" | ";" | ")" | "]" | "}" => break,
            _ => {}
        }
        index += 1;
    }
}

// A braced item ends at its body. Parentheses and generic arguments can contain blocks.
fn itemEnd(words: &[&str], pairs: &[usize], mut cursor: usize) -> Option<usize> {
    while cursor < words.len() {
        match words[cursor] {
            "{" => return Some(pairs[cursor] + 1),
            "(" | "[" => cursor = pairs[cursor],
            "<" => cursor = angleEnd(words, pairs, cursor, false)?,
            ";" | "}" | ")" | "]" | "=" => return None,
            _ => {}
        }
        cursor += 1;
    }
    None
}

fn statementEnd(words: &[&str], pairs: &[usize], mut start: usize) -> Option<usize> {
    while words.get(start) == Some(&"#") {
        let bracket = start + 1 + usize::from(words.get(start + 1) == Some(&"!"));
        if words.get(bracket) != Some(&"[") {
            return None;
        }
        start = pairs[bracket] + 1;
    }
    if words.get(start) == Some(&"pub") {
        start += 1;
        if words.get(start) == Some(&"(") {
            start = pairs[start] + 1;
        }
    }
    if words[start..].starts_with(&["<lifetime>", ":"]) {
        start += 2;
    }
    let mut item = start;
    while matches!(words.get(item), Some(&"const" | &"async" | &"unsafe")) {
        item += 1;
    }
    if words.get(item) == Some(&"extern") {
        item += 1;
        if words.get(item) == Some(&"<literal>") {
            item += 1;
        }
        if words.get(item) == Some(&"{") {
            return Some(pairs[item] + 1);
        }
    }
    match *words.get(item)? {
        "union" if words.get(item + 1).is_some_and(|name| isPathSegment(name)) => {
            itemEnd(words, pairs, item)
        }
        "macro_rules"
            if words.get(item + 1) == Some(&"!")
                && words.get(item + 2).is_some_and(|name| isPathSegment(name)) =>
        {
            itemEnd(words, pairs, item)
        }
        "fn" | "struct" | "enum" | "impl" | "trait" | "mod" => itemEnd(words, pairs, item),
        "{" if item != start
            && (item != start + 1 || !matches!(words[start], "const" | "unsafe")) =>
        {
            None
        }
        _ if item != start && words[item] != "{" => None,
        "{" | "if" | "while" | "for" | "loop" | "match" => {
            let end = afterArmBody(words, pairs, start, words.len());
            (end > start && words[end - 1] == "}").then_some(end)
        }
        _ => {
            let mut cursor = start;
            if words[cursor..].starts_with(&[":", ":"]) {
                cursor += 2;
            }
            loop {
                if !isPathSegment(words.get(cursor)?) {
                    return None;
                }
                if words.get(cursor + 1..cursor + 3) != Some(&[":", ":"]) {
                    break;
                }
                cursor += 3;
            }
            if words.get(cursor + 1..cursor + 3) == Some(&["!", "{"]) {
                Some(pairs[cursor + 2] + 1)
            } else {
                None
            }
        }
    }
}

// Only a completed statement can introduce a closure after a closing brace.
fn followsStatementBlock(words: &[&str], pairs: &[usize], index: usize) -> bool {
    if index == 0 || words[index - 1] != "}" {
        return false;
    }
    let mut start = pairs[index - 1];
    while start > 0 {
        let previous = start - 1;
        match words[previous] {
            ";" if pairs[previous] != previous => return false,
            "{" if isMacroGroup(words, previous) => return false,
            "{" | ";" => break,
            ")" | "]" | "}" => start = pairs[previous],
            "(" | "[" => return false,
            "=" if words[start] == ">" => return false,
            _ => start = previous,
        }
    }
    while start < index {
        let Some(end) = statementEnd(words, pairs, start) else {
            return false;
        };
        if end <= start {
            return false;
        }
        start = end;
    }
    start == index
}

fn canOpenClosure(words: &[&str], pairs: &[usize], index: usize, isBody: bool) -> bool {
    startsClosureExpression(words, index, isBody) || followsStatementBlock(words, pairs, index)
}

fn startsClosureExpression(words: &[&str], index: usize, isBody: bool) -> bool {
    let before = &words[..index];
    isBody
        || matches!(
            before.last().copied(),
            None | Some(
                "=" | ".."
                    | "..="
                    | "move"
                    | "("
                    | "{"
                    | ","
                    | "return"
                    | "match"
                    | "&"
                    | "async"
                    | "["
                    | ":"
                    | ";"
                    | "break"
                    | "yield"
                    | "in"
            )
        )
        || before.ends_with(&["=", ">"])
        || before.ends_with(&["&", "mut"])
}

// A closure parameter list can contain commas at the same depth as the surrounding expression.
fn parameterCommas(words: &[&str], pairs: &[usize], patterns: &[bool], commas: &mut [bool]) {
    let mut closing = vec![false; words.len()];
    for index in 0..words.len() {
        if words[index] == "|"
            && !patterns[index]
            && !closing[index]
            && canOpenClosure(words, pairs, index, index > 0 && closing[index - 1])
            && let Some(close) = boundaryIndex(words, pairs, index + 1, "|")
        {
            let mut cursor = index + 1;
            while cursor < close {
                match words[cursor] {
                    "(" | "[" | "{" => cursor = pairs[cursor],
                    "," => commas[cursor] = true,
                    _ => {}
                }
                cursor += 1;
            }
            closing[close] = true;
        }
    }
}

// An adjacent bar starts a nested closure only after a recognized parameter list.
fn closureOpeners(words: &[&str]) -> Result<Vec<bool>, String> {
    if !words.contains(&"|") {
        return Ok(Vec::new());
    }
    let pairs = groupPartners(words)?;
    let mut commas = genericCommas(words, &pairs);
    let mut patterns = vec![false; words.len()];
    for (index, word) in words.iter().enumerate() {
        match *word {
            "fn" if words.get(index + 1) != Some(&"(") => {
                markParameters(words, &pairs, index + 1, &mut patterns)
            }
            "for"
                if words.get(index + 1) == Some(&"<")
                    && !opensQualifiedPath(words, &pairs, index + 1) =>
            {
                continue;
            }
            "for" | "let" => {
                let boundary = if *word == "for" { "in" } else { "=" };
                if let Some(end) = boundaryIndex(words, &pairs, index + 1, boundary) {
                    markBindings(words, &pairs, index + 1, end, &mut patterns);
                }
            }
            _ => {}
        }
    }
    // Binding alternatives cannot open a parameter list across the next separator.
    parameterCommas(words, &pairs, &patterns, &mut commas);
    for (index, word) in words.iter().enumerate() {
        match *word {
            "matches"
                if matches!(
                    words.get(index + 1..index + 3),
                    Some(["!", "(" | "[" | "{"])
                ) =>
            {
                markMatches(words, &pairs, index + 3, &commas, &mut patterns)
            }
            "=" if words.get(index + 1) == Some(&">") => {
                markArm(words, index, &pairs, &commas, &mut patterns)
            }
            _ => {}
        }
    }
    let mut openers = vec![false; words.len()];
    let mut bodies = vec![false; words.len() + 1];
    for (index, &word) in words.iter().enumerate() {
        if word != "|" || patterns[index] {
            continue;
        }
        if !canOpenClosure(words, &pairs, index, bodies[index]) {
            continue;
        }
        if let Some(close) = boundaryIndex(words, &pairs, index + 1, "|") {
            openers[index] = true;
            markBindings(words, &pairs, index + 1, close, &mut patterns);
            patterns[close] = true;
            bodies[close + 1] = true;
        }
    }
    Ok(openers)
}

fn startsClosure(words: &[&str], i: usize, bars: &[bool]) -> bool {
    let prefix = &words[..i];
    let prefix = prefix.strip_suffix(&["mut"]).unwrap_or(prefix);
    let prefix = prefix.strip_suffix(&["ref"]).unwrap_or(prefix);
    let Some(before) = prefix.strip_suffix(&["|"]) else {
        return false;
    };
    bars[before.len()]
        && (matches!(words.get(i + 1), Some(&"," | &"|")) || isAnnotation(words, i + 1))
}

fn simplePattern(words: &[&str], i: usize, bars: &[bool]) -> bool {
    if i == 0 {
        return false;
    }
    let prev = words[i - 1];
    let next = words.get(i + 1).copied();
    if isLocalLet(words, i - 1) && (matches!(next, Some("=" | ";")) || isAnnotation(words, i + 1)) {
        return !hasFallback(words, i + 1);
    }
    if startsClosure(words, i, bars) {
        return true;
    }
    if !matches!(prev, "(" | ",") || !matches!(next, Some("," | ")")) {
        return false;
    }
    let mut pos = i - 1;
    while pos >= 2 && words[pos] == "," {
        pos -= 2;
    }
    pos > 0
        && words[pos] == "("
        && isLocalLet(words, pos - 1)
        && (!identifier(words[i]).starts_with(char::is_uppercase) || !hasFallback(words, i + 1))
}

#[cfg(test)]
mod checks {
    use super::*;

    #[test]
    fn castTypeEndsBeforeOperatorsAndRequiresBalancedArguments() {
        for source in [
            "usize * n < m > x",
            "usize & n < m > x",
            "bool && n < m > x",
            "_ < x > y",
            "[u8; 2] < x > y",
            "() < x > y",
            "usize <= x > y",
            "Pair<u8, u8",
            "Pair<u8, u8 | x",
        ] {
            let words = tokens(source).unwrap();
            let mut starts = vec![false; words.len()];
            typeEnd(&words, &groupPartners(&words).unwrap(), 0, |i| {
                starts[i] = true
            });
            assert!(!starts.contains(&true), "{source}");
        }
        for (source, expected) in [
            ("Pair<A,B> < x > y", vec![1]),
            ("&dyn Trait<A,B>", vec![3]),
            ("fn() -> Pair<A,B>", vec![6]),
            ("<T as Trait>::Pair<A,B>", vec![0, 8]),
        ] {
            let words = tokens(source).unwrap();
            let mut starts = vec![false; words.len()];
            typeEnd(&words, &groupPartners(&words).unwrap(), 0, |i| {
                starts[i] = true
            });
            let indices: Vec<_> = starts
                .iter()
                .enumerate()
                .filter_map(|(i, marked)| marked.then_some(i))
                .collect();
            assert_eq!(indices, expected, "{source}");
        }
    }

    #[test]
    fn qualifiedTypesStopAtIndependentExpressionBoundaries() {
        for (source, expected) in [
            ("<Item<T,U> as Trait>::value", true),
            ("<T, U>::value", false),
            ("<T if U>::value", false),
            ("<T<U, V> if U>::value", false),
        ] {
            let words = tokens(source).unwrap();
            assert_eq!(
                opensQualifiedPath(&words, &groupPartners(&words).unwrap(), 0),
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn controlKeywordsDistinguishOperandsFromArmBodies() {
        for (source, end) in [
            ("if flag || break {} _", 7),
            ("if flag || return {} {} _", 9),
            ("if flag || yield {} {} _", 9),
        ] {
            let words = tokens(source).unwrap();
            let pairs = groupPartners(&words).unwrap();
            assert_eq!(
                afterArmBody(&words, &pairs, 0, words.len()),
                end,
                "{source}"
            );
        }
    }

    #[test]
    fn callableTypeEndIncludesTheBoundSignature() {
        for (source, end) in [
            ("for<'a> fn(&'a u8) next", 8),
            ("fn() -> ! next", 6),
            ("ty! { u8 } next", 5),
        ] {
            let words = tokens(source).unwrap();
            let pairs = groupPartners(&words).unwrap();
            assert_eq!(typeEnd(&words, &pairs, 0, |_| {}), end, "{words:?}");
        }
    }

    #[test]
    fn expressionGroupsAndArmArrowsStopStatementSearch() {
        for (source, expected) in [
            ("({} | Mask | 8)", false),
            ("[{} | Mask | 8]", false),
            ("match x { _ => {} | None | Some(_) => {} }", false),
            ("fn read() { {} |value| value }", true),
            ("fn read() { const N: u8 = {} | Mask | 8; }", false),
        ] {
            let words = tokens(source).unwrap();
            let pairs = groupPartners(&words).unwrap();
            let bar = words.iter().position(|word| *word == "|").unwrap();
            assert_eq!(
                followsStatementBlock(&words, &pairs, bar),
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn rangeTokensPreserveAdjacencyAcrossTrivia() {
        for gap in [" ", "\n", "/* gap */", "// gap\n", "\t"] {
            assert_eq!(
                tokens(&format!("1..{gap}= n")).unwrap(),
                ["1", "..", "=", "n"]
            );
            assert_eq!(tokens(&format!("1..={gap}9")).unwrap(), ["1", "..=", "9"]);
            assert_eq!(tokens(&format!("x.{gap}.y")).unwrap(), ["x", ".", ".", "y"]);
        }
    }
}
