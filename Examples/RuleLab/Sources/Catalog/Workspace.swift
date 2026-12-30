/// The lifetime of an owned temporary directory, including its optional per-tool homes.
package struct Workspace {
    /// Release only what was created and propagate cleanup failures.
    package static func withDirectory<Result>(
        create: () throws -> Void, remove: () throws -> Void, execute: () throws -> Result
    ) throws -> Result {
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

    /// Assign a separate numbered subdirectory to each executable in stable argument order.
    package static func homes(for executables: [String], directory: String,
                              create: (String) throws -> Void) throws -> [String: String] {
        guard !executables.isEmpty, Set(executables).count == executables.count
        else { throw RuleCatalog.Failure.usage }
        var homes: [String: String] = [:]
        for (number, executable) in executables.enumerated() {
            let name = directory + "/tool" + String(number)
            try create(name)
            homes[executable] = name
        }
        return homes
    }
}
