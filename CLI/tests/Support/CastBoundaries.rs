use super::checkPositions;

// The same type separates a real divisor from a skipped expression.
// All test spellings use single-byte characters on one line.
fn checkType(name: &str) {
    let width = name.len();
    for (cast, positions, shift) in [
        ("as!", &[(1, 11)][..], 0),
        ("as?", &[][..], 0),
        ("as", &[][..], 1),
    ] {
        checkPositions(
            &format!("let v = x {cast} {name}/ (try! b()); try! w()\n"),
            &[(1, 29 + width - shift)],
            positions,
            &[],
        );
        checkPositions(
            &format!("let v = x {cast} {name} / (try! b()); try! w()\n"),
            &[(1, 19 + width - shift), (1, 30 + width - shift)],
            positions,
            &[],
        );
        checkPositions(
            &format!("let v = x {cast} {name}/ y as! U; try! z()\n"),
            &[(1, 26 + width - shift)],
            positions,
            &[],
        );
    }
}

#[test]
fn aContextualTypeModifierNeedsATypeAndAnUnqualifiedPosition() {
    for name in [
        "any P",
        "some Q",
        "each T",
        "repeat each T",
        "borrowing T",
        "consuming T",
        "sending T",
        "isolated T",
        "nonisolated T",
        "__owned T",
        "__shared T",
        "inout T",
        "~Copyable",
        "_const T",
        "any (P & Q)",
        "some [T]",
        "any Foo<Q>",
        "any /* note */ P",
        "any",
        "some",
        "T.any",
        "T.some",
        "T.borrowing",
    ] {
        checkType(name);
    }
    for expression in ["Module.any X", "any any B", "T & some R", "T & any Q"] {
        let width = expression.len();
        checkPositions(
            &format!("let v = x as! {expression}/ (try! b()); try! w()\n"),
            &[(1, 18 + width), (1, 29 + width)],
            &[(1, 11)],
            &[],
        );
    }
    for newline in ["\n", "\r", "\r\n"] {
        checkPositions(
            &format!("let v = x as! any{newline}P/ (try! b()); try! w()\n"),
            &[(2, 16)],
            &[(1, 11)],
            &[],
        );
    }
}

#[test]
fn anAmpersandCanJoinTypesWithoutHidingARealOperand() {
    for name in [
        "A & B",
        "A&B",
        "A& B",
        "Q & [A]",
        "Box<A>&Y",
        "T?&Y",
        "T!&Y",
        "T & ~Copyable",
        "any P & Q",
        "A &/*gap*/B",
        "any P & Q.Type",
    ] {
        checkType(name);
    }
    for expression in [
        "A &B",
        "Q !&B",
        "Q ?& B",
        "A/*gap*/&B",
        "T & false",
        "T & nil",
        "T & self",
        "T & true",
        "T & !q",
    ] {
        let width = expression.len();
        checkPositions(
            &format!("let v = x as! {expression}/ (try! b()); try! w()\n"),
            &[(1, 18 + width), (1, 29 + width)],
            &[(1, 11)],
            &[],
        );
    }
    checkPositions(
        "let v = x as! A & try! f()/ (try! b()); try! w()\n",
        &[(1, 19), (1, 30), (1, 41)],
        &[(1, 11)],
        &[],
    );
}

#[test]
fn functionTypesKeepTheirEffectsParametersAndResults() {
    for name in [
        "(T) -> Q",
        "(T) async -> Q",
        "(T) throws -> Q",
        "(T) async throws(E) -> Q",
        "(T) async throws(E) -> any P",
        "(T) -> (T) -> Q",
        "(T) async throws(E) -> any P & Q",
        "(A) async throws(Some.Error) -> [P]",
        "@Sendable (T) -> T",
        "@Sendable(T) -> T",
        "@convention(c) (Int) -> Void",
        "@convention(c)(Int) -> Void",
        "@Module.Actor () -> T",
        "@A.B.C () -> T",
        "@MainActor @Sendable (T) async throws(E) -> any P & Q",
        "@Sendable (T) -> @Sendable (T) -> Q",
        "@isolated(any) () -> R",
        "@Sendable() -> Q",
        "@MainActor() -> Q",
        "@escaping @Sendable () -> Int",
        "@Foo(bar(x), y: 1) () -> Int",
        "@Foo(1) @Bar(2) () -> Int",
    ] {
        checkType(name);
    }
}

