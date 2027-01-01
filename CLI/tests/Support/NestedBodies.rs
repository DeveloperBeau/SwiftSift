use super::checkPositions;

#[test]
fn aConditionClosureLeavesTheBodyAndItsNextClauseVisible() {
    checkPositions(
        "func f() { do { g() } catch let e where k.map { $0 } { h() } catch where/z/ { try! b() }; try! c() }\n",
        &[(1, 79), (1, 91)],
        &[],
        &[],
    );
    for gap in [" ", " /* */ ", "\n", " /* \n */ "] {
        let line = if gap.contains('\n') { 3 } else { 2 };
        checkPositions(
            &format!(
                "func f() {{ let v = if k.map {{ $0 }}{gap}{{ a }} else if y {{ b }} else {{ g() }}\nas! T ?? try! b(); try! z() }}\n"
            ),
            &[(line, 10), (line, 20)],
            &[(line, 1)],
            &[],
        );
        checkPositions(
            &format!("func f() {{ if k.map {{ $0 }}{gap}{{ g() }}\n+ try! m(); try! c() }}\n"),
            &[(line, 13)],
            &[],
            &[],
        );
    }
}

#[test]
fn aFinishedBodyCannotOwnTheNextClosure() {
    for head in [
        "if a { g() } else { g() }",
        "guard ok else { g() }",
        "if k.map { $0 } { g() }",
        "do { g() } catch { g() }",
        "do { g() } catch where k.map { $0 } { g() }",
    ] {
        checkPositions(
            &format!("func f() {{ {head}\n+ try! m(); try! c() }}\n"),
            &[(2, 13)],
            &[],
            &[],
        );
        checkPositions(
            &format!("func f() {{ {head}\n{{ h() }}\n+ try! m(); try! c() }}\n"),
            &[(3, 3), (3, 13)],
            &[],
            &[],
        );
    }
    checkPositions(
        "func f() { switch a { case .a: g() } { g() }\n+ try! m(); try! c() }\n",
        &[(2, 3), (2, 13)],
        &[],
        &[],
    );
}

#[test]
fn aCatchCanStartItsPatternOnTheFollowingLine() {
    for gap in ["\n", "\r", "\r\n"] {
        for binding in ["let", "var"] {
            checkPositions(
                &format!(
                    "func f() {{ do {{ g() }} catch{gap}{binding} e where/x/ {{ try! b() }}; try! c() }}\n"
                ),
                &[(2, 18), (2, 30)],
                &[],
                &[],
            );
        }
    }
}

#[test]
fn aClosureLiteralInACatchConditionCannotEndTheCatch() {
    checkPositions(
        "func f() {\n    do {\n        g()\n    } catch where ok && { 1 }\n        is () -> Int {\n        try! b()\n    }\n}\n",
        &[(6, 9)],
        &[],
        &[],
    );
    for prefix in [
        "where",
        "where ok &&",
        "where try",
        "where await",
        "where p ? a :",
    ] {
        checkPositions(
            &format!(
                "func f() {{ do {{ g() }} catch {prefix} {{ true }}\n as! Bool {{ try! b() }} }}\n"
            ),
            &[(2, 13)],
            &[(2, 2)],
            &[],
        );
    }
    checkPositions(
        "func f() { do { g() } catch where p ? { 1 }\n : nil != nil, let e where/y/ { try! b() } }\n",
        &[(2, 33)],
        &[],
        &[],
    );
}

#[test]
fn onlyAValueColonAllowsAnInfixAfterTheConditional() {
    for conditional in [
        "if a { 1 } else { 2 }",
        "switch a { default: 1 }",
        "if k.map { $0 } { 1 } else { 2 }",
        "switch a { case .a: 1; default: 2 }",
    ] {
        for (start, end) in [
            ("call(value: ", ")"),
            ("obj[index: ", "]"),
            ("let d = [k: ", "]"),
            ("let v = p ? 1 : ", ""),
            ("call(x: p ? u : ", ")"),
        ] {
            for newline in ["\n", "\r", "\r\n"] {
                checkPositions(
                    &format!("{start}{conditional}{newline}+ try! m(){end}\n"),
                    &[(2, 3)],
                    &[],
                    &[],
                );
                checkPositions(
                    &format!("{start}{conditional}{newline}as! T ?? try! m(){end}\n"),
                    &[(2, 10)],
                    &[(2, 1)],
                    &[],
                );
            }
        }
        checkPositions(
            &format!("let v = \"\"\"\n\\(label: {conditional}\n+ try! m())\n\"\"\"\n"),
            &[(3, 3)],
            &[],
            &[],
        );
        for (start, end) in [
            ("label: ", ""),
            ("switch c { default: ", " }"),
            ("switch c { case .x: ", "; default: break }"),
        ] {
            checkPositions(
                &format!("{start}{conditional}\n+ try! m(){end}\n"),
                &[],
                &[],
                &[],
            );
        }
    }
}

#[test]
fn aConditionalOperandCanFollowAPrefixOrAnotherCondition() {
    for conditional in ["if a { 1 } else { 2 }", "switch a { default: 1 }"] {
        for start in ["let v = consume ", "yield ", "return ", "let v = try? "] {
            checkPositions(
                &format!("{start}{conditional}\n+ try! m()\n"),
                &[(2, 3)],
                &[],
                &[],
            );
        }
        checkPositions(
            &format!("if {conditional}\n+ try! m() {{ g() }}\n"),
            &[(2, 3)],
            &[],
            &[],
        );
        for prefix in ["yield", "consume", "other.consume"] {
            checkPositions(
                &format!("{prefix}\n{conditional}\n+ try! m()\n"),
                &[],
                &[],
                &[],
            );
        }
    }
}

