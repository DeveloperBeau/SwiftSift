//! Correctable spacing and diagnostic-only imports with independent controls.
mod Support;
use Entities::{Analysis, Statement};
use Rules::Rules;
use Support::{binding, import};

fn clean() -> Analysis {
    Analysis {
        findings: Vec::new(),
        edits: Vec::new(),
    }
}

#[test]
fn onlyBindingSeparatorsCreateOneFindingAndOneCompleteEdit() {
    for (gap, count) in [
        ("=", 1),
        (" = ", 0),
        ("\t=\t", 1),
        ("  =  ", 1),
        (" = ", 0),
        ("  = ", 1),
        (" =  ", 1),
    ] {
        let source = format!("let t{gap}1");
        let result = Rules
            .analysis(&source, &[binding(&source, 5, 5 + gap.len())])
            .unwrap();
        assert_eq!(result.findings.len(), count);
        assert_eq!(result.edits.len(), count);
        if count == 1 {
            let finding = &result.findings[0];
            assert_eq!(finding.ruleID, "assignmentSpacing");
            assert_eq!(
                finding.message,
                "Use one space on each side of the assignment sign."
            );
            assert_eq!(
                (finding.span.start(), finding.span.end()),
                (5, 5 + gap.len())
            );
            let edit = &result.edits[0];
            assert_eq!(edit.ruleID, "assignmentSpacing");
            assert_eq!((edit.span.start(), edit.span.end()), (5, 5 + gap.len()));
            assert_eq!(edit.replacement, " = ");
        }
    }
}

#[test]
fn noTextSearchCanCreateFindingsWithoutDeclarations() {
    for text in [
        "",
        "/* let x=2 */",
        "let x==1",
        "a!=2",
        "x⊕=y",
        "x=2",
        "import A\nimport A\n",
        r##"#"let a=1"#"##,
    ] {
        assert_eq!(Rules.analysis(text, &[]).unwrap(), clean());
        assert_eq!(
            Rules.analysis(text, &[Statement::boundary]).unwrap(),
            clean()
        );
    }
}

#[test]
fn duplicateImportsMatchExactNamesAndReportEveryRepeatWithoutRemoval() {
    let source = "import Kit\nimport kit\nimport KitExtras\nimport Kit\nimport Kit\n";
    let names =
        [(7, 10), (18, 21), (29, 38), (46, 49), (57, 60)].map(|(a, b)| import(source, a, b));
    let result = Rules.analysis(source, &names).unwrap();
    assert_eq!(result.findings.len(), 2);
    for (issue, (start, end)) in result.findings.iter().zip([(46, 49), (57, 60)]) {
        assert_eq!(issue.ruleID, "duplicateImports");
        assert_eq!(
            issue.message,
            "Module 'Kit' was already imported in this block."
        );
        assert_eq!((issue.span.start(), issue.span.end()), (start, end));
    }
    assert_eq!(result.edits, []);
    assert_eq!(Rules.analysis(source, &names[..3]).unwrap(), clean());
}

#[test]
fn neitherBranchBoundariesNorBindingsLeakImportsToTheNextBlock() {
    let source = "import Foo\nimport Bar\nimport Foo\n";
    let first = import(source, 7, 10);
    let other = import(source, 18, 21);
    let last = import(source, 29, 32);
    for statements in [
        vec![first, Statement::boundary, other, last],
        vec![first, other, Statement::boundary, last],
    ] {
        assert_eq!(Rules.analysis(source, &statements).unwrap(), clean());
        assert_eq!(
            Rules
                .analysis(source, &[first, other, last])
                .unwrap()
                .findings
                .len(),
            1
        );
    }
    let source = "import Kit\nimport Kit\nlet item = 2\nimport Kit\nimport Kit\n";
    let statements = [
        import(source, 7, 10),
        import(source, 18, 21),
        binding(source, 30, 33),
        import(source, 42, 45),
        import(source, 53, 56),
    ];
    let result = Rules.analysis(source, &statements).unwrap();
    assert_eq!(
        result
            .findings
            .iter()
            .map(|issue| issue.span.start())
            .collect::<Vec<_>>(),
        [18, 53]
    );
    assert!(result.edits.is_empty());
}

#[test]
fn invalidRangesAndStaleOperatorsFailWithoutPartialResults() {
    let name = import("import X", 7, 8);
    for source in ["import é", "import "] {
        assert_eq!(
            Rules.analysis(source, &[name]).unwrap_err(),
            "Invalid import range"
        );
    }
    assert_eq!(
        Rules.analysis("A", &[import("A", 1, 1)]).unwrap_err(),
        "Invalid import range"
    );
    let valid = "let x=1\nlet y=2";
    let first = binding(valid, 5, 6);
    let last = binding(valid, 13, 14);
    for statements in [[last, first], [first, first]] {
        assert_eq!(
            Rules.analysis(valid, &statements).unwrap_err(),
            "Invalid declaration order"
        );
    }
    assert_eq!(
        Rules
            .analysis(valid, &[last, Statement::boundary])
            .unwrap()
            .edits
            .len(),
        1
    );
    assert_eq!(
        Rules
            .analysis(valid, &[last, Statement::boundary, first])
            .unwrap_err(),
        "Invalid declaration order"
    );
    for source in ["let x=1\nlet y+2", "let x=1", "let x=1\nlet yé"] {
        assert_eq!(
            Rules.analysis(source, &[first, last]).unwrap_err(),
            "Invalid assignment separator"
        );
        assert_eq!(
            Rules.analysis(valid, &[first, last]).unwrap().edits.len(),
            2
        );
    }
}

#[test]
fn importComparisonPreservesOriginalUnicodeSpelling() {
    let source = "import Café\nimport Cafe\u{301}\nimport Café\n";
    let names = [
        import(source, 7, 12),
        import(source, 20, 26),
        import(source, 34, 39),
    ];
    assert_eq!(Rules.analysis(source, &names[..2]).unwrap(), clean());
    let result = Rules.analysis(source, &names).unwrap();
    assert_eq!(result.findings.len(), 1);
    assert_eq!(
        result.findings[0].message,
        "Module 'Café' was already imported in this block."
    );
    assert_eq!(result.findings[0].span.start(), 34);
    assert_eq!(result.edits, []);
}

#[test]
fn blankLinesAndCommentsDoNotEndAPlainImportBlock() {
    let source = "import X\n\n// note\n/* hint */ import X";
    let result = Rules
        .analysis(source, &[import(source, 7, 8), import(source, 36, 37)])
        .unwrap();
    assert_eq!(result.findings.len(), 1);
    assert_eq!(result.findings[0].span.start(), 36);
    assert_eq!(result.edits, []);
}

#[test]
fn mixedRolesCannotShareEvenPartOfADeclarationRange() {
    let source = "let t  =  9";
    let assignment = binding(source, 5, 10);
    let overlapping = import(source, 9, 10);
    for statements in [[assignment, overlapping], [overlapping, assignment]] {
        assert_eq!(
            Rules.analysis(source, &statements).unwrap_err(),
            "Invalid declaration order"
        );
    }
}
