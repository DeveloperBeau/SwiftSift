import Foundation

/// Measures repeatable file sets with a fresh invocation per command.
package struct Benchmark {
    let runner: any BenchmarkHosting

    /// Require a process boundary for the measured tools.
    package init(runner: any BenchmarkHosting) {
        self.runner = runner
    }

    /// Execute the full matrix or one named workload and emit ordered JSON results.
    package func run(_ arguments: [String]) throws -> (Int32, Data) {
        guard (4...5).contains(arguments.count), arguments.first == "benchmark",
              arguments[1...3].allSatisfy({ $0.hasPrefix("/") && !$0.utf8.contains(0) })
        else { throw RuleCatalog.Failure.usage }
        let selection = Workload.all.filter { arguments.count == 4 || arguments[4] == $0.key }
        guard !selection.isEmpty else { throw RuleCatalog.Failure.usage }
        let sift = Tool.sift(arguments[1])
        let lint = Tool.lint(arguments[2])
        let format = Tool.format(arguments[3])
        return try runner.withHomes(for: [sift.path, lint.path, format.path]) { host in
            try measure(selection, sift: sift, lint: lint, format: format, host: host)
        }
    }

    private func measure(_ selection: [Workload], sift: Tool, lint: Tool, format: Tool,
                         host: any Running) throws -> (Int32, Data) {
        let tools = try [sift, lint, format].map { try $0.identify(using: host) }
        let warmups = 2
        let trials = 11
        let rows = try selection.map { workload in
            let reference: [Tool]
            switch workload.job {
            case .lint, .diagnostics: reference = [lint]
            case .format: reference = [format]
            case .combined: reference = [format, lint]
            }
            return try compare(workload, host: host, sift: sift, reference: reference, warmups: warmups, trials: trials)
        }
        let summary = Report(tools: tools, warmups: warmups, trials: trials, results: rows)
        let complete = rows.allSatisfy { $0.differences.isEmpty }
        return (complete ? 0 : 1, try encoded(summary) + Data([10]))
    }

    private func compare(_ workload: Workload, host: any Running, sift: Tool, reference: [Tool],
                         warmups: Int, trials: Int) throws -> Comparison {
        let before = workload.sources(formatted: false)
        let expected = workload.sources(formatted: true)
        var native: [Cost] = []
        var baseline: [Cost] = []
        var differences: [Difference] = []
        for trial in 0..<(warmups + trials) {
            let order = trial.isMultiple(of: 2) ? [[sift], reference] : [reference, [sift]]
            for sequence in order {
                var sources = before
                var cost: Cost?
                for tool in sequence {
                    let observation = try host.run(workload.invocation(tool, sources: sources))
                    guard observation.files.count == before.count, observation.paths.count == before.count,
                          observation.aliases.count == before.count, observation.cost.wallNS > 0,
                          observation.cost.peakBytes > 0
                    else { throw Tool.Failure.incomplete(workload.key) }
                    let bytesMatch = observation.files == expected
                    let streamsMatch = workload.matchesOutput(observation)
                    if observation.status != 0 || !bytesMatch || !streamsMatch {
                        differences.append(Difference(
                            trial: trial, tool: tool.label, status: observation.status,
                            bytesMatch: bytesMatch, streamsMatch: streamsMatch
                        ))
                    }
                    sources = observation.files
                    cost = try cost?.followed(by: observation.cost) ?? observation.cost
                }
                guard let cost else { throw Tool.Failure.incomplete(workload.key) }
                if trial >= warmups {
                    if sequence == [sift] { native.append(cost) }
                    else { baseline.append(cost) }
                }
            }
        }
        let candidate = try Statistics(native)
        let referenceStats = try Statistics(baseline)
        let ratio = differences.isEmpty ? Double(referenceStats.medianWallNS) / Double(candidate.medianWallNS) : nil
        return Comparison(key: workload.key, files: before.count, bindingsPerFile: workload.layout.lines,
                          inputBytes: before.reduce(0) { $0 + $1.count }, sift: candidate,
                          reference: referenceStats, differences: differences, referenceOverSift: ratio)
    }

    private struct Report: Encodable {
        let tools: [Tool.Identity]
        let warmups: Int
        let trials: Int
        let results: [Comparison]
    }

    private struct Comparison: Encodable {
        let key: String
        let files: Int
        let bindingsPerFile: Int
        let inputBytes: Int
        let sift: Statistics
        let reference: Statistics
        let differences: [Difference]
        let referenceOverSift: Double?
    }

    private struct Difference: Encodable {
        let trial: Int
        let tool: String
        let status: Int32
        let bytesMatch: Bool
        let streamsMatch: Bool
    }
}
