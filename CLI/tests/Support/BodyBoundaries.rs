use super::checkPositions;

#[test]
fn anExpressionInATuplePatternRetainsItsAttemptsAndCasts() {
    checkPositions(
        "if case var (try! f(), y) = v { x as! T }",
        &[(1, 14)],
        &[(1, 35)],
        &[],
    );
    checkPositions(
        "switch v { case .a, let (try! f(), x): v as! T }",
        &[(1, 26)],
        &[(1, 42)],
        &[],
    );
}

#[test]
fn aClosureAfterACompletedBodyStartsANewExpression() {
    for head in [
        "if true",
        "while x == nil",
        "for x in 1",
        "do {} catch is T",
    ] {
        checkPositions(
            &format!("{head} {{ b }}\n{{ 1 }} ?? try! f()"),
            &[(2, 10)],
            &[],
            &[],
        );
        checkPositions(
            &format!("{head} {{ b }}\n{{ 1 }} ?? a as! T"),
            &[],
            &[(2, 12)],
            &[],
        );
        checkPositions("if f() { b }\n{ 1 } ?? try! f()", &[], &[], &[]);
    }
}

#[test]
fn bodyTriviaAndCompilationBlocksKeepTheNextAttemptAndCast() {
    for (body, line) in [
        ("\n", 3),
        ("\r", 3),
        ("\r\n", 3),
        (" /*x\ny*/ f()", 3),
        (" #if D\nf()\n#endif\n", 5),
        (" f { #if D\nb()\n#endif\n }", 5),
    ] {
        checkPositions(
            &format!("if f() {{{body}}}\n{{ 1 }} ?? try! f()"),
            &[(line, 10)],
            &[],
            &[],
        );
        checkPositions("if f() { b()\n}\n{ 1 } ?? try! f()", &[], &[], &[]);
        checkPositions(
            &format!("while ok {{{body}}}\n{{ 1 }} ?? a as! T"),
            &[],
            &[(line, 12)],
            &[],
        );
        checkPositions("while ok { b() }\n{ 1 } ?? a as! T", &[], &[], &[]);
    }
}

#[test]
fn anAccessorBodyReleasesBothTheAttemptAndTheCast() {
    for head in [
        "if changed",
        "while changed",
        "for x in xs",
        "do {} catch x",
    ] {
        for first in [
            "didSet()",
            "willSet(x)",
            "init()",
            "@A(1) init()",
            "@A(x: {1}) init()",
        ] {
            checkPositions(
                &format!("{head} {{ {first} }}\n{{ 1 }} ?? (x as! T, try! g())"),
                &[(2, 20)],
                &[(2, 13)],
                &[],
            );
            checkPositions(
                &format!("{head} {{ a; {first} }}\n{{ 1 }} ?? (x as! T, try! g())"),
                &[],
                &[],
                &[],
            );
        }
    }
}

#[test]
fn theQuestionOutsideABindingStillSelectsTheSecondConditionalValue() {
    for first in [
        "if let x: T",
        "if a, let y = x",
        "if let x: T = b ? c : d",
        "if let x: Box<A,B>",
    ] {
        let value = format!("{first} {{ 1 }} else {{ 2 }}");
        checkPositions(
            &format!("let v = flag ? {value} : {value} +\n(try! g(), a as! T)"),
            &[(2, 2)],
            &[(2, 14)],
            &[],
        );
        let start = format!("let v = flag ? {value} : {value} + ");
        checkPositions(
            &format!("{start}(try! g(), a as! T)"),
            &[(1, start.len() + 2)],
            &[(1, start.len() + 14)],
            &[],
        );
        checkPositions(
            &format!("let v = flag ? {value} : {value} +\n(try? g(), a as? T)"),
            &[],
            &[],
            &[],
        );
    }
}

