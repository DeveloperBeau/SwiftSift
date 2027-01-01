use super::checkPositions;

#[test]
fn aTernaryColonKeepsTheEnclosingConditionAfterAClosure() {
    checkPositions(
        "func f() { if let b = p ? { 1 } : nil, case/y/ = v { try! b() }; try! c() }\n",
        &[(1, 54), (1, 66)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if let b = p ? p ? { 1 } : nil : nil, case/y/ = v { try! b() }; try! c() }\n",
        &[(1, 64), (1, 76)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { guard let a = p ? { 1 } : nil, case/y/ = v else { try! b() }; try! c() }\n",
        &[(1, 62), (1, 74)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if let b = p ? a.map { $0 } : nil, case/y/ = v { try! b() }; try! c() }\n",
        &[(1, 61), (1, 73)],
        &[],
        &[],
    );
}

#[test]
fn aCaseSeparatorFollowsEveryTernaryInItsWhereClause() {
    checkPositions(
        "func f() { switch v { case .a where p ? x : y, .b where/z/: try! b(); default: try! c() } }\n",
        &[(1, 61), (1, 80)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { switch v { case .a where p ? x : y as! T/: try! b(); default: try! c() } }\n",
        &[(1, 55), (1, 74)],
        &[(1, 47)],
        &[],
    );
    checkPositions(
        "func f() { switch v { case .a where p ? p ? { 1 } : nil : nil, .b where/z/: try! b(); default: try! c() } }\n",
        &[(1, 77), (1, 96)],
        &[],
        &[],
    );
}

#[test]
fn onlyATrailingBlockCanBecomeTheBodyBeforeALineBreak() {
    for newline in ["\r\n", "\n", "\r"] {
        checkPositions(
            &format!(
                "func f() {{ if let b = p ? {{ 1 }}{newline}: nil, case/y/ = v {{ try! b() }}; try! c() }}\n"
            ),
            &[(2, 22), (2, 34)],
            &[],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ if let b = p ? a.map {{ $0 }}{newline}: nil, case/y/ = v {{ try! b() }}; try! c() }}\n"
            ),
            &[(2, 34)],
            &[],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ switch p ? a.map {{ $0 }}{newline}: y as! T/ {{ default: try! c() }} }}\n"
            ),
            &[(2, 23)],
            &[],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ switch v {{ case .a where p ? a.map {{ $0 }}{newline}: y as! T/: try! b(); default: try! c() }} }}\n"
            ),
            &[(2, 13), (2, 32)],
            &[(2, 5)],
            &[],
        );
    }
}

#[test]
fn aRecoveredTernaryResumesItsSecondOperandInsideTheCase() {
    checkPositions(
        "func f() { switch v { case .a where p ? x as! T/ (b) : y, .b where/z/: try! b(); default: try! c() } }\n",
        &[(1, 72), (1, 91)],
        &[(1, 43)],
        &[],
    );
    checkPositions(
        "func f() { switch v { case .a where p ? x as! T/ (b) : try! t() as! T/: try! b(); default: try! c() } }\n",
        &[(1, 56), (1, 73), (1, 92)],
        &[(1, 43), (1, 65)],
        &[],
    );
    checkPositions(
        "func f() { switch ok ? x as! T/ (v) : try! y() { default: try! b() }; try! w() }\n",
        &[(1, 39), (1, 59), (1, 71)],
        &[(1, 26)],
        &[],
    );
}

#[test]
fn repeatedClosersOrANewLineEndTheRecoveredTernary() {
    checkPositions(
        "func f() { let a = ok ? x as! T/ (v) : try! y(); try! w() }\n",
        &[(1, 40), (1, 50)],
        &[(1, 27)],
        &[],
    );
    checkPositions(
        "func f() { let a = ok ? x as! T/ (try! v()) : try! y(); try! w() }\n",
        &[(1, 57)],
        &[(1, 27)],
        &[],
    );
    checkPositions(
        "func f() { let a = ok ? x as! T/\r\n: try! y(); try! w() }\n",
        &[(2, 13)],
        &[(1, 27)],
        &[],
    );
    checkPositions(
        "func f() { let a = ok ? x as! T/ (v) /*\n*/: try! y(); try! w() }\n",
        &[(2, 15)],
        &[(1, 27)],
        &[],
    );
    checkPositions(
        "func f() { switch v { case .a where p ? x as! T/\n: try! y(): try! b(); default: try! c() } }\n",
        &[(2, 32)],
        &[(1, 43)],
        &[],
    );
}

