#[path = "CallContexts.rs"]
mod CallContexts;
#[path = "CallReports.rs"]
mod CallReports;
#[path = "CallValues.rs"]
mod CallValues;

use super::{Files, selected};

struct Check {
    name: &'static str,
    identifier: &'static str,
    title: &'static str,
    message: &'static str,
}

const Random: Check = Check {
    name: "legacyRandom",
    identifier: "legacy_random",
    title: "Legacy Random",
    message: "Prefer using `type.random(in:)` over legacy functions",
};

const Graphics: Check = Check {
    name: "legacyUigraphicsFunction",
    identifier: "legacy_uigraphics_function",
    title: "Legacy UIGraphics Function",
    message: "Prefer using `UIGraphicsImageRenderer` over legacy functions",
};

const Failure: Check = Check {
    name: "xctfailMessage",
    identifier: "xctfail_message",
    title: "XCTFail Message",
    message: "An XCTFail call should include a description of the assertion",
};

const Fatal: Check = Check {
    name: "fatalErrorMessage",
    identifier: "fatal_error_message",
    title: "Fatal Error Message",
    message: "A fatalError call should have a message",
};

const Assertion: Check = Check {
    name: "discouragedAssert",
    identifier: "discouraged_assert",
    title: "Discouraged Assert",
    message: "Prefer `assertionFailure()` and/or `preconditionFailure()` over `assert(false)`",
};

const Key: Check = Check {
    name: "nslocalizedstringKey",
    identifier: "nslocalizedstring_key",
    title: "NSLocalizedString Key",
    message: "Static strings should be used as key/comment in NSLocalizedString in order for genstrings to work",
};

const Bundle: Check = Check {
    name: "nslocalizedstringRequireBundle",
    identifier: "nslocalizedstring_require_bundle",
    title: "NSLocalizedString Require Bundle",
    message: "Calls to NSLocalizedString should specify the bundle which contains the strings file",
};

impl Check {
    fn positions(&self, input: &str, expected: &[(usize, usize)]) {
        let files = Files::new(&[("Input.swift", input)], None);
        let rule = format!("lint/{}", self.name);
        let output = expected
            .iter()
            .map(|(line, column)| {
                format!(
                    "Input.swift:{line}:{column}: warning: {} Violation: {} ({})\n",
                    self.title, self.message, self.identifier
                )
            })
            .collect::<String>();
        assert_eq!(
            selected(&files, &["check", "--rule", &rule, "--", "Input.swift"]),
            (0, output, String::new()),
            "{} {input:?}",
            self.name
        );
        for _ in 0..2 {
            assert_eq!(
                selected(&files, &["fix", "--rule", &rule, "Input.swift"]),
                (0, String::new(), String::new()),
                "{} {input:?}",
                self.name
            );
        }
        assert_eq!(files.contents("Input.swift"), input);
        assert_eq!(
            files.calls(),
            ["read Input.swift", "read Input.swift", "read Input.swift"]
        );
    }
}

#[test]
fn aCallMustUseARecognizedUnqualifiedFunctionName() {
    Random.positions(
        "arc4random(); arc4random_uniform(5); drand48(); srand48(5); rand()\n",
        &[(1, 1), (1, 15), (1, 38)],
    );
    Graphics.positions(
        "UIGraphicsBeginImageContext(size); UIGraphicsEndImageContext(); UIGraphicsGetImageFromCurrentImageContext(); UIGraphicsBeginImageContextWithOptions(size, true, 1)\n",
        &[(1,1),(1,36),(1,65),(1,110)],
    );
    for (check, name) in [
        (&Random, "arc4random"),
        (&Random, "arc4random_uniform"),
        (&Random, "drand48"),
        (&Graphics, "UIGraphicsBeginImageContext"),
        (&Graphics, "UIGraphicsBeginImageContextWithOptions"),
        (&Graphics, "UIGraphicsEndImageContext"),
        (&Graphics, "UIGraphicsGetImageFromCurrentImageContext"),
        (&Failure, "XCTFail"),
        (&Fatal, "fatalError"),
        (&Bundle, "NSLocalizedString"),
    ] {
        check.positions(
            &format!("{name}()\nobject.{name}()\n{name}/*c*/ ()\n.{name}()\n{name} {{}}\n"),
            &[(1, 1), (3, 1), (5, 1)],
        );
        for spelling in [
            format!("_{name}"),
            format!("{name}_"),
            format!("`{name}`"),
            format!("π{name}"),
            format!("{name}2"),
        ] {
            check.positions(
                &format!("{spelling}()\n{name}()\n{spelling}()\n"),
                &[(2, 1)],
            );
        }
    }
}

#[test]
fn aReferenceOnlyReportsWhenCalledWithArgumentsOrATrailingClosure() {
    Random.positions(
        "arc4random(_:); arc4random(_:)(false); arc4random()()\n",
        &[(1, 17), (1, 40)],
    );
    for call in [
        "arc4random(_:)",
        "arc4random(x:y:)",
        "arc4random(x: /* title */ y:)",
    ] {
        Random.positions(
            &format!("let reference = {call}\n{call}()\n{call} {{ value in value }}\n{call}\n()\n"),
            &[(2, 1), (3, 1)],
        );
    }
    Assertion.positions(
        "assert(_:)(false)\nassert(_:)(true)\nassert(false)()\n",
        &[(1, 1), (3, 1)],
    );
    Fatal.positions(
        "fatalError(_:)(\"message\")\nfatalError(_:)()\nfatalError(_:)\n",
        &[(2, 1)],
    );
    Failure.positions(
        "XCTFail(_:) { report() }\nXCTFail(_:) (\"note\")\nXCTFail(_:) (\"\")\n",
        &[(1, 1), (3, 1)],
    );
}

#[test]
fn nestedCallsAndInterpolationKeepTheirOwnSourceOrder() {
    Random.positions(
        "func arc4random(_ value: Int = arc4random()) { _ = arc4random() }\n",
        &[(1, 32), (1, 52)],
    );
    Random.positions(
        "let result = f(a: arc4random(), b: [arc4random(), drand48()])\n",
        &[(1, 19), (1, 37), (1, 51)],
    );
    Random.positions(
        "let _ = \"value \\(arc4random())\"; _ = #/arc4random()/#\n",
        &[(1, 18)],
    );
    let calls = "XCTFail(XCTFail()); fatalError(fatalError()); assert(false, assert(false))\n";
    Failure.positions(calls, &[(1, 9)]);
    Fatal.positions(calls, &[(1, 32)]);
    Assertion.positions(calls, &[(1, 47), (1, 61)]);
    let nested =
        "let result = NSLocalizedString(NSLocalizedString(inner, comment: a), comment: ns)\n";
    Key.positions(nested, &[(1, 32), (1, 50), (1, 66), (1, 79)]);
    Bundle.positions(nested, &[(1, 14), (1, 32)]);
    let reverse =
        "let result = NSLocalizedString(comment: ns, NSLocalizedString(inner, comment: a))\n";
    Key.positions(reverse, &[(1, 41), (1, 45), (1, 63), (1, 79)]);
    Bundle.positions(reverse, &[(1, 14), (1, 45)]);
    let raw = "let x = #\"/\\#(NSLocalizedString(key, comment: note))\"#\n";
    Key.positions(raw, &[(1, 33), (1, 47)]);
    Bundle.positions(raw, &[(1, 15)]);
}

#[test]
fn aConditionBodyIsNotAnArgumentOfItsLastName() {
    Random.positions(
        "func g() { if arc4random { arc4random() }; if arc4random() { drand48() } }\n",
        &[(1, 28), (1, 47), (1, 62)],
    );
    for (prefix, column) in [
        ("if", 4),
        ("while", 7),
        ("switch", 8),
        ("for x in", 10),
        ("if let x =", 12),
    ] {
        Random.positions(&format!("{prefix} arc4random {{ go() }}\n"), &[]);
        Random.positions(
            &format!("{prefix} arc4random {{ return true }} {{ go() }}\n"),
            &[(1, column)],
        );
        Random.positions(
            &format!("{prefix} arc4random() {{ go() }}\n"),
            &[(1, column)],
        );
    }
}

#[test]
fn declarationsAndCapturesOnlyExposeTheirValueExpressions() {
    Random.positions(
        "let v = [arc4random(), Foo.arc4random(), arc4random]\n",
        &[(1, 10)],
    );
    Random.positions(
        "func arc4random() { arc4random() }; let x = arc4random\n",
        &[(1, 21)],
    );
    Random.positions(
        "class Test { var seed = arc4random(); func arc4random(x: Int = arc4random()) {} }\n",
        &[(1, 25), (1, 64)],
    );
    Random.positions(
        "enum X { case arc4random(Int), other(Int) }; arc4random()\n",
        &[(1, 46)],
    );
    Random.positions(
        "#sourceLocation(file: \"Other.swift\", line: 101)\narc4random()\n#sourceLocation()\n",
        &[(2, 1)],
    );
    Random.positions(
        "let v = { [seed = arc4random()] in drand48() }\n",
        &[(1, 19), (1, 36)],
    );
    Random.positions(
        "let x = arc4random\n()\nlet y = arc4random /*c*/ ()\n",
        &[(3, 9)],
    );
    Random.positions(
        "let r = #/arc4random()/#; let s = /drand48()/; arc4random()\n",
        &[(1, 48)],
    );
    Random.positions("if #available(iOS 17, *) { arc4random() }\n", &[(1, 28)]);
}

