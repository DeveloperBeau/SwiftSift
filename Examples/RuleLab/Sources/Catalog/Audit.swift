import Foundation

/// Evaluates a candidate against the complete reference contract, including both clean and triggering sources.
package struct Audit {
    let catalog: RuleCatalog
    let runner: any Running

    /// Select the verified inputs and the boundary used to run external tools.
    package init(catalog: RuleCatalog, runner: any Running) {
        self.catalog = catalog
        self.runner = runner
    }

    /// Evaluate the current Sift commands or the versioned reference tools and encode the results.
    package func run(_ arguments: [String]) throws -> (Int32, Data) {
        let tools: [Tool]
        let sdk: String?
        let selected: String?
        switch arguments.first {
        case "auditSift" where (2...3).contains(arguments.count):
            tools = [.sift(arguments[1])]
            sdk = nil
            selected = arguments.count == 3 ? arguments[2] : nil
        case "auditReferences" where (4...5).contains(arguments.count):
            tools = [.lint(arguments[1]), .format(arguments[2])]
            sdk = arguments[3]
            selected = arguments.count == 5 ? arguments[4] : nil
        default: throw RuleCatalog.Failure.usage
        }
        let cases = catalog.fixtures.filter { selected == nil || selected == $0.identifier }
        guard !cases.isEmpty, tools.allSatisfy({ $0.path.hasPrefix("/") && !$0.path.utf8.contains(0) }),
              sdk.map({ $0.hasPrefix("/") && !$0.utf8.contains(0) }) ?? true
        else { throw RuleCatalog.Failure.usage }
        let identities = try tools.map { try $0.identify(using: runner) }
        var results: [AuditResult] = []
        for item in cases {
            let tool = tools[tools.count == 1 || item.family == "lint" ? 0 : 1]
            for control in [false, true] {
                let name = control ? "Test.swift" : item.filename
                let source = Data((control ? item.control : item.input).utf8)
                func invoke(_ data: Data, fix: Bool) throws -> Observation {
                    let request = try tool.invocation(for: item, source: data, name: name, fix: fix, sdk: sdk)
                    return try runner.run(request)
                }
                let check = try invoke(source, fix: false)
                let fix = try invoke(source, fix: true)
                guard let revision = fix.files.first else { throw Tool.Failure.incomplete(item.identifier) }
                let repeated = try invoke(revision, fix: true)
                results.append(try AuditResult(item: item, control: control, isSift: tools.count == 1,
                                               check: check, fix: fix, repeated: repeated))
            }
        }
        let failed = Set(results.filter { !$0.differences.isEmpty }.map(\.identifier))
        let report = Report(
            mode: arguments[0], tools: identities, pairs: cases.count,
            matchingPairs: cases.count - failed.count,
            differingSources: results.filter { !$0.differences.isEmpty }.count,
            failedSiftChecks: tools.count == 1 ? results.filter { $0.differences.contains(.failedCheck) }.count : nil,
            missedTriggers: results.filter { $0.differences.contains(.missing) }.count,
            requiredCorrections: results.filter(\.requiresChange).count,
            matchingCorrectionBytes: results.filter { $0.requiresChange && !$0.differences.contains(.correction) }.count,
            results: results
        )
        return (failed.isEmpty ? 0 : 1, try encoded(report) + Data([10]))
    }

    private struct Report: Encodable {
        let mode: String
        let tools: [Tool.Identity]
        let pairs: Int
        let matchingPairs: Int
        let differingSources: Int
        let failedSiftChecks: Int?
        let missedTriggers: Int
        let requiredCorrections: Int
        let matchingCorrectionBytes: Int
        let results: [AuditResult]
    }
}