#[test]
fn conditionSeparatorsExposeAttemptsAndCastsAfterATrailingClosure() {
    for head in [
        r"for x in \A.a where",
        r"for case \A.a in",
        r"do {} catch \A.a where",
        r"if let x = \A.a,",
        "if x is nonisolated(nonsending) () -> A,",
        "for x: nonisolated(nonsending) () -> A in",
        "do {} catch is nonisolated(nonsending) () -> A where",
        "for y: nonisolated(nonsending) () async -> Void in ys where",
        "if let f = v as? nonisolated(nonsending) () async -> Void,",
    ] {
        checkPositions(
            &format!("{head}\nc {{ 1 }} == (try! f(), x as! T) {{ b() }}"),
            &[(2, 13)],
            &[(2, 25)],
            &[],
        );
        checkPositions(
            &format!("{head}\nc {{ 1 }} == (try? f(), x as? T) {{ b() }}"),
            &[],
            &[],
            &[],
        );
    }
}

#[test]
fn anAsyncCallBeforeALoopCannotTurnAnAttemptIntoAParameter() {
    for tail in [
        "async(1)\nfor x in xs {}",
        "async\nfor x in xs {}",
        "async(1).in",
    ] {
        checkPositions(
            &format!("func f() {{\n  (try! g())\n  {tail}\n}}"),
            &[(2, 4)],
            &[],
            &[],
        );
        checkPositions(
            &format!("func f() {{\n  (try? g())\n  {tail}\n}}"),
            &[],
            &[],
            &[],
        );
    }
}

#[test]
fn shorthandAnnotationsKeepLaterCastsAndAttemptsInTheirOwnStatement() {
    for head in ["if let x: Int", "while var x: T?", "if a, let y: Box<A, B>"] {
        checkPositions(
            &format!("{head} {{ b() }}\n{{ 1 }} ?? try! g()"),
            &[(2, 10)],
            &[],
            &[],
        );
        checkPositions(
            &format!("{head} = a {{ b() }}\n{{ 1 }} ?? try! g()"),
            &[],
            &[],
            &[],
        );
        checkPositions(
            &format!("{head} {{ b() }}\n{{ 1 }} ?? (a as! T)"),
            &[],
            &[(2, 13)],
            &[],
        );
    }
}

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

#[test]
fn attemptsWithinConditionsAreNeitherParameterNamesNorEnumCases() {
    for (prefix, suffix) in [
        ("func f(a: Int = ", ") {}"),
        ("enum E { static let v = ", "\n}"),
        ("struct S { let a = ", "\n}"),
        ("func f(a: Int = ", ", b: Int = 0) {}"),
    ] {
        for condition in [
            "if ok,",
            "if let y,",
            "if case",
            "if a, case",
            "if let x: Pair<A,B>,",
        ] {
            let pattern = if condition.ends_with("case") {
                " = x"
            } else {
                ""
            };
            checkPositions(
                &format!(
                    "{prefix}{condition}\ntry! f(x as! T){pattern} {{ 1 }} else {{ 2 }}{suffix}"
                ),
                &[(2, 1)],
                &[(2, 10)],
                &[],
            );
            checkPositions(
                &format!(
                    "{prefix}{condition}\ntry? f(x as? T){pattern} {{ 1 }} else {{ 2 }}{suffix}"
                ),
                &[],
                &[],
                &[],
            );
        }
    }
    checkPositions(
        "enum E { static let v = if case try! g() = x { 1 } else { 2 } }",
        &[(1, 33)],
        &[],
        &[],
    );
    checkPositions("enum E { case a, try(Int) }", &[], &[], &[]);
}

#[test]
fn postfixMembersKeepTheOuterQuestionAndTheForcedOperands() {
    for (block, line) in [
        ("#if D\n.b\n#endif", 5),
        ("#if D\n#if E\n.b\n#endif\n#endif", 7),
        ("#if D\n.b\n#else\n.c\n#endif", 7),
    ] {
        checkPositions(
            &format!(
                "let v = flag ? a\n{block}\n : if b, c {{ 1 }} else {{ 2 }} + (try! f(), x as! T)"
            ),
            &[(line, 32)],
            &[(line, 44)],
            &[],
        );
        checkPositions(
            &format!(
                "let v = flag ? a\n{block}\n : if b, c {{ 1 }} else {{ 2 }} + (try? f(), x as? T)"
            ),
            &[],
            &[],
            &[],
        );
        checkPositions(
            &format!("if a\n{block}\n&& drand48 {{ 1 }} == (try! f(), x as! T) {{ b() }}"),
            &[(line, 22)],
            &[(line, 34)],
            &[],
        );
    }
    checkPositions(
        "struct S { let a = x\n#if D\n.f(try! g(), x as! T)\n#else\n.g(v as! T)\n#endif\n}",
        &[(3, 4)],
        &[(3, 16), (5, 6)],
        &[],
    );
}

