// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "FormatterInventory",
    products: [.library(name: "Inventory", targets: ["Inventory"])],
    targets: [
        .target(name: "Inventory"),
        .target(name: "Before", path: "Violations"),
        .testTarget(name: "InventoryTests", dependencies: ["Inventory", "Before"])
    ]
)
