import AppKit

// Run from the signed profile driver. Every wait stays off the main actor
// and targets a specific queue submission or a private child handshake.
enum RecoveryChecks {
    typealias Failure = ReaderChecks.Failure
    private static let guide = ProfileWindows.guide
    private static let home = ProfileWindows.home

    static func run() throws {
        let queue = DispatchQueue.main.sync { ReaderQueue() }
        let host = DispatchQueue.main.sync { ReaderWindow(navigation: queue) }
        defer { DispatchQueue.main.sync { host.window.close() } }
        let page = DispatchQueue.main.sync {
            host.window.setContentSize(NSSize(width: 480, height: 340))
            host.window.contentView?.layoutSubtreeIfNeeded()
            return host.page
        }
        let color = DispatchQueue.main.sync { LibraryChecks.color }
        try visit(page, guide) { page.open(guide) }
        try visit(page, color) { page.open(color) }
        try visit(page, guide) { host.goBack() }
        try loadingLoss(host, queue, page)
        try idleLoss(host, queue, page)
        try visit(page, color) { host.goForward() }
        try visit(page, guide) { host.goBack() }
        try visit(page, home) { host.goBack() }
        guard try DispatchQueue.main.sync(execute: { try !page.snapshot().canBack }) else {
            throw Failure("Recovery inserted a history entry")
        }
        print("Fixture exits passed")
    }

    private static func loadingLoss(_ host: ReaderWindow, _ queue: ReaderQueue, _ page: ReaderPage) throws {
        let before = try DispatchQueue.main.sync {
            page.send("next")
            page.send("scroll", 30)
            return try page.snapshot()
        }
        let early = FixtureLifetime(.loading)
        let failed = try submit(page) {
            queue.nextFixture = early
            host.goBack()
        }
        try early.waitForReady()
        let sibling = try DispatchQueue.main.sync {
            guard try page.snapshot().pending == home else { throw Failure("Lost pending load") }
            host.newTab()
            return host.page
        }
        try visit(sibling, guide) { sibling.open(guide) }
        try early.end()
        try wait(failed)
        try DispatchQueue.main.sync {
            guard host.page === sibling, host.window.firstResponder === sibling,
                  host.visibleIssue == nil, try sibling.snapshot().error == nil else {
                throw Failure("Background exit disturbed the selected tab")
            }
            host.closeTab()
            try verifyLoss(host, before, failed, "Page loading failed.")
        }
    }

    private static func idleLoss(_ host: ReaderWindow, _ queue: ReaderQueue, _ page: ReaderPage) throws {
        let idle = FixtureLifetime(.idle)
        try visit(page, guide) {
            queue.nextFixture = idle
            host.refresh()
        }
        try idle.waitForReady()
        let (before, delivery) = try DispatchQueue.main.sync {
            page.send("next")
            page.send("scroll", 30)
            return (try page.snapshot(), page.lastDelivery)
        }
        let sibling = DispatchQueue.main.sync {
            host.newTab()
            return host.page
        }
        try idle.end()
        try visit(sibling, guide) { sibling.open(guide) }
        try DispatchQueue.main.sync {
            guard host.page === sibling, host.visibleIssue == nil,
                  host.window.firstResponder === sibling else { throw Failure("Idle loss stole focus") }
            host.closeTab()
            try verifyLoss(host, before, delivery, "Page rendering stopped. Reload to try again.")
        }

        // A later loss from an old worker must not affect a same-URL reload.
        let retired = FixtureLifetime(.idle)
        try visit(page, guide) {
            queue.nextFixture = retired
            host.refresh()
        }
        try retired.waitForReady()
        // Hold another real prepared success until the replacement wins.
        // Its late delivery and the idle exit must both stay silent.
        let gate = DispatchQueue.main.sync { DeliveryGate() }
        let prepared = DispatchSemaphore(value: 0)
        let late = try submit(page) {
            queue.beforeDelivery = {
                prepared.signal()
                await gate.hold()
            }
            host.goBack()
            queue.beforeDelivery = nil
        }
        guard prepared.wait(timeout: .now() + 5) == .success else { throw Failure("No prepared job") }
        try visit(page, guide) { host.refresh() }
        let reloaded = try settledSnapshot(host, page)
        DispatchQueue.main.sync { gate.release() }
        try wait(late)
        try retired.end()
        guard try DispatchQueue.main.sync(execute: { try page.snapshot().generation == reloaded.generation }) else {
            throw Failure("Stale idle exit reached a newer document")
        }

        try stopBeforeExit(host, queue, page, scroll: before.scroll)
    }

