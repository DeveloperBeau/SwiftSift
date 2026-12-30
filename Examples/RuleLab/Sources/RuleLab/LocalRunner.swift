import Catalog
import Foundation
import Measurement

/// Launches explicitly selected local tools against private copies of the samples.
struct LocalRunner: BenchmarkHosting {
    let files: FileManager
    let root: URL
    let environment: [String: String]
    let newName: () -> String
    let homes: [String: String]

    func withHomes<Result>(for executables: [String], run: (any Running) throws -> Result) throws -> Result {
        let folder = root.appendingPathComponent(newName(), isDirectory: true)
        return try Workspace.withDirectory(create: {
            try files.createDirectory(at: folder, withIntermediateDirectories: false,
                                      attributes: [.posixPermissions: 0o700])
        }, remove: {
            try files.removeItem(at: folder)
        }, execute: {
            let names = try Workspace.homes(for: executables, directory: folder.path) { name in
                try files.createDirectory(atPath: name, withIntermediateDirectories: false,
                                          attributes: [.posixPermissions: 0o700])
            }
            return try run(LocalRunner(files: files, root: root, environment: environment,
                                       newName: newName, homes: names))
        })
    }

    func executableBytes(at path: String) throws -> UInt64 {
        guard path.hasPrefix("/"), !path.utf8.contains(0), files.isExecutableFile(atPath: path)
        else { throw Failure.executable }
        let target = URL(fileURLWithPath: path).resolvingSymlinksInPath()
        let attributes = try files.attributesOfItem(atPath: target.path)
        guard attributes[.type] as? FileAttributeType == .typeRegular,
              let length = attributes[.size] as? NSNumber, length.uint64Value > 0
        else { throw Failure.executable }
        return length.uint64Value
    }

    func run(_ request: Invocation) throws -> Observation {
        if let sdk = request.sdk {
            var directory: ObjCBool = false
            guard files.fileExists(atPath: sdk, isDirectory: &directory), directory.boolValue
            else { throw Failure.sdk }
        }
        let folder = root.appendingPathComponent(newName(), isDirectory: true)
        return try request.inWorkspace(create: {
            try files.createDirectory(at: folder, withIntermediateDirectories: false,
                                      attributes: [.posixPermissions: 0o700])
        }, remove: {
            try files.removeItem(at: folder)
        }, execute: {
            try execute(request, in: folder)
        })
    }

    private func execute(_ request: Invocation, in folder: URL) throws -> Observation {
        let workspace = folder.resolvingSymlinksInPath()
        var inputs: [URL] = []
        for file in request.files {
            let path = workspace.appendingPathComponent(file.name)
            try files.createDirectory(at: path.deletingLastPathComponent(),
                                      withIntermediateDirectories: true)
            try file.source.write(to: path, options: .withoutOverwriting)
            inputs.append(path)
        }
        if let config = request.configuration {
            try config.source.write(to: workspace.appendingPathComponent(config.name),
                                    options: .withoutOverwriting)
        }
        if let commands = try request.compileCommands(directory: workspace.path) {
            try commands.write(to: workspace.appendingPathComponent("commands.json"),
                               options: .withoutOverwriting)
        }
        let paths = inputs.map(\.path)
        let aliases = try inputs.map { url -> String in
            guard let path = realpath(url.path, nil) else { throw Failure.input }
            defer { free(path) }
            return String(cString: path)
        }
        let parameters = [request.executable] + request.arguments + paths
        let variables = request.environment(from: environment, directory: workspace.path, homes: homes)
        var arguments = parameters.map { strdup($0) }
        var settings = variables.map { strdup($0) }
        defer {
            arguments.forEach { free($0) }
            settings.forEach { free($0) }
        }
        guard !arguments.contains(where: { $0 == nil }), !settings.contains(where: { $0 == nil })
        else { throw Failure.allocation }
        arguments.append(nil)
        settings.append(nil)
        var sample = Sample()
        let limit = Request.candidateLimit
        let output = UnsafeMutablePointer<UInt8>.allocate(capacity: limit)
        let errors = UnsafeMutablePointer<UInt8>.allocate(capacity: limit)
        defer {
            output.deallocate()
            errors.deallocate()
        }
        let code = measure(&arguments, &settings, workspace.path, output, errors, limit, 30_000, &sample)
        guard code == 0 else { throw Failure.process(request.executable, code) }
        let revised = try inputs.map { path in
            let attributes = try files.attributesOfItem(atPath: path.path)
            guard attributes[.type] as? FileAttributeType == .typeRegular else { throw Failure.input }
            let handle = try FileHandle(forReadingFrom: path)
            defer { try? handle.close() }
            return try Request.readCandidate { try handle.read(upToCount: $0) }
        }
        return Observation(
            status: sample.status, output: Data(bytes: output, count: sample.outputCount),
            errors: Data(bytes: errors, count: sample.errorCount), files: revised,
            paths: paths, aliases: aliases,
            cost: Cost(wallNS: sample.wallNS, cpuUS: sample.cpuUS, peakBytes: sample.peakBytes)
        )
    }

    private enum Failure: Error {
        case sdk
        case input
        case executable
        case allocation
        case process(String, Int32)
    }
}
