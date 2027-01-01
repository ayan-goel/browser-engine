#if PAGE_SCRIPTS
import AppKit

/// Two pages through the real script worker under its own sandbox.
@MainActor
final class ScriptChecks: LiveCase {
    init() { super.init(start: true) }

    func run() async throws {
        try await load("/scripted", title: "After scripts")
        try require(hub.fetched.map { $0.components(separatedBy: "/").last ?? "" } == ["app.js", "words.json"],
                    "script requests \(hub.fetched)")
        guard let corner = try drawn().colorAt(x: 4, y: 4) else { throw LiveFault("no pixels") }
        let color = [corner.redComponent, corner.greenComponent, corner.blueComponent].map { Int(($0 * 255).rounded()) }
        try require(zip(color, [0x12, 0x34, 0x56]).allSatisfy { abs($0 - $1) <= 3 }, "scripted color \(color)")
        try capture("scripted")
        // The worker stops this page's script. What the server sent is shown.
        try await load("/endless", title: "Endless")
        // The worker that was stopped leaves the service fit for another.
        try await load("/scripted", title: "After scripts")
        host.window.close()
        try await Self.settled()
        print("Ran page scripts, stopped an endless one and ran again")
    }
}
#endif
