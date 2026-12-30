/// The mixed spellings rejected at acronym boundaries.
pub(crate) const MixedAcronyms: [&str; 9] = [
    "Url", "Html", "Http", "Json", "Sdk", "Api", "Cli", "Uuid", "Id",
];

fn valid(name: &str, upper: bool) -> bool {
    if !name.starts_with(|c: char| {
        if upper {
            c.is_ascii_uppercase()
        } else {
            c.is_ascii_lowercase()
        }
    }) || !name.bytes().all(|b| b.is_ascii_alphanumeric())
        || name.ends_with("Impl")
        || (upper
            && name.starts_with('I')
            && !matches!(name, "IDs")
            && !name.starts_with("IPv4")
            && !name.starts_with("IPv6")
            && name.as_bytes().get(1).is_some_and(u8::is_ascii_uppercase)
            && name.as_bytes().get(2).is_some_and(u8::is_ascii_lowercase))
    {
        return false;
    }
    if !name.as_bytes().iter().any(|b| b.is_ascii_uppercase()) {
        return true;
    }
    for acronym in MixedAcronyms {
        for (offset, _) in name.match_indices(acronym) {
            if !name[offset + acronym.len()..].starts_with(|c: char| c.is_ascii_lowercase()) {
                return false;
            }
        }
    }
    true
}

pub(crate) fn check(
    name: &str,
    upper: bool,
    publicType: bool,
    stem: &str,
    seen: &mut bool,
) -> Result<(), String> {
    if !valid(name, upper) {
        return Err(format!("invalid name {name}"));
    }
    if publicType {
        if *seen {
            return Err("multiple public types".into());
        }
        if stem != name {
            return Err(format!("expected {name}.rs"));
        }
        *seen = true;
    }
    Ok(())
}
