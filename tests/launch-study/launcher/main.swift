import Foundation
import Security

final class Launcher: NSObject, NSXPCListenerDelegate, Study {
    private var owner: NSXPCConnection?
    private let marker = Marker()
    private var next: UInt64 = 0

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        guard owner == nil, let requirement = Identity.clientRequirement(from: .main) else { return false }
        // Service listeners cannot enforce a listener-wide requirement.
        // Bind each incoming message before dispatching even the handshake.
        connection.setCodeSigningRequirement(requirement)
        owner = connection
        connection.exportedInterface = NSXPCInterface(with: Study.self)
        connection.exportedObject = self
        // An invalidated connection has no further deliveries. End the
        // test-only launcher after its serial work has returned.
        connection.invalidationHandler = { [marker] in
            _ = marker.remove()
            _exit(0)
        }
        connection.resume()
        return true
    }

    func start(reply: @escaping (Int32) -> Void) {
        // The signed study supplies the same test endpoints used by the
        // control and child. A failed or inconclusive check ends admission.
        guard next == 0,
              let root = Bundle.main.object(forInfoDictionaryKey: "AccessRoot") as? String,
              let raw = Bundle.main.object(forInfoDictionaryKey: "AccessPort") as? String,
              let port = UInt16(raw),
              let attempts = AccessChecks.attempts(root, port: port),
              AccessChecks.denied(attempts) else { reply(0); return }
        next = 1
        reply(getpid())
    }

    func measure(_ id: UInt64, reply: @escaping (Data, Int32, UInt64, UInt64) -> Void) {
        guard id > 0, id == next, id <= Series.overLimit, Series.page(id) == nil else {
            reply(Data(), 0, 0, 0)
            return
        }
        let job = RenderJob(tab: 1, document: id, request: id, mode: 2)
        launch(id, job: job, request: Series.request(id), expected: 36 + 320 * 240 * 4 + 30, reply: reply)
    }

    func render(_ id: UInt64, packet: Data, reply: @escaping (Data, Int32, UInt64, UInt64) -> Void) {
        guard id == next, let step = Series.page(id) else {
            reply(Data(), Series.packetRefusal, UInt64(EINVAL), 0)
            return
        }
        // NSXPCConnection has already decoded Data. This check bounds
        // subsequent work only, so the signed local client must be trusted.
        guard (32...Series.maxRequest).contains(packet.count) else {
            reply(Data(), Series.packetRefusal, UInt64(EMSGSIZE), 0)
            return
        }
        // INVARIANT: Only the exact signed bytes for this row may reach
        // the tool. The packet cannot select its role, IDs or reply size.
        guard let reference = Series.resource(step.sequence, "request", Series.maxRequest),
              packet == reference else {
            reply(Data(), Series.packetRefusal, UInt64(EBADMSG), 0)
            return
        }
        guard let size = Series.resource(step.sequence, "size", 8),
              let length = Int(String(decoding: size, as: UTF8.self)),
              (32...Series.maxReply).contains(length) else {
            reply(Data(), 0, 0, 0)
            return
        }
        let job = RenderJob(tab: 2, document: 1, request: step.sequence, mode: step.mode)
        launch(id, job: job, request: packet, expected: length, reply: reply)
    }

    private func launch(_ id: UInt64, job: RenderJob, request: Data, expected: Int,
                        reply: (Data, Int32, UInt64, UInt64) -> Void) {
        // The sole connection dispatches these methods serially. Refusals
        // leave the row pending, but an admitted launch consumes it on failure.
        next += 1
        let cancel = id == Series.cancel
        var frame = Data(count: expected)
        // INVARIANT: Verify the same fixed path passed to spawn every time.
        // The private test bundle must remain unchanged through execution.
        let tool = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Raster")
        guard let requirement = Identity.nestedRequirement(Identity.raster) else {
            reply(Data(), 0, 0, 0)
            return
        }
        let status = Identity.verify(tool, against: requirement)
        guard status == errSecSuccess else {
            reply(Data(), status == errSecCSReqFailed ? Series.identityRefusal : 0, 0, 0)
            return
        }
        let sample = request.withUnsafeBytes { input in
            frame.withUnsafeMutableBytes { output in
                run_child(tool.path, job, cancel, input.baseAddress, input.count,
                          output.baseAddress, output.count)
            }
        }
        guard sample.pid > 0 else {
            reply(Data(), 0, UInt64(sample.spawn_error), 0)
            return
        }
        if (id == Series.atLimit && !marker.create()) ||
            (id == Series.lastPage && !marker.remove()) {
            reply(Data(), 0, 0, 0)
            return
        }
        reply(cancel ? Data() : frame, sample.pid, sample.spawn_ns, sample.child_ns)
    }
}

let launcher = Launcher()
let listener = NSXPCListener.service()
listener.delegate = launcher
listener.resume()