#[test]
fn aPrefixNeedsItsOperandOnTheRightAndSpaceOnTheLeft() {
    checkPositions(
        "let v = a -f(b as! T/ , { try! z() }); try! w()\n",
        &[(1, 40)],
        &[(1, 16)],
        &[],
    );
    checkPositions(
        "let v = a - f(b as! T/ , { try! z() }); try! w()\n",
        &[(1, 28), (1, 41)],
        &[(1, 17)],
        &[],
    );
    checkPositions(
        "let v = a -// c\nf(b as! T/ , { try! z() }); try! w()\n",
        &[(2, 16), (2, 29)],
        &[(2, 5)],
        &[],
    );
    checkPositions(
        "let v = a -/* c */f(b as! T/ , { try! z() }); try! w()\n",
        &[(1, 34), (1, 47)],
        &[(1, 23)],
        &[],
    );
    for punctuation in ["=", "?", "="] {
        checkPositions(
            &format!("let v = a {punctuation}f(b as! T/ , {{ try! z() }}); try! w()\n"),
            &[(1, 27), (1, 40)],
            &[(1, 16)],
            &[],
        );
    }
    checkPositions(
        "func f() { if a.count { $0 }>3, case/y/ = v { try! b() }; try! c() }\n",
        &[(1, 47), (1, 59)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if a.count { $0 }!.x, case/y/ = v { try! b() }; try! c() }\n",
        &[(1, 48), (1, 60)],
        &[],
        &[],
    );
}

#[test]
fn aContextualPrefixKeepsItsOperandButAMemberEndsTheValue() {
    for (prefix, cast, attempts) in [
        ("await", 20, &[(1, 31), (1, 44)][..]),
        ("unsafe", 21, &[(1, 32), (1, 45)][..]),
        ("consume", 22, &[(1, 33), (1, 46)][..]),
        ("copy", 19, &[(1, 30), (1, 43)][..]),
        ("borrow", 21, &[(1, 32), (1, 45)][..]),
        ("each", 19, &[(1, 30), (1, 43)][..]),
        ("repeat", 21, &[(1, 32), (1, 45)][..]),
        ("try! await", 25, &[(1, 9), (1, 36), (1, 49)][..]),
        ("awaited", 22, &[(1, 46)][..]),
        ("x.await", 22, &[(1, 46)][..]),
        ("thing.unsafe", 27, &[(1, 51)][..]),
        ("`await`", 22, &[(1, 46)][..]),
        ("await", 20, &[(1, 31), (1, 44)][..]),
    ] {
        checkPositions(
            &format!("let v = {prefix} -f(a as! T/ , {{ try! z() }}); try! w()\n"),
            attempts,
            &[(1, cast)],
            &[],
        );
    }
    for prefix in ["await", "repeat", "try await"] {
        checkPositions(
            &format!("let v = {prefix}\n    f(a as! T/ , {{ try! z() }}); try! w()\n"),
            &[(2, 20), (2, 33)],
            &[(2, 9)],
            &[],
        );
    }
    for prefix in ["unsafe", "consume", "copy", "borrow", "each", "x.await"] {
        checkPositions(
            &format!("let v = {prefix}\n    f(a as! T/ , {{ try! z() }}); try! w()\n"),
            &[(2, 33)],
            &[(2, 9)],
            &[],
        );
    }
    checkPositions(
        "let v = flag ? await\n    -a as! T/ : try! y(); try! w()\n",
        &[(2, 17), (2, 27)],
        &[(2, 8)],
        &[],
    );
    checkPositions(
        "let v = flag ? unsafe\n    -a as! T/ : try! y(); try! w()\n",
        &[(2, 27)],
        &[(2, 8)],
        &[],
    );
}

