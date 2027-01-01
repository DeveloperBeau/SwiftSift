// Swift recognizes directive names before it resolves pound macros.
pub(super) fn poundWidth(text: &str) -> usize {
    let letters = text[1..]
        .bytes()
        .take_while(|byte| byte.is_ascii_alphabetic() || *byte == b'_')
        .count();
    match &text[1..1 + letters] {
        "if" | "elseif" | "else" | "endif" | "available" | "unavailable" | "sourceLocation" => {
            1 + letters
        }
        _ => 1,
    }
}

// Read decimal and radix spellings without converting a value or allocating a buffer.
pub(super) fn numberWidth(text: &str, allowsFraction: bool) -> usize {
    let bytes = text.as_bytes();
    if text.starts_with("0b") {
        return radixEnd(bytes, |b| matches!(b, b'0' | b'1'));
    }
    if text.starts_with("0o") {
        return radixEnd(bytes, |b| matches!(b, b'0'..=b'7'));
    }
    if text.starts_with("0x") {
        let whole = radixEnd(bytes, u8::is_ascii_hexdigit);
        // A member such as .description begins with hexadecimal digits.
        // Require a binary exponent before committing to a hexadecimal fraction.
        let stop = fractionEnd(bytes, whole, u8::is_ascii_hexdigit);
        return exponentEnd(bytes, stop, b'p').unwrap_or(whole);
    }
    let whole = digitEnd(bytes, 0, u8::is_ascii_digit);
    // In tuple.0.1 the second period remains a member access.
    let stop = if !allowsFraction {
        whole
    } else {
        fractionEnd(bytes, whole, u8::is_ascii_digit)
    };
    exponentEnd(bytes, stop, b'e').unwrap_or(stop)
}

fn radixEnd(bytes: &[u8], accepts: fn(&u8) -> bool) -> usize {
    if bytes.get(2).is_some_and(accepts) {
        digitEnd(bytes, 2, accepts)
    } else {
        1
    }
}

fn fractionEnd(bytes: &[u8], start: usize, accepts: fn(&u8) -> bool) -> usize {
    if bytes.get(start) == Some(&b'.') && bytes.get(start + 1).is_some_and(accepts) {
        digitEnd(bytes, start + 1, accepts)
    } else {
        start
    }
}

fn exponentEnd(bytes: &[u8], start: usize, letter: u8) -> Option<usize> {
    if !bytes.get(start)?.eq_ignore_ascii_case(&letter) {
        return None;
    }
    let mut index = start + 1;
    if matches!(bytes.get(index), Some(b'+' | b'-')) {
        index += 1;
    }
    if !bytes.get(index)?.is_ascii_digit() {
        return None;
    }
    Some(digitEnd(bytes, index, u8::is_ascii_digit))
}

fn digitEnd(bytes: &[u8], start: usize, accepts: fn(&u8) -> bool) -> usize {
    start
        + bytes[start..]
            .iter()
            .take_while(|byte| **byte == b'_' || accepts(byte))
            .count()
}

pub(super) fn quotedNameWidth(text: &str) -> Result<usize, &'static str> {
    let tail = &text[1..];
    let end = tail
        .find(['\x60', '\r', '\n'])
        .ok_or("Unterminated backtick identifier")?;
    if tail.as_bytes()[end] != b'\x60' {
        return Err("Unterminated backtick identifier");
    }
    let name = &tail[..end];
    if name.trim_matches(' ').is_empty()
        || name
            .chars()
            .any(|ch| ch == '\\' || ch.is_control() || ch != ' ' && ch.is_whitespace())
        || name
            .chars()
            .all(|ch| ch == '.' || crate::Characters::extendsOperator(ch))
    {
        return Err("Invalid backtick identifier");
    }
    Ok(end + 2)
}
