@testable import Catalog
import Foundation
import Testing

private struct UnexpectedCall: Error {}

private struct TrialHost: BenchmarkHosting {
    let isPrepared: Bool
    let observation: (Invocation) throws -> Observation

    init(isPrepared: Bool = false, observation: @escaping (Invocation) throws -> Observation) {
        self.isPrepared = isPrepared
        self.observation = observation
    }

    func withHomes<Result>(for executables: [String], run: (any Running) throws -> Result) throws -> Result {
        #expect(executables == [absolute("sift"), absolute("lint"), absolute("format")])
        return try run(TrialHost(isPrepared: true, observation: observation))
    }

    func executableBytes(at path: String) throws -> UInt64 {
        guard isPrepared else { throw UnexpectedCall() }
        return switch path {
        case absolute("sift"): 200
        case absolute("lint"): 6000
        case absolute("format"): 3000
        default: throw UnexpectedCall()
        }
    }

    func run(_ request: Invocation) throws -> Observation {
        guard isPrepared else { throw UnexpectedCall() }
        if !request.files.isEmpty { return try observation(request) }
        let version: String
        switch request.executable {
        case absolute("sift"): version = "sift 0.1.0\n"
        case absolute("lint"): version = "0.65.1\n"
        case absolute("format"): version = "0.64.8\n"
        default: throw UnexpectedCall()
        }
        return Observation(status: 0, output: Data(version.utf8), errors: Data(), files: [], paths: [],
                           aliases: [], cost: Cost(wallNS: 1, cpuUS: 1, peakBytes: 1))
    }
}

private struct Results: Decodable {
    struct Identity: Decodable, Equatable {
        let name: String
        let version: String
        let bytes: UInt64
    }

    let tools: [Identity]
    let warmups: Int
    let trials: Int
    let results: [Row]

    struct Row: Decodable {
        let key: String
        let files: Int
        let bindingsPerFile: Int
        let inputBytes: Int
        let sift: Summary
        let reference: Summary
        let differences: [Problem]
        let referenceOverSift: Double?
    }

    struct Problem: Decodable {
        let trial: Int
        let tool: String
        let status: Int32
        let bytesMatch: Bool
        let streamsMatch: Bool
    }

    struct Summary: Decodable {
        let samples: [Cost]
        let medianWallNS: UInt64
        let p95WallNS: UInt64
        let medianCPUUS: UInt64
        let p95CPUUS: UInt64
        let maximumPeakBytes: UInt64
    }
}

private var arguments: [String] {
    ["benchmark", absolute("sift"), absolute("lint"), absolute("format")]
}

private func output(_ content: Data, _ cost: Cost, status: Int32 = 0, out: String = "", err: String = "") -> Observation {
    Observation(status: status, output: Data(out.utf8), errors: Data(err.utf8), files: [content],
                paths: [absolute("trial/Example.swift")], aliases: [absolute("alias/Example.swift")], cost: cost)
}

private func example(_ space: String) -> Data {
    Data(("import Foundation\n" + (0..<16).map { "let value0Line\($0)\(space)\($0)\n" }.joined()).utf8)
}

