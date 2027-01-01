import Foundation

/// An inspection or comparison with a bounded candidate supplied by the caller.
package struct Request {
    let catalog: RuleCatalog

    /// Prepare a request against a verified collection.
    package init(catalog: RuleCatalog) {
        self.catalog = catalog
    }

    /// The maximum byte count of an individual source or output stream.
    package static let candidateLimit = 1_048_576

    /// Read at most one extra byte to distinguish a full candidate from an oversized one.
    package static func readCandidate(read: (Int) throws -> Data?) throws -> Data {
        let limit = candidateLimit
        var bytes = Data()
        while let part = try read(min(8192, limit + 1 - bytes.count)), !part.isEmpty {
            guard part.count <= limit - bytes.count else { throw RuleCatalog.Failure.candidateTooLarge }
            bytes.append(part)
        }
        return bytes
    }

    /// Return the command status and output without accessing the host.
    package func run(_ arguments: [String], input: () throws -> Data) throws -> (Int32, Data) {
        if arguments == ["list"] {
            return (0, Data(catalog.fixtures.map { $0.identifier + "\n" }.joined().utf8))
        }
        if arguments == ["verify"] {
            return (0, Data("Verified \(catalog.fixtures.count) fixture pairs\n".utf8))
        }
        guard arguments.count == 2,
              let item = catalog.fixtures.first(where: { $0.identifier == arguments[1] })
        else { throw RuleCatalog.Failure.usage }
        let action = arguments[0]
        switch action {
        case "input": return (0, Data(item.input.utf8))
        case "control": return (0, Data(item.control.utf8))
        case "fixed": return (0, Data(item.correction.utf8))
        case "diagnostics": return (0, try encoded(item.diagnostics))
        case "options": return (0, try encoded(item.options))
        case "status": return (0, Data("\(item.status)\n".utf8))
        case "expected":
            return item.family == "lint" ? (0, try encoded(item.diagnostics)) : (0, Data(item.control.utf8))
        case "compare", "compareControl", "compareFix", "compareControlFix",
             "compareDiagnostics", "compareControlDiagnostics":
            let control = action.hasPrefix("compareControl")
            let compareBytes = action.hasSuffix("Fix") ||
                (!action.hasSuffix("Diagnostics") && item.family == "format")
            let candidate = try input()
            let matches = compareBytes ? item.matchesFix(candidate, isControl: control)
                : try item.matchesDiagnostics(candidate, isControl: control)
            return (matches ? 0 : 1, Data())
        default: throw RuleCatalog.Failure.usage
        }
    }
}
