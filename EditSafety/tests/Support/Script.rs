use EditSafety::Inspecting;
use Entities::{
    Analysis, AssignmentSeparator, Edit, Finding, Inspection, Span, Statement, Token, TokenKind,
};
use std::cell::RefCell;
use std::collections::VecDeque;

type Step<'a> = (&'a str, Result<Inspection, String>);

pub(super) struct Script<'a> {
    steps: RefCell<VecDeque<Step<'a>>>,
}

impl<'a> Script<'a> {
    pub(super) fn new(steps: Vec<Step<'a>>) -> Self {
        Self {
            steps: RefCell::new(steps.into()),
        }
    }

    pub(super) fn assertComplete(&self) {
        assert!(
            self.steps.borrow().is_empty(),
            "a required inspection was omitted"
        );
    }
}

impl Inspecting for Script<'_> {
    fn inspect(&self, source: &str) -> Result<Inspection, String> {
        let (expected, result) = self
            .steps
            .borrow_mut()
            .pop_front()
            .expect("unexpected inspection");
        assert_eq!(source.as_bytes(), expected.as_bytes());
        result
    }
}

pub(super) fn snapshot(
    source: &str,
    parts: &[(TokenKind, usize, usize)],
    bindings: &[(usize, usize)],
    proposed: &[(usize, usize)],
) -> Inspection {
    let span = |start, end| Span::new(source, start, end).unwrap();
    let tokens = parts
        .iter()
        .map(|&(kind, start, end)| Token {
            kind,
            span: span(start, end),
        })
        .collect();
    let statements = bindings
        .iter()
        .map(|&(start, end)| Statement::binding {
            separator: AssignmentSeparator::new(source, span(start, end)).unwrap(),
        })
        .collect();
    let findings = proposed
        .iter()
        .map(|&(start, end)| Finding {
            ruleID: "assignmentSpacing".into(),
            span: span(start, end),
            message: "Spacing".into(),
        })
        .collect();
    let edits = proposed
        .iter()
        .map(|&(start, end)| Edit {
            ruleID: "assignmentSpacing".into(),
            span: span(start, end),
            replacement: " = ".into(),
        })
        .collect();
    Inspection {
        tokens,
        statements,
        analysis: Analysis { findings, edits },
    }
}
