use super::{Assertion, Bundle, Failure, Fatal, Key};

fn localized(input: &str, key: &[(usize, usize)], hasBundle: bool) {
    Key.positions(input, key);
    Bundle.positions(input, if hasBundle { &[] } else { &[(1, 1)] });
}

#[test]
fn aMissingMessageAndOneEmptyStringReportAtTheName() {
    Failure.positions("XCTFail(); XCTFail(\"reason\"); XCTFail(\"\"); XCTFail(#\"\"#); XCTFail(\" \", file: #file)\n", &[(1, 1), (1, 31), (1, 44)]);
    Fatal.positions("fatalError(); fatalError(\"stop\"); fatalError(\"\"); fatalError(#\"\"#); fatalError(\"\", line: 0)\n", &[(1, 1), (1, 35), (1, 51)]);
    Failure.positions("XCTFail(file: \"\"); XCTFail(message: \"\", file: \"\"); XCTFail(\"\"); XCTFail(\"\") {}\n", &[(1, 1), (1, 52), (1, 65)]);
    Fatal.positions(
        "fatalError(line: 0); fatalError(file: \"\"); fatalError(\" \"); fatalError(\"\") {}\n",
        &[(1, 22), (1, 61)],
    );
    Failure.positions("XCTFail(\"\"); XCTFail( /* reason */ ); XCTFail(\"\" + \"\"); XCTFail(#\"\"#); XCTFail(#\" \"#)\n", &[(1, 1), (1, 14), (1, 57)]);
    Failure.positions(
        "XCTFail(\"\\(x)\"); XCTFail(#\"\\#(x)\"#); XCTFail(comment: \"\")\n",
        &[(1, 38)],
    );
    Failure.positions("XCTFail(\"\"\"\n\n\"\"\"); XCTFail(\"\"\"\n  \n  \"\"\"); XCTFail(\"\"\"\n xxx\n \"\"\")\n", &[(1, 1), (3, 7)]);
}

#[test]
fn onlyAnUnlabeledFalseLiteralInTheFirstArgumentTriggersTheAssertion() {
    Assertion.positions("assert(false); assert(true); assert(false, \"x\"); assert(condition: false); assert((false))\n", &[(1, 1), (1, 30)]);
    Assertion.positions("precondition(false); Swift.assert(false); assertionFailure(); assert(false && x); assert(!true); assert(/*a*/ false)\n", &[(1, 98)]);
    Assertion.positions("assert(false, file: #file, line: 1); assert(false == false); assert(false, { assert(false) }())\n", &[(1, 1), (1, 62), (1, 78)]);
    Assertion.positions(
        "assert(false, \"msg\"); assert(`false`); assert(false as Bool); assert(false ? a : b)\n",
        &[(1, 1)],
    );
}

#[test]
fn theKeyAndCommentHaveIndependentLocationsAndOnlyDirectLabelsCount() {
    localized(
        "NSLocalizedString(key, comment: text)\n",
        &[(1, 19), (1, 33)],
        false,
    );
    localized(
        "NSLocalizedString(\"key\", bundle: .main, comment: \"label\")\n",
        &[],
        true,
    );
    localized(
        "NSLocalizedString(\"key_\\(id)\", comment: \"a\")\n",
        &[(1, 19)],
        false,
    );
    localized(
        "NSLocalizedString(\"key\", comment: \"\\(name)\")\n",
        &[(1, 35)],
        false,
    );
    localized(
        "NSLocalizedString(comment: note, arg, comment: other)\n",
        &[(1, 28), (1, 34)],
        false,
    );
    localized(
        "NSLocalizedString(outer(inner, x), bundle: bundle, comment: true)\n",
        &[(1, 19), (1, 61)],
        true,
    );
    localized(
        "NSLocalizedString((\"x\"), comment: value)\n",
        &[(1, 19), (1, 35)],
        false,
    );
    localized(
        "NSLocalizedString(\"a\", key, comment: \"b\")\n",
        &[],
        false,
    );
    localized(
        "NSLocalizedString(\"a\", `bundle`: .main, `comment`: name)\n",
        &[],
        false,
    );
    localized(
        "NSLocalizedString(key, nested: f(bundle: .main), comment: other)\n",
        &[(1, 19), (1, 59)],
        false,
    );
    localized(
        "NSLocalizedString(\"a\", bundle: .module, comment: text)\n",
        &[(1, 50)],
        true,
    );
    localized("NSLocalizedString(\"a\", comment: \"b\")\n", &[], false);
    localized("NSLocalizedString(\"a\")\n", &[], false);
    localized(
        "NSLocalizedString(comment: first, key, bundle: nil)\n",
        &[(1, 28), (1, 35)],
        true,
    );
    localized(
        "NSLocalizedString(\"a\", comment: \"b\", comment: second)\n",
        &[],
        false,
    );
    localized(
        "NSLocalizedString(bundle: other, comment: c, key)\n",
        &[(1, 43), (1, 46)],
        true,
    );
    Key.positions(
        "let _ = NSLocalizedString(\n  item,\n  comment: note\n)\n",
        &[(2, 3), (3, 12)],
    );
    Bundle.positions(
        "let _ = NSLocalizedString(\n  item,\n  comment: note\n)\n",
        &[(1, 9)],
    );
}

