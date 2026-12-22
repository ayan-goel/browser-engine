import Foundation

// INVARIANT: One process accepts one connection and paints at most once.
// Launch services normally reuse an XPC process, which would let a later
// document share an address space with an earlier one.
final class Service: NSObject, RenderService, NSXPCListenerDelegate {
    private let instance = UUID().uuidString
    private let painter = DispatchQueue(label: "local.browser-engine.hostchecks.painter")
    private var owner: NSXPCConnection?
    private var used = false

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        guard owner == nil else { return false }
        owner = connection
        connection.exportedInterface = NSXPCInterface(with: RenderService.self)
        connection.exportedObject = self
        // Without its caller this process has no remaining purpose.
        connection.invalidationHandler = { _exit(0) }
        connection.interruptionHandler = { _exit(0) }
        connection.resume()
        return true
    }

    func retire() { _exit(0) }

    func render(_ packet: Data, operation: UInt64, root: String, port: UInt16, interrupt: Bool,
                reply: @escaping (Data, String, Int32, [Int32]) -> Void) {
        // The connection delivers calls serially, so this check cannot race.
        guard !used else { reply(Data(), instance, getpid(), []); return }
        used = true
        // Paint elsewhere so a stop request can end the process immediately.
        painter.async { [self] in
            let frame = paint(packet, operation: operation)
            let attempts = AccessChecks.attempts(root, port: port) ?? []
            // Only the host test can choose this exit. It simulates losing the
            // service after painting and before a usable reply reaches the shell.
            if interrupt && !frame.isEmpty { _exit(0) }
            reply(frame, instance, getpid(), attempts)
            // The barrier runs once the reply has left this process.
            owner?.scheduleSendBarrierBlock { _exit(0) }
        }
    }

    private func paint(_ packet: Data, operation: UInt64) -> Data {
        // This test service accepts a single, tiny fixture viewport. Cross
        // the same validator as the pipe worker before touching page bytes.
        guard packet.count <= 4096 else { return Data() }
        var frame = Data(count: 36 + 320 * 240 * 4 + 65536)
        let count = packet.withUnsafeBytes { input in
            frame.withUnsafeMutableBytes { output in
                render_fixture(operation, input.bindMemory(to: UInt8.self).baseAddress, input.count,
                               output.bindMemory(to: UInt8.self).baseAddress, output.count)
            }
        }
        frame.count = count
        return frame
    }
}

let service = Service()
let listener = NSXPCListener.service()
listener.delegate = service
listener.resume()
