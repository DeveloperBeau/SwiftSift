use std::collections::BTreeMap;

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Value {
    text(String),
    integer(i64),
    flag(bool),
    list(Vec<Value>),
    group(Table),
}

pub(super) type Table = BTreeMap<String, Value>;

pub(super) struct Reader<'a> {
    rest: &'a str,
    items: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn document(source: &'a str) -> Result<Table, String> {
        if source.len() > 1_048_576 {
            return Err("Configuration exceeds one MiB.".into());
        }
        let mut reader = Self {
            rest: source,
            items: 0,
        };
        reader.read().map_err(|reason| {
            let offset = source.len() - reader.rest.len();
            let line = source[..offset]
                .bytes()
                .filter(|&byte| byte == b'\n')
                .count()
                + 1;
            format!("{reason} at line {line}.")
        })
    }

    fn read(&mut self) -> Result<Table, &'static str> {
        let mut sections = Table::new();
        let mut name = String::new();
        let mut fields = Table::new();
        self.trivia()?;
        while !self.rest.is_empty() {
            if self.take("[") {
                self.count(0)?;
                sections.insert(name, Value::group(fields));
                fields = Table::new();
                self.space();
                name = self.key()?;
                self.space();
                if self.take(".") {
                    self.space();
                    name.push('.');
                    name.push_str(&self.key()?);
                    self.space();
                }
                if !self.take("]") {
                    return Err("Expected a closing table bracket");
                }
                if sections.contains_key(&name) {
                    return Err("Repeated table");
                }
            } else {
                self.field(&mut fields, 0)?;
            }
            self.space();
            self.comment()?;
            if !self.rest.is_empty() && !self.newline() {
                return Err("Unexpected text after the value or table");
            }
            self.trivia()?;
        }
        sections.insert(name, Value::group(fields));
        Ok(sections)
    }

    fn take(&mut self, prefix: &str) -> bool {
        if let Some(rest) = self.rest.strip_prefix(prefix) {
            self.rest = rest;
            true
        } else {
            false
        }
    }

    fn space(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t']);
    }

    fn newline(&mut self) -> bool {
        self.take("\r\n") || self.take("\n")
    }

    fn comment(&mut self) -> Result<(), &'static str> {
        if self.take("#") {
            let end = self.rest.find(['\r', '\n']).unwrap_or(self.rest.len());
            if self.rest[..end].bytes().any(isForbidden) {
                return Err("Invalid byte in comment");
            }
            self.rest = &self.rest[end..];
        }
        Ok(())
    }

    fn trivia(&mut self) -> Result<(), &'static str> {
        loop {
            self.space();
            self.comment()?;
            if !self.newline() {
                return Ok(());
            }
        }
    }

    fn key(&mut self) -> Result<String, &'static str> {
        if self.rest.starts_with(['"', '\'']) {
            let key = self.string()?;
            if key.len() > 128
                || key.is_empty()
                || key.contains('.')
                || key.chars().any(char::is_control)
            {
                return Err("Invalid configuration key");
            }
            return Ok(key);
        }
        let width = self
            .rest
            .bytes()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
            .count();
        if width == 0 || width > 128 {
            return Err("Expected a key");
        }
        let key = self.rest[..width].to_owned();
        self.rest = &self.rest[width..];
        Ok(key)
    }

    fn field(&mut self, table: &mut Table, depth: usize) -> Result<(), &'static str> {
        let name = self.key()?;
        if table.contains_key(&name) {
            return Err("Repeated key");
        }
        self.space();
        if !self.take("=") {
            return Err("Expected an equals sign");
        }
        self.space();
        let value = self.value(depth)?;
        table.insert(name, value);
        Ok(())
    }

    fn count(&mut self, depth: usize) -> Result<(), &'static str> {
        if depth > 16 || self.items >= 16384 {
            return Err("Configuration is too complex");
        }
        self.items += 1;
        Ok(())
    }

    fn value(&mut self, depth: usize) -> Result<Value, &'static str> {
        self.count(depth)?;
        if self.rest.starts_with(['"', '\'']) {
            return self.string().map(Value::text);
        }
        if self.take("true") {
            return Ok(Value::flag(true));
        }
        if self.take("false") {
            return Ok(Value::flag(false));
        }
        if self.take("[") {
            let mut items = Vec::new();
            self.trivia()?;
            while !self.take("]") {
                items.push(self.value(depth + 1)?);
                self.trivia()?;
                if self.take("]") {
                    break;
                }
                if !self.take(",") {
                    return Err("Expected a comma in an array");
                }
                self.trivia()?;
            }
            return Ok(Value::list(items));
        }
        if self.take("{") {
            let mut table = Table::new();
            self.space();
            if !self.take("}") {
                loop {
                    self.field(&mut table, depth + 1)?;
                    self.space();
                    if self.take("}") {
                        break;
                    }
                    if !self.take(",") {
                        return Err("Expected a comma in an inline table");
                    }
                    self.space();
                }
            }
            return Ok(Value::group(table));
        }
        let start = self.rest;
        if !self.take("-") {
            self.take("+");
        }
        let width = self.rest.bytes().take_while(u8::is_ascii_digit).count();
        if width == 0 || width > 1 && self.rest.starts_with('0') {
            return Err("Expected a value or a decimal integer without leading zeroes");
        }
        self.rest = &self.rest[width..];
        start[..start.len() - self.rest.len()]
            .parse()
            .map(Value::integer)
            .map_err(|_| "Integer outside the signed 64-bit range")
    }

    fn next(&mut self) -> Result<char, &'static str> {
        let Some(c) = self.rest.chars().next() else {
            return Err("Unterminated string");
        };
        if matches!(c, '\r' | '\n') {
            return Err("Unterminated string");
        }
        self.rest = &self.rest[c.len_utf8()..];
        Ok(c)
    }

    fn string(&mut self) -> Result<String, &'static str> {
        let delimiter = self.next()?;
        let mut result = String::new();
        loop {
            let c = self.next()?;
            if c == delimiter {
                return Ok(result);
            }
            if c == '\\' && delimiter == '"' {
                result.push(match self.next()? {
                    '"' => '"',
                    '\\' => '\\',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'u' => self.scalar(4)?,
                    'U' => self.scalar(8)?,
                    _ => return Err("Unknown escape"),
                });
            } else if c.is_ascii() && isForbidden(c as u8) {
                return Err("Invalid control character in a string");
            } else {
                result.push(c);
            }
        }
    }

    fn scalar(&mut self, width: usize) -> Result<char, &'static str> {
        let mut code = 0;
        for _ in 0..width {
            let digit = self
                .next()?
                .to_digit(16)
                .ok_or("Expected a hexadecimal digit")?;
            code = code * 16 + digit;
        }
        char::from_u32(code).ok_or("Expected a Unicode scalar")
    }
}