@Test func individualWorkloadsCallTheExpectedToolsAndReportTheirIdentities() throws {
    let lint = ["lint", "--config", "options.yml", "--quiet", "--only-rule", "duplicate_imports",
                "--no-cache", "--reporter", "xcode"]
    let format = ["--quiet", "--cache", "ignore", "--config", "options.swiftformat",
                  "--rules", "spaceAroundOperators", "--swift-version", "6.0"]
    let clean = example(" = ")
    let duplicate = Data("import Foundation\n".utf8) + clean
    let warning = absolute("trial/Example.swift") +
        ":2:1: warning: Duplicate Imports Violation: Imports should be unique (duplicate_imports)\n"
    for (key, reference, flags, mode, input, message) in [
        ("lint/single", "lint", lint, "check", clean, ""),
        ("format/single", "format", format, "fix", example("="), ""),
        ("diagnostics/single", "lint", lint, "check", duplicate, warning)
    ] {
        var calls: [String] = []
        let host = TrialHost { request in
            calls.append(request.executable)
            #expect(request.files.count == 1)
            #expect(request.files.first?.source == input)
            if request.executable == absolute("sift") {
                #expect(request.arguments == [mode, "--"])
                #expect(request.configuration == nil)
            } else {
                #expect(request.executable == absolute(reference))
                #expect(request.arguments == flags)
                #expect(request.configuration?.name == (reference == "lint" ? "options.yml" : "options.swiftformat"))
                #expect(request.configuration?.source == (reference == "lint" ? Data("{}".utf8) : Data()))
            }
            return output(message.isEmpty ? clean : duplicate, Cost(wallNS: 3, cpuUS: 2, peakBytes: 7), out: message)
        }
        let (status, data) = try Benchmark(runner: host).run(arguments + [key])
        #expect(status == 0)
        let result = try JSONDecoder().decode(Results.self, from: data)
        #expect(result.results.map(\.key) == [key])
        #expect(result.tools == [
            Results.Identity(name: "sift", version: "sift 0.1.0", bytes: 200),
            Results.Identity(name: "swiftlint", version: "0.65.1", bytes: 6000),
            Results.Identity(name: "swiftformat", version: "0.64.8", bytes: 3000)
        ])
        let pair = ["sift", reference, reference, "sift"].map(absolute)
        #expect(calls == Array(repeating: pair, count: 6).flatMap { $0 } + pair.prefix(2))
    }
}

@Test func combinedTrialsResetBytesAlternateOrderAndMeasureOnlyCompleteCommands() throws {
    let before = example("=")
    let after = example(" = ")
    var sequence: [String] = []
    var trials = 0
    let host = TrialHost { call in
        let trial = sequence.count / 3
        sequence.append(call.executable)
        #expect(!call.usesStableHashing)
        #expect(call.sdk == nil)
        #expect(call.files.count == 1)
        #expect(call.files.first?.name == "Example.swift")
        let cost: Cost
        let extra: UInt64 = trial < 2 ? 10000 : 0
        switch call.executable {
        case absolute("sift"):
            #expect(call.arguments == ["fix", "--"])
            #expect(call.files.first?.source == before)
            #expect(call.configuration == nil)
            trials += 1
            cost = Cost(wallNS: 18 + UInt64(trial) + extra, cpuUS: 30 + extra, peakBytes: 50 + extra)
        case absolute("format"):
            #expect(call.arguments == ["--quiet", "--cache", "ignore", "--config", "options.swiftformat",
                                       "--rules", "spaceAroundOperators", "--swift-version", "6.0"])
            #expect(call.configuration?.name == "options.swiftformat")
            #expect(call.configuration?.source == Data())
            #expect(call.files.first?.source == before)
            cost = Cost(wallNS: 15 + extra, cpuUS: 40 + extra, peakBytes: 80 + extra)
        case absolute("lint"):
            #expect(call.arguments == ["lint", "--config", "options.yml", "--quiet", "--only-rule",
                                       "duplicate_imports", "--no-cache", "--reporter", "xcode"])
            #expect(call.configuration?.name == "options.yml")
            #expect(call.configuration?.source == Data("{}".utf8))
            #expect(call.files.first?.source == after)
            cost = Cost(wallNS: 35 + extra, cpuUS: 27 + extra, peakBytes: 70 + extra)
        default: throw UnexpectedCall()
        }
        return output(after, cost)
    }
    let (code, json) = try Benchmark(runner: host).run(arguments + ["combined/single"])
    let report = try JSONDecoder().decode(Results.self, from: json)
    #expect(code == 0)
    #expect(report.warmups == 2)
    #expect(report.trials == 11)
    #expect(trials == 13)
    #expect(sequence.count == 39)
    let pair = ["sift", "format", "lint", "format", "lint", "sift"].map(absolute)
    #expect(sequence == Array(repeating: pair, count: 6).flatMap { $0 } + pair.prefix(3))
    let row = try #require(report.results.first)
    #expect(report.results.count == 1)
    #expect(row.key == "combined/single")
    #expect(row.files == 1)
    #expect(row.bindingsPerFile == 16)
    #expect(row.inputBytes == 318)
    #expect(row.differences.isEmpty)
    #expect(row.referenceOverSift == 2)
    #expect(row.sift.samples.count == 11)
    #expect(row.sift.samples.first == Cost(wallNS: 20, cpuUS: 30, peakBytes: 50))
    #expect(row.sift.samples.last == Cost(wallNS: 30, cpuUS: 30, peakBytes: 50))
    #expect(row.sift.medianWallNS == 25)
    #expect(row.sift.p95WallNS == 30)
    #expect(row.sift.medianCPUUS == 30)
    #expect(row.sift.maximumPeakBytes == 50)
    #expect(row.reference.samples == Array(repeating: Cost(wallNS: 50, cpuUS: 67, peakBytes: 80), count: 11))
    #expect(row.reference.medianWallNS == 50)
    #expect(row.reference.maximumPeakBytes == 80)
    #expect(row.reference.p95CPUUS == 67)
}

