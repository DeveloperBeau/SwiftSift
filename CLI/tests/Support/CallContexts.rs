use super::{Bundle, Fatal, Key, Random};

#[test]
fn parameterAttributesBelongToGenericFailableAndOperatorDeclarations() {
    for (head, result) in [
        ("func f<T>", ""),
        ("func f<T: F<Int>>", ""),
        ("func +<T>", ""),
        ("func +<let n: Int>", ""),
        ("func f<T, let n: Int>", ""),
        ("func f<each T>", ""),
        ("init?", ""),
        ("init!", ""),
        ("init<T>", ""),
        ("init?<T>", ""),
        ("init!<T>", ""),
        ("subscript<T>", " -> Int"),
        ("func f", ""),
    ] {
        for attribute in [
            "@_implements(P, drand48())",
            "@_dynamicReplacement(for: drand48())",
            "@_specialize(target: drand48(), where T == Int)",
            "@derivative(of: drand48())",
            "@transpose(of: drand48())",
        ] {
            Random.positions(
                &format!("{head}(\n{attribute} x: Int){result} {{\n  drand48()\n}}"),
                &[(3, 3)],
            );
            Random.positions(
                &format!("{head}(\n@A(drand48()) x: Int){result} {{\n  drand48()\n}}"),
                &[(2, 4), (3, 3)],
            );
            Random.positions(
                &format!("{head}(a: T,\n{attribute} x:\n@A(drand48()) Int){result} {{}}"),
                &[(3, 4)],
            );
        }
    }
}

#[test]
fn aMacroParameterAndAnExpressionNamedMacroUseDifferentRoles() {
    for head in ["macro m", "macro m<T>", "public macro m<T>"] {
        Random.positions(&format!("{head}(\n@_implements(P, drand48()) x: Int) = #externalMacro(module: \"M\", type: \"T\")\ndrand48()"),&[(3,1)]);
        Random.positions(
            &format!("{head}(\n@A(drand48()) x: Int) = #externalMacro(module: \"M\", type: \"T\")"),
            &[(2, 4)],
        );
        Random.positions(
            "switch a { case .b(let c): macro\ndefault: drand48() }",
            &[(2, 10)],
        );
    }
}

#[test]
fn aComparisonDoesNotBorrowAnglesFromLaterParameterAttributes() {
    for prefix in [
        "x: Bool = a < b",
        "x: Bool = a < foo<A, B>.value",
        "x: Bool = a < foo<A, B>()",
        "x: Bool = a < y && c < d",
        "x: F<A, B>",
        "x: Bool = f(foo<A, B>(), a < b)",
    ] {
        for separator in [" ", "\n", "\r\n", "/*c*/"] {
            let line = if separator.starts_with(['\r', '\n']) {
                3
            } else {
                2
            };
            Random.positions(&format!("func f({prefix},{separator}@_implements(P, drand48()) z: Int) {{\n  drand48()\n}}"), &[(line,3)]);
            Random.positions(&format!("func f({prefix},{separator}\n@A.B<T>(drand48()) @_implements(P, drand48()) z: Int) {{\n  drand48()\n}}"), &[(line,9),(line+1,3)]);
        }
    }
    Random.positions("func f() {\nlet x = a < b\nfunc g(a: T, @_implements(P, drand48()) z: Int) {\n  drand48()\n}\n}", &[(4,3)]);
    Random.positions(
        "func f(a: Foo<Int,\n@_implements(P, drand48()) T>,\n@_implements(P, drand48()) y: Int) {}",
        &[(2, 17)],
    );
}

#[test]
fn closureParametersKeepCapturesAttributesAndNestedClosuresSeparate() {
    for head in [
        "",
        "[c] ",
        "[unowned self] ",
        "@Sendable ",
        "@Sendable",
        "@A(x) ",
    ] {
        for first in ["", "a: Int, ", "x: F<A, B>, "] {
            for effect in [
                "in",
                "async in",
                "throws in",
                "async throws -> Int in",
                "-> () -> Int in",
            ] {
                Random.positions(&format!("let f = {{ {head}({first}\n@_implements(P, drand48()) x: Int) {effect}\n  drand48()\n}}"), &[(3,3)]);
                Random.positions(&format!("let f = {{ {head}({first}\n@A({{drand48()}}) @_implements(P, drand48()) x: Int) {effect}\n  drand48()\n}}"), &[(2,5),(3,3)]);
            }
        }
    }
    Random.positions(
        "let f = { @A(drand48()) in drand48() }",
        &[(1, 14), (1, 28)],
    );
    Random.positions(
        "let f = { @A(\ndrand48()) in\ndrand48() }",
        &[(2, 1), (3, 1)],
    );
    Random.positions(
        "let f = { [c = drand48()] (\n@_implements(P, drand48()) x: Int) in\n  drand48() }",
        &[(1, 16), (3, 3)],
    );
}

#[test]
fn normalParenthesesBeforeAnAsyncCallDoNotDeclareParameters() {
    for prefix in ["", "a[0]", "f()", "(g)"] {
        for tail in ["async(drand48())", "async { drand48() }"] {
            let last = if tail.starts_with("async(") { 7 } else { 9 };
            Random.positions(
                &format!("let y = {{ {prefix}(\ndrand48())\n{tail} }}"),
                &[(2, 1), (3, last)],
            );
            Random.positions(
                &format!("let y = {{ {prefix}(\n@_implements(P, drand48()) T) }}"),
                &[(2, 17)],
            );
        }
    }
    // Swift recovers this malformed signature at the later in token.
    Random.positions(
        "let f = { (drand48())\nasync(drand48())\nfor i in items { drand48() } }",
        &[(2, 7), (3, 18)],
    );
    Random.positions(
        "let y = { (x: drand48(), y: drand48()) }",
        &[(1, 15), (1, 29)],
    );
}

#[test]
fn aLoopOrMemberNamedInCannotConfirmAnEarlierParameterList() {
    for (head, end) in [
        ("func f() {", "}"),
        ("struct S { init() {", "} }"),
        ("class C { deinit {", "} }"),
        ("var x: Int {", "}"),
        ("if f() {", "}"),
        ("while f() {", "}"),
        ("for i in xs {", "}"),
        ("guard f() else {", "}"),
        ("defer {", "}"),
        ("func f() { g()", "}"),
        ("func f() { a[0]", "}"),
        ("let c = { g()", "}"),
        ("let c = { a[0]", "}"),
        ("let c = { x in g()", "}"),
        ("switch x { case .x: g()", "}"),
    ] {
        for tail in [
            "async(1)\nfor x in xs {}",
            "async\nfor x in xs {}",
            "async(x)\nfor (i, j) in xs {}",
            "async(1).in",
            "async.in",
            "async\nfoo.in(1)",
        ] {
            Random.positions(
                &format!("{head}\n  (drand48())\n  {tail}\n{end}"),
                &[(2, 4)],
            );
            Random.positions(&format!("{head}\n  (a.drand48())\n  {tail}\n{end}"), &[]);
            Fatal.positions(
                &format!("{head}\n  (fatalError())\n  {tail}\n{end}"),
                &[(2, 4)],
            );
        }
    }
}

#[test]
fn nestedStatementsInAResultAttributeKeepTheOuterParameters() {
    for capture in ["", "@Sendable ", "[c] ", "@A(x) "] {
        for result in [
            "@A({ 1 }) Int",
            "@A({ a(); b() }) Int",
            "@A({ (y: Int) in y }) Int",
            "@A({ foo { x in x } }) () -> T",
            "@A({ [x] in y }) Int",
            "() -> @A({ f(); g() }) T",
            "Foo.for",
            "(@A({ 1 }) Int, @B({ 2 }) String)",
        ] {
            for effect in ["", "async ", "async throws(E) "] {
                Random.positions(
                    &format!("let f = {{ {capture}(\n@_implements(P, drand48()) x: Int) {effect}-> {result} in\n drand48()\n}}"),
                    &[(3,2)],
                );
                Random.positions(
                    &format!("let f = {{ {capture}(\n@A(drand48()) x: Int) {effect}-> {result} in\n a.drand48()\n}}"),
                    &[(2,4)],
                );
            }
        }
    }
    Random.positions(
        "let f = { (\n@_implements(P, drand48()) x: Int) -> @A({\n drand48()\n}) Int in\n drand48()\n}",
        &[(3, 2), (5, 2)],
    );
}

#[test]
fn anUninitializedBindingEndsWithItsTypeAndReleasesTheFollowingClosure() {
    for head in [
        "if let x",
        "if var x",
        "if a, let x",
        "while let x",
        "while a, var x",
        "if let (x, y)",
        "if let a = f(), let x",
    ] {
        for name in [
            "Int",
            "Foo<Int, T>",
            "T?",
            "[T]",
            "[K: V]",
            "(Int, Int)",
            "() -> Void",
            "() async throws -> T",
            "Foo.Bar",
        ] {
            Random.positions(
                &format!("{head}: {name} {{ b() }}\n{{ 1 }} ?? drand48()"),
                &[(2, 10)],
            );
            Random.positions(
                &format!("{head}: {name} = a {{ b() }}\n{{ 1 }} ?? drand48()"),
                &[],
            );
            Random.positions(
                &format!("{head}: {name},\ndrand48() {{ b() }}\n{{ 1 }} ?? drand48()"),
                &[(2, 1)],
            );
        }
    }
    Random.positions(
        "if let x: T,\n@A(drand48()) T { b() }\n{ 1 } ?? drand48()",
        &[(2, 4), (3, 10)],
    );
    Random.positions("if let x: T,\nfoo() { b() }\n{ 1 } ?? drand48()", &[]);
    Random.positions(
        "if let x: @A(drand48()) T { b() }\n{ 1 } ?? drand48()",
        &[(1, 14), (2, 10)],
    );
}