fn isForbidden(byte: u8) -> bool {
    (byte < 32 && byte != b'\t') || byte == 127
}

#[cfg(test)]
mod Tests {
    use super::{Reader, Table, Value::*};

    #[test]
    fn decodedValuesRetainScalarWidthsLiteralEscapesCommentsAndSigns() {
        let input = r##"key = [true, false, +1, -2, 0, -9223372036854775808, 9223372036854775807]
value = { words = [ 'π \t #', "\"\\\n\r\t\b\f\u03C0\U0001F4A1" ], empty = {} }
"##;
        let root = Table::from([
            (
                "key".into(),
                list(vec![
                    flag(true),
                    flag(false),
                    integer(1),
                    integer(-2),
                    integer(0),
                    integer(i64::MIN),
                    integer(i64::MAX),
                ]),
            ),
            (
                "value".into(),
                group(Table::from([
                    (
                        "words".into(),
                        list(vec![
                            text("π \\t #".into()),
                            text("\"\\\n\r\t\u{8}\u{c}π💡".into()),
                        ]),
                    ),
                    ("empty".into(), group(Table::new())),
                ])),
            ),
        ]);
        assert_eq!(
            Reader::document(input),
            Ok(Table::from([(String::new(), group(root))]))
        );
    }

    #[test]
    fn quotedAndBareKeysHaveTheSameByteLimit() {
        for size in [127, 128, 129] {
            let key = "a".repeat(size);
            for name in [key.clone(), format!("'{key}'")] {
                assert_eq!(Reader::document(&format!("{name}=0")).is_ok(), size <= 128);
            }
        }
        assert!(Reader::document(&format!("'{}'=0", "π".repeat(65))).is_err());
    }
}
