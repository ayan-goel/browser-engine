import Foundation

// A bounded, profile-free diagnostic for the packaged application.
// All expected replies come from the signed application, never the service.
enum RendererCheck {
    static func read() -> Data? {
        let cold = MessagePipe.now
        guard let requirement = Identity.nestedRequirement(Identity.launcher) else { return nil }
        let connection = NSXPCConnection(serviceName: Identity.launcher)
        connection.setCodeSigningRequirement(requirement)
        connection.remoteObjectInterface = NSXPCInterface(with: BundledRenderer.self)
        connection.resume()
        defer { connection.invalidate() }

        var children = Set<Int32>()
        var launcher: Int32?
        var raster: Data?
        for sequence in 1...3 {
            let start = sequence == 1 ? cold : MessagePipe.now
            let deadline = start + 5_000_000_000
            let row = UInt64(sequence)
            guard let expected = BundledPage.resource(row, "reply", BundledPage.maxReply) else { return nil }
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
            remote.render(row) { source, count, pid in
                defer { ready.signal() }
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
                if row == 3 {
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
            guard peer > 0, peer != getpid(), peer != child, child != getpid(),
                  launcher == nil || peer == launcher, children.insert(child).inserted else { return nil }
            launcher = peer
            let elapsed = MessagePipe.now - start
            guard elapsed < 5_000_000_000 else { return nil }
            print("Renderer operation \(row) matched \(expected.count) bytes in \(elapsed) ns")
        }
        return children.count == 3 ? raster : nil
    }
}
