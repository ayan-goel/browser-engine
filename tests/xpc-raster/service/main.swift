import Foundation

final class Raster: NSObject, NSXPCListenerDelegate, RasterStudy {
    private let activation = UUID().uuidString
    private let admission = NSLock()
    private var owner: NSXPCConnection?
    private var spent = false

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        guard let required = Identity.clientRequirement(from: .main),
              admission.withLock({
                  guard owner == nil else { return false }
                  // Keep the sole slot occupied even after invalidation.
                  owner = connection
                  return true
              }) else { return false }
        connection.setCodeSigningRequirement(required)
        connection.exportedInterface = NSXPCInterface(with: RasterStudy.self)
        connection.exportedObject = self
        connection.resume()
        return true
    }

    func render(reply: @escaping (String, Int32, Data) -> Void) {
        // INVARIANT: Spend the slot before entering Wasmi, including on
        // failure. Never hold the lock through a guest or XPC call.
        let first = admission.withLock {
            defer { spent = true }
            return !spent
        }
        guard first else {
            reply(activation, Outcome.spent.rawValue, Data())
            return
        }
        guard let frame = paint() else {
            reply(activation, Outcome.failed.rawValue, Data())
            return
        }
        reply(activation, Outcome.frame.rawValue, frame)
    }

    private func paint() -> Data? {
        let packet = FixtureFrame.request(operation)
        // The existing Rust bridge requires this exact v2 capacity. Both
        // allocations stay disjoint and borrowed only for its synchronous call.
        var frame = Data(count: 36 + 320 * 240 * 4 + 65536)
        let count = packet.withUnsafeBytes { input in
            frame.withUnsafeMutableBytes { output in
                render_fixture(operation, input.bindMemory(to: UInt8.self).baseAddress, input.count,
                               output.bindMemory(to: UInt8.self).baseAddress, output.count)
            }
        }
        guard count > 0, count <= frame.count else { return nil }
        frame.count = count
        return frame
    }
}

let service = Raster()
let listener = NSXPCListener.service()
listener.delegate = service
listener.resume()
