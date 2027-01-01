use crate::Document::Value;

/// The severity choice for a lint rule whose only option is severity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeveritySetting {
    /// No registered lint setting was supplied.
    inherited,
    /// Report a warning.
    warning,
    /// Report an error.
    error,
    /// Report a configuration warning and use the rule default.
    invalid,
}

impl SeveritySetting {
    // The two decisions shared with a formatter require exact lowercase schema values.
    pub(super) fn isStyleLevel(value: &Value) -> bool {
        matches!(value, Value::text(level) if level.bytes().all(|byte| byte.is_ascii_lowercase())
            && !matches!(Self::read(value), Self::invalid))
    }

    pub(super) fn read(setting: &Value) -> Self {
        let value = match setting {
            Value::group(fields) => fields.get("severity"),
            other => Some(other),
        };
        match value {
            Some(Value::text(level)) if level.eq_ignore_ascii_case("warning") => Self::warning,
            Some(Value::text(level)) if level.eq_ignore_ascii_case("error") => Self::error,
            _ => Self::invalid,
        }
    }
}
