import Foundation

/// One writer publishes the release result before leaving the group.
/// Readers only touch it after a successful wait. The group is never
/// entered again, so later bands see the same immutable result.
private final class BrokerEnd: @unchecked Sendable {
    let tab: UInt64
    private let done = DispatchGroup()
    private var clean = false

    init(tab: UInt64) {
        self.tab = tab
        done.enter()
    }

    func finish(_ confirmed: Bool) {
        clean = confirmed
        done.leave()
    }

    func confirmed() -> Bool {
        // Mirror the client's five-second cleanup budget. A stalled
        // callback must not hold the shared painting queue indefinitely.
        done.wait(timeout: .now() + 5) == .success && clean
    }
}

/// The one owner of both services, shared by every tab and window. Sessions
/// live on the main thread and only ever start work here. Nothing here waits
/// on that thread, and every answer returns to it.
@MainActor
final class LiveHub {
    static let shared = LiveHub()
    /// The broker service refuses a 33rd document. Refuse it here first, so
    /// a full service is not mistaken for a broken one.
    private static let ceiling = 32

    private struct Document {
        let tab: UInt64
        var releasing = false
    }

    private let broker = BrokerClient()
    private let renderer = PageClient()
    private let counter = session_launcher_new(0)!
    private let painting = DispatchQueue(label: "local.browser-engine.live.painting", qos: .userInitiated)
    private var documents = [UInt64: Document]()
    // Keep the receipt after the broker slot is free. The session cancels
    // each pending or displayed document on replacement, failure or close.
    private var ends = [UInt64: BrokerEnd]()
    private var leases = [UInt64: (document: UInt64, lease: PageLease)]()
    private var tabs: UInt64 = 0
    #if LIVE_TRIAL || SINGLE_PAGE_CHECKS
    private var spent = false
    #endif

    #if LIVE_PATH_CHECKS
    // Counted where each request leaves the app, so a retry cannot hide.
    private(set) var opened = [String]()
    private(set) var fetched = [String]()
    var withholdNextRelease = false
    private(set) var unclean = 0
    private(set) var withheldReleases = 0
    private(set) var refusedRasters = 0
    var receiptCount: Int { ends.count }
    var idle: Bool { documents.isEmpty && leases.isEmpty }
    #endif

    func session(_ view: LiveView) throws -> PageSession {
        tabs += 1
        let session = try PageSession(tab: tabs, width: view.width, height: view.height, counter: counter)
        // Nothing is loaded yet, so the density alone has no effects.
        _ = try session.view(view.width, view.height, view.tenths)
        return session
    }

    /// Open or fetch. The broker keeps its own 35 s limit for each of them.
    func request(_ effect: PageEffect, tab: UInt64, reply: @escaping @MainActor (BrokerReceipt) -> Void) {
        let step = effect.record
        #if LIVE_TRIAL || SINGLE_PAGE_CHECKS
        // Spend the one document before handing it to XPC. Cancellation,
        // failure and a new tab cannot restore the process-wide allowance.
        if step.kind == EffectOpen {
            guard !spent else {
                DispatchQueue.main.async { reply(.failure(step.document, step.operation, 1)) }
                return
            }
            spent = true
        }
        #endif
        #if LIVE_PATH_CHECKS
        // Later lines only announce what will be asked for next.
        let text = String(decoding: effect.text.prefix { $0 != 10 }, as: UTF8.self)
        if step.kind == EffectOpen { opened.append(text) } else { fetched.append(text) }
        #endif
        if step.kind == EffectOpen {
            guard documents.count < Self.ceiling else {
                DispatchQueue.main.async { reply(.failure(step.document, step.operation)) }
                return
            }
            documents[step.document] = Document(tab: tab)
            ends[step.document] = BrokerEnd(tab: tab)
        }
        broker.submit(tab: tab, document: step.document, operation: step.operation, role: step.role,
                      text: effect.text, until: BrokerPipe.now + BrokerLimits.exchange) { receipt in
            DispatchQueue.main.async { reply(receipt) }
        }
    }

    /// INVARIANT: The renderer refuses a lower number than its last one, so
    /// calls from all tabs enter this one queue in the order they were made.
    func render(_ effect: PageEffect, tab: UInt64, reply: @escaping @MainActor (PageResult) -> Void) {
        let step = effect.record
        let lease = PageLease()
        leases[step.operation] = (step.document, lease)
        // Every part has arrived by the first raster. The broker child must
        // be gone before any pixel of its page can appear.
        let raster = step.kind == EffectRaster
        let end = ends[step.document]
        if raster { release(step.document) }
        let call = PageCall(id: PageOperation(tab: tab, document: step.document, operation: step.operation),
                            mode: UInt32(step.mode),
                            window: PageWindow(width: step.width, height: step.height, offset: step.offset), left: step.left)
        painting.async { [renderer] in
            // Scans discover resources while the broker still owns the load.
            // INVARIANT: no raster can inherit a missing or failed receipt.
            let allowed = !raster || (end?.tab == tab && end?.confirmed() == true)
            let result = allowed ? renderer.render(call, packet: effect.bytes, lease: lease)
                                 : PageResult(.unavailable)
            DispatchQueue.main.async {
                #if LIVE_PATH_CHECKS
                if !allowed { self.refusedRasters += 1 }
                #endif
                self.leases[step.operation] = nil
                reply(result)
            }
        }
    }

    /// Stop both services for one document. The session has already retired
    /// it, so a reply that still arrives changes nothing.
    func cancel(_ document: UInt64) {
        for entry in leases.values where entry.document == document { entry.lease.stop() }
        release(document)
        ends[document] = nil
    }

    private func release(_ document: UInt64) {
        guard var entry = documents[document], !entry.releasing else { return }
        entry.releasing = true
        documents[document] = entry
        let end = ends[document]
        #if LIVE_PATH_CHECKS
        // The test may remove a positive receipt, never grant one.
        let withhold = withholdNextRelease
        withholdNextRelease = false
        #endif
        broker.cancel(tab: entry.tab, document: document) { [broker] clean in
            #if LIVE_PATH_CHECKS
            let withheld = clean && withhold
            let clean = clean && !withhold
            #endif
            // Without a confirmed end nothing may start beside that child.
            // Closing the client ends the service and every page it holds.
            if !clean { broker.invalidate() }
            DispatchQueue.main.async {
                #if LIVE_PATH_CHECKS
                if withheld { self.withheldReleases += 1 }
                if !clean { self.unclean += 1 }
                #endif
                self.documents[document] = nil
            }
            end?.finish(clean)
        }
    }
}