#[test]
fn aValueAfterAColonKeepsLaterArgumentsInExpressionPosition() {
    for branch in [
        "if ok { 1 } else { 2 }",
        "switch v { case .x: 1; default: 2 }",
        "repeat { 1 }",
        "if let x { 1 } else { 2 }",
        "if let x: drand48 { 1 } else { 2 }",
    ] {
        for (open, close) in [
            ("foo(a: ", ", b: \nVALUE)"),
            ("arr[a: ", ", b: \nVALUE]"),
            ("let d = [1: ", ", 2: \nVALUE]"),
            ("let v = a ? b ? 1 : ", " : \nVALUE"),
            ("let t = (a: ", ", b: \nVALUE)"),
        ] {
            for (value, expected) in [
                ("drand48()", &[(2, 1)][..]),
                ("obj.drand48()", &[]),
                ("Swift::drand48()", &[(2, 1)]),
            ] {
                Random.positions(
                    &format!("{open}{branch}{}", close.replace("VALUE", value)),
                    expected,
                );
            }
        }
        Fatal.positions(
            &format!("let s = \"\"\"\n\\(a: {branch}, b:\nfatalError())\n\"\"\""),
            &[(3, 1)],
        );
    }
    Random.positions("foo(a: if ok { 1 } else { 2 }, b: drand48())", &[(1, 35)]);
    Random.positions("foo(a: switch x {\ndefault: 1\n}, b: drand48())", &[(3, 7)]);
    Random.positions("foo(a: repeat { 1 }, b: drand48())", &[(1, 25)]);
    Random.positions("label: if drand48() { break label }", &[(1, 11)]);
}

#[test]
fn aConditionalBindingUsesItsTypeOnlyUntilTheBody() {
    for head in [
        "if let x: drand48",
        "if var x: drand48",
        "if a, let y: drand48",
        "if let x: Int, let y: drand48",
        "if let x: G<A,B>, let y: drand48",
        "if let x: [Int: drand48]",
        "if let y: () -> drand48",
    ] {
        for (open, close) in [
            ("f(", ",\nVALUE)"),
            ("f(a: ", ", b:\nVALUE)"),
            ("let a = [", ",\nVALUE]"),
            ("let a = [", ":\nVALUE]"),
            ("let a = arr[", ",\nVALUE]"),
            ("let s = \"\"\"\n\\(", " +\nVALUE)\n\"\"\""),
            ("let v = (", " +\nVALUE)"),
            ("let q = b ? ", " :\nVALUE"),
        ] {
            let line = if open.starts_with("let s") { 3 } else { 2 };
            let prefix = format!("{open}{head} {{ 1 }} else {{ 2 }}");
            Random.positions(
                &format!("{prefix}{}", close.replace("VALUE", "drand48()")),
                &[(line, 1)],
            );
            Random.positions(
                &format!("{prefix}{}", close.replace("VALUE", "obj.drand48()")),
                &[],
            );
            Fatal.positions(
                &format!("{prefix}{}", close.replace("VALUE", "fatalError()")),
                &[(line, 1)],
            );
        }
        for (open, close) in [
            ("f(", ")"),
            ("let a = [", "]"),
            ("let s = arr[", "]"),
            ("f(a: ", ")"),
        ] {
            Random.positions(
                &format!("{open}{head} {{ 1 }} else if\ndrand48() {{ 2 }} else {{ 3 }}{close}"),
                &[(2, 1)],
            );
            Random.positions(
                &format!("{open}{head} {{ 1 }} else if\nx.drand48() {{ 2 }} else {{ 3 }}{close}"),
                &[],
            );
        }
    }
    Random.positions(
        "let s = \"\\(if let x: Int { 1 } else if drand48() { 2 } else { 3 })\"",
        &[(1, 40)],
    );
    Random.positions(
        "let v = a[if let x: Int { 1 } else { 2 }, drand48()]",
        &[(1, 43)],
    );
}

#[test]
fn aBindingInAnArgumentCannotDeclareAnExternalParameterName() {
    Random.positions("foo(if let x: drand48 { 1 }, drand48())", &[(1, 30)]);
    Random.positions("foo(if var x: drand48 { 1 }, ok { 2 })", &[]);
    Random.positions("foo(if a, let x: drand48 { 1 },\ndrand48())", &[(2, 1)]);
    Random.positions(
        "foo(if let x: drand48 = drand48() { 1 },\ndrand48())",
        &[(1, 25), (2, 1)],
    );
    Random.positions("func f(let x: Int = drand48()) {}", &[(1, 21)]);
    Random.positions("enum E { case f(for x: T = drand48 { 1 }) }", &[(1, 28)]);
    Random.positions(
        "func f() {\n  foo(if let x: drand48 {\n    1\n  }, drand48())\n}",
        &[(4, 6)],
    );
}

#[test]
fn typeColonsAndConditionCommasPreserveTheOuterTernary() {
    for head in [
        "if var x: T",
        "if a, let x = b",
        "if a, let x: T",
        "if let a: T, let b: U",
        "if let x: G<A,B>",
        "if let x: drand48",
        "if let x: T = ok ? a : b",
    ] {
        let value = format!("{head} {{ 1 }} else {{ 2 }}");
        Random.positions(
            &format!("let v = x ? {value} : {value} +\ndrand48()"),
            &[(2, 1)],
        );
        Random.positions(
            &format!("let v = x ? {value} : {value} +\nobj.drand48()"),
            &[],
        );
        let start = format!("let v = x ? {value} : {value} + ");
        Random.positions(&format!("{start}drand48()"), &[(1, start.len() + 1)]);
        Fatal.positions(
            &format!("let v = x ? b ? {value} : {value} : {value} +\nfatalError()"),
            &[(2, 1)],
        );
    }
}

#[test]
fn aBindingTupleInACasePatternContainsExpressions() {
    for (start, end) in [
        ("if case ", " = x {"),
        ("if case .a(", ") = x {"),
        ("if case .a(value: ", ") = x {"),
        ("while case ", " = x {"),
        ("guard case ", " = x else {"),
        ("for case ", " in items {"),
        ("switch v { case ", ":"),
        ("switch v { case .a, ", ":"),
        ("switch v { case .b(", "):"),
        ("do {} catch ", " {"),
    ] {
        for binding in ["let", "var"] {
            Random.positions(
                &format!("{start}{binding} (\narc4random(x), y){end}\n drand48() }}"),
                &[(2, 1), (3, 2)],
            );
            Random.positions(
                &format!("{start}{binding} (\na.arc4random(x), y){end}\n drand48() }}"),
                &[(3, 2)],
            );
        }
    }
    let localized = "if case let (NSLocalizedString(k, comment: \"c\"), y) = v {}";
    Key.positions(localized, &[(1, 32)]);
    Bundle.positions(localized, &[(1, 14)]);
    Random.positions(
        "if case var (arc4random(x), y) = v { drand48() }",
        &[(1, 14), (1, 38)],
    );
    Random.positions(
        "switch v { case .a(let x), let (arc4random(x)): drand48() }",
        &[(1, 33), (1, 49)],
    );
}

#[test]
fn aCompletedConditionReleasesTheClosureOnTheNextLine() {
    for head in [
        "if true",
        "while 1",
        "for item in \"x\"",
        "do {} catch is T",
        "if x {} else if true",
        "if a is T",
        "if x == nil",
        "if /a/",
        "if \\T.key",
        "if #available(iOS 18, *)",
        "if #unavailable(macOS 16)",
        "if #available(iOS 18, *), true",
    ] {
        for separator in ["\n", "\r", "\r\n", "/*\n*/"] {
            let column = if separator.ends_with("*/") { 12 } else { 10 };
            Random.positions(
                &format!("{head} {{ b }}{separator}{{ 1 }} ?? drand48()"),
                &[(2, column)],
            );
            Fatal.positions(
                &format!("{head} {{ b }}{separator}{{ 1 }} |> fatalError()"),
                &[(2, column)],
            );
            Random.positions(
                &format!("{head} {{ b }}{separator}{{ 1 }} ?? a.drand48()"),
                &[],
            );
        }
    }
    for head in [
        "if f()",
        "if #available(iOS 18, *), f()",
        "if (true)",
        "while x.true",
        "for x in [1]",
    ] {
        Random.positions(&format!("{head} {{ b }}\n{{ 1 }} ?? drand48()"), &[]);
        Random.positions(
            &format!("{head} {{ b }}\n{{ 1 }}() ?? drand48()"),
            &[(2, 12)],
        );
    }
}

