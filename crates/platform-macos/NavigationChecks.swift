import AppKit

@MainActor
enum NavigationChecks {
    typealias Failure = ReaderChecks.Failure
    static let home = LibraryChecks.home
    static let guide = LibraryChecks.guide
    static let color = LibraryChecks.color

    static func run() async throws {
        let queue = ReaderQueue()
        let host = ReaderWindow(navigation: queue)
        defer { host.window.close() }
        let page = host.page
        let start = try page.snapshot()
        let gate = DeliveryGate()
        queue.beforeDelivery = { await gate.hold() }
        page.open(guide)
        let late = page.lastDelivery
        await gate.ready()
        queue.beforeDelivery = nil
        host.window.contentView?.layoutSubtreeIfNeeded()
        let pending = try page.snapshot()
        guard host.visibleLoading == "Loading " + guide, host.visibleIssue == nil,
              pending.pending == guide, pending.url == home, !pending.canBack,
              host.location.stringValue == home, host.window.title == start.title else {
            throw Failure("Input exposed a provisional page as committed")
        }
        try capturePending(host)
        page.open(color)
        host.larger()
        await page.settle()
        host.window.contentView?.layoutSubtreeIfNeeded()
        let winner = try page.snapshot()
        gate.release()
        await waitForDelivery(late)
        #if NAVIGATION_PROBE
        try page.expectCounts(2, 1)
        #endif
        guard host.visibleLoading == nil, winner.url == color, winner.pending == nil, winner.zoom == 1.1,
              try page.snapshot().generation == winner.generation, host.location.stringValue == color,
              host.window.title == winner.title, host.back.isEnabled else {
            throw Failure("Late A replaced B or republished a stale frame")
        }
        host.goBack()
        await page.settle()
        guard try page.snapshot().url == home, !host.back.isEnabled, host.forward.isEnabled else {
            throw Failure("Delayed navigation added a history entry")
        }
        try await checkRevocation(host, queue)
        try await checkBackground(host, queue)
        try await checkCapacityAndFailure(host, queue)
        #if NAVIGATION_PROBE
        try await checkFixtureReplies()
        try await retryControls()
        #endif
        print("Native navigation checks passed.")
    }

    private static func capturePending(_ host: ReaderWindow) throws {
        guard let view = host.window.contentView,
              let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds) else {
            throw Failure("Cannot inspect provisional state")
        }
        view.cacheDisplay(in: view.bounds, to: bitmap)
        guard let png = bitmap.representation(using: .png, properties: [:]) else {
            throw Failure("Cannot encode provisional state")
        }
        try png.write(to: URL(fileURLWithPath: "target/loading.png"), options: .atomic)
    }

    private static func checkBackground(_ host: ReaderWindow, _ queue: ReaderQueue) async throws {
        host.newTab()
        let detached = host.page
        let gate = DeliveryGate()
        queue.beforeDelivery = { await gate.hold() }
        detached.open(guide)
        await gate.ready()
        queue.beforeDelivery = nil
        host.previousTab()
        let selected = host.page
        let before = try selected.snapshot()
        host.editAddress()
        guard let editor = host.location.currentEditor() as? NSTextView else {
            throw Failure("Missing draft editor")
        }
        editor.insertText("draft", replacementRange: editor.selectedRange())
        gate.release()
        await detached.settle()
        guard try detached.snapshot().url == guide, try selected.snapshot().url == before.url,
              host.window.title == before.title, host.window.firstResponder === editor,
              editor.string == "draft" else { throw Failure("Background delivery changed focus or draft") }
        host.cancelEditing()
        host.nextTab()
        host.closeTab()
    }

    private static func checkRevocation(_ host: ReaderWindow, _ queue: ReaderQueue) async throws {
        let page = host.page
        for action in ["stop", "deny", "close"] {
            let gate = DeliveryGate()
            queue.beforeDelivery = { await gate.hold() }
            page.open(guide)
            let late = page.lastDelivery
            await gate.ready()
            queue.beforeDelivery = nil
            switch action {
            case "stop":
                guard let event = NSEvent.keyEvent(
                    with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0,
                    windowNumber: host.window.windowNumber, context: nil,
                    characters: "\u{1b}", charactersIgnoringModifiers: "\u{1b}",
                    isARepeat: false, keyCode: 53
                ) else { throw Failure("Could not create Escape") }
                page.keyDown(with: event)
            case "deny":
                page.open("https://example.invalid")
            default:
                host.newTab()
                let sibling = host.page
                sibling.open(color)
                await sibling.settle()
                guard try sibling.snapshot().url == color, host.window.firstResponder === sibling else {
                    throw Failure("A blocked load stalled a sibling")
                }
                host.previousTab()
                host.closeTab()
                host.reopenTab()
                guard host.page === page else { throw Failure("Did not exercise retained close") }
            }
            host.window.contentView?.layoutSubtreeIfNeeded()
            let retired = try page.snapshot()
            gate.release()
            await waitForDelivery(late)
            guard host.visibleLoading == nil, retired.url == home, retired.pending == nil,
                  (retired.error != nil) == (action == "deny"), retired.canForward,
                  try page.snapshot().generation == retired.generation else {
                throw Failure("Late result survived \(action)")
            }
        }
    }
}

// Hold already prepared work before main-thread delivery. Explicit signals
// order both sides of the race independently of machine speed.
@MainActor
final class DeliveryGate {
    private var waiting: CheckedContinuation<Void, Never>?
    private var paused: CheckedContinuation<Void, Never>?

    func hold() async {
        await withCheckedContinuation { continuation in
            paused = continuation
            waiting?.resume()
            waiting = nil
        }
    }

    func ready() async {
        if paused == nil { await withCheckedContinuation { waiting = $0 } }
    }

    func release() {
        paused?.resume()
        paused = nil
    }
}

@MainActor
func waitForDelivery(_ delivery: DispatchGroup?) async {
    guard let delivery else { return }
    await withCheckedContinuation { continuation in
        delivery.notify(queue: .main) { continuation.resume() }
    }
}

extension ReaderPage {
    func settle() async {
        await waitForDelivery(lastDelivery)
        // The committed URL can arrive a layout pass before the loading
        // line disappears. Sample geometry only after that resize.
        window?.contentView?.layoutSubtreeIfNeeded()
    }
}
