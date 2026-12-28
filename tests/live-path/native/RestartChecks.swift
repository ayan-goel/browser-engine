import AppKit

/// The driver launches the same signed package each time. A fresh host
/// must never resume or repeat the previous process's last navigation.
@MainActor
final class RestartChecks: LiveCase {
    init() { super.init(start: true) }

    private func begin() async throws {
        try await Self.settled()
        try require(host.currentTab.showsStart && host.location.stringValue.isEmpty, "restored destination")
        try require(!host.canReopen && hub.opened.isEmpty && hub.fetched.isEmpty, "automatic restart")
        try await load("/")
        try require(hub.opened == [Self.site + "/"] && hub.fetched == ["style.css", "logo.png"],
                    "manual recovery requested extra work")
        try require(try frame.url == Self.site + "/" && !frame.canBack, "wrong recovery page")
        try require(!host.window.isVisible && hub.unclean == 0, "unexpected host or broker state")
    }

    /// The compiled ledger ends the child on an unplanned part. Keep
    /// another tab usable and the last good commit intact after that loss.
    func lose() async throws {
        try await begin()
        let original = host.page
        submit(Self.site + "/extra")
        try await until("child failure") { try frame.pending == nil }
        try await Self.settled()
        let stopped = "A browser service stopped. Reopen the browser to load pages."
        try require(try frame.error == stopped && frame.url == Self.site + "/", "lost committed page")
        host.newDocument()
        submit("guide.html")
        await host.page.settle()
        try require(try frame.url == "fixture://reader/guide.html" && frame.error == nil, "blocked sibling")
        host.previousTab()
        try require(try host.page === original && frame.error == stopped && frame.title == Self.title,
                    "lost failure on return")
        try require(hub.opened == [Self.site + "/", Self.site + "/extra"], "automatic recovery")
        host.window.close()
        try await Self.settled()
        print("A sibling stayed usable after the broker child exited")
    }

    /// Simulate an unclean process exit without signalling another process
    /// or running the window's normal cancellation or profile shutdown.
    func leave(holding: Bool) async throws {
        try await begin()
        if holding {
            submit(Self.site + "/held")
            try await until("held image") { hub.fetched.last == "held.png" }
            try require(try frame.pending == Self.site + "/held" && !hub.idle, "request not held")
        } else {
            try require(hub.idle && hub.receiptCount == 1, "page not idle")
        }
        let marker = holding ? "Leaving during a held load\n" : "Leaving with an idle page\n"
        FileHandle.standardOutput.write(Data(marker.utf8))
        _exit(holding ? 74 : 73)
    }

    func recover() async throws {
        try await begin()
        host.window.close()
        try await Self.settled()
        try require(hub.receiptCount == 0, "closed tab kept a receipt")
        print("Explicit recovery passed after both unclean exits")
    }
}
