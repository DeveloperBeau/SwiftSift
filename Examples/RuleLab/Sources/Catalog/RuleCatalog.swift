import Foundation

/// The complete set of fixtures checked against a separately captured inventory.
package struct RuleCatalog: Sendable {
    /// The cases in capture order.
    package let fixtures: [Fixture]

    /// Reject missing, repeated, unexpected or internally inconsistent entries.
    package init(cases: Data, inventory: String) throws {
        fixtures = try JSONDecoder().decode([Fixture].self, from: cases)
        let lines = inventory.split(separator: "\n").map(String.init)
        let identifiers = Set(fixtures.map(\.identifier))
        let actual = try fixtures.map { item in
            guard let line = item.inventoryLine else { throw Failure.invalid(item.identifier) }
            return line
        }
        guard !fixtures.isEmpty, identifiers.count == fixtures.count, actual.sorted() == lines.sorted()
        else { throw Failure.inconsistentInventory }
    }

    /// Require the pinned baseline even when both input files omit the same row.
    package func verifyBaseline() throws {
        guard fixtures.count == 425,
              fixtures.filter({ $0.family == "lint" }).count == 256,
              fixtures.filter(\.alias).count == 8,
              fixtures.filter(\.analyzer).count == 5,
              fixtures.filter(\.sourceKit).count == 12,
              fixtures.filter(\.correctable).count == 263 else { throw Failure.inconsistentInventory }
    }

    enum Failure: Error {
        case invalid(String)
        case inconsistentInventory
        case usage
        case candidateTooLarge
    }
}