#[test]
fn aSequenceOfStaticStringsRemainsStaticUntilOneOperandRequiresEvaluation() {
    localized(
        "NSLocalizedString(\"a\" + \"b\", comment: \"c\" + \"d\")\n",
        &[],
        false,
    );
    localized(
        "NSLocalizedString(\"a\", comment: \"b\" + extra)\n",
        &[(1, 33)],
        false,
    );
    localized(
        "NSLocalizedString(\"a\", comment: \"b\" + \"\\(id)\")\n",
        &[(1, 33)],
        false,
    );
    localized(
        "NSLocalizedString(#\"a\"#, comment: #\"\\(id)\"#)\n",
        &[],
        false,
    );
    localized(
        "NSLocalizedString(#\"\\#(id)\"#, comment: #\"key\"#)\n",
        &[(1, 19)],
        false,
    );
    localized(
        "NSLocalizedString(\"a\" == \"b\", comment: \"c\" * \"d\")\n",
        &[],
        false,
    );
}

#[test]
fn aGenericCommaStaysInsideTheTypeButAComparisonSeparatesArguments() {
    localized(
        "NSLocalizedString(key: a < b, c > d, comment: m)\n",
        &[(1, 31), (1, 47)],
        false,
    );
    localized(
        "NSLocalizedString(key: A<B,C>.k, comment: n)\n",
        &[(1, 43)],
        false,
    );
    localized(
        "NSLocalizedString(key: A<B,C>(x), comment: n)\n",
        &[(1, 44)],
        false,
    );
    localized(
        "NSLocalizedString(key: A<B<C,D>,E>.k, comment: n)\n",
        &[(1, 48)],
        false,
    );
    localized(
        "NSLocalizedString(key: A<B,C>?.k, comment: n)\n",
        &[(1, 44)],
        false,
    );
    localized(
        "NSLocalizedString(key: A<B,C>!, comment: n)\n",
        &[(1, 42)],
        false,
    );
    localized(
        "NSLocalizedString(key: a < b, c > (d), comment: m)\n",
        &[(1, 49)],
        false,
    );
    localized(
        "NSLocalizedString(key: a < b, c >\n(d), comment: m)\n",
        &[(1, 31), (2, 15)],
        false,
    );
    localized(
        "NSLocalizedString(value: A<X,Y>.key, bundle: .module, comment: description, localKey)\n",
        &[(1, 64), (1, 77)],
        true,
    );
    localized(
        "NSLocalizedString(key: T<A,B>.c, item, comment: text)\n",
        &[(1, 34), (1, 49)],
        false,
    );
    localized(
        "NSLocalizedString(key: test as A<B,C>, item, comment: text)\n",
        &[(1, 40), (1, 55)],
        false,
    );
    localized(
        "NSLocalizedString(key: test is A<B,C>, item, comment: text)\n",
        &[(1, 40), (1, 55)],
        false,
    );
    localized(
        "NSLocalizedString(key: T<A<(B,C), D>, E>.name, item, comment: note)\n",
        &[(1, 48), (1, 63)],
        false,
    );
    localized(
        "NSLocalizedString(key: T<A<B,C>&D, E>.name, item, comment: note)\n",
        &[(1, 45), (1, 60)],
        false,
    );
    localized(
        "NSLocalizedString(key: a < b, c > .d, tail)\n",
        &[(1, 39)],
        false,
    );
    localized(
        "NSLocalizedString(key: a < y, c > +d, tail)\n",
        &[(1, 31)],
        false,
    );
    localized(
        "NSLocalizedString(key: A<B, C>.x, bundle: nested(x, y), comment: note)\n",
        &[(1, 66)],
        true,
    );
    localized(
        "NSLocalizedString(key: A<B,C>.key, other, bundle: nil, comment: text)\n",
        &[(1, 36), (1, 65)],
        true,
    );
}

