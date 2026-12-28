import AppKit

/// The only link starts outside the window. Horizontal movement must
/// neither fetch the page again nor leave its link in the old position.
@MainActor
final class PanChecks: LiveCase {
    init() { super.init() }

    func run() async throws {
        try await load("/wide", title: "Wide page")
        let x = host.page.bounds.width - 50
        try require(x > 0 && x < 1200, "fixture was not wider than the view")
        let first = try pixels()
        host.page.send("click", x, 45)
        try require(hub.opened.count == 1, "offscreen hit")
        host.page.send("scroll", 0, 90)
        host.page.send("scroll", 0, 2000)
        try await Self.settled()
        try require(try frame.error == nil && pixels() != first, "wide content stayed clipped")
        let right = try pixels()
        host.page.send("scroll", 0, -2000)
        try await Self.settled()
        try require(try pixels() == first, "left edge changed")
        host.page.send("scroll", 0, 2000)
        try await Self.settled()
        try require(try pixels() == right, "right edge changed")
        try require(hub.opened == [Self.site + "/wide"] && hub.fetched.isEmpty, "pan requested data")
        host.page.send("click", x, 45)
        try await until("revealed link") { try frame.url == Self.site + "/again.html" && frame.pending == nil }
        try require(hub.opened.count == 2 && hub.opened.last == Self.site + "/again.html", "wrong link")
        host.window.close()
        try await Self.settled()
        print("Both horizontal edges matched. The visible link opened once and scrolling fetched nothing.")
    }
}
