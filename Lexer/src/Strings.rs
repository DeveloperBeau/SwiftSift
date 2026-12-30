// Each active escape must carry the opening delimiter's number of hashes.
fn escapeWidth(text: &str) -> Result<usize, &'static str> {
    match text.as_bytes().first() {
        Some(b'0' | b'\\' | b't' | b'n' | b'r' | b'"' | b'\'') => Ok(1),
        Some(b'(') => Err("Unsupported interpolation"),
        Some(b'u') if text.starts_with("u{") => {
            let digits = text[2..].bytes().take_while(u8::is_ascii_hexdigit).count();
            if !(1..=8).contains(&digits)
                || text.as_bytes().get(2 + digits) != Some(&b'}')
                || u32::from_str_radix(&text[2..2 + digits], 16)
                    .ok()
                    .and_then(char::from_u32)
                    .is_none()
            {
                return Err("Invalid Unicode escape");
            }
            Ok(digits + 3)
        }
        Some(b'\r' | b'\n' | b' ' | b'\t') => Err("Unsupported line continuation"),
        _ => Err("Invalid string escape"),
    }
}

pub(super) fn width(text: &str, hashes: usize) -> Result<usize, &'static str> {
    let delimiter = &text[..hashes];
    // A raw single-line string can start with any number of literal quotes.
    let quotes = if text[hashes..].starts_with("\"\"\"")
        && (hashes == 0 || text[hashes + 3..].starts_with(['\r', '\n']))
    {
        "\"\"\""
    } else {
        "\""
    };
    let mut cursor = hashes + quotes.len();
    while cursor < text.len() {
        let rest = &text[cursor..];
        if let Some(tail) = rest
            .strip_prefix(quotes)
            .and_then(|tail| tail.strip_prefix(delimiter))
        {
            if hashes > 0 && tail.starts_with('#') {
                return Err("Excess closing hashes");
            }
            return Ok(text.len() - tail.len());
        }
        if let Some(tail) = rest
            .strip_prefix('\\')
            .and_then(|tail| tail.strip_prefix(delimiter))
        {
            cursor += 1 + hashes + escapeWidth(tail)?;
        } else if quotes.len() == 1 && rest.starts_with(['\r', '\n']) {
            return Err("Line break in string");
        } else {
            cursor += rest.chars().next().unwrap().len_utf8();
        }
    }
    Err("Unterminated string")
}
