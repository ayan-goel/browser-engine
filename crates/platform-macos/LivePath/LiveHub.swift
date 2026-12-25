import Foundation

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
        /// Leaves once the broker confirms that this document's child ended.
        let released = DispatchGroup()
    }

    private let broker = BrokerClient()
    private let renderer = PageClient()
    private let counter = session_launcher_new(0)!
    private let painting = DispatchQueue(label: "local.browser-engine.live.painting", qos: .userInitiated)
    private var documents = [UInt64: Document]()
    private var leases = [UInt64: (document: UInt64, lease: PageLease)]()
    private var tabs: UInt64 = 0

    #if LIVE_PATH_CHECKS
    // Counted where each request leaves the app, so a retry cannot hide.
    private(set) var opened = [String]()
    private(set) var fetched = [String]()
    private(set) var unclean = 0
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
        #if LIVE_PATH_CHECKS
        let text = String(decoding: effect.text, as: UTF8.self)
        if step.kind == EffectOpen { opened.append(text) } else { fetched.append(text) }
        #endif
        if step.kind == EffectOpen {
            guard documents.count < Self.ceiling else {
                DispatchQueue.main.async { reply(.failure(step.document, step.operation)) }
                return
            }
            let entry = Document(tab: tab)
            entry.released.enter()
            documents[step.document] = entry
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
        if step.kind == EffectRaster { release(step.document) }
        let gone = step.kind == EffectRaster ? documents[step.document]?.released : nil
        let call = PageCall(id: PageOperation(tab: tab, document: step.document, operation: step.operation),
                            mode: UInt32(step.mode),
                            window: PageWindow(width: step.width, height: step.height, offset: step.offset))
        painting.async { [renderer] in
            // The release has its own 5 s limit and always answers.
            gone?.wait()
            let result = renderer.render(call, packet: effect.bytes, lease: lease)
            DispatchQueue.main.async {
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
    }

    private func release(_ document: UInt64) {
        guard var entry = documents[document], !entry.releasing else { return }
        entry.releasing = true
        documents[document] = entry
        let released = entry.released
        broker.cancel(tab: entry.tab, document: document) { [broker] clean in
            // Without a confirmed end nothing may start beside that child.
            // Closing the client ends the service and every page it holds.
            if !clean { broker.invalidate() }
            DispatchQueue.main.async {
                #if LIVE_PATH_CHECKS
                if !clean { self.unclean += 1 }
                #endif
                self.documents[document] = nil
            }
            released.leave()
        }
    }
}
