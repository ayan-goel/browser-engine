import AppKit

extension NavigationChecks {
    static func checkCapacityAndFailure(_ host: ReaderWindow, _ queue: ReaderQueue) async throws {
        let page = host.page
        host.window.setContentSize(NSSize(width: 480, height: 340))
        host.window.contentView?.layoutSubtreeIfNeeded()
        page.open(guide)
        await page.settle()
        page.open(color)
        await page.settle()
        host.goBack()
        await page.settle()
        page.send("next")
        let before = try page.snapshot()
        guard before.canBack, before.canForward, before.url == guide else {
            throw Failure("Missing history before interruption")
        }

        // Fill both running slots, then queue exactly 16 other tabs. A new
        // intent in an existing slot must replace it even at capacity.
        let group = ReaderWindow(privateMode: true, navigation: queue)
        var deliveries: [DispatchGroup?] = []
        let gates = [DeliveryGate(), DeliveryGate()]
        for gate in gates {
            queue.beforeDelivery = { await gate.hold() }
            group.page.open(guide)
            deliveries.append(group.page.lastDelivery)
            await gate.ready()
            group.newTab()
        }
        queue.beforeDelivery = nil
        for index in 1...16 {
            if index > 1 { group.newTab() }
            group.page.open(guide)
            guard try group.page.snapshot().pending == guide else {
                throw Failure("Premature queue refusal at \(index)")
            }
        }
        group.page.open(color)
        guard try group.page.snapshot().pending == color else { throw Failure("Queue retained old work") }
        host.goBack()
        // Showing a trusted error resizes the viewport. Include that legitimate
        // geometry event before checking for any further frame publication.
        host.window.contentView?.layoutSubtreeIfNeeded()
        let failed = try page.snapshot()
        guard failed.error != nil, host.visibleIssue == failed.error, failed.pending == nil, failed.url == before.url,
              failed.title == before.title, failed.scroll == before.scroll,
              failed.focus == before.focus, failed.canBack, failed.canForward,
              failed.scene.runs.map(\.text) == before.scene.runs.map(\.text),
              failed.scene.runs.map(\.bounds) == before.scene.runs.map(\.bounds),
              failed.scene.links == before.scene.links else {
            throw Failure("Refused preparation changed scene or history")
        }
        let retained = group.page
        group.window.close()
        gates.forEach { $0.release() }
        for delivery in deliveries { await waitForDelivery(delivery) }
        guard try retained.snapshot().pending == nil, try retained.snapshot().url == home else {
            throw Failure("Close left queued work live")
        }
        guard try page.snapshot().generation == failed.generation else {
            throw Failure("Refusal triggered another publication")
        }

        page.send("renderer-failed")
        guard try page.snapshot().error?.contains("Reload") == true else {
            throw Failure("Idle loss did not require recovery")
        }
        host.refresh()
        await page.settle()
        let recovered = try page.snapshot()
        guard recovered.url == guide, recovered.error == nil, recovered.canBack, recovered.canForward,
              recovered.scroll == before.scroll, recovered.focus == nil else {
            throw Failure("Explicit recovery did not replace in place")
        }
        host.goForward()
        await page.settle()
        guard try page.snapshot().url == color else { throw Failure("Lost forward destination") }
        host.goBack()
        await page.settle()
        host.goBack()
        await page.settle()
        guard try page.snapshot().url == home else { throw Failure("Lost previous destination") }
    }
}
