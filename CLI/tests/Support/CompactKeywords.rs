#[path = "ArgumentBoundaries.rs"]
mod ArgumentBoundaries;
#[path = "BodyBoundaries.rs"]
mod BodyBoundaries;
#[path = "CastBoundaries.rs"]
mod CastBoundaries;
#[path = "ConditionBoundaries.rs"]
mod ConditionBoundaries;
#[path = "ExpressionBoundaries.rs"]
mod ExpressionBoundaries;
#[path = "NestedBodies.rs"]
mod NestedBodies;

use super::{Files, selected};

fn checkPositions(
    input: &str,
    tries: &[(usize, usize)],
    casts: &[(usize, usize)],
    transfers: &[(usize, usize)],
) {
    let files = Files::new(&[("File.swift", input)], None);
    for (name, id, title, reason, positions, level, status) in [
        (
            "lint/forceTry",
            "force_try",
            "Force Try",
            "Force tries should be avoided",
            tries,
            "error",
            2,
        ),
        (
            "lint/forceCast",
            "force_cast",
            "Force Cast",
            "Force casts should be avoided",
            casts,
            "error",
            2,
        ),
        (
            "lint/fallthrough",
            "fallthrough",
            "Fallthrough",
            "Fallthrough should be avoided",
            transfers,
            "warning",
            0,
        ),
    ] {
        let expected = positions
            .iter()
            .map(|(line, column)| {
                format!("File.swift:{line}:{column}: {level}: {title} Violation: {reason} ({id})\n")
            })
            .collect::<String>();
        let code = if positions.is_empty() { 0 } else { status };
        assert_eq!(
            selected(&files, &["check", "--rule", name, "--", "File.swift"]),
            (code, expected, String::new()),
            "{input:?} {name}"
        );
        for _ in 0..2 {
            assert_eq!(
                selected(&files, &["fix", "--rule", name, "File.swift"]),
                (0, String::new(), String::new())
            );
        }
        assert_eq!(files.contents("File.swift"), input);
        assert_eq!(
            files.calls(),
            ["read File.swift", "read File.swift", "read File.swift"]
        );
    }
}

#[test]
fn aCompactSubjectCanDiscardTheSwitchButCannotHideTheNextFunction() {
    checkPositions(
        "func ex() { switch/fallthrough/ { default: try! inside() }; try! outside() }\n",
        &[],
        &[],
        &[],
    );
    checkPositions(
        "func ex() { switch/try! first() as! T/ { default: try! inside() }; try! outside() }\n",
        &[(1, 51), (1, 68)],
        &[],
        &[],
    );
    checkPositions(
        "func ex() { switch/fallthrough/ { default: try! inside() }\n}\nfunc g() { try! outside() }\n",
        &[(3, 12)],
        &[],
        &[],
    );
    checkPositions(
        "func choose() { switch n { case/try! a as! A/: try! b(); default: try! c() } }\n",
        &[(1, 48), (1, 67)],
        &[],
        &[],
    );
}

#[test]
fn recoveryReturnsToTheCorrectBodyAndKeepsRealTransfers() {
    checkPositions(
        "func choose() { if/try! a as! A/.contains(b) { try! b() as! B } else { try! c() as! C } }\n",
        &[(1, 48), (1, 72)],
        &[(1, 57), (1, 81)],
        &[],
    );
    checkPositions(
        "func choose() { for n in/try! a as! A/ { try! b() as! B } }\n",
        &[(1, 42)],
        &[(1, 51)],
        &[],
    );
    checkPositions(
        "func choose() { let g = { n in/try! a as! A/ { try! nope() } }; try! ok() }\n",
        &[(1, 65)],
        &[],
        &[],
    );
    checkPositions(
        "func choose() { return/try! v as! Int fallthrough/ as! T; try! ok() }\n",
        &[(1, 59)],
        &[],
        &[(1, 39)],
    );
    checkPositions(
        "func choose() { return/(try! v as! Int fallthrough)/\ntry! ok() as! T }\n",
        &[(2, 1)],
        &[(2, 11)],
        &[],
    );
}

