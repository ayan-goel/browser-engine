import Foundation

final class BrokerService: NSObject, NSXPCListenerDelegate, BrokerChannel {
    private let lock = NSLock()
    private var connection: NSXPCConnection?
    private var documents = [UInt64: BrokerOwner]()
    private var last: UInt64 = 0
    private var healthy = true
    private var failedCleanup = false

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection peer: NSXPCConnection) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        guard connection == nil, let requirement = BrokerPins.caller() else { return false }
        peer.setCodeSigningRequirement(requirement)
        peer.exportedInterface = NSXPCInterface(with: BrokerChannel.self)
        peer.exportedObject = self
        #if BROKER_CHECKS
        peer.remoteObjectInterface = NSXPCInterface(with: BrokerNotice.self)
        #endif
        connection = peer
        peer.invalidationHandler = { [self] in
            // A lost owner cannot send cancel. The sole writer dies with
            // it, interrupting blocked reads before the queued close runs.
            let group = DispatchGroup()
            lock.withLock {
                healthy = false
                for owner in documents.values {
                    owner.queue.async(group: group) { [self] in
                        if !owner.close() { lock.withLock { failedCleanup = true } }
                    }
                }
            }
            group.notify(queue: .global()) { [self] in
                _exit(lock.withLock { failedCleanup ? 1 : 0 })
            }
        }
        peer.resume()
        return true
    }

    private func admit(_ tab: UInt64, _ document: UInt64, _ operation: UInt64) -> BrokerOwner? {
        if operation == 1 {
            #if LIVE_TRIAL || SINGLE_PAGE_CHECKS
            // INVARIANT: keep the first document number spent even after
            // its owner leaves. No later open may create a second child.
            guard last == 0 else { return nil }
            #endif
            // The host emits opens in global document order. A tab can
            // replace a retiring owner only behind its checked queue drain.
            let siblings = documents.values.filter { $0.tab == tab }
            guard document > last, documents.count < 32, siblings.allSatisfy({ $0.retiring }) else {
                return nil
            }
            last = document
            let queue = siblings.first?.queue ?? DispatchQueue(label: "local.browser-engine.broker.owner")
            documents[document] = BrokerOwner(tab, document, queue)
        }
        guard let owner = documents[document], owner.tab == tab, !owner.busy,
              !owner.retiring, owner.next == operation else { return nil }
        owner.next += 1
        owner.busy = true
        return owner
    }

    func exchange(_ tab: UInt64, document: UInt64, operation: UInt64, role: UInt8,
                  length: Int, input: FileHandle, until deadline: UInt64, caller: FileHandle,
                  reply: @escaping BrokerReply) {
        lock.lock()
        defer { lock.unlock() }
        guard healthy, BrokerLimits.request(tab, document, operation, role, length),
              let lease = BrokerLease(caller, until: deadline),
              let owner = admit(tab, document, operation) else {
            reply(tab, document, operation, 10, 0, 0, 0, 0, 0, nil)
            return
        }
        #if BROKER_CHECKS
        lease.onPartial = { [connection] in
            let notice = connection?.remoteObjectProxyWithErrorHandler { _ in } as? BrokerNotice
            notice?.partial(document)
        }
        #endif
        owner.queue.async { [self] in
            let allowed = lock.withLock { healthy && !owner.retiring }
            guard allowed else {
                reply(tab, document, operation, 10, 0, 0, 0, 0, 0, nil)
                return
            }
            owner.run(operation: operation, role: role, lease: lease, input: input, length: length,
                      finished: { clean in
                          lock.withLock {
                              owner.busy = false
                              // INVARIANT: No later open may start beside a
                              // child whose termination is unconfirmed.
                              healthy = healthy && clean
                              failedCleanup = failedCleanup || !clean
                          }
                      }, reply: reply)
        }
    }

    func cancel(_ tab: UInt64, document: UInt64, until deadline: UInt64,
                reply: @escaping (UInt64, UInt64, Bool) -> Void) {
        lock.lock()
        defer { lock.unlock() }
        guard let owner = documents[document], owner.tab == tab, !owner.retiring,
              BrokerLimits.valid(deadline) else { reply(tab, document, false); return }
        owner.retiring = true
        owner.queue.async { [self] in
            let clean = owner.close()
            lock.withLock {
                documents[document] = nil
                // An unconfirmed child cannot authorize a replacement.
                healthy = healthy && clean
                failedCleanup = failedCleanup || !clean
            }
            reply(tab, document, clean && BrokerPipe.now < deadline)
        }
    }
}

#if LAUNCH_COUNTS
extension BrokerService {
    func launchCounts(reply: @escaping (UInt32, UInt32, UInt32) -> Void) {
        let counts = broker_counts()
        reply(counts.started, counts.gone, counts.most)
    }
}
#endif
