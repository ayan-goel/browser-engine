import AppKit

/// Stop, close and late answers at every stage of a load.
@MainActor
final class StopChecks: LiveCase {
    init() { super.init() }

    func run() async throws {
        try await load("/")
        let page = try pixels()
        try await stop("/hold") { true }
        try await stop("/held") { hub.fetched.last == "held.png" }
        try await race()
        // Another address replaces a load that is stuck.
        submit(Self.site + "/hold")
        try await load("/moved")
        try await close()
        try await until("the page's own pixels") { try pixels() == page }
        try require(hub.unclean == 0, "a child ended badly")
        host.window.close()
        try await Self.settled()
        print("Stopped and closed loads at every stage without a late page")
    }

    private func stop(_ path: String, when ready: () -> Bool) async throws {
        let shown = try frame
        submit(Self.site + path)
        try await until("stage of " + path) { ready() }
        try await Task.sleep(nanoseconds: 100_000_000)
        // Escape with the page focused, as the reader has it.
        host.window.makeFirstResponder(host.page)
        guard let key = NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0,
                                         windowNumber: host.window.windowNumber, context: nil, characters: "\u{1b}",
                                         charactersIgnoringModifiers: "\u{1b}", isARepeat: false, keyCode: 53)
        else { throw LiveFault("no key") }
        let start = Date()
        host.page.keyDown(with: key)
        try require(try frame.pending == nil && frame.error == nil && frame.url == shown.url, "stop was not immediate")
        try require(loading == nil && issue == nil, "stop left a notice")
        try await Self.settled()
        let took = Date().timeIntervalSince(start)
        try require(took < 2, "the child outlived Stop by \(took) s")
        try require(try frame.url == shown.url && frame.title == shown.title, "a stopped page appeared")
    }

    /// Stop at 40 moments of one short load. Some answers are already on
    /// their way back, and none may commit after Stop returned.
    private func race() async throws {
        try await load("/foreign", title: "Foreign parts")
        var stopped = 0
        for step in 0..<40 {
            submit(Self.site + "/")
            try await Task.sleep(nanoseconds: UInt64(step) * 4_000_000)
            let early = try frame.pending != nil
            host.stopPage()
            let kept = try frame
            try require(kept.pending == nil, "still pending")
            try await Self.settled()
            try await Task.sleep(nanoseconds: 20_000_000)
            try require(try frame.url == kept.url && frame.title == kept.title, "a late page after stop \(step)")
            if early {
                stopped += 1
                try require(kept.title == "Foreign parts", "stopped load committed")
            } else {
                try await load("/foreign", title: "Foreign parts")
            }
        }
        // Without real overlaps this loop would prove nothing.
        try require(stopped >= 5, "only \(stopped) stops met a running load")
        print("Stop met a running load \(stopped) of 40 times")
        try await load("/")
    }

    private func close() async throws {
        let count = host.tabCount
        for path in ["/hold", "/held", "/"] {
            host.newDocument()
            let parts = hub.fetched.count
            submit(Self.site + path)
            if path == "/held" { try await until("part") { hub.fetched.count > parts } }
            host.closeTab()
            try await Self.settled()
            try require(host.tabCount == count, "tab stayed")
        }
        // A tab that showed a live page is gone for good.
        let fresh = LiveCase()
        fresh.host.newDocument()
        try await fresh.load("/")
        fresh.host.closeTab()
        try require(!fresh.host.canReopen, "a live page can be reopened")
        fresh.host.window.close()
        for path in ["/hold", "/held"] {
            let other = LiveCase()
            let parts = hub.fetched.count
            other.submit(Self.site + path)
            if path == "/held" { try await until("part") { hub.fetched.count > parts } }
            other.host.window.close()
            try await Self.settled()
        }
    }
}
