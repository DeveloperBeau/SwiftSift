@testable import Catalog
import Foundation
import Testing

private struct NoResult: Error {}

private final class Recorder: Running {
    var calls: [Invocation] = []
    var sizes: [String] = []
    var results: ArraySlice<Observation>
    var length: UInt64 = 19

    init(_ results: [Observation]) {
        self.results = results[...]
    }

    func executableBytes(at path: String) throws -> UInt64 {
        sizes.append(path)
        return length
    }

    func run(_ request: Invocation) throws -> Observation {
        calls.append(request)
        guard let result = results.popFirst() else { throw NoResult() }
        return result
    }
}

private func observed(_ status: Int32, _ output: String, _ errors: String, _ file: String?) -> Observation {
    let files = file.map { [Data($0.utf8)] } ?? []
    return Observation(status: status, output: Data(output.utf8), errors: Data(errors.utf8), files: files,
                       paths: files.isEmpty ? [] : [absolute("trial/Test.swift")],
                       aliases: files.isEmpty ? [] : [absolute("alias/Test.swift")],
                       cost: Cost(wallNS: 743, cpuUS: 6, peakBytes: 9876))
}

private struct DataSet {
    let lint = observed(0, "0.65.1\n", "", nil)
    let format = observed(0, "0.64.8\n", "", nil)
    let sift = observed(0, "sift 0.1.0\n", "", nil)
    let args = ["auditReferences", absolute("lint"), absolute("formatter"), absolute("SDK")]
    let failing = "let x = 1"
    let clean = "let x = 1\n"
    let error = "Source input did not pass lint check.\n"
    let finding = #"[{"file":"\#(absolute("trial/Test.swift"))","rule_id":"linebreakAtEndOfFile","line":1,"reason":"Add empty blank line at end of file."}]"#
    let warning = #"[{"file":"\#(absolute("alias/Test.swift"))","rule_id":"force_cast","line":1,"character":12,"severity":"Error","type":"Force Cast","reason":"Force casts should be avoided"}]"#

    var passes: [Observation] {
        let corrected = observed(0, "", "", clean)
        return [
            observed(1, finding, error, failing), corrected, corrected,
            observed(0, "[]", "", clean), corrected, corrected
        ]
    }
}

private struct Report: Decodable {
    let mode: String
    let pairs: Int
    let matchingPairs: Int
    let differingSources: Int
    let failedSiftChecks: Int?
    let missedTriggers: Int
    let requiredCorrections: Int
    let matchingCorrectionBytes: Int
    let tools: [Identity]
    let results: [Record]

    struct Identity: Decodable, Equatable {
        let name: String
        let version: String
        let bytes: UInt64
    }

    struct Record: Decodable {
        let identifier: String
        let control: Bool
        let differences: [String]
        let checkStatus: Int32
        let fixStatus: Int32
        let repeatStatus: Int32
        let expectedStatus: Int32
        let checkCost: Cost
        let fixCost: Cost
        let repeatCost: Cost
        let changed: Bool
        let requiresChange: Bool
    }
}