    private static func settledSnapshot(_ host: ReaderWindow, _ page: ReaderPage) throws -> ReaderSnapshot {
        // Hiding the provisional line can resize the viewport after the job
        // returns. Finish that layout while obsolete callbacks are still held
        // so any subsequent generation change remains a hard failure.
        try DispatchQueue.main.sync {
            host.window.contentView?.layoutSubtreeIfNeeded()
            return try page.snapshot()
        }
    }

    private static func stopBeforeExit(
        _ host: ReaderWindow, _ queue: ReaderQueue, _ page: ReaderPage, scroll: Double
    ) throws {
        let stopped = FixtureLifetime(.loading)
        let stale = try submit(page) {
            queue.nextFixture = stopped
            host.goBack()
        }
        try stopped.waitForReady()
        try DispatchQueue.main.sync {
            page.stopLoading()
            guard try page.snapshot().pending == nil else { throw Failure("Stop waited for exit") }
        }
        try visit(page, guide) { host.refresh() }
        let winner = try settledSnapshot(host, page)
        try stopped.end()
        try wait(stale)
        try DispatchQueue.main.sync {
            guard try page.snapshot().generation == winner.generation, winner.error == nil,
                  winner.canBack, winner.canForward, winner.scroll == scroll else {
                throw Failure("Stale exit republished or replaced the winner")
            }
        }
    }

    @MainActor
    private static func verifyLoss(
        _ host: ReaderWindow, _ old: ReaderSnapshot, _ delivery: DispatchGroup?, _ error: String
    ) throws {
        host.window.contentView?.layoutSubtreeIfNeeded()
        let frame = try host.page.snapshot()
        // The signed host reports only a source line. Keep each invariant
        // distinct without exposing page contents or diagnostics.
        guard frame.error == error else { throw Failure("Wrong exit reason") }
        guard host.visibleIssue == error else { throw Failure("Missing exit notice") }
        // The correct text can be installed in a zero-height row when
        // returning from the sibling. Check the actual laid-out surfaces.
        let notice = host.issue.convert(host.issue.bounds, to: nil)
        let page = host.page.convert(host.page.bounds, to: nil)
        guard notice.height == 44, notice.width == page.width,
              notice.minY == page.maxY else { throw Failure("Exit notice did not reserve its row") }
        guard frame.pending == nil else { throw Failure("Exit left a pending load") }
        guard host.page.lastDelivery === delivery else { throw Failure("Exit retried") }
        guard old.url == guide, frame.url == old.url else { throw Failure("Exit changed URL") }
        guard frame.title == old.title else { throw Failure("Exit changed title") }
        guard frame.canBack, frame.canForward else { throw Failure("Exit lost history") }
        guard old.focus != nil else { throw Failure("No focus before exit") }
        guard frame.focus == old.focus else { throw Failure("Exit lost focus") }
        guard old.scroll > 0 else { throw Failure("No scroll before exit") }
        guard frame.scroll == old.scroll else { throw Failure("Exit changed scroll") }
        guard frame.scene.links == old.scene.links else { throw Failure("Exit changed links") }
        guard frame.scene.height == old.scene.height else { throw Failure("Exit changed height") }
        guard frame.scene.runs.map(\.text) == old.scene.runs.map(\.text) else {
            throw Failure("Exit changed text")
        }
        guard frame.scene.runs.map(\.bounds) == old.scene.runs.map(\.bounds) else {
            throw Failure("Exit changed bounds")
        }
    }

    private static func submit(_ page: ReaderPage, _ start: @MainActor () -> Void) throws -> DispatchGroup {
        try DispatchQueue.main.sync {
            let previous = page.lastDelivery
            start()
            guard let delivery = page.lastDelivery, delivery !== previous else {
                throw Failure("Missing fixture job")
            }
            return delivery
        }
    }

    private static func wait(_ delivery: DispatchGroup) throws {
        guard delivery.wait(timeout: .now() + 5) == .success else { throw Failure("Stalled delivery") }
    }

    private static func visit(_ page: ReaderPage, _ url: String, _ start: @MainActor () -> Void) throws {
        let delivery = try submit(page, start)
        try wait(delivery)
        try DispatchQueue.main.sync {
            let frame = try page.snapshot()
            guard frame.pending == nil, frame.error == nil, frame.url == url,
                  page.lastDelivery === delivery else { throw Failure("Fixture did not commit once") }
        }
    }
}
