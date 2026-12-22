import WebKit

@MainActor
enum ScrollChecks {
    static func run() throws {
        let normal = BrowserWindow(store: .default(), isPrivate: false)
        let hidden = BrowserWindow(store: .nonPersistent(), isPrivate: true)
        defer {
            normal.window.close()
            hidden.window.close()
        }
        normal.canRestore = ProfileStore.restorable
        normal.newTab()
        hidden.newTab()
        guard let tab = normal.current, let secret = hidden.current else {
            throw CheckFailure("Missing scroll fixtures.")
        }
        let address = URL(string: "https://reading.invalid/notes")!
        let positions = ScrollPositions()
        positions.restore(secret, saved: SavedTab(url: address, scroll: 200))
        positions.restore(tab, saved: SavedTab(url: address, scroll: .infinity))
        guard positions.value(secret, url: address) == 0, positions.value(tab, url: address) == 0 else {
            throw CheckFailure("Accepted a private or invalid position.")
        }

        let html = """
            <meta http-equiv="Content-Security-Policy" content="default-src 'none'">
            <p>Scroll fixture</p>
            """ + String(repeating: "<p>One line of text</p>", count: 150)
        // Exercise a deferred tab. Save its position before WebKit receives
        // the load, then bind restoration to that specific navigation.
        normal.onChange = { [weak normal] in
            if let normal { positions.refresh([normal]) }
        }
        positions.restore(tab, saved: SavedTab(url: address, scroll: 220))
        tab.webView.loadSimulatedRequest(URLRequest(url: address), responseHTML: html)
        try WebsiteChecks.wait({ tab.url == address && !tab.loading }, "Reader fixture did not load.")
        normal.window.contentView?.layoutSubtreeIfNeeded()
        positions.refresh([normal, hidden])
        try verifyOffset(tab, expected: 220)
        normal.onChange = nil

        var changes = 0
        positions.onChange = { changes += 1 }
        try verifyOffset(tab, expected: 500, move: true)
        positions.refresh([normal, hidden])
        try WebsiteChecks.wait({ changes > 0 }, "The page scroll did not reach session state.")
        guard positions.value(tab, url: address) == 500 else {
            throw CheckFailure("A stale restore overwrote a later scroll.")
        }
        try verifyOffset(tab, expected: 50, move: true)
        positions.refresh([normal])
        positions.clear()
        try verifyOffset(tab, expected: 50)
        guard positions.value(tab, url: address) == 0 && changes == 1 else {
            throw CheckFailure("A stale scroll callback survived history deletion.")
        }
        positions.restore(tab, saved: SavedTab(url: address, scroll: 310))
        tab.invalidate()
        guard positions.value(tab, url: address) == 0 else {
            throw CheckFailure("Stale pending position survived a generation change.")
        }
        positions.refresh([normal])
        try verifyOffset(tab, expected: 50)
        print("Scroll capture, one-shot restore, privacy and stale callback checks passed.")
    }

    private static func verifyOffset(_ tab: WebTab, expected: Double, move: Bool = false) throws {
        var result: Result<Double, Error>?
        let script = move ? "window.scrollTo(0, \(expected)); window.scrollY" : "window.scrollY"
        tab.webView.evaluateJavaScript(script) { value, error in
            if let error { result = .failure(error) }
            else { result = .success(value as? Double ?? -1) }
        }
        try WebsiteChecks.wait({ result != nil }, "No scroll result.")
        guard try result?.get() == expected else { throw CheckFailure("Incorrect document scroll offset.") }
    }
}