#[test]
fn aDeclarationAttributeCanGiveTheSameNameADifferentRoleOnAType() {
    Random.positions(
        "@available(arc4random()) func f() { arc4random() }\n",
        &[(1, 37)],
    );
    Random.positions(
        "func f(x: @available(arc4random()) T) { arc4random() }\n",
        &[(1, 22), (1, 41)],
    );
    Random.positions(
        "func f() -> @A(1) @available(arc4random()) T { arc4random() }\n",
        &[(1, 30), (1, 48)],
    );
    Random.positions(
        "func f() { let x = y as? @A @available(arc4random()) T }\n",
        &[(1, 40)],
    );
    Random.positions(
        "@_unavailableFromAsync(arc4random()) func f() { drand48() }\n",
        &[(1, 24), (1, 49)],
    );
    Random.positions(
        "@attached(arc4random(drand48())) macro m() = #externalMacro(module: \"M\", type: \"T\")\n",
        &[(1, 22)],
    );
    Random.positions(
        "@freestanding(arc4random()) func f() { arc4random() }\n",
        &[(1, 40)],
    );
    Random.positions(
        "func f(x: @attached(arc4random()) T) { arc4random() }\n",
        &[(1, 21), (1, 40)],
    );
    Random.positions(
        "@Foo.available(arc4random()) struct Example {}\n",
        &[(1, 16)],
    );
}

#[test]
fn aCaseOrDirectiveCanIdentifyTheBodyAfterACallCandidate() {
    Random.positions(
        "func f() { switch test { case .a where arc4random { true }: break; default: break } }\n",
        &[(1, 40)],
    );
    Random.positions(
        "func f() { switch arc4random { case .a: break } + 1 }\n",
        &[],
    );
    Random.positions(
        "func f() { if arc4random { true } && valid { drand48() } }\n",
        &[(1, 15), (1, 46)],
    );
    Random.positions(
        "func f() { if arc4random { \n#if DEBUG\non()\n#endif\n} { drand48() } }\n",
        &[(5, 5)],
    );
    Random.positions(
        "func f() { _ = arc4random { \n#if DEBUG\non()\n#endif\n} }\n",
        &[(1, 16)],
    );
    Random.positions(
        "func f() { if let result = arc4random { value } { drand48() } }\n",
        &[(1, 28), (1, 51)],
    );
}

#[test]
fn skippedUnicodeSeparatorsLeaveEachCallAtItsOriginalByteOffset() {
    for (gap, column) in [
        ("\u{a0}", 11),
        ("\u{2003}", 12),
        ("\u{a0}\u{a0}", 13),
        ("\u{202f}", 12),
        ("\u{a0}", 11),
    ] {
        Random.positions(&format!("let a = {gap}arc4random()\n"), &[(1, column)]);
        Random.positions(&format!("arc4random{gap}()\n"), &[(1, 1)]);
        Random.positions(&format!("arc4random{gap}\r\n()\n"), &[]);
        Failure.positions(&format!("func {gap}XCTFail{gap}() {{}}\n"), &[]);
        Fatal.positions(&format!("fatalError({gap}\"\"{gap})\n"), &[(1, 1)]);
        Fatal.positions(&format!("fatalError({gap}\"reason\"{gap})\n"), &[]);
        Assertion.positions(&format!("assert{gap}(false)\n"), &[(1, 1)]);
        Assertion.positions(&format!("assert{gap}(true)\n"), &[]);
    }
    Random.positions("let a = \u{feff}arc4random()\n", &[(1, 12)]);
    Random.positions("arc4random\u{feff}()\n", &[]);
    Assertion.positions("assert\u{feff}(false)\n", &[]);
    Random.positions("x\u{200b}arc4random()\n", &[]);
    Random.positions("arc4random\u{200b}()\n", &[]);
    Random.positions("arc4random\u{a0}()\n", &[(1, 1)]);
}

#[test]
fn combiningMarksStayWithTheNameUntilASeparatorStartsANewCall() {
    for (mark, start, key, comment) in [
        ('\u{300}', 4, 22, 36),
        ('\u{36f}', 4, 22, 36),
        ('\u{1dc0}', 5, 23, 37),
        ('\u{1dff}', 5, 23, 37),
        ('\u{20d0}', 5, 23, 37),
        ('\u{20ff}', 5, 23, 37),
        ('\u{fe20}', 5, 23, 37),
        ('\u{fe2f}', 5, 23, 37),
    ] {
        for (check, name, arguments) in [
            (&Random, "arc4random", "()"),
            (&Graphics, "UIGraphicsEndImageContext", "()"),
            (&Failure, "XCTFail", "(\"\")"),
            (&Fatal, "fatalError", "()"),
            (&Assertion, "assert", "(false)"),
            (&Bundle, "NSLocalizedString", "(key, comment: value)"),
        ] {
            let input = format!(
                "{mark}{name}{arguments}\n{mark} {name}{arguments}\n{name}{mark}{arguments}\n{name}{arguments}\n"
            );
            check.positions(&input, &[(2, start), (4, 1)]);
            if name == "NSLocalizedString" {
                Key.positions(&input, &[(2, key), (2, comment), (4, 19), (4, 33)]);
            }
        }
    }
}

#[test]
fn aMultilineReferenceTestsTheGapAfterItsFinalParenthesis() {
    Random.positions("arc4random(\n_:\n)()\n", &[(1, 1)]);
    Random.positions("arc4random(\n_:\n)\n()\n", &[]);
    Random.positions("arc4random(x:\ny:) ()\n", &[(1, 1)]);
    Random.positions("arc4random(\n_:\n) { 3 }\n", &[(1, 1)]);
}

#[test]
fn aClosureInAConditionNeedsAContinuationBeforeTheBody() {
    for suffix in [
        ", flag", "\n, flag", ".x", " as Bool", " is Bool", "(value)", "[0]", "\n", " && flag",
    ] {
        Random.positions(
            &format!("if arc4random {{ true }}{suffix} {{ run() }}\n"),
            &[(1, 4)],
        );
    }
    for suffix in ["+ (a)", "(foo)", ".isEmpty", "&& flag { run() }"] {
        Random.positions(&format!("if arc4random {{ true }}\n{suffix}\n"), &[]);
    }
    Random.positions(
        "for x in arc4random { true } where x { run() }\n",
        &[(1, 10)],
    );
    Random.positions("if arc4random { true } else { drand48() }\n", &[(1, 31)]);
    Random.positions(
        "func f() { switch x { case .a: arc4random { x }; default: break } }\n",
        &[(1, 32)],
    );
}

#[test]
fn aKeyPathRootIsATypeButItsSubscriptAndStringInterpolationCanContainCalls() {
    for (gap, line) in [("", 2), (" ", 2), ("\n", 3), ("/*gap*/", 2), ("\u{a0}", 2)] {
        for (check, expression) in [
            (&Random, "arc4random()"),
            (&Graphics, "UIGraphicsEndImageContext()"),
            (&Assertion, "assert(false)"),
            (&Fatal, "fatalError()"),
            (&Failure, "XCTFail()"),
            (&Bundle, "NSLocalizedString(key, comment: n)"),
        ] {
            let input = format!("let path = \\{gap}{expression}\n{expression}\n");
            check.positions(&input, &[(line, 1)]);
            if expression.starts_with("NSLocalizedString") {
                Key.positions(&input, &[(line, 19), (line, 33)]);
            }
        }
    }
    Random.positions("let key = \\Root[arc4random()]\n", &[(1, 17)]);
    Random.positions("let text = \"\\(arc4random())\"\n", &[(1, 15)]);
    Random.positions("let path = \\Root.arc4random()\narc4random()\n", &[(2, 1)]);
}

#[test]
fn declarationNamesAndMacroNamesDoNotCallTheFunction() {
    for declaration in [
        "@arc4random() struct T {}",
        "#arc4random()",
        "typealias Fn = arc4random()",
        "protocol P { associatedtype T = arc4random() }",
        "func f() -> arc4random { bar }",
        "enum arc4random { case a }",
        "enum arc4random { func f() {} }",
        "extension arc4random { init() {} }",
        "extension arc4random { }",
        "actor arc4random { func task() {} }",
    ] {
        Random.positions(&format!("{declaration}\ndrand48()\n"), &[(2, 1)]);
    }
    Random.positions("struct arc4random { let x = drand48() }\n", &[(1, 29)]);
    Random.positions("class arc4random { func f() { drand48() } }\n", &[(1, 31)]);
    Random.positions(
        "func arc4random(_ x: Int = drand48()) { arc4random(0) }\n",
        &[(1, 28), (1, 41)],
    );
    Random.positions("struct V { var x: arc4random { drand48() } }\n", &[(1, 32)]);
}

#[test]
fn casePatternsTypeChecksAndExpressionPrefixesUseThePreviousToken() {
    for prefix in ["let", "var"] {
        Random.positions(
            &format!("if case {prefix} arc4random(_) = v {{ drand48() }}\n"),
            &[(1, 13), (1, 33)],
        );
    }
    Random.positions(
        "if case arc4random(let n) = v { drand48() }\n",
        &[(1, 9), (1, 33)],
    );
    Random.positions("if let arc4random { drand48() }\n", &[(1, 21)]);
    Random.positions(
        "if let drand48 = arc4random() { drand48() }\n",
        &[(1, 18), (1, 33)],
    );
    for op in ["as", "as?", "as!", "is"] {
        Random.positions(&format!("let value = thing {op} arc4random()\n"), &[]);
    }
    Random.positions("let value = thing as!arc4random()\n", &[]);
    Random.positions("let value = try! arc4random()\n", &[(1, 18)]);
    Random.positions("let value = !arc4random()\n", &[(1, 14)]);
    Random.positions("let v = ! arc4random()\n", &[]);
    Random.positions("x! arc4random()\n", &[(1, 4)]);
    Random.positions(
        "func f() { label: if arc4random() { break label } }\n",
        &[(1, 22)],
    );
    Random.positions(
        "func f() { switch n { case .a: arc4random(); default: drand48() } }\n",
        &[(1, 32), (1, 55)],
    );
}

