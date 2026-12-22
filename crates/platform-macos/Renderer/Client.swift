import Foundation

// A bounded, profile-free diagnostic for the packaged application.
// All expected replies come from the signed application, never the service.
final class RendererCheck: @unchecked Sendable {
    private let lock = NSLock()
    private var connection: NSXPCConnection?
    private var launcher: Int32?
    private var children = Set<Int32>()
    private var next: UInt64 = 1

    deinit { connection?.invalidate() }

    private func connect(_ lease: RenderLease) -> NSXPCConnection? {
        if let connection { return connection }
        guard let requirement = Identity.nestedRequirement(Identity.launcher) else { return nil }
        let connection = NSXPCConnection(serviceName: Identity.launcher)
        connection.setCodeSigningRequirement(requirement)
        connection.remoteObjectInterface = NSXPCInterface(with: BundledRenderer.self)
        connection.exportedInterface = NSXPCInterface(with: RendererProgress.self)
        connection.exportedObject = RasterNotice(lease)
        connection.resume()
        self.connection = connection
        return connection
    }

    func read(_ lease: RenderLease) -> Data? {
        // Consume admission before starting. Only an authenticated stop
        // receipt below can authorize a new generation on this connection.
        guard lease.session === self, lock.try() else { return nil }
        defer { lock.unlock() }
        let first = next
        guard first == 1 || first == 4, !lease.wasStopped else { return nil }
        next = 0
        defer { lease.stop() }
        let cold = MessagePipe.now
        guard let connection = connect(lease) else { return nil }
        var raster: Data?
        for row in first...(first + 2) {
            let start = row == first ? cold : MessagePipe.now
            let deadline = start + 5_000_000_000
            guard let step = SealedStep(row), let expected = step.packet(reply: true) else { return nil }
            let ready = DispatchSemaphore(value: 0)
            var child: Int32?
            // Foundation supplies an NSProxy for the registered interface.
            // Print only local categories, never an untrusted error string.
            let remote = connection.remoteObjectProxyWithErrorHandler { error in
                let issue = error as NSError
                switch (issue.domain, issue.code) {
                case (NSCocoaErrorDomain, NSXPCConnectionCodeSigningRequirementFailure):
                    fputs("Renderer service identity rejected\n", stderr)
                case (NSCocoaErrorDomain, NSXPCConnectionInterrupted):
                    fputs("Renderer connection interrupted\n", stderr)
                default:
                    fputs("Renderer connection failed\n", stderr)
                }
                ready.signal()
            } as! BundledRenderer
            guard !lease.wasStopped else { return nil }
            remote.render(row, until: deadline, caller: lease.reader) { source, count, pid in
                defer { ready.signal() }
                if pid == -2, source == nil, count == 0, row == 3, MessagePipe.now < deadline {
                    child = pid
                    return
                }
                guard pid > 0 else {
                    fputs(pid == -1 ? "Raster identity rejected\n" : "Renderer launch failed\n", stderr)
                    return
                }
                guard count == expected.count,
                      let reply = MessagePipe.read(source, count: count, limit: expected.count,
                                                   deadline: deadline),
                      reply == expected else {
                    fputs("Renderer reply rejected\n", stderr)
                    return
                }
                // Only the sealed 1024 × 1800 raster has pixels. Retain
                // bytes from the child, never the build's comparison file.
                if step.phase == 3 {
                    let end = 36 + 1024 * 1800 * 4
                    guard reply.count >= end, reply.prefix(4) == Data([66, 69, 2, 2]),
                          reply[32..<36] == Data([0, 4, 8, 7]) else { return }
                    raster = reply.subdata(in: 36..<end)
                }
                child = pid
            }
            let now = MessagePipe.now
            guard now < deadline,
                  ready.wait(timeout: .now() + .nanoseconds(Int(deadline - now))) == .success,
                  MessagePipe.now < deadline, let child else { return nil }
            let peer = connection.processIdentifier
            guard peer > 0, peer != getpid(), launcher == nil || peer == launcher else { return nil }
            if child == -2 {
                lease.confirm()
                if lease.wasReaped { next = 4 }
                return nil
            }
            guard !lease.wasStopped, peer != child, child != getpid(),
                  children.insert(child).inserted else { return nil }
            launcher = peer
            let elapsed = MessagePipe.now - start
            guard elapsed < 5_000_000_000 else { return nil }
            print("Renderer operation \(row) matched \(expected.count) bytes in \(elapsed) ns")
        }
        return children.count == (first == 1 ? 3 : 5) ? raster : nil
    }
}
