import Foundation

// Drive the pinned endpoint directly to test refusals that the reusable
// client would otherwise catch before XPC. Keep every case bodyless.
func admission() {
    let connection = NSXPCConnection(serviceName: Identity.launcher)
    connection.setCodeSigningRequirement(Identity.nestedRequirement(Identity.launcher)!)
    connection.remoteObjectInterface = NSXPCInterface(with: PageRenderer.self)
    connection.exportedInterface = NSXPCInterface(with: PageProgress.self)
    connection.exportedObject = PageNotice()
    connection.resume()
    defer { connection.invalidate() }
    var peer: Int32?
    var n: UInt64 = 0

    func refuse(_ call: PageCall, bytes: Data? = nil, count: Int? = nil, source: FileHandle? = nil,
                caller: FileHandle? = nil, deadline: UInt64 = MessagePipe.now + PageChannel.duration) {
        let packet = bytes ?? call.fixture()
        let request = source ?? MessagePipe.send(packet)!
        let life = Pipe()
        defer { withExtendedLifetime(life) {} }
        let ready = DispatchSemaphore(value: 0)
        let remote = connection.remoteObjectProxyWithErrorHandler { _ in
            exit(2)
        } as! PageRenderer
        remote.render(tab: call.id.tab, document: call.id.document, operation: call.id.operation,
                      mode: call.mode, request: request, count: count ?? packet.count,
                      until: deadline, caller: caller ?? life.fileHandleForReading) {
            code, pid, body, length in
            require(code == PageReceipt.refused.rawValue && pid == 0 && body == nil && length == 0)
            ready.signal()
        }
        require(ready.wait(timeout: .now() + 5) == .success)
        let pid = connection.processIdentifier
        require(pid > 0 && (peer == nil || pid == peer))
        peer = pid
    }

    refuse(PageCall(0))
    for index in [0, 1, 2, 3, 4, 11, 12, 19, 20, 27, 28, 31] {
        n += 1
        let call = PageCall(n)
        var bytes = call.fixture()
        bytes[index] ^= 1
        refuse(call, bytes: bytes)
        refuse(call)
    }
    refuse(PageCall(1))
    refuse(PageCall(13), count: -1)
    refuse(PageCall(14), count: 44)
    refuse(PageCall(15), count: (14 << 20) + 33)
    let short = PageCall(16)
    refuse(short, bytes: short.fixture().dropLast(), count: short.fixture().count)
    let extra = PageCall(17)
    refuse(extra, bytes: extra.fixture() + Data([0]), count: extra.fixture().count)
    refuse(PageCall(18), deadline: MessagePipe.now)
    refuse(PageCall(19), deadline: UInt64.max)
    refuse(PageCall(20), caller: FileHandle(forReadingAtPath: "/dev/null")!)
    refuse(PageCall(21), source: FileHandle(forReadingAtPath: "/dev/null")!)
    let held = Pipe()
    let stop = Pipe()
    try! stop.fileHandleForWriting.close()
    refuse(PageCall(22), source: held.fileHandleForReading, caller: stop.fileHandleForReading)
    refuse(PageCall(23, mode: 4))
    refuse(PageCall(24, document: 0))
    refuse(PageCall(.max), count: 0)
    refuse(PageCall(.max))
    print("Rejected stale identities, invalid headers, limits, descriptors and framing before spawn")
}

// The service must reject a caller even when it knows the service's
// actual pin. Conversely a wrong pin must fail in the caller itself.
func rejectedPeer(_ expected: Int) {
    let connection = NSXPCConnection(serviceName: Identity.launcher)
    connection.setCodeSigningRequirement(Identity.nestedRequirement(Identity.launcher)!)
    connection.remoteObjectInterface = NSXPCInterface(with: PageRenderer.self)
    connection.exportedInterface = NSXPCInterface(with: PageProgress.self)
    connection.exportedObject = PageNotice()
    connection.resume()
    defer { connection.invalidate() }
    let call = PageCall(1)
    // A malformed header makes the refusal the first incoming message.
    // Otherwise a progress notice can trip the pin first and leave only
    // a generic invalidation on the pending reply.
    var packet = call.fixture()
    packet[0] ^= 1
    let life = Pipe()
    defer { withExtendedLifetime(life) {} }
    let ready = DispatchSemaphore(value: 0)
    let remote = connection.remoteObjectProxyWithErrorHandler { error in
        let failure = error as NSError
        require(failure.domain == NSCocoaErrorDomain && failure.code == expected, "Expected \(expected), got \(failure.code)")
        ready.signal()
    } as! PageRenderer
    remote.render(tab: 2, document: 7, operation: 1, mode: 3, request: MessagePipe.send(packet)!,
                  count: packet.count, until: MessagePipe.now + PageChannel.duration,
                  caller: life.fileHandleForReading) { _, _, _, _ in exit(1) }
    require(ready.wait(timeout: .now() + 5) == .success)
    print("Rejected mismatched peer with XPC error \(expected)")
}
