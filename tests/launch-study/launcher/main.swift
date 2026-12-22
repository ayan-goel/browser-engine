import Foundation

final class Launcher: NSObject, NSXPCListenerDelegate, Study {
    private var owner: NSXPCConnection?
    private var next: UInt64 = 0

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        guard owner == nil else { return false }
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
        guard id > 0, id == next, id <= Series.recovery,
              let tool = Bundle.main.url(forAuxiliaryExecutable: "Raster") else {
            reply(Data(), 0, 0, 0)
            return
        }
        next += 1
        let request = FixtureFrame.request(id)
        let cancel = id == Series.cancel
        var frame = Data(count: 36 + 320 * 240 * 4 + 30)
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
