import Foundation

struct StudyClient {
    let remote: Study
    typealias Reply = (Data, Int32, UInt64, UInt64) -> Void

    func start(reply: @escaping (Int32) -> Void) {
        remote.start(reply: reply)
    }

    func measure(_ id: UInt64, reply: @escaping Reply) {
        remote.measure(id, reply: receive(reply))
    }

    func render(_ id: UInt64, packet: Data, reply: @escaping Reply) {
        // The oversize control sends only its length. A refusal cannot
        // leave a full pipe queued behind the next valid operation.
        let source = packet.count <= Series.maxRequest ? MessagePipe.send(packet) : nil
        remote.render(id, source: source, count: packet.count, reply: receive(reply))
    }

    private func receive(_ reply: @escaping Reply) -> WireReply {
        let deadline = Series.now + 5_000_000_000
        return { source, count, pid, spawn, child in
            guard let data = MessagePipe.read(source, count: count, limit: Series.maxReply,
                                              deadline: deadline) else {
                require(false, "invalid renderer reply stream")
                return
            }
            reply(data, pid, spawn, child)
        }
    }
}