#[test]
fn genericAttributesExposeCallsButAvailabilityListsDoNot() {
    Random.positions(
        "struct V { @Wrapper<T<X>>(arg: arc4random()) var seed: Int }\n",
        &[(1, 32)],
    );
    Random.positions("func f(@A.B<T>(arc4random()) seed: Int) {}\n", &[(1, 16)]);
    Random.positions(
        "struct T { @A.B<C<D>.F>(arc4random()) var seed: Int }\n",
        &[(1, 25)],
    );
    Random.positions("func f(x: @A(arc4random()) T) {}\n", &[(1, 14)]);
    Random.positions(
        "func f() { if #available(arc4random()) { drand48() } }\n",
        &[(1, 42)],
    );
    Random.positions(
        "func f() { if #unavailable(arc4random()) { drand48() } }\n",
        &[(1, 44)],
    );
}

#[test]
fn recoverySuppressesCallsOnlyInsideTheSkippedExpression() {
    Random.positions("return/arc4random()/; drand48()\n", &[(1, 23)]);
    Random.positions("func f() { if/arc4random()/ { drand48() } }\n", &[(1, 31)]);
    Random.positions("let x = v as! T/ (arc4random()); drand48()\n", &[(1, 34)]);
}

#[test]
fn anExpressionCanContinueAcrossLinesWithoutHidingAnInvocation() {
    for newline in ["\n", "\r", "\r\n"] {
        for (check, call, offset) in [
            (&Random, "drand48()", 3),
            (&Graphics, "UIGraphicsEndImageContext()", 3),
            (&Failure, "XCTFail()", 3),
            (&Fatal, "fatalError()", 3),
            (&Assertion, "assert(false)", 3),
            (&Key, "NSLocalizedString(key)", 21),
            (&Bundle, "NSLocalizedString(key)", 3),
        ] {
            let input = format!("let x = test{newline}? {call}{newline}: {call}{newline}");
            check.positions(&input, &[(2, offset), (3, offset)]);
        }
    }
    Random.positions(
        "let x = y ? 1\n : g(drand48(), h: [drand48()])\n",
        &[(2, 6), (2, 21)],
    );
    Random.positions(
        "let x = a ? b ? 1\n: drand48()\n: drand48()\n",
        &[(2, 3), (3, 3)],
    );
    Random.positions("var x\n: drand48 { 1 }\ndrand48()\n", &[(3, 1)]);
}

#[test]
fn anInitializerContinuesAcrossOperatorsButStopsAtTheNextMember() {
    for declaration in ["struct", "class", "enum", "actor"] {
        for (continuation, line, column) in [
            (".bar(drand48())", 3, 6),
            ("?? drand48()", 3, 4),
            ("+ drand48()", 3, 3),
            ("&& drand48()", 3, 4),
            ("? 1\n: drand48()", 4, 3),
        ] {
            let input = format!(
                "{declaration} S {{\nstatic let x = Foo()\n{continuation}\nstatic var y: drand48 {{ 1 }}\n}}\n"
            );
            Random.positions(&input, &[(line, column)]);
        }
    }
}

#[test]
fn eachSwitchPatternKeepsItsCallsAndTheFirstBodyStatement() {
    for word in ["let", "var"] {
        Failure.positions(
            &format!("switch value {{\ncase {word} .a(x), {word} .b(x): XCTFail()\n}}\n"),
            &[(2, 28)],
        );
        Failure.positions(
            &format!("switch value {{\ncase {word} .a(x),\n{word} .b(x):\nXCTFail()\n}}\n"),
            &[(4, 1)],
        );
        Random.positions(
            &format!(
                "switch value {{\ncase {word} arc4random(x), {word} arc4random(y):\ndrand48()\n}}\n"
            ),
            &[(2, 10), (2, 29), (3, 1)],
        );
    }
    for head in [".a\n where y", ".a where y\n && z", ".a\n , .b", ".a\n "] {
        Random.positions(
            &format!("switch x {{\ncase {head}:\n drand48()\n drand48()\n}}\n"),
            &[(4, 2), (5, 2)],
        );
    }
    Random.positions(
        "switch x {\ncase .a\nwhere a\n? drand48()\n: drand48(): drand48()\n}\n",
        &[(4, 3), (5, 3), (5, 14)],
    );
    Random.positions("if let a = x, let drand48 { arc4random() }\n", &[(1, 29)]);
}

#[test]
fn aReturnTypeCanFollowEffectsOrAnOpaqueTypeModifier() {
    for effects in [
        "",
        "async",
        "throws",
        "rethrows",
        "async throws",
        "throws(E)",
    ] {
        for modifier in ["", "any ", "some ", "any\n", "some\n", "sending "] {
            let input = format!("func f() {effects} -> {modifier}arc4random {{\n drand48()\n}}\n");
            let line = if modifier.ends_with('\n') { 3 } else { 2 };
            Random.positions(&input, &[(line, 2)]);
        }
    }
    Random.positions(
        "func f() { func g() async -> arc4random { drand48() } }\n",
        &[(1, 43)],
    );
    Fatal.positions(
        "func f() throws -> fatalError { fatalError(\"reason\") }\n",
        &[],
    );
    Failure.positions("func f() rethrows -> XCTFail { XCTFail() }\n", &[(1, 32)]);
}

#[test]
fn aSpacedClosingAngleEndsATypeBeforeTheNextStatement() {
    for prefix in ["let x:", "var y:", "typealias A ="] {
        for name in [
            "Box<Int >",
            "Box<Box<Int >>",
            "Box<~T >",
            "Box<Int>",
            "[String]",
        ] {
            Random.positions(
                &format!("func f() {{\n{prefix} {name}\narc4random()\n}}\n"),
                &[(3, 1)],
            );
        }
    }
    Random.positions(
        "struct S {\nlet x: Box<Int >\nvar y: drand48 { arc4random() }\n}\n",
        &[(3, 18)],
    );
}

#[test]
fn aTypeAttributeCannotEndTheResultOrConsumeTheFollowingStatement() {
    for prefix in [
        "func f() ->",
        "func f<T>\n()\nasync\nthrows\n->",
        "var x:",
        "func f() throws ->",
    ] {
        let body = format!("{prefix} @A(drand48())\narc4random {{ drand48() }}\narc4random()\n");
        let expected: &[(usize, usize)] = match prefix {
            "func f() ->" => &[(1, 16), (2, 14), (3, 1)],
            "func f<T>\n()\nasync\nthrows\n->" => &[(5, 7), (6, 14), (7, 1)],
            "var x:" => &[(1, 11), (2, 14), (3, 1)],
            _ => &[(1, 23), (2, 14), (3, 1)],
        };
        Random.positions(&body, expected);
    }
    Random.positions(
        "func f() async -> @A\ndrand48 { arc4random() }\n",
        &[(2, 11)],
    );
    Random.positions("func f() -> A & drand48 { arc4random() }\n", &[(1, 27)]);
    Random.positions("var v: @A\nsome\ndrand48 { arc4random() }\n", &[(3, 11)]);
    Random.positions("var v: @A\ndrand48\ndrand48()\n", &[(3, 1)]);
    Random.positions(
        "func f()\nasync\nthrows\n-> A & drand48 { arc4random() }\n",
        &[(4, 18)],
    );
}

#[test]
fn aFunctionTypeInACastEndsBeforeTheNextOperand() {
    for (source, expected) in [
        ("x is () -> Void && drand48()", 20),
        ("if x is () -> Void, drand48() { foo() }", 21),
        ("foo(a is () -> Int, drand48())", 21),
        ("switch x {case let f as () -> Void: drand48() }", 37),
        ("let f = { () -> Int in drand48() }", 24),
        ("let a = x as? () -> any P ?? drand48()", 30),
    ] {
        Random.positions(source, &[(1, expected)]);
    }
    Random.positions("x is () -> drand48 { foo() }\n", &[]);
    Random.positions(
        "let x = a as? () -> @A\n drand48 { drand48() }\n",
        &[(2, 12)],
    );
}

#[test]
fn aKeywordLabelLeavesTheArgumentAndItsNeighboursInValuePosition() {
    for label in [
        "subscript",
        "init",
        "func",
        "let",
        "var",
        "typealias",
        "associatedtype",
        "is",
        "case",
    ] {
        for (open, close) in [("f(", ")"), ("items[", "]")] {
            let input =
                format!("{open}drand48(), {label}:\narc4random(), other:\ndrand48(){close}\n");
            let first = if open == "items[" { 7 } else { 3 };
            Random.positions(&input, &[(1, first), (2, 1), (3, 1)]);
        }
        let interpolation =
            format!("\"\"\"\n\\(drand48(), {label}:\narc4random(), other:\ndrand48())\n\"\"\"\n");
        Random.positions(&interpolation, &[(2, 3), (3, 1), (4, 1)]);
    }
}

#[test]
fn genericCommasKeepTheRestOfTheInitializerInValuePosition() {
    Random.positions("struct S { let x = Foo<A, B>(drand48()) }", &[(1, 30)]);
    Random.positions("func f(b: Int = Foo<A, B>(drand48())) {}", &[(1, 27)]);
    Random.positions("func f(b: Int = Foo<A, B>() ?? drand48()) {}", &[(1, 32)]);
    Random.positions(
        "struct S { let x = a as? Foo<A, B> ?? drand48() }",
        &[(1, 39)],
    );
    Random.positions("struct S { let p = \\Foo<A, B>.c[drand48()] }", &[(1, 33)]);
    Random.positions("struct S { let x = a < b, c: drand48 { foo } }", &[]);
    Random.positions("struct S { let x = a < b, y: some\ndrand48 { 1 } }", &[]);
    Random.positions("enum E { static let x = Foo<A, B>(drand48()) }", &[(1, 35)]);
    Random.positions("struct S { let x = Foo<A, B, C>(drand48()) }", &[(1, 33)]);
    Random.positions(
        "struct S { let x = a as? Foo<~A, B> ?? drand48() }",
        &[(1, 40)],
    );
    Random.positions(
        "struct S { let x = test ? Foo<A, B>() : drand48() }",
        &[(1, 41)],
    );
    Random.positions(
        "struct S { let x = test ? Foo<A, B>().v\n: drand48() }",
        &[(2, 3)],
    );
    let lookup = "struct S { lazy var x = Foo<String, Int>(NSLocalizedString(k, comment: \"\")) { fatalError() } }";
    Key.positions(lookup, &[(1, 60)]);
    Bundle.positions(lookup, &[(1, 42)]);
    Fatal.positions(lookup, &[(1, 79)]);
}

