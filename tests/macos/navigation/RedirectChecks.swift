import AppKit

enum FixtureReply: UInt8 {
    case color = 1, foreign, certificate, http, transport
}

extension ReaderPage {
    func expectCounts(_ requests: Int, _ commits: Int) throws {
        let counts = probeCounts
        guard counts.requests == requests, counts.commits == commits else {
            throw ReaderChecks.Failure(
                "Expected \(requests)/\(commits) dispatches/commits, got \(counts.requests)/\(counts.commits)"
            )
        }
    }
}

extension NavigationChecks {
    static func checkFixtureReplies() async throws {
        let queue = ReaderQueue()
        let host = ReaderWindow(navigation: queue)
        defer { host.window.close() }
        try checkDenials(host)
        try await checkRedirect(host, queue)
        try await checkStoppedReply(host, queue)
        try await checkFailureHistory(host)
        print("Native fixture reply checks passed.")
    }

    private static func edit(_ text: String, in host: ReaderWindow) throws -> NSTextView {
        host.editAddress()
        guard let editor = host.location.currentEditor() as? NSTextView else {
            throw Failure("Missing location editor")
        }
        editor.insertText(text, replacementRange: editor.selectedRange())
        return editor
    }

    private static func checkDenials(_ host: ReaderWindow) throws {
        let page = host.page
        // Normalizing parent segments must never erase a typed host and
        // turn the remaining path into an authorized fixture navigation.
        for address in ["example.invalid", "two words", "https://example.invalid/",
                        "example.org/../guide.html", "127.0.0.1/../guide.html",
                        "example.org:25/%2e%2e/guide.html", "user@example.org/../color.html",
                        "file:///guide.html", "fixture://user@reader/guide.html",
                        "https://[", "guide.html?q=1", "probe:color", "stop"] {
            page.send("scroll", 0)
            let editor = try edit(address, in: host)
            guard try page.snapshot().error == nil, editor.string == address else {
                throw Failure("Editing triggered navigation")
            }
            try page.expectCounts(0, 0)
            editor.insertNewline(nil)
            try expectDenied(host)
        }
        // Check the UTF-8 and C string boundaries before the resolver sees a
        // truncated or trimmed input that would otherwise select a valid page.
        for address in ["guide.html\0extra", "guide.html\n", "guide.html" + String(repeating: " ", count: 4087)] {
            page.open(address)
            try expectDenied(host)
        }
    }

    private static func expectDenied(_ host: ReaderWindow) throws {
        let page = host.page
        host.window.contentView?.layoutSubtreeIfNeeded()
        let frame = try page.snapshot()
        guard frame.error != nil, frame.error == host.visibleIssue, frame.pending == nil,
              frame.url == home, host.location.stringValue == home, !frame.canBack, !frame.canForward,
              page.lastDelivery == nil else { throw Failure("Rejected input changed the reader") }
        try page.expectCounts(0, 0)
    }

    private static func checkRedirect(_ host: ReaderWindow, _ queue: ReaderQueue) async throws {
        let page = host.page
        let initial = try page.snapshot()
        let first = DeliveryGate()
        let second = DeliveryGate()
        queue.beforeDelivery = { await first.hold() }
        page.nextReply = .color
        let address = try edit("./section/../guide.html", in: host)
        try page.expectCounts(0, 0)
        address.insertNewline(nil)
        try page.expectCounts(1, 0)
        let original = page.lastDelivery
        await first.ready()
        guard try page.snapshot().pending == guide, try page.snapshot().url == home,
              host.location.stringValue == home else { throw Failure("Initial hop exposed as committed") }
        let draft = try edit("unsubmitted", in: host)

        // Hold both real preparations separately. The first completion still
        // runs after redirect and must leave the second hop current.
        queue.beforeDelivery = { await second.hold() }
        first.release()
        await waitForDelivery(original)
        try page.expectCounts(2, 0)
        host.window.contentView?.layoutSubtreeIfNeeded()
        let pending = try page.snapshot()
        guard host.visibleLoading == "Loading " + color, pending.url == home, pending.pending == color, pending.title == initial.title,
              !pending.canBack, !pending.canForward, !pending.replacedDocument,
              pending.scene.runs.map(\.text) == initial.scene.runs.map(\.text),
              host.window.title == initial.title, host.window.firstResponder === draft,
              draft.string == "unsubmitted", host.currentTab.draft == draft.string else {
            throw Failure("Redirect changed the commit or draft")
        }
        host.window.makeFirstResponder(page)
        guard host.location.stringValue == home, host.currentTab.draft == "unsubmitted" else {
            throw Failure("Provisional address replaced the committed location on blur")
        }
        host.editAddress()
        guard let resumed = host.location.currentEditor() as? NSTextView,
              resumed.string == "unsubmitted" else { throw Failure("Draft missing after redirect") }
        await second.ready()
        queue.beforeDelivery = nil
        second.release()
        await page.settle()
        try page.expectCounts(2, 1)
        let committed = try page.snapshot()
        guard host.visibleLoading == nil, committed.url == color, committed.pending == nil, committed.error == nil,
              committed.title == "The color of a pixel", host.window.title == committed.title,
              committed.canBack, !committed.canForward, host.window.firstResponder === resumed,
              resumed.string == "unsubmitted", host.currentTab.draft == resumed.string else {
            throw Failure("Final hop lost the draft or did not commit")
        }
        host.cancelEditing()
        guard host.location.stringValue == color else { throw Failure("Missing final address") }
        host.goBack()
        await page.settle()
        try page.expectCounts(3, 2)
        guard try page.snapshot().url == home, !host.back.isEnabled, host.forward.isEnabled else {
            throw Failure("Redirect added a history entry")
        }
    }
}