#[test]
fn aStatementCastEndsAfterTheWholeType() {
    for name in [
        "Box<~Copyable>",
        "Vector<-1, Int>",
        "Box<~ Copyable>",
        "Box<~/*x*/Copyable>",
        "Vector<- 1, Int>",
        "Vector<-/*x*/1, Int>",
        "any P",
        "some Q",
        "any P & Q",
        "A & B",
        "A?&Q",
        "Box<A>&Q",
        "(T) async throws(E) -> Q",
        "(T) async throws(E) -> any P & Q",
    ] {
        let width = name.len();
        checkPositions(
            &format!("func f() {{ if a {{ g() }}\nas! {name} ?? try! b(); try! z() }}\n"),
            &[(2, 19 + width)],
            &[(2, 1)],
            &[],
        );
        checkPositions(
            &format!("func f() {{ if a {{ g() }}\nas? {name} {{ try! b() }}; try! w() }}\n"),
            &[(2, 8 + width), (2, 20 + width)],
            &[],
            &[],
        );
    }
    for gap in ["\n", "\r", "\r\n"] {
        checkPositions(
            &format!(
                "func f() {{ if a {{ g() }}\nas? Box<~{gap}Copyable> {{ try! b() }}; try! w() }}\n"
            ),
            &[(3, 13), (3, 25)],
            &[],
            &[],
        );
        checkPositions(
            &format!(
                "func f() {{ if a {{ g() }}\nas? Vector<-{gap}1, Int> {{ try! b() }}; try! w() }}\n"
            ),
            &[(3, 11), (3, 23)],
            &[],
            &[],
        );
    }
}

#[test]
fn aGroupedTypeCanContainRealAttributeArguments() {
    checkPositions(
        "func f() { let v = x as! (try! x() as! Int)/ (try! b()); try! z() }\n",
        &[(1, 58)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let v = x as! (@Foo(try! a()) T)/ (try! b()); try! z() }\n",
        &[(1, 32), (1, 58)],
        &[(1, 22)],
        &[],
    );
    checkPositions(
        "func f() { let v = x as! (@Test(x as! Q) T)/ (try! b()); try! z() }\n",
        &[(1, 58)],
        &[(1, 22), (1, 35)],
        &[],
    );
    checkPositions(
        "func f() { let v = x as! T & (try! a())/ (try! b()); try! z() }\n",
        &[(1, 54)],
        &[(1, 22)],
        &[],
    );
}

#[test]
fn aQualifiedEffectNameCannotClaimTheFollowingExpression() {
    for name in [
        "Foo.throws",
        "Foo.rethrows",
        "Foo.async",
        "Outer<T>.throws",
        "Foo.`throws`",
        "(T) async throws(E) -> Foo.throws",
    ] {
        for gap in ["\n", "\r", "\r\n"] {
            checkPositions(
                &format!("func f() {{ let a = x as! {name}{gap}(try! b()); try! c() }}\n"),
                &[(2, 2), (2, 13)],
                &[(1, 22)],
                &[],
            );
            checkPositions(
                &format!("func f() {{ let a = x as! {name}{gap}(y as! U); try! c() }}\n"),
                &[(2, 12)],
                &[(1, 22), (2, 4)],
                &[],
            );
        }
    }
}

#[test]
fn theArgumentOwnerSurvivesAnInnerComposition() {
    for name in [
        "Box<any P<Int>&Q>",
        "Box<any P<Int> & Q>",
        "Box<P<U<V>>&Q>",
        "Box<P<U<V>>&Q<String>>",
        "Box<P<Int>&Q&Z<T>&R>",
        "Box<P<X>&Q, R<T>&S>",
        "Box<Outer<Inner<T>&Y>&U>&Q",
        "@Wrap<Outer<T>&Y> (T) -> Q",
    ] {
        checkType(name);
        checkPositions(
            &format!("func f() {{ if a {{ g() }}\nas! {name} ?? try! b(); try! z() }}\n"),
            &[(2, 19 + name.len())],
            &[(2, 1)],
            &[],
        );
    }
}