@Test func auditChecksBothSourcesAndReplaysTheActualCorrection() throws {
    let data = DataSet()
    let input = "NSNumber() as! Int\n"
    let control = "NSNumber() as? Int\n"
    let untouched = observed(0, "", "", input)
    let clean = observed(0, "", "", control)
    let host = Recorder([
        data.lint, data.format,
        observed(2, data.warning, "", input), untouched, untouched,
        observed(0, "[]", "", control), clean, clean
    ] + data.passes)
    let (status, bytes) = try Audit(catalog: Samples().catalog(), runner: host).run(data.args)
    let report = try JSONDecoder().decode(Report.self, from: bytes)
    #expect(status == 0)
    #expect(host.results.isEmpty)
    #expect(host.sizes == [absolute("lint"), absolute("formatter")])
    #expect(report.mode == "auditReferences")
    #expect(report.tools == [
        .init(name: "swiftlint", version: "0.65.1", bytes: 19),
        .init(name: "swiftformat", version: "0.64.8", bytes: 19)
    ])
    #expect(report.failedSiftChecks == nil)
    #expect(report.missedTriggers == 0)
    #expect(report.pairs == 2)
    #expect(report.matchingPairs == 2)
    #expect(report.differingSources == 0)
    #expect(report.requiredCorrections == 1)
    #expect(report.matchingCorrectionBytes == 1)
    #expect(report.results.map(\.control) == [false, true, false, true])
    #expect(report.results.map(\.identifier) == [
        "lint/force_cast", "lint/force_cast", "format/linebreakAtEndOfFile", "format/linebreakAtEndOfFile"
    ])
    #expect(report.results.map(\.expectedStatus) == [2, 0, 1, 0])
    #expect(report.results.map(\.checkStatus) == [2, 0, 1, 0])
    #expect(report.results.map(\.fixStatus) == [0, 0, 0, 0])
    #expect(report.results.map(\.repeatStatus) == [0, 0, 0, 0])
    #expect(report.results.map(\.requiresChange) == [false, false, true, false])
    #expect(report.results.map(\.changed) == [false, false, true, false])
    #expect(report.results.allSatisfy { $0.differences.isEmpty })
    for result in report.results {
        for cost in [result.checkCost, result.fixCost, result.repeatCost] {
            #expect(cost == Cost(wallNS: 743, cpuUS: 6, peakBytes: 9876))
        }
    }
    try #require(host.calls.count == 14)
    #expect(host.calls[0].arguments == ["version"])
    #expect(host.calls[1].arguments == ["--version"])
    let lint = ["lint", "--config", "options.yml", "--quiet", "--only-rule", "force_cast", "--no-cache"]
    let format = ["--quiet", "--cache", "ignore", "--config", "options.swiftformat",
                  "--rules", "linebreakAtEndOfFile", "--swift-version", "6.0"]
    for (index, file) in [
        input, input, input, control, control, control, "let x = 1", "let x = 1",
        "let x = 1\n", "let x = 1\n", "let x = 1\n", "let x = 1\n"
    ].enumerated() {
        let call = host.calls[index + 2]
        let check = index.isMultiple(of: 3)
        #expect(call.files.count == 1)
        #expect(call.files.first?.name == "Test.swift")
        #expect(call.files.first?.source == Data(file.utf8))
        #expect(call.sdk == nil)
        #expect(call.usesStableHashing == (index >= 6))
        if index < 6 {
            #expect(call.executable == absolute("lint"))
            #expect(call.arguments == lint + (check ? ["--reporter", "json"] : ["--fix"]))
            #expect(call.configuration?.name == "options.yml")
            #expect(call.configuration?.source == Data("{}".utf8))
        } else {
            #expect(call.executable == absolute("formatter"))
            #expect(call.arguments == format + (check ? ["--lint", "--reporter", "json"] : []))
            #expect(call.configuration?.name == "options.swiftformat")
            #expect(call.configuration?.source == Data())
        }
    }
}