#[test]
fn anOuterQuestionSurvivesTheConditionalAndKeepsLaterStatements() {
    checkPositions(
        "func f() {\n    let v = flag ? switch a { default: 1 }\n        : try! b()\n    try! c()\n    let w = try! d()\n}\n",
        &[(3, 11), (4, 5), (5, 13)],
        &[],
        &[],
    );
    for conditional in [
        "if a { 1 } else { 2 }",
        "switch a { }",
        "switch a { @unknown default: 1 }",
        "switch a { case .a: 1; default: 2 }",
    ] {
        for newline in ["\n", "\r", "\r\n"] {
            checkPositions(
                &format!(
                    "let v = p ? {conditional}{newline}: try! b(){newline}try! c(){newline}let w = try! d()\n"
                ),
                &[(2, 3), (3, 1), (4, 9)],
                &[],
                &[],
            );
        }
    }
}

#[test]
fn aNestedConditionalReturnsToTheEnclosingCondition() {
    checkPositions(
        "func f() { if p ? q ? if a { 1 } else { 2 }\n : 3 : 4, case/y/ = v { try! b() } }\n",
        &[(2, 25)],
        &[],
        &[],
    );
    for conditional in [
        "if a { 1 } else { 2 }",
        "switch a { default: 1 }",
        "if k.map { $0 } { 1 } else { 2 }",
    ] {
        for start in ["if", "while"] {
            checkPositions(
                &format!(
                    "{start} p ? {conditional}\n+ try! m()\n: y, case/y/ = v {{ try! b() }}\n"
                ),
                &[(2, 3), (3, 20)],
                &[],
                &[],
            );
        }
    }
}

#[test]
fn aRecoveredBodyRetainsItsValueRole() {
    checkPositions(
        "func f() { if x as! T/ { g() }\n+ try! q(); try! w() }\n",
        &[(2, 13)],
        &[(1, 17)],
        &[],
    );
    for (prefix, cast, tries) in [
        ("", 17, &[(2, 20)][..]),
        ("let a = ", 25, &[(2, 10), (2, 20)][..]),
    ] {
        checkPositions(
            &format!(
                "func f() {{ {prefix}if x as! T/ {{ x() }} else if c {{ y() }} else {{ z() }}\nas! T ?? try! q(); try! w() }}\n"
            ),
            tries,
            &[(1, cast), (2, 1)],
            &[],
        );
    }
}

#[test]
fn resumingAnInnerBodyKeepsTheQuestionInItsOuterCondition() {
    for (inner, column) in [
        ("if x as! T/ { x() } else { y() }", 24),
        ("switch x as! T/ { default: y() }", 28),
    ] {
        checkPositions(
            &format!("func f() {{ if p ? {inner}\n: y, case/y/ = v {{ try! b() }} }}\n"),
            &[(2, 20)],
            &[(1, column)],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ if p ? {inner}\n+ try! m()\n: y, case/y/ = v {{ try! b() }} }}\n"
            ),
            &[(2, 3), (3, 20)],
            &[(1, column)],
            &[],
        );
    }
}

#[test]
fn aClosureSignatureAndALoopGiveInDifferentRoles() {
    for statement in [
        "if a { g() }",
        "switch a { default: 1 }",
        "switch a { case .a: 1 }",
        "if a { g() } else { h() }",
    ] {
        for gap in ["\n", "\r", "\r\n", "/*x*/\n"] {
            for signature in ["", "x in ", "(x: Int) in "] {
                checkPositions(
                    &format!(
                        "func f() {{ let v = k.map {{ {signature}{statement}{gap}+ try! m() }}; try! c() }}\n"
                    ),
                    &[(2, 15)],
                    &[],
                    &[],
                );
                checkPositions(
                    &format!(
                        "func f() {{ let v = k.map {{ {signature}{statement}{gap}as! T ?? try! m() }}; try! c() }}\n"
                    ),
                    &[(2, 22)],
                    &[(2, 1)],
                    &[],
                );
            }
            checkPositions(
                &format!(
                    "func f() {{ for x in {statement}{gap}+ try! m() {{ try! next() }}; try! c() }}\n"
                ),
                &[(2, 3), (2, 14), (2, 29)],
                &[],
                &[],
            );
            checkPositions(
                &format!(
                    "func f() {{ for x in list.map {{ x in {statement}{gap}+ try! m() }} {{ try! next() }}; try! c() }}\n"
                ),
                &[(2, 16), (2, 31)],
                &[],
                &[],
            );
        }
    }
}

#[test]
fn anOuterQuestionDoesNotBelongToTheSwitchSubject() {
    for value in ["", "default: 1", "@unknown default: 1", "case .a: 1"] {
        for head in ["if", "while"] {
            for gap in ["\n", "\r", "\r\n"] {
                checkPositions(
                    &format!(
                        "func f() {{ {head} p ? switch a {{ {value} }}{gap}+ try! m(){gap}: y, case/y/ = v {{ try! b() }} }}\n"
                    ),
                    &[(2, 3), (3, 20)],
                    &[],
                    &[],
                );
            }
        }
    }
}

