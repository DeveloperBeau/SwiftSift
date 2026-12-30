import Foundation

/// A repeatable source layout and one operation shared by both sides.
struct Workload {
    enum Job: String, CaseIterable {
        case lint, format, combined, diagnostics
    }

    enum Layout: String, CaseIterable {
        case single, workspace, dense

        var fileCount: Int {
            switch self {
            case .single: 1
            case .workspace: 64
            case .dense: 8
            }
        }

        var lines: Int {
            switch self {
            case .single: 16
            case .workspace: 32
            case .dense: 1000
            }
        }

        func fileName(at index: Int) -> String {
            switch self {
            case .single: "Example.swift"
            case .workspace: "Package \(index % 5)/Sources/Target \(index % 3)/Résumé \(index).swift"
            case .dense: "Sources/Utilities/Part\(index).swift"
            }
        }
    }

    let job: Job
    let layout: Layout

    var key: String { job.rawValue + "/" + layout.rawValue }
    var isWriting: Bool { job == .format || job == .combined }

    static var all: [Workload] {
        Layout.allCases.flatMap { layout in
            Job.allCases.filter { $0 != .diagnostics || layout == .single }
                .map { Workload(job: $0, layout: layout) }
        }
    }

    func sources(formatted: Bool) -> [Data] {
        let gap = formatted || !isWriting ? " = " : "="
        return (0..<layout.fileCount).map { index in
            var text = "import Foundation\n"
            if job == .diagnostics { text += "import Foundation\n" }
            for line in 0..<layout.lines {
                text += "let value\(index)Line\(line)\(gap)\(line)\n"
            }
            return Data(text.utf8)
        }
    }

    func matchesOutput(_ observation: Observation) -> Bool {
        guard observation.errors.isEmpty else { return false }
        guard job == .diagnostics else { return observation.output.isEmpty }
        guard let path = observation.paths.first, let alias = observation.aliases.first,
              !path.isEmpty, !alias.isEmpty else { return false }
        let warning = ":2:1: warning: Duplicate Imports Violation: Imports should be unique (duplicate_imports)\n"
        return [path, alias].contains { observation.output == Data(($0 + warning).utf8) }
    }

    func invocation(_ tool: Tool, sources: [Data]) -> Invocation {
        let files = sources.enumerated().map { (layout.fileName(at: $0.offset), $0.element) }
        let config: (String, Data)?
        let flags: [String]
        switch tool {
        case .sift:
            flags = [isWriting ? "fix" : "check", "--"]
            config = nil
        case .lint:
            flags = ["lint", "--config", "options.yml", "--quiet", "--only-rule", "duplicate_imports",
                     "--no-cache", "--reporter", "xcode"]
            config = ("options.yml", Data("{}".utf8))
        case .format:
            flags = ["--quiet", "--cache", "ignore", "--config", "options.swiftformat",
                     "--rules", "spaceAroundOperators", "--swift-version", "6.0"]
            config = ("options.swiftformat", Data())
        }
        return Invocation(executable: tool.path, arguments: flags, files: files, configuration: config,
                          usesStableHashing: false, sdk: nil)
    }
}