@Test func auditSeparatesMissesWrongFilesSideEffectsAndUnstableFixes() throws {
    let d = DataSet()
    let catalog = try Samples().catalog()
    let cases: [(Int, Observation, [String])] = [
        (0, observed(1, "[]", d.error, d.failing), ["missing"]),
        (0, observed(0, "", "", d.failing), ["checkStatus", "checkErrors", "missing"]),
        (0, observed(1, "broken", d.error, d.failing), ["diagnostics"]),
        (0, observed(1, d.finding, "warning", d.failing), ["checkErrors"]),
        (0, observed(1, d.finding, d.error, d.clean), ["checkWrote"]),
        (0, observed(0, d.finding, d.error, d.failing), ["checkStatus"]),
        (0, observed(1, d.finding.replacingOccurrences(of: "line\":1", with: "line\":2"),
                     d.error, d.failing), ["diagnostics"]),
        (0, observed(1, d.finding.replacingOccurrences(of: absolute("trial"), with: absolute("other")),
                     d.error, d.failing), ["wrongFile"]),
        (0, observed(1, d.finding.replacingOccurrences(of: "file", with: "path"),
                     d.error, d.failing), ["wrongFile"]),
        (1, observed(2, "", "", d.clean), ["fixStatus"]),
        (1, observed(0, "x", "", d.clean), ["fixOutput"]),
        (1, observed(0, "", "x", d.clean), ["fixOutput"]),
        (1, observed(0, "", "", "actual"), ["correction", "unstable"]),
        (2, observed(0, "", "", d.failing), ["unstable"]),
        (2, observed(1, "", "", d.clean), ["repeatStatus"]),
        (2, observed(0, "x", "", d.clean), ["repeatOutput"]),
        (2, observed(0, "", "x", d.clean), ["repeatOutput"]),
        (3, observed(0, d.finding, "", d.clean), ["unexpected"]),
        (3, observed(0, "", "", d.clean), ["diagnostics"]),
        (4, observed(0, "", "", d.failing), ["correction", "unstable"]),
        (5, observed(0, "", "", d.failing), ["unstable"])
    ]
    for (index, replacement, expected) in cases {
        for bad in [true, false] {
            var runs = d.passes
            if bad { runs[index] = replacement }
            let host = Recorder([d.sift] + runs)
            let result = try Audit(catalog: catalog, runner: host)
                .run(["auditSift", absolute("candidate"), "format/linebreakAtEndOfFile"])
            let report = try JSONDecoder().decode(Report.self, from: result.1)
            #expect(result.0 == (bad ? 1 : 0))
            #expect(report.matchingPairs == (bad ? 0 : 1))
            #expect(report.failedSiftChecks == 0)
            #expect(report.missedTriggers == (bad && expected.contains("missing") ? 1 : 0))
            #expect(report.differingSources == (bad ? 1 : 0))
            #expect(report.matchingCorrectionBytes == (bad && index == 1 && expected.contains("correction") ? 0 : 1))
            #expect(report.results.flatMap(\.differences) == (bad ? expected : []))
            try #require(host.calls.count == 7)
            #expect(host.calls.map(\.executable) == Array(repeating: absolute("candidate"), count: 7))
            #expect(host.calls.dropFirst().allSatisfy { $0.configuration == nil && $0.sdk == nil && !$0.usesStableHashing })
            #expect(host.calls[1].arguments == ["check", "--"])
            #expect(host.calls[2].arguments == ["fix", "--"])
            #expect(host.calls[3].arguments == ["fix", "--"])
            #expect(host.calls[3].files.first?.source == (bad && index == 1 && expected.contains("correction")
                ? Data("actual".utf8) : Data("let x = 1\n".utf8)))
        }
    }
}

@Test func auditRejectsInvalidSelectionsWrongVersionsAndMissingResults() throws {
    let d = DataSet()
    let catalog = try Samples().catalog()
    for arguments in [[], ["audit"], ["auditReferences", absolute("lint"), absolute("format")],
                      ["auditReferences", absolute("lint"), absolute("format"), "sdk"],
                      ["auditSift"], ["auditSift", "relative"], ["auditSift", absolute("abc\0tool")],
                      ["auditSift", absolute("candidate"), "bogus"], d.args + ["bad", "extra"]] {
        let host = Recorder([])
        #expect(throws: (any Error).self) { try Audit(catalog: catalog, runner: host).run(arguments) }
        #expect(host.calls.isEmpty && host.sizes.isEmpty)
    }
    for observations in [
        [d.format], [d.lint, d.lint], [observed(1, "0.65.1\n", "", nil)],
        [observed(0, "0.65.1\n", "warning", nil)], [observed(0, "0.65.1", "", nil)]
    ] {
        let host = Recorder(observations)
        #expect(throws: Tool.Failure.self) { try Audit(catalog: catalog, runner: host).run(d.args) }
        #expect(host.calls.count == observations.count)
    }
    let host = Recorder([d.lint, d.format])
    #expect(throws: NoResult.self) { try Audit(catalog: catalog, runner: host).run(d.args) }
    #expect(host.calls.count == 3)
    for missing in 0..<6 {
        var observations = d.passes
        observations[missing] = observed(0, "", "", nil)
        let runner = Recorder([d.sift] + observations)
        #expect(throws: Tool.Failure.self) {
            try Audit(catalog: catalog, runner: runner).run(["auditSift", absolute("candidate"), "format/linebreakAtEndOfFile"])
        }
    }
}

