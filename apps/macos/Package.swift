// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "HimaliaApp",
    platforms: [.macOS(.v14)],
    products: [.executable(name: "HimaliaApp", targets: ["HimaliaApp"])],
    targets: [
        .executableTarget(
            name: "HimaliaApp",
            path: "Sources/HimaliaApp",
            linkerSettings: [.linkedFramework("AppKit"), .linkedFramework("WebKit"), .linkedFramework("Security")]
        )
    ]
)