// A comma belonging to the type leaves the first unlabeled value static.
// In a comparison it exposes a dynamic argument. Check both argument orders.
fn checkOperands(cases: &[(&str, Option<usize>, usize, usize)]) {
    for &(operand, extra, key, note) in cases {
        let left =
            format!("NSLocalizedString(bundle: A<{operand}, V>.x, \"key\", comment: \"note\")\n");
        if let Some(column) = extra {
            localized(&left, &[(1, column)], true);
        } else {
            localized(&left, &[], true);
        }

        let right = format!("NSLocalizedString(key: A<X, {operand}> (c), k, comment: n)\n");
        localized(&right, &[(1, key), (1, note)], false);
    }
}

#[test]
fn aTypeGroupCanContainNamesButNotArithmetic() {
    checkOperands(&[
        ("(x, y)", None, 42, 54),
        ("(x,1)", Some(36), 29, 53),
        ("(x: T)", None, 42, 54),
        ("[a:b,c:d]", Some(40), 29, 57),
        ("[T: V]", None, 42, 54),
        ("(a + b)", Some(38), 29, 55),
        ("[Vector<1, Int>]", None, 52, 64),
        ("[a ?? b]", Some(39), 29, 56),
        ("[T]", None, 39, 51),
        ("x.y.0", Some(36), 29, 53),
        ("T.self", None, 42, 54),
        ("(1, 2)", Some(37), 29, 54),
        ("T.is", None, 40, 52),
        ("[x:1]", Some(36), 29, 53),
        ("[T??]", None, 41, 53),
        ("[(x as T)]", Some(41), 29, 58),
        ("[a, b]", Some(37), 29, 54),
        ("[~P]", None, 40, 52),
        ("(x, y)", None, 42, 54),
    ]);
}

#[test]
fn onlyAnIntegerCanFillANumericArgument() {
    checkOperands(&[
        ("-1", None, 38, 50),
        ("-1.5", Some(35), 29, 52),
        ("-0xDEAD", None, 43, 55),
        ("-0x1p2", Some(37), 29, 54),
        ("-0o123", None, 42, 54),
        ("-1e-3", Some(36), 29, 53),
        ("-z", Some(33), 29, 50),
        ("-7.3e4", Some(37), 29, 54),
        ("-0xDEAD", None, 43, 55),
    ]);
}

#[test]
fn aTypeCanHaveAttributesEffectsAndQualifiedComponents() {
    checkOperands(&[
        ("@A<T> [Foo]", None, 47, 59),
        ("x()", Some(34), 29, 51),
        ("@A(x + 1) T", None, 47, 59),
        ("(x is T)", Some(39), 29, 56),
        ("@A.B<T>(x) ~P", None, 49, 61),
        ("x[0]", Some(35), 29, 52),
        ("() async throws(X<T>) -> Y", None, 62, 74),
        ("[x: (a - b)]", Some(43), 29, 60),
        ("() throws(X) -> Y", None, 53, 65),
        ("(x(foo), y)", Some(42), 29, 59),
        ("T<F>& ~Q", None, 44, 56),
        ("a ~ b", Some(36), 29, 53),
        ("T.Type", None, 42, 54),
        ("(a,b).self", None, 46, 58),
        ("@A<T> [Foo]", None, 47, 59),
    ]);
}