@Test func generatedWrongPathsNeverMatchAnIdenticalBasename() throws {
    let data = DataSet()
    let item = try #require(try Samples().catalog().fixtures.last)
    let correction = observed(0, "", "", data.clean)
    for index in 0..<128 {
        for (name, isValid) in [("trial\(index)", false), ("trial", true), ("alias", true)] {
            let output = data.finding.replacingOccurrences(of: "trial", with: name)
            let check = observed(1, output, data.error, data.failing)
            let row = try AuditResult(item: item, control: false, isSift: false, check: check, fix: correction, repeated: correction)
            #expect(row.differences == (isValid ? [] : [.wrongFile]))
        }
    }
}

@Test func aSiftFailureCannotPassAsAReferenceErrorEvenIfTheDiagnosticMatches() throws {
    let d = DataSet()
    let input = "NSNumber() as! Int\n"
    let control = "NSNumber() as? Int\n"
    let fixed = observed(0, "", "", input)
    let clean = observed(0, "", "", control)
    let host = Recorder([
        d.sift, observed(2, d.warning, "", input), fixed, fixed,
        observed(0, "[]", "", control), clean, clean
    ])
    let result = try Audit(catalog: Samples().catalog(), runner: host)
        .run(["auditSift", absolute("candidate"), "lint/force_cast"])
    let report = try JSONDecoder().decode(Report.self, from: result.1)
    #expect(report.failedSiftChecks == 1)
    #expect(report.matchingPairs == 0)
    #expect(report.results.flatMap(\.differences) == ["failedCheck"])
    #expect(result.0 == 1)
}

@Test func incompleteIdentitiesAndUnstablePairsCannotLookSuccessful() throws {
    let d = DataSet()
    let catalog = try Samples().catalog()
    let args = ["auditSift", absolute("candidate"), "format/linebreakAtEndOfFile"]
    for version in ["anything\n", "sift abc\nxyz\n", "sift \n", "sift 0.1.0"] {
        let runner = Recorder([observed(0, version, "", nil)])
        #expect(throws: Tool.Failure.self) { try Audit(catalog: catalog, runner: runner).run(args) }
    }
    let empty = Recorder([d.sift])
    empty.length = 0
    #expect(throws: Tool.Failure.self) { try Audit(catalog: catalog, runner: empty).run(args) }
    let first = observed(0, "", "", "a")
    let second = observed(0, "", "", "b")
    let last = observed(0, "", "", "c")
    let wrong = Recorder([d.sift, d.passes[0], first, second, d.passes[3], first, last])
    let output = try Audit(catalog: catalog, runner: wrong).run(args)
    let report = try JSONDecoder().decode(Report.self, from: output.1)
    #expect(output.0 == 1)
    #expect(report.differingSources == 2)
    #expect(report.matchingPairs == 0)
    #expect(report.matchingCorrectionBytes == 0)
    #expect(report.results.flatMap(\.differences) == ["correction", "unstable", "correction", "unstable"])
    #expect(wrong.calls.last?.files.first?.source == Data("a".utf8))
}