#[test]
fn memberMacrosTakeValuesAndTheirNamesRemainDeclarations() {
    for kind in ["struct", "class", "actor", "enum"] {
        for wrapper in ["", "#if DEBUG\n"] {
            let (line, end) = if wrapper.is_empty() {
                (2, "")
            } else {
                (3, "#endif\n")
            };
            for (name, column) in [
                ("#foo", 6),
                ("#foo<T>", 9),
                ("#foo<A,B>", 11),
                ("#drand48", 10),
            ] {
                Random.positions(
                    &format!("{kind} S {{\n{wrapper}{name}(drand48())\n{end}}}\n"),
                    &[(line, column)],
                );
            }
        }
    }
    Random.positions("struct S { #foo<Int>\n(drand48()) }", &[]);
    Random.positions("enum S { case drand48(Int) }\ndrand48()", &[(2, 1)]);
    Random.positions("class C {\nlet x = 1\n#foo(drand48())\n}", &[(3, 6)]);
}

#[test]
fn aTrailingClosureCanContinueAnInitializerOnTheNextLine() {
    Random.positions("let x = a\n? foo()\n{ y }\n: drand48()", &[(4, 3)]);
    Random.positions(
        "struct S {\nlet a = foo()\n{ y }\n.b(drand48())\n}",
        &[(4, 4)],
    );
    Random.positions("struct S {\nlet a = foo()\n{ y } + drand48()\n}", &[(3, 9)]);
    Random.positions("let f: (Int)\ndrand48()", &[(2, 1)]);
}

#[test]
fn multilineFunctionTypesKeepEffectsInsideTheirResult() {
    Random.positions("func f() -> (Int)\n-> drand48 { 1 }", &[]);
    Random.positions("func f() -> (Int)\n-> any drand48 { 1 }", &[]);
    for prefix in ["func make() -> ()", "var f: ()", "func make() -> (Int)"] {
        for effects in ["async throws", "throws", "async", "throws(E)"] {
            let input = format!("{prefix}\n{effects} -> A & drand48 {{\n {{ fatalError() }}\n}}");
            Random.positions(&input, &[]);
            Fatal.positions(&input, &[(3, 4)]);
        }
    }
    Random.positions(
        "var f: ()\nasync -> @A(arc4random()) drand48 { { drand48() } }",
        &[(2, 13), (2, 39)],
    );
    Random.positions("let f: (Int)\ndrand48()\n", &[(2, 1)]);
    let property =
        "struct S { var f: ()\nasync -> @available(arc4random()) drand48 { { fatalError() } } }";
    Random.positions(property, &[(2, 21)]);
    Fatal.positions(property, &[(2, 47)]);
}

#[test]
fn aSameTypeConstraintCannotCallItsLastType() {
    for head in [
        "struct S<T>",
        "enum S<T>",
        "class S<T>",
        "actor S<T>",
        "protocol P",
        "extension S",
    ] {
        for requirement in [
            "T == drand48",
            "T == any drand48",
            "T == A & drand48",
            "T ==\ndrand48",
        ] {
            let input = format!("{head} where {requirement} {{\nfunc f() {{ drand48() }}\n}}\n");
            let line = if requirement.contains('\n') { 3 } else { 2 };
            Random.positions(&input, &[(line, 12)]);
        }
    }
    Random.positions("func f<T>() where T == drand48 { drand48() }", &[(1, 34)]);
    Random.positions(
        "struct S<T> where T == @A(drand48 { 1 }) drand48 { func f() { drand48() } }",
        &[(1, 27), (1, 63)],
    );
}

#[test]
fn attributedObserversAndOrdinaryClosuresDisagreeAboutThePrecedingName() {
    Random.positions(
        "var a: () -> Double = drand48 { didSet { drand48() } }",
        &[(1, 42)],
    );
    Random.positions(
        "var a: () -> Double = drand48 { @A(1) willSet { drand48() } }",
        &[(1, 49)],
    );
    Random.positions(
        "var a: () -> Double = drand48 { @A @B(1) didSet { drand48() } }",
        &[(1, 51)],
    );
    Random.positions(
        "let f = drand48 { @A(x: f()) in drand48() }",
        &[(1, 9), (1, 33)],
    );
    Random.positions("let a = drand48 { get { drand48() } }", &[(1, 9), (1, 25)]);
    Random.positions(
        "let a = drand48 { mutating didSet { drand48() } }",
        &[(1, 9), (1, 37)],
    );
    Random.positions(
        "_ = drand48 { @A(1) @B(k: x(y)) willSet { drand48() } }",
        &[(1, 43)],
    );
    Random.positions(
        "_ = drand48 { @A(foo(drand48())) didSet { drand48() } }",
        &[(1, 22), (1, 43)],
    );
    Fatal.positions(
        "struct S { var x: () -> Never = fatalError { willSet { run() } } }",
        &[],
    );
}

#[test]
fn aLineBreakInsideTypeArgumentsCannotEndAnInitializerOrSwitchHeader() {
    Random.positions(
        "struct S {\n  let x = Foo<\n    A,\n    B\n  >(drand48())\n}",
        &[(5, 5)],
    );
    Random.positions("let x = a < b\ndrand48()", &[(2, 1)]);
    Random.positions(
        "enum E { static let p = Foo<\nA,\nB\n>(drand48()) }",
        &[(4, 3)],
    );
    Random.positions("struct S { let x = a < b\nvar y: drand48 { 1 } }", &[]);
    Random.positions("func f(x: Int = Foo<\nA,\nB\n>(drand48())) {}", &[(4, 3)]);
    Random.positions(
        "struct S { let x = A<@Sendable\n() -> T>(drand48()) }",
        &[(2, 10)],
    );
    Random.positions("struct S { let x = A<any\nB>(drand48()) }", &[(2, 4)]);
    Random.positions(
        "struct S { let x = A<(Int)\nthrows -> B>(drand48()) }",
        &[(2, 14)],
    );
    Random.positions(
        "struct S { let x = a as? Foo<\nA,\nB\n> ?? drand48() }",
        &[(4, 6)],
    );
    Random.positions(
        "struct S { let x = Foo<A<\nB,\nC\n>,D>(drand48()) }",
        &[(4, 6)],
    );
    Random.positions(
        "struct S { let x = a < Foo<\nA, B\n>(drand48()) }",
        &[(3, 3)],
    );
    Random.positions("let x = a < b\nlet y = z > drand48()", &[(2, 13)]);
    Random.positions(
        "switch x {\ncase A<any\nB>(1):\nf(drand48())\ndefault: break\n}",
        &[(4, 3)],
    );
    Random.positions(
        "switch A<@Sendable\n() -> T>.b(drand48()) {\ndefault: drand48()\n}",
        &[(2, 12), (3, 10)],
    );
    Fatal.positions(
        "struct S { static let shared = Cache<\nString,\nInt\n>(value: fatalError()) }",
        &[(4, 10)],
    );
    let lookup = "struct S { let x = Foo<\nA,\nB\n>(NSLocalizedString(key, comment: \"\")) }";
    Key.positions(lookup, &[(4, 21)]);
    Bundle.positions(lookup, &[(4, 3)]);
}

#[test]
fn aSuppressedConstraintKeepsTheFollowingValueInItsInitializer() {
    Random.positions(
        "struct S { let p = \\Box<~Copyable, Int>.items[drand48()] }",
        &[(1, 47)],
    );
    Random.positions("let x = a <~ b\ndrand48()", &[(2, 1)]);
    Random.positions(
        "func f(p: AnyKeyPath = \\Box<~Copyable, Int>.items[drand48()]) {}",
        &[(1, 51)],
    );
    Random.positions("struct S { let x = a <~ b, y: drand48 { 1 } }", &[]);
    Random.positions(
        "struct S { let ok = a is Box<~Copyable, Int> && drand48() > 0 }",
        &[(1, 49)],
    );
    Random.positions(
        "func f(ok: Bool = a is Box<~Copyable, Int> && drand48() > 0) {}",
        &[(1, 47)],
    );
    Random.positions(
        "struct S { let p = \\Box<~Copyable,\nInt\n>.items[drand48()] }",
        &[(3, 9)],
    );
    Random.positions(
        "struct S { let ok = a is @A(drand48())\nBox<~Copyable,\nInt> && drand48() > 0 }",
        &[(1, 29), (3, 9)],
    );
}