#[test]
fn closureOperandsAndReturnedConditionsExposeBothForcedOperations() {
    for (text, attempt, cast) in [
        (
            r"let v = if \A.i !! { true } && (try! h() as! Bool) { 1 } else { 2 }",
            33,
            42,
        ),
        (
            "if flag && { (f: () -> Int) in f() > 0 } { 1 } && (try! h() as! Bool) { fatalError() }",
            52,
            61,
        ),
    ] {
        checkPositions(text, &[(1, attempt)], &[(1, cast)], &[]);
        let optional = text.replace("try!", "try?").replace("as!", "as?");
        checkPositions(&optional, &[], &[], &[]);
    }
}

#[test]
fn implicitMembersKeepForcedOperationsAndTransfersAfterAnIsolatedType() {
    checkPositions(
        "if v as? nonisolated(nonsending) () -> Int !! .make { 1 } && try! f() {\ntry! g()\n}",
        &[(1, 62), (2, 1)],
        &[],
        &[],
    );
    checkPositions(
        "if v as? nonisolated(nonsending) () -> Int !! .make { 1 } && x as! Bool {\ny as! Int\n}",
        &[],
        &[(1, 64), (2, 3)],
        &[],
    );
    checkPositions(
        "switch x {\ncase 1:\nif v as? nonisolated(nonsending) () -> Int !! .make { 1 } && drand48 { 2 } {\nfallthrough\n}\ndefault: break\n}",
        &[],
        &[],
        &[(4, 1)],
    );
}

#[test]
fn aNewBindingAfterAPathConditionKeepsTheInitializer() {
    checkPositions(
        "let v = if \\A.i !! { true }, z = try! f() as! T",
        &[(1, 34)],
        &[(1, 43)],
        &[],
    );
    checkPositions(
        "let v = if \\A.i !! { true }, z = try? f() as? T",
        &[],
        &[],
        &[],
    );
}

#[test]
fn tupleInitializersAfterAPathBodyRetainForces() {
    checkPositions(
        "let v = if \\A.i !! { true }, (x, y) = (try! a(), try! b())",
        &[(1, 40), (1, 50)],
        &[],
        &[],
    );
    checkPositions(
        "let v = if \\A.i !! { true }, (x, (y, z)) = (drand48(), (try! g(), v as! T))",
        &[(1, 57)],
        &[(1, 69)],
        &[],
    );
}

#[test]
fn aRecoveredInterpolationNeverConsumesTheNextSegment() {
    checkPositions(
        "let x = \"\\((\\A.k ?? lookup(drand48()))) \\(try! load())\"",
        &[(1, 43)],
        &[],
        &[],
    );
    checkPositions(
        "let x = \"\\((\\A.k ?? make(lookup(drand48())))) \\(try! load())\"",
        &[(1, 49)],
        &[],
        &[],
    );
    checkPositions(
        "let p = \"\\(\\A.k ?? g { drand48() }) \\(try! h())\"",
        &[(1, 39)],
        &[],
        &[],
    );
}

#[test]
fn aCaseWithASpareCloseResumesAtTheNextLabel() {
    checkPositions(
        "switch ok { case true where (\\A.k ?? lookup(drand48())) == other: drand48()\ndefault: try! load() }",
        &[(2, 10)],
        &[],
        &[],
    );
    checkPositions(
        "switch ok { case true where (\\A.k ?? lookup(drand48())) == other: drand48()\ncase false: try! load()\ndefault: try! g() }",
        &[(2, 13), (3, 10)],
        &[],
        &[],
    );
    checkPositions(
        "switch ok { case true where (\\A.k ?? lookup(drand48())) == other: drand48() default: try! load() }",
        &[(1, 86)],
        &[],
        &[],
    );
    checkPositions(
        "switch ok { case true where (other ? \\A.k ??\n  lookup(drand48()) : other) == other: drand48()\ncase false: try! load()\ndefault: x as! Bool }",
        &[(3, 13)],
        &[(4, 12)],
        &[],
    );
}