#[test]
fn aConfirmedBodyCannotTurnItsConditionNameIntoACall() {
    for (head, column) in [
        ("if ", 4),
        ("while ", 7),
        ("for x in ", 10),
        ("if a, ", 7),
        ("if !", 5),
        ("if let x = ", 12),
        ("do {} catch where ", 19),
    ] {
        for body in [
            "\nb()\n",
            "\rb()\r",
            "\r\nb()\r\n",
            " /*\n*/ b()",
            " // comment\nb()",
            " b(); #if D\nc()\n#endif\n",
            " f { #if D\nc()\n#endif\n }",
            "\nif x { b() }",
            " if x { #if D\nc()\n#endif\n }",
        ] {
            Random.positions(&format!("{head}drand48 {{{body}}}\n{{ 1 }}()"), &[]);
            Random.positions(
                &format!("{head}drand48 {{ b()\n}}\n{{ 1 }}()"),
                &[(1, column)],
            );
            Fatal.positions(&format!("{head}fatalError {{{body}}}\n{{ 1 }}()"), &[]);
            Fatal.positions(
                &format!("{head}fatalError {{ /*#if*/ b() }}\n{{ 1 }}()"),
                &[(1, column)],
            );
        }
    }
    Random.positions("if Swift::drand48 {\nb()\n}\n{ 1 }()", &[]);
    Random.positions(
        "if drand48 {\ndrand48()\n}\n{ 1 } ?? drand48()",
        &[(2, 1), (4, 10)],
    );
    Random.positions("drand48 {\n#if D\nb()\n#endif\n}\n{ 1 }()", &[(1, 1)]);
}

#[test]
fn aSwitchBodyLeavesFollowingOperatorsAndArgumentsOutsideTheSubject() {
    for label in ["default", "@unknown default", "case .a"] {
        for tail in [" + 2", " as Int", " as! Int"] {
            Random.positions(
                &format!("let x = switch drand48 {{\n{label}: 1\n}}{tail}"),
                &[],
            );
            Random.positions(
                &format!("let x = switch drand48() {{\n{label}: 1\n}}{tail}"),
                &[(1, 16)],
            );
        }
        Fatal.positions(
            &format!("let x = f(switch fatalError {{\n{label}: 1\n}}, 2)"),
            &[],
        );
        Fatal.positions(
            &format!("let x = f(switch fatalError() {{\n{label}: 1\n}}, 2)"),
            &[(1, 18)],
        );
        Random.positions(
            &format!("let v = flag ? switch drand48 {{\n{label}: 1\n}} : drand48()"),
            &[(3, 5)],
        );
        Random.positions(
            &format!("let v = [switch drand48 {{\n{label}: 1\n}}, drand48()]"),
            &[(3, 4)],
        );
    }
}

#[test]
fn anAccessorPrefixConfirmsTheBodyBeforeTheNextClosure() {
    for head in [
        "if changed",
        "while changed",
        "for i in values",
        "do {} catch x",
    ] {
        for first in [
            "didSet()",
            "willSet(a)",
            "init()",
            "didSet = 1",
            "didSet.toggle()",
            "@A(1) init()",
            "@A(x: {1}) init()",
        ] {
            Random.positions(
                &format!("{head} {{ {first} }}\n{{ 1 }} ?? drand48()"),
                &[(2, 10)],
            );
            Random.positions(
                &format!("{head} {{ a; {first} }}\n{{ 1 }} ?? drand48()"),
                &[],
            );
            Fatal.positions(
                &format!("{head} {{ {first} }}\n{{ 1 }} ?? fatalError()"),
                &[(2, 10)],
            );
        }
        for first in [
            "`didSet`()",
            "`willSet`()",
            "self.didSet()",
            "get()",
            "a; didSet()",
        ] {
            Random.positions(&format!("{head} {{ {first} }}\n{{ 1 }} ?? drand48()"), &[]);
        }
    }
    Random.positions(
        "if drand48 { @A(x: {1}) init() }\n{ 1 } ?? drand48()",
        &[(2, 10)],
    );
    Random.positions(
        "if drand48 { self.didSet() }\n{ 1 } ?? drand48()",
        &[(1, 4)],
    );
}

#[test]
fn aClosureOperandCannotConfirmTheBodyOfALaterName() {
    for head in ["if x, ", "if x == ", "if !", "if let x = ", "if a ? b : "] {
        for (inner, line) in [
            ("\n1\n", 4),
            (" didSet() ", 2),
            (" @A(1) init() ", 2),
            (" #if D\nb()\n#endif\n", 5),
        ] {
            let start = format!("{head}{{{inner}}}() && ");
            Random.positions(&format!("{start}drand48 {{ b() }} else {{ f() }}"), &[]);
            Random.positions(
                &format!("{start}\ndrand48() {{ b() }} else {{ f() }}"),
                &[(line, 1)],
            );
            Fatal.positions(&format!("{start}fatalError {{ b() }} else {{ f() }}"), &[]);
        }
    }
}

#[test]
fn aLineBreakBeforeTheFirstBodyTokenReleasesTheNextClosure() {
    for head in [
        "if f()",
        "if x {} else if ok",
        "while f()",
        "for item in f()",
        "do {} catch x",
        "if let x = f()",
        "if f()[0]",
        "if f().g",
    ] {
        for (body, line) in [
            ("\nb()\n", 4),
            ("\n", 3),
            ("\r", 3),
            ("\r\nb()\r\n", 4),
            (" /*\n*/ b()", 3),
            (" // x\n b()\n", 4),
        ] {
            Random.positions(
                &format!("{head} {{{body}}}\n{{ 1 }} ?? drand48()"),
                &[(line, 10)],
            );
            Random.positions(&format!("{head} {{ b()\n}}\n{{ 1 }} ?? drand48()"), &[]);
            Fatal.positions(
                &format!("{head} {{{body}}}\n{{ 1 }} ?? fatalError()"),
                &[(line, 10)],
            );
            Random.positions(&format!("{head} {{{body}}}\n{{ 1 }} ?? a.drand48()"), &[]);
        }
    }
    Random.positions(
        "func q() {\n    if ready() {\n        b()\n    }\n    { 1 } ?? drand48()\n}",
        &[(5, 14)],
    );
}

#[test]
fn aCompilationBlockInsideTheBodyKeepsLaterOperandsVisible() {
    for head in ["if f()", "while f()", "for x in f()", "do {} catch x"] {
        for (body, line) in [
            (" #if F\nfoo()\n#endif\n", 5),
            (" a()\n#if F\nbar()\n#endif\n", 6),
            (" a { #if F\nb()\n#endif\n }", 5),
            (" if b { #if F\nc()\n#endif\n }", 5),
            (" a\n#if F\n.b\n#endif\n", 6),
        ] {
            Random.positions(
                &format!("{head} {{{body}}}\n{{ 1 }} ?? drand48()"),
                &[(line, 10)],
            );
            for control in [" /* #if X */ b()", " \"#if X\" ", " #warning(\"hi\")\n"] {
                Random.positions(&format!("{head} {{{control}}}\n{{ 1 }} ?? drand48()"), &[]);
            }
            Fatal.positions(
                &format!("{head} {{{body}}}\n{{ 1 }} ?? fatalError()"),
                &[(line, 10)],
            );
        }
    }
}

#[test]
fn aDirectiveOutsideTheBlockCannotDecideItsRole() {
    Random.positions(
        "if f({ #if F\nfoo()\n#endif\n}) { b() }\n{ 1 } ?? drand48()",
        &[],
    );
    Random.positions(
        "if f() { #if D\nfoo()\n#endif\n}\n{ 1 } ?? drand48()\nif f() { b() }\n{ 1 } ?? drand48()",
        &[(5, 10)],
    );
    Random.positions("#if D\nif f() { b() }\n{ 1 } ?? drand48()\n#endif\n", &[]);
}

#[test]
fn aQualifiedCastAttributeCannotTurnItsTypeIntoACall() {
    for op in ["is", "as", "as!", "as?"] {
        for attribute in ["@A.B", "@A.B.C", "@A.B @C.D", "@A.B() @C.D", "@A.B<T>"] {
            Random.positions(
                &format!("func f() {{ let x = v {op} {attribute} drand48\n{{ 1 }}() }}"),
                &[],
            );
            Random.positions(
                &format!("func f() {{ let x = v {op} {attribute} T\ndrand48() }}"),
                &[(2, 1)],
            );
        }
        Random.positions(
            &format!("func f() {{ let x = v {op}\n@A.B(drand48()) drand48\n{{ 1 }}() }}"),
            &[(2, 6)],
        );
    }
}

#[test]
fn aBinaryTildeAfterAnOwnershipTypeLeavesItsRightOperandVisible() {
    for name in [
        "sending",
        "consuming",
        "borrowing",
        "isolated",
        "nonisolated",
        "__owned",
        "__shared",
        "_const",
    ] {
        for op in ["is", "as", "as?", "as!"] {
            let head = format!("v {op} {name}");
            Random.positions(&format!("{head}\n~ drand48()"), &[(2, 3)]);
            Random.positions(&format!("{head}\n~/**/drand48()"), &[(2, 6)]);
            Random.positions(&format!("{head} ~drand48()"), &[]);
            Random.positions(&format!("{head} ~\ndrand48()"), &[(2, 1)]);
            Random.positions(&format!("{head} ~ a.drand48()"), &[]);
        }
    }
    Random.positions("v is sending~drand48()", &[(1, 14)]);
    Random.positions("v as! sending ~ drand48()", &[(1, 17)]);
    Random.positions("v is sending ~drand48()", &[]);
}

