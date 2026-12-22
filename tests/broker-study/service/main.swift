import Foundation
import Security

final class Service: NSObject, NSXPCListenerDelegate, BrokerStudy {
    #if PAGE_STUDY
    private let ownerTab: UInt64 = 2
    private let meter = PageMeter(fromLaunch: true)

    func pageUsage(reply: @escaping PageUsageReply) {
        lock.lock()
        defer { lock.unlock() }
        guard let tab, next == 7 else {
            reply(0, 0, 0, 0, 0)
            return
        }
        // Only this tab spawned a child. Retire it once under the same
        // lock as invalidation before reading the kernel's reaped totals.
        self.tab = nil
        study_close(tab)
        meter.send(ProcessUsage.read(RUSAGE_CHILDREN), reply: reply)
    }
    #else
    private let ownerTab: UInt64 = 7
    #endif
    private let lock = NSLock()
    private var owner: NSXPCConnection?
    private var tab: OpaquePointer?
    private var next: UInt64 = 1
    private let tool = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Controlled")

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        guard owner == nil, let requirement = Pins.caller(.main) else { return false }
        connection.setCodeSigningRequirement(requirement)
        owner = connection
        connection.exportedInterface = NSXPCInterface(with: BrokerStudy.self)
        connection.exportedObject = self
        connection.invalidationHandler = { [self] in
            // No late callback may overlap the release of the Rust owner.
            lock.lock()
            if let tab { study_close(tab) }
            _exit(0)
        }
        connection.resume()
        return true
    }

    func start(reply: @escaping (Int32) -> Void) {
        lock.lock()
        defer { lock.unlock() }
        // Only signed build metadata can name the synthetic controls.
        // Refuse the session unless all six operations fail for lack of permission.
        guard tab == nil, next == 1,
              let root = Bundle.main.object(forInfoDictionaryKey: "AccessRoot") as? String,
              let raw = Bundle.main.object(forInfoDictionaryKey: "AccessPort") as? String,
              let port = UInt16(raw),
              let attempts = AccessChecks.attempts(root, port: port),
              AccessChecks.denied(attempts) else { reply(0); return }
        tab = tool.withUnsafeFileSystemRepresentation { path in
            guard let path else { return nil }
            return study_open(path, ownerTab)
        }
        reply(tab == nil ? 0 : getpid())
    }

    func exchange(_ ownerID: UInt64, _ document: UInt64, _ serial: UInt64, _ operation: Int32,
                  reply: @escaping BrokerReply) {
        lock.lock()
        defer { lock.unlock() }
        func refuse(_ status: Status) {
            reply(ownerID, document, serial, status.rawValue, 0, 0, nil)
        }
        // The study admits one tab and at most 32 calls. Sequence numbers
        // include local failures and are independent of the private pipe.
        guard let tab, ownerID == ownerTab, document > 0, serial == next, serial <= 32,
              Action(rawValue: operation) != nil else { refuse(.refused); return }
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
        var receipt = study_exchange(tab, document, operation)
        #else
        var receipt: StudyReply
        if serial == 1 {
            guard let checked = checkedLaunch({ study_exchange(tab, document, operation) }) else {
                // The child may already have accepted the document. Retire
                // the tab before returning an inconclusive marker result.
                self.tab = nil
                study_close(tab)
                refuse(.failed)
                return
            }
            receipt = checked
        } else {
            receipt = study_exchange(tab, document, operation)
        }
        #endif
        guard (0...64).contains(receipt.url_size), (0...2048).contains(receipt.body_size) else {
            refuse(.failed)
            return
        }
        let url = withUnsafeBytes(of: &receipt.url) { Data($0.prefix(receipt.url_size)) }
        let body = withUnsafeBytes(of: &receipt.body) { Data($0.prefix(receipt.body_size)) }
        #if PAGE_STUDY
        meter.sampleHeap()
        #endif
        reply(ownerID, document, serial, receipt.status, url.count, body.count, MessagePipe.send(url + body))
    }
}

let service = Service()
let listener = NSXPCListener.service()
listener.delegate = service
listener.resume()