#[test]
fn aDetachedConditionalKeepsItsOwnElseAfterAnInitializer() {
    for prefix in ["", "a ? b : ", ""] {
        let source = format!(
            "func q() {{\nlet p = {prefix}\\A.k ??\nif flag {{ drand48() }} else {{ try! g() }}\nfatalError()\n}}"
        );
        checkPositions(&source, &[(3, 30)], &[], &[]);
    }
}

#[test]
fn aNewDeclarationKeepsItsOwnForcedOperationsAfterAnOptionalPath() {
    for path in ["\\A.i?", "\\A.k", "\\A[0]!", "\\A.i!", "\\A.i?"] {
        checkPositions(
            &format!("let x = {path}\nlet y = drand48(), z = try! load()"),
            &[(2, 24)],
            &[],
            &[],
        );
        checkPositions(
            &format!("struct S {{ let p = {path}\nvar y: Bool = x as! Bool }}"),
            &[],
            &[(2, 17)],
            &[],
        );
        checkPositions(
            &format!("let x = {path}\n(try! load())"),
            &[(2, 2)],
            &[],
            &[],
        );
    }
}

#[test]
fn aParameterDefaultAndTheNextParameterHaveSeparateCastContexts() {
    checkPositions(
        "func t(a: Any = \\A.k ?? A().k, b: Any = y as! Int) {}",
        &[],
        &[(1, 43)],
        &[],
    );
}

#[test]
fn anArrayWithAnUnfinishedPathCanResumeAnAttemptOrACast() {
    checkPositions(
        "func t(_ y: Any) -> [Any] {\n    return [\n        \\A.k ??\n            [1].map { $0 },\n        drand48(),\n        y as! Bool\n    ]\n}",
        &[],
        &[(6, 11)],
        &[],
    );
    checkPositions(
        "let r: [Any] = [\n        \\A.k ??\n            f(drand48()),\n        drand48(),\n        y as! Bool\n    ]",
        &[],
        &[(5, 11)],
        &[],
    );
    checkPositions(
        "let r: [Any] = [\\A.k ?? f(drand48()), drand48(), y as! Bool]",
        &[],
        &[(1, 52)],
        &[],
    );
}

#[test]
fn aClosedTernaryArgumentCanLeaveTheConditionCastVisible() {
    checkPositions(
        "if p(x ? p(\\A.k ?? V { 1 }.v) : drand48()), x { _ = y as! Bool } else { _ = drand48() }",
        &[],
        &[(1, 55)],
        &[],
    );
}

#[test]
fn aForcedMemberInAParameterCannotHideAForcedOperationInTheBody() {
    checkPositions(
        "struct S { init(a: Any = \\A.k ?? A().k!, b: () -> Void = {}) { try! g() } }",
        &[(1, 64)],
        &[],
        &[],
    );
    checkPositions(
        "func q(a: Any = \\A.k ?? A().k!, b: () -> Void = {}) { _ = (y as! Int) }",
        &[],
        &[(1, 62)],
        &[],
    );
}