#[test]
fn aKeyPathEndsBeforeALoopSequenceOrCondition() {
    for head in [
        r"for case \A.a in",
        r"for x in \A.a where",
        r"do {} catch \A.a where",
        r"if let x = \A.a,",
        r"while \A.a,",
        r"for case \A<B,C>.in in",
        r"do {} catch \A.a.where where",
        r"if let x = \A<nonisolated(nonsending) () -> T,U>.a,",
    ] {
        Random.positions(&format!("{head}\ndrand48 {{ 1 }} {{ b() }}"), &[(2, 1)]);
        Random.positions(&format!("{head}\nobj.drand48 {{ 1 }} {{ b() }}"), &[]);
        Fatal.positions(&format!("{head}\nfatalError {{ 1 }} {{ b() }}"), &[(2, 1)]);
        Random.positions(&format!("{head}\ndrand48 {{ b() }}"), &[]);
    }
}

#[test]
fn theIsolationSpecifierEndsBeforeTheNextCondition() {
    for head in [
        "if x is nonisolated(nonsending) () -> A,",
        "for x: nonisolated(nonsending) () -> A in",
        "do {} catch is nonisolated(nonsending) () -> A where",
        "for x: nonisolated(nonsending) (A,B) -> C in xs where",
        "if let f = v as? nonisolated(nonsending) () async -> Void,",
        "if x is nonisolated(nonsending) @A(x, y) () -> Foo<A,B>,",
    ] {
        Random.positions(
            &format!("{head}\ndrand48 {{ 1 }} {{ b() }}\ndrand48()"),
            &[(2, 1), (3, 1)],
        );
        Random.positions(
            &format!("{head}\nobj.drand48 {{ 1 }} {{ b() }}\ndrand48()"),
            &[(3, 1)],
        );
    }
}

#[test]
fn memberNamesAndNestedCommasKeepTheBodyWithItsSubject() {
    for head in [
        r"if \A.in",
        r"if \A.member.where",
        r"if \A<B,C>.a",
        r"if \A<nonisolated(nonsending) () -> T,U>.a",
        r"if \A.B<nonisolated(nonsending) () -> T,U>.a",
        r"if \A.a[1,2]",
        "if x is nonisolated(nonsending) (A,B) -> C",
        "if x is nonisolated(nonsending) @A(x, y) () -> A",
        "if x is nonisolated(nonsending) () -> Foo<A,B>",
        "if x is nonisolated(nonsending) () -> A.in",
        "if x is nonisolated(nonsending) () -> A.where",
    ] {
        Random.positions(
            &format!("{head} {{ b() }}\n{{ 1 }} ?? drand48()"),
            &[(2, 10)],
        );
        Random.positions(&format!("{head} {{ b() }}\n{{ 1 }} ?? obj.drand48()"), &[]);
        Random.positions("if predicate { b() }\n{ 1 } ?? drand48()", &[]);
    }
}

#[test]
fn conditionCommasCannotBeginAnotherParameterOrProperty() {
    for (prefix, suffix) in [
        ("func f(a: Int = ", ") {}"),
        ("struct S { let v = ", "\n}"),
        ("enum E { static let v = ", "\n}"),
        ("struct S { var v: Int = ", ", b = 0\n}"),
        ("func f(a: Int = ", ", drand48 b: Int = 0) {}"),
        ("init(a: Int = ", ") {}"),
    ] {
        for first in [
            "ok",
            "let y",
            "let y: Pair<A,B>",
            "a < b",
            "let y = z",
            "case .a = x",
        ] {
            Random.positions(
                &format!("{prefix}if {first},\ndrand48() > 0 {{ 1 }} else {{ 2 }}{suffix}"),
                &[(2, 1)],
            );
            Random.positions(
                &format!("{prefix}if {first},\nobj.drand48() > 0 {{ 1 }} else {{ 2 }}{suffix}"),
                &[],
            );
            Random.positions(&format!("{prefix}if {first}, x {{ 1 }} else if\ndrand48() > 0 {{ 2 }} else {{ 3 }}{suffix}"), &[(2,1)]);
            Random.positions(&format!("{prefix}flag ? if {first},\ndrand48() > 0 {{ 1 }} else {{ 2 }} :\ndrand48(){suffix}"), &[(2,1),(3,1)]);
        }
    }
    Random.positions(
        "func f(a: Int = if ok, drand48() > 0 { 1 } else { 2 }) {}",
        &[(1, 24)],
    );
    Random.positions("enum E { case foo, drand48(Int) }", &[]);
}

#[test]
fn aConditionCommaCannotSupplyALocalizationKey() {
    for condition in [
        "if ok, cond { b1 } else { b2 }",
        "if let y, let x = y { b1 } else { b2 }",
        "if a, b, c { b1 } else if d, e { b2 } else { b3 }",
        "if let x: Pair<A,B> = y, ok { b1 } else { b2 }",
        "if a, test(b,c) { b1 } else { b2 }",
        "if v, let bundle: B = q { b1 } else { b2 }",
    ] {
        for label in ["bundle", "tableName"] {
            let head = format!("NSLocalizedString({label}: {condition},\n");
            Key.positions(&format!("{head}\"key\", comment: \"c\")"), &[]);
            Key.positions(&format!("{head}dynamicKey, comment: \"c\")"), &[(2, 1)]);
            Key.positions(&format!("{head}\"key\", comment: value)"), &[(2, 17)]);
            Bundle.positions(
                &format!("{head}\"key\", bundle: .main, comment: \"c\")"),
                &[],
            );
        }
        Bundle.positions(
            &format!("NSLocalizedString(tableName: {condition}, \"key\", comment: \"c\")"),
            &[(1, 1)],
        );
    }
    Key.positions("NSLocalizedString(tableName: if ok, let x = y { \"a\" } else { \"b\" }, dynamicKey, comment: \"c\")", &[(1,69)]);
}

#[test]
fn aPostfixDirectiveKeepsTheConditionAndTheSwitchLabel() {
    for (block, line) in [
        ("#if D\n.b\n#endif", 5),
        ("#if D\n.b\n#elseif E\n.c\n#else\n.d\n#endif", 9),
        ("#if D\n#if E\n.b\n#endif\n#endif", 7),
        ("#if D\n.b\n#if E\n.c\n#endif\n#endif", 8),
        ("#if D\n.b\n#endif\n#if E\n.c\n#endif", 8),
        ("#if canImport(Foundation) && DEBUG\n.b\n#endif", 5),
    ] {
        Random.positions(&format!("if a\n{block}\n&& drand48 {{ 1 }}"), &[]);
        Random.positions(
            &format!("if a\n{block}\n&& drand48 {{ 1 }} {{ b() }}"),
            &[(line, 4)],
        );
        Random.positions(
            &format!("switch a\n{block}\n+ drand48 {{\ndefault: break\n}}"),
            &[],
        );
        Random.positions(
            &format!("switch x {{\ncase 1 where a\n{block}\n: drand48()\ndefault: break\n}}"),
            &[(line + 1, 3)],
        );
        Random.positions(
            &format!("let v = flag ? a\n{block}\n : drand48()"),
            &[(line, 4)],
        );
        Random.positions(&format!("let v = flag ? a\n{block}\n : obj.drand48()"), &[]);
    }
}

#[test]
fn aPostfixMemberKeepsItsInitializerAndBothBranches() {
    for start in [
        "struct S { let v = a",
        "enum S { static let v = a",
        "func f() { let v = a",
    ] {
        Random.positions(
            &format!("{start}\n#if D\n.f(drand48())\n#endif\n+ drand48()\n}}"),
            &[(3, 4), (5, 3)],
        );
        Random.positions(
            &format!(
                "{start}\n#if D\n.f(obj.drand48())\n#else\n.g(drand48())\n#endif\n+ drand48()\n}}"
            ),
            &[(5, 4), (7, 3)],
        );
        Random.positions(
            &format!("{start}\n#if D\n#if E\n.f(drand48())\n#endif\n#endif\n+ drand48()\n}}"),
            &[(4, 4), (7, 3)],
        );
        Random.positions(&format!("{start}\n#if D\n.f(drand48())\n#elseif E\n.g(drand48())\n#else\n.h(drand48())\n#endif\n+ drand48()\n}}"), &[(3,4),(5,4),(7,4),(9,3)]);
        Random.positions(
            &format!("{start}\n#if D\n.f(obj.drand48())\n#endif\nfunc drand48() {{}}\n}}"),
            &[],
        );
    }
}