@Test func anyMismatchingTrialSuppressesTheRatioIncludingWarmups() throws {
    let clean = example(" = ")
    let cost = Cost(wallNS: 101, cpuUS: 3, peakBytes: 401)
    for index in [0, 1, 2, 12] {
        for failure in ["bytes", "status", "stdout", "stderr", "none"] {
            var calls = 0
            let host = TrialHost { request in
                let bad = calls / 2 == index && request.executable == absolute("sift")
                calls += 1
                #expect(request.files.first?.source == clean)
                if request.executable == absolute("sift") { #expect(request.arguments == ["check", "--"]) }
                if bad {
                    switch failure {
                    case "bytes": return output(clean + Data([0]), cost)
                    case "status": return output(clean, cost, status: 2)
                    case "stdout": return output(clean, cost, out: "x")
                    case "stderr": return output(clean, cost, err: "x")
                    default: break
                    }
                }
                return output(clean, cost)
            }
            let (code, json) = try Benchmark(runner: host).run(arguments + ["lint/single"])
            let row = try #require(try JSONDecoder().decode(Results.self, from: json).results.first)
            #expect(calls == 26)
            #expect(row.inputBytes == 350)
            if failure == "none" {
                #expect(code == 0)
                #expect(row.differences.isEmpty)
                #expect(row.referenceOverSift == 1)
            } else {
                #expect(code == 1)
                #expect(row.referenceOverSift == nil)
                #expect(row.differences.count == 1)
                let issue = try #require(row.differences.first)
                #expect(issue.trial == index)
                #expect(issue.tool == "sift")
                #expect(issue.status == (failure == "status" ? 2 : 0))
                #expect(issue.bytesMatch == (failure != "bytes"))
                #expect(issue.streamsMatch == (failure != "stdout" && failure != "stderr"))
            }
        }
    }
}

@Test func layoutMatrixIncludesNestedNamesAndLargeFilesWithoutStateLeakage() throws {
    #expect(Workload.all.map(\.key) == [
        "lint/single", "format/single", "combined/single", "diagnostics/single",
        "lint/workspace", "format/workspace", "combined/workspace",
        "lint/dense", "format/dense", "combined/dense"
    ])
    let work = Workload(job: .format, layout: .workspace)
    let first = work.sources(formatted: false)
    let after = work.sources(formatted: true)
    let call = work.invocation(.format(absolute("formatter")), sources: first)
    #expect(first.count == 64)
    #expect(after.count == 64)
    #expect(Set(call.files.map(\.name)).count == 64)
    #expect(call.files.first?.name == "Package 0/Sources/Target 0/Résumé 0.swift")
    #expect(call.files.last?.name == "Package 3/Sources/Target 0/Résumé 63.swift")
    #expect(call.files.last?.source.suffix(20) == Data("let value63Line31=31\n".utf8).suffix(20))
    #expect(after.last?.suffix(22) == Data("let value63Line31 = 31\n".utf8).suffix(22))
    let dense = Workload(job: .lint, layout: .dense)
    let files = dense.sources(formatted: false)
    #expect(files.count == 8)
    #expect(dense.invocation(.sift(absolute("sift")), sources: files).files.last?.name == "Sources/Utilities/Part7.swift")
    #expect(files.last?.suffix(24) == Data("let value7Line999 = 999\n".utf8).suffix(24))
    #expect(dense.sources(formatted: true) == files)
    #expect(work.sources(formatted: false) == first)
}