#[test]
fn aCastTypeCanWrapBeforeItsNameAndEndBeforeTheNextCall() {
    Random.positions("let a = x is any\ndrand48 { drand48() }", &[(2, 11)]);
    Random.positions("let x = a is S && drand48()", &[(1, 19)]);
    Random.positions(
        "struct S { let a = x as @A(x is T)\nU ?? drand48() }",
        &[(2, 6)],
    );
    Random.positions(
        "let a = x is @A(y is T && drand48())\nT && drand48()",
        &[(1, 27), (2, 6)],
    );
    Random.positions("let a = x as any\ndrand48 { drand48() }", &[(2, 11)]);
    Random.positions("if x.is(drand48()) { drand48() }", &[(1, 9), (1, 22)]);
    for op in ["is", "as"] {
        Random.positions(
            &format!("let a = x {op} @A(drand48())\ndrand48 {{ drand48() }}"),
            &[(1, 17), (2, 11)],
        );
        Random.positions(
            &format!("let a = x {op} A &\ndrand48 {{ drand48() }}"),
            &[(2, 11)],
        );
        Random.positions(&format!("let a = x {op} Int\ndrand48()"), &[(2, 1)]);
    }
    Random.positions(
        "struct S { var x = a as @A(drand48())\nT ?? drand48() }",
        &[(1, 28), (2, 6)],
    );
    Random.positions(
        "struct S { let x = a as?\n@A(drand48())\nFoo<~Copyable, B>\n?? drand48() }",
        &[(2, 4), (4, 4)],
    );
}

#[test]
fn declarationsAfterCaseLabelsClosureSignaturesAndReturnsOwnTheirInheritedTypes() {
    for (head, tail) in [
        ("switch x { case .a: ", " }"),
        ("switch x { default: ", " }"),
        ("f { x in ", " }"),
        ("func f() { return\n", " }"),
        ("switch x { case .a: ", " }"),
    ] {
        let line = if head.ends_with('\n') { 3 } else { 2 };
        for kind in ["struct", "class", "actor", "enum", "protocol"] {
            for prefix in ["", "@A ", "@A(1) @B "] {
                for inherited in ["drand48", "A, drand48"] {
                    let input =
                        format!("{head}{prefix}{kind} S: {inherited} {{}}\ndrand48(){tail}");
                    Random.positions(&input, &[(line, 1)]);
                }
            }
        }
    }
    Random.positions(
        "switch x { case .a: struct S: drand48 { func f() { drand48() } } }",
        &[(1, 52)],
    );
    Random.positions("label: repeat { drand48() } while false", &[(1, 17)]);
    Random.positions(
        "struct S<T> where T == @A(k: drand48()) drand48 { func f() { drand48() } }",
        &[(1, 30), (1, 62)],
    );
    Random.positions(
        "struct S: @A(k: drand48()) drand48 { func f() { drand48() } }",
        &[(1, 17), (1, 49)],
    );
}

#[test]
fn anActorOrMacroRequiresADeclarationPositionBeforeItsName() {
    for prefix in [
        "@A ",
        "@A @B(x: f()) ",
        "@available(iOS 13, *) ",
        "@M.A<T> ",
        "open ",
        "nonisolated ",
        "indirect ",
        "private(set) ",
        "public final ",
        "",
    ] {
        Random.positions(
            &format!("{prefix}actor S<T> where T == drand48 {{\nfunc f() {{ drand48() }}\n}}"),
            &[(2, 12)],
        );
        Random.positions(
            &format!(
                "{prefix}macro drand48() = #externalMacro(module: \"F\", type: \"X\")\ndrand48()"
            ),
            &[(2, 1)],
        );
    }
    Random.positions(
        "@A(drand48()) @B(C()) actor S<T> where T == drand48 {\nfunc f() { drand48() }\n}",
        &[(1, 4), (2, 12)],
    );
    for word in ["actor", "macro"] {
        for left in [
            "let x: ",
            "let x = ",
            "let x = a ? b : ",
            "typealias T = ",
            "var x: ",
        ] {
            Random.positions(&format!("{left}{word}\ndrand48()"), &[(2, 1)]);
        }
    }
    for before in [
        "switch x { default: ",
        "switch x { case .a: ",
        "f { x in ",
        "func f() { return\n",
    ] {
        let line = if before.ends_with('\n') { 3 } else { 2 };
        Random.positions(
            &format!("{before}actor S<T> where T == drand48 {{\nfunc f() {{ drand48() }}\n}} }}"),
            &[(line, 12)],
        );
        Random.positions(
            &format!(
                "{before}macro drand48() = #externalMacro(module: \"F\", type: \"X\")\ndrand48() }}"
            ),
            &[(line, 1)],
        );
    }
}

#[test]
fn aNewAsyncCallAfterAnAnnotationDoesNotContinueItsEffects() {
    for name in ["Int", "()", "(Int)", "async", "await", "Box<A>", "Int"] {
        for head in ["let x: ", "typealias A = "] {
            Random.positions(&format!("{head}{name}\nasync(drand48())"), &[(2, 7)]);
            Random.positions(&format!("{head}{name}\ndrand48()"), &[(2, 1)]);
        }
    }
    Random.positions("func f() {\nlet x: Int\nasync(drand48())\n}", &[(3, 7)]);
    Random.positions("typealias A = (Int)\nasync (drand48())", &[(2, 8)]);
    Random.positions("let x = value is Int\nasync(drand48())", &[(2, 7)]);
}

#[test]
fn aMultilineConstraintDoesNotRequireAnExplicitResult() {
    for modifier in ["any", "@MainActor", "@A(1)", "some", "any"] {
        Random.positions(
            &format!("func f<T>() where T == {modifier}\ndrand48 {{ drand48() }}"),
            &[(2, 11)],
        );
        for initializer in ["init", "init?", "init!"] {
            Random.positions(&format!("struct S {{ {initializer}<T>(_ t:T) where T == {modifier}\ndrand48 {{ drand48() }} }}"), &[(2, 11)]);
        }
    }
    Random.positions(
        "func f<T>() where T == @A(drand48())\ndrand48 { drand48() }",
        &[(1, 27), (2, 11)],
    );
    Random.positions(
        "init<T>(_ x:T) where T == any\ndrand48 { drand48() }",
        &[(2, 11)],
    );
    Random.positions(
        "init?<T>(_ x:T) where T == @A\ndrand48 { drand48() }",
        &[(2, 11)],
    );
    Random.positions(
        "func f<each T>() -> repeat\ndrand48 { drand48() }",
        &[(2, 11)],
    );
    Random.positions(
        "func f<each T>() where repeat each T == repeat\ndrand48 { drand48() }",
        &[(2, 11)],
    );
}

#[test]
fn onlyAnUnescapedObserverAtTheStartSuppressesTheOuterCall() {
    Random.positions("drand48 { didSet() }", &[]);
    Random.positions("drand48 { `didSet`() }", &[(1, 1)]);
    Random.positions("drand48 { willSet }", &[]);
    Random.positions("drand48 { `willSet` }", &[(1, 1)]);
    Random.positions("drand48 { didSet in drand48() }", &[(1, 21)]);
    Random.positions("drand48 { value in didSet() }", &[(1, 1)]);
    Random.positions("drand48 { willSet = 1 }", &[]);
    Random.positions("drand48 { return willSet }", &[(1, 1)]);
    Random.positions("drand48 { didSet(value) }", &[]);
    Failure.positions("XCTFail { didSet() }", &[]);
    Fatal.positions("fatalError { willSet }", &[]);
    Bundle.positions("NSLocalizedString { didSet() }", &[]);
}

#[test]
fn aMemberCaseAndAConditionalPatternHaveDifferentCallPositions() {
    for kind in ["struct", "class", "actor", "protocol", "extension", "enum"] {
        let input = format!("{kind} S {{ case drand48(Int)\nfunc f() {{ drand48() }} }}");
        Random.positions(&input, &[(2, 12)]);
    }
    Random.positions(
        "enum S { let x = if case drand48(1) = x { drand48() } else { drand48() } }",
        &[(1, 26), (1, 43), (1, 62)],
    );
    Random.positions("enum E { case drand48(Int) }\ndrand48()", &[(2, 1)]);
}

#[test]
fn aStandaloneTypeCannotCallItsLastName() {
    Random.positions("let x = any drand48 { drand48() }", &[(1, 23)]);
    Random.positions("let x = any\ndrand48 { drand48() }", &[(2, 1), (2, 11)]);
    Random.positions("a = any A & drand48\n{ drand48() }", &[(2, 3)]);
    Random.positions("let a = any /*\n*/ drand48()", &[(2, 4)]);
    Random.positions("let x = inout drand48 { drand48() }", &[(1, 25)]);
    Random.positions("let x = a.any\ndrand48()", &[(2, 1)]);
    Random.positions("a = any drand48\n{ b }", &[]);
}

#[test]
fn aLabelOnAnAdditionalClosureKeepsTheEnclosingCallInValuePosition() {
    Random.positions(
        "struct S { var x = f { 1 } let: { 2 }.g(drand48()) }",
        &[(1, 41)],
    );
    Random.positions(
        "Button { a() } label: { b() }.frame(width: drand48())",
        &[(1, 44)],
    );
    Random.positions("f { 1 } b: { 2 } + drand48()", &[(1, 20)]);
    Random.positions("let x = f { 1 }\nb: { 2 }.g(drand48())", &[(2, 12)]);
    Random.positions("f { 1 } let: { 2 }.g(drand48())", &[(1, 22)]);
    Random.positions("x { a() } label: { b() }(drand48())", &[(1, 26)]);
    Random.positions("x { a() } label: { b() }[drand48()]", &[(1, 26)]);
    Random.positions(
        "let x = f { 1 } label: { 2 } next: { 3 }.g(drand48())",
        &[(1, 44)],
    );
    Random.positions(
        "let foo = a ? f { 1 } other: { 2 }.g(drand48()) : drand48()",
        &[(1, 38), (1, 51)],
    );
    Fatal.positions(
        "UIView.animate(withDuration: 1) { a() } completion: { _ in b() }.then(fatalError())",
        &[(1, 71)],
    );
    let body = "var body: some View {\n  Button { a() } label: { b() }\n    .accessibilityLabel(NSLocalizedString(key, comment: note))\n}";
    Key.positions(body, &[(3, 43), (3, 57)]);
    Bundle.positions(body, &[(3, 25)]);
    Random.positions(
        "label: while drand48() > 0 { drand48() }",
        &[(1, 14), (1, 30)],
    );
    Random.positions("var x\n: drand48 { 1 }", &[]);
}