#[test]
fn onlyAnInitialCaseOrDirectiveConfirmsASwitchBody() {
    for value in ["", "default: 1", "@unknown default: 1", "x in x"] {
        checkPositions(
            &format!("func f() {{ switch a {{ {value} }} {{ g() }}\n+ try! m(); try! c() }}\n"),
            &[(2, 13)],
            &[],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ let v = switch a {{ {value} }} + 1\n_ = a as! T/ {{ try! z() }} }}\n"
            ),
            &[(2, 16)],
            &[],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ let v = switch a {{ {value} }}\n+ 1\n_ = a as! T/ {{ try! z() }} }}\n"
            ),
            &[],
            &[(3, 7)],
            &[],
        );
    }
    for value in ["case .a: 1", "default: 1", "@unknown default: 1"] {
        checkPositions(
            &format!(
                "func f() {{ switch a {{\n#if X\n{value}\n#endif\n}}\n{{ g() }}\n+ try! m(); try! c() }}\n"
            ),
            &[(7, 3), (7, 13)],
            &[],
            &[],
        );
    }
}

#[test]
fn aSameLineAccessorCannotContinueAnInitializer() {
    checkPositions(
        "func f() { let v = switch a { case .a: 1 } { g() }\n+ try! m(); try! c() }\n",
        &[(2, 13)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = switch a { case .a: 1 }\n{ g() }\n+ try! m(); try! c() }\n",
        &[(3, 3), (3, 13)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = switch a { @unknown default: 1 } { g() }\n+ try! m(); try! c() }\n",
        &[(2, 3), (2, 13)],
        &[],
        &[],
    );
}

#[test]
fn aPostfixSlashCanEndACompleteConditionalBeforeItsOperand() {
    checkPositions(
        "func f() { let v = if a { g() } else { h() }/ (try! m()); try! w() }\n",
        &[(1, 59)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = if a { g() } else { h() } / (try! m()); try! w() }\n",
        &[(1, 49), (1, 60)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if a { g() } else { h() } + try! m(); try! w() }\n",
        &[(1, 50)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if a { g() } else { h() } +try! m(); try! w() }\n",
        &[(1, 39), (1, 49)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if a { g() } else { h() } as! T ?? try! m(); try! w() }\n",
        &[(1, 57)],
        &[(1, 38)],
        &[],
    );
    checkPositions(
        "func f() { for x in if a { g() } else { h() }/ (try! m()) { try! next() }; try! c() }\n",
        &[(1, 61), (1, 76)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { do { h() }/ (try! m()); try! w() }\n",
        &[(1, 36)],
        &[],
        &[],
    );
}

#[test]
fn aSwitchSubjectCanTakeACallOrSubscriptAfterAPostfixOperator() {
    for item in ["(try! a())", "[try! b()]"] {
        checkPositions(
            &format!("func f() {{ switch a {{ default: 1 }}/ {item}; try! z() }}\n"),
            &[(1, 38)],
            &[],
            &[],
        );
    }
    checkPositions(
        "func f() { switch a { default: 1 }/ f(try! b()); try! z() }\n",
        &[],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch a { default: 1 }/ (try! b()) { try! c() }; try! z() }\n",
        &[(1, 38), (1, 50), (1, 62)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch a { default: 1 }/ y as! T { try! b() }; try! z() }\n",
        &[(1, 47), (1, 59)],
        &[],
        &[],
    );
}

#[test]
fn theRealBodyRetiresAContinuedSwitchSubject() {
    checkPositions(
        "func f() { switch a { default: 1 } + 1 { case .a: g() }\n_ = a as! T/ { try! z() }; try! u() }\n",
        &[(2, 28)],
        &[(2, 7)],
        &[],
    );
    checkPositions(
        "let v = switch a { default: 1 }(c as! T/ , { try! z() }); try! w()\n",
        &[(1, 46), (1, 59)],
        &[(1, 35)],
        &[],
    );
}

