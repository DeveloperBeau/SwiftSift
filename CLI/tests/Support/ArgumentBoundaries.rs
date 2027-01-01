use super::checkPositions;

#[test]
fn aRepeatConditionDoesNotOwnTheNextStatementOrCase() {
    for prefix in [
        "repeat { g() } while ok",
        "g()",
        "repeat { g() } /* c */ while ok",
        "repeat { repeat { g() } while a } while b",
        "repeat { g() } while/try! a/",
        "while ok { g() }",
        "while ok",
        "repeat { g() } while ok",
    ] {
        for (label, first, last) in [("case/y/", 10, 29), ("case .b where/y/", 19, 38)] {
            let input = format!(
                "func f() {{ switch v {{ case .a: {prefix}\n{label}: try! d(); default: try! e() }} }}\n"
            );
            checkPositions(&input, &[(2, first), (2, last)], &[], &[]);
        }
        checkPositions(
            &format!("func f() {{ {prefix}\nlet v = a as! T/ {{ try! z() }}; try! w() }}\n"),
            &[(2, 32)],
            &[(2, 11)],
            &[],
        );
        checkPositions(
            &format!("func f() {{ {prefix}\nwhile case/y/ = v {{ try! a() }}; try! b() }}\n"),
            &[(2, 21), (2, 33)],
            &[],
            &[],
        );
    }
}