#[test]
fn generatedClosureLabelsKeepCallsInTheirBodiesAndInEachSuffix() {
    for label in ["next", "_", "let", "andThen", "other", "label"] {
        for gap in [" ", "\n", "\r\n", " /*between*/\n"] {
            let line = if gap == " " { 2 } else { 3 };
            for (tail, column) in [
                (".g(drand48())", 4),
                ("[drand48()]", 2),
                ("(drand48())", 2),
                (" + drand48()", 4),
            ] {
                let expression =
                    format!("f {{ drand48() }}{gap}{label}: {{\n  drand48()\n}}{tail}");
                Random.positions(&expression, &[(1, 5), (line, 3), (line + 1, column + 1)]);
                Random.positions(
                    &format!("f {{ a.drand48() }}{gap}{label}: {{\n  drand48()\n}}.g(b.drand48())"),
                    &[(line, 3)],
                );
            }
        }
    }
}

#[test]
fn integerParametersKeepTheirMemberScopeAndPrecedenceGroupsDeclareNames() {
    Random.positions("enum Grid<let N: Int> { case drand48(Int) }", &[]);
    for kind in ["enum", "struct", "actor", "class"] {
        for parameters in ["let N: Int", "T, let N: Int", "let N: Int, let M: Int", "T"] {
            Random.positions(
                &format!(
                    "{kind} S<{parameters}> {{ case drand48(Int)\nfunc f() {{ drand48() }} }}"
                ),
                &[(2, 12)],
            );
        }
    }
    Random.positions("func f<let N: Int>() -> drand48 { drand48() }", &[(1, 35)]);
    Random.positions(
        "precedencegroup drand48 { higherThan: A }\ndrand48()",
        &[(2, 1)],
    );
    Random.positions(
        "infix operator **: AdditionPrecedence\n.g(drand48())",
        &[(2, 4)],
    );
}

#[test]
fn aBodyEndsItsDeclarationBeforeAnImplicitMemberOrClosureStatement() {
    Random.positions("func f() {}\n{ 1 }() + drand48()", &[(2, 11)]);
    Random.positions("var x: A { 1 }\n.g(drand48())", &[(2, 4)]);
    Random.positions("func f() -> Int { 1 }\n{ 1 }().g(drand48())", &[(2, 11)]);
    Random.positions(
        "func f() {\n  typealias T = Int\n  { a() }().b(drand48())\n}",
        &[(3, 15)],
    );
    Random.positions("func f() {}\n{ 1 }().g(drand48())", &[(2, 11)]);
    Random.positions("typealias X = @A F\n{ 1 }().g(drand48())", &[(2, 11)]);
    Random.positions(
        "typealias T = nonisolated\n{ 1 }().g(drand48())",
        &[(2, 11)],
    );
}

#[test]
fn attributeTargetsAreReferencesAndNestedAttributeArgumentsCanCallFunctions() {
    Random.positions(
        "@_implements(P, drand48()) func a() { drand48() }",
        &[(1, 39)],
    );
    Random.positions(
        "@_implements(@A(drand48()) P, drand48()) func f() { drand48() }",
        &[(1, 17), (1, 53)],
    );
    Random.positions(
        "@_dynamicReplacement(for: drand48()) func f() { drand48() }",
        &[(1, 49)],
    );
    Random.positions(
        "@_specialize(target: drand48(), where T == Int) func f<T>() {}",
        &[],
    );
    Random.positions("@derivative(of: drand48()) func f() {}", &[]);
    Random.positions("@transpose(of: drand48()) func f() {}", &[]);
    Random.positions(
        "switch x { case .a:\n@_implements(P, drand48()) func f() {}\ndefault: drand48() }",
        &[(3, 10)],
    );
    Random.positions(
        "func f(@_implements(P, drand48()) x: Int) { drand48() }",
        &[(1, 45)],
    );
    Random.positions("@M._implements(P, drand48()) func f() {}", &[(1, 19)]);
    Random.positions("let x = y as @_implements(P, drand48()) T", &[(1, 30)]);
    Random.positions("var x: @_implements(P, drand48()) F", &[(1, 24)]);
}

#[test]
fn anAsyncEffectCanWrapBeforeAConstraintAndAnAsyncInvocationCanFollowAnExistential() {
    Random.positions(
        "func f<T>()\nasync\nwhere T == drand48 { drand48() }",
        &[(3, 22)],
    );
    Random.positions("let x: any P\nasync(drand48())", &[(2, 7)]);
    Random.positions("typealias A = any P\nasync (drand48())", &[(2, 8)]);
    Random.positions(
        "let a = v as () async throws(E) -> drand48 { drand48() }",
        &[(1, 46)],
    );
    Random.positions(
        "let x = a as () throws(E) -> drand48 { drand48() }",
        &[(1, 40)],
    );
    for suffix in ["P", "P<T >", "P & Q", "P.Foo", "P?", "P<A<B >>"] {
        for prefix in ["let x: ", "typealias T = ", "let x = y as "] {
            Random.positions(
                &format!("{prefix}any {suffix}\nasync(drand48())"),
                &[(2, 7)],
            );
        }
    }
}

#[test]
fn aWrappedPackOrOwnershipSpecifierKeepsItsTypeAndCanAlsoNameAMember() {
    Random.positions(
        "func f<each T>() -> repeat each\ndrand48 { drand48() }",
        &[(2, 11)],
    );
    Random.positions(
        "func f<each T>() where repeat each T == repeat each\ndrand48 { drand48() }",
        &[(2, 11)],
    );
    for word in [
        "repeat each",
        "each",
        "isolated",
        "borrowing",
        "consuming",
        "sending",
        "__shared",
        "__owned",
        "_const",
    ] {
        Random.positions(
            &format!("var x: {word}\ndrand48 {{ drand48() }}"),
            &[(2, 11)],
        );
    }
    for name in ["A.each", "P & each", "any some", "some any"] {
        Random.positions(&format!("typealias T = {name}\ndrand48()"), &[(2, 1)]);
    }
    Random.positions(
        "typealias A = nonisolated\nactor B {}\ndrand48()",
        &[(3, 1)],
    );
}

#[test]
fn isolationArgumentsMustStartOnTheSpecifierLineAndCanPrecedeAWrappedType() {
    for prefix in ["var f: ", "func f() -> ", "typealias F = "] {
        for gap in ["", " ", "\t", "/*same line*/"] {
            Random.positions(&format!("{prefix}nonisolated{gap}(nonsending)\n() async -> drand48 {{ {{ drand48() }} }}"), &[(2,25)]);
        }
        for gap in ["\n", "\r\n", "/* next\n */"] {
            Random.positions(&format!("{prefix}nonisolated{gap}(nonsending)\n() async -> drand48 {{ {{ drand48() }} }}"), &[(3,13),(3,25)]);
        }
    }
    Random.positions(
        "var f: nonisolated\n() async -> drand48 { { drand48() } }",
        &[(2, 13), (2, 25)],
    );
    Random.positions(
        "let v: nonisolated(nonsending)\n@A(drand48()) () -> drand48\nlet v = drand48()",
        &[(2, 4), (3, 9)],
    );
}

#[test]
fn declarationsAfterTypesComparisonsAndTransfersKeepTheirNames() {
    for start in [
        "let x: Box<Int >",
        "let x = x as A<~P, T >",
        "let x = a < b",
        "let x = a < F<S>",
        "infix operator +++",
        "infix operator <",
        "let x: await",
        "typealias T = await",
        "let x = value.await",
        "let x = value as await",
        "let x = \\await",
    ] {
        Random.positions(
            &format!("{start}\nactor S<T> where T == drand48 {{ func g() {{ drand48() }} }}"),
            &[(2, 44)],
        );
        Random.positions(
            &format!(
                "{start}\nmacro drand48() = #externalMacro(module: \"S\", type: \"M\")\ndrand48()"
            ),
            &[(3, 1)],
        );
    }
    Random.positions("switch x { case .a:\nfallthrough\nactor S<T> where T == drand48 { func g() { drand48() } }\ndefault: break }", &[(3,44)]);
    Random.positions("let x = repeat\nactor\ndrand48()", &[(3, 1)]);
    Random.positions("let x = await\nactor\ndrand48()", &[(3, 1)]);
    Random.positions("let x = x < b >\nactor\ndrand48()", &[(3, 1)]);
}

#[test]
fn aPackElementEndsBeforeABinaryAmpersandButACompositionKeepsItsType() {
    Random.positions("let x = v as each T & drand48()", &[(1, 23)]);
    Random.positions("let x = v as T & drand48 { drand48() }", &[(1, 28)]);
    Random.positions(
        "let x = v as each T & drand48 { drand48() }",
        &[(1, 23), (1, 33)],
    );
    Random.positions("let x = v as each T<A,B>&drand48()", &[(1, 26)]);
    Random.positions("let x = a as each T<() -> V> & drand48()", &[(1, 32)]);
    Random.positions("let x = a as each (() -> T) & drand48()", &[(1, 31)]);
    Random.positions("let x = a as each [() -> T] & drand48()", &[(1, 31)]);
    Random.positions("let x = a as each T<() -> V>&P & drand48()", &[(1, 34)]);
    Random.positions(
        "let x = a as each (T) -> P & drand48 { drand48() }",
        &[(1, 40)],
    );
    Random.positions("let x = v is each T.A & drand48()", &[(1, 25)]);
    Random.positions("let x = v as repeat each T & drand48()", &[(1, 30)]);
    Random.positions("let x = v as each T? & drand48()", &[(1, 24)]);
    Random.positions("let x = v as each A<T>.B & drand48()", &[(1, 28)]);
    Random.positions("let x = v as @A each T & drand48()", &[(1, 26)]);
    Random.positions(
        "let x = v as each T & any drand48 { drand48() }",
        &[(1, 37)],
    );
    Random.positions(
        "let x = v as each T & drand48() as T & drand48 { drand48() }",
        &[(1, 23), (1, 50)],
    );
}