#[test]
fn aBareModifierAndAnOperandDoNotFormTypes() {
    checkOperands(&[
        ("some ~P", None, 43, 55),
        ("any", Some(34), 29, 51),
        ("some", Some(35), 29, 52),
        ("each", Some(35), 29, 52),
        ("copy x", Some(37), 29, 54),
        ("await a", Some(38), 29, 55),
        ("(T, -1)", Some(38), 29, 55),
        ("(x: 1)", Some(37), 29, 54),
        ("some ~P", None, 43, 55),
    ]);
}

#[test]
fn aJoinedTildeCanBeAnOperatorInAnExpression() {
    checkOperands(&[
        ("[Foo<~P>]", Some(40), 29, 57),
        ("~Copyable", Some(40), 45, 57),
        ("~P & Q.Type", Some(42), 47, 59),
        ("X<~P> & Q", Some(40), 29, 57),
        ("[~P]", None, 40, 52),
        ("[Foo<~P>]", Some(40), 29, 57),
    ]);
}

#[test]
fn aCastOrKeyPathRootAlreadyRequiresAType() {
    for (operand, cast, path) in [
        ("~Copyable", 48, 46),
        ("[Foo<~P>]", 48, 46),
        ("X<~P> & Q", 48, 46),
        ("@A<T> [Foo]", 50, 48),
        ("T.self", 45, 43),
        ("T.is", 43, 41),
        ("-0xDEAD", 46, 44),
        ("~Copyable", 48, 46),
    ] {
        localized(
            &format!("NSLocalizedString(key: x as Box<{operand}, U>, k, comment: n)\n"),
            &[(1, cast), (1, cast + 12)],
            false,
        );
        localized(
            &format!("NSLocalizedString(key: \\Box<{operand}, B>.x, k, comment: n)\n"),
            &[(1, path), (1, path + 12)],
            false,
        );
    }
}

#[test]
fn anArgumentLabelEndsThePendingComparison() {
    localized(
        "NSLocalizedString(key: a < b, comment: c > .zero)\n",
        &[(1, 40)],
        false,
    );
    localized(
        "NSLocalizedString(key: a < b, bundle: c > .zero)\n",
        &[],
        true,
    );
    localized(
        "NSLocalizedString(key: x < y, foo<A, B>.name, other: a > .z)\n",
        &[(1, 31)],
        false,
    );
    localized(
        "NSLocalizedString(bundle: a < b, comment: c > .zero, comment: comment)\n",
        &[(1, 43)],
        true,
    );
    localized(
        "NSLocalizedString(key: A<@A(x: 2) (P, R), Q>.x, k, comment: n)\n",
        &[(1, 49), (1, 61)],
        false,
    );
    localized(
        "NSLocalizedString(key: a < b, comment: c > d)\n",
        &[(1, 40)],
        false,
    );
}

#[test]
fn aCallInsideAnAttributeHasItsOwnArguments() {
    let nested = "NSLocalizedString(key: A<@A(NSLocalizedString(inner, comment: note)) (X, Y), Z>.x, k, comment: n)\n";
    Key.positions(nested, &[(1, 47), (1, 63), (1, 84), (1, 96)]);
    Bundle.positions(nested, &[(1, 1), (1, 29)]);
    let specialized = "NSLocalizedString(key: A<@A(NSLocalizedString(key: Box<P, Q>.x, inner, comment: note)) [P], Q>.x, k, comment: n)\n";
    Key.positions(specialized, &[(1, 65), (1, 81), (1, 99), (1, 111)]);
    Bundle.positions(specialized, &[(1, 1), (1, 29)]);
    localized(
        "NSLocalizedString(key: A<@Box<P>(f(1, 2)) [T: U], V>.x, k, comment: n)\n",
        &[(1, 57), (1, 69)],
        false,
    );
    localized(
        "NSLocalizedString(key: A<@Box<P>(f(1, 2)) [x, y], V>.x, k, comment: n)\n",
        &[(1, 51), (1, 69)],
        false,
    );
    localized(
        "NSLocalizedString(key: A<@Box<P>(f(1, 2)) ([T], V), X>.x, k, comment: n)\n",
        &[(1, 59), (1, 71)],
        false,
    );
}

