use super::checkPositions;

pub(super) const Operators: &[&str] = &[
    ">", "<", ">=", "<=", "+", "-", "*", "/", "%", "==", "!=", "===", "!==", "&&", "||", "??",
    "&+", "...", "..<", "<<", ">>", "|", "&", "^", "~=", "+++", "<=>", "**", "⋆", "⊕", "??=", "+=",
    "=~", "!", "?",
];

#[test]
fn anInfixAfterAClosureKeepsTheConditionUntilItsBody() {
    for operator in Operators {
        let extra = operator.len() - 1;
        checkPositions(
            &format!(
                "func f() {{ if a.count {{ $0 }} {operator} 3, let b = c as! T/ {{ try! d() }}; try! e() }}\n"
            ),
            &[(1, 54 + extra), (1, 66 + extra)],
            &[(1, 45 + extra)],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ if a.count {{ $0 }} {operator} 3, case/y/ = v {{ try! d() }}; try! e() }}\n"
            ),
            &[(1, 49 + extra), (1, 61 + extra)],
            &[],
            &[],
        );
    }
    checkPositions(
        "func f() { if a { $0 } ? x : y, case/y/ = v { try! b() }; try! c() }\n",
        &[(1, 47), (1, 59)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { for x in xs.filter { $0 } where/try! y/ { try! b() } }\n",
        &[(1, 54)],
        &[],
        &[],
    );
}

#[test]
fn aSwitchAndItsCaseKeepSeparateHeadersAcrossClosures() {
    checkPositions(
        "func f() { switch xs.map { $0 } as! T/ { default: try! b() } }\n",
        &[(1, 51)],
        &[(1, 33)],
        &[],
    );
    checkPositions(
        "func f() { switch 1 + { 2 }() as! T/ { default: try! body() } }\n",
        &[(1, 49)],
        &[(1, 31)],
        &[],
    );
    checkPositions(
        "func f() { switch xs.map { $0 } as! T/ (try! a()) { default: try! b() } }\n",
        &[(1, 62)],
        &[(1, 33)],
        &[],
    );
    checkPositions(
        "func f() { switch v { case let x where a.contains { $0 == x }, .b where/y/: try! b(); default: try! c() } }\n",
        &[(1, 77), (1, 96)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch v { case let x where x == { 1 }() && x as! T/: try! b(); default: try! c() } }\n",
        &[(1, 66), (1, 85)],
        &[(1, 58)],
        &[],
    );
    checkPositions(
        "func f() { switch v { case .a where xs.contains { $0 } > 0 && y as! T/ : try! c(); default: try! b() } }\n",
        &[(1, 74), (1, 93)],
        &[(1, 65)],
        &[],
    );
}

#[test]
fn aCaseSeparatorDependsOnItsOwnGroupsAndLine() {
    for (pattern, tries) in [
        ("(a)", &[(1, 34), (1, 53)][..]),
        ("(a(b))", &[(1, 56)][..]),
        ("[a(b)]", &[(1, 37), (1, 56)][..]),
        ("[[a]]", &[(1, 55)][..]),
        ("try! k()", &[(1, 39), (1, 58)][..]),
        ("try! h(g())", &[(1, 61)][..]),
        ("{ try! x() }", &[(1, 62)][..]),
        ("x", &[(1, 32), (1, 51)][..]),
    ] {
        checkPositions(
            &format!(
                "func f() {{ switch v {{ case/{pattern}/: try! c(); default: try! b() }} }}\n"
            ),
            tries,
            &[],
            &[],
        );
    }
    for (gap, tries) in [
        (" ", &[(1, 33), (1, 52)][..]),
        ("\n", &[(2, 22)][..]),
        ("\r\n", &[(2, 22)][..]),
        (" /*\n*/ ", &[(2, 25)][..]),
        (" // a\n", &[(2, 22)][..]),
        (" /* c */ ", &[(1, 41), (1, 60)][..]),
    ] {
        checkPositions(
            &format!("func f() {{ switch v {{ case/x/{gap}: try! c(); default: try! b() }} }}\n"),
            tries,
            &[],
            &[],
        );
    }
    checkPositions(
        "func f() { switch v { case .a where x as! T/ ((try! x)) : try! c()\ncase .j: try! b() } }\n",
        &[(2, 10)],
        &[(1, 39)],
        &[],
    );
}

#[test]
fn resumingAtANewStatementEndsTheEarlierBinding() {
    for suffix in [
        " (b)",
        " (b);",
        " (b) /*c*/",
        " x as! T",
        " y",
        "",
        " (try! x())",
    ] {
        for gap in ["\n", "\r\n", "\r", " // c\n"] {
            checkPositions(
                &format!("let v = a as! T/{suffix}{gap}f(c as! T/ , {{ try! z() }}); try! w()\n"),
                &[(2, 29)],
                &[(1, 11), (2, 5)],
                &[],
            );
            checkPositions(
                &format!(
                    "let v = a as! T/{suffix}{gap}let v = f(c as! T/ , {{ try! z() }}); try! w()\n"
                ),
                &[(2, 24), (2, 37)],
                &[(1, 11), (2, 13)],
                &[],
            );
        }
    }
    checkPositions(
        "let x = a as! T/ (b) /*\n*/f(c as! T/ , { try! z() }); try! w()\n",
        &[(2, 31)],
        &[(1, 11), (2, 7)],
        &[],
    );
    checkPositions(
        "let x = a as! T/ (b)\n + f(c as! T/ , { try! z() }); try! w()\n",
        &[(2, 32)],
        &[(1, 11)],
        &[],
    );
    checkPositions(
        "let x = a as! T/ (b)\n +f(c as! T/ , { try! z() }); try! w()\n",
        &[(2, 31)],
        &[(1, 11), (2, 7)],
        &[],
    );
}

