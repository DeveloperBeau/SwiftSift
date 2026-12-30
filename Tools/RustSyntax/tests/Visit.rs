use RustSyntax::{SyntaxNode, visit};

#[test]
fn eventsPreserveSourceOrderAndBorrowNames() {
    let mut events = Vec::new();
    visit(
        "mod r#async; use crate::r#async; pub struct Widget { value: u8 }",
        |node| {
            events.push(match node {
                SyntaxNode::module(name) => ("module", name),
                SyntaxNode::import(name) => ("import", name),
                SyntaxNode::path(name) => ("path", name),
                SyntaxNode::declaration {
                    name,
                    isPublicType: true,
                    isUpper: true,
                } => ("type", name),
                SyntaxNode::declaration {
                    name,
                    isPublicType: false,
                    isUpper: false,
                } => ("field", name),
                _ => panic!("unexpected event"),
            });
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(
        events,
        [
            ("module", "async"),
            ("import", "crate"),
            ("path", "crate"),
            ("type", "Widget"),
            ("field", "value")
        ]
    );
}

#[test]
fn failureStopsTheVisitorImmediately() {
    let mut count = 0;
    let outcome = visit("struct A; struct B;", |_| {
        count += 1;
        Err("stop".into())
    });
    assert_eq!(outcome, Err("stop".into()));
    assert_eq!(count, 1);
}

#[test]
fn generatedCommentsCannotHideOrInventEvents() {
    for n in 1..=128 {
        let prefix = "/*".repeat(n);
        let suffix = "*/".repeat(n);
        let mut names = Vec::new();
        let source = format!("{prefix} 🦀 fn hidden() {{}} {suffix} fn visible() {{}}");
        visit(&source, |node| {
            if let SyntaxNode::declaration { name, .. } = node {
                names.push(name);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(names, ["visible"]);
        assert_eq!(visit(&prefix, |_| Ok(())), Err("unclosed comment".into()));
    }
}

#[test]
fn absolutePathsAndLabelsEmitOnlyRealNames() {
    for (source, expected) in [
        ("use ::crate::Item;", vec!["import crate", "path crate"]),
        (
            "fn read() { ::std::mem::drop(0); }",
            vec!["decl read", "path std", "path mem"],
        ),
        (
            "fn read(value: ::std::option::Option<u8>) {}",
            vec!["decl read", "decl value", "path std", "path option"],
        ),
        ("fn read() -> u8 { return 'a: { 1 }; }", vec!["decl read"]),
        (
            "fn read() { return ::std::mem::size_of::<u8>(); }",
            vec!["decl read", "path std", "path mem", "path size_of"],
        ),
        ("use r#async::Item;", vec!["import async", "path async"]),
    ] {
        let mut events = Vec::new();
        visit(source, |event| {
            events.push(match event {
                SyntaxNode::import(name) => format!("import {name}"),
                SyntaxNode::path(name) => format!("path {name}"),
                SyntaxNode::declaration { name, .. } => format!("decl {name}"),
                _ => panic!("unexpected event"),
            });
            Ok(())
        })
        .unwrap();
        assert_eq!(events, expected, "{source}");
    }
}

#[test]
fn malformedGroupsFailBeforeEmittingPartialPatternEvents() {
    for closer in [")", "]", "}"] {
        for depth in 0..32 {
            let source = format!(
                "{}| => {{ {closer} if =>{}",
                "(".repeat(depth),
                ")".repeat(depth)
            );
            if closer == "}" {
                assert_eq!(visit(&source, |_| Ok(())), Ok(()));
            } else {
                assert_eq!(
                    visit(&source, |_| panic!("unexpected event")),
                    Err("mismatched delimiter".into())
                );
            }
        }
    }
    for source in ["fn read() { |x| x", "fn read() {} | ]"] {
        assert_eq!(
            visit(source, |_| panic!("unexpected event")),
            Err("mismatched delimiter".into())
        );
    }
}