#[test]
fn aNestedValueCallMakesTheSurroundingAnglesComparisons() {
    let left =
        "NSLocalizedString(key: A<NSLocalizedString(key, comment: t), V>.x, k, comment: n)\n";
    let right =
        "NSLocalizedString(key: A<X, NSLocalizedString(key, comment: t)> (w), k, comment: n)\n";
    for _ in 0..2 {
        Key.positions(left, &[(1, 44), (1, 58), (1, 62), (1, 80)]);
        Bundle.positions(left, &[(1, 1), (1, 26)]);
        Key.positions(right, &[(1, 29), (1, 47), (1, 61), (1, 82)]);
        Bundle.positions(right, &[(1, 1), (1, 29)]);
    }
    let tuple =
        "NSLocalizedString(key: A<(NSLocalizedString(key, comment: t), F), T>.x, k, comment: n)\n";
    Key.positions(tuple, &[(1, 45), (1, 59), (1, 67), (1, 85)]);
    Bundle.positions(tuple, &[(1, 1), (1, 27)]);
    let dictionary = "NSLocalizedString(key: A<X, [T: NSLocalizedString()]> (w), k, comment: n)\n";
    Key.positions(dictionary, &[(1, 29), (1, 72)]);
    Bundle.positions(dictionary, &[(1, 1), (1, 33)]);
}

#[test]
fn aComparisonInsideAnAttributeCannotAbandonTheOuterType() {
    let inner =
        "NSLocalizedString(key: A<@A(NSLocalizedString(key: x < y)) [P], V>.x, k, comment: n)\n";
    let tuple = "NSLocalizedString(key: A<(@A(NSLocalizedString(key: x < y)) [P], P), V>.x, k, comment: n)\n";
    let second =
        "NSLocalizedString(key: A<X, @A(NSLocalizedString(key: x < y)) [P]>.x, k, comment: n)\n";
    for _ in 0..2 {
        Key.positions(inner, &[(1, 71), (1, 83)]);
        Bundle.positions(inner, &[(1, 1), (1, 29)]);
        Key.positions(tuple, &[(1, 76), (1, 88)]);
        Bundle.positions(tuple, &[(1, 1), (1, 30)]);
        Key.positions(second, &[(1, 71), (1, 83)]);
        Bundle.positions(second, &[(1, 1), (1, 32)]);
    }
    let two = "NSLocalizedString(key: A<@A(NSLocalizedString(key: x < y, Foo(bar: 1 > 2)), NSLocalizedString(\"ok\",bundle:.module,comment:\"note\")) (P) -> Q, V>.x, k, comment: n)\n";
    Key.positions(two, &[(1, 59), (1, 148), (1, 160)]);
    Bundle.positions(two, &[(1, 1), (1, 29)]);
}

#[test]
fn aCastCanEndInsideTheOperatorAfterItsClosingAngle() {
    for (expression, key, comment) in [
        ("A<B,C>+other", 28, 53),
        ("x as A<B,C>+other", 43, 58),
        ("x is A<B,C>+other", 43, 58),
        ("\\A<B,C>+other", 39, 54),
        ("x as? A<B,C>+other", 44, 59),
        ("x as! A<B,C>+other", 44, 59),
        ("x as A<B,C>>&other", 44, 59),
        ("x as A<B,C<D,E>?>+other", 49, 64),
        ("x as A<B,C<D,E>>+other", 48, 63),
        ("x as A<X,Y>.B<C,D>+other", 50, 65),
        ("\\A<X,Y>.B<C,D>+other", 36, 61),
        ("x is A<B,C>+X<D,E> + y", 40, 63),
        ("A<B,C>!=other", 39, 54),
        ("A<B,C>!+other", 39, 54),
        ("A<B,C>?+other", 39, 54),
        ("A<B,C>+other", 28, 53),
    ] {
        localized(
            &format!("NSLocalizedString(key: {expression}, item, comment: desc)\n"),
            &[(1, key), (1, comment)],
            false,
        );
    }
    // Xcode counts the three UTF-8 bytes of the operator.
    localized(
        "NSLocalizedString(key: x as A<B,C>⊕other, item, comment: desc)\n",
        &[(1, 45), (1, 60)],
        false,
    );
}