#[test]
fn aGenericAttributeReturnsToItsQualifiedNameOrFunctionType() {
    for name in [
        "nonisolated(nonsending) () async -> Void",
        "nonisolated(nonsending) @Sendable (S) -> U",
        "nonisolated(nonsending) @convention(c) (Int) -> Int",
        "@Wrap<Key> () -> Int",
        "@Wrap<A, Box<B<C>>> (T) throws(E) -> U",
        "@Outer<T>.Inner<U> (P) -> R",
        "@Outer<T>.Inner<U>(source) (P) -> R",
        "@Wrap<Some<Foo>, X> @Sendable () -> Int",
        "@Wrap<Some<T>?, X>(arg: F(1)) () -> Int",
        "@Wrap<Optional<Int> > (T) -> Void",
        "@Wrap<(Int) async throws -> X> (P) -> R",
        "@Outer<Box<T>>.Actor<Other<U>>(opt) (A) -> B",
        "@Wrap<T>(Int) -> Int",
        "@A(Int) -> Q",
        "@A(P) async -> Q",
        "@A(P) throws(E) -> Q",
        "@A(T)",
        "@A(T) & Q",
    ] {
        checkType(name);
    }
    checkPositions(
        "let v = x as! @Wrap<T>(flag: try! g()) (P) -> Q/ (try! b()); try! w()\n",
        &[(1, 30), (1, 62)],
        &[(1, 11)],
        &[],
    );
    checkPositions(
        "let v = x as! @Wrap<T>(flag: p as! S) (P) -> Q/ (try! b()); try! w()\n",
        &[(1, 61)],
        &[(1, 11), (1, 32)],
        &[],
    );
}

#[test]
fn anUnrelatedGroupIsNotAnAttributeArgument() {
    for expression in [
        "nonisolated (nonsending) () async -> Void",
        "Module.nonisolated(nonsending) () async -> Void",
        "isolated(nonsending) () async -> Void",
        "@Sendable(T) (Q) -> R",
        "@autoclosure(T) (Q) -> R",
        "@escaping(T) (Q) -> R",
        "@preconcurrency(T) (Q) -> R",
        "@Wrap<T> (flag) (A) -> B",
    ] {
        let width = expression.len();
        checkPositions(
            &format!("let v = x as! {expression}/ (try! b()); try! w()\n"),
            &[(1, 18 + width), (1, 29 + width)],
            &[(1, 11)],
            &[],
        );
    }
}

#[test]
fn groupsAndMetatypesDoNotSwallowComparisons() {
    for name in [
        "(T)",
        "(A,B)",
        "[T]",
        "T.Type",
        "T.Protocol",
        "T?",
        "Box<T>",
    ] {
        let width = name.len();
        checkPositions(
            &format!("func f() {{ let a = x as! {name}<T>.Member/ (try! b()); try! w() }}\n"),
            &[(1, 39 + width), (1, 50 + width)],
            &[(1, 22)],
            &[],
        );
    }
    for name in ["Type<T>.Member", "Module.Q<T>.Member", "A.B<T>.Member"] {
        checkType(name);
    }
}

#[test]
fn anOptionalSuffixNeedsATypeAfterTheAttribute() {
    for suffix in ["?", "!"] {
        for attribute in [
            "@A(T)",
            "@Wrap<T>(T)",
            "@MainActor",
            "nonisolated(nonsending)",
        ] {
            let width = attribute.len();
            checkPositions(
                &format!("let v = x as! {attribute}{suffix} / (try! b()); try! w()\n"),
                &[(1, 31 + width)],
                &[(1, 11)],
                &[],
            );
        }
        for name in ["@A (T)", "@Sendable(T)", "@A(T) -> T", "@Wrap<T>(g: 1) (T)"] {
            let width = name.len();
            checkPositions(
                &format!("let v = x as! {name}{suffix} / (try! b()); try! w()\n"),
                &[(1, 20 + width), (1, 31 + width)],
                &[(1, 11)],
                &[],
            );
        }
    }
    for name in ["@Sendable", "@Sendable?", "@MainActor"] {
        let width = name.len();
        checkPositions(
            &format!("let v = x as! {name}/ (try! b()); try! w()\n"),
            &[(1, 29 + width)],
            &[(1, 11)],
            &[],
        );
    }
}