#[test]
fn divisionAndSeparatePatternsRetainTheirOwnOperands() {
    checkPositions(
        "func choose() { let m = try!/try! v as! Int fallthrough/ as! T; try! ok() }\n",
        &[(1, 25), (1, 30), (1, 65)],
        &[(1, 37)],
        &[(1, 45)],
    );
    checkPositions(
        "func choose() { let m = obj.return/2 + (try! ok())/2; try! yes() }\n",
        &[(1, 41), (1, 55)],
        &[],
        &[],
    );
    checkPositions(
        "func choose() { let m = `switch`/2 + (try! ok())/2; try! yes() }\n",
        &[(1, 39), (1, 53)],
        &[],
        &[],
    );
    checkPositions(
        "func choose() { return /try! v as! Int fallthrough/ as! T; try! ok() }\n",
        &[(1, 60)],
        &[(1, 53)],
        &[],
    );
}

#[test]
fn aConfiguredBatchKeepsOriginalJSONCoordinatesAfterRecovery() {
    let source = "return/try! ignored()/\r\n💡; try! ok()";
    let settings = "schema=1\n[lint.settings]\nforceTry='warning'";
    let files = Files::new(
        &[
            ("A", source),
            ("B", "return/try! other()/"),
            ("C", "try! f()"),
            ("team", settings),
        ],
        None,
    );
    let args = [
        "check",
        "--rule",
        "lint/forceTry",
        "--config",
        "team",
        "--reporter",
        "json",
        "A",
        "B",
        "C",
    ];
    let records = concat!(
        r#"[{"file":"A","line":3,"reason":"Force tries should be avoided","rule_id":"force_try","character":5,"severity":"Warning","type":"Force Try"},"#,
        r#"{"file":"C","line":1,"reason":"Force tries should be avoided","rule_id":"force_try","character":1,"severity":"Warning","type":"Force Try"}]"#,
        "\n"
    );
    assert_eq!(selected(&files, &args), (0, records.into(), String::new()));
    assert_eq!(files.calls(), ["read team", "read A", "read B", "read C"]);
    assert_eq!(files.contents("A"), source);
}

#[test]
fn generatedSkipsResumeAtTheSameLevelAndLeaveCommentsAndValuesAlone() {
    for depth in [0, 1, 2, 3, 8, 13, 64, 255] {
        let opens = "(".repeat(depth);
        let closes = ")".repeat(depth);
        for head in ["return", "throw", "return"] {
            for ending in ["\n", "\r", "\r\n"] {
                let src = format!("{head}/{opens}try! v as! T{closes}/{ending}try! x as! T");
                checkPositions(&src, &[(2, 1)], &[(2, 8)], &[]);
                let src = format!("{head}/*{opens}try! v as! T{closes}*/{ending}try! x as! T");
                checkPositions(&src, &[(2, 1)], &[(2, 8)], &[]);
                let src = format!("x.{head}/{opens}try! v as! T{closes}/{ending}try! x as! T");
                let column = head.len() + depth + 4;
                checkPositions(
                    &src,
                    &[(1, column), (2, 1)],
                    &[(1, column + 7), (2, 8)],
                    &[],
                );
            }
        }
    }
}

#[test]
fn mismatchedClosersAreNotTheEndOfAnExpression() {
    checkPositions(
        "func f() { return/[)]/ as! T; try! ok() }\n",
        &[(1, 31)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let _ = try!/[)]/ as! T; try! ok() }\n",
        &[(1, 20), (1, 37)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let _ = try!/[(a)]/ as! T; try! ok() }\n",
        &[(1, 20), (1, 39)],
        &[(1, 32)],
        &[],
    );
    checkPositions(
        "func f() { let _ = f([try! ok()]) as! T; try! ok() }\n",
        &[(1, 23), (1, 42)],
        &[(1, 35)],
        &[],
    );
}

