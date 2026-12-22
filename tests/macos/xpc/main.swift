import Foundation

final class Service: NSObject, RenderService, NSXPCListenerDelegate {
    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        connection.exportedInterface = NSXPCInterface(with: RenderService.self)
        connection.exportedObject = self
        connection.resume()
        return true
    }

    func retire() { _exit(0) }

    func render(_ packet: Data, operation: UInt64, interrupt: Bool, reply: @escaping (Data, Int32) -> Void) {
        // This test service accepts a single, tiny fixture viewport. Cross
        // the same validator as the pipe worker before touching page bytes.
        guard packet.count <= 4096 else { reply(Data(), getpid()); return }
        var frame = Data(count: 36 + 320 * 240 * 4 + 65536)
        let count = packet.withUnsafeBytes { input in
            frame.withUnsafeMutableBytes { output in
                render_fixture(operation, input.bindMemory(to: UInt8.self).baseAddress, input.count,
                               output.bindMemory(to: UInt8.self).baseAddress, output.count)
            }
        }
        // Only the host test can choose this exit. It simulates losing the
        // service after painting and before a usable reply reaches the shell.
        if interrupt && count > 0 { _exit(0) }
        frame.count = count
        reply(frame, getpid())
    }
}

let service = Service()
let listener = NSXPCListener.service()
listener.delegate = service
listener.resume()