#[test]
fn aStatementBranchEndsTheTypeBeforeTheFirstCall() {
    for declaration in ["var x: drand48", "typealias T = Int", "var f: (T) -> Foo"] {
        Random.positions(
            &format!("func f() {{\n{declaration}\n#if D\n#if E\ndrand48()\n#endif\n#endif\n}}"),
            &[(5, 1)],
        );
        Random.positions(
            &format!(
                "func f() {{\n{declaration}\n#if D\n#if E\nfunc drand48() {{}}\n#endif\n#endif\n}}"
            ),
            &[],
        );
        Random.positions(
            &format!(
                "func f() {{\n{declaration}\n#if D\ndrand48()\n#elseif E\ndrand48()\n#endif\n}}"
            ),
            &[(4, 1), (6, 1)],
        );
    }
}

#[test]
fn anAttributedTypePatternKeepsCallsInItsConditionAndBody() {
    for pattern in [
        "if case is @Sendable () -> Void =",
        "guard case is @MainActor @Sendable () -> Void =",
        "if case let f as @Sendable () -> Void =",
        "if case let f: @Sendable () -> Void =",
        "for case is @Sendable () -> Void in",
        "do {} catch is @Sendable () -> Void where",
    ] {
        let tail = if pattern.starts_with("guard") {
            " else"
        } else {
            ""
        };
        Random.positions(
            &format!("{pattern}\ndrand48(){tail} {{\n drand48()\n}}"),
            &[(2, 1), (3, 2)],
        );
        Random.positions(
            &format!("{pattern}\nobj.drand48(){tail} {{\n drand48()\n}}"),
            &[(3, 2)],
        );
    }
    Random.positions(
        "switch x {\ncase is @Sendable () -> Void where drand48():\n drand48()\ndefault: break\n}",
        &[(2, 36), (3, 2)],
    );
}

#[test]
fn aDeclarationCannotSupplyTheBaseOfAConditionalMember() {
    for declaration in [
        "let v: Int",
        "typealias X = Int",
        "@_silgen_name(\"s\") func external()",
        "var v: Int?",
        "let f: (T, U) -> Bool",
        "let pair: [Int: (T, U)]",
        "typealias F = @Sendable (Int) -> Int",
        "var p: any P & Q",
        "let v: Pair<Int, Bool>",
        "let v: T.Type",
    ] {
        let start = format!("func i() {{\n{declaration}");
        Fatal.positions(
            &format!("{start}\n#if D\n.z\n#else\nfatalError()\n#endif\n}}"),
            &[(6, 1)],
        );
        Random.positions(
            &format!("{start}\n#if D\n.z\n#elseif E\nprint(drand48())\n#endif\n}}"),
            &[(6, 7)],
        );
        Random.positions(
            &format!("{start}\n#if D\n#if E\n.z\n#endif\n#else\nprint(drand48())\n#endif\n}}"),
            &[(8, 7)],
        );
        Random.positions(
            &format!("{start}\n#if canImport(Foundation)\n.z\n#endif\ndrand48()\n}}"),
            &[(6, 1)],
        );
        Random.positions(
            &format!("{start}\n#if D\n.z(drand48())\n#else\nobj.drand48()\n#endif\n}}"),
            &[(4, 4)],
        );
        Random.positions(
            &format!("{start}\n#if D\n.drand48()\n#else\nfunc drand48() {{}}\n#endif\n}}"),
            &[],
        );
        Random.positions(
            &format!("{start}\nlet x: T = flag ? a\n#if D\n.f(drand48())\n#endif\n: drand48()\n}}"),
            &[(5, 4), (7, 3)],
        );
    }
}

#[test]
fn nestedAlternatesKeepTheBaseOfAConditionalMember() {
    for branch in ["#else", "#elseif E", "#elseif canImport(Foundation)"] {
        for (inside, line) in [
            ("#if F\n.c\n#endif", 9),
            ("#if F\n#endif", 8),
            ("#if F\n#else\n.c\n#endif", 10),
            ("#if F\n#elseif K\n.c\n#endif", 10),
            ("#if F\n#if G\n.c\n#endif\n#endif", 11),
            ("#if F\n.c\n#else\n#if G\n.d\n#endif\n#endif", 13),
            ("#if F\n.c\n#elseif G\n.d\n#endif", 11),
        ] {
            let block = format!("#if D\n.b\n{branch}\n{inside}\n#endif");
            Random.positions(&format!("if a\n{block}\n.flag && drand48 {{ 1 }}"), &[]);
            Random.positions(
                &format!("if a\n{block}\n.flag && drand48 {{ 1 }} {{ b() }}"),
                &[(line, 10)],
            );
            Random.positions(
                &format!("switch a\n{block}\n.i + drand48 {{ default: break }}"),
                &[],
            );
            Random.positions(
                &format!(
                    "switch x {{\ncase 1 where a\n{block}\n.flag: drand48()\ndefault: break\n}}"
                ),
                &[(line + 1, 8)],
            );
            Random.positions(
                &format!("let v = flag ? a\n{block}\n: drand48()"),
                &[(line, 3)],
            );
            Random.positions(&format!("let v = flag ? a\n{block}\n: obj.drand48()"), &[]);
        }
    }
}

#[test]
fn nestedMemberArgumentsAndTheNextCallKeepTheirInitializer() {
    for owner in ["struct S", "class C", "enum E", "actor A", "extension T"] {
        for branch in ["#else", "#elseif E", "#elseif canImport(Foundation)"] {
            let start =
                format!("{owner} {{ static let x = A()\n#if D\n.b(drand48())\n{branch}\n#if F");
            Random.positions(
                &format!("{start}\n.c(drand48())\n#endif\n#endif\n.g(drand48())\n}}"),
                &[(3, 4), (6, 4), (9, 4)],
            );
            Random.positions(
                &format!("{start}\n.c(obj.drand48())\n#endif\n#endif\n.g(obj.drand48())\n}}"),
                &[(3, 4)],
            );
            Fatal.positions(
                &format!("{start}\n.c(fatalError())\n#endif\n#endif\n.g(fatalError())\n}}"),
                &[(6, 4), (9, 4)],
            );
        }
    }
}

#[test]
fn anInfixClosureOperandDoesNotCompleteTheCondition() {
    for subject in [
        "v as? nonisolated(nonsending) () async -> Void",
        r"\A.i",
        r"\A<Int, T>.i",
        r"\.i",
        "v as? nonisolated(nonsending) () -> Int?",
        "v as? nonisolated(nonsending) () -> [Int]",
        "v as? nonisolated(nonsending) () -> Pair<A, B>",
    ] {
        for gap in [" ?? ", " !? ", " /*a*/??/*b*/", "\n?? ", " ??\n"] {
            let line = if gap.contains('\n') { 3 } else { 2 };
            let operand = format!("{subject}{gap}{{}}");
            for head in ["if", "while", "for x in xs where", "do {} catch x where"] {
                Random.positions(&format!("{head} {operand} && drand48 {{ 1 }}"), &[]);
                let body = format!("{head} {operand} && drand48 {{\ndrand48()\n}}");
                Random.positions(&body, &[(line, 1)]);
            }
            Random.positions(&format!("if {operand}, drand48 {{ 1 }}"), &[]);
            Random.positions(
                &format!("switch {operand} + drand48 {{ default: break }}"),
                &[],
            );
        }
        Random.positions(
            &format!("if {subject} {{ b() }}\n{{ 1 }} ?? drand48()"),
            &[(2, 10)],
        );
    }
}

#[test]
fn anAttachedOptionalSuffixKeepsTheBodyWithItsType() {
    for suffix in ["?", "!", "??"] {
        for result in ["Int", "[Int]", "(Int, Int)"] {
            Random.positions(
                &format!("if f is nonisolated(nonsending) () -> {result}{suffix} {{ 1 }}\n{{ 2 }} ?? drand48()"),
                &[(2, 10)],
            );
        }
    }
}

#[test]
fn aClosureLiteralCanTakeATrailingClosureInsideACondition() {
    Fatal.positions(
        "if flag && { (f: () -> Int) in f() > 0 } { 1 } && (try! h() as! Bool) { fatalError() }",
        &[(1, 73)],
    );
    for head in [
        "if flag &&",
        "while ok &&",
        "if let x =",
        "if let a,",
        "for x in xs where",
        "do {} catch _ where",
    ] {
        for operand in [
            "{ f in f() }",
            "{ $0() }",
            "{ [x] f in f(x) }",
            "({ f in f() })",
            "{\n  f in f()\n}",
        ] {
            let line = if operand.contains('\n') { 4 } else { 2 };
            let start = format!("{head} {operand} {{ 1 }}");
            Random.positions(&format!("{start} && drand48 {{ 1 }}"), &[]);
            Random.positions(
                &format!("{start} && drand48 {{\ndrand48()\n}}"),
                &[(line, 1)],
            );
            Random.positions(
                &format!("{start} && drand48 {{ 1 }} {{\ndrand48()\n}}"),
                &[
                    (line - 1, 4 + start.lines().last().unwrap().len() + 1),
                    (line, 1),
                ],
            );
        }
    }
}

