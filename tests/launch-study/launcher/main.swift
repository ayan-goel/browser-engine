import Foundation
import Security

final class Launcher: NSObject, NSXPCListenerDelegate, Study {
    private var owner: NSXPCConnection?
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
        connection.invalidationHandler = { _exit(0) }
        connection.resume()
        return true
    }

    func start(reply: @escaping (Int32) -> Void) {
        guard next == 0 else { reply(0); return }
        next = 1
        reply(getpid())
    }

    func measure(_ id: UInt64, reply: @escaping (Data, Int32, UInt64, UInt64) -> Void) {
        // The sole connection delivers these synchronous methods serially.
        // Consume the operation before spawning, even if it fails.
        guard id > 0, id == next, id <= Series.recovery else {
            reply(Data(), 0, 0, 0)
            return
        }
        next += 1
        let request = FixtureFrame.request(id)
        let cancel = id == Series.cancel
        var frame = Data(count: 36 + 320 * 240 * 4 + 30)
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
                run_child(tool.path, id, cancel, input.baseAddress, input.count,
                          output.baseAddress, output.count)
            }
        }
        guard sample.pid > 0 else {
            reply(Data(), 0, UInt64(sample.spawn_error), 0)
            return
        }
        reply(cancel ? Data() : frame, sample.pid, sample.spawn_ns, sample.child_ns)
    }
}

let launcher = Launcher()
let listener = NSXPCListener.service()
listener.delegate = launcher
listener.resume()