@Test func diagnosedSourcesRequireTheExactXcodeMessageAndSuccessfulStatus() throws {
    let cost = Cost(wallNS: 10, cpuUS: 3, peakBytes: 70)
    let issue = ":2:1: warning: Duplicate Imports Violation: Imports should be unique (duplicate_imports)\n"
    let before = Data("import Foundation\n".utf8) + example(" = ")
    for incorrect in [false, true, false] {
        let host = TrialHost { request in
            #expect(request.files.first?.source == before)
            if incorrect && request.executable == absolute("sift") {
                return output(before, cost, status: 1, err: absolute("trial/Example.swift") + issue)
            }
            let path = request.executable == absolute("sift") ? "trial" : "alias"
            return output(before, cost, out: absolute(path + "/Example.swift") + issue)
        }
        let (code, json) = try Benchmark(runner: host).run(arguments + ["diagnostics/single"])
        let result = try #require(try JSONDecoder().decode(Results.self, from: json).results.first)
        #expect(code == (incorrect ? 1 : 0))
        #expect(result.referenceOverSift == (incorrect ? nil : 1))
        #expect(result.differences.count == (incorrect ? 13 : 0))
    }
    let work = Workload(job: .diagnostics, layout: .single)
    let command = absolute("trial/Example.swift") + issue
    for index in 0..<128 {
        let displaced = command.replacingOccurrences(of: ":2:1:", with: ":2:\(index + 2):")
        #expect(!work.matchesOutput(output(before, cost, out: displaced)))
        #expect(work.matchesOutput(output(before, cost, out: command)))
        #expect(!work.matchesOutput(output(before, cost, out: command + "\n")))
    }
}

@Test func referenceErrorsStayVisibleAndTheLinterGetsTheRealFormatterOutput() throws {
    let after = example(" = ")
    let wrong = Data("different".utf8)
    let cost = Cost(wallNS: 100, cpuUS: 8, peakBytes: 80)
    var lintCount = 0
    let host = TrialHost { request in
        if request.executable == absolute("lint") {
            lintCount += 1
            #expect(request.files.first?.source == wrong)
        }
        return output(request.executable == absolute("format") ? wrong : after, cost)
    }
    let (code, json) = try Benchmark(runner: host).run(arguments + ["combined/single"])
    let record = try #require(try JSONDecoder().decode(Results.self, from: json).results.first)
    #expect(code == 1)
    #expect(record.referenceOverSift == nil)
    #expect(lintCount == 13)
    #expect(record.differences.count == 13)
    #expect(record.differences.allSatisfy { $0.tool == "swiftformat" })
}

@Test func statisticsUseIndependentSortedRanksAndRejectIncompleteSamples() throws {
    let series = (1...21).map { value in
        Cost(wallNS: UInt64(value), cpuUS: UInt64(22 - value) * 2, peakBytes: UInt64(100 + value))
    }
    let summary = try Statistics(Array(series.reversed()))
    #expect(summary.medianWallNS == 11)
    #expect(summary.medianCPUUS == 22)
    #expect(summary.p95WallNS == 20)
    #expect(summary.p95CPUUS == 40)
    #expect(summary.maximumPeakBytes == 121)
    let sample = Cost(wallNS: 5, cpuUS: 3, peakBytes: 7)
    for values in [[], [sample, sample], [Cost(wallNS: 0, cpuUS: 1, peakBytes: 1)],
                   [Cost(wallNS: 1, cpuUS: 1, peakBytes: 0)]] {
        #expect(throws: (any Error).self) { try Statistics(values) }
    }
    for invalid in [Cost(wallNS: .max, cpuUS: 1, peakBytes: 1), Cost(wallNS: 1, cpuUS: .max, peakBytes: 1)] {
        #expect(throws: (any Error).self) { try sample.followed(by: invalid) }
    }
    #expect(try sample.followed(by: Cost(wallNS: 3, cpuUS: 2, peakBytes: 8))
        == Cost(wallNS: 8, cpuUS: 5, peakBytes: 8))
}