#[test]
fn aNewLineRestartsAnArgumentUntilItsNextComma() {
    checkPositions(
        "let v = f(a as! T/ ,\n    try! x, { try! z() }); try! w()\n",
        &[(2, 5), (2, 28)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , b\n    -c, { try! z() }); try! w()\n",
        &[(2, 24)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , -// c\nb, { try! z() }); try! w()\n",
        &[(2, 19)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , -// c\nb as! T,\n{ try! z() }); try! w()\n",
        &[(3, 3), (3, 16)],
        &[(1, 13), (2, 3)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , b +\ntry! c(),\ntry! x(), { try! z() }); try! w()\n",
        &[(2, 1), (3, 1), (3, 26)],
        &[(1, 13)],
        &[],
    );
}

#[test]
fn compilationBranchesCannotShareABindingOrPendingQuestion() {
    for (directive, end) in [
        ("#else", "#endif\n"),
        ("#elseif B", "#endif\n"),
        ("#endif", ""),
    ] {
        checkPositions(
            &format!("#if A\nif p\n{directive}\nf(c as! T/ , {{ try! z() }}); try! w()\n{end}"),
            &[(4, 29)],
            &[(4, 5)],
            &[],
        );
        checkPositions(
            &format!(
                "#if A\nlet v = a as! T/ (b)\n{directive}\nf(c as! T/ , {{ try! z() }}); try! w()\n{end}"
            ),
            &[(4, 29)],
            &[(2, 11), (4, 5)],
            &[],
        );
        checkPositions(
            &format!(
                "#if A\nlet v = flag ? a as! T/ (b)\n{directive}\nc as! T/: try! y(); try! w()\n{end}"
            ),
            &[(4, 21)],
            &[(2, 18), (4, 3)],
            &[],
        );
        checkPositions(
            &format!(
                "#if A\nlet v = a as! T/ (b)\n{directive}\nlet a = f(c as! T/ , {{ try! z() }}); try! w()\n{end}"
            ),
            &[(4, 24), (4, 37)],
            &[(2, 11), (4, 13)],
            &[],
        );
    }
}

#[test]
fn anInvokedClosureAfterABodyDoesNotInheritTheHeader() {
    for statement in [
        "if p { g() }",
        "while ok { g() }",
        "switch p { default: g() }",
        "guard p else { return }",
        "if let x = { 1 }() { g() }",
    ] {
        checkPositions(
            &format!(
                "func f() {{ {statement}\n{{ h() }}()\n_ = a as! T/ {{ try! w() }}; try! r() }}\n"
            ),
            &[(3, 28)],
            &[(3, 7)],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ {statement}\n{{ h() }}()\nf(a as! T/ , {{ try! w() }}); try! r() }}\n"
            ),
            &[(3, 29)],
            &[(3, 5)],
            &[],
        );
    }
}

#[test]
fn aNestedCommaCannotEndTheResumedArgument() {
    checkPositions(
        "let v = f(a as! T/ ,\n    try! g([a, try! x()]), { try! z() }); try! w()\n",
        &[(2, 5), (2, 16), (2, 43)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ ,\n    try! g([a, try! x()]),\n{ try! z() }); try! w()\n",
        &[(2, 5), (2, 16), (3, 3), (3, 16)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ ,\ntry! g(a,\ntry! x()), { try! z() }); try! w()\n",
        &[(2, 1), (3, 1), (3, 27)],
        &[(1, 13)],
        &[],
    );
}

#[test]
fn aRecoveredCallNeedsItsFirstCloserOnTheSameLine() {
    checkPositions(
        "let v = f(a as! T/ , try! g(a, try! x()), { try! z() }); try! w()\n",
        &[(1, 45), (1, 58)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , g(try! a()\n), { try! z() }); try! w()\n",
        &[(2, 6), (2, 19)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , g(try! a(\n)), { try! z() }); try! w()\n",
        &[(1, 24), (2, 7), (2, 20)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , g(/*\r\n*/try! a()), { try! z() }); try! w()\n",
        &[(2, 3), (2, 16), (2, 29)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "f(a as! T/ , g(\ntry! a()), { try! z() }); try! w()\n",
        &[(2, 27)],
        &[(1, 5)],
        &[],
    );
}

#[test]
fn aRecoveredInterpolationLeavesItsQuoteOutsideTheCall() {
    checkPositions(
        "let v = f(a as! T/ , \"\\(try! g)\", { try! z() }); try! w()\n",
        &[(1, 25), (1, 37), (1, 50)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , \"\\(try! g())\", { try! z() }); try! w()\n",
        &[(1, 52)],
        &[(1, 13)],
        &[],
    );
    checkPositions(
        "let v = f(a as! T/ , \"\\(try! g(a, b))\", { try! z() }); try! w()\n",
        &[(1, 56)],
        &[(1, 13)],
        &[],
    );
}