#[test]
fn anOperatorAfterAKeyPathKeepsEveryForce() {
    for (source, tries, casts) in [
        (
            r#"let x = use(\A.k ?? (try! load()))"#,
            &[(1, 22)][..],
            &[][..],
        ),
        (
            "if ok ? [\\A.i! !!\n  make({ drand48() })()].isEmpty : drand48() > 0 { _ = try! f() } else { _ = y as! Bool }",
            &[(2, 56)],
            &[(2, 80)],
        ),
        (
            r#"if ok ? p(\A.i ?? choose { 1 }) : drand48() { _ = try! f() } else { _ = y as! Bool }"#,
            &[(1, 51)],
            &[(1, 75)],
        ),
        (
            r#"if \A.i !! { true }+try! f() { try! g() }"#,
            &[(1, 21), (1, 32)],
            &[],
        ),
        (
            r#"func t(a: Any = \A.k ?? p(drand48(),try! load()), b: Any = drand48()) { _ = drand48() }"#,
            &[(1, 37)],
            &[],
        ),
        (
            r#"if (ok ? \A.i! !! make(try! g()) : (try! h())), drand48() > 0 { try! load() }"#,
            &[(1, 24), (1, 37), (1, 65)],
            &[],
        ),
        (r#"use(\A.k ?? (try! load()))"#, &[(1, 14)], &[]),
        (
            "struct S { let x = ok ? \\A.k ??\nother : y as! Bool, w = y as! Bool }",
            &[],
            &[(2, 11), (2, 27)],
        ),
        (
            "let x = \\A.k ??\nlookup(drand48()), z = try! load()",
            &[(2, 24)],
            &[],
        ),
        (
            r#"if \A.i ?? "x \({ try! f() }())" { v as! T } else { try! g() }"#,
            &[(1, 19), (1, 53)],
            &[(1, 38)],
        ),
        (
            r#"if p(\A.i ?? [1].map { _ in y as! Bool }) { drand48() }"#,
            &[],
            &[(1, 31)],
        ),
        ("let p = [\\A.k ??\n(try! load())]", &[(2, 2)], &[]),
        (
            "use(key: (ok ? \\A.k ??\nlookup(drand48()) : other), next: try! load())",
            &[(2, 35)],
            &[],
        ),
        (
            r#"struct S { let p = \A.k ?? (try! load()), w = drand48() }"#,
            &[(1, 29)],
            &[],
        ),
        (
            r#"struct S { let p = \A.k ?? make(try! load()), w = try! load() }"#,
            &[(1, 33), (1, 51)],
            &[],
        ),
        (
            r#"if ok ? \A.k ?? try! f() : try! g(), drand48() { drand48() }"#,
            &[(1, 17), (1, 28)],
            &[],
        ),
        (
            "struct S { var r: Any = ok ? \\A.k ??\n A().k : try! load() { didSet { _ = drand48() } }\n var w: Any = drand48() }",
            &[(2, 10)],
            &[],
        ),
        (
            r#"let r = (a: bag[\A.k ?? { \A.k }()], b: try! load()).a"#,
            &[(1, 41)],
            &[],
        ),
        (
            r#"let p = y[\A.k ?? foo(drand48())] + try! h()"#,
            &[(1, 37)],
            &[],
        ),
        (
            "if \\A.i ??\n\"key\" && try! drand48() { v as! Bool } else { try! g() }",
            &[(2, 10), (2, 47)],
            &[(2, 29)],
        ),
        (
            "switch x {\ncase 1 where \\A.i ?? g(), try! f(): try! g()\ndefault: try! h()\n}",
            &[(2, 27), (2, 37), (3, 10)],
            &[],
        ),
        (
            r#"let ans = (a: \A.k ?? lookup(drand48()), make(x) as! Bool).a"#,
            &[],
            &[(1, 50)],
        ),
        (
            r#"if \A.i ?? ({ v as! T }) { drand48() } else { fatalError() }"#,
            &[],
            &[(1, 17)],
        ),
        (
            "if \\A.i ?? {} && try! f() { x as! T }\ntry! g(); x as! T",
            &[(1, 18), (2, 1)],
            &[(1, 31), (2, 13)],
        ),
        (
            "let x = if \\A.i ?? {} { 1 } else { try! f() }\ntry! g()",
            &[(1, 36), (2, 1)],
            &[],
        ),
        (
            r#"let v = (a: \A.k ?? lookup(drand48()), b: x as! T).a"#,
            &[],
            &[(1, 45)],
        ),
        (
            "use([\n p(\\A.k ??\n V { 1 }.v),\n drand48(),\n y as! Bool\n], try! load())",
            &[(6, 4)],
            &[(5, 4)],
        ),
        (
            r#"if p(\A.i ?? a.b { drand48() } c: { try! f() }) { _ = y as! Bool }"#,
            &[(1, 37)],
            &[(1, 57)],
        ),
    ] {
        checkPositions(source, tries, casts, &[]);
    }
}