#[test]
fn onlyTheWhileImmediatelyAfterARepeatBlockClosesTheLoop() {
    checkPositions(
        "func f() { repeat { g() } while/y/ { try! a() }; try! b() }\n",
        &[(1, 50)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { repeat { repeat { g() } while ok } /* c */ while/y/ { try! a() }; try! b() }\n",
        &[(1, 78)],
        &[],
        &[],
    );
    for (prefix, tries) in [
        ("repeat { g() }", &[(2, 24)][..]),
        ("if p { f() }", &[(2, 12), (2, 24)][..]),
        ("a.repeat { f() }", &[(2, 12), (2, 24)][..]),
        ("repeat { f() } while p", &[(2, 12), (2, 24)][..]),
        ("repeat { g() }", &[(2, 24)][..]),
    ] {
        checkPositions(
            &format!("func f() {{ {prefix}\nwhile/y/ {{ try! a() }}; try! b() }}\n"),
            tries,
            &[],
            &[],
        );
    }
}

#[test]
fn enumCasesDoNotTurnAnInitializerIntoASwitchClause() {
    for head in [
        "enum E { case a",
        "enum E {",
        "enum E { case a(Empty)",
        "enum E { case a, b",
    ] {
        checkPositions(
            &format!("{head}\nstatic let x = v as! T/ (b) : try! c()\n}}\n"),
            &[],
            &[(2, 18)],
            &[],
        );
        checkPositions(
            &format!("{head}\nstatic let x = flag ? v as! T/ (b) : try! c()\n}}\n"),
            &[(2, 38)],
            &[(2, 25)],
            &[],
        );
        checkPositions(
            &format!("{head}\nstatic let x = flag ? v as! T/ (try! b()) : try! c()\n}}\n"),
            &[],
            &[(2, 25)],
            &[],
        );
        checkPositions(
            &format!("{head}\nstatic let x = flag ? v as! T / (try! b()) : try! c()\n}}\n"),
            &[(2, 34), (2, 46)],
            &[(2, 25)],
            &[],
        );
        checkPositions(
            &format!(
                "{head}\nfunc f() {{ switch v {{ case .b where/y/: try! d(); default: try! e() }} }}\n}}\n"
            ),
            &[(2, 41), (2, 60)],
            &[],
            &[],
        );
    }
}

#[test]
fn closuresInAConditionLeaveTheRealBodyVisible() {
    for (head, tail, first, cast) in [
        ("if let x = { g() }()", "", 48, 44),
        ("if ready && { g() }()", "", 49, 45),
        ("if ready, { g() }()", "", 47, 43),
        ("if let x = a.map { $0 }.first", "", 57, 53),
        ("if let x = a.map { $0 }", "", 51, 47),
        ("if let x = { g() }() as? X", "", 54, 50),
        ("guard let x = try? { g() }()", " else", 61, 52),
        ("guard let x = { v in f(v) }(v)", " else", 63, 54),
        ("while let x = { g() }()", "", 51, 47),
        ("if let x = { if p { g() } }()", "", 57, 53),
        ("if let x = { g() }(), let y = { h() }()", "", 67, 63),
    ] {
        checkPositions(
            &format!("func f() {{ {head}, case/y/ = v{tail} {{ try! b() }}; try! c() }}\n"),
            &[(1, first), (1, first + 12)],
            &[],
            &[],
        );
        checkPositions(
            &format!("func f() {{ {head}, let a = b as! T/{tail} {{ try! b() }}; try! c() }}\n"),
            &[(1, first + 5), (1, first + 17)],
            &[(1, cast)],
            &[],
        );
    }
    checkPositions(
        "func f() { if let x = { try! g() }(), case/y/ = v { try! b() }; try! c() }\n",
        &[(1, 25), (1, 53), (1, 65)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { while let x = try! { g() }(), case/y/ = v { try! b() }; try! c() }\n",
        &[(1, 26), (1, 56), (1, 68)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if { g() }(), case/y/ = v { try! b() }; try! c() }\n",
        &[(1, 52)],
        &[],
        &[],
    );
}

#[test]
fn aClosureAfterANestedCallDoesNotExposeTheSkippedArgument() {
    for (argument, tries) in [
        ("g(b)", &[(1, 30), (1, 43)][..]),
        ("g(try! b())", &[(1, 37), (1, 50)][..]),
        ("g(try! b)", &[(1, 24), (1, 35), (1, 48)][..]),
        ("g(g())", &[(1, 32), (1, 45)][..]),
        ("[try! x()]", &[(1, 23), (1, 36), (1, 49)][..]),
        ("g([try! b()])", &[(1, 25), (1, 39), (1, 52)][..]),
        (
            "g(try! b(), { try! d() })",
            &[(1, 24), (1, 36), (1, 51), (1, 64)][..],
        ),
        ("(try! b)", &[(1, 34), (1, 47)][..]),
        ("(try! a), (try! b)", &[(1, 44), (1, 57)][..]),
        ("g(try! b()), (try! more())", &[(1, 52), (1, 65)][..]),
        ("b + c", &[(1, 44)][..]),
        ("g(0) + x", &[(1, 34), (1, 47)][..]),
        ("g(try! b) + x", &[(1, 24), (1, 39), (1, 52)][..]),
        ("g(b]) ", &[(1, 45)][..]),
    ] {
        checkPositions(
            &format!("let v = f(a as! T/ , {argument}, {{ try! z() }}); try! w()\n"),
            tries,
            &[(1, 13)],
            &[],
        );
    }
    checkPositions(
        "let v = f(a as! T/ , g(try! b()), try! z()); try! w()\n",
        &[(1, 46)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ as! U, g(b), { try! z() }); try! w()\n",
        &[(1, 35), (1, 48)],
        &[(1, 13), (1, 20)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ as! T/ as! U, g(b), { try! z() }); try! w()\n",
        &[(1, 55)],
        &[(1, 13), (1, 20)],
        &[],
    );
}

#[test]
fn anArgumentListInAStatementDoesNotBorrowAnotherBinding() {
    for prefix in [
        "let x = g()",
        "f()",
        "let t = { let a = 1 }()",
        "if p { let a = 0 }",
        "let x = 1;",
    ] {
        checkPositions(
            &format!("{prefix}\nf(a as! T/ , g(try! b()), {{ try! z() }}); try! w()\n"),
            &[(2, 42)],
            &[(2, 5)],
            &[],
        );
        checkPositions(
            &format!("{prefix}\nlet v = f(a as! T/ , g(try! b()), {{ try! z() }}); try! w()\n"),
            &[(2, 37), (2, 50)],
            &[(2, 13)],
            &[],
        );
    }
    checkPositions(
        "var x = f(a as! T/ as! U, { try! z() })\nf(a as! T/ , g(try! b()), { try! z() }); try! w()\n",
        &[(1, 29), (2, 42)],
        &[(1, 13), (1, 20), (2, 5)],
        &[],
    );
}

#[test]
fn interpolationDelimitersDoNotActAsCallParentheses() {
    checkPositions(
        "let v = \"\\(a as! T/ , { try! z() })\"; try! w()\n",
        &[(1, 39)],
        &[(1, 14)],
        &[],
    );
    checkPositions(
        "let v = #\"\\#(a as! T/ , { try! z() })\"#; try! w()\n",
        &[(1, 42)],
        &[(1, 16)],
        &[],
    );
    checkPositions(
        "let v = \"\\(f(a as! T/ , { try! z() }))\"; try! w()\n",
        &[(1, 27), (1, 42)],
        &[(1, 16)],
        &[],
    );
    checkPositions(
        "let v = \"\\(f(a as! T/ , try! g(), { try! z() }))\"; try! w()\n",
        &[(1, 25), (1, 37), (1, 52)],
        &[(1, 16)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , \"\\(g())\", { try! z() }); try! w()\n",
        &[(1, 47)],
        &[(1, 13)],
        &[],
    );
}

#[test]
fn anAttachedSeparatorKeepsItsArgumentOrTernaryRole() {
    for (expression, cast, tries) in [
        ("f(a as! T/, try! y())", 13, &[(1, 32)][..]),
        ("f(a as! T /, try! y())", 13, &[(1, 22), (1, 33)][..]),
        ("a as! T/: try! y()", 11, &[(1, 29)][..]),
        ("[a as! T/: try! y()]", 12, &[(1, 31)][..]),
        ("flag ? a as! T/ : try! y()", 18, &[(1, 27), (1, 37)][..]),
        (
            "flag ? other ? a as! T/ : try! y() : try! p()",
            26,
            &[(1, 35), (1, 46), (1, 56)][..],
        ),
        (
            "flag ? f(a as! T/ : try! y()) : try! p()",
            20,
            &[(1, 41), (1, 51)][..],
        ),
        ("flag ? f(a) as! T/ : try! y()", 21, &[(1, 30), (1, 40)][..]),
        ("flag ? 1 : a as! T/ : try! y()", 22, &[(1, 41)][..]),
    ] {
        checkPositions(
            &format!("let v = {expression}; try! w()\n"),
            tries,
            &[(1, cast)],
            &[],
        );
    }
}

#[test]
fn incompleteAndCompleteLoopsLeaveNewStatementsIndependent() {
    for prefix in [
        "if p { }",
        "if p { } else { }",
        "if p { } else if ok { }",
        "repeat { go() } while ready",
        "while ok { g() }",
    ] {
        checkPositions(
            &format!("func f() {{ {prefix}\n_ = a as! T/ {{ try! z() }}; try! w() }}\n"),
            &[(2, 28)],
            &[(2, 7)],
            &[],
        );
    }
    checkPositions(
        "func f() { repeat { go() } while a as! T/ { try! z() }; try! w() }\n",
        &[(1, 57)],
        &[(1, 36)],
        &[],
    );
    checkPositions(
        "func f() { while a as! T/ { try! z() }; try! w() }\n",
        &[(1, 29), (1, 41)],
        &[(1, 20)],
        &[],
    );
    checkPositions(
        "func f() { while ok\nlet v = a as! T/ { try! z() }; try! w() }\n",
        &[(2, 32)],
        &[(2, 11)],
        &[],
    );
    checkPositions(
        "func f() { if ready,\ncase/y/ = v { try! z() }; try! w() }\n",
        &[(2, 15), (2, 27)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if f(a as! T/ , try! g(), { try! z() }) { go() }; try! w() }\n",
        &[(1, 28), (1, 40), (1, 62)],
        &[(1, 19)],
        &[],
    );
}

#[test]
fn repeatedTuplePatternsCannotConsumeTheFollowingClosure() {
    for count in [0, 1, 2, 3, 8, 16, 32, 64, 1024, 1, 0] {
        let patterns = "(try! a), ".repeat(count);
        checkPositions(
            &format!("let v = f(a as! T/ , {patterns}{{ try! z() }}); try! w()\n"),
            &[(1, 24 + 10 * count), (1, 37 + 10 * count)],
            &[(1, 13)],
            &[],
        );
    }
}
