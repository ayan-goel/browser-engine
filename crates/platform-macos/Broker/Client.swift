import Foundation

// Share one client across windows. Send effects in emission order and
// return receipts to the session's owning queue. No call waits on the UI.
final class BrokerClient: @unchecked Sendable {
    private let queue = DispatchQueue(label: "local.browser-engine.broker.calls")
    private var calls = [UInt64: BrokerCall]()
    private var releases = [UInt64: BrokerRelease]()
    private var documents = [UInt64: UInt64]()
    private var connection: NSXPCConnection?
    private var closed = false

    #if BROKER_CHECKS
    var notice: BrokerNotice?
    var servicePID: Int32 { queue.sync { connection?.processIdentifier ?? 0 } }
    #endif

    deinit { connection?.invalidate() }

    private func connect() -> NSXPCConnection? {
        guard !closed else { return nil }
        if let connection { return connection }
        guard let pin = Identity.nestedRequirement(BrokerPins.service, key: "BrokerCDHash") else { return nil }
        let peer = NSXPCConnection(serviceName: BrokerPins.service)
        peer.setCodeSigningRequirement(pin)
        peer.remoteObjectInterface = NSXPCInterface(with: BrokerChannel.self)
        #if BROKER_CHECKS
        peer.exportedInterface = NSXPCInterface(with: BrokerNotice.self)
        peer.exportedObject = notice
        #endif
        // Interruptions invalidate all pipe identities. Never reconnect or
        // replay an in-flight operation on a replacement service.
        peer.interruptionHandler = { [weak self] in self?.invalidate() }
        peer.invalidationHandler = { [weak self] in self?.invalidate() }
        peer.resume()
        connection = peer
        return peer
    }

    private func finish(_ call: BrokerCall, _ receipt: BrokerReceipt) {
        guard calls[call.document] === call else { return }
        // Stop, expiry, invalidation and success share this retirement
        // point. Never hold a call lock while waiting for a pipe or XPC.
        call.retire()
        calls[call.document] = nil
        try? call.signal.fileHandleForWriting.close()
        let accepted = BrokerPipe.now < call.deadline ? receipt : .failure(call.document, call.operation, 9)
        call.completion(accepted)
    }

    func submit(tab: UInt64, document: UInt64, operation: UInt64, role: UInt8, text: Data,
                until deadline: UInt64, completion: @escaping (BrokerReceipt) -> Void) {
        queue.async { [self] in
            guard BrokerLimits.valid(deadline), BrokerLimits.request(tab, document, operation, role, text.count),
                  calls[document] == nil, releases[document] == nil,
                  role == 0 ? documents[document] == nil && documents.count + releases.count < 32 : documents[document] == tab,
                  let peer = connect(), let input = BrokerPipe.send(text, deadline: deadline) else {
                completion(.failure(document, operation, BrokerPipe.now >= deadline ? 9 : 10))
                return
            }
            let call = BrokerCall(tab, document, operation, role, deadline, completion)
            documents[document] = tab
            calls[document] = call
            let remote = peer.remoteObjectProxyWithErrorHandler { [weak self] _ in self?.invalidate() }
                as! BrokerChannel
            remote.exchange(tab, document: document, operation: operation, role: role, length: text.count,
                            input: input, until: deadline, caller: call.signal.fileHandleForReading) {
                t, d, op, status, http, media, mask, url, body, pipe in
                // Never let a slow reply pipe block Stop or another tab.
                DispatchQueue.global(qos: .userInitiated).async {
                    guard let result = call.receive(t, d, op, status, http, media, mask, url, body, pipe)
                    else { return }
                    self.queue.async { self.finish(call, result) }
                }
            }
            let remaining = deadline - min(deadline, BrokerPipe.now)
            queue.asyncAfter(deadline: .now() + .nanoseconds(Int(remaining))) { [weak self, weak call] in
                if let call { self?.finish(call, .failure(document, operation, 9)) }
            }
        }
    }

    private func released(_ document: UInt64, _ release: BrokerRelease, _ clean: Bool) {
        guard releases[document] === release else { return }
        releases[document] = nil
        release.completion(clean)
    }

    func cancel(tab: UInt64, document: UInt64, completion: @escaping (Bool) -> Void) {
        queue.async { [self] in
            guard let peer = connection, documents[document] == tab else { completion(false); return }
            documents[document] = nil
            if let call = calls[document] { finish(call, .failure(document, call.operation)) }
            let release = BrokerRelease(completion)
            releases[document] = release
            let deadline = BrokerPipe.now + 5_000_000_000
            let remote = peer.remoteObjectProxyWithErrorHandler { [weak self] _ in self?.invalidate() }
                as! BrokerChannel
            remote.cancel(tab, document: document, until: deadline) { t, d, clean in
                self.queue.async {
                    self.released(document, release, clean && t == tab && d == document && BrokerPipe.now < deadline)
                }
            }
            queue.asyncAfter(deadline: .now() + 5) { [weak self, weak release] in
                if let release { self?.released(document, release, false) }
            }
        }
    }

    func invalidate() {
        queue.async { [self] in
            guard !closed else { return }
            closed = true
            connection?.invalidate()
            connection = nil
            documents.removeAll()
            for call in calls.values { finish(call, .failure(call.document, call.operation)) }
            for (document, release) in releases { released(document, release, false) }
        }
    }
}

#if LAUNCH_COUNTS
extension BrokerClient {
    func launchCounts() -> [UInt32]? {
        guard let peer = queue.sync(execute: { connection }) else { return nil }
        let ready = DispatchSemaphore(value: 0)
        var counts: [UInt32]?
        let remote = peer.remoteObjectProxyWithErrorHandler { _ in ready.signal() } as! BrokerChannel
        remote.launchCounts { counts = [$0, $1, $2]; ready.signal() }
        return ready.wait(timeout: .now() + 5) == .success ? counts : nil
    }
}
#endif