#[test]
fn aBindingAfterACompletedBodyStartsEvenWithoutASeparator() {
    for declaration in ["let", "var"] {
        checkPositions(
            &format!("if p {{ g() }} {declaration} v = f(a as! T/ , {{ try! z() }})\n"),
            &[(1, 37)],
            &[(1, 26)],
            &[],
        );
    }
    checkPositions(
        "if p { g() } f(a as! T/ , { try! z() })\n",
        &[],
        &[(1, 18)],
        &[],
    );
    checkPositions(
        "if p { g() } ; let v = f(a as! T/ , { try! z() })\n",
        &[(1, 39)],
        &[(1, 28)],
        &[],
    );
    checkPositions(
        "if p { g() } let v = f(a as! T/ , g(try! b()), { try! z() })\n",
        &[(1, 50)],
        &[(1, 26)],
        &[],
    );
}

#[test]
fn aLeadingInfixContinuesTheBindingButAPrefixStartsAnotherExpression() {
    for operator in Operators {
        let extra = operator.len() - 1;
        checkPositions(
            &format!("let v = a\n    {operator} f(b as! T/ , {{ try! z() }})\n"),
            &[(2, 22 + extra)],
            &[(2, 11 + extra)],
            &[],
        );
        checkPositions(
            &format!("let v = a {operator} f(b as! T/ , {{ try! z() }})\n"),
            &[(1, 28 + extra)],
            &[(1, 17 + extra)],
            &[],
        );
    }
    checkPositions(
        "let v = flag\n ? f(a as! T/ , g(try! b()), { try! z() })\n : fallback\n",
        &[(2, 32)],
        &[(2, 8)],
        &[],
    );
    checkPositions(
        "let x = a\n +f(c as! T/ , { try! z() }); try! w()\n",
        &[(2, 31)],
        &[(2, 7)],
        &[],
    );
    checkPositions(
        "let x = a\r\n    ?? f(c as! T/ , { try! z() }); try! w()\n",
        &[(2, 23), (2, 36)],
        &[(2, 12)],
        &[],
    );
}

#[test]
fn onlyAssignmentCanContinueABindingAfterTheArgumentComma() {
    for (gap, first, last) in [(" ", 31, 44), ("", 29, 42)] {
        checkPositions(
            &format!("let v = f(a as! T/ , b{gap}={gap}c, {{ try! z() }}); try! w()\n"),
            &[(1, first), (1, last)],
            &[(1, 13)],
            &[],
        );
        for operator in Operators {
            checkPositions(
                &format!(
                    "let v = f(a as! T/ , b{gap}{operator}{gap}c, {{ try! z() }}); try! w()\n"
                ),
                &[(1, last + operator.len() - 1)],
                &[(1, 13)],
                &[],
            );
        }
    }
}

#[test]
fn aPrefixAfterACommaNeedsAnAttachedOperand() {
    for operator in [
        "-", "+", "!", "==", ">=", "&", "??", "--", "...", "<=>", "⊕", "*", "/", "-",
    ] {
        let extra = operator.len() - 1;
        checkPositions(
            &format!("let v = f(a as! T/ , {operator}1, {{ try! z() }}); try! w()\n"),
            &[(1, 28 + extra), (1, 41 + extra)],
            &[(1, 13)],
            &[],
        );
        checkPositions(
            &format!("let v = f(a as! T/ , {operator} 1, {{ try! z() }}); try! w()\n"),
            &[(1, 42 + extra)],
            &[(1, 13)],
            &[],
        );
        checkPositions(
            &format!("let v = f(a as! T/ , {operator}, {{ try! z() }}); try! w()\n"),
            &[(1, 40 + extra)],
            &[(1, 13)],
            &[],
        );
    }
    checkPositions(
        "let v = f(a as! T/ , -/*x*/b, { try! z() }); try! w()\n",
        &[(1, 46)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , -b + try! c(), { try! z() }); try! w()\n",
        &[(1, 27), (1, 39), (1, 52)],
        &[(1, 13)],
        &[],
    );
}

#[test]
fn anOperatorAfterAValueBelongsToThatExpression() {
    for (argument, attempts) in [
        ("b - c", &[(1, 44)][..]),
        ("1 + try! y()", &[(1, 26), (1, 38), (1, 51)][..]),
        ("b = x + c", &[(1, 35), (1, 48)][..]),
        ("(1) + c", &[(1, 46)][..]),
        ("foo.bar + try! y()", &[(1, 32), (1, 44), (1, 57)][..]),
        ("try x", &[(1, 31), (1, 44)][..]),
        ("try! x", &[(1, 45)][..]),
        ("~b + c", &[(1, 45)][..]),
        ("~1 + c", &[(1, 32), (1, 45)][..]),
        ("~true + c", &[(1, 35), (1, 48)][..]),
        ("~a?.b", &[(1, 31), (1, 44)][..]),
        ("~b.x + c", &[(1, 47)][..]),
        ("~(b) + c", &[(1, 34), (1, 47)][..]),
        ("b - c", &[(1, 44)][..]),
    ] {
        checkPositions(
            &format!("let v = f(a as! T/ , {argument}, {{ try! z() }}); try! w()\n"),
            attempts,
            &[(1, 13)],
            &[],
        );
    }
    checkPositions(
        "let v = f(a as! T/ , \"s\" as! T, { try! z() }); try! w()\n",
        &[(1, 35), (1, 48)],
        &[(1, 13), (1, 26)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , ~b as! T, { try! z() }); try! w()\n",
        &[(1, 47)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , b = x as! T, { try! z() }); try! w()\n",
        &[(1, 37), (1, 50)],
        &[(1, 13), (1, 28)],
        &[],
    );
}