#[test]
fn aPrefixAmpersandStartsAnOperandButAnInfixAmpersandCanFollowAType() {
    for (expression, key, comment) in [
        ("a < b, c > &x", 31, 54),
        ("a < b, c > & x", 40, 55),
        ("a < b, c >&x", 38, 53),
        ("a < b, c >& x", 31, 54),
        ("a < b, c > /* */&x", 31, 59),
        ("a < b, c > &/* */x", 44, 59),
        ("t<A<B,C>&F,G> + m", 35, 58),
        ("\\A<X,Y>&U<V,W> + other", 36, 63),
        ("a < b, c > &x", 31, 54),
    ] {
        localized(
            &format!("NSLocalizedString(key: {expression}, item, comment: desc)\n"),
            &[(1, key), (1, comment)],
            false,
        );
    }
}

#[test]
fn anEmptyLineAndAContinuationHaveDifferentMessageContents() {
    for (check, function) in [(&Failure, "XCTFail"), (&Fatal, "fatalError")] {
        for newline in ["\n", "\r", "\r\n"] {
            for hashes in ["", "#", "##"] {
                let open = format!("{function}({hashes}\"\"\"{newline}");
                let end = format!("  \"\"\"{hashes})");
                let empty = format!("{open}  {newline}{end}");
                let continued = format!("{open}  \\{hashes}{newline}  {newline}{end}");
                check.positions(&format!("{open}{end}"), &[]);
                check.positions(&empty, &[(1, 1)]);
                check.positions(&continued, &[]);
                check.positions(&empty, &[(1, 1)]);
            }
        }
    }
}

#[test]
fn assignmentAndConditionalSyntaxDoNotJoinStaticStringOperands() {
    for (operator, expected) in [
        ("==", false),
        ("=", true),
        ("??", false),
        ("?", true),
        ("+", false),
    ] {
        let source = format!("NSLocalizedString(\"a\" {operator} \"b\", comment: \"c\")\n");
        localized(&source, if expected { &[(1, 19)] } else { &[] }, false);
    }
    localized(
        "NSLocalizedString(\"a\" ? \"x\" : \"b\", comment: \"c\")\n",
        &[(1, 19)],
        false,
    );
}

#[test]
fn endOfInputConfirmsACompleteSpecializationWithoutAnOperatorSuffix() {
    for suffix in [">", "> // closing", ">\n", ">)"] {
        localized(&format!("NSLocalizedString(key: A<B,C{suffix}"), &[], false);
    }
    for suffix in [">+", ">&", ">>", ">=", ""] {
        localized(
            &format!("NSLocalizedString(key: A<B,C{suffix}"),
            &[(1, 28)],
            false,
        );
    }
}

#[test]
fn contextualModifiersCanAlsoNameTheLeftOperandOfAComparison() {
    for (value, column) in [
        ("any < b, c > d", 33),
        ("some < b, c > d", 34),
        ("any(x) < b, c > d", 36),
        ("any.foo < b, c > d", 37),
        ("any P<B,C>+x", 38),
        ("x is some P<B,C>+x", 44),
        ("x is any P<B,C>+x", 43),
        ("some<A,B>.member", 42),
    ] {
        localized(
            &format!("NSLocalizedString(key: {value}, item, comment: \"c\")"),
            &[(1, column)],
            false,
        );
    }
}

#[test]
fn onlyAnEligibleNameCanBeginAnotherSpecialization() {
    for (value, column) in [
        ("x as T.Type<B,C>.x", 38),
        ("x is T.Type<B,C>.x", 38),
        ("T.Type<B,C>.x", 39),
        ("false<B,C>.x", 32),
        ("t.false<B,C>.x", 40),
        ("(value)<B,C>.x", 34),
        ("Box<T><B,C>.x", 33),
        ("foo()<B,C>.x", 32),
        ("x!<B,C>.x", 29),
        ("a is [T]<B,C>.x", 35),
        ("12<B,C>.x", 29),
    ] {
        localized(
            &format!("NSLocalizedString(key: {value}, item, comment: \"c\")"),
            &[(1, column)],
            false,
        );
    }
}