#[test]
fn aGenericAttributeSuffixNeedsAnUnderlyingType() {
    for attribute in ["@Wrap<T>", "@Wrap<Z<T>>", "@Wrap<Z<T>?>", "@Wrap<T>.A<U>"] {
        for suffix in ["?", "!", "??", "!?"] {
            let width = attribute.len() + suffix.len();
            for (ending, column) in [
                (" / (try! b())", 30),
                (" + try! b()", 28),
                ("/(try! b())", 28),
                ("", 17),
            ] {
                checkPositions(
                    &format!("let v = x as! {attribute}{suffix}{ending}; try! w()\n"),
                    &[(1, column + width)],
                    &[(1, 11)],
                    &[],
                );
            }
        }
    }
}

#[test]
fn builtInAttributesKeepTheirSuffixAndTheNextParameterList() {
    for attribute in [
        "@Sendable",
        "@escaping",
        "@autoclosure",
        "@preconcurrency",
        "@Sendable<T>",
        "@Sendable<T>.Actor",
        "@Sendable<A<B>>.Attr<C>",
    ] {
        for suffix in ["?", "!", "??", "!?"] {
            let width = attribute.len() + suffix.len();
            checkPositions(
                &format!("let v = x as! {attribute}{suffix} / (try! b()); try! w()\n"),
                &[(1, width + 19), (1, width + 30)],
                &[(1, 11)],
                &[],
            );
            checkPositions(
                &format!("let v = x as! {attribute}{suffix} + try! b(); try! w()\n"),
                &[(1, width + 18), (1, width + 28)],
                &[(1, 11)],
                &[],
            );
            checkPositions(
                &format!("let v = x as! {attribute}{suffix}(try! b()); try! w()\n"),
                &[(1, width + 27)],
                &[(1, 11)],
                &[],
            );
            checkPositions(
                &format!("let v = x as! {attribute}{suffix}() -> R/ (try! b()); try! w()\n"),
                &[(1, width + 36)],
                &[(1, 11)],
                &[],
            );
        }
    }
    checkPositions(
        "let v = x as! @Sendable ? (try! b()); try! w()\n",
        &[(1, 28), (1, 39)],
        &[(1, 11)],
        &[],
    );
}

#[test]
fn aSuppressedConstraintOrNegativeIntegerCanTouchTheFirstAngle() {
    for name in [
        "Box<~Copyable>",
        "Box<A<~Copyable>>",
        "Vector<-1, Int>",
        "Box<A<-1>, ~Q>",
        "Box<~A, B>",
        "Vector<-2>",
        "Box<~A & P>",
        "Box<A<B>&C, ~P>",
        "Box<~A>.B",
        "Box<~A>?",
        "Box<~A>!",
        "Box<A<~Copyable>>.Type",
        "Box<A<-1>, ~Q> & P",
        "Box<~A>.B<-1>",
        "Box<X<~Y>, Z<-2>>",
    ] {
        checkType(name);
    }
}

#[test]
fn anAttributeCanStartItsTypeArgumentsWithAMinusOrTilde() {
    for name in [
        "@Wrap<~P> T",
        "@Wrap<-1> T",
        "@Wrap<~P>(y) (X) -> T",
        "@Wrap<A<~P>> (T) -> T",
        "@Wrap<~Q>.Foo (T) -> R",
        "@Wrap<Vector<-1, Int>> T",
        "@Sendable<~P> (T) -> U",
        "@Sendable<-1> (T) -> U",
        "@Sendable<A<~P>> (T) -> U",
        "@Sendable<~P>.Foo (T) -> U",
        "@Sendable<~P>? (T) -> U",
        "@Sendable<-1>? (T) -> U",
        "@Module.Actor<~P> () -> T",
        "@Foo<-1>.B(y) T",
        "@MainActor<~P> T",
        "@Module<-1>.Actor<~P> () -> T",
    ] {
        checkType(name);
    }
}

#[test]
fn aNegativeGenericArgumentCanPrecedeASubscriptLabel() {
    checkPositions(
        "let v = foo<-1>[fallthrough: 2]; fallthrough\n",
        &[],
        &[],
        &[(1, 34)],
    );
    checkPositions(
        "let v = foo<Vector<-1, Int>>[fallthrough: try! b()]; try! w()\n",
        &[(1, 43), (1, 54)],
        &[],
        &[],
    );
    checkPositions(
        "let v = foo<~P>[fallthrough: 1]; try! w()\n",
        &[(1, 34)],
        &[],
        &[(1, 17)],
    );
    checkPositions(
        "let v = foo< ~P>[fallthrough: 1]; try! w()\n",
        &[(1, 35)],
        &[],
        &[],
    );
}
