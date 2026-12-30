// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RuleLab",
    platforms: [.macOS(.v13)],
    targets: [
        .target(name: "Measurement"),
        .target(name: "Catalog"),
        .executableTarget(
            name: "RuleLab", dependencies: ["Catalog", "Measurement"],
            resources: [.copy("Cases.json"), .copy("Inventory.txt")]
        ),
        .testTarget(name: "MeasurementTests", dependencies: ["Measurement"]),
        .testTarget(name: "CatalogTests", dependencies: ["Catalog"])
    ]
)
