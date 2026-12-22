import Foundation

struct BrokerReceipt {
    let document, operation: UInt64
    let status: UInt32
    let httpStatus, media: UInt16
    let styleBlocks: UInt8
    let url, body: Data

    static func failure(_ document: UInt64, _ operation: UInt64, _ status: UInt32 = 10) -> Self {
        Self(document: document, operation: operation, status: status, httpStatus: 0,
             media: 0, styleBlocks: 0, url: Data(), body: Data())
    }
}

// One call owns its deadline and the only writer. Timer, reply, loss and
// explicit Stop race to remove a single completion from the client.
final class BrokerCall {
    // Each callback holds its original call object. Reusing a document
    // number can never revive a retired call or admit a second reader.
    private enum State { case pending, reading, retired }
    private let lock = NSLock()
    private var state = State.pending
    let tab, document, operation, deadline: UInt64
    let role: UInt8
    let signal = Pipe()
    let completion: (BrokerReceipt) -> Void

    init(_ tab: UInt64, _ document: UInt64, _ operation: UInt64, _ role: UInt8, _ deadline: UInt64,
         _ completion: @escaping (BrokerReceipt) -> Void) {
        self.tab = tab
        self.document = document
        self.operation = operation
        self.role = role
        self.deadline = deadline
        self.completion = completion
    }

    func retire() {
        lock.withLock { state = .retired }
    }

    private func beginRead() -> Bool {
        lock.withLock {
            guard state == .pending else { return false }
            state = .reading
            return true
        }
    }

    private func live() -> Bool {
        lock.withLock { state == .reading }
    }

    func receive(_ tab: UInt64, _ document: UInt64, _ operation: UInt64,
                 _ status: UInt32, _ http: UInt16, _ media: UInt16, _ blocks: UInt8,
                 _ url: Int, _ body: Int, _ source: FileHandle?) -> BrokerReceipt? {
        guard beginRead() else { return nil }
        guard self.tab == tab, self.document == document, self.operation == operation,
              BrokerLimits.validReply(role: role, status: status, http: http, media: media,
                                      blocks: blocks, url: url, body: body),
              let bytes = BrokerPipe.read(source, count: url + body,
                                          limit: BrokerLimits.url + BrokerLimits.packet,
                                          deadline: deadline, live: live), live()
        else { return .failure(self.document, self.operation) }
        return BrokerReceipt(document: document, operation: operation, status: status, httpStatus: http,
                             media: media, styleBlocks: blocks, url: bytes.prefix(url),
                             body: Data(bytes.dropFirst(url)))
    }
}

final class BrokerRelease {
    let completion: (Bool) -> Void
    init(_ completion: @escaping (Bool) -> Void) { self.completion = completion }
}
