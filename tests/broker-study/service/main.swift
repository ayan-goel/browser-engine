import Foundation
import Security

final class Service: NSObject, NSXPCListenerDelegate, BrokerStudy {
    #if PAGE_STUDY
    private let ownerTab: UInt64 = 2
    private let meter = PageMeter(fromLaunch: true)

    func pageUsage(until deadline: UInt64, reply: @escaping PageUsageReply) {
        lock.lock()
        defer { lock.unlock() }
        // Kernel totals describe reaped children only. A failed close
        // permanently consumes the tab and must never return prior usage.
        guard next == 7, BrokerDeadline.valid(deadline), retire(), MessagePipe.now < deadline else {
            reply(0, 0, 0, 0, 0)
            return
        }
        meter.send(ProcessUsage.read(RUSAGE_CHILDREN), reply: reply)
    }
    #else
    private let ownerTab: UInt64 = 7

    func close(until deadline: UInt64, reply: @escaping (Bool) -> Void) {
        lock.lock()
        defer { lock.unlock() }
        reply(BrokerDeadline.valid(deadline) && retire() && MessagePipe.now < deadline)
    }
    #endif
    private let lock = NSLock()
    private var owner: NSXPCConnection?
    private var tab: OpaquePointer?
    private var next: UInt64 = 1
    private let tool = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Controlled")

    private func retire() -> Bool {
        guard let tab else { return false }
        self.tab = nil
        next = 0
        return study_close(tab)
    }

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        guard owner == nil, let requirement = Pins.caller(.main) else { return false }
        connection.setCodeSigningRequirement(requirement)
        owner = connection
        connection.exportedInterface = NSXPCInterface(with: BrokerStudy.self)
        connection.exportedObject = self
        #if !PAGE_STUDY
        connection.remoteObjectInterface = NSXPCInterface(with: BrokerProgress.self)
        #endif
        connection.invalidationHandler = { [self] in
            // The independent caller pipe can interrupt a blocked owner.
            // Only this lock may transfer the final Rust wait obligation.
            lock.lock()
            _exit(tab == nil || retire() ? 0 : 1)
        }
        connection.resume()
        return true
    }

    func start(until deadline: UInt64, reply: @escaping (Int32) -> Void) {
        lock.lock()
        defer { lock.unlock() }
        // Only signed build metadata can name the synthetic controls.
        // Refuse the session unless all six operations fail for lack of permission.
        guard tab == nil, next == 1, BrokerDeadline.valid(deadline),
              let root = Bundle.main.object(forInfoDictionaryKey: "AccessRoot") as? String,
              let raw = Bundle.main.object(forInfoDictionaryKey: "AccessPort") as? String,
              let port = UInt16(raw),
              let attempts = AccessChecks.attempts(root, port: port),
              AccessChecks.denied(attempts), MessagePipe.now < deadline else { reply(0); return }
        tab = tool.withUnsafeFileSystemRepresentation { path in
            guard let path else { return nil }
            return study_open(path, ownerTab)
        }
        reply(tab == nil || MessagePipe.now >= deadline ? 0 : getpid())
    }

    func exchange(_ ownerID: UInt64, _ document: UInt64, _ serial: UInt64, _ operation: Int32,
                  until deadline: UInt64, caller: FileHandle, reply: @escaping BrokerReply) {
        lock.lock()
        defer { lock.unlock() }
        func refuse(_ status: Status) {
            reply(ownerID, document, serial, status.rawValue, 0, 0, nil)
        }
        // Invalid controls spend no serial. At most 32 exchanges may
        // reach this one tab, including local failures.
        guard let tab, ownerID == ownerTab, document > 0, serial == next, serial <= 32,
              Action(rawValue: operation) != nil,
              let lease = BrokerLease(caller, until: deadline) else { refuse(.refused); return }
        next += 1
        // INVARIANT: Check every admitted operation so dispatch changes
        // cannot accidentally introduce an unverified launch path.
        guard let pin = Identity.nestedRequirement(Pins.tool) else { refuse(.failed); return }
        let status = Identity.verify(tool, against: pin)
        guard status == errSecSuccess else {
            refuse(status == errSecCSReqFailed ? .identity : .failed)
            return
        }
        #if PAGE_STUDY
        var receipt = lease.exchange(tab, document, operation)
        meter.sampleHeap()
        #else
        if operation == Action.held.rawValue {
            lease.onPartial = { [owner] in
                guard let owner else { return }
                let progress = owner.remoteObjectProxyWithErrorHandler { _ in } as! BrokerProgress
                progress.partialReply(document, serial: serial)
            }
        }
        var receipt: StudyReply
        if serial == 1 {
            guard let checked = checkedLaunch({ lease.exchange(tab, document, operation) }) else {
                refuse(retire() ? .failed : .cleanup)
                return
            }
            receipt = checked
        } else {
            receipt = lease.exchange(tab, document, operation)
        }
        // The held child cannot exit successfully. Only terminal cleanup
        // after an observed partial read and caller EOF earns this receipt.
        if lease.stoppedAfterNotice, MessagePipe.now < deadline,
           receipt.status == Status.cancelled.rawValue, receipt.url_size == 0, receipt.body_size == 0 {
            refuse(.stopped)
            return
        }
        #endif
        guard (0...64).contains(receipt.url_size), (0...2048).contains(receipt.body_size) else {
            refuse(retire() ? .failed : .cleanup)
            return
        }
        let url = withUnsafeBytes(of: &receipt.url) { Data($0.prefix(receipt.url_size)) }
        let body = withUnsafeBytes(of: &receipt.body) { Data($0.prefix(receipt.body_size)) }
        // Recheck after copying. A racing Stop or expiry revokes even a
        // complete buffered success. Never start a fresh writer deadline.
        let source = MessagePipe.send(url + body, deadline: deadline)
        guard lease.check() == .live, MessagePipe.now < deadline,
              receipt.status != Status.cleanup.rawValue,
              source != nil || (url.isEmpty && body.isEmpty) else {
            let failure = MessagePipe.now >= deadline ? Status.expired : .failed
            refuse(retire() ? failure : .cleanup)
            return
        }
        reply(ownerID, document, serial, receipt.status, url.count, body.count, source)
    }
}

let service = Service()
let listener = NSXPCListener.service()
listener.delegate = service
listener.resume()
