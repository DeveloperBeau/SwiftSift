use crate::Naming;
use std::collections::BTreeSet;

fn isPrivate(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.split('<').enumerate().any(|(index, part)| {
        let content = if index > 0
            && let Some(tag) = part.strip_prefix('/')
            && let Some((name, rest)) = tag.split_once('>')
            && name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            rest
        } else {
            part
        };
        containsPrivateToken(content)
    })
}

fn containsPrivateToken(normalized: &str) -> bool {
    normalized
        .split(|c: char| c.is_whitespace() || "`<>[]()\"'=*|;".contains(c))
        .any(|word| {
            if matches!(word, "\\n" | "\\t" | "\\r") {
                return false;
            }
            let normalized = word.replace('\\', "/");
            let token = normalized.trim_end_matches(['.', ',', ':']);
            let authority = token
                .split_once("://")
                .map_or(token, |(_, after)| after)
                .split(['/', '?', '#'])
                .next()
                .unwrap_or_default();
            let host = authority
                .rsplit('@')
                .next()
                .unwrap_or_default()
                .split(':')
                .next()
                .unwrap_or_default()
                .trim_end_matches('.');
            host.ends_with(".local")
                || host.ends_with(".lan")
                || host == "localhost"
                || token
                    .strip_prefix('@')
                    .is_some_and(|name| name.starts_with(|c: char| c.is_ascii_alphanumeric()))
                || token.starts_with("file:/")
                || token.starts_with("~/")
                || token.starts_with("$home/")
                || token.starts_with("${home}/")
                || token.starts_with('/') && token.bytes().any(|byte| byte != b'/')
                || token.starts_with("path:/")
                || token.as_bytes().get(1..3) == Some(b":/")
        })
}

fn resolve(page: &str, target: &str) -> Option<String> {
    let path = target.split(['#', '?']).next()?;
    if path.starts_with('/') || path.contains([':', '%', '\\']) || path.is_empty() {
        return None;
    }
    let mut parts: Vec<_> = page.split('/').collect();
    parts.pop();
    for part in path.split('/') {
        match part {
            ".." => {
                parts.pop()?;
            }
            "." => (),
            "" => return None,
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

fn links(page: &str, text: &str, paths: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
    let mut found = BTreeSet::new();
    for line in text.lines() {
        let mut rest = line;
        while let Some((_, tail)) = rest.split_once("](") {
            let (target, after) = tail
                .split_once(')')
                .ok_or_else(|| format!("{page}: incomplete link"))?;
            rest = after;
            if target.starts_with('#')
                || target.starts_with("https://")
                || target.starts_with("http://")
            {
                continue;
            }
            let path = resolve(page, target)
                .filter(|name| {
                    paths.contains(name)
                        && !name.split('/').any(|part| part.starts_with('.'))
                        && !name.ends_with(".override.md")
                })
                .ok_or_else(|| format!("{page}: invalid link {target}"))?;
            found.insert(path);
        }
    }
    Ok(found)
}

/// Checks public pages, their links and the registers owned by the development tools.
pub(crate) fn audit(
    paths: &BTreeSet<String>,
    modules: &[&str],
    mut read: impl FnMut(&str) -> Result<String, String>,
) -> Result<(), String> {
    for name in [
        "README.md",
        "standards.md",
        "Documentation/Architecture/README.md",
        "Documentation/Learnings/README.md",
    ] {
        if !paths.contains(name) {
            return Err(format!("missing {name}"));
        }
    }
    for page in paths.iter().filter(|name| {
        matches!(name.as_str(), "README.md" | "standards.md")
            || name.starts_with("Documentation/") && name.ends_with(".md")
    }) {
        let text = read(page)?;
        // DocC uses these two full lines to mark the article-only entry page.
        let hasPrivateText = if page == "Documentation/SwiftSift.docc/SwiftSift.md" {
            text.lines().any(|line| {
                !matches!(line, "@Metadata {" | "    @TechnologyRoot") && isPrivate(line)
            })
        } else {
            isPrivate(&text)
        };
        if hasPrivateText {
            return Err(format!("{page}: private identifier"));
        }
        let targets = links(page, &text, paths)?;
        if page == "Documentation/Architecture/Policy.md" {
            let section = text
                .lines()
                .skip_while(|line| *line != "## Acronym register")
                .skip(1)
                .take_while(|line| !line.starts_with('#'));
            let actual: BTreeSet<_> = section
                .flat_map(|line| line.split(|c: char| !c.is_ascii_alphanumeric()))
                .filter(|word| word.len() > 1 && word.bytes().all(|c| c.is_ascii_uppercase()))
                .map(str::to_owned)
                .collect();
            if actual
                != Naming::MixedAcronyms
                    .map(|name| name.to_ascii_uppercase())
                    .into_iter()
                    .collect()
            {
                return Err(format!("{page}: incomplete acronym register"));
            }
        }
        if let Some(folder @ ("Documentation/Architecture" | "Documentation/Learnings")) =
            page.strip_suffix("/README.md")
        {
            for module in modules {
                let required = format!("{folder}/{module}.md");
                if !targets.contains(&required) {
                    return Err(format!("{page}: missing entry {module}"));
                }
            }
        }
    }
    Ok(())
}
