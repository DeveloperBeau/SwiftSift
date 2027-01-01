use super::checkPositions;

#[test]
fn aResumedClosureStartsWithoutThePreviousBindingOrQuestion() {
    for newline in ["\n", "\r", "\r\n"] {
        checkPositions(
            &format!(
                "let v = a as! T/ (b){newline}{{ h() }}(c as! T/ , {{ try! z() }}); try! w()\n"
            ),
            &[(2, 35)],
            &[(1, 11), (2, 11)],
            &[],
        );
        checkPositions(
            &format!(
                "let v = flag ? a as! T/ (b){newline}{{ h() }}() as! T/: try! y(); try! w()\n"
            ),
            &[(2, 29)],
            &[(1, 18), (2, 11)],
            &[],
        );
    }
}

#[test]
fn aResumedBodyDropsItsQuestionsAndKeepsTheOuterBinding() {
    checkPositions(
        "func f() {\n    if flag ? a as! T/ { g() } b as! T/: try! y(); try! w()\n}\n",
        &[(2, 52)],
        &[(2, 17), (2, 34)],
        &[],
    );
    checkPositions(
        "let v = if b ? a as! T/ { 1 } else { 2 }, w = f(c as! T/ , { try! z() }); try! w()\n",
        &[(1, 62), (1, 75)],
        &[(1, 18), (1, 51)],
        &[],
    );
    checkPositions(
        "let v = switch a as! T/ { default: 1 }, w = f(c as! T/ , { try! z() }); try! w()\n",
        &[(1, 60), (1, 73)],
        &[(1, 18), (1, 49)],
        &[],
    );
}

