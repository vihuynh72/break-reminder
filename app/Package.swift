// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "PitStop",
    platforms: [.macOS(.v14)],
    targets: [
        .target(name: "PitStopCore"),
        .executableTarget(name: "PitStop", dependencies: ["PitStopCore"]),
        .testTarget(name: "PitStopCoreTests", dependencies: ["PitStopCore"]),
        .testTarget(name: "PitStopTests", dependencies: ["PitStop"]),
    ],
    swiftLanguageModes: [.v5]
)
