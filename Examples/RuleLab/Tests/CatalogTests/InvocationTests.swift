@testable import Catalog
import Foundation
import Testing

// The host validates absolute paths. Tests build them from fictional relative names.
func absolute(_ name: String) -> String { "/" + name }

private func trial(_ names: [String], sdk: String? = nil, arguments: [String] = [],
                   config: String? = nil, stable: Bool = false) -> Invocation {
    Invocation(executable: absolute("tool"), arguments: arguments, files: names.map { ($0, Data()) },
               configuration: config.map { ($0, Data()) }, usesStableHashing: stable, sdk: sdk)
}

private enum Failure: Error, Equatable { case create, execute, remove }

@Test func eachWorkspaceIsRemovedOnceOnlyAfterSuccessfulCreation() throws {
    for failure: Failure? in [.create, .execute, .remove, nil] {
        var sequence: [String] = []
        let request = trial(["Package Name/Sources/Résumé.swift"])
        func perform() throws -> Int {
            try request.inWorkspace(create: {
                sequence.append("create")
                if failure == .create { throw Failure.create }
            }, remove: {
                sequence.append("remove")
                if failure == .remove { throw Failure.remove }
            }, execute: {
                sequence.append("execute")
                if failure == .execute { throw Failure.execute }
                return 45
            })
        }
        if let failure {
            #expect(throws: failure) { try perform() }
        } else {
            #expect(try perform() == 45)
        }
        #expect(sequence == (failure == .create ? ["create"] : ["create", "execute", "remove"]))
    }
}

@Test func invalidPathsAndCompilerInputsFailBeforeCreation() throws {
    var requests = [trial(["A.swift", "A.swift"]), trial([], sdk: absolute("SDK")),
                    trial(["A.swift", "B.swift"], sdk: absolute("SDK")),
                    trial(["A.swift"], sdk: "relative"), trial(["A.swift"], sdk: absolute("a\0b")),
                    trial(["commands.json"], sdk: absolute("SDK")),
                    trial(["A.swift"], arguments: ["--name\0bad"]),
                    trial(["A.swift"], config: "A.swift"), trial(["A.swift"], config: "../bad")]
    for part in ["", ".", "..", "x\0y"] {
        for index in 0..<32 {
            requests.append(trial(["Package\(index)/\(part)/A.swift"]))
        }
    }
    requests.append(trial([absolute("input")]))
    for request in requests {
        var actions: [Int] = []
        #expect(throws: (any Error).self) {
            try request.inWorkspace(create: { actions.append(0) }, remove: { actions.append(1) },
                                    execute: { actions.append(2) })
        }
        #expect(actions.isEmpty)
        try trial(["a/ok.swift"]).inWorkspace(create: { actions.append(0) }, remove: { actions.append(1) },
                                              execute: { actions.append(2) })
        #expect(actions == [0, 2, 1])
    }
}

@Test func invocationBoundsSourceAndConfigurationBytesIndependently() throws {
    let full = Data(repeating: 65, count: 1_048_576)
    let larger = full + Data([10])
    for (source, settings, accepted) in [(full, full, true), (full, larger, false), (larger, full, false)] {
        let item = Invocation(executable: absolute("tool"), arguments: [], files: [("A.swift", source)],
                              configuration: ("options.yml", settings), usesStableHashing: false, sdk: nil)
        var began = false
        let result = try? item.inWorkspace(create: { began = true }, remove: {}, execute: { 1 })
        #expect(began == accepted)
        #expect(result == (accepted ? 1 : nil))
    }
}

@Test func compilationDatabaseContainsOnlyTheSelectedSourceAndSDK() throws {
    let folder = absolute("trial path")
    let source = absolute("trial path/File π.swift")
    let sdk = absolute("SDK")
    let call = trial(["File π.swift"], sdk: sdk)
    let json = try #require(try call.compileCommands(directory: folder))
    let expected = #"[{"arguments":["-sdk","\#(sdk)","-module-name","RuleLab","\#(source)"],"directory":"\#(folder)","file":"\#(source)"}]"#
    #expect(json == Data(expected.utf8))
    #expect(try trial(["other"]).compileCommands(directory: folder) == nil)
    #expect(throws: (any Error).self) { try trial([], sdk: sdk).compileCommands(directory: folder) }
    let parent = ["HOME": "private", "TMPDIR": "other", "ABC": "hidden", "PATH": "tools",
                  "DEVELOPER_DIR": "developer", "TOOLCHAINS": "chosen", "SWIFT_DETERMINISTIC_HASHING": "1"]
    #expect(call.environment(from: parent, directory: "trial", homes: [absolute("tool"): "dedicated"]) == [
        "HOME=dedicated", "TMPDIR=trial", "LC_ALL=C", "PATH=tools", "DEVELOPER_DIR=developer", "TOOLCHAINS=chosen"
    ])
    #expect(trial(["f"], stable: true).environment(from: [:], directory: "x", homes: [:]) == [
        "HOME=x", "TMPDIR=x", "LC_ALL=C", "SWIFT_DETERMINISTIC_HASHING=1"
    ])
}

private func fixture(_ name: String, _ options: [String: Value], analyzer: Bool = false) -> Fixture {
    Fixture(family: "lint", rule: name, name: name, filename: "Test.swift",
            input: "sample", control: "other", fixed: nil, analyzer: analyzer,
            alias: false, correctable: false, enabled: false, sourceKit: analyzer,
            diagnostics: [], options: options, status: 0)
}

