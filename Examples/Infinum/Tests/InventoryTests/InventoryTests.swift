import Before
import enum Inventory.Inventory
import Testing

@Test func bothVersionsDistinguishAnEmptyCollectionFromAnEmptyItem() {
    for (items, expected) in [([], false), ([""], true), (["tea", "tea"], true), ([], false)] {
        #expect(Inventory.hasItems(items) == expected)
        #expect(Before.Inventory.hasItems(items) == expected)
    }
}

@Test func unicodeAndRepeatedItemsDoNotChangeTheDecision() {
    for count in 1...128 {
        let items = Array(repeating: "🍵茶", count: count)
        #expect(Inventory.hasItems(items))
        #expect(!Before.Inventory.hasItems([]))
        #expect(Before.Inventory.hasItems(items))
        #expect(!Inventory.hasItems([]))
    }
}
