import Foundation

/// Evidence about one rule on one source. Costs describe the three observed processes.
struct AuditResult: Encodable {
    let identifier: String
    let control: Bool
    let expectedStatus: Int32
    let checkStatus: Int32
    let fixStatus: Int32
    let repeatStatus: Int32
    let checkCost: Cost
    let fixCost: Cost
    let repeatCost: Cost
    let requiresChange: Bool
    let changed: Bool
    let differences: [Difference]

    enum Difference: String, Encodable {
        case untestedSettings, checkWrote, checkStatus, failedCheck, missing, unexpected, diagnostics, wrongFile, checkErrors
        case fixStatus, fixOutput, correction, repeatStatus, repeatOutput, unstable
    }

    init(item: Fixture, control: Bool, isSift: Bool, check: Observation, fix: Observation,
         repeated: Observation) throws {
        for result in [check, fix, repeated] {
            guard result.files.count == 1, result.paths.count == 1, result.aliases.count == 1,
                  result.paths[0].hasPrefix("/"), result.aliases[0].hasPrefix("/")
            else { throw Tool.Failure.incomplete(item.identifier) }
        }
        identifier = item.identifier
        self.control = control
        expectedStatus = control ? 0 : item.status
        checkStatus = check.status
        fixStatus = fix.status
        repeatStatus = repeated.status
        checkCost = check.cost
        fixCost = fix.cost
        repeatCost = repeated.cost
        let source = Data((control ? item.control : item.input).utf8)
        requiresChange = !control && item.correctable
        changed = fix.files[0] != source
        var issues: [Difference] = []
        // A name alone cannot verify extra options or a compilation database.
        if isSift && (item.analyzer || !item.options.isEmpty
            && !(item.family == "format" && item.options == ["swiftVersion": .text("6.0")])) {
            issues.append(.untestedSettings)
        }
        let changedSource = check.files[0] != source
        let diagnosticIssue = try Self.diagnosticDifference(item, check, control)
        // An error-level lint finding and a failed command can both exit with status 2.
        let reportedError = expectedStatus == 2 && !changedSource && check.errors.isEmpty && diagnosticIssue == nil
        if changedSource { issues.append(.checkWrote) }
        if isSift && check.status == 2 && !reportedError { issues.append(.failedCheck) }
        if check.status != expectedStatus { issues.append(.checkStatus) }
        let message = Data("Source input did not pass lint check.\n".utf8)
        let expectedErrors = !control && item.family == "format" ? message : Data()
        if check.errors != expectedErrors { issues.append(.checkErrors) }
        if let diagnosticIssue { issues.append(diagnosticIssue) }
        if fix.status != 0 { issues.append(.fixStatus) }
        if !fix.output.isEmpty || !fix.errors.isEmpty { issues.append(.fixOutput) }
        if !item.matchesFix(fix.files[0], isControl: control) { issues.append(.correction) }
        if repeated.status != 0 { issues.append(.repeatStatus) }
        if !repeated.output.isEmpty || !repeated.errors.isEmpty { issues.append(.repeatOutput) }
        if repeated.files[0] != fix.files[0] { issues.append(.unstable) }
        differences = issues
    }

    private static func diagnosticDifference(_ item: Fixture, _ check: Observation,
                                             _ control: Bool) throws -> Difference? {
        if check.output.isEmpty {
            return check.errors.isEmpty && check.status == 0 && !control ? .missing : .diagnostics
        }
        guard var rows = try? JSONDecoder().decode([[String: Value]].self, from: check.output)
        else { return .diagnostics }
        for index in rows.indices {
            guard case .text(let file)? = rows[index].removeValue(forKey: "file"),
                  file.utf8.elementsEqual(check.paths[0].utf8) || file.utf8.elementsEqual(check.aliases[0].utf8)
            else { return .wrongFile }
        }
        if rows.isEmpty && !control { return .missing }
        if !rows.isEmpty && control { return .unexpected }
        return try item.matchesDiagnostics(encoded(rows), isControl: control) ? nil : .diagnostics
    }
}
