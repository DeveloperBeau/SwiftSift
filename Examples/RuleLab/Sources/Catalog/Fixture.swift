import Foundation

/// An isolated rule, its independent clean control and the reference observations.
package struct Fixture: Decodable, Sendable {
    let family: String
    let rule: String
    let name: String
    let filename: String
    let input: String
    let control: String
    let fixed: String?
    let analyzer: Bool
    let alias: Bool
    let correctable: Bool
    let enabled: Bool
    let sourceKit: Bool
    let diagnostics: [[String: Value]]
    let options: [String: Value]
    let status: Int32

    /// The reference family and identifier, including deprecated spellings.
    package var identifier: String { "\(family)/\(rule)" }

    /// The bytes after fixing the triggering input once.
    package var correction: String { family == "format" ? control : fixed ?? input }

    /// The identifier, settings and capabilities from the independent rule listing.
    var inventoryLine: String? {
        guard case .text(let reported)? = diagnostics.first?["rule_id"],
              !reported.isEmpty, !input.utf8.elementsEqual(control.utf8),
              filename == (rule == "file_name_no_space" ? "Bad Name.swift" : "Test.swift"),
              alias || (rule == "custom_rules" ? options[reported] != nil : reported == rule),
              !alias || (!enabled && family == "format"),
              diagnostics.allSatisfy({ isValid($0, reported: reported) }),
              (family == "lint" || family == "format"),
              correctable == !correction.utf8.elementsEqual(input.utf8),
              (fixed != nil) == (family == "lint" && correctable),
              !analyzer || sourceKit,
              family == "lint" || (correctable && !analyzer && !sourceKit),
              status == expectedStatus, name == translatedName else { return nil }

        let flags = [correctable, analyzer, sourceKit].map { $0 ? "yes" : "no" }
        let state = alias ? "deprecated" : (enabled ? "yes" : "no")
        guard let settings = try? encoded(options) else { return nil }
        return ([identifier, state] + flags + [reported, String(decoding: settings, as: UTF8.self)])
            .joined(separator: " ")
    }

    private var translatedName: String {
        let parts = rule.components(separatedBy: "_")
        return parts[0] + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
    }

    private var expectedStatus: Int32 {
        if family == "format" { return 1 }
        return diagnostics.contains { $0["severity"] == .text("Error") } ? 2 : 0
    }

    private func isValid(_ fields: [String: Value], reported: String) -> Bool {
        guard fields["rule_id"] == .text(reported),
              case .integer(let line)? = fields["line"], line > 0,
              case .text(let reason)? = fields["reason"], !reason.isEmpty else { return false }
        if family == "format" { return fields.count == 3 }
        guard fields.count == 6, case .text(let type)? = fields["type"], !type.isEmpty,
              fields["severity"] == .text("Warning") || fields["severity"] == .text("Error")
        else { return false }
        if case .integer(let column)? = fields["character"] { return column > 0 }
        return fields["character"] == .null
    }

    /// Check all fields in order after removing the known source path at the process boundary.
    package func matchesDiagnostics(_ data: Data, isControl: Bool) throws -> Bool {
        let received = try JSONDecoder().decode([[String: Value]].self, from: data)
        return try encoded(received) == encoded(isControl ? [] : diagnostics)
    }

    /// Check the exact UTF-8 bytes, including line endings and the absence of a final newline.
    package func matchesFix(_ data: Data, isControl: Bool) -> Bool {
        data.elementsEqual((isControl ? control : correction).utf8)
    }
}

/// Encode records with a stable key order for inspection and byte comparison.
func encoded(_ value: some Encodable) throws -> Data {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
    return try encoder.encode(value)
}
