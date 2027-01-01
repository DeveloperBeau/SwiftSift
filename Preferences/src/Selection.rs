use crate::Document::{Reader, Table, Value};
use crate::Registry::{Analysis, Format, Lint};
use crate::SeveritySetting;
use std::collections::{BTreeMap, BTreeSet};

type Names = BTreeSet<&'static str>;

/// The selected rules, simple severity settings and owners of shared decisions.
#[derive(Debug, Eq, PartialEq)]
pub struct Selection {
    lint: Names,
    severities: BTreeMap<&'static str, SeveritySetting>,
    analyze: Names,
    format: Names,
    preferences: Vec<(&'static str, &'static str)>,
}

impl Selection {
    /// Resolves a schema 1 document or the built-in selections when no file is supplied.
    pub fn resolve(document: Option<&str>) -> Result<Self, String> {
        let tables = match document {
            Some(text) => {
                let result = Reader::document(text)?;
                validate(&result)?;
                result
            }
            None => Table::new(),
        };
        let lint = field(&tables, "lint", "rules");
        let format = field(&tables, "format", "rules");
        let mut result = Self {
            lint: select(lint, "lint", Lint)?,
            severities: BTreeMap::new(),
            analyze: select(field(&tables, "lint", "analyze"), "analyze", Analysis)?,
            format: select(format, "format", Format)?,
            preferences: Vec::new(),
        };
        for (check, edit, setting) in [
            ("trailingComma", "trailingCommas", "trailingCommas"),
            ("openingBrace", "wrapMultilineStatementBraces", "allman"),
        ] {
            let lintPriority = priority(lint, lintStyle(&tables, check)?);
            let formatPriority = priority(format, formatStyle(&tables, setting)?);
            if result.lint.contains(check) && result.format.contains(edit) {
                let pair = if formatPriority > lintPriority {
                    (edit, check)
                } else {
                    (check, edit)
                };
                result.preferences.push(pair);
            }
        }
        if let Some(Value::group(settings)) = tables.get("lint.settings") {
            for &(key, _) in Lint {
                if let Some(value) = settings.get(key) {
                    result.severities.insert(key, SeveritySetting::read(value));
                }
            }
        }
        Ok(result)
    }

    /// Reads a severity-only lint setting by exact key, regardless of rule or path selection.
    pub fn severity(&self, name: &str) -> SeveritySetting {
        self.severities
            .get(name)
            .copied()
            .unwrap_or(SeveritySetting::inherited)
    }

    /// Lists the selected lint rules in byte order.
    pub fn lint(&self) -> &BTreeSet<&'static str> {
        &self.lint
    }

    /// Lists the selected analyzer rules in byte order.
    pub fn analyze(&self) -> &BTreeSet<&'static str> {
        &self.analyze
    }

    /// Lists the selected formatting rules in byte order.
    pub fn format(&self) -> &BTreeSet<&'static str> {
        &self.format
    }

    /// Lists the preferred and fallback names for each shared decision.
    pub fn preferences(&self) -> &[(&'static str, &'static str)] {
        &self.preferences
    }
}

fn lintStyle(tables: &Table, check: &str) -> Result<bool, String> {
    let Some(value) = field(tables, "lint.settings", check) else {
        return Ok(false);
    };
    if SeveritySetting::isStyleLevel(value) {
        return Ok(false);
    }
    let Value::group(options) = value else {
        return Err(format!("Invalid {check} settings."));
    };
    let mut styled = false;
    for (name, value) in options {
        if name == "severity" && SeveritySetting::isStyleLevel(value) {
            continue;
        }
        if matches!(value, Value::flag(_))
            && matches!(
                (check, name.as_str()),
                ("trailingComma", "mandatoryComma")
                    | (
                        "openingBrace",
                        "ignoreMultilineTypeHeaders"
                            | "ignoreMultilineStatementConditions"
                            | "ignoreMultilineFunctionSignatures"
                    )
            )
        {
            styled = true;
        } else {
            return Err(format!("Invalid {check} setting {name}."));
        }
    }
    Ok(styled)
}

fn formatStyle(tables: &Table, setting: &str) -> Result<bool, String> {
    match (setting, field(tables, "format.settings", setting)) {
        (_, None) => Ok(false),
        ("allman", Some(Value::flag(_))) => Ok(true),
        ("trailingCommas", Some(Value::text(s)))
            if matches!(
                s.as_str(),
                "never" | "always" | "collections-only" | "multi-element-lists"
            ) =>
        {
            Ok(true)
        }
        _ => Err(format!("Invalid format setting {setting}.")),
    }
}

fn priority(list: Option<&Value>, hasStyle: bool) -> u8 {
    if hasStyle {
        2
    } else {
        u8::from(list.is_some())
    }
}

fn field<'a>(sections: &'a Table, section: &str, key: &str) -> Option<&'a Value> {
    let Value::group(values) = sections.get(section)? else {
        return None;
    };
    values.get(key)
}

fn select(
    value: Option<&Value>,
    family: &str,
    registered: &'static [(&str, bool)],
) -> Result<Names, String> {
    let Some(value) = value else {
        return Ok(registered
            .iter()
            .filter_map(|&(name, enabled)| enabled.then_some(name))
            .collect());
    };
    let Value::list(names) = value else {
        return Err(format!("Expected a list for {family}."));
    };
    let mut chosen = Names::new();
    for item in names {
        let Value::text(name) = item else {
            return Err(format!("Expected a rule name in {family}."));
        };
        if name.is_empty()
            || name.len() > 100
            || !name.bytes().all(|byte| byte.is_ascii_alphanumeric())
        {
            return Err(format!("Invalid {family} rule name."));
        }
        let index = registered
            .binary_search_by_key(&name.as_str(), |&(id, _)| id)
            .map_err(|_| format!("Unknown {family} rule {name}."))?;
        if !chosen.insert(registered[index].0) {
            return Err(format!("Repeated {family} rule {name}."));
        }
    }
    Ok(chosen)
}

fn validate(sections: &Table) -> Result<(), String> {
    if field(sections, "", "schema") != Some(&Value::integer(1)) {
        return Err("Expected schema = 1.".into());
    }
    for (name, section) in sections {
        let Value::group(fields) = section else {
            return Err("Expected a table.".into());
        };
        match name.as_str() {
            "" if fields.len() == 1 => (),
            "lint" | "format" => {
                for (key, value) in fields {
                    match key.as_str() {
                        "rules" => (),
                        "analyze" if name == "lint" => (),
                        "included" | "excluded" if validPaths(value) => (),
                        "indentation"
                            if name == "lint" && matches!(value, Value::integer(n) if *n > 0) => {}
                        _ => return Err(format!("Invalid {name} field {key}.")),
                    }
                }
            }
            "lint.settings" | "format.settings" => (),
            other if other.starts_with("patterns.") => (),
            _ => return Err("Unknown configuration table or root key.".into()),
        }
    }
    Ok(())
}

fn validPaths(value: &Value) -> bool {
    matches!(value, Value::list(items) if items.iter().all(|v|
        matches!(v, Value::text(s) if !s.is_empty() && !s.chars().any(char::is_control))))
}