fn lookupPositions(cases: &[(&str, usize)]) {
    for (expression, column) in cases {
        localized(
            &format!("NSLocalizedString(key: {expression}, item, comment: \"c\")"),
            &[(1, *column)],
            false,
        );
    }
}

#[test]
fn anImplicitMemberLeavesTheCommaBetweenComparisonOperands() {
    lookupPositions(&[
        (".c<S,X>.k", 29),
        ("a.c<S,X>.k", 36),
        ("-.c<S,X>.k", 30),
        ("a == .c<S,X>.k", 34),
        ("a ? b : .c<S,X>.k", 37),
        ("await .c<S,X>.k", 35),
        ("unsafe .c<S,X>.k", 36),
        ("try .c<S,X>.k", 33),
        ("a?.c<S,X>.k", 37),
        ("a!.c<S,X>.k", 37),
        ("a[0].c<S,X>.k", 39),
        ("a<T>.c<S,X>.k", 39),
        ("a.unsafe.c<S,X>.k", 43),
        ("\\.c<S,X>.k", 36),
        ("\\Root.c<S,X>.k", 40),
        (".c<S,X>()", 29),
    ]);
    localized("NSLocalizedString(any: .c<S,X>.k)", &[(1, 29)], false);
}

#[test]
fn onlyTheRootOfAKeyPathCanEndInAMetatype() {
    lookupPositions(&[
        ("\\Root.Type<S,X>.k", 37),
        ("\\.Type<S,X>.k", 39),
        ("\\Root.Protocol<S,X>.k", 41),
        ("\\Root.A.Type<S,X>.k", 45),
        ("\\.Protocol<S,X>.k", 43),
        ("\\Root<S>.Type<S,X>.k", 40),
        ("\\Root?.Type<S,X>.k", 38),
        ("\\Root.Type.Type<S,X>.k", 42),
        ("\\Root[0].Type<S,X>.k", 46),
        ("\\[Root].Type<S,X>.k", 39),
        ("\\(Root).Type<S,X>.k", 39),
        ("\\Root.Type<S,X>()", 37),
        ("T.Type<S,X>.k", 39),
        ("any T.Type<S,X>.k", 37),
    ]);
}

#[test]
fn anOperatorCanEndAKeyPathOrTypeBeforeASecondComparison() {
    lookupPositions(&[
        ("\\Root<S,X>+A<S,X>+z", 39),
        ("\\Root<S,X>+x", 38),
        ("\\Root ? x : A<S,X>+z", 40),
        ("\\Root<S,X> & A<S,X>+z", 41),
        ("\\Root<S,X>.p<A,B>+z", 39),
        ("\\.c<S,X>+z", 30),
        ("\\Root<~S,X>.k", 39),
        ("a is S ? v : A<S,X>+z", 41),
        ("a as S ? v : A<S,X>+z", 41),
        ("a is S && A<S,X>+z", 38),
        ("a as S && A<S,X>+z", 38),
        ("a is P<S,X>+A<B,C>+z", 40),
        ("any P<S,X>+v", 38),
    ]);
    localized(
        "NSLocalizedString(is: A<B,C>+x, item, comment: \"c\")",
        &[(1, 27)],
        false,
    );
    localized(
        "NSLocalizedString(is: T.Type<B,C>.x, item, comment: \"c\")",
        &[(1, 38)],
        false,
    );
}

