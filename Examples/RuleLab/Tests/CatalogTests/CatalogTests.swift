import Catalog
import Foundation
import Testing

private struct Samples {
    let lint = #"""
    {
        "family":"lint", "rule":"force_cast", "name":"forceCast", "filename":"Test.swift",
        "input":"NSNumber() as! Int\n", "control":"NSNumber() as? Int\n",
        "analyzer":false, "alias":false, "enabled":true, "sourceKit":false, "correctable":false,
        "diagnostics":[{"rule_id":"force_cast","line":1,"character":12,"severity":"Error",
            "reason":"Force casts should be avoided","type":"Force Cast"}],
        "options":{}, "status":2
    }
    """#
    let format = #"""
    {
        "family":"format", "rule":"linebreakAtEndOfFile", "name":"linebreakAtEndOfFile",
        "filename":"Test.swift", "input":"let x = 1", "control":"let x = 1\n",
        "analyzer":false, "alias":false, "enabled":true, "sourceKit":false, "correctable":true,
        "diagnostics":[{"line":1,"reason":"Add empty blank line at end of file.",
            "rule_id":"linebreakAtEndOfFile"}],
        "options":{"swiftVersion":"6.0"}, "status":1
    }
    """#
    let lintInventory = "lint/force_cast yes no no no force_cast {}"
    let formatInventory = #"format/linebreakAtEndOfFile yes yes no no linebreakAtEndOfFile {"swiftVersion":"6.0"}"#

    func catalog() throws -> RuleCatalog {
        try RuleCatalog(cases: Data("[\(lint),\(format)]".utf8),
                        inventory: formatInventory + "\n" + lintInventory)
    }
}

@Test func inventoryRejectsSubstitutionsAndSharedOmissions() throws {
    let samples = Samples()
    let valid = try samples.catalog()
    #expect(valid.fixtures.count == 2)
    #expect(throws: (any Error).self) { try valid.verifyBaseline() }
    for (cases, inventory) in [
        ("[]", ""),
        ("[\(samples.lint)]", samples.formatInventory),
        ("[\(samples.format)]", samples.formatInventory + "\n" + samples.lintInventory),
        ("[\(samples.lint),\(samples.lint)]", samples.lintInventory + "\n" + samples.lintInventory),
        ("[\(samples.format)]", samples.formatInventory.replacingOccurrences(of: "6.0", with: "5.9")),
        ("[\(samples.format)]", samples.formatInventory.replacingOccurrences(of: "yes", with: "no")),
        ("[\(samples.lint)]", "lint/force_cast yes no no no wrong {}")
    ] {
        #expect(throws: (any Error).self) { try RuleCatalog(cases: Data(cases.utf8), inventory: inventory) }
    }
}

@Test func invalidObservationsCannotBecomeTheBaseline() throws {
    let samples = Samples()
    for (old, new) in [
        ("forceCast", "forcecast"), ("Test.swift", "../Test.swift"),
        ("as? Int", "as! Int"), (#""status":2"#, #""status":0"#),
        (#""line":1"#, #""line":0"#), (#""character":12"#, #""character":-1"#),
        (#""reason":"Force casts should be avoided""#, #""reason":"""#),
        (#""type":"Force Cast""#, #""other":"Force Cast""#),
        (#""severity":"Error""#, #""severity":"Critical""#),
        (#""status":2"#, #""fixed":"fabricated","status":2"#),
        (#""options":{}"#, #""options":{"bad":false}"#)
    ] {
        let broken = samples.lint.replacingOccurrences(of: old, with: new)
        #expect(broken != samples.lint)
        #expect(throws: (any Error).self) {
            try RuleCatalog(cases: Data("[\(broken)]".utf8), inventory: samples.lintInventory)
        }
    }
}

@Test func comparisonDistinguishesReadOnlyLintFromARewrite() throws {
    let catalog = try #require(try? Samples().catalog())
    let request = Request(catalog: catalog)
    let lint = "lint/force_cast"
    let format = "format/linebreakAtEndOfFile"
    for (action, identifier, value) in [
        ("input", lint, "NSNumber() as! Int\n"), ("fixed", lint, "NSNumber() as! Int\n"),
        ("control", lint, "NSNumber() as? Int\n"), ("status", lint, "2\n"),
        ("options", format, #"{"swiftVersion":"6.0"}"#), ("status", format, "1\n"),
        ("fixed", format, "let x = 1\n"), ("expected", format, "let x = 1\n")
    ] {
        let (code, bytes) = try request.run([action, identifier]) { throw UnexpectedRead() }
        #expect(code == 0)
        #expect(bytes == Data(value.utf8))
    }
    let (code, output) = try request.run(["list"]) { throw UnexpectedRead() }
    #expect(code == 0)
    #expect(output == Data("lint/force_cast\nformat/linebreakAtEndOfFile\n".utf8))
    for arguments in [[], ["list", lint], ["input"], ["input", "format/force_cast"],
                      ["fixed", lint, "extra"], ["typo", lint], ["verify", "bogus"]] {
        #expect(throws: (any Error).self) { try request.run(arguments) { Data() } }
    }
}

private struct UnexpectedRead: Error {}

@Test func comparisonReadsOnceAndChecksEveryDiagnosticField() throws {
    let request = try Request(catalog: Samples().catalog())
    let lint = "lint/force_cast"
    let valid = #"[{"rule_id":"force_cast","type":"Force Cast","severity":"Error","line":1,"character":12,"reason":"Force casts should be avoided"}]"#
    var reads = 0
    func compare(_ action: String, _ candidate: String) throws -> Int32 {
        try request.run([action, lint]) {
            reads += 1
            return Data(candidate.utf8)
        }.0
    }
    let ordered = #"[{"character":12,"line":1,"reason":"Force casts should be avoided","rule_id":"force_cast","severity":"Error","type":"Force Cast"}]"#
    for action in ["diagnostics", "expected"] {
        let bytes = try request.run([action, lint]) { throw UnexpectedRead() }.1
        #expect(bytes == Data(ordered.utf8))
    }
    #expect(try compare("compare", valid) == 0)
    #expect(reads == 1)
    #expect(try compare("compareControl", valid) == 1)
    #expect(try compare("compareControl", "[]") == 0)
    #expect(try compare("compare", "[]") == 1)
    #expect(try compare("compareControlFix", "NSNumber() as? Int\n") == 0)
    #expect(try compare("compareFix", "NSNumber() as? Int\n") == 1)
    #expect(try compare("compareFix", "NSNumber() as! Int\n") == 0)
    #expect(reads == 7)
    for (old, new) in [("Error", "Warning"), ("Force Cast", "Force cast"),
                       ("avoided", "permitted"), ("force_cast", "other"),
                       (":12", ":11"), (":1,", ":2,"), (":12", ":null"),
                       ("{", #"{"extra":1,"#)] {
        #expect(try compare("compareDiagnostics", valid.replacingOccurrences(of: old, with: new)) == 1)
        #expect(try compare("compareDiagnostics", valid) == 0)
    }
    #expect(throws: DecodingError.self) { try compare("compare", "[true]") }
    #expect(throws: UnexpectedRead.self) {
        try request.run(["compare", lint]) { throw UnexpectedRead() }
    }
}

@Test func exactBytesRejectEveryTrailingByteAndPreserveLineEndings() throws {
    let request = try Request(catalog: Samples().catalog())
    let identifier = "format/linebreakAtEndOfFile"
    let correct = Data("let x = 1\n".utf8)
    let diagnostic = #"[{"line":1,"rule_id":"linebreakAtEndOfFile","reason":"Add empty blank line at end of file."}]"#
    func status(_ action: String, _ data: Data) throws -> Int32 {
        try request.run([action, identifier]) { data }.0
    }
    #expect(try status("compareDiagnostics", Data(diagnostic.utf8)) == 0)
    #expect(try status("compareControlDiagnostics", Data("[]".utf8)) == 0)
    #expect(try status("compareControlDiagnostics", Data(diagnostic.utf8)) == 1)
    #expect(try status("compare", Data("let x = 1\r\n".utf8)) == 1)
    #expect(try status("compare", Data("let x = 1".utf8)) == 1)
    for byte in UInt8.min...UInt8.max {
        #expect(try status("compareControl", correct + Data([byte])) == 1)
        #expect(try status("compare", correct) == 0)
    }
}

@Test func actualLintCorrectionDiffersFromBothSources() throws {
    let cases = #"""
    [{
      "family":"lint","rule":"sample","name":"sample","filename":"Test.swift",
      "correctable":true,"enabled":false,"analyzer":true,"sourceKit":true,"alias":false,
      "options":{"messages":["a","b"],"limits":{"warning":2}},"status":0,
      "input":"a b c","fixed":"a b","control":"other",
      "diagnostics":[
        {"rule_id":"sample","line":1,"character":null,"severity":"Warning","type":"Sample","reason":"First"},
        {"rule_id":"sample","line":1,"character":3,"severity":"Warning","type":"Sample","reason":"Second"}
      ]
    }]
    """#
    let inventory = #"lint/sample no yes yes yes sample {"limits":{"warning":2},"messages":["a","b"]}"#
    let catalog = try RuleCatalog(cases: Data(cases.utf8), inventory: inventory)
    let sample = try #require(catalog.fixtures.first)
    #expect(sample.matchesFix(Data("a b".utf8), isControl: false))
    #expect(!sample.matchesFix(Data("other".utf8), isControl: false))
    #expect(!sample.matchesFix(Data("a b c".utf8), isControl: false))
    #expect(sample.matchesFix(Data("other".utf8), isControl: true))
    let first = #"{"rule_id":"sample","line":1,"character":null,"severity":"Warning","type":"Sample","reason":"First"}"#
    let second = #"{"rule_id":"sample","line":1,"character":3,"severity":"Warning","type":"Sample","reason":"Second"}"#
    for (entries, expected) in [([first, second], true), ([second, first], false), ([first], false),
                                ([first, first], false), ([first, second, second], false)] {
        let bytes = Data(("[" + entries.joined(separator: ",") + "]").utf8)
        #expect(try sample.matchesDiagnostics(bytes, isControl: false) == expected)
    }
}

@Test func boundedReaderAcceptsExactLimitAndRejectsOneMoreByte() throws {
    var counts: [Int] = []
    let bytes = try #require(try? Request.readCandidate { limit in
        counts.append(limit)
        return limit == 1 ? nil : Data(repeating: 90, count: limit)
    })
    #expect(counts == Array(repeating: 8192, count: 128) + [1])
    #expect(bytes == Data(repeating: 90, count: 1_048_576))
    #expect(throws: (any Error).self) {
        try Request.readCandidate { Data(repeating: 90, count: $0) }
    }
    var chunks = [Data([0, 128]), Data([1]), Data(), Data([5])].makeIterator()
    let short = try Request.readCandidate { _ in chunks.next() }
    #expect(short == Data([0, 128, 1]))
    #expect(chunks.next() == Data([5]))
    #expect(throws: UnexpectedRead.self) {
        try Request.readCandidate { _ in throw UnexpectedRead() }
    }
}

@Test func generatedInventoryExercisesEveryBaselineCount() throws {
    let samples = Samples()
    var rows: [String] = []
    var lines: [String] = []
    for index in 0..<425 {
        let lint = index < 256
        let alias = index >= 417
        let analyzer = index < 5
        let kit = index < 12
        let fix = index < 94
        let name = "sample\(index)"
        if lint {
            let row = samples.lint
                .replacingOccurrences(of: "force_cast", with: name)
                .replacingOccurrences(of: "forceCast", with: name)
                .replacingOccurrences(of: #""analyzer":false"#, with: "\"analyzer\":\(analyzer)")
                .replacingOccurrences(of: #""sourceKit":false"#, with: "\"sourceKit\":\(kit)")
                .replacingOccurrences(of: #""correctable":false"#,
                    with: fix ? #""correctable":true,"fixed":"repaired""# : #""correctable":false"#)
            rows.append(row)
            lines.append("lint/\(name) yes \(fix ? "yes" : "no") \(analyzer ? "yes" : "no") \(kit ? "yes" : "no") \(name) {}")
        } else {
            var row = samples.format.replacingOccurrences(of: "linebreakAtEndOfFile", with: name)
            if alias {
                row = row.replacingOccurrences(of: #""alias":false"#, with: #""alias":true"#)
                    .replacingOccurrences(of: #""enabled":true"#, with: #""enabled":false"#)
            }
            rows.append(row)
            let state = alias ? "deprecated" : "yes"
            lines.append("format/\(name) \(state) yes no no \(name) " + #"{"swiftVersion":"6.0"}"#)
        }
    }
    func verify(_ rows: [String], _ lines: [String]) throws -> Data {
        let catalog = try RuleCatalog(cases: Data(("[" + rows.joined(separator: ",") + "]").utf8),
                                      inventory: lines.joined(separator: "\n"))
        try catalog.verifyBaseline()
        return try Request(catalog: catalog).run(["verify"]) { throw UnexpectedRead() }.1
    }
    #expect(try verify(rows, lines) == Data("Verified 425 fixture pairs\n".utf8))
    var fewer = rows
    var fewerLines = lines
    fewer.remove(at: 256)
    fewerLines.remove(at: 256)
    fewer[150] = rows[93].replacingOccurrences(of: "sample93", with: "other")
    fewerLines[150] = lines[93].replacingOccurrences(of: "sample93", with: "other")
    let reduced = try RuleCatalog(cases: Data(("[" + fewer.joined(separator: ",") + "]").utf8),
                                  inventory: fewerLines.joined(separator: "\n"))
    #expect(throws: (any Error).self) { try reduced.verifyBaseline() }
    var shifted = rows
    var shiftedLines = lines
    shifted[256] = rows[93].replacingOccurrences(of: "sample93", with: "extra")
    shiftedLines[256] = lines[93].replacingOccurrences(of: "sample93", with: "extra")
    let moved = try RuleCatalog(cases: Data(("[" + shifted.joined(separator: ",") + "]").utf8),
                                inventory: shiftedLines.joined(separator: "\n"))
    #expect(throws: (any Error).self) { try moved.verifyBaseline() }
    for (index, flag, prefix, replacement, field, value) in [
        (0, "analyzer", "yes yes yes yes", "yes yes no yes", "true", "false"),
        (8, "sourceKit", "yes yes no yes", "yes yes no no", "true", "false"),
        (424, "alias", "deprecated", "no", "true", "false"),
        (150, "correctable", "yes no no no", "yes yes no no", "false", #"true,"fixed":"repaired""#)
    ] {
        var broken = rows
        var listing = lines
        broken[index] = broken[index].replacingOccurrences(of: "\"\(flag)\":\(field)", with: "\"\(flag)\":\(value)")
        listing[index] = listing[index].replacingOccurrences(of: prefix, with: replacement)
        let small = try RuleCatalog(cases: Data("[\(broken[index])]".utf8), inventory: listing[index])
        #expect(small.fixtures.count == 1)
        #expect(throws: (any Error).self) { try verify(broken, listing) }
    }
}

@Test func metadataGuardsRejectContradictionsWithMatchingListings() throws {
    let sample = Samples()
    let lint = sample.lint
    let format = sample.format
    let usual = sample.lintInventory
    let wrongSeverity = lint.replacingOccurrences(of: "Error", with: "Critical")
        .replacingOccurrences(of: #""status":2"#, with: #""status":0"#)
    let sameBytes = lint.replacingOccurrences(of: #""status":2"#,
                                              with: #""fixed":"NSNumber() as! Int\n","status":2"#)
    let noChange = sameBytes.replacingOccurrences(of: #""correctable":false"#, with: #""correctable":true"#)
    let reported = lint.replacingOccurrences(of: #""rule_id":"force_cast""#, with: #""rule_id":"other""#)
    let deprecatedLint = lint.replacingOccurrences(of: #""alias":false"#, with: #""alias":true"#)
        .replacingOccurrences(of: #""enabled":true"#, with: #""enabled":false"#)
    let misconfiguredFormat = format.replacingOccurrences(of: #""sourceKit":false"#, with: #""sourceKit":true"#)
    let invalid = [
        (wrongSeverity, usual),
        (sameBytes, usual),
        (noChange, "lint/force_cast yes yes no no force_cast {}"),
        (reported, "lint/force_cast yes no no no other {}"),
        (deprecatedLint, "lint/force_cast deprecated no no no force_cast {}"),
        (lint.replacingOccurrences(of: #""analyzer":false"#, with: #""analyzer":true"#),
         "lint/force_cast yes no yes no force_cast {}"),
        (format.replacingOccurrences(of: #""alias":false"#, with: #""alias":true"#),
         sample.formatInventory.replacingOccurrences(of: "yes yes", with: "deprecated yes")),
        (misconfiguredFormat, sample.formatInventory.replacingOccurrences(of: "no no", with: "no yes")),
        (misconfiguredFormat.replacingOccurrences(of: #""analyzer":false"#, with: #""analyzer":true"#),
         sample.formatInventory.replacingOccurrences(of: "no no", with: "yes yes"))
    ]
    for (record, inventory) in invalid {
        #expect(throws: (any Error).self) {
            try RuleCatalog(cases: Data("[\(record)]".utf8), inventory: inventory)
        }
    }
    let validAlias = format.replacingOccurrences(of: #""alias":false"#, with: #""alias":true"#)
        .replacingOccurrences(of: #""enabled":true"#, with: #""enabled":false"#)
        .replacingOccurrences(of: #""rule_id":"linebreakAtEndOfFile""#, with: #""rule_id":"canonical""#)
    let aliasEntry = #"format/linebreakAtEndOfFile deprecated yes no no canonical {"swiftVersion":"6.0"}"#
    #expect(throws: Never.self) {
        try RuleCatalog(cases: Data("[\(validAlias)]".utf8), inventory: aliasEntry)
    }
}

@Test func customRuleMustDeclareTheExactReportedKey() throws {
    let template = Samples().lint
        .replacingOccurrences(of: #""rule":"force_cast""#, with: #""rule":"custom_rules""#)
        .replacingOccurrences(of: #""name":"forceCast""#, with: #""name":"customRules""#)
        .replacingOccurrences(of: #""rule_id":"force_cast""#, with: #""rule_id":"my_rule""#)
    for key in ["myRule", "my_rule", "other"] {
        let settings = "{\"\(key)\":{\"regex\":\"force\"}}"
        let entry = template.replacingOccurrences(of: #""options":{}"#, with: "\"options\":\(settings)")
        let line = "lint/custom_rules yes no no no my_rule " + settings
        let catalog = try? RuleCatalog(cases: Data("[\(entry)]".utf8), inventory: line)
        #expect((catalog != nil) == (key == "my_rule"))
    }
}