@Test func eachReferenceGetsOnlyItsSelectedRulesAndSettings() throws {
    let lint = Tool.lint(absolute("lint"))
    let source = Data("sample".utf8)
    func request(_ item: Fixture, sdk: String? = nil) throws -> Invocation {
        try lint.invocation(for: item, source: source, name: "Bad Name.swift", fix: false, sdk: sdk)
    }
    let prefix = ["lint", "--config", "options.yml", "--quiet"]
    let custom = try request(fixture("custom_rules", ["token": .group(["regex": .text("abc")])]))
    #expect(custom.arguments == prefix + ["--no-cache", "--reporter", "json"])
    #expect(custom.files.first?.name == "Bad Name.swift")
    #expect(custom.configuration?.source == Data(#"{"custom_rules":{"token":{"regex":"abc"}},"only_rules":["custom_rules"]}"#.utf8))
    let plus = try request(fixture("sample", ["alsoEnable": .list(["colon"]), "warning": .integer(3)]))
    #expect(plus.arguments == prefix + ["--only-rule", "sample", "--only-rule", "colon",
                                        "--no-cache", "--reporter", "json"])
    #expect(plus.configuration?.source == Data(#"{"sample":{"warning":3}}"#.utf8))
    #expect(throws: Tool.Failure.self) { try request(fixture("sample", ["alsoEnable": .integer(4)])) }
    let analyzer = fixture("unused_import", [:], analyzer: true)
    #expect(throws: Tool.Failure.self) { try request(analyzer) }
    let analysis = try request(analyzer, sdk: absolute("SDK"))
    #expect(analysis.sdk == absolute("SDK"))
    #expect(analysis.arguments == ["analyze", "--config", "options.yml", "--quiet", "--only-rule",
                                   "unused_import", "--compile-commands", "commands.json", "--reporter", "json"])
    let format = Tool.format(absolute("formatter"))
    let selection = fixture("sortedImports", [
        "urlMacro": .text("#URL"), "funcAttributes": .text("prev-line"), "languageMode": .text("6"),
        "maxwidth": .text("90"), "swiftVersion": .text("6.0")
    ])
    let formatting = try format.invocation(for: selection, source: source, name: "Test.swift", fix: true, sdk: nil)
    #expect(formatting.arguments == ["--quiet", "--cache", "ignore", "--config", "options.swiftformat",
                                    "--rules", "sortedImports", "--func-attributes", "prev-line",
                                    "--language-mode", "6", "--maxwidth", "90",
                                    "--swift-version", "6.0", "--url-macro", "#URL"])
    #expect(throws: Tool.Failure.self) {
        try format.invocation(for: fixture("wrap", ["maxwidth": .integer(80)]), source: source,
                              name: "Test.swift", fix: true, sdk: nil)
    }
}

@Test func onlyTheSelectedToolReusesItsHomeAcrossFreshInvocations() {
    let selected = trial(["Example.swift"])
    let homes = [absolute("other"): "wrong", absolute("tool"): "stable"]
    for number in 0..<128 {
        let scratch = "run\(number)"
        for (map, expected) in [(homes, "stable"), ([:], scratch), ([absolute("other"): "wrong"], scratch)] {
            let environment = selected.environment(from: ["HOME": "user"], directory: scratch, homes: map)
            #expect(environment == ["HOME=\(expected)", "TMPDIR=\(scratch)", "LC_ALL=C"])
        }
    }
}

@Test func nativeRequestsCarryOnlyQualifiedNamesAndTheSuppliedBytes() throws {
    let sift = Tool.sift(absolute("sift"))
    let baseline = try Samples().catalog()
    for (family, rule, name, analyzer, expected) in [
        ("lint", "force_cast", "forceCast", false, "lint/forceCast"),
        ("lint", "unused_import", "unusedImport", true, "analyze/unusedImport"),
        ("format", "duplicateImports", "duplicateImports", false, "format/duplicateImports"),
        ("lint", "duplicate_imports", "duplicateImports", false, "lint/duplicateImports"),
        ("format", "sortedImports", "sortedImports", false, "format/sortedImports")
    ] {
        let base = try #require(baseline.fixtures.first { $0.family == family })
        let item = Fixture(family: family, rule: rule, name: name, filename: "Test.swift",
                           input: "original", control: "other", fixed: nil, analyzer: analyzer,
                           alias: rule == "sortedImports", correctable: false, enabled: false, sourceKit: analyzer,
                           diagnostics: base.diagnostics, options: [:], status: base.status)
        for index in 0..<48 {
            let path = "-File π\(index).swift"
            let source = Data(("💡" + String(repeating: " ", count: index) + "\r\n").utf8)
            for fix in [false, true, false] {
                let request = try sift.invocation(for: item, source: source, name: path,
                                                  fix: fix, sdk: absolute("unused"))
                #expect(request.executable == absolute("sift"))
                let args = fix ? ["fix", "--rule", expected, "--"]
                    : ["check", "--rule", expected, "--reporter", "json", "--"]
                #expect(request.arguments == args)
                #expect(request.files.count == 1)
                #expect(request.files.first?.name == path)
                #expect(request.files.first?.source == source)
                #expect(request.configuration == nil)
                #expect(request.sdk == nil)
                #expect(!request.usesStableHashing)
            }
        }
    }
}