#[test]
fn contextualTypeNamesEndBeforeTheFirstCallAcrossDeclarationsAndCasts() {
    for prefix in [
        "let x: ",
        "let x = v as ",
        "let x = v is ",
        "typealias T = ",
        "func f() -> ",
    ] {
        for name in [
            "each any",
            "each some",
            "~any",
            "~each",
            "some nonisolated",
            "any some",
            "A.each",
            "P & any",
            "P<T>&any",
            "@A borrowing",
            "@A(x) consuming",
            "@A sending",
            "@A nonisolated(nonsending) sending",
            "@A nonisolated(nonsending) nonisolated",
            "@escaping sending",
            "consuming actor",
            "isolated actor",
            "nonisolated actor",
            "nonisolated(nonsending) actor",
            "nonisolated (nonsending) actor",
            "nonisolated (nonsending) macro",
            "@A actor",
            "@A(x) actor",
            "@A macro",
            "A.actor",
            "A.macro",
            "P & actor",
            "each actor",
            "~actor",
            "some actor",
            "any actor",
            "@A each any",
        ] {
            Random.positions(&format!("{prefix}{name}\ndrand48()"), &[(2, 1)]);
            Random.positions(&format!("{prefix}{name}\nm.drand48()"), &[]);
        }
    }
    // A repeated specifier ends the type even when the next name shares its line.
    Random.positions(
        "let x = v as @A nonisolated(nonsending) nonisolated drand48 { drand48() }",
        &[(1, 53), (1, 63)],
    );
}

#[test]
fn castSpecifiersKeepTheFollowingTypeButReleaseADetachedGroup() {
    for prefix in [
        "let x = v as ",
        "let x = v is ",
        "let x = v as? ",
        "let x = v as! ",
    ] {
        Random.positions(
            &format!("{prefix}nonisolated\n() async -> drand48 {{ {{ drand48() }} }}"),
            &[(2, 13), (2, 25)],
        );
        Random.positions(
            &format!("{prefix}nonisolated(nonsending)\n() async -> drand48 {{ {{ drand48() }} }}"),
            &[(2, 25)],
        );
        Random.positions(
            &format!("{prefix}nonisolated (nonsending)\nactor\ndrand48()"),
            &[(3, 1)],
        );
        Random.positions(
            &format!("{prefix}nonisolated\n(nonsending)\nactor\ndrand48()"),
            &[],
        );
        Random.positions(
            &format!("{prefix}@A nonisolated(nonsending) sending\ndrand48()"),
            &[(2, 1)],
        );
    }
}

#[test]
fn aParameterLabelCannotOpenAConditionOrATypeAlias() {
    Random.positions("func f<T>(for a: V = drand48 { 1 }) {}", &[(1, 22)]);
    Fatal.positions(
        "func f<T>(while a: V, b: V = fatalError { 1 }) {}",
        &[(1, 30)],
    );
    Random.positions("init?(for a: Int = drand48 { 1 }) {}", &[(1, 20)]);
    Random.positions("enum E { case a(for a: V = drand48 { 1 }) }", &[(1, 28)]);
    Random.positions("macro M(for a: V = drand48 { 1 })", &[(1, 20)]);
    Random.positions(
        "subscript<T>(if a: T = drand48 { 1 }) -> Int { drand48() }",
        &[(1, 24), (1, 48)],
    );
    Random.positions("func +<T>(switch x: T = drand48 { 1 }) {}", &[(1, 25)]);
    Random.positions("func f(typealias a: V = drand48()) {}", &[(1, 25)]);
    Random.positions("func f(associatedtype: V = drand48()) {}", &[(1, 28)]);
    Random.positions(
        "func f<T>(@A(drand48()) for x: V = drand48 { 1 }) {}",
        &[(1, 14), (1, 36)],
    );
    for label in [
        "for",
        "if",
        "while",
        "switch",
        "guard",
        "typealias",
        "associatedtype",
    ] {
        for gap in [" ", "\n", "/**/", " /*x*/\r\n"] {
            Random.positions(
                &format!("func f<T>({label}{gap}name: V =\n  drand48 {{ 1 }}, b: V =\n  obj.drand48 {{ 2 }}) {{\n  drand48()\n}}"),
                if gap.contains('\n') { &[(3,3),(5,3)] } else { &[(2,3),(4,3)] },
            );
        }
    }
}

#[test]
fn aParameterDefaultCanStartItsOwnConditionAfterAKeywordLabel() {
    Random.positions(
        "func f(guard x: V = if drand48 { 2 } else { drand48() }) {}",
        &[(1, 45)],
    );
    Random.positions(
        "func f<T>(if a: V = if drand48 { 2 } else { drand48() }) {}",
        &[(1, 45)],
    );
    Random.positions(
        "func f<T>(switch a: V = switch drand48 { case 1: drand48() }) {}",
        &[(1, 50)],
    );
    Random.positions(
        "func f<T>(for a: V = drand48 { 1 }, guard b: V = if drand48 { 1 } else { drand48() }) {}",
        &[(1, 22), (1, 74)],
    );
}

#[test]
fn aModuleSelectorAnchorsAFreeCallAndPreservesTheSelectedName() {
    Random.positions("Swift::drand48()", &[(1, 1)]);
    Fatal.positions("let x = Swift::fatalError()", &[(1, 9)]);
    Assertion.positions("Swift::assert(false)", &[(1, 1)]);
    Assertion.positions("assert(Swift::false)", &[]);
    Failure.positions("func f() { XCTest::XCTFail() }", &[(1, 12)]);
    Graphics.positions("let x = UIKit::UIGraphicsEndImageContext()", &[(1, 9)]);
    Random.positions("func f() { Swift::print(drand48()) }", &[(1, 25)]);
    Random.positions("f<Swift::Int>(drand48())", &[(1, 15)]);
    Random.positions("M::drand48 { drand48() }", &[(1, 1), (1, 14)]);
    Random.positions("M::drand48(_:)(0)", &[(1, 1)]);
    Random.positions("M::drand48(_:)", &[]);
    Random.positions("if M::drand48 { drand48() }", &[(1, 17)]);
    Random.positions("let x: M::drand48 { drand48() }", &[(1, 21)]);
    for negative in [
        "Swift.drand48()",
        "a.M::drand48()",
        "x?.M::drand48()",
        "#M::drand48()",
        "@M::drand48() func f() {}",
        "\\M::drand48.foo",
        "M::DRAND()",
        "M::drand48<Int>()",
        "M::drand48\n()",
    ] {
        Random.positions(negative, &[]);
        Random.positions("M::print(M::drand48())", &[(1, 10)]);
    }
    for gap in ["", " ", "\r", "\n", "\r\n", "/**/", " /* k */ ", "/*a\nb*/"] {
        for suffix in ["", " ", "/**/", "/*::*/"] {
            Random.positions(&format!("  π{gap}::{suffix}drand48()"), &[(1, 3)]);
            Random.positions(&format!("  v.π{gap}::{suffix}drand48()"), &[]);
        }
    }
    for (suffix, line, column) in [
        ("\n", 2, 1),
        ("\r", 2, 1),
        ("\r\n", 2, 1),
        ("/*a\nb*/", 2, 4),
        ("\n  \n  ", 3, 3),
    ] {
        for prefix in ["  Swift", "  v.π", "let x: M", "let x = M"] {
            Random.positions(&format!("{prefix}::{suffix}drand48()"), &[(line, column)]);
        }
        Random.positions(&format!("f(M::{suffix}drand48())"), &[]);
        Random.positions("  Swift\n::drand48()", &[(1, 3)]);
    }
}

#[test]
fn aSelectorCannotSplitAnArgumentOrReplaceItsLabel() {
    Key.positions(
        "NSLocalizedString(a::b<S,any X>.k, comment: \"c\")",
        &[(1, 19)],
    );
    let dynamic = "Foundation::NSLocalizedString(M::key, comment: M::note)";
    Key.positions(dynamic, &[(1, 31), (1, 48)]);
    Bundle.positions(dynamic, &[(1, 1)]);
    let localized = "Foundation::NSLocalizedString(\"key\", bundle: M::bundle, comment: \"msg\")";
    Key.positions(localized, &[]);
    Bundle.positions(localized, &[]);
    Key.positions(
        "NSLocalizedString(key: F<A::B, C>.d, item, comment: \"c\")",
        &[(1, 38)],
    );
    let names = "NSLocalizedString(M::bundle, comment: M::key)";
    Key.positions(names, &[(1, 19), (1, 39)]);
    Bundle.positions(names, &[(1, 1)]);
}

#[test]
fn aTypeNamedByAModifierCanEndBeforeAPrefixExpression() {
    for declaration in [
        "let x: ",
        "typealias T = ",
        "func f() -> ",
        "let x = v as ",
        "let x = v is ",
    ] {
        for name in [
            "sending",
            "borrowing",
            "consuming",
            "isolated",
            "M::sending",
            "A.isolated",
        ] {
            for gap in ["\n", "\r", " \r\n ", "/*line\nbreak*/"] {
                for op in ["-", "!", "&", "+"] {
                    let column = if gap.ends_with(' ') {
                        3
                    } else if gap.ends_with("*/") {
                        9
                    } else {
                        2
                    };
                    Random.positions(
                        &format!("{declaration}{name}{gap}{op}drand48()"),
                        &[(2, column)],
                    );
                    Random.positions(&format!("{declaration}{name}{gap}{op}a.drand48()"), &[]);
                }
            }
        }
    }
    Random.positions("let x: sending\ntry! drand48()", &[(2, 6)]);
    Random.positions("var x: sending\nM::drand48 { drand48() }", &[(2, 14)]);
}

