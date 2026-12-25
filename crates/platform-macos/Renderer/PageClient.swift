import Foundation

private struct Response {
    let code: Int32
    let pid: Int32
    let source: FileHandle?
    let count: Int
}

// One serial off-main owner per signed connection. The session supplies
// IDs in effect order. A failed remote call never reconnects or retries.
final class PageClient: @unchecked Sendable {
    private let gate = NSLock()
    private let notice = PageNotice()
    private var connection: NSXPCConnection?
    private var launcher: Int32?
    private var last: UInt64 = 0
    private var retired = false

    deinit { connection?.invalidate() }

    private func connect() -> NSXPCConnection? {
        if let connection { return connection }
        guard let requirement = Identity.nestedRequirement(Identity.launcher) else { return nil }
        let connection = NSXPCConnection(serviceName: Identity.launcher)
        connection.setCodeSigningRequirement(requirement)
        connection.remoteObjectInterface = NSXPCInterface(with: PageRenderer.self)
        connection.exportedInterface = NSXPCInterface(with: PageProgress.self)
        connection.exportedObject = notice
        // A replacement launcher would have forgotten the high-water
        // mark. Never submit even the next call to a restarted service.
        connection.interruptionHandler = { [weak connection] in connection?.invalidate() }
        connection.resume()
        self.connection = connection
        return connection
    }

    func render(_ call: PageCall, packet: Data, lease: PageLease = PageLease(),
                until deadline: UInt64 = MessagePipe.now + PageChannel.duration) -> PageResult {
        guard gate.try() else { return PageResult(.unavailable) }
        defer { gate.unlock() }
        guard !retired else { return PageResult(.unavailable) }
        let id = call.id
        guard id.operation > last else { return PageResult(.refused) }
        last = id.operation
        guard PageChannel.admits(deadline) else {
            return PageResult(MessagePipe.now >= deadline ? .timeout : .refused)
        }
        guard id.tab != 0, id.document != 0, call.limit > 0,
              PageChannel.requestSizes.contains(packet.count) else { return PageResult(.refused) }
        guard let caller = lease.take() else { return PageResult(.cancelled) }
        defer { lease.finish() }
        guard let connection = connect(),
              let input = MessagePipe.send(packet, deadline: deadline) else {
            return PageResult(.unavailable)
        }

        // Spend admission until a matching, timely receipt proves either
        // no spawn or a confirmed reap. A late callback has no path to it.
        retired = true
        notice.watch(lease, operation: id.operation)
        defer { notice.watch(nil, operation: 0) }
        let ready = DispatchSemaphore(value: 0)
        var reply: Response?
        let remote = connection.remoteObjectProxyWithErrorHandler { _ in ready.signal() } as! PageRenderer
        remote.render(tab: id.tab, document: id.document, operation: id.operation, mode: call.mode,
                      request: input, count: packet.count, until: deadline, caller: caller) {
            code, pid, source, count in
            reply = Response(code: code, pid: pid, source: source, count: count)
            ready.signal()
        }
        let now = MessagePipe.now
        guard now < deadline,
              ready.wait(timeout: .now() + .nanoseconds(Int(deadline - now))) == .success,
              MessagePipe.now < deadline else { return PageResult(.timeout) }
        let peer = connection.processIdentifier
        guard let reply, peer > 0, peer != getpid(), launcher == nil || peer == launcher else {
            return PageResult(.unavailable)
        }
        launcher = peer
        return receive(reply, from: peer, for: call, lease: lease, until: deadline)
    }

    private func receive(_ reply: Response, from peer: Int32, for call: PageCall,
                         lease: PageLease, until deadline: UInt64) -> PageResult {
        guard let receipt = PageReceipt(rawValue: reply.code),
              reply.pid != peer, reply.pid != getpid() else { return PageResult(.invalid) }
        let outcome: PageOutcome
        var packet: Data?
        if receipt == .complete {
            guard reply.pid > 0, reply.count >= 32, reply.count <= call.limit,
                  let source = reply.source else { return PageResult(.invalid) }
            // A completed child that raced Stop still releases admission,
            // but the coordinator must never see its discarded bytes.
            if lease.isStopped {
                outcome = .cancelled
            } else if let data = MessagePipe.read(source, count: reply.count, limit: call.limit,
                                                  deadline: deadline) {
                outcome = call.validate(data)
                packet = data
            } else {
                return PageResult(MessagePipe.now >= deadline ? .timeout : .invalid)
            }
        } else {
            guard reply.source == nil && reply.count == 0 else { return PageResult(.invalid) }
            switch receipt {
            case .refused where reply.pid == 0: outcome = .refused
            case .untrusted where reply.pid == 0: outcome = .untrusted
            case .stopped where reply.pid > 0 && lease.isStopped: outcome = .stopped
            case .failed where reply.pid > 0: outcome = .failed
            case .unconfirmed where reply.pid > 0: outcome = .unconfirmed
            default: return PageResult(.invalid)
            }
        }
        guard MessagePipe.now < deadline else { return PageResult(.timeout) }
        retired = receipt == .untrusted || receipt == .unconfirmed
        let stopped = lease.isStopped
        let discard = outcome == .invalid || stopped
        return PageResult(packet != nil && stopped ? .cancelled : outcome,
                          receipt: receipt, launcher: peer, child: reply.pid,
                          bytes: discard ? nil : packet)
    }
}

#if LAUNCH_COUNTS
extension PageClient {
    func launchCounts() -> [UInt32]? {
        gate.lock()
        defer { gate.unlock() }
        guard !retired, let connection else { return nil }
        let ready = DispatchSemaphore(value: 0)
        var counts: [UInt32]?
        let remote = connection.remoteObjectProxyWithErrorHandler { _ in ready.signal() } as! PageRenderer
        remote.launchCounts { counts = [$0, $1, $2]; ready.signal() }
        return ready.wait(timeout: .now() + 5) == .success ? counts : nil
    }
}
#endif