#[test]
fn aCompilationDirectiveStartsCodeAtTheOuterLevel() {
    checkPositions(
        "func f() { return/r/ #if DEBUG\ntry! okay()\n#endif\ntry! again() }\n",
        &[(2, 1), (4, 1)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { return/r/ #if try! okay()\ntry! again()\n#endif }\n",
        &[(1, 26), (2, 1)],
        &[],
        &[],
    );
}

#[test]
fn aTransferCannotSupplyAnOperandForACast() {
    checkPositions(
        "func f() { return/x fallthrough as! T/ as! U; try! ok() }\n",
        &[(1, 47)],
        &[],
        &[(1, 21)],
    );
    checkPositions(
        "func f() { _ = x.fallthrough as! U; try! ok() }\n",
        &[(1, 37)],
        &[(1, 30)],
        &[],
    );
    checkPositions(
        "func f() { return/fallthrough x as! T try! f()/; try! ok() }\n",
        &[(1, 39), (1, 50)],
        &[(1, 33)],
        &[(1, 19)],
    );
}

#[test]
fn aPostfixSlashAfterACastTypeDoesNotIntroduceADivisor() {
    checkPositions(
        "func f() { let a = try!/a as! T/ as! U; try! ok() }\n",
        &[(1, 20), (1, 41)],
        &[(1, 27)],
        &[],
    );
    checkPositions(
        "func f() { let a = try?/a as! T/.g(try! b()); try! ok() }\n",
        &[(1, 47)],
        &[(1, 27)],
        &[],
    );
    checkPositions(
        "func f() { let a = a as! T/(try! b()); try! ok() }\n",
        &[(1, 29), (1, 40)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let a = a as! T / (try! b()); try! ok() }\n",
        &[(1, 31), (1, 42)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let a = a as! T/ (try! b()); try! ok() }\n",
        &[(1, 41)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let a = a as! T?/.g(try! b()); try! ok() }\n",
        &[(1, 43)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let a = a as! C<T>/.g(try! b()); try! ok() }\n",
        &[(1, 45)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let a = a.as! T/.g(try! b()); try! ok() }\n",
        &[(1, 31), (1, 42)],
        &[],
        &[],
    );
}

#[test]
fn aCastInAConditionDoesNotHideTheBody() {
    checkPositions(
        "func f() { if let y = try?/x as! T/ as! U { try! body() } }\n",
        &[(1, 45)],
        &[(1, 30)],
        &[],
    );
    checkPositions(
        "func f() { guard let y = try?/x as! T/ as! U else { try! body() } }\n",
        &[(1, 53)],
        &[(1, 33)],
        &[],
    );
    checkPositions(
        "func f() { for x in try?/x as! T/ { try! body() } }\n",
        &[(1, 37)],
        &[(1, 28)],
        &[],
    );
    checkPositions(
        "func f() { while try?/x as! T/ { try! body() } }\n",
        &[(1, 34)],
        &[(1, 25)],
        &[],
    );
    checkPositions(
        "func f() { switch try?/x as! T/ { default: try! body() } }\n",
        &[(1, 44)],
        &[(1, 26)],
        &[],
    );
}

#[test]
fn anUnexpectedCloserKeepsTheNextStatementInTheEnclosingBlock() {
    checkPositions(
        "func f() { return/[x[)]z]/ as! T; try! ok() }\n",
        &[(1, 35)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { return/[x]]/ as! T; try! ok() }\n",
        &[(1, 32)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let _ = try!/[x[)]z]/ + (try! b()); try! ok() }\n",
        &[(1, 20), (1, 48)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let _ = try!/[(])/ + (try! b()); try! ok() }\n",
        &[(1, 20), (1, 45)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let _ = f(try!/[)]/) as! T; try! ok() }\n",
        &[(1, 22), (1, 40)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let _ = try!/[x)/ + (try! b()); try! ok() }\n",
        &[(1, 20), (1, 44)],
        &[],
        &[],
    );
}

#[test]
fn aCastCanEndWithANestedOrQualifiedType() {
    checkPositions(
        "func f() { let _ = x as! (T, T)/ as! U; try! ok() }\n",
        &[(1, 41)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let _ = x as! [T]/ as! U; try! ok() }\n",
        &[(1, 38)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let _ = x as! Foo.Bar/ as! U; try! ok() }\n",
        &[(1, 42)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let _ = x as! Foo<A<B>>/ as! U; try! ok() }\n",
        &[(1, 44)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let _ = x as! Foo<A<B>>/2 + (try! b()); try! ok() }\n",
        &[(1, 41), (1, 52)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let _ = x as! F<T>.Foo/ as! U; try! ok() }\n",
        &[(1, 43)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let _ = x as! Foo<A<B> >/ as! U; try! ok() }\n",
        &[(1, 45)],
        &[(1, 22)],
        &[],
    );
}