@Test func invalidArgumentsAndMissingFilesCannotProduceRatios() throws {
    var calls = 0
    let host = TrialHost { _ in
        calls += 1
        return Observation(status: 0, output: Data(), errors: Data(), files: [], paths: [], aliases: [],
                           cost: Cost(wallNS: 5, cpuUS: 3, peakBytes: 1))
    }
    let trial = Benchmark(runner: host)
    for args in [[], ["benchmark"], Array(arguments.dropLast()), arguments + ["bogus"],
                 arguments + ["format/single", "extra"], ["benchmark", "sift", "lint", "format"]] {
        #expect(throws: (any Error).self) { try trial.run(args) }
        #expect(calls == 0)
    }
    #expect(throws: Tool.Failure.self) { try trial.run(arguments) }
    #expect(calls == 1)
    let broken = Benchmark(runner: TrialHost { _ in throw UnexpectedCall() })
    #expect(throws: UnexpectedCall.self) { try broken.run(arguments + ["format/single"]) }
}

@Test func separateStableHomesAreCreatedOnceAndCleanedOnPartialFailure() throws {
    let tools = ["a", "b", "c"].map(absolute)
    var events: [String] = []
    let homes = try Workspace.homes(for: tools, directory: "session") { name in events.append(name) }
    #expect(events == ["session/tool0", "session/tool1", "session/tool2"])
    #expect(homes == [absolute("a"): "session/tool0", absolute("b"): "session/tool1", absolute("c"): "session/tool2"])
    for invalid in [[], ["a", "b", "a"]] {
        #expect(throws: (any Error).self) {
            try Workspace.homes(for: invalid, directory: "session") { _ in events.append("wrong") }
        }
        #expect(events.count == 3)
    }
    events = []
    #expect(throws: UnexpectedCall.self) {
        try Workspace.withDirectory(create: { events.append("root") }, remove: { events.append("remove") }) {
            try Workspace.homes(for: tools, directory: "root") { name in
                if name == "root/tool1" { throw UnexpectedCall() }
                events.append(name)
            }
        }
    }
    #expect(events == ["root", "root/tool0", "remove"])
}

@Test func oneIncompleteCommandInvalidatesACombinedTiming() throws {
    for invalid in [Cost(wallNS: 0, cpuUS: 1, peakBytes: 1), Cost(wallNS: 1, cpuUS: 1, peakBytes: 0)] {
        let host = TrialHost { request in
            let valid = Cost(wallNS: 20, cpuUS: 10, peakBytes: 30)
            return output(example(" = "), request.executable == absolute("format") ? invalid : valid)
        }
        #expect(throws: Tool.Failure.self) { try Benchmark(runner: host).run(arguments + ["combined/single"]) }
    }
}

@Test func fullMatrixKeepsGoodAndBadMeasurementsSeparate() throws {
    var sizes: [Int: Int] = [:]
    let host = TrialHost { request in
        sizes[request.files.count, default: 0] += 1
        let data = request.files.map { file in
            Data(String(decoding: file.source, as: UTF8.self).replacingOccurrences(of: "(?<=[0-9])=(?=[0-9])",
                  with: " = ", options: .regularExpression).utf8)
        }
        let paths = request.files.map { absolute("trial/" + $0.name) }
        let cost = Cost(wallNS: 10, cpuUS: 1, peakBytes: 30)
        return Observation(status: 0, output: Data(), errors: Data(), files: data,
                           paths: paths, aliases: paths, cost: cost)
    }
    let (code, json) = try Benchmark(runner: host).run(arguments)
    let rows = try JSONDecoder().decode(Results.self, from: json).results
    #expect(code == 1)
    #expect(sizes == [1: 117, 64: 91, 8: 91])
    #expect(rows.map(\.key) == [
        "lint/single", "format/single", "combined/single", "diagnostics/single",
        "lint/workspace", "format/workspace", "combined/workspace",
        "lint/dense", "format/dense", "combined/dense"
    ])
    #expect(rows.map(\.referenceOverSift) == [1, 1, 2, nil, 1, 1, 2, 1, 1, 2])
    #expect(rows.flatMap(\.differences).count == 26)
    #expect(rows.map(\.inputBytes) == [350, 318, 318, 368, 46656, 42560, 42560, 190384, 174384, 174384])
}
