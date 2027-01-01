import Foundation

/// A tool call on a fresh set of private files.
package struct Invocation {
    /// The caller-selected binary.
    package let executable: String
    /// The options before the list of file paths.
    package let arguments: [String]
    /// The relative file names and their exact contents.
    package let files: [(name: String, source: Data)]
    /// Configuration names and bytes supplied only to the selected tool.
    package let configuration: (name: String, source: Data)?
    /// Whether the isolated formatter audit needs stable dictionary iteration.
    let usesStableHashing: Bool
    /// The SDK used to construct a single-file compilation database.
    package let sdk: String?

    /// Validate the complete request before creating anything and clean up once on either path.
    package func inWorkspace<Result>(
        create: () throws -> Void, remove: () throws -> Void, execute: () throws -> Result
    ) throws -> Result {
        let names = files.map(\.name) + (configuration.map { [$0.name] } ?? [])
        guard executable.hasPrefix("/"), !executable.utf8.contains(0),
              !arguments.contains(where: { $0.utf8.contains(0) }),
              names.allSatisfy(Self.isRelative), Set(names).count == names.count,
              files.allSatisfy({ $0.source.count <= Request.candidateLimit }),
              (configuration?.source.count ?? 0) <= Request.candidateLimit,
              sdk.map({ $0.hasPrefix("/") && !$0.utf8.contains(0)
                  && files.count == 1 && !names.contains("commands.json") }) ?? true
        else { throw RuleCatalog.Failure.usage }

        try create()
        let result: Result
        do {
            result = try execute()
        } catch {
            try remove()
            throw error
        }
        try remove()
        return result
    }

    private static func isRelative(_ name: String) -> Bool {
        name.components(separatedBy: "/").allSatisfy {
            !$0.isEmpty && $0 != "." && $0 != ".." && !$0.utf8.contains(0)
        }
    }

    /// Build a compilation database for one analyzer input using the supplied SDK.
    package func compileCommands(directory: String) throws -> Data? {
        guard let sdk else { return nil }
        guard files.count == 1, let file = files.first else { throw RuleCatalog.Failure.usage }
        let source = directory + "/" + file.name
        let command: [String: Value] = [
            "file": .text(source), "directory": .text(directory),
            "arguments": .list(["-sdk", sdk, "-module-name", "RuleLab", source])
        ]
        return try encoded([command])
    }

    /// Retain tool discovery settings and place user files in the disposable directory.
    package func environment(from parent: [String: String], directory: String) -> [String] {
        var result = ["HOME=\(directory)", "TMPDIR=\(directory)", "LC_ALL=C"]
        if usesStableHashing { result.append("SWIFT_DETERMINISTIC_HASHING=1") }
        for key in ["PATH", "DEVELOPER_DIR", "TOOLCHAINS"] {
            if let value = parent[key] { result.append("\(key)=\(value)") }
        }
        return result
    }
}