#[test]
fn nestedValuesAndDeclarationsAfterASkipRetainTheirOwnScope() {
    checkPositions(
        "func f() { return/x/ let a = { try! y() }; try! b() }\n",
        &[(1, 32), (1, 44)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { return/x/ /* note */\ntry! a() }\n",
        &[(2, 1)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { return/y/; values[fallthrough: try! a()] as! T; try! b() }\n",
        &[(1, 43), (1, 60)],
        &[(1, 53)],
        &[],
    );
    checkPositions(
        "func f() { return/y/; if x { return/try! p as! X/ }; try! x() }\n",
        &[(1, 54)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let x = \"\\(x as! T/ (try! y()))\" as! T; try! ok() }\n",
        &[(1, 52)],
        &[(1, 25), (1, 45)],
        &[],
    );
    checkPositions(
        "func f() { return/x/; let z = v(try! v as! T/(try! y())) as! T; try! ok() }\n",
        &[(1, 33), (1, 47), (1, 65)],
        &[(1, 40), (1, 58)],
        &[],
    );
}

#[test]
fn aGuardOrLoopResumesAtTheBodyAndDirectivesStillSeparateBranches() {
    checkPositions(
        "func f() { guard/try! a as! T/ else { try! ok() }; try! next() }\n",
        &[(1, 39), (1, 52)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { guard/x/ else some(try! y()) { try! ok() } }\n",
        &[(1, 43)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { for x in xs where/try! a as! T/ { try! ok() } }\n",
        &[(1, 46)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { #if F\nreturn/try! x/ #else\ntry! keep()\n#endif\ntry! yes() }\n",
        &[(3, 1), (5, 1)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if value { return/try! x as! T/ } else { try! x() as! T } }\n",
        &[(1, 53)],
        &[(1, 62)],
        &[],
    );
}

#[test]
fn aCaseInAConditionAndAWhereInASwitchKeepTheirOwnBodies() {
    for (head, tail, first, second) in [
        ("if", "= v", 40, 52),
        ("guard", "= v else", 48, 60),
        ("while", "= v", 43, 55),
        ("for", "in list", 45, 57),
        ("if let x = x,", "= v", 51, 63),
    ] {
        for (pattern, shorter) in [("try! a as! T", 0), ("[)]", 9), ("x", 11), ("[foo]", 7)] {
            let input =
                format!("func f() {{ {head} case/{pattern}/ {tail} {{ try! b() }}; try! c() }}\n");
            checkPositions(
                &input,
                &[(1, first - shorter), (1, second - shorter)],
                &[],
                &[],
            );
        }
    }
    checkPositions(
        "func f() { switch v { case .a where/x/: try! b(); default: try! c() }; try! d() }\n",
        &[(1, 41), (1, 60), (1, 72)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch v { case let a where/x/: try! b(); default: try! c() }; try! d() }\n",
        &[(1, 44), (1, 63), (1, 75)],
        &[],
        &[],
    );
}

#[test]
fn aLabelDoesNotStartAHeaderOrChangeTheFollowingCall() {
    for label in ["for", "if", "guard", "while", "switch", "case"] {
        for prelude in [String::new(), format!("load({label}: id)\n"), String::new()] {
            let line = if prelude.is_empty() { 1 } else { 2 };
            checkPositions(
                &format!("{prelude}let v = f(a as! T/ , {{ try! z() }}); try! ok()\n"),
                &[(line, 24), (line, 37)],
                &[(line, 13)],
                &[],
            );
            checkPositions(
                &format!("{prelude}let v = f(a as! T/ , try! z()); try! ok()\n"),
                &[(line, 33)],
                &[(line, 13)],
                &[],
            );
            checkPositions(
                &format!("{prelude}let v = f(a as! T/ let z = try! y()); try! ok()\n"),
                &[(line, 28), (line, 39)],
                &[(line, 13)],
                &[],
            );
        }
    }
    checkPositions(
        "func f() { if getter(for: id), case/x/ = v { try! z() }; try! ok() }\n",
        &[(1, 46), (1, 58)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch x { case .f(for: v) where/y/: try! inside(); default: break }; if true { try! z() }; try! ok() }\n",
        &[(1, 49), (1, 92), (1, 104)],
        &[],
        &[],
    );
}

#[test]
fn aSlashGroupedWithClosingAnglesRemainsAttachedAcrossTypeTrivia() {
    for (inner, after) in [
        ("Foo<A<B>>", 49),
        ("Foo<A<B> >", 50),
        ("Foo<A<B>  >", 51),
        ("Foo<A<B>/*x*/>", 54),
        ("Foo<A<B>>?", 50),
        ("Foo<A<B> >?", 51),
        ("Foo<A>", 46),
        ("Foo<A >", 47),
    ] {
        checkPositions(
            &format!("func f() {{ let a = x as! {inner}/ (try! b()); try! ok() }}\n"),
            &[(1, after)],
            &[(1, 22)],
            &[],
        );
        checkPositions(
            &format!("func f() {{ let a = x as! {inner}/2 + (try! b()); try! ok() }}\n"),
            &[(1, after - 8), (1, after + 3)],
            &[(1, 22)],
            &[],
        );
    }
    checkPositions(
        "func f() { let a = x as! Foo<A<B>\n>/ (try! b()); try! ok() }\n",
        &[(2, 16)],
        &[(1, 22)],
        &[],
    );
}

#[test]
fn genericSuffixesDoNotHideTheBoundaryBetweenTheTypeAndTheOperator() {
    for (name, after) in [
        ("C<T>?", 46),
        ("C<T>!", 46),
        ("C<T>?.Bar", 50),
        ("C<T>!.Bar", 50),
        ("C<A<B>?>", 49),
        ("C<A<B>!>", 49),
        ("C<A<B>>?", 49),
        ("C<A<B>?>?", 50),
        ("C<A<B>?>.Element", 57),
        ("C<A<B>?>.Element!", 58),
        ("C<T>??", 47),
    ] {
        checkPositions(
            &format!("func f() {{ let a = a as! {name}/.g(try! b()); try! ok() }}\n"),
            &[(1, after)],
            &[(1, 22)],
            &[],
        );
        checkPositions(
            &format!("func f() {{ let a = a as! {name}/2 + (try! b()); try! ok() }}\n"),
            &[(1, after - 9), (1, after + 2)],
            &[(1, 22)],
            &[],
        );
    }
}

#[test]
fn aClosingBraceCannotEndAnArgumentOrCollection() {
    for (pattern, after) in [
        ("[}", 36),
        ("[}]", 37),
        ("(}", 36),
        ("(})", 37),
        ("([}])", 39),
        ("[x}", 37),
    ] {
        checkPositions(
            &format!("func f() {{ let _ = try!/{pattern}/ as! T; try! ok() }}\n"),
            &[(1, 20), (1, after)],
            &[],
            &[],
        );
    }
}

#[test]
fn aCommaOnANewLineContinuesTheSameArgumentList() {
    checkPositions(
        "func g() {\n  call(switch: 1)\n  let a = f(b as! T/ (try! c())\n  , try! d())\n}\n",
        &[],
        &[(3, 15)],
        &[],
    );
    checkPositions(
        "func g() {\n  let a = f(b as! T/ (try! c())\n  , try! d())\n}\n",
        &[],
        &[(2, 15)],
        &[],
    );
    checkPositions(
        "func g() {\n  call(switch: 1, value: b as! T/ (try! c())\n  , next: try! d())\n}\n",
        &[],
        &[(2, 28)],
        &[],
    );
    checkPositions(
        "func g() {\n  call(value: b as! T/ (try! c())\n  , next: try! d())\n}\n",
        &[],
        &[(2, 17)],
        &[],
    );
    checkPositions(
        "func g() {\n  call(switch: id, a as! T/ ; try! ok())\n}\n",
        &[(2, 31)],
        &[(2, 22)],
        &[],
    );
}

#[test]
fn aClosureArgumentKeepsEarlierCastsVisibleOnlyInItsOwnList() {
    checkPositions(
        "let v = f(a as! T/ as! U, { try! z() })\n",
        &[(1, 29)],
        &[(1, 13), (1, 20)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , ({ try! z() }))\n",
        &[(1, 25)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = [a as! T/ , ({ try! z() })]\n",
        &[(1, 24)],
        &[(1, 12)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ as! U, try! k()); let w = f(a as! T/ as! U, { try! z() })\n",
        &[(1, 66)],
        &[(1, 13), (1, 50), (1, 57)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ as! U, { try! z() }); let w = f(a as! T/ as! U, try! k())\n",
        &[(1, 29)],
        &[(1, 13), (1, 20), (1, 54)],
        &[],
    );
    for text in ["/* { */ try! k()", "\"{\", try! k()", "#/{/#, try! k()"] {
        checkPositions(
            &format!("let v = f(a as! T/ as! U, {text})\n"),
            &[],
            &[(1, 13)],
            &[],
        );
    }
}

#[test]
fn onlyOnePostfixSlashCanResumeBeforeTheSameClosure() {
    for extra in [0, 1, 2, 9, 31, 1024, 2, 0] {
        let casts = "/ as! T".repeat(extra);
        let end = 42 + extra * 7;
        let mut attempts = vec![(1, end)];
        if extra == 0 {
            attempts.insert(0, (1, 29));
        }
        checkPositions(
            &format!("let z = f(a as! T/ as! T{casts}, {{ try! z() }}); try! after()\n"),
            &attempts,
            &[(1, 13), (1, 20)],
            &[],
        );
        checkPositions(
            &format!("let z = f(a as! T/ as! T{casts}, try! z()); try! after()\n"),
            &[(1, end - 4)],
            &[(1, 13)],
            &[],
        );
    }
}

#[test]
fn aClosedScopeCannotLendItsHeaderToAnotherExpressionAtTheSameDepth() {
    for prefix in [
        "call(switch)",
        "load[switch]",
        "func load(switch v: Int) {}",
        "call(if ok)",
    ] {
        checkPositions(
            &format!("{prefix}\nlet v = f(a as! T/ let z = try! y()); try! ok()\n"),
            &[(2, 28), (2, 39)],
            &[(2, 13)],
            &[],
        );
    }
    checkPositions(
        "func f() { if getter(switch: x), let y = x as! T/ { try! ok() }; try! after() }\n",
        &[(1, 53), (1, 66)],
        &[(1, 44)],
        &[],
    );
}

#[test]
fn aNonbreakingSpaceSeparatesTokensAndPreservesTheColumn() {
    checkPositions("x\u{a0}as! T\n", &[], &[(1, 4)], &[]);
    checkPositions("x as\u{a0}! T\n", &[], &[], &[]);
    checkPositions("try\u{a0}! run()\n", &[], &[], &[]);
    checkPositions("x\u{a0}\u{a0}as! T\n", &[], &[(1, 6)], &[]);
    checkPositions("x as T\u{a0}/ try! f()\n", &[(1, 11)], &[], &[]);
    checkPositions("obj.\u{a0}try!\n", &[], &[], &[]);
    checkPositions("x\u{a0}\r\nas! T\n", &[], &[(2, 1)], &[]);
    checkPositions("x\u{a0}as! T\n", &[], &[(1, 4)], &[]);
}

#[test]
fn aRecoveredScalarCanKeepTheBangOrSlashAttached() {
    for gap in [
        "\u{2003}", "\u{1680}", "\u{202f}", "\u{3000}", "\u{fffc}", "\u{2003}",
    ] {
        checkPositions(&format!("x as{gap}! T\n"), &[], &[(1, 3)], &[]);
        checkPositions(&format!("try{gap}! run()\n"), &[(1, 1)], &[], &[]);
        checkPositions(&format!("x as T{gap}/ try! f()\n"), &[], &[], &[]);
        checkPositions(&format!("x as{gap} ! T\n"), &[], &[], &[]);
        checkPositions(&format!("x as T{gap} / try! f()\n"), &[(1, 13)], &[], &[]);
        checkPositions(&format!("obj.{gap}fallthrough\n"), &[], &[], &[]);
        checkPositions(&format!("x{gap}as! T\n"), &[], &[(1, 5)], &[]);
    }
    checkPositions("x \u{feff}as! T\n", &[], &[(1, 6)], &[]);
    checkPositions("try \u{feff}! run()\n", &[(1, 1)], &[], &[]);
    checkPositions("try \u{feff} ! run()\n", &[], &[], &[]);
    checkPositions("x\u{200b}as! T\n", &[], &[], &[]);
    checkPositions("x\u{a0}as! T\n", &[], &[(1, 4)], &[]);
}

#[test]
fn separatorsPreserveByteColumnsAndLintJSONLocations() {
    for (input, line, row) in [
        (
            "x\u{a0}as! T\n",
            "A:1:4: error: Force Cast Violation: Force casts should be avoided (force_cast)\n",
            r#"{"file":"A","line":1,"reason":"Force casts should be avoided","rule_id":"force_cast","character":3,"severity":"Error","type":"Force Cast"}"#,
        ),
        ("x as\u{a0}! T\n", "", ""),
        (
            "x\u{a0}\r\nas! T\n",
            "A:2:1: error: Force Cast Violation: Force casts should be avoided (force_cast)\n",
            r#"{"file":"A","line":3,"reason":"Force casts should be avoided","rule_id":"force_cast","character":1,"severity":"Error","type":"Force Cast"}"#,
        ),
        ("x\u{200b}as! T\n", "", ""),
        (
            "x\u{2003}as! T\n",
            "A:1:5: error: Force Cast Violation: Force casts should be avoided (force_cast)\n",
            r#"{"file":"A","line":1,"reason":"Force casts should be avoided","rule_id":"force_cast","character":3,"severity":"Error","type":"Force Cast"}"#,
        ),
    ] {
        let files = Files::new(&[("A", input)], Some("A"));
        let status = if row.is_empty() { 0 } else { 2 };
        assert_eq!(
            selected(&files, &["check", "--rule", "lint/forceCast", "A"]),
            (status, line.into(), String::new())
        );
        assert_eq!(
            selected(
                &files,
                &[
                    "check",
                    "--reporter",
                    "json",
                    "--rule",
                    "lint/forceCast",
                    "A"
                ]
            ),
            (status, format!("[{row}]\n"), String::new())
        );
        assert_eq!(
            selected(&files, &["fix", "--rule", "lint/forceCast", "A"]),
            (0, String::new(), String::new())
        );
        assert_eq!(files.contents("A"), input);
        assert_eq!(files.calls(), ["read A"; 3]);
    }
}

#[test]
fn aCombiningMarkCanStartARecoveredNameButCannotExposeAKeyword() {
    for (mark, next, afterBang) in [
        ("\u{301}", 12, 16),
        ("\u{1dc0}", 13, 17),
        ("\u{20d0}", 13, 17),
        ("\u{fe20}", 13, 17),
        ("\u{301}\u{300}", 14, 18),
        ("\u{301}", 12, 16),
    ] {
        checkPositions(&format!("x {mark}as! T\n"), &[], &[], &[]);
        checkPositions(&format!("try {mark}! run()\n"), &[], &[], &[]);
        checkPositions(&format!("x; {mark}try! f()\n"), &[], &[], &[]);
        checkPositions(
            &format!("switch a {{case 1: {mark}fallthrough\ndefault: break}}\n"),
            &[],
            &[],
            &[],
        );
        checkPositions(
            &format!("x {mark}as! T; try! z()\n"),
            &[(1, next)],
            &[],
            &[],
        );
        checkPositions(
            &format!("try {mark}! run(); try! z()\n"),
            &[(1, afterBang)],
            &[],
            &[],
        );
        checkPositions(
            &format!("return {mark}/ try! f()\n"),
            &[(1, next)],
            &[],
            &[],
        );
        checkPositions(
            &format!("x as T {mark}/ try! f()\n"),
            &[(1, next)],
            &[],
            &[],
        );
        checkPositions(&format!("x as T{mark}/ try! f()\n"), &[], &[], &[]);
    }
    checkPositions("try \u{2003}! run()\n", &[(1, 1)], &[], &[]);
    checkPositions("try \u{301}! run()\n", &[], &[], &[]);
    checkPositions("x; \u{301} try! f()\n", &[(1, 7)], &[], &[]);
    checkPositions("obj.\u{301}try! f()\n", &[(1, 7)], &[], &[]);
    checkPositions("obj. \u{301}try! f()\n", &[], &[], &[]);
}