#[test]
fn aContextualWordCanNameTheTypeAfterAModifierOrComposition() {
    lookupPositions(&[
        ("A<any some,X>.k", 41),
        ("A<any,X>.k", 30),
        ("A<some any,X>.k", 41),
        ("A<some,X>.k", 31),
        ("A<each any,X>.k", 41),
        ("A<each,X>.k", 31),
        ("A<any any,X>.k", 40),
        ("A<A & any,X>.k", 40),
        ("A<A & some,X>.k", 41),
        ("A<A & each,X>.k", 41),
        ("A<~any,X>.k", 31),
        ("A< ~any,X>.k", 38),
        ("A<~some,X>.k", 32),
        ("A< ~each,X>.k", 39),
        ("A<some each,X>.k", 42),
        ("A<each some,X>.k", 42),
        ("A<each each,X>.k", 42),
        ("x as A<~any,X>.k", 42),
        ("\\Root<~each,X>.k", 42),
        ("x is A<~some,X>.k", 43),
    ]);
}

#[test]
fn aBareAnyAndARepeatPrefixDoNotSupplyGenericMemberBases() {
    lookupPositions(&[
        ("Any<S,X>.k", 30),
        ("T.Any<S,X>.k", 38),
        ("`Any`<S,X>.k", 38),
        ("a is Any<S,X>.k", 35),
        ("a as Any<S,X>.k", 35),
        ("\\Any<S,X>.k", 31),
        ("repeat .c<S,X>.k", 36),
        ("a.repeat .c<S,X>.k", 44),
        ("repeat.c<S,X>.k", 35),
        ("unsafe.c<S,X>.k", 41),
        ("a.unsafe .c<S,X>.k", 44),
        ("unsafe .c<S,X>.k", 36),
        ("yield .c<S,X>.k", 41),
        ("a as await.c<S,X>.k", 45),
        ("\\await.c<S,X>.k", 41),
        ("a as unsafe .c<S,X>.k", 47),
        ("\\unsafe .c<S,X>.k", 43),
    ]);
}

#[test]
fn operatorSpacingAfterAnOwnershipPrefixDeterminesTheFirstUnlabeledValue() {
    lookupPositions(&[
        ("consume <S,X>.k", 35),
        ("consume < S,X>.k", 42),
        ("consume<S,X>.k", 40),
        ("copy <S,X>.k", 32),
        ("borrow <S,X>.k", 34),
        ("each <S,X>.k", 32),
        ("unsafe <S,X>.k", 34),
        ("await <S,X>.k", 33),
        ("repeat <S,X>.k", 34),
        ("x as consume <S,X>.k", 46),
        ("x.each <S,X>.k", 40),
        ("each < b, c > .next", 45),
        ("a.unsafe <S,X>.k", 42),
    ]);
    for (expression, column) in [
        ("each\n<S,X>.k", 10),
        ("await\n<S,X>.k", 4),
        ("unsafe\n.c<S,X>.k", 12),
        ("unsafe /*\n*/.c<S,X>.k", 14),
        ("repeat\n.c<S,X>.k", 6),
    ] {
        localized(
            &format!("NSLocalizedString(key: {expression}, item, comment: \"c\")"),
            &[(2, column)],
            false,
        );
    }
}

#[test]
fn onlyOneEmptyContentLineCountsAsAnEmptyRawMultilineMessage() {
    for (check, function) in [(&Fatal, "fatalError"), (&Failure, "XCTFail")] {
        for hashes in ["#", "##", "####"] {
            for newline in ["\n", "\r", "\r\n"] {
                for indentation in ["", "  ", "\t"] {
                    let start = format!("{function}({hashes}\"\"\"{newline}{indentation}");
                    let end = format!("{newline}{indentation}\"\"\"{hashes})");
                    for gap in ["", " ", "\t"] {
                        let escape = format!("\\{hashes}{gap}");
                        let empty = format!("{start}{escape}{end}");
                        check.positions(&empty, &[(1, 1)]);
                        for content in [
                            format!(" {escape}"),
                            format!("x{escape}"),
                            format!("\\{hashes}(item){escape}"),
                            format!("{escape}{newline}{indentation}{escape}"),
                            format!("{escape}{newline}{indentation}"),
                            format!("{newline}{indentation}{escape}"),
                        ] {
                            check.positions(&format!("{start}{content}{end}"), &[]);
                        }
                        check.positions(&empty, &[(1, 1)]);
                    }
                }
            }
        }
        check.positions(&format!("{function}(##\"\"\"\n\\#\n\"\"\"##)"), &[]);
    }
}
