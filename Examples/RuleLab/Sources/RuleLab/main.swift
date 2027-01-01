import Catalog
import Foundation

// Keep all host access at the executable boundary.
struct Console {
    let bundle: Bundle
    let input: FileHandle
    let output: FileHandle
    let errors: FileHandle
    let runner: any BenchmarkHosting

    func resource(_ name: String, extension suffix: String) throws -> Data {
        guard let url = bundle.url(forResource: name, withExtension: suffix)
        else { throw CocoaError(.fileNoSuchFile) }
        return try Data(contentsOf: url)
    }

    func execute(_ arguments: [String]) -> Int32 {
        do {
            let catalog = try RuleCatalog(
                cases: resource("Cases", extension: "json"),
                inventory: String(decoding: resource("Inventory", extension: "txt"), as: UTF8.self)
            )
            try catalog.verifyBaseline()
            if arguments.first == "benchmark" {
                let (code, report) = try Benchmark(runner: runner).run(arguments)
                try output.write(contentsOf: report)
                return code
            }
            if arguments.first == "auditSift" || arguments.first == "auditReferences" {
                let (code, report) = try Audit(catalog: catalog, runner: runner).run(arguments)
                try output.write(contentsOf: report)
                return code
            }
            let (code, bytes) = try Request(catalog: catalog).run(arguments) {
                try Request.readCandidate { try input.read(upToCount: $0) }
            }
            try output.write(contentsOf: bytes)
            if code == 1 {
                try errors.write(contentsOf: Data("Mismatch for \(arguments[1])\n".utf8))
            }
            return code
        } catch {
            try? errors.write(contentsOf: Data("RuleLab: \(error)\n".utf8))
            return 2
        }
    }
}

exit(Console(
    bundle: .module, input: .standardInput, output: .standardOutput, errors: .standardError,
    runner: LocalRunner(files: .default, root: FileManager.default.temporaryDirectory,
                        environment: ProcessInfo.processInfo.environment, newName: { UUID().uuidString }, homes: [:])
).execute(Array(CommandLine.arguments.dropFirst())))
