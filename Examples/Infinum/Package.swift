// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "InfinumInventory",
    products: [.library(name: "Inventory", targets: ["Inventory"])],
    targets: [
        .target(name: "Inventory"),
        .target(name: "Before", path: "Violations"),
        .testTarget(name: "InventoryTests", dependencies: ["Inventory", "Before"])
    ]
)
