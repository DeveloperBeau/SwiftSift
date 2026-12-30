use std::collections::BTreeSet;

// Synthetic graphs exercise rings that have no registered modules yet.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Ring {
    entities,
    domain,
    interfaces,
    infrastructure,
    shared,
    feature,
    composition,
    tooling,
}

pub(crate) struct Module<'a> {
    pub(crate) name: &'a str,
    pub(crate) folder: &'a str,
    pub(crate) ring: Ring,
    pub(crate) implements: &'a [&'a str],
}

pub(crate) fn allows(source: &Module, target: &Module) -> bool {
    use self::Ring::*;
    if source.ring == tooling && target.ring == tooling {
        return source.name == "Policy" && target.name == "RustSyntax";
    }
    if source.name == target.name || target.ring == tooling {
        return false;
    }
    match source.ring {
        entities | tooling => false,
        interfaces | domain | shared => target.ring == entities,
        infrastructure => {
            target.ring == entities
                || (target.ring == interfaces && source.implements.contains(&target.name))
        }
        feature => matches!(target.ring, entities | interfaces | shared),
        composition => target.ring != composition,
    }
}

/// Checks the root workspace against the product and tool folders in registration order.
pub(crate) fn checkWorkspace(body: &str, graph: &[Module]) -> Result<(), String> {
    let folders = |tools| {
        graph
            .iter()
            .filter(|module| (module.ring == Ring::tooling) == tools)
            .map(|module| module.folder)
            .collect::<Vec<_>>()
    };
    let expected = format!(
        "[workspace]\nresolver = \"3\"\nmembers = {:?}\nexclude = {:?}",
        folders(false),
        folders(true)
    );
    if body.lines().eq(expected.lines()) {
        Ok(())
    } else {
        Err("Cargo.toml: expected the registered workspace".into())
    }
}

// Accept only the manifest forms the current graph needs. New forms require a policy decision.
pub(crate) fn dependencies<'a>(
    body: &str,
    source: &Module,
    graph: &'a [Module],
) -> Result<BTreeSet<&'a str>, String> {
    let mut section = "";
    let mut named = false;
    let mut declared = BTreeSet::new();
    let isCommand =
        source.name == "CLI" && source.folder == "CLI" && source.ring == Ring::composition;
    let mut hasBinary = false;
    let mut disablesDiscovery = false;
    let mut lines = body
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    while let Some(line) = lines.next() {
        if isCommand && line == "[[bin]]" && !hasBinary {
            if lines.next() != Some(r#"name = "sift""#)
                || lines.next() != Some(r#"path = "src/main.rs""#)
            {
                return Err("expected the sift binary at src/main.rs".into());
            }
            section = line;
            hasBinary = true;
            continue;
        }
        if line.starts_with('[') {
            if !matches!(
                line,
                "[package]"
                    | "[lints.rust]"
                    | "[dependencies]"
                    | "[dev-dependencies]"
                    | "[build-dependencies]"
            ) {
                return Err(format!("unsupported manifest table {line}"));
            }
            section = line;
            continue;
        }
        let (key, value) = line.split_once('=').ok_or("invalid manifest line")?;
        let (key, value) = (key.trim(), value.trim());
        match section {
            "[package]" => match key {
                "name" if value == format!("{:?}", source.name) => named = true,
                "autobins" if isCommand && !disablesDiscovery && value == "false" => {
                    disablesDiscovery = true
                }
                "version" | "edition" | "publish" => (),
                _ => return Err(format!("unexpected package field {key}")),
            },
            "[lints.rust]" if key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') => (),
            "[dependencies]" | "[dev-dependencies]" | "[build-dependencies]" => {
                let target = graph
                    .iter()
                    .find(|item| item.name == key)
                    .ok_or_else(|| format!("unknown dependency {key}"))?;
                if !allows(source, target) {
                    return Err(format!("forbidden edge {} -> {key}", source.name));
                }
                let sourceParts: Vec<_> = source.folder.split('/').collect();
                let targetParts: Vec<_> = target.folder.split('/').collect();
                let shared = sourceParts
                    .iter()
                    .zip(&targetParts)
                    .take_while(|(a, b)| a == b)
                    .count();
                let relative = format!(
                    "{}{}",
                    "../".repeat(sourceParts.len() - shared),
                    targetParts[shared..].join("/")
                );
                if value != format!("{{ path = {relative:?} }}") {
                    return Err(format!("unexpected dependency path or alias {key}"));
                }
                declared.insert(target.name);
            }
            _ => return Err(format!("unsupported manifest entry {line}")),
        }
    }
    if !named {
        return Err("missing package name".into());
    }
    if isCommand && (!hasBinary || !disablesDiscovery) {
        return Err("declare only the sift binary and disable automatic discovery".into());
    }
    Ok(declared)
}

pub(crate) fn imports(
    root: &str,
    direct: bool,
    declared: &BTreeSet<&str>,
    graph: &[Module],
    local: &BTreeSet<&str>,
) -> Result<(), String> {
    if local.contains(root) || declared.contains(root) {
        return Ok(());
    }
    if direct && !matches!(root, "crate" | "std" | "core" | "self" | "super") {
        return Err(format!("undeclared import {root}"));
    }
    if graph.iter().any(|m| m.name == root) {
        return Err(format!("undeclared path {root}"));
    }
    Ok(())
}