#[test]
fn declarationsAfterClosureSignaturesTransfersAndCaseLabelsKeepTheirAttributeTargets() {
    Random.positions(
        "let c = { _ in @_implements(P, drand48()) func g() { drand48() } }",
        &[(1, 54)],
    );
    Random.positions(
        "switch x { case .a: @A @_implements(P, drand48()) func g() { drand48() } }",
        &[(1, 62)],
    );
    Random.positions(
        "switch x { default: @A @_implements(P, drand48()) func g() { drand48() } }",
        &[(1, 62)],
    );
    Random.positions(
        "func g() { return\n@_implements(P, drand48()) func g() { drand48() } }",
        &[(2, 39)],
    );
    Random.positions(
        "switch x { case .a: fallthrough\n@_implements(P, drand48()) func g() { drand48() } }",
        &[(2, 39)],
    );
    Random.positions("switch x { case .a:\n#if DEBUG\n@_implements(P, drand48()) func g() { drand48() }\n#endif\n}", &[(3,39)]);
    Random.positions(
        "x = 1 @_implements(P, drand48()) func g() { drand48() }",
        &[(1, 45)],
    );
    for attr in [
        "@A",
        "@A()",
        "@A.B",
        "@M::A",
        "@A<T>",
        "@A @B",
        "@A(x: f())",
    ] {
        for (check, name) in [
            (&Random, "drand48"),
            (&Fatal, "fatalError"),
            (&Failure, "XCTFail"),
            (&Graphics, "UIGraphicsEndImageContext"),
            (&Bundle, "NSLocalizedString"),
        ] {
            let body = format!(
                "let f = {{ p in {attr} @_dynamicReplacement(for: {name}()) func g() {{\n  {name}()\n}} }}"
            );
            check.positions(&body, &[(2, 3)]);
            check.positions(
                &format!("let x = y as {attr}\n@_implements(P, {name}()) T"),
                &[(2, 17)],
            );
        }
    }
}

#[test]
fn typeArgumentsAndRequirementsKeepAttributeValuesAfterAComma() {
    Random.positions("struct S { func f<T>() -> Int where T: P, T == @A @_implements(P, drand48()) Bar { drand48() } }", &[(1,67),(1,84)]);
    Random.positions("struct S { func f<T>() -> Int where T: P, T: F<Int, @_implements(P, drand48()) Bar> { drand48() } }", &[(1,69),(1,87)]);
    Random.positions(
        "struct S { var x: Foo<Int, @available(drand48()) Bar> { drand48() } }",
        &[(1, 39), (1, 57)],
    );
    Random.positions("struct S { func f<T>() -> Int where T: P, T == @_implements(P, drand48()) U { drand48() } }", &[(1,64),(1,79)]);
    Random.positions(
        "func f(x: Foo<Int, @attached(drand48()) Bar>) { drand48() }",
        &[(1, 30), (1, 49)],
    );
    Random.positions(
        "struct S: P { typealias T = F<Int, @_implements(P, drand48()) Bar> }",
        &[(1, 52)],
    );
    Random.positions(
        "struct S { var x = foo<F<Int, @_implements(P, drand48()) Bar>>() }",
        &[(1, 47)],
    );
    Random.positions(
        "func f<T: P, U: F<Int, @_implements(P, drand48()) Bar>>() {}",
        &[(1, 40)],
    );
    Random.positions(
        "func f(x: Int, @_implements(P, drand48()) y: Int) {\n  drand48()\n}",
        &[(2, 3)],
    );
    for depth in [1, 2, 8, 32, 8, 2, 1] {
        let start = "F<Int, ".repeat(depth);
        let end = ">".repeat(depth);
        Random.positions(&format!("func f(x: {start}\n@_implements(P, drand48()) T{end}, @_implements(P, drand48()) y: Int) {{\n drand48()\n}}"), &[(2,17),(3,2)]);
    }
}

#[test]
fn aCastAttributeOwnsItsInnerCastsAndResumesTheOuterType() {
    Key.positions(
        "let x = a as @A(NSLocalizedString(key: b as Box<A, B> + other, item, comment: \"c\")) U",
        &[(1, 64)],
    );
    Key.positions(
        "let x = a as @A(NSLocalizedString(key: any P<B,C>+other, item, comment: \"c\")) U",
        &[(1, 58)],
    );
    Key.positions(
        "let x = a as @A(NSLocalizedString(key: inout P<B,C>+other, item, comment: \"c\")) U",
        &[(1, 60)],
    );
    Random.positions(
        "let x = a as @A(b as T & drand48 { drand48() }) U",
        &[(1, 36)],
    );
    Random.positions(
        "let x = a as F<@A(b as Box<A, B> + other) T, V> & drand48 { drand48() }",
        &[(1, 61)],
    );
    for (left, right) in [
        ("@A(", ") T"),
        ("@A<F>(", ") T"),
        ("@M::A(", ") T"),
        ("F<@A(", ") T, V>"),
        ("(@A(", ") T) -> U"),
        ("[String: @A(", ") T]"),
    ] {
        for value in [
            "b as A<B,C>+other",
            "b is A<B,C>+other",
            "b as? A<B,C>+other",
            "b as! A<B,C>+other",
            "b as A<~B,C>",
            "any P<B,C>+other",
        ] {
            let source = format!(
                "let x = a as {left}NSLocalizedString(key: {value},\nitem, comment: \"c\"){right} + drand48()"
            );
            Key.positions(&source, &[(2, 1)]);
        }
    }
    for depth in [1, 2, 4, 32, 4, 2, 1] {
        let left = "a as @A(".repeat(depth);
        let right = ") T".repeat(depth);
        let input = format!(
            "let x = {left}NSLocalizedString(key: v is T<A, B>+x,\nkey, comment: \"ok\"){right} & drand48 {{\n drand48() }}"
        );
        Key.positions(&input, &[(2, 1)]);
        Random.positions(&input, &[(3, 2)]);
    }
}

#[test]
fn onlySimpleAttributesBeforeAnAccessorSuppressTheOuterCall() {
    Random.positions(
        "struct S { var a: () -> Double = drand48 { init { drand48() } get { drand48 } } }",
        &[(1, 51)],
    );
    Random.positions(
        "struct S { var a: () -> Double = drand48 { @A init { drand48() } get { drand48 } } }",
        &[(1, 54)],
    );
    Random.positions(
        "struct S { var a: () -> Double = drand48 { init(v) { drand48() } get { drand48 } } }",
        &[(1, 54)],
    );
    Random.positions("drand48 { @A.B didSet { drand48() } }", &[(1, 1), (1, 25)]);
    Random.positions("drand48 { @A<T> didSet { drand48() } }", &[(1, 1), (1, 26)]);
    Random.positions(
        "var a = drand48 { @A.B(1) didSet { drand48() } }",
        &[(1, 9), (1, 36)],
    );
    Random.positions(
        "var a = drand48 { @A<T>(1) didSet { drand48() } }",
        &[(1, 9), (1, 37)],
    );
    Random.positions(
        "var a = drand48 { @A({ f(); drand48() }) init { drand48() } }",
        &[(1, 29), (1, 49)],
    );
    Random.positions("drand48 { @M::A didSet in drand48() }", &[(1, 1), (1, 27)]);
    for name in ["didSet", "init", "willSet"] {
        for attr in [
            "",
            "@A ",
            "@A() ",
            "@A @B(v) ",
            "@A((1)) ",
            "@A({ f() }) ",
            "@A(\")\") ",
        ] {
            Random.positions(
                &format!("var a = drand48 {{ {attr}{name} {{\n drand48() }} }}"),
                &[(2, 2)],
            );
            Random.positions(
                &format!("drand48 {{ {attr}`{name}` in\n drand48() }}"),
                &[(1, 1), (2, 2)],
            );
        }
    }
}

#[test]
fn aMalformedAccessorPrefixCannotConsumeTheNextCall() {
    for count in [1, 2, 128, 2048, 2, 1] {
        let input = "drand48 { @A( } }\n".repeat(count);
        let expected = (1..=count).map(|line| (line, 1)).collect::<Vec<_>>();
        Random.positions(&input, &expected);
    }
}

#[test]
fn aDetachedBangStartsAnExpressionAfterACompleteType() {
    Random.positions("a ! drand48()", &[(1, 5)]);
    Random.positions("a as T ! drand48()", &[(1, 10)]);
    Random.positions("a as F<T > ! drand48()", &[(1, 14)]);
    Random.positions("a !\ndrand48()", &[(2, 1)]);
    Random.positions("let x = ! drand48()", &[]);
    Random.positions("a/**/!/**/drand48()", &[(1, 11)]);
    Random.positions("let x: any each\n!drand48()", &[(2, 2)]);
    Random.positions("let x: any each\n!M::drand48()", &[(2, 2)]);
    Random.positions("let x = a as T!\ndrand48()", &[(2, 1)]);
}

#[test]
fn aLineBreakEndsATypeNamedNonisolated() {
    for (source, positions) in [
        ("let x: nonisolated\ndrand48()", &[(2, 1)][..]),
        ("let x: nonisolated\nbar(drand48())", &[(2, 5)]),
        (
            "var x: nonisolated\ndrand48 { drand48() }",
            &[(2, 1), (2, 11)],
        ),
        ("let x = v as? nonisolated\n[drand48()]", &[(2, 2)]),
        ("typealias A = nonisolated\nbar(drand48())", &[(2, 5)]),
        (
            "let f: nonisolated(nonsending) () async -> Void = { _ = drand48() }\ndrand48()",
            &[(1, 57), (2, 1)],
        ),
    ] {
        Random.positions(source, positions);
    }
}
