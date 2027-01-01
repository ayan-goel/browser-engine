import Foundation
import Security

final class PageLauncher: NSObject, NSXPCListenerDelegate, PageRenderer {
    private var owner: NSXPCConnection?
    private var last: UInt64 = 0
    private var retired = false
    #if BOUND_RASTER
    private var pending: BoundRaster?
    #else
    private let cleanup = DispatchGroup()

    private func drain(_ pid: pid_t) {
        // Only the retired owner can reach this path. Back off after the
        // caller's cleanup allowance. A late reap never restores admission.
        DispatchQueue.global().asyncAfter(deadline: .now() + .milliseconds(50)) { [self] in
            if page_still_pending(pid) { drain(pid) } else { cleanup.leave() }
        }
    }
    #endif

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        guard owner == nil, let requirement = Identity.clientRequirement(from: .main) else { return false }
        connection.setCodeSigningRequirement(requirement)
        owner = connection
        connection.exportedInterface = NSXPCInterface(with: PageRenderer.self)
        connection.exportedObject = self
        connection.remoteObjectInterface = NSXPCInterface(with: PageProgress.self)
        // Invalidation runs last on this serial connection. A retired
        // owner can still be waiting for terminal status.
        #if BOUND_RASTER
        connection.invalidationHandler = { [self] in
            guard let pending else { _exit(0) }
            pending.whenTerminated { _exit(0) }
        }
        #else
        connection.invalidationHandler = { [cleanup] in
            cleanup.notify(queue: .global()) { _exit(0) }
        }
        #endif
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

        // INVARIANT: The mode picks one of two fixed tools, each with its own
        // name and pinned hash. Page scripts never reach the one that draws,
        // and a package without a script worker refuses the mode.
        #if PAGE_SCRIPTS
        let worker = mode == 12 ? (file: "Script", name: Identity.script, pin: "ScriptCDHash")
                                : (file: "Raster", name: Identity.raster, pin: "NestedCDHash")
        #else
        guard mode != 12 else {
            reply(PageReceipt.refused.rawValue, 0, nil, 0)
            return
        }
        let worker = (file: "Raster", name: Identity.raster, pin: "NestedCDHash")
        #endif
        let tool = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/" + worker.file)
        let progress = owner.remoteObjectProxyWithErrorHandler { _ in } as! PageProgress
        #if BOUND_RASTER
        guard let child = try? BoundRaster(tool: tool) else {
            retired = true
            reply(PageReceipt.untrusted.rawValue, 0, nil, 0)
            return
        }
        pending = child
        let result = child.launch(job, packet, count, deadline, caller.fileDescriptor) {
            progress.inputSent(operation)
        }
        if result.receipt != PageReceipt.unconfirmed.rawValue { pending = nil }
        #else
        guard let requirement = Identity.workerRequirement(worker.name, key: worker.pin),
              Identity.verify(tool, against: requirement) == errSecSuccess else {
            retired = true
            reply(PageReceipt.untrusted.rawValue, 0, nil, 0)
            return
        }
        // The file check above can be overtaken by a swapped path. Only the
        // second check, on the paused process itself, releases the page.
        let result = page_launch_confirmed(tool.path, job, packet, count, deadline,
                                           caller.fileDescriptor, {
            progress.inputSent(operation)
        }, { Identity.verify(running: $0, against: requirement) == errSecSuccess })
        if result.pending {
            retired = true
            cleanup.enter()
            drain(result.pid)
        }
        #endif
        // Never send a partial buffer, even if the child wrote its whole
        // reply before losing the race with Stop or exceeding a limit.
        guard let bytes = result.bytes else {
            if result.receipt == PageReceipt.unconfirmed.rawValue ||
                result.receipt == PageReceipt.untrusted.rawValue { retired = true }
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

#if LAUNCH_COUNTS
extension PageLauncher {
    func launchCounts(reply: @escaping (UInt32, UInt32, UInt32) -> Void) {
        let counts = page_launch_counts()
        reply(counts.started, counts.gone, counts.most)
    }
}
#endif

let launcher = PageLauncher()
let listener = NSXPCListener.service()
listener.delegate = launcher
listener.resume()
