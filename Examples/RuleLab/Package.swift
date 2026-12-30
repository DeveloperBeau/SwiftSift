// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RuleLab",
    targets: [
        .target(name: "Catalog"),
        .executableTarget(
            name: "RuleLab", dependencies: ["Catalog"],
            resources: [.copy("Cases.json"), .copy("Inventory.txt")]
        ),
        .testTarget(name: "CatalogTests", dependencies: ["Catalog"])
    ]
)
