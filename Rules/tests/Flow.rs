//! Findings and source edits cross declaration boundaries in byte order.
mod Support;

use Entities::{Edit, Finding, Span, Statement};
use Rules::Rules;
use Support::{binding, import};

#[test]
fn multipleRulesReturnSourceOrderAndOnlyOneProposedReplacement() {
    let source = "import A\nimport A\nlet café=1\nimport A\nimport A\n";
    let statements = [
        import(source, 7, 8),
        import(source, 16, 17),
        binding(source, 27, 28),
        import(source, 37, 38),
        import(source, 46, 47),
    ];
    let report = Rules.analysis(source, &statements).unwrap();
    let duplicate = |start| Finding {
        ruleID: "duplicateImports".into(),
        message: "Module 'A' was already imported in this block.".into(),
        span: Span::new(source, start, start + 1).unwrap(),
    };
    let spacing = Finding {
        ruleID: "assignmentSpacing".into(),
        message: "Use one space on each side of the assignment sign.".into(),
        span: Span::new(source, 27, 28).unwrap(),
    };
    assert_eq!(report.findings, [duplicate(16), spacing, duplicate(46)]);
    assert_eq!(
        report.edits,
        [Edit {
            ruleID: "assignmentSpacing".into(),
            replacement: " = ".into(),
            span: Span::new(source, 27, 28).unwrap()
        }]
    );
}

#[test]
fn onlyRealSeparatorsSurviveBOMCommentsStringsAndCRLF() {
    let source = "\u{feff}let 💡=1 /* x = 0 */\r\nlet t = #\"x=2\"#\r\nvar y\t=  3";
    let statements = [
        binding(source, 11, 12),
        binding(source, 32, 35),
        binding(source, 49, 53),
    ];
    let report = Rules.analysis(source, &statements).unwrap();
    assert_eq!(report.edits.len(), 2);
    assert_eq!(report.findings.len(), 2);
    let mut output = source.to_owned();
    for edit in report.edits.iter().rev() {
        output.replace_range(edit.span.start()..edit.span.end(), &edit.replacement);
    }
    assert_eq!(
        output,
        "\u{feff}let 💡 = 1 /* x = 0 */\r\nlet t = #\"x=2\"#\r\nvar y = 3"
    );
}

#[test]
fn generatedImportBlocksKeepOnlyLaterDuplicatesInEachRegion() {
    for count in [1, 2, 3, 16, 257, 2048] {
        let source = "import F\nimport G\nimport F\n".repeat(count);
        let mut statements = Vec::new();
        for block in 0..count {
            let offset = block * 27;
            for start in [7, 16, 25] {
                statements.push(import(&source, offset + start, offset + start + 1));
            }
            statements.push(Statement::boundary);
        }
        let result = Rules.analysis(&source, &statements).unwrap();
        assert_eq!(result.findings.len(), count);
        assert_eq!(result.edits, []);
        for (block, issue) in result.findings.iter().enumerate() {
            assert_eq!(issue.span.start(), 27 * block + 25);
            assert_eq!(issue.span.text(&source), Some("F"));
        }
    }
}

#[test]
fn generatedMixedGapWidthsNeverTouchAdjacentValues() {
    for length in 1..=128 {
        let text = format!(
            "var 🍏{}={}9",
            " ".repeat(length),
            "\t".repeat(129 - length)
        );
        let report = Rules.analysis(&text, &[binding(&text, 8, 138)]).unwrap();
        assert_eq!(report.edits.len(), 1);
        let change = &report.edits[0];
        assert_eq!((change.span.start(), change.span.end()), (8, 138));
        assert_eq!(change.replacement, " = ");
    }
}

#[test]
fn importStateNeverEscapesOneAnalysis() {
    let rules = Rules;
    for count in 1..=128 {
        let source = "import A\n".repeat(count);
        let names: Vec<_> = (0..count)
            .map(|n| import(&source, n * 9 + 7, n * 9 + 8))
            .collect();
        let result = rules.analysis(&source, &names).unwrap();
        assert_eq!(result.findings.len(), count - 1);
        assert!(result.edits.is_empty());
        for (index, finding) in result.findings.iter().enumerate() {
            assert_eq!(
                (finding.span.start(), finding.span.end()),
                (16 + index * 9, 17 + index * 9)
            );
        }
        let next = rules
            .analysis("import A", &[import("import A", 7, 8)])
            .unwrap();
        assert!(next.findings.is_empty() && next.edits.is_empty());
    }
}