#[test]
fn anImplicitMemberAfterAnIsolatedTypeCanTakeATrailingClosure() {
    Random.positions(
        "if v as? nonisolated(nonsending) () -> Int !! .make { 1 } && drand48 { 2 } {\ndrand48()\n}",
        &[(1, 62), (2, 1)],
    );
    for head in ["if", "while", "for x in xs where", "do {} catch x where"] {
        for cast in ["is", "as?"] {
            for result in ["Int", "(Int, Int)", "T<U>", "[Int]", "Int?"] {
                for operator in ["!!", "?!", "!", "??", "!?"] {
                    let prefix = format!(
                        "{head} v {cast} nonisolated(nonsending) () -> {result} {operator}"
                    );
                    for member in [".make", ".init"] {
                        let first = format!("{prefix} {member} {{ 1 }} && ");
                        Random.positions(&format!("{first}drand48 {{ 2 }}"), &[]);
                        Random.positions(
                            &format!("{first}drand48 {{ 2 }} {{\ndrand48()\n}}"),
                            &[(1, first.len() + 1), (2, 1)],
                        );
                        Random.positions(&format!("{first}obj.drand48 {{ 2 }}"), &[]);
                    }
                }
            }
        }
    }
}

#[test]
fn onlyTheBodyOfTheConditionalCanOwnItsAlternate() {
    Random.positions(
        "let y = if flag && foo() { 1 }\n{ 1 } ?? drand48() { fatalError() } else { drand48() }",
        &[(2, 10), (2, 44)],
    );
    Fatal.positions(
        "let y = if flag && foo() { 1 }\n{ 1 } ?? drand48() { fatalError() } else { drand48() }",
        &[(2, 22)],
    );
    Random.positions(
        "let y = if flag && foo() { 1 } { 1 } ?? drand48() { fatalError() } else { drand48() }",
        &[(1, 41), (1, 75)],
    );
    Fatal.positions(
        "let y = if flag && foo() { 1 } { 1 } ?? drand48() { fatalError() } else { drand48() }",
        &[(1, 53)],
    );
    Random.positions(
        "if flag && foo() { 1 }\n{ 1 } else { drand48() }",
        &[(2, 14)],
    );
    Random.positions(
        "let v = if foo() { 1 }\n{ 1 } else { drand48() }",
        &[(2, 14)],
    );
    Random.positions("if flag && foo { 1 }\n{ 1 } else { drand48() }", &[(2, 14)]);
    Random.positions("if true { 1 } else { drand48() }", &[(1, 22)]);
    Random.positions(
        "let v = if true { 1 } else if flag && foo() { 1 }\n{ 1 } else { drand48() }",
        &[(2, 14)],
    );
    Random.positions(
        "if drand48 { 1 }\n{ 1 } else { drand48() }",
        &[(1, 4), (2, 14)],
    );
    Random.positions(
        "if drand48 { 1 } { 1 } else { drand48() }",
        &[(1, 4), (1, 31)],
    );
    Random.positions(
        "if foo { drand48() }\n{ drand48() } else { drand48() }\ndrand48()",
        &[(1, 10), (2, 3), (2, 22), (3, 1)],
    );
}

#[test]
fn aRootTypeCannotTakeArgumentsButMayBeATuple() {
    Random.positions(
        "if \\A(drand48()) { drand48() } else { drand48() }",
        &[(1, 7), (1, 20), (1, 39)],
    );
    Random.positions(
        "if \\(Int,Int).0, drand48() { drand48() }",
        &[(1, 18), (1, 30)],
    );
}

#[test]
fn completedPathsCannotBorrowTheNextDeclarationsParentheses() {
    for path in [
        "\\A.b[0]",
        "\\A.i?",
        "\\A.i!",
        "\\A.k",
        "\\A.other?.k",
        "\\A[0]!",
        "\\A.b[0]",
    ] {
        for separator in ["\n", "\n\n", ";\n", " /*test*/\n", "\n"] {
            let line = if separator == "\n\n" { 3 } else { 2 };
            Random.positions(
                &format!("struct S {{ let x = {path}{separator}@A(drand48()) var y: Int }}"),
                &[(line, 4)],
            );
            Random.positions(&format!("struct S {{ let x = {path}{separator}subscript(a:Int) -> Int {{ drand48() }}\n}}"), &[(line,27)]);
            Random.positions(
                &format!("struct S {{ let x = {path}{separator}func f() {{ _ = drand48() }} }}"),
                &[(line, 16)],
            );
            Random.positions(
                &format!("let p = {path}{separator}let y = (drand48()), z = drand48()"),
                &[(line, 10), (line, 26)],
            );
            Fatal.positions(
                &format!("let x = {path}{separator}@A(drand48()) let x = a< b, c > (fatalError())"),
                &[(line, 34)],
            );
        }
    }
}

#[test]
fn anUnfinishedPathChainCannotHideTheNextDeclaration() {
    for width in [1, 31, 2, 512, 257, 1] {
        for (prefix, unit) in [
            ("if f(", "\\A.k ?? "),
            ("bag[", "\\A.k ?? "),
            ("let v = ", "x ? \\A.k ?? "),
            ("if f(", "\\A.k ?? g(1) "),
        ] {
            let source = format!(
                "let before = drand48()\n{prefix}{}x\nlet after = drand48()\nlet last = try! f()",
                unit.repeat(width),
            );
            Random.positions(&source, &[(1, 14), (3, 13)]);
        }
    }
}

#[test]
fn aKeyPathInAParameterDefaultCannotConsumeTheNextParameter() {
    Random.positions(
        "func t(a: Any = \\A.k ?? f(1), b: Any = drand48()) {}",
        &[(1, 40)],
    );
    Random.positions("func t(a: Any = f(1), b: Any = drand48()) {}", &[(1, 32)]);
    Random.positions(
        "struct S { init(a: Any = \\A.k ?? f(1), b: Any = drand48()) {} }",
        &[(1, 49)],
    );
}

#[test]
fn aRecoveredMethodBodyCanContainAPropertyObserver() {
    Random.positions(
        "struct S {\n    var r: Any = \\A.k ?? A()[true] { didSet { _ = drand48() } }\n    var v: Any = drand48()\n}",
        &[(2, 51), (3, 18)],
    );
}

#[test]
fn anOrdinaryArrayCannotResumeAnAbandonedStatement() {
    Random.positions(
        "for x in a where b { y }\n+ a {\nreturn [a, drand48()]\nlet q = drand48()\n}\ndrand48()",
        &[(6, 1)],
    );
    Random.positions(
        "let r = [\\A.k ??\n f(drand48()),\n drand48(),\n y as! Bool]",
        &[(2, 4), (3, 2)],
    );
    Random.positions(
        "for x in a where b { y }\n+ a {\nreturn [a, b]\ndrand48()\n}\ndrand48()",
        &[(6, 1)],
    );
}

#[test]
fn aForcedMemberTypeKeepsTheNextClosureAndTheBodySeparate() {
    Random.positions(
        "func q(a: Any = \\A.k ?? A().k!, b: Any = { 1 }) {\n _ = drand48()\n}",
        &[(2, 6)],
    );
    Fatal.positions(
        "func q(a: Any = \\A.k ?? A().k!, b: () -> Any = { 1 }) -> Int { fatalError() }",
        &[(1, 64)],
    );
    Bundle.positions("struct S { init(a: Any = \\A.k ?? A().k!, b: () -> Void = {}) { NSLocalizedString(\"k\", comment: \"\") } }", &[(1, 64)]);
    Random.positions(
        "func q(a: Any = \\A.k ?? A().k!,\n b: Any = f(drand48())) {\n _ = drand48()\n}",
        &[(2, 13), (3, 6)],
    );
    Random.positions(
        "func q(a: Any = \\A.k ?? A().k!, b: Any = { drand48() }) {\n _ = drand48()\n}",
        &[(1, 44), (2, 6)],
    );
    Random.positions(
        "struct S { init(a: Any = \\A.k ?? A().k!, b: Any = { drand48() }) {\n _ = drand48()\n} }",
        &[(1, 53), (2, 6)],
    );
    Random.positions(
        "func q(a: Any = \\A.k ?? A().k!,\n b: Any = { drand48() }) {\n _ = drand48()\n}",
        &[(2, 13), (3, 6)],
    );
    Random.positions("struct S { init(a: Any = \\A.k ?? A().k!,\n b: Any = { drand48() }) {\n _ = drand48()\n} }", &[(2, 13), (3, 6)]);
    Random.positions(
        "func q(a: Any = \\A.k ?? A().k!, b: [[Int]] = [[1], [2]]) {\n _ = drand48()\n}",
        &[(2, 6)],
    );
    Random.positions(
        "func q(a: Any = \\A.k ?? A().k!,\n b: [[Int]] = [[1], [2]]) {\n _ = drand48()\n}",
        &[(3, 6)],
    );
}

#[test]
fn anUnfinishedCallCanLeaveAStandaloneClosureOnTheNextLine() {
    Random.positions("_ = f(\\A.k ?? 1,\n { drand48() }())", &[(2, 4)]);
}

#[test]
fn aDictionaryInAnAbandonedArgumentCanKeepItsOwnCall() {
    Random.positions(
        "if x ? p(\\A.k ?? f([1: drand48()], 1)) : p(z), c { }",
        &[(1, 24)],
    );
}

