import AppKit

/// Loading, failure and Find lines beside a retained page.
@MainActor
enum NoticeChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() async throws {
        let queue = ReaderQueue()
        let host = ReaderWindow(navigation: queue)
        defer { host.window.close() }
        host.page.open(LibraryChecks.color)
        await host.page.settle()
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        try await ChromeCapture.pictures(host)
        try await checkStop(host, queue)
        try await checkFailure(host)
        print("Notice checks passed.")
    }

    private static func capture(_ host: ReaderWindow, _ name: String) async throws {
        for (width, height, suffix) in [(1052, 781, ""), (440, 744, "-compact")] {
            host.window.setContentSize(NSSize(width: width, height: height))
            // A pending page keeps the picture it had. Nothing is painted.
            if try host.page.snapshot().pending == nil { try await ChromeCapture.pictures(host) }
            for dark in [false, true] {
                try ChromeCapture.save(host, name + suffix, width: CGFloat(width), height: CGFloat(height), dark: dark)
            }
            guard let root = host.window.contentView else { throw Failure("Missing content view") }
            let page = host.page.convert(host.page.bounds, to: root)
            for view in [host.toolbar, host.find, host.rail] as [NSView] where !view.isHiddenOrHasHiddenAncestor {
                guard !view.convert(view.bounds, to: root).intersects(page) else {
                    throw Failure("\(name) covers the page at \(width) points")
                }
            }
        }
    }

    private static func checkStop(_ host: ReaderWindow, _ queue: ReaderQueue) async throws {
        let gate = DeliveryGate()
        queue.beforeDelivery = { await gate.hold() }
        host.page.open(LibraryChecks.guide)
        let late = host.page.lastDelivery
        await gate.ready()
        queue.beforeDelivery = nil
        host.window.contentView?.layoutSubtreeIfNeeded()
        let reload = host.toolbar.reload
        guard host.visibleLoading == "Loading " + LibraryChecks.guide, reload.action == #selector(host.stopPage),
              reload.accessibilityLabel() == "Stop", host.currentTab.button.waiting,
              host.location.stringValue == LibraryChecks.color else {
            throw Failure("Loading page did not offer Stop beside the committed address")
        }
        try await capture(host, "loading")
        reload.performClick(nil)
        guard try host.page.snapshot().pending == nil, host.visibleLoading == nil,
              reload.action == #selector(host.refresh), !host.currentTab.button.waiting else {
            throw Failure("Stop left the page loading")
        }
        gate.release()
        await waitForDelivery(late)
        guard host.location.stringValue == LibraryChecks.color else { throw Failure("Stopped page committed late") }
    }

    private static func checkFailure(_ host: ReaderWindow) async throws {
        host.showFind()
        guard let finder = host.find.field.currentEditor() as? NSTextView else { throw Failure("Missing find editor") }
        finder.insertText("color", replacementRange: finder.selectedRange())
        guard host.visibleIssue == nil, host.currentTab.button.marks.count == host.text.hits.count, host.text.hits.count > 1 else {
            throw Failure("Find results are not marked on the tab")
        }
        try await capture(host, "find")
        host.dismissFind()
        guard host.currentTab.button.marks.isEmpty else { throw Failure("Find marks outlived the search") }
        host.page.open("missing.html")
        await host.page.settle()
        host.showFind()
        guard let editor = host.find.field.currentEditor() as? NSTextView else { throw Failure("Missing find editor") }
        editor.insertText("color", replacementRange: editor.selectedRange())
        host.window.contentView?.layoutSubtreeIfNeeded()
        guard host.visibleIssue != nil, host.find.result.stringValue.hasPrefix("1 of "),
              host.location.stringValue == LibraryChecks.color else {
            throw Failure("Failure and Find did not share the page")
        }
        try await capture(host, "failure-find")
        host.dismissFind()
        host.page.send("renderer-failed")
        host.window.contentView?.layoutSubtreeIfNeeded()
        guard host.visibleIssue?.hasPrefix("Page rendering stopped") == true, host.failedDestination == nil,
              host.toolbar.reload.isEnabled else { throw Failure("Stopped page did not say so") }
        try await capture(host, "stopped")
        #if NAVIGATION_PROBE
        host.page.nextReply = .transport
        host.page.open(LibraryChecks.guide)
        await host.page.settle()
        guard host.failedDestination == LibraryChecks.guide, host.retryButton != nil else {
            throw Failure("Transport failure did not offer Retry")
        }
        try await capture(host, "retry")
        #endif
    }
}
