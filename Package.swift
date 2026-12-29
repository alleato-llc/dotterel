// swift-tools-version: 6.0
// The Swift engine lives in swift/. Its manifest is up here because Swift
// Package Manager only finds one at the root of a repository it fetches.
import PackageDescription

let package = Package(
    name: "dotterel",
    platforms: [.macOS(.v14), .iOS(.v17)],
    products: [
        .library(name: "Dotterel", targets: ["Dotterel"]),
    ],
    targets: [
        .target(name: "Dotterel", path: "swift/Sources/Dotterel"),
        // The engine behind a command line, for scripts/parity.py. Not a product.
        .executableTarget(
            name: "dotterel-swift",
            dependencies: ["Dotterel"],
            path: "swift/Sources/dotterel-swift"
        ),
        .testTarget(
            name: "DotterelTests",
            dependencies: ["Dotterel"],
            path: "swift/Tests/DotterelTests"
        ),
    ]
)
