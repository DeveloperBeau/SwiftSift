use Entities::{Analysis, AssignmentSeparator, Edit, Finding};

pub(super) fn inspect(
    source: &str,
    separator: AssignmentSeparator,
    result: &mut Analysis,
) -> Result<(), String> {
    let span = separator.span();
    if AssignmentSeparator::new(source, span).is_none() {
        return Err("Invalid assignment separator".into());
    }
    let canonical = AssignmentSeparator::Canonical;
    if separator.isCanonical(source) {
        return Ok(());
    }
    let ruleID = AssignmentSeparator::RuleID;
    result.findings.push(Finding {
        ruleID: ruleID.into(),
        span,
        message: "Use one space on each side of the assignment sign.".into(),
    });
    result.edits.push(Edit {
        ruleID: ruleID.into(),
        span,
        replacement: canonical.into(),
    });
    Ok(())
}
