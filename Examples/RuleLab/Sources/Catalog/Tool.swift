import Foundation

/// An executable selected for one side of a comparison.
enum Tool: Equatable {
    case sift(String)
    case lint(String)
    case format(String)

    var path: String {
        switch self {
        case .sift(let path), .lint(let path), .format(let path): path
        }
    }

    var label: String {
        switch self {
        case .sift: "sift"
        case .lint: "swiftlint"
        case .format: "swiftformat"
        }
    }

    func identify(using runner: any Running) throws -> Identity {
        let size = try runner.executableBytes(at: path)
        let call = Invocation(executable: path, arguments: [label == "swiftlint" ? "version" : "--version"],
                              files: [], configuration: nil, usesStableHashing: false, sdk: nil)
        let result = try runner.run(call)
        guard size > 0, result.status == 0, result.errors.isEmpty,
              let output = String(data: result.output, encoding: .utf8), output.last == "\n"
        else { throw Failure.version(label) }
        let version = String(output.dropLast())
        switch self {
        case .lint: guard version == "0.65.1" else { throw Failure.version(label) }
        case .format: guard version == "0.64.8" else { throw Failure.version(label) }
        case .sift:
            guard version.hasPrefix("sift "), version.count > 5,
                  version.dropFirst(5).allSatisfy({ $0.isASCII && ($0.isLetter || $0.isNumber || ".-+".contains($0)) })
            else { throw Failure.version(label) }
        }
        return Identity(name: label, version: version, bytes: size)
    }

    struct Identity: Encodable {
        let name: String
        let version: String
        let bytes: UInt64
    }

    enum Failure: Error {
        case version(String)
        case options(String)
        case incomplete(String)
    }

    func invocation(for item: Fixture, source: Data, name: String, fix: Bool, sdk: String?) throws -> Invocation {
        let inputs = [(name, source)]
        switch self {
        case .sift:
            let family = item.analyzer ? "analyze" : item.family
            let selection = ["--rule", "\(family)/\(item.name)"]
            let flags = fix ? ["fix"] + selection : ["check"] + selection + ["--reporter", "json"]
            return Invocation(executable: path, arguments: flags + ["--"],
                              files: inputs, configuration: nil, usesStableHashing: false, sdk: nil)
        case .lint:
            var options: [String: Value] = [:]
            var flags = [item.analyzer ? "analyze" : "lint", "--config", "options.yml", "--quiet"]
            if item.rule == "custom_rules" {
                options = ["only_rules": .list([item.rule]), item.rule: .group(item.options)]
            } else {
                flags += ["--only-rule", item.rule]
                var settings = item.options
                if let extra = settings.removeValue(forKey: "alsoEnable") {
                    guard case .list(let identifiers) = extra else { throw Failure.options(item.identifier) }
                    for other in identifiers { flags += ["--only-rule", other] }
                }
                if !settings.isEmpty { options[item.rule] = .group(settings) }
            }
            if item.analyzer && sdk == nil { throw Failure.options(item.identifier) }
            flags += item.analyzer ? ["--compile-commands", "commands.json"] : ["--no-cache"]
            flags += fix ? ["--fix"] : ["--reporter", "json"]
            return Invocation(executable: path, arguments: flags, files: inputs,
                              configuration: ("options.yml", try encoded(options)),
                              usesStableHashing: false, sdk: item.analyzer ? sdk : nil)
        case .format:
            let names = ["swiftVersion": "swift-version", "languageMode": "language-mode",
                         "urlMacro": "url-macro", "funcAttributes": "func-attributes"]
            var flags = ["--quiet", "--cache", "ignore", "--config", "options.swiftformat",
                         "--rules", item.rule]
            for key in item.options.keys.sorted() {
                guard case .text(let value) = item.options[key] else { throw Failure.options(item.identifier) }
                flags += ["--" + (names[key] ?? key), value]
            }
            if !fix { flags += ["--lint", "--reporter", "json"] }
            return Invocation(executable: path, arguments: flags, files: inputs,
                              configuration: ("options.swiftformat", Data()), usesStableHashing: true, sdk: nil)
        }
    }
}