#[test]
fn aCommaOrWhereClauseCannotExtendASwitchSubject() {
    for gap in ["", " ", "\n", "\r", "\r\n", "/*c*/", "/*\n*/"] {
        for block in ["default: 1", "@unknown default: 1", "x in x"] {
            for operation in ["", " + 1", ".b"] {
                checkPositions(
                    &format!(
                        "func f() {{ let v = switch a {{ {block} }}{operation}{gap}, w = try! b(); try! z() }}\n"
                    ),
                    &[],
                    &[],
                    &[],
                );
            }
        }
    }
    checkPositions(
        "func f() { for x in switch a { default: 1 } where try! b() { try! c() } }\n",
        &[(1, 62)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { for x in switch a { default: 1 }\nwhere try! b() { try! c() } }\n",
        &[(2, 18)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { for x in switch a { default: 1 } + 1 where try! b() { try! c() } }\n",
        &[(1, 66)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = switch a { case .a: 1 }, w = try! b(); try! z() }\n",
        &[(1, 49), (1, 59)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { for x in switch a { case .a: 1 } where try! b() { try! c() } }\n",
        &[(1, 51), (1, 62)],
        &[],
        &[],
    );
}

#[test]
fn aSubjectColonMatchesOnlyTheQuestionInsideTheSwitch() {
    checkPositions(
        "func f() { let v = p ? switch a { default: 1 } : try! b(); try! c() }\n",
        &[],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = p ? switch a { default: 1 }\n: try! b(); try! c() }\n",
        &[(2, 3), (2, 13)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = p ? switch a { case .a: 1 } : try! b(); try! c() }\n",
        &[(1, 50), (1, 60)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = switch p ? a.map { $0 } : try! b() { case .a: try! z() } }\n",
        &[(1, 46), (1, 66)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = switch p ? a.map { $0 } where try! t() : try! b() { case .a: try! z() } }\n",
        &[(1, 61), (1, 81)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = switch a { default: 1 } ? try! b() : try! c(); try! z() }\n",
        &[(1, 46), (1, 57)],
        &[],
        &[],
    );
}

#[test]
fn aMissingBodyCanCrossAnArgumentButKeepsTheNextFunction() {
    for expression in [
        "foo(switch a { default: 1 }, try! b())",
        "[switch a { default: 1 } : try! b()]",
        "\"\\(switch a { default: 1 }, try! b())\"",
        "\"\\(switch a { default: 1 } + 1)\"",
    ] {
        checkPositions(
            &format!("func f() {{ let v = {expression}; try! z() }}\nfunc g() {{ try! h() }}\n"),
            &[(2, 12)],
            &[],
            &[],
        );
    }
    checkPositions(
        "func f() { let v = p ? \"\\(switch a { default: 1 }, try! b())\" : try! q(); try! z() }\nfunc g() { try! h() }\n",
        &[(2, 12)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch switch a { default: 1 } where try! b() { case .a: try! c() }; try! z() }\n",
        &[(1, 69)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch switch a { case .a: 1 } where try! b() { case .a: try! c() }; try! z() }\n",
        &[(1, 69), (1, 81)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch switch a { case .a: 1 } { case .b: try! c() }; try! z() }\n",
        &[(1, 54), (1, 66)],
        &[],
        &[],
    );
}

#[test]
fn aFileScopeSwitchNeedsABraceBeforeTheNextDeclaration() {
    checkPositions(
        "let v = switch a { default: 1 }, w = try! b(); try! z()\n",
        &[(1, 38), (1, 48)],
        &[],
        &[],
    );
    checkPositions(
        "let v = switch a { default: 1 } where try! b(); try! z()\n",
        &[(1, 49)],
        &[],
        &[],
    );
    checkPositions(
        "let v = switch a { default: 1 } + 1, w = try! b(); try! z()\n",
        &[(1, 42), (1, 52)],
        &[],
        &[],
    );
    checkPositions(
        "let v = switch a { default: 1 }, w = try! b() { try! c() }; try! z()\n",
        &[(1, 49), (1, 61)],
        &[],
        &[],
    );
    checkPositions(
        "let v = switch a { default: 1 }, w = try! b(); func f() { try! z() }\n",
        &[(1, 38), (1, 59)],
        &[],
        &[],
    );
    checkPositions(
        "let v = switch a { default: 1 }, w = try! b(); print(\"}\"); try! z()\n",
        &[(1, 38), (1, 60)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { let v = switch a { default: 1 }, w = try! b();\nreturn try! z() }\nfunc g() { try! h() }\n",
        &[(3, 12)],
        &[],
        &[],
    );
}

#[test]
fn onlyCallCapableSubjectsCanGiveTheFirstBraceToAClosure() {
    checkSubjects(&[
        ("false", false),
        ("true", false),
        ("nil", false),
        ("7", false),
        ("0x10", false),
        ("\"s\"", false),
        ("/p/", false),
        ("#/pat/#", false),
        ("\\T.x", false),
        ("\\A<B<C>>.d", false),
        ("\\T.x?.as", false),
        ("\\T.x!.is", false),
        ("\\T.x?", false),
        ("\\A.B[0].d", false),
        ("a as T", false),
        ("a is T", false),
        ("a is A<B<C>>", false),
        ("a is [Int]", false),
        ("a + 1", false),
        ("x.true", true),
        ("x.false", true),
        ("x.nil", true),
        ("x.0", true),
        ("x/1/", true),
        ("(true)", true),
        ("x", true),
        ("foo()", true),
        ("A<B<C>>", true),
        ("a as T + b", true),
        ("(a is T)", true),
        ("\\T.x < y", true),
        ("\\T.x > y", true),
        ("\\T.x + y", true),
        ("\\T.x ? a : b", true),
        ("a.is", true),
        ("a.as", true),
        ("\\T.x ?? y", false),
        ("\\T.x ?! y", false),
        ("\\T.x !! y", false),
        ("\\T.x !? y", false),
        ("\\T.x ??= v", true),
        ("[a]", true),
        ("[a: b]", true),
        ("[]", true),
        ("[:]", true),
        ("x[0]", true),
        ("[T]()", true),
        ("[a][0]", true),
        ("(a, b)", true),
        ("a ?? y", true),
        ("(\\T.x) ?? y", true),
    ]);
}

#[test]
fn aGenericKeyPathKeepsItsArgumentsUntilTheFinalAngle() {
    checkSubjects(&[
        ("\\Dictionary<String, Int>.count", false),
        ("\\Box<P & Q>.value", false),
        ("\\Box<~Copyable>.value", false),
        ("\\T.x()", false),
        ("\\Box<A<B>&C>.value", false),
        ("\\Box<A<B<C>>&D>.value", false),
        ("\\Box<A<B<C>>&D>.value + y", true),
        ("\\Box<A<B>&C>.value < other", true),
        ("\\Box<A<B>&C>.value > other", true),
        ("\\Box<P & ~Q>.a", false),
        ("\\T.x<Y, Z>", false),
        ("\\T.x< ~P>", false),
        ("\\T.x<~P>", true),
        ("\\T.x<A<~Copyable>>", true),
        ("\\T.x <P, Q>", false),
        ("\\T.x<T>&y", true),
        ("\\T.x<T> ?? next", true),
        ("\\T.x < y > z", true),
        ("\\T.x<y", true),
        ("\\Box <P, Q>.a", false),
        ("\\T.x<P & Q>", false),
        ("\\Box<(P)->Q>.a", false),
        ("\\T.x<T>[0]", false),
        ("\\T.x<A<B>,C>?.a", false),
        ("\\T.x<A<B>,C>.as", false),
        ("\\T.x<A<B>,C>.is", false),
        ("\\T.x<Y> + next", true),
        ("\\Box<P & Q>.a + x", true),
        ("\\Box<A<B>&C>.a ? y : z", true),
        ("\\Box<A<B>&C>.a && y", true),
        ("\\Box<A<B>&C>.a as? T ?? y", true),
        ("a < \\Box<P, Q>.a", false),
    ]);
}

#[test]
fn aPrefixCanTouchTheOpeningSlashOfAPattern() {
    checkSubjects(&[
        ("!/p/", false),
        ("~/abc/", false),
        ("+/abc/", false),
        ("-/1/", false),
        ("!!/p/", false),
        ("x + !/a/", false),
        ("!/p/.count", true),
        ("/p/.count", true),
        ("!#/x/#", false),
        ("x/1/2", false),
        ("a!/1/", true),
        ("x+/a/", true),
        ("a + /p/", false),
        ("x.0/1/", true),
        ("a /1/", false),
        ("/y/[1]", true),
        ("/p/ + x", true),
        ("x / /a/", false),
        ("a/1/", true),
    ]);
}

#[test]
fn theFirstTypeArgumentDoesNotChangeTheSwitchBody() {
    checkSubjects(&[
        ("a as Box<~Copyable>", false),
        ("a is Box<~Copyable>", false),
        ("a as Box<A<~Copyable>>", false),
        ("a is Box<A<~Copyable>>", false),
        ("a as Vector<-1, Int>", false),
        ("a is Vector<-1, Int>", false),
        ("a as Box<~P>.Value", false),
        ("a is Box<A<-1>>", false),
        ("\\Vector<-1, Int>.count", false),
        ("\\T.x<-1>", false),
        ("\\T.x<A<-1>>", false),
        ("\\T.x < a && b > (c)", true),
        ("\\T.x < a && b > [c]", true),
        ("\\T.x < a * b > (c)", true),
        ("\\T.x < a > (c)", false),
        ("\\T.x < a > [c]", false),
        ("\\Vector< -1, Int>.count", false),
        ("\\Box<P & ~Q>.value", false),
        ("\\Box<~P & Q>.value", false),
        ("a as? Box<~P> ?? y", true),
        ("a as? Box<-2> ?? y", true),
        ("a as? Box<~P> + y", true),
    ]);
}

#[test]
fn aMinusOnlySignsAnIntegerInATypeArgument() {
    checkSubjects(&[
        ("\\T.x < a - b > (c)", true),
        ("\\T.x < a - 1 > (c)", true),
        ("\\T.x < a & b > (c)", false),
        ("\\T.x < a ~ b > (c)", true),
        ("\\T.x <- a > (c)", true),
        ("\\T.x < -z > (c)", true),
        ("\\T.x < -1 > (c)", false),
        ("\\T.x<-1>", false),
        ("\\T.x < Vector<1, -2> > [x]", false),
        ("\\Vector<T, -1>.x", false),
        ("\\Vector<-0xFEE, Int>.x", false),
        ("\\Vector<0xbeef, Int>.x", false),
        ("\\Vector<0b1010, Int>.x", false),
        ("\\Vector<0o777, Int>.x", false),
        ("\\T.x < -2.5 > (c)", true),
        ("\\T.x < -1e2 > (c)", true),
        ("\\T.x < 1E3 > (c)", true),
        ("\\T.x < 0x1p2 > (c)", true),
        ("\\T.x < 0x1P2 > (c)", true),
        ("\\T.x < 0.25 > (c)", true),
        ("\\T.x < x.0 > (c)", true),
        ("\\T.x < T?? > [x]", false),
        ("\\T.x < a ?? b > (c)", true),
        ("\\T.x < a ?? 1 > (c)", true),
        ("\\T.x < a - b > (c)", true),
    ]);
}

#[test]
fn aTupleOrCollectionTypeCanContainGenericArguments() {
    checkSubjects(&[
        ("\\Box<(T, U)>.x", false),
        ("\\T.x < (1) > (c)", true),
        ("\\T.x < (a - b) > (c)", true),
        ("\\T.x < (a + b) > (c)", true),
        ("\\T.x < (a as T) > (c)", true),
        ("\\T.x < [a,b] > (c)", true),
        ("\\T.x < [x:y, z:w] > (c)", true),
        ("\\T.x < [] > (c)", true),
        ("\\T.x < [:] > (c)", true),
        ("\\T.x < x[1] > (c)", true),
        ("\\T.x < x() > (c)", true),
        ("\\T.x < x<T>() > (c)", true),
        ("\\Box<[K: V]>.x", false),
        ("\\Box<[Vector<1, T>]>.x", false),
        ("\\Box<[Map<K, V>: [Int]]>.x", false),
        ("\\Box<(T...) -> U>.x", false),
        ("\\Box<() throws(T) -> U>.x", false),
        ("\\Box<(T, U)>.x", false),
    ]);
}

#[test]
fn aTypeArgumentCanStartWithAnAttributeOrSuppressedConstraint() {
    checkSubjects(&[
        ("\\Box<@A ~P>.x", false),
        ("\\Box<@A() ~P>.x", false),
        ("\\Box<@A(T) ~Q>.x", false),
        ("\\Box<@A(x() + 1) ~Q>.x", false),
        ("\\Box<@A.B<T>(x) ~P>.x", false),
        ("\\Box<@A<@B T>(x + y) ~P>.x", false),
        ("\\Box<X<T>& ~Q>.x", false),
        ("\\Box<T & ~P>.x", false),
        ("\\Box<@Sendable () -> ~P>.x", false),
        ("\\Box<(~P) -> U>.x", false),
        ("\\Box<~P>.x", false),
        ("\\T.x < a ~ b > (c)", true),
        ("\\T.x < some > (c)", true),
        ("\\T.x < any > (c)", true),
        ("\\T.x < each > (c)", true),
        ("\\T.x < super > (c)", true),
        ("\\T.x < await a > (c)", true),
        ("\\T.x < copy a > (c)", true),
        ("\\T.x < consume a > (c)", true),
        ("\\Box<any P>.x", false),
        ("\\Box<each T>.x", false),
        ("\\Box<some ~P>.x", false),
        ("\\Box<@A ~P>.x", false),
    ]);
}

#[test]
fn aComparisonCanKeepTheRealSwitchBodyAfterAClosure() {
    for subject in [
        "\\T.x < a - b > (c)",
        "\\T.x < a - 1 > (c)",
        "\\T.x < a ~ b > (c)",
    ] {
        checkPositions(
            &format!(
                "func f() {{ switch {subject} {{ $0 }} + 1 {{ case .a: try! ok() }}; try! u() }}\n"
            ),
            &[(1, 60), (1, 73)],
            &[],
            &[],
        );
    }
    checkPositions(
        "func f() { switch \\T.x < a & b > (c) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 73)],
        &[],
        &[],
    );
}

#[test]
fn aClosureAfterAPostfixOperatorCanStillPrecedeTheSwitchBody() {
    checkPositions(
        "func f() { switch foo { 1 }/ { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 52), (1, 65)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch foo { 1 }/\n { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(2, 24), (2, 37)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x<foo { 1 }> { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 57), (1, 70)],
        &[],
        &[],
    );
}

#[test]
fn aTypeModifierCanIntroduceAnArrayOrFunctionType() {
    checkSubjects(&[
        ("\\Box<nonisolated(nonsending) () async -> Void>.x", false),
        ("\\Box<(__owned [T]) -> U>.x", false),
        ("\\Box<(__shared (T, U)) -> V>.x", false),
        ("\\Box<_const [T]>.x", false),
        (
            "\\Box<(@Sendable nonisolated(nonsending) () async -> Void)>.x",
            false,
        ),
        ("\\T.x<nonisolated(nonsending) () async -> Void>", false),
        ("\\T.x < a.any() > (c)", true),
        ("\\T.x < __owned~P > (c)", true),
        ("\\T.x < a.__shared[T] > (c)", true),
        ("\\T.x < nonisolated(nonsending) > (c)", true),
        ("\\T.x < nonisolated (T,U) > (c)", true),
        ("\\T.x < foo.nonisolated(nonsending) > (c)", true),
        ("\\Box<~ [T]>.x", false),
        ("\\T.x < T<X>T > (c)", true),
        ("\\Box<nonisolated(nonsending) () async -> Void>.x", false),
    ]);
}

#[test]
fn anInlineArrayRequiresACountAndElementType() {
    checkSubjects(&[
        ("\\Box<[3 of Int]>.x", false),
        ("\\Box<[0x3 of Int]>.x", false),
        ("\\Box<[-1 of Int]>.x", false),
        ("\\Box<[3 of (Int, T)]>.x", false),
        ("\\Box<[3 of [T]]>.x", false),
        ("\\Box<[N of T]>.x", false),
        ("\\T.x < [3] > (c)", true),
        ("\\T.x < [-1] > (c)", true),
        ("\\T.x < [1,2] > (c)", true),
        ("\\T.x < of() > (c)", true),
        ("\\Box<[0 of Vector<1, Int>]>.x", false),
        ("\\Box<[3 of Int]>.x", false),
    ]);
}

#[test]
fn anOperandAfterTheFinalAngleCanAcceptAClosure() {
    checkSubjects(&[
        ("\\T.x < a > \"s\".count", true),
        ("\\T.x < a > 1.description", true),
        ("\\T.x < a > !y", true),
        ("\\T.x < a > #fileID", true),
        ("\\T.x < a > #/foo/#.count", true),
        ("\\T.x < a > [b]", false),
        ("\\T.x < a > (b)", false),
        ("\\T.x < a > true", false),
        ("\\T.x < a > \"s\"", false),
        ("\\T.x < a > !f()", true),
        ("\\T.x < a > (c)", false),
        ("\\T.x < a > 1", false),
        ("\\A<a> !!!.foo", false),
        ("\\T.x < a > !!foo", true),
        ("\\T.x<a> ! y", true),
        ("\\T.x < a > (b).c", false),
        ("\\T.x < a > \"s\".count", true),
    ]);
}

#[test]
fn aComparisonInsideAGroupCannotCloseAnOuterType() {
    checkSubjects(&[
        ("\\T.x < (a > (b))", true),
        ("\\T.x < (a > 1)", true),
        ("\\T.x < [a > 1]", true),
        ("\\T.x < (a > -1)", true),
        ("\\T.x < a < (b >> 1)", true),
        ("\\Box<[A<B,C>]>.x", false),
        ("\\Box<@A((foo > 1) ? 3 : 4) P>.x", false),
        ("\\T.x < (a > (b))", true),
    ]);
}

#[test]
fn aRangeOrImplicitMemberDoesNotStartAType() {
    checkSubjects(&[
        ("\\T.x < (a...b) > (c)", true),
        ("\\T.x < (...b) > (c)", true),
        ("\\T.x < .a > (c)", true),
        ("\\T.x < (a ? .b : .c) > (d)", true),
        ("\\T.x < (a ?? .b) > (d)", true),
        ("\\T.x < #file > (c)", true),
        ("\\Box<(T...) -> R>.x", false),
        ("\\Box<@A(.a) ~P>.x", false),
        ("\\Box<(T..., V) -> U>.x", false),
        ("\\T.x < (a ... b) > (c)", true),
        ("\\T.x < (...) > (c)", true),
        ("\\T.x < a ? .b : c > (c)", true),
        ("\\T.x < a ?? .b > (c)", true),
        ("\\T.x < &x > (c)", true),
        ("\\Box<@A(a ... b) T>.x", false),
        ("\\Box<@A(1) T>.x", false),
        ("\\T.x < (a ? .b : c) > (d)", true),
        ("\\T.x < (a ?? .b) > (d)", true),
        ("\\T.x < .a > (c)", true),
        ("\\Box<(T...) -> R>.x", false),
    ]);
}

#[test]
fn aTypeCanSupplyTheRightOperandWithoutACast() {
    checkSubjects(&[
        ("\\T.x < @A() [X]", false),
        ("\\T.x < @A(.foo) T", false),
        ("\\T.x < @A() [X] + b", true),
        ("\\T.x < @A() [X]", false),
    ]);
}

#[test]
fn aLineBreakBeforeAGroupEndsThePath() {
    checkPositions(
        "func f() { switch \\T.x < a >\n(b) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(2, 27), (2, 40)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < a >\n[x] { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(2, 27), (2, 40)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < a >/*\n*/(b) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(2, 29), (2, 42)],
        &[],
        &[],
    );
}

#[test]
fn aClosureOperandCanTakeAnotherClosureBeforeTheBody() {
    checkPositions(
        "func f() { switch x + { 1 } { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 51), (1, 64)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch a ? b : { 1 } { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 55), (1, 68)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch try! { 1 } { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 19), (1, 52), (1, 65)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch await { 1 } { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 53), (1, 66)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch x + { 1 } { 2 } { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 70)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch x.map { $0 } { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 67)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch x.map { $0 } + { 1 } { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 62), (1, 75)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch x.map { $0 } + { 1 } { 2 } { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 81)],
        &[],
        &[],
    );
}

#[test]
fn aGroupedComparisonKeepsTheRealCaseVisible() {
    checkPositions(
        "func f() { switch \\T.x < (a > 1) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 56), (1, 69)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < (a > (b)) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 58), (1, 71)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < a < (b >> 1) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 61), (1, 74)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < (a...b) > (c) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 62), (1, 75)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < (...b) > (c) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 61), (1, 74)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < .a > (c) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 57), (1, 70)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < (a ? .b : .c) > (d) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 68), (1, 81)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < #file > (c) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 60), (1, 73)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\Box<(T...) -> R>.x { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 74)],
        &[],
        &[],
    );
}

fn checkSubjects(subjects: &[(&str, bool)]) {
    for &(subject, acceptsClosure) in subjects {
        for (gap, line, column) in [
            (" ", 1, 49 + subject.len()),
            ("/*x*/", 1, 53 + subject.len()),
            ("\n", 2, 7),
            ("\r", 2, 7),
            ("\r\n", 2, 7),
            ("/*\n*/", 2, 9),
        ] {
            let outside = (line + 1, 12);
            let visible = [(line, column), (line, column + 10), outside];
            checkPositions(
                &format!(
                    "func f() {{ let v = switch {subject} {{ default: 1 }}{gap}, w = try! b(); try! z() }}\nfunc g() {{ try! h() }}\n"
                ),
                if acceptsClosure {
                    &visible[2..]
                } else {
                    &visible
                },
                &[],
                &[],
            );
        }
    }
}

#[test]
fn aStandaloneTypeSpecifierNeedsAType() {
    checkSubjects(&[
        ("any T", false),
        ("any(x)", true),
        ("any ~P", false),
        ("any [x]", true),
        ("inout T", false),
        ("inout (x)", false),
        ("inout [T]", false),
        ("value.any(x)", true),
        ("value.inout(x)", true),
        ("\\T.x < any T > (c)", false),
        ("\\T.x < T~U > (c)", true),
        ("\\T.x < a ~ b > (c)", true),
        ("any T", false),
    ]);
}

#[test]
fn aNonsendingSpecifierMustOwnTheFollowingType() {
    checkSubjects(&[
        ("nonisolated(nonsending)", true),
        ("nonisolated(nonsending) () async -> Void", false),
        ("nonisolated(nonsending) (1)", true),
        ("nonisolated(nonsending) (x)", false),
        ("nonisolated(nonsending) [T]", false),
        ("nonisolated(nonsending) [a,b]", true),
        ("nonisolated(nonsending) [3 of Int]", false),
        ("nonisolated(nonsending) (foo())", true),
        ("nonisolated(unsafe) ()", true),
        ("item.nonisolated(nonsending) (T)", true),
        ("nonisolated(nonsending)?.x", true),
        ("nonisolated(nonsending)!", true),
        ("nonisolated(nonsending)~Q", true),
        ("\\T.x < nonisolated(nonsending) () -> Void", false),
        ("\\T.x < @Sendable nonisolated(nonsending) (T) > (c)", true),
        ("\\T.x < @A nonisolated(nonsending) [T] > (c)", true),
        ("nonisolated(nonsending)", true),
        ("\\T.x<nonisolated(nonsending) (nonsending)>", false),
    ]);
}

#[test]
fn aStandaloneSpecifierOrCallCanPrecedeTheCase() {
    checkPositions(
        "func f() { switch any T { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 60)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch any(x) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 48), (1, 61)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch inout T { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 62)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch value.inout(x) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 56), (1, 69)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch nonisolated(nonsending) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 65), (1, 78)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch nonisolated(nonsending) () async -> Void { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 95)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch nonisolated(nonsending) [a,b] { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 71), (1, 84)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch item.nonisolated(nonsending) (T) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 74), (1, 87)],
        &[],
        &[],
    );
}

#[test]
fn aSpecifierInAGroupStillNeedsItsOwnType() {
    checkSubjects(&[
        ("\\T.x < (nonisolated(nonsending)) > (c)", true),
        ("\\T.x < [nonisolated(nonsending)] > (c)", true),
        ("\\T.x < (nonisolated(nonsending) (T)) > (c)", false),
        ("\\T.x < X<nonisolated(nonsending)> > (c)", true),
        ("\\T.x < nonisolated(nonsending) > (c)", true),
        ("\\T.x < nonisolated(nonsending) + a", true),
        ("\\T.x < nonisolated(nonsending) (nonsending) > (c)", false),
        ("\\T.x<nonisolated(nonsending) (nonsending)>", false),
        ("\\T.x < nonisolated(nonsending) [T] > (c)", false),
        ("\\T.x < nonisolated(nonsending) (T) > (c)", false),
        ("\\T.x < nonisolated(nonsending) (x()) > (c)", true),
        ("\\T.x < (nonisolated(nonsending)) > (c)", true),
    ]);
}

#[test]
fn aCommaCannotSupplyAMissingIsolationType() {
    checkSubjects(&[
        ("\\T.x < (nonisolated(nonsending), T) > (c)", true),
        ("\\T.x < (nonisolated(nonsending) T, T) > (c)", false),
        ("\\T.x < (T, nonisolated(nonsending), Q) > (c)", true),
        ("\\T.x < (nonisolated(nonsending), T) > (c)", true),
    ]);
}

#[test]
fn aFunctionResultCanBeFollowedByAComparison() {
    checkSubjects(&[
        ("nonisolated(nonsending) () -> Void < y", true),
        ("nonisolated(nonsending) T < y", false),
        ("\\T.x < nonisolated(nonsending) () async -> Void < y", true),
        ("nonisolated(nonsending) T<X>", false),
        ("nonisolated(nonsending) T<X>.Type", false),
        ("nonisolated(nonsending) (T) < y", true),
        ("nonisolated(nonsending) T < (y)", false),
        ("nonisolated(nonsending) T<A<B>> < x", true),
        ("nonisolated(nonsending) [(P)] < y", true),
        ("\\T.x < nonisolated(nonsending) (X)", false),
        ("\\T.x < nonisolated(nonsending) (X) < y", true),
        ("nonisolated(nonsending) T < y", false),
        ("nonisolated(nonsending) () -> Void < y", true),
    ]);
}

#[test]
fn aCompletedIsolationTypeCannotTakeMoreArguments() {
    checkSubjects(&[
        ("nonisolated(nonsending) (T) < y > .z", true),
        ("nonisolated(nonsending) [T] < y > .z", true),
        ("nonisolated(nonsending) T<X> < y > .z", true),
        ("nonisolated(nonsending) T? < y > .z", true),
        ("nonisolated(nonsending) T.Type < y > .z", true),
        ("nonisolated(nonsending) P & Q < y", false),
        ("nonisolated(nonsending) () async -> Void < y", true),
        ("nonisolated(nonsending) T < y", false),
        ("nonisolated(nonsending) T<X> < y", true),
        ("nonisolated(nonsending) (T) -> Array<T> < y", true),
        ("nonisolated(nonsending) [T] < y", true),
        ("nonisolated(nonsending) (T) < y", true),
        ("nonisolated(nonsending) T.Type < y", true),
        ("nonisolated(nonsending) T? < y", true),
        ("nonisolated(nonsending) (T) < y > (z)", true),
        ("nonisolated(nonsending) (T) < y > .z", true),
    ]);
}

#[test]
fn aComparisonAfterAnIsolationTypeLeavesTheRealCaseVisible() {
    checkPositions(
        "func f() { switch nonisolated(nonsending) () -> Void < y { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 80), (1, 93)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch nonisolated(nonsending) T < y { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 84)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < (nonisolated(nonsending), T) > (c) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 83), (1, 96)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < (nonisolated(nonsending) T, T) > (c) { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 98)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch nonisolated(nonsending) T<X>.Type { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 88)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch nonisolated(nonsending) T<A<B>> < x { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 77), (1, 90)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch \\T.x < nonisolated(nonsending) (X) < y { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 80), (1, 93)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch nonisolated(nonsending) (T) < y > .z { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 78), (1, 91)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch nonisolated(nonsending) T.Type < y > .z { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 81), (1, 94)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch nonisolated(nonsending) (T) -> Array<T> < y { $0 } + 1 { case .a: try! ok() }; try! u() }\n",
        &[(1, 85), (1, 98)],
        &[],
        &[],
    );
}
