import Foundation

// Only the tab's serial queue accesses the Rust handle. The service lock
// protects admission fields, never a pipe wait or child cleanup.
final class BrokerOwner {
    let tab: UInt64
    let document: UInt64
    let queue: DispatchQueue
    var next: UInt64 = 1
    var busy = false
    var retiring = false
    private var handle: OpaquePointer?
    private var clean = true

    init(_ tab: UInt64, _ document: UInt64, _ queue: DispatchQueue) {
        self.tab = tab
        self.document = document
        self.queue = queue
    }

    func close() -> Bool {
        if let handle {
            self.handle = nil
            clean = broker_release(handle) && clean
        }
        return clean
    }

    func run(operation: UInt64, role: UInt8, lease: BrokerLease, input: FileHandle,
             length: Int, finished: (Bool) -> Void, reply: BrokerReply) {
        func fail() {
            let released = close()
            // Report cleanup before the reply. The caller may load another
            // tab on that reply and never request a release for this one.
            finished(released)
            // Only a document can fail as late. A lost part would look omitted
            // while the owner behind it is already closed.
            let late = role == 0 && BrokerPipe.now >= lease.deadline
            let status: UInt32 = released && late ? 9 : 10
            reply(tab, document, operation, status, 0, 0, 0, 0, 0, nil)
        }
        guard let name = BrokerPipe.read(input, count: length, limit: BrokerLimits.url,
                                         deadline: lease.deadline, live: { lease.check() == .live })
        else { fail(); return }
        if role == 0 {
            // INVARIANT: Only this fixed path can launch. A mismatch fails
            // before allocating an owner, even when another tab is healthy.
            let tool = Bundle.main.bundleURL.appendingPathComponent(BrokerPins.tool)
            guard let pin = Identity.workerRequirement(BrokerPins.child),
                  Identity.verify(tool, against: pin) == errSecSuccess,
                  lease.check() == .live else { fail(); return }
            handle = broker_document(tab, document)
        }
        guard let handle else { fail(); return }
        var output = Data(count: BrokerLimits.url + BrokerLimits.packet)
        let result = lease.exchange(handle, operation: operation, role: role, name: name, output: &output)
        let url = result.url_length
        let body = result.body_length
        guard BrokerLimits.validReply(role: role, status: result.status, http: result.http_status,
                                      media: result.media, blocks: result.style_blocks, url: url, body: body),
              lease.check() == .live else { fail(); return }
        // A local omission leaves the document usable. All other failures
        // must close the Rust owner before the acknowledgement. The child
        // reports a slow or broken part itself, well before this lease ends.
        if result.status != 0 && (role == 0 || ![1, 3, 4, 5, 6, 7, 9].contains(result.status)) {
            guard close() else { fail(); return }
        }
        output.count = url + body
        let source = BrokerPipe.send(output, deadline: lease.deadline)
        guard (output.isEmpty || source != nil), lease.check() == .live else { fail(); return }
        finished(true)
        reply(tab, document, operation, result.status, result.http_status, result.media,
              result.style_blocks, url, body, source)
    }
}

extension BrokerLease {
    func exchange(_ handle: OpaquePointer, operation: UInt64, role: UInt8,
                  name: Data, output: inout Data) -> BrokerResult {
        let context = Unmanaged.passUnretained(self).toOpaque()
        // Both buffers and the callback context stay borrowed through the
        // synchronous Rust exchange on this document's only owner queue.
        return withExtendedLifetime(self) {
            name.withUnsafeBytes { input in
                output.withUnsafeMutableBytes { bytes in
                    broker_exchange(handle, operation, role,
                                    input.bindMemory(to: UInt8.self).baseAddress, input.count,
                                    bytes.bindMemory(to: UInt8.self).baseAddress, { pointer, partial in
                        guard let pointer else { return State.invalid.rawValue }
                        let lease = Unmanaged<BrokerLease>.fromOpaque(pointer).takeUnretainedValue()
                        return lease.check(partial: partial).rawValue
                    }, context)
                }
            }
        }
    }
}