#[test]
fn aCatchConditionCanSkipAnOperandAndStillReachItsBody() {
    checkPositions(
        "func f() { do { g() } catch let e where/x/ { try! b() }; try! c() }\n",
        &[(1, 46), (1, 58)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { do { g() } catch let e where e as! T/ { let x = b as! T; fallthrough }; try! c() }\n",
        &[(1, 84)],
        &[(1, 43), (1, 62)],
        &[(1, 69)],
    );
    checkPositions(
        "func f() { do { g() } catch let e where e as! T/ (try! a()) { try! b() }; try! c() }\n",
        &[(1, 63), (1, 75)],
        &[(1, 43)],
        &[],
    );
    checkPositions(
        "func f() { do { g() } catch let e where x as! T / y { try! b() }; try! c() }\n",
        &[(1, 55), (1, 67)],
        &[(1, 43)],
        &[],
    );
    checkPositions(
        "func f() { do { g() } catch/try! a/ { try! b() }; try! c() }\n",
        &[(1, 39), (1, 51)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { do { g() } catch/fallthrough/ { try! b() }; try! c() }\n",
        &[(1, 56)],
        &[],
        &[(1, 29)],
    );
}

#[test]
fn aCatchBelongsToADoOrAnotherCatch() {
    checkPositions(
        "func f() { do throws(E) { h() } catch let e where e as! T/ { try! b() }; try! c() }\n",
        &[(1, 62), (1, 74)],
        &[(1, 53)],
        &[],
    );
    checkPositions(
        "func f() { do { work() } catch { try! a() } catch/try! x/ { try! b() }; try! w() }\n",
        &[(1, 34), (1, 61), (1, 73)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { do { g() } catch let e where e as! T/ { try! b() } catch where/z/ { try! d() }; try! c() }\n",
        &[(1, 52), (1, 80), (1, 92)],
        &[(1, 43)],
        &[],
    );
    checkPositions(
        "func f() { v.do { work() } catch/try! x/ { try! b() }; try! w() }\n",
        &[(1, 56)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { foo(do: true) { work() } catch/try! x/ { try! b() }; try! w() }\n",
        &[(1, 65)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if ok { work() } catch/try! x/ { try! b() }; try! w() }\n",
        &[(1, 57)],
        &[],
        &[],
    );
}

#[test]
fn aLineBreakBeforeAnInfixEndsTheEarlierCondition() {
    for operator in super::ConditionBoundaries::Operators {
        let extra = operator.len() - 1;
        for newline in ["\n", "\r", "\r\n"] {
            checkPositions(
                &format!(
                    "func f() {{ if a.count {{ $0 }}{newline}{operator} 3, let b = c as! T/ {{ try! d() }}; try! e() }}\n"
                ),
                &[(2, 37 + extra)],
                &[(2, 16 + extra)],
                &[],
            );
            checkPositions(
                &format!(
                    "func f() {{ if a.count {{ $0 }}{newline}{operator} try! b() as! T/ {{ try! d() }}; try! e() }}\n"
                ),
                &[(2, 33 + extra)],
                &[],
                &[],
            );
        }
        checkPositions(
            &format!(
                "func f() {{ if a.count {{ $0 }} {operator} try! b() as! T/ {{ try! d() }}; try! e() }}\n"
            ),
            &[(1, 32 + extra), (1, 50 + extra), (1, 62 + extra)],
            &[(1, 41 + extra)],
            &[],
        );
    }
    checkPositions(
        "func f() { if a.count { $0 } /*\n*/ > 3, let b = c as! T/ { try! d() }; try! e() }\n",
        &[(2, 40)],
        &[(2, 19)],
        &[],
    );
    checkPositions(
        "func f() { guard a.count { $0 }\n > 3, let b = c as! T/ else { try! d() }; try! e() }\n",
        &[(2, 43)],
        &[(2, 17)],
        &[],
    );
    checkPositions(
        "func f() { do { g() } catch let e where k.map { $0 }\n > 0 && x as! T/ { try! b() }; try! c() }\n",
        &[(2, 32)],
        &[],
        &[],
    );
}

#[test]
fn onlyTheRemainingConditionCanKeepTheBodyAcrossALineBreak() {
    checkPositions(
        "func f() { if a.count { $0 }\n , let b = c as! T/ { try! d() }; try! e() }\n",
        &[(2, 23), (2, 35)],
        &[(2, 14)],
        &[],
    );
    checkPositions(
        "func f() { for x in a.count { $0 }\n  where/y/ { try! b() }; try! e() }\n",
        &[(2, 14), (2, 26)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { if p ? a.count { $0 }\n > 3, let b = c as! T/ { try! d() }; try! e() }\n",
        &[(2, 26), (2, 38)],
        &[(2, 17)],
        &[],
    );
    checkPositions(
        "func f() { if a.count { $0 }\n .first, let b = c as! T/ { try! d() }; try! e() }\n",
        &[(2, 41)],
        &[(2, 20)],
        &[],
    );
    checkPositions(
        "func g() { if a { g() }\n+x as! T/ { try! b() }; try! c() }\n",
        &[(2, 25)],
        &[(2, 4)],
        &[],
    );
    checkPositions(
        "func f() { if a.count { $0 }\n as? Foo, let b = c as! T/ { try! d() }; try! e() }\n",
        &[(2, 42)],
        &[(2, 21)],
        &[],
    );
    checkPositions(
        "func f() { if a.count { $0 }\n is Foo, let b = c as! T/ { try! d() }; try! e() }\n",
        &[(2, 41)],
        &[(2, 20)],
        &[],
    );
}

#[test]
fn aSpacedCallOrSubscriptOnTheSameLineCanContinueTheCondition() {
    checkPositions(
        "func f() { if a.count { $0 } (), let b = c as! T/ { try! d() }; try! e() }\n",
        &[(1, 53), (1, 65)],
        &[(1, 44)],
        &[],
    );
    checkPositions(
        "func f() { if a.count { $0 } [0], let b = c as! T/ { try! d() }; try! e() }\n",
        &[(1, 54), (1, 66)],
        &[(1, 45)],
        &[],
    );
    for group in ["(1)", "[0]"] {
        checkPositions(
            &format!("func g() {{ if a {{ g() }}\n{group} as! T/ {{ try! b() }}; try! c() }}\n"),
            &[(2, 26)],
            &[(2, 5)],
            &[],
        );
    }
}

#[test]
fn aConditionalUsedAsAValueCanTakeAnotherOperator() {
    for head in [
        "let value = if a { g() }",
        "let value = if a { g() } else { h() }",
        "return if a { g() } else { h() }",
        "throw switch a { default: g() }",
        "value = if a { g() }",
        "let value = switch a { default: g() }",
    ] {
        checkPositions(
            &format!("func f() {{ {head}\nis T && try! x(); try! c() }}\n"),
            &[(2, 9), (2, 19)],
            &[],
            &[],
        );
        checkPositions(
            &format!("func f() {{ {head}\nas! T ?? try! b(); try! c() }}\n"),
            &[(2, 10), (2, 20)],
            &[(2, 1)],
            &[],
        );
        checkPositions(
            &format!("func f() {{ {head}\n+ try! m(); try! c() }}\n"),
            &[(2, 3), (2, 13)],
            &[],
            &[],
        );
    }
    checkPositions(
        "func f() { let v = if x { a }\nelse if y { b } else { g() }\nas! T ?? try! b(); try! z() }\n",
        &[(3, 10), (3, 20)],
        &[(3, 1)],
        &[],
    );
    checkPositions(
        "func f() { if x { a } else if y { b } else { g() }\nas! T ?? try! b(); try! z() }\n",
        &[(2, 20)],
        &[(2, 1)],
        &[],
    );
}

#[test]
fn aStandaloneConditionalAllowsOneCastButNoInfixChain() {
    for head in [
        "if a { g() }",
        "if a { g() } else { h() }",
        "switch a { default: 2 }",
    ] {
        checkPositions(
            &format!("func f() {{ {head}\nas! T\nas! V; try! w() }}\n"),
            &[(3, 8)],
            &[(2, 1)],
            &[],
        );
        checkPositions(
            &format!("func f() {{ {head}\nas! T\ntry! b(); try! w() }}\n"),
            &[(3, 1), (3, 11)],
            &[(2, 1)],
            &[],
        );
        checkPositions(
            &format!("func f() {{ {head}\nas! T + try! x(); try! w() }}\n"),
            &[(2, 19)],
            &[(2, 1)],
            &[],
        );
        checkPositions(
            &format!("func f() {{ {head}\nas? A.B<T> {{ try! b() }}; try! w() }}\n"),
            &[(2, 14), (2, 26)],
            &[],
            &[],
        );
    }
    for head in [
        "while a { g() }",
        "do { g() }",
        "do { g() } catch { h() }",
        "guard a else { g() }",
    ] {
        checkPositions(
            &format!("func f() {{ {head}\nas! T ?? try! b(); try! z() }}\n"),
            &[(2, 20)],
            &[],
            &[],
        );
    }
}

#[test]
fn operatorSpacingAndTheCastTypeDistinguishSuffixesFromComparisons() {
    for (tail, positions) in [
        ("T < try! q()", &[(2, 9), (2, 19)][..]),
        ("T? < try! q()", &[(2, 20)][..]),
        ("T! < try! q()", &[(2, 20)][..]),
        ("[T] < try! q()", &[(2, 21)][..]),
        ("T.Type < try! q()", &[(2, 24)][..]),
        ("T.Protocol < try! q()", &[(2, 28)][..]),
        ("(T) < try! q()", &[(2, 21)][..]),
        ("A<T> < try! q()", &[(2, 22)][..]),
        ("Type < try! q()", &[(2, 12), (2, 22)][..]),
        ("T ? try! q() : y", &[(2, 23)][..]),
        ("T ! try! q()", &[(2, 19)][..]),
        ("T !try! q()", &[(2, 8), (2, 18)][..]),
        ("T +try! q()", &[(2, 8), (2, 18)][..]),
    ] {
        checkPositions(
            &format!("func f() {{ if a {{ g() }}\nas! {tail}; try! z() }}\n"),
            positions,
            &[(2, 1)],
            &[],
        );
    }
}

#[test]
fn aDetachedGroupCanEndAnIncompleteConditionAfterAClosureCall() {
    checkPositions(
        "func f() { guard { true }() > 3, case/y/ = v else { try! d() }; try! e() }\n",
        &[(1, 53), (1, 65)],
        &[],
        &[],
    );
    checkPositions(
        "func f() { guard { true }() (), case/y/ = v else { try! d() }; try! e() }\n",
        &[(1, 52), (1, 64)],
        &[],
        &[],
    );
    for group in ["(try! v())", "[try! v()]"] {
        checkPositions(
            &format!(
                "func f() {{ guard {{ true }}()\n{group}, case/y/ = v else {{ try! d() }}; try! e() }}\n"
            ),
            &[(2, 2), (2, 44)],
            &[],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ if let a = {{ g() }}()\n{group}, case/y/ = v {{ try! d() }}; try! e() }}\n"
            ),
            &[(2, 2), (2, 39)],
            &[],
            &[],
        );
    }
}

#[test]
fn anIncompleteSwitchSkipsADetachedGroupUntilItsOwnBody() {
    for group in ["(try! a())", "[try! a()]"] {
        checkPositions(
            &format!("func f() {{ switch x\n{group} {{ default: try! b() }}; try! e() }}\n"),
            &[(2, 23), (2, 35)],
            &[],
            &[],
        );
        checkPositions(
            &format!("func f() {{ switch x\n{group}, case/y/ = v {{ try! d() }}; try! e() }}\n"),
            &[],
            &[],
            &[],
        );
        checkPositions(
            &format!("func f() {{ switch x {{ default: g() }}\n{group}; try! b(); try! e() }}\n"),
            &[(2, 2), (2, 13), (2, 23)],
            &[],
            &[],
        );
    }
}

#[test]
fn aCaseBeforeTheOpeningBraceCannotStartASwitchBody() {
    for subject in ["case", "default", "x.case", "v.default", "case .foo"] {
        checkPositions(
            &format!("func f() {{ switch/{subject}/ {{ default: try! b() }}; try! e() }}\n"),
            &[],
            &[],
            &[],
        );
    }
    checkPositions(
        "func f() { switch/x/ { default: try! b() }; try! e() }\n",
        &[(1, 33), (1, 45)],
        &[],
        &[],
    );
}

#[test]
fn anActorDeclarationKeepsItsBodyWhenTheNextWordCouldStartAStatement() {
    for (head, offset) in [("do", 0), ("do throws(E)", 10), ("repeat", 4)] {
        checkPositions(
            &format!("let x = unsafe\n actor\n outer: {head} {{ v as! Int }}\n"),
            &[],
            &[],
            &[],
        );
        checkPositions(
            &format!("let x = unsafe actor\n outer: {head} {{ v as! Int }}\n"),
            &[],
            &[(2, 16 + offset)],
            &[],
        );
        checkPositions(
            &format!("let x = unsafe\n actor\n outer: {head} {{ try! v() }}\n"),
            &[],
            &[],
            &[],
        );
        checkPositions(
            &format!("let x = unsafe actor\n outer: {head} {{ try! v() }}\n"),
            &[(2, 14 + offset)],
            &[],
            &[],
        );
    }
}