#[test]
fn subscriptArgumentsDistinguishLabelsFromDictionaryKeys() {
    Random.positions("let x = [1: drand48()]", &[(1, 13)]);
    Random.positions("let x = \\A.k ?? [1: drand48()]", &[(1, 21)]);
    Random.positions("let x = \\A.k ?? [key: drand48()]", &[(1, 23)]);
    Random.positions(
        "let x = \\A.k ?? [\"\\(drand48())\": drand48()]",
        &[(1, 21), (1, 34)],
    );
    Random.positions(
        "let x = \\A.k ?? [drand48(): drand48()]",
        &[(1, 18), (1, 29)],
    );
    Random.positions("let x = \\A.k ?? [a.b: drand48()]", &[(1, 23)]);
    Random.positions("let x = \\A.k ??\n [1: drand48()]", &[(2, 6)]);
    Random.positions(
        "let x = v[foo: ok ? drand48() : drand48()]",
        &[(1, 21), (1, 33)],
    );
    Random.positions("let x = \\A.k ?? [1: drand48()]", &[(1, 21)]);
    Random.positions("let x = [1: drand48()]", &[(1, 13)]);
}

#[test]
fn reservedWordsCanLabelASubscript() {
    for (source, positions) in [
        ("let x = v[a: drand48()]\ndrand48()", &[(1, 14), (2, 1)][..]),
        ("let x = v[in: drand48()]\ndrand48()", &[(1, 15), (2, 1)]),
        ("let x = [nil: drand48()]\ndrand48()", &[(1, 15), (2, 1)]),
        ("let x = [self: drand48()]\ndrand48()", &[(1, 16), (2, 1)]),
        ("let x = v[a: drand48()]\ndrand48()", &[(1, 14), (2, 1)]),
    ] {
        Random.positions(source, positions);
    }
}

#[test]
fn aTrailingClosureCanContinueInsideASubscript() {
    Random.positions(
        "\\A.Type.b[f(.z) { drand48() } b: { \"\\(drand48())\" }]",
        &[(1, 19), (1, 39)],
    );
    Random.positions(
        "let x = a[f() { drand48() } b: { drand48() }]",
        &[(1, 17), (1, 34)],
    );
    Random.positions(
        "let x = a[if let q: T { 1 } else { 2 },\n drand48()]",
        &[(2, 2)],
    );
}

