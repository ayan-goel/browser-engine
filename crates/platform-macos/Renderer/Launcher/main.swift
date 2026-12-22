import Foundation
import Security

final class Launcher: NSObject, NSXPCListenerDelegate, BundledRenderer {
    private var owner: NSXPCConnection?
    private var next: UInt64 = 1
    private var children = Set<Int32>()

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        guard owner == nil, let requirement = Identity.clientRequirement(from: .main) else { return false }
        connection.setCodeSigningRequirement(requirement)
        owner = connection
        connection.exportedInterface = NSXPCInterface(with: BundledRenderer.self)
        connection.exportedObject = self
        connection.remoteObjectInterface = NSXPCInterface(with: RendererProgress.self)
        // The sole connection dispatches serially. Invalidation is the
        // last callback and no document state survives a replacement.
        connection.invalidationHandler = { _exit(0) }
        connection.resume()
        return true
    }

    func render(_ sequence: UInt64, until deadline: UInt64, caller: FileHandle,
                reply: @escaping (FileHandle?, Int, Int32) -> Void) {
        let now = MessagePipe.now
        guard next == sequence, let step = SealedStep(sequence), now < deadline,
              deadline - now <= 5_000_000_000, MessagePipe.acceptsCaller(caller),
              let owner else {
            reply(nil, 0, 0)
            return
        }
        // Burn this session on any failed launch, incomplete transfer or
        // bad status. A caller must never implicitly retry the same job.
        next = 0
        let tool = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Raster")
        guard let requirement = Identity.nestedRequirement(Identity.raster),
              let request = step.packet(reply: false),
              let size = BundledPage.resource(step.phase, "size", 8),
              let expected = Int(String(decoding: size, as: UTF8.self)),
              (32...BundledPage.maxReply).contains(expected) else {
            reply(nil, 0, 0)
            return
        }
        let status = Identity.verify(tool, against: requirement)
        guard status == errSecSuccess else {
            reply(nil, 0, status == errSecCSReqFailed ? -1 : 0)
            return
        }

        let mode: UInt32 = step.phase == 1 ? 3 : step.phase == 2 ? 4 : 2
        let job = RenderJob(tab: 2, document: step.document, request: sequence, mode: mode)
        var data = Data(count: expected)
        let progress = owner.remoteObjectProxyWithErrorHandler { _ in } as! RendererProgress
        defer { withExtendedLifetime(caller) {} }
        let sample = request.withUnsafeBytes { input in
            data.withUnsafeMutableBytes { output in
                render_once(tool.path, job, deadline, caller.fileDescriptor, { progress.rasterSent(sequence) },
                            input.baseAddress, input.count, output.baseAddress, expected)
            }
        }
        guard MessagePipe.now < deadline, sample.pid > 0, children.insert(sample.pid).inserted else {
            reply(nil, 0, 0)
            return
        }
        if sample.cancelled {
            // Only a reaped first raster may leave a fresh scan available.
            // No work starts until another explicit request arrives.
            if sequence == 3 { next = 4 }
            reply(nil, 0, -2)
            return
        }
        guard let pipe = MessagePipe.send(data, deadline: deadline) else {
            reply(nil, 0, 0)
            return
        }
        next = step.phase == 3 ? 0 : sequence + 1
        reply(pipe, expected, sample.pid)
    }
}

let launcher = Launcher()
let listener = NSXPCListener.service()
listener.delegate = launcher
listener.resume()
