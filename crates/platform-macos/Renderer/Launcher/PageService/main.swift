import Foundation
import Security

final class PageLauncher: NSObject, NSXPCListenerDelegate, PageRenderer {
    private var owner: NSXPCConnection?
    private var last: UInt64 = 0
    private var retired = false

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        guard owner == nil, let requirement = Identity.clientRequirement(from: .main) else { return false }
        connection.setCodeSigningRequirement(requirement)
        owner = connection
        connection.exportedInterface = NSXPCInterface(with: PageRenderer.self)
        connection.exportedObject = self
        connection.remoteObjectInterface = NSXPCInterface(with: PageProgress.self)
        // Only this connection dispatches work, serially. Invalidation is
        // its last callback, after the child owner has returned from wait.
        connection.invalidationHandler = { _exit(0) }
        connection.resume()
        return true
    }

    func render(tab: UInt64, document: UInt64, operation: UInt64, mode: UInt32,
                request: FileHandle, count: Int, until deadline: UInt64, caller: FileHandle,
                reply: @escaping (Int32, Int32, FileHandle?, Int) -> Void) {
        guard !retired, let owner, operation > last else {
            reply(PageReceipt.refused.rawValue, 0, nil, 0)
            return
        }
        // A rejected call spends its number too. Gaps let another tab
        // continue after queued work was cancelled before dispatch.
        last = operation
        let job = RenderJob(tab: tab, document: document, request: operation, mode: mode)
        defer { withExtendedLifetime((request, caller)) {} }
        guard PageChannel.requestSizes.contains(count),
              let packet = page_receive(job, request.fileDescriptor, count, deadline, caller.fileDescriptor)
        else {
            reply(PageReceipt.refused.rawValue, 0, nil, 0)
            return
        }
        defer { free(packet) }

        let tool = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Raster")
        guard let requirement = Identity.nestedRequirement(Identity.raster),
              Identity.verify(tool, against: requirement) == errSecSuccess else {
            retired = true
            reply(PageReceipt.untrusted.rawValue, 0, nil, 0)
            return
        }
        let progress = owner.remoteObjectProxyWithErrorHandler { _ in } as! PageProgress
        let result = page_launch(tool.path, job, packet, count, deadline, caller.fileDescriptor) {
            progress.inputSent(operation)
        }
        // Never send a partial buffer, even if the child wrote its whole
        // reply before losing the race with Stop or exceeding a limit.
        guard let bytes = result.bytes else {
            if result.receipt == PageReceipt.unconfirmed.rawValue { retired = true }
            reply(result.receipt, result.pid, nil, 0)
            return
        }
        let data = Data(bytesNoCopy: bytes, count: result.count, deallocator: .free)
        guard let pipe = MessagePipe.send(data, deadline: deadline) else {
            reply(PageReceipt.failed.rawValue, result.pid, nil, 0)
            return
        }
        reply(result.receipt, result.pid, pipe, data.count)
    }
}

let launcher = PageLauncher()
let listener = NSXPCListener.service()
listener.delegate = launcher
listener.resume()