// Swift accepts an operator after a bare key path. SwiftLint's parser does not
// and loses the code around it. Every call that Swift compiles is reported.
#[test]
fn anOperatorAfterAKeyPathKeepsEveryCall() {
    for (source, positions) in [
        (
            "if \\.i ! drand48() {\ndrand48()\n}\ndrand48()",
            &[(1, 10), (2, 1), (4, 1)][..],
        ),
        (
            "let x = \\A.k ?? other, y = drand48()\ntry! load()",
            &[(1, 28)],
        ),
        ("let r: Any = \\A.k ??\n{ 1 }, v = drand48()", &[(2, 12)]),
        (
            "if p(\\A.i ?? {\n drand48()\n}()) { drand48() }",
            &[(2, 2), (3, 8)],
        ),
        (
            "struct S { let x = ok ? \\A.k ??\nlookup(drand48()) : drand48(), z = drand48() }",
            &[(2, 8), (2, 21), (2, 36)],
        ),
        (
            "switch x {\ncase 1 where \\A.i !! g(\ntrue)\n: drand48()\ndefault: drand48()\n}",
            &[(4, 3), (5, 10)],
        ),
        (
            r#"if (\A.i! !! { drand48() > 0 }), drand48() > 0 { try! load() }"#,
            &[(1, 16), (1, 34)],
        ),
        (
            r#"while p(\A.i ?? { 1 }, x), drand48() > 0 { _ = y as! Bool }"#,
            &[(1, 28)],
        ),
        (
            r#"let v = if \A.i !! { true }, drand48 { Int(drand48()) } else { fatalError() }"#,
            &[(1, 44)],
        ),
        (
            r#"let v = if \A.i !! { true }, drand48() > 0 { 1 } else { 2 }"#,
            &[(1, 30)],
        ),
        (
            "if p(\\A.i ?? make({ drand48() })) { drand48() }\ndrand48()",
            &[(1, 21), (1, 37), (2, 1)],
        ),
        (
            "let x = [\"a\": \\A.k ??\n f([drand48()]),\n \"b\": drand48()]\ndrand48()",
            &[(2, 5), (3, 7), (4, 1)],
        ),
        (
            "struct S { init(a: Any = ok ? \\A.k ??\n  (1) : drand48(), b: [[Int]] = [[1], [2]]) {\n _ = drand48()\n} }\ndrand48()",
            &[(2, 9), (3, 6), (5, 1)],
        ),
        (
            "use(\\A<X,Y> ! drand48(), drand48())\n",
            &[(1, 15), (1, 26)],
        ),
        (
            "func q(a: Any = \\A.k ?? \"s\",\n b: Any = { drand48() }) { _ = drand48() }",
            &[(2, 13), (2, 32)],
        ),
        (
            "if \\A.i !! { true } && flag\n { Int(drand48()) } else { fatalError() }",
            &[(2, 8)],
        ),
        (
            r#"switch p(\A.i ?? { 1 }, drand48()) { default: drand48() }"#,
            &[(1, 25), (1, 47)],
        ),
        (
            r#"if (\A.k ?? lookup(drand48()), drand48()).0 { try! load() }"#,
            &[(1, 20), (1, 32)],
        ),
        (
            r#"struct S { let p = (\A.k ?? lookup(drand48())), w = drand48() }"#,
            &[(1, 36), (1, 53)],
        ),
        (
            r#"struct S { let result = (a: \A.k ?? make(make(drand48())), @A(drand48()) Double).a, after = drand48() }"#,
            &[(1, 47), (1, 63), (1, 93)],
        ),
        (
            "struct S { let x = ok ? \\A.k ??\nother : drand48(), w = drand48() }",
            &[(2, 9), (2, 24)],
        ),
        (
            r#"struct S { let r = p(\A.i ?? make({ drand48() })(), drand48()), z = drand48() }"#,
            &[(1, 37), (1, 53), (1, 69)],
        ),
        (
            "struct S { var r: Any = \\A.k ?? other { didSet { _ = drand48() } }\n var w: Any = drand48() }",
            &[(1, 54), (2, 15)],
        ),
        (
            r#"let ans = [p(\A.i ?? { drand48() }()),p(drand48())]"#,
            &[(1, 24), (1, 41)],
        ),
        (
            "let r: [Any] = [p(\\A.k ?? f(drand48())),\n drand48(),\n y as! Bool]",
            &[(1, 29), (2, 2)],
        ),
        (
            r#"func t(a: Any = \A.k ?? A()[0], b: Any = drand48()) { _ = drand48() }"#,
            &[(1, 42), (1, 59)],
        ),
        (
            "let r: [Int: Any] = [1: \\A.k ??\n{ 1 }, 2: drand48()]",
            &[(2, 11)],
        ),
        (r#"if p(p(\A.i ?? choose { 1 })) { drand48() }"#, &[(1, 33)]),
        (
            r#"func t(a: Any = \A.k ?? { drand48() }, b: Any = drand48()) { _ = drand48() }"#,
            &[(1, 27), (1, 49), (1, 66)],
        ),
        (
            r#"if \A.i !! { true }+drand48() { drand48() }"#,
            &[(1, 21), (1, 33)],
        ),
        (r#"_ = p(\A.i ?? [1].map { $0 }, drand48())"#, &[(1, 31)]),
        (r#"if \A.f(), drand48() { drand48() }"#, &[(1, 12), (1, 24)]),
        (
            "if \\A.i ??\n[drand48()] { drand48() } else { fatalError() }",
            &[(2, 2), (2, 15)],
        ),
        (
            r#"let r = (a: bag[\A.k ?? { drand48() }()], b: lookup(drand48())).a"#,
            &[(1, 27), (1, 53)],
        ),
        (
            "let r: [Any] = [\\A.k ??\n { 1 }(),\n { 2 },\n drand48()]",
            &[(4, 2)],
        ),
        (
            r#"struct S { let x = (a: \A.k ?? make({drand48()})(), #fileID + drand48()).a, w = drand48() }"#,
            &[(1, 38), (1, 63), (1, 81)],
        ),
        (
            r#"func t(a: Any = \A.k ?? true, b: Any = drand48()) { _ = drand48() }"#,
            &[(1, 40), (1, 57)],
        ),
        (
            "let r: [String: Any] = [\"a\": \\A.k ??\n{ 1 }, \"b\": drand48()]",
            &[(2, 13)],
        ),
        (
            r#"if ok ? \A.k ?? drand48() : try! g(), drand48() { drand48() }"#,
            &[(1, 17), (1, 39), (1, 51)],
        ),
        (
            r#"let v = (a: \A.k ?? lookup(drand48()), b: drand48()).a"#,
            &[(1, 28), (1, 43)],
        ),
        (
            r#"func t(a: Any = \A.k ?? a.k, b: Any = drand48()) { _ = drand48() }"#,
            &[(1, 39), (1, 56)],
        ),
        (
            r#"if \A.i ?? {} { drand48() } else { drand48() }"#,
            &[(1, 17), (1, 36)],
        ),
        (
            "use(\\A.k ?? drand48(), drand48())\ndrand48()",
            &[(1, 13), (1, 24), (2, 1)],
        ),
        (
            "switch x {\ncase 1 where \\A.i ?? g() && flag ? drand48() : drand48(): drand48()\ndefault: drand48()\n}",
            &[(2, 36), (2, 48), (2, 59), (3, 10)],
        ),
        (
            "func q(a: Any = \\A.k ?? (1),\n b: Any = f(drand48())) {\n _ = drand48()\n}",
            &[(2, 13), (3, 6)],
        ),
        (
            r#"struct S { subscript(a: Any = \A.k ?? a.k, b: Any = [1].map { _ in drand48() }) -> Double { return drand48() } }"#,
            &[(1, 68), (1, 100)],
        ),
        (
            r#"let r = bag[ok ? bag[\A.k ?? f(drand48())] : drand48()], w = drand48()"#,
            &[(1, 32), (1, 46), (1, 62)],
        ),
        (
            "struct S { subscript(a: Any = \\A.k ?? get(f(drand48()))!,\n b: Any = drand48()) -> Double { return drand48() } }",
            &[(1, 45), (2, 11), (2, 41)],
        ),
        (
            r#"use([bag[\A.k ?? lookup(drand48())]].isEmpty, drand48())"#,
            &[(1, 25), (1, 47)],
        ),
        (
            "switch ok { case true where (\\A.k ?? lookup(drand48())): drand48()\ndefault: drand48() }",
            &[(1, 45), (1, 58), (2, 10)],
        ),
        (
            r#"if p(x ? p(\A.k ?? V { 1 }.v) : drand48()), x { _ = y as! Bool } else { _ = drand48() }"#,
            &[(1, 33), (1, 77)],
        ),
        (
            r#"struct S { let r = p(1) ? p(\A.k ?? V { 1 }.v) : drand48() > 0 }"#,
            &[(1, 50)],
        ),
        (
            r#"switch ok { case true: if p(\A.k ?? a.b { drand48() }) { drand48() } case _ where p(drand48()): _ = try! load() }"#,
            &[(1, 43), (1, 58), (1, 85)],
        ),
        ("let x = make([\\A.k ??\nlookup(drand48())])[0]", &[(2, 8)]),
        (
            r#"if \A.i ?? +drand48() { drand48() }"#,
            &[(1, 13), (1, 25)],
        ),
        (
            "func t(a: Any = \\A.k ??\n (drand48()), b: Any = drand48()) { _ = drand48() }",
            &[(2, 3), (2, 24), (2, 41)],
        ),
        (
            r#"func t(a: Any = \A.k ?? "s", b: Any = drand48()) { _ = drand48() }"#,
            &[(1, 39), (1, 56)],
        ),
        (
            r#"if p(\A.i ?? { 1 }) { _ = drand48() } else { _ = y as! Bool }"#,
            &[(1, 27)],
        ),
        (
            "func t(a: Any = \\A.k ?? f(drand48()),\n b: Any = drand48()) { _ = drand48() }",
            &[(1, 27), (2, 11), (2, 28)],
        ),
        (
            r#"if p(\A.i ?? { if p(\A.i ?? { 1 }) { drand48() }; return 1 }()) { drand48() }"#,
            &[(1, 38), (1, 67)],
        ),
        (
            "switch x {\ncase 1 where \\A.i ?? {} && drand48 { 1 }: drand48()\ndefault: drand48()\n}",
            &[(2, 28), (2, 43), (3, 10)],
        ),
        (
            "switch x {\ncase 1 where \\A.i ?? g(),\n drand48(): drand48()\ndefault: drand48()\n}",
            &[(3, 2), (3, 13), (4, 10)],
        ),
        (
            "switch x {\ncase 1 where \\A.i ?? g(), drand48(): drand48()\ndefault: drand48()\n}",
            &[(2, 27), (2, 38), (3, 10)],
        ),
        (r#"if \A.i! {}, drand48() { fatalError() }"#, &[(1, 14)]),
        (
            "if \\.i ! { drand48() } && drand48 { drand48() }\ndrand48()",
            &[(1, 12), (1, 37), (2, 1)],
        ),
        (
            "switch x {\ncase 1 where \\A.i ?? g(\ndrand48()\n): drand48()\ndefault: break\n}",
            &[(3, 1), (4, 4)],
        ),
        (
            "if \\A.i ??\n({}) { drand48() }\nelse { fatalError() }\ndrand48()",
            &[(2, 8), (4, 1)],
        ),
        (
            r#"let r = (a: \A.k ?? lookup(drand48()), [drand48()]).a"#,
            &[(1, 28), (1, 41)],
        ),
        (
            "func t(a: Any = \\A.k ??\tdrand48(),\n b: Any = drand48()) {\n _ = drand48()\n}",
            &[(1, 25), (2, 11), (3, 6)],
        ),
        (
            "if \\A.f(_:true),\ndrand48() > 0 {\n  drand48()\n}",
            &[(2, 1), (3, 3)],
        ),
        (
            "let p = make(\\A.k ?? lookup(\ndrand48()))\ndrand48()",
            &[(2, 1), (3, 1)],
        ),
        (
            r#"struct S { let x = (a: \A.k ?? make({drand48()})(), #s { drand48() } { drand48() }).a, w = drand48() }"#,
            &[(1, 38), (1, 58), (1, 72), (1, 92)],
        ),
        (
            "use([[\\A.k ??\n  lookup(drand48())]][0][0], drand48())",
            &[(2, 10), (2, 30)],
        ),
        (
            r#"if ok ? p(\A.i ?? V { drand48() }.v) : drand48() > 0 { try! f() }"#,
            &[(1, 23), (1, 40)],
        ),
        (
            r#"let x = (a: \A.k ?? lookup(drand48()), b: !drand48()).a"#,
            &[(1, 28), (1, 44)],
        ),
        (
            "if \\A.i ??\n({}) { drand48() } else { fatalError() }",
            &[(2, 8)],
        ),
        (
            r#"if \A.i ?? "x \({ drand48() }())" { drand48() } else { fatalError() }"#,
            &[(1, 19), (1, 37)],
        ),
        (r#"let p = y[\A.k ?? drand48()]"#, &[(1, 19)]),
        (
            r#"let p = "\(\A.i ?? g(drand48())) \(drand48())""#,
            &[(1, 22), (1, 36)],
        ),
        (
            "if p((a: \\A.k ?? lookup(drand48()), b:\n    drand48())) { _ = try! load() }",
            &[(1, 25), (2, 5)],
        ),
        (
            "if p([\\A.k ??\n V { drand48() }.v]) { drand48() }",
            &[(2, 6), (2, 24)],
        ),
        (
            "struct S { subscript(a: Any = \\A.k ??\n A.init().k!, b: [Any] = [{ drand48() },1]) -> Double { return drand48() } }",
            &[(2, 29), (2, 64)],
        ),
    ] {
        Random.positions(source, positions);
    }
}

#[test]
fn anUnsafeCollectionKeepsItsKeysAndTheNextStatement() {
    for (source, positions) in [
        (
            "let d = unsafe [1: drand48()]\ndrand48()",
            &[(1, 20), (2, 1)][..],
        ),
        (
            "let d = unsafe [\"a\": drand48()]\ndrand48()",
            &[(1, 22), (2, 1)],
        ),
        ("let d = try! unsafe [k.v: drand48()]", &[(1, 27)]),
        ("let d = unsafe[drand48()]\ndrand48()", &[(1, 16), (2, 1)]),
    ] {
        Random.positions(source, positions);
    }
}

#[test]
fn aKeyPathDefaultLeavesTheSignatureAndBodyIntact() {
    for (source, positions) in [
        (
            r#"func q(z: Any = \A.k ?? A(k: Int(1) > 0 ? 1 : 2).k!, b: Any = drand48()) { _ = drand48() }"#,
            &[(1, 63), (1, 80)][..],
        ),
        (
            "func q(z: Any = \\A.k ?? f((1, 2)).0,\n b: Any = 1) { _ = drand48() }",
            &[(2, 20)],
        ),
        (
            "struct S { subscript(z: Any = \\A.k ?? A().k.map(f), b: Any = { drand48() }) -> Int { Int(drand48()) } }",
            &[(1, 64), (1, 90)],
        ),
        (
            "func t() {\n f(\\A.k ??\n A.init(),\n drand48())\n}",
            &[(4, 2)],
        ),
        (
            r#"let v: Any = c ? \A.k ?? A.init() : drand48()"#,
            &[(1, 37)],
        ),
        (
            r#"let v: Any = c ? (\A.k) ?? A.init() : drand48()"#,
            &[(1, 39)],
        ),
    ] {
        Random.positions(source, positions);
    }
}

#[test]
fn anImplicitMemberAfterASeparatedMarkKeepsTheConditionAndBody() {
    for (source, positions) in [
        (
            r"if \A.i ?? .make { 1 } == Int(drand48()) { _ = drand48() }",
            &[(1, 31), (1, 48)][..],
        ),
        (
            r"while \A.i !! .make { 1 } == Int(drand48()) { _ = drand48() }",
            &[(1, 34), (1, 51)],
        ),
        (
            r"switch \A.i ?? .make { 1 } + Int(drand48()) { default: drand48() }",
            &[(1, 34), (1, 56)],
        ),
    ] {
        Random.positions(source, positions);
    }
}
