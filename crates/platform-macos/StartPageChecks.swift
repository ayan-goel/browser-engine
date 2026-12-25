import AppKit

/// The new tab page over a real tab, from opening through commit or failure.
@MainActor
enum StartPageChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() async throws {
        let host = ReaderWindow(start: true)
        defer { host.window.close() }
        try checkIdentity(host)
        try await checkPages(host)
        try await checkFailure(host)
        try await checkSizes()
        print("Start page checks passed.")
    }

    private static func checkIdentity(_ host: ReaderWindow) throws {
        guard host.currentTab.showsStart, host.start.window === host.window, host.page.isHidden,
              host.location.stringValue.isEmpty, host.location.currentEditor() != nil,
              host.window.title == "New Tab", !host.toolbar.reload.isEnabled else {
            throw Failure("New tab showed a page address or missed the address field")
        }
        for action in [#selector(host.showFind), #selector(host.refresh), #selector(host.bookmarkPage),
                       #selector(host.selectAll(_:))] {
            guard !host.validateMenuItem(NSMenuItem(title: "", action: action, keyEquivalent: "")) else {
                throw Failure("A document action was offered without a document")
            }
        }
        var spoken: [String] = []
        AccessibilityChecks.labels(host.start, into: &spoken)
        guard spoken.filter({ BundledPage.allCases.map(\.title).contains($0) }) == BundledPage.allCases.map(\.title) else {
            throw Failure("Pages are missing or out of order: \(spoken)")
        }
        // Down enters the list. Arrow keys stay inside it.
        host.cancelEditing()
        guard host.window.firstResponder === host.start else { throw Failure("Escape reached a hidden page") }
        for _ in 0..<5 { try FocusChecks.key(host.window, 125, "\u{f701}") }
        guard host.window.firstResponder === host.start.rows[2] else { throw Failure("Arrow keys left the pages") }
    }

    private static func checkPages(_ host: ReaderWindow) async throws {
        try FocusChecks.key(host.window, 126, "\u{f700}")
        try FocusChecks.key(host.window, 36, "\r")
        guard host.currentTab.showsStart, host.start.rows.allSatisfy({ !$0.isEnabled }),
              host.location.stringValue.isEmpty else { throw Failure("Start page left before a commit") }
        await host.page.settle()
        let guide = try host.page.snapshot()
        guard !host.currentTab.showsStart, host.start.superview == nil, !host.page.isHidden,
              guide.url == LibraryChecks.guide, host.location.stringValue == guide.url,
              host.window.title == guide.title, host.window.firstResponder === host.page else {
            throw Failure("Page did not commit with its address")
        }
        // The rows are shared by later tabs. This one must ignore them now.
        host.start.choose(host.start.rows[2])
        guard try host.page.snapshot().pending == nil else { throw Failure("Retired page navigated") }
        host.newTab()
        let second = host.page
        host.start.rows[0].performClick(nil)
        guard !host.currentTab.showsStart, try second.snapshot().url == LibraryChecks.home,
              try !second.snapshot().canBack, host.location.stringValue == LibraryChecks.home else {
            throw Failure("First page did not open in place")
        }
        host.closeTab()
        host.newTab()
        host.closeTab()
        host.reopenTab()
        guard host.currentTab.showsStart, host.window.title == "New Tab" else {
            throw Failure("Reopened start page became a document")
        }
    }

    private static func checkFailure(_ host: ReaderWindow) async throws {
        host.location.stringValue = "missing.html"
        host.submitAddress()
        await host.page.settle()
        host.window.contentView?.layoutSubtreeIfNeeded()
        guard host.currentTab.showsStart, host.visibleIssue != nil, host.location.stringValue.isEmpty,
              host.start.rows.allSatisfy(\.isEnabled) else { throw Failure("Refused address left the start page") }
        // A background tab may finish without moving this one.
        host.newTab()
        let waiting = host.page
        host.start.rows[1].performClick(nil)
        host.previousTab()
        await waiting.settle()
        guard host.currentTab.showsStart, host.location.stringValue.isEmpty,
              host.rail.rows.last?.title == "Where the line breaks" else {
            throw Failure("Background page replaced the selected start page")
        }
    }

    private static func checkSizes() async throws {
        let records = try await ChromeCapture.Records()
        defer { records.remove() }
        for privateMode in [false, true] {
            let host = ReaderWindow(privateMode: privateMode, library: records.store, start: true)
            defer { host.window.close() }
            let name = privateMode ? "private-start" : "start"
            for (width, height, suffix) in [(1052, 781, ""), (440, 744, "-compact"), (440, 300, "-minimum"), (1720, 1000, "-large")] {
                host.window.setContentSize(NSSize(width: width, height: height))
                try await ChromeCapture.pictures(host)
                for dark in [false, true] {
                    try ChromeCapture.save(host, name + suffix, width: CGFloat(width), height: CGFloat(height), dark: dark)
                }
                let rows = host.start.rows
                guard rows.allSatisfy({ min($0.frame.width, $0.frame.height) >= 44 && host.start.bounds.contains($0.frame) }),
                      rows.allSatisfy({ $0.sheet.height >= 44 && $0.bounds.contains($0.sheet) }),
                      zip(rows, rows.dropFirst()).allSatisfy({ $0.frame.maxX <= $1.frame.minX }) else {
                    throw Failure("Pages do not fit at \(width) × \(height)")
                }
            }
        }
    }
}
