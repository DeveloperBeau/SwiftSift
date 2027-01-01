/// A query for a collection of inventory items.
public enum Inventory {
    /// Returns true when the inventory contains at least one item.
    public static func hasItems(_ items: [String]) -> Bool {
        items.count > 0
    }
}
