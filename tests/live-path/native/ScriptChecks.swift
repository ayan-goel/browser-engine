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
        try require(try shows([0x12, 0x34, 0x56], 4, 4), "scripted color")
        try capture("scripted")
        // The worker stops this page's script. What the server sent is shown.
        try await load("/endless", title: "Endless")
        // The worker that was stopped leaves the service fit for another.
        try await load("/scripted", title: "After scripts")
        try await load("/pressed", title: "Pressed")
        try require(try shows([255, 255, 255], 200, 150), "color before the press")
        let asked = hub.fetched.count, opened = hub.opened.count
        host.page.send("click", 200, 150)
        try await until("answer to a press") { try shows([0xa0, 0x20, 0x40], 200, 150) }
        try require(hub.fetched.count == asked && hub.opened.count == opened, "a press asked for a file")
        host.window.close()
        try await Self.settled()
        print("Ran page scripts, stopped an endless one, ran again and answered a press")
    }

    private func shows(_ wanted: [Int], _ x: Int, _ y: Int) throws -> Bool {
        guard let pixel = try drawn().colorAt(x: x, y: y) else { throw LiveFault("no pixels") }
        let color = [pixel.redComponent, pixel.greenComponent, pixel.blueComponent].map { Int(($0 * 255).rounded()) }
        return zip(color, wanted).allSatisfy { abs($0 - $1) <= 3 }
    }
}
#endif
