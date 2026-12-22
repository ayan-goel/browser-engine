import AppKit

extension NavigationChecks {
    static func checkStoppedReply(_ host: ReaderWindow, _ queue: ReaderQueue) async throws {
        let page = host.page
        let gate = DeliveryGate()
        queue.beforeDelivery = { await gate.hold() }
        page.nextReply = .certificate
        page.open(guide)
        await gate.ready()
        let old = page.lastDelivery
        page.stopLoading()
        let stopped = try page.snapshot()
        guard stopped.pending == nil, stopped.error == nil, stopped.url == home,
              stopped.canForward, !stopped.canBack else { throw Failure("Stop disturbed history") }
        try page.expectCounts(4, 2)

        // A fresh request can reuse the address immediately. Neither the old
        // certificate diagnosis nor its prepared page may republish a frame.
        queue.beforeDelivery = nil
        page.open(guide)
        await page.settle()
        let current = try page.snapshot()
        gate.release()
        await waitForDelivery(old)
        let after = try page.snapshot()
        guard after.generation == current.generation, current.generation > stopped.generation,
              after.url == guide, after.pending == nil, after.error == nil, host.visibleIssue == nil,
              after.canBack, !after.canForward else { throw Failure("Stale reply survived stop or branch") }
        try page.expectCounts(5, 3)
    }

    static func checkFailureHistory(_ host: ReaderWindow) async throws {
        let page = host.page
        page.open(color)
        await page.settle()
        host.goBack()
        await page.settle()
        let original = try page.snapshot()
        try page.expectCounts(7, 5)
        let replies: [(FixtureReply, String)] = [
            (.certificate, "Certificate verification failed."),
            (.http, "HTTP error 404."),
            (.transport, "The connection failed."),
            (.foreign, "Destination refused. Open a bundled page.")
        ]
        for (index, pair) in replies.enumerated() {
            page.nextReply = pair.0
            host.goBack()
            guard try page.snapshot().pending == home else { throw Failure("Lost Back target") }
            await page.settle()
            host.window.contentView?.layoutSubtreeIfNeeded()
            let frame = try page.snapshot()
            guard frame.error == pair.1, host.visibleIssue == pair.1, frame.pending == nil,
                  frame.url == guide, host.location.stringValue == guide, frame.title == original.title,
                  host.window.title == original.title, frame.canBack, frame.canForward,
                  frame.scene.runs.map(\.text) == original.scene.runs.map(\.text),
                  frame.scroll == original.scroll, !frame.replacedDocument else {
                throw Failure("Fixture reply changed the document or reported the wrong failure")
            }
            try page.expectCounts(8 + index, 5)
        }
        host.refresh()
        await page.settle()
        try page.expectCounts(12, 6)
        guard try page.snapshot().error == nil, host.visibleIssue == nil,
              host.back.isEnabled, host.forward.isEnabled else { throw Failure("Reload changed history") }
        host.goForward()
        await page.settle()
        guard try page.snapshot().url == color, !host.forward.isEnabled else {
            throw Failure("Wrong forward target")
        }
        for expected in [guide, home] {
            host.goBack()
            await page.settle()
            guard try page.snapshot().url == expected else { throw Failure("Wrong Back target") }
        }
        try page.expectCounts(15, 9)
        page.open("#navigation")
        guard try page.snapshot().url == home + "#navigation", !host.forward.isEnabled else {
            throw Failure("Fragment did not branch locally")
        }
        try page.expectCounts(15, 10)
    }
}
