import Foundation

// This build replaces the Rust pool and ABI entirely. One fixed tab may
// hold one child. A late exit costs this service its only slot.
final class BrokerOwner {
    private static let slot = DispatchSemaphore(value: 1)
    let tab, document: UInt64
    let queue: DispatchQueue
    var next: UInt64 = 1
    var busy = false
    var retiring = false
    private var tool: Tool?
    private var clean = true

    init(_ tab: UInt64, _ document: UInt64, _ queue: DispatchQueue) {
        self.tab = tab
        self.document = document
        self.queue = queue
    }

    func close() -> Bool {
        finish(stopped: false)
        return clean
    }

    private func finish(stopped: Bool) {
        guard let tool else { return }
        self.tool = nil
        let mode = Bundle.main.object(forInfoDictionaryKey: "BindingMode") as? String
        clean = tool.finish(stopped: stopped, resistant: mode == "resistant")
        if clean { Self.slot.signal() }
    }

    func run(operation: UInt64, role: UInt8, lease: BrokerLease, input: FileHandle,
             length: Int, finished: (Bool) -> Void, reply: BrokerReply) {
        let page = Data("https://fixture.test/color.html".utf8)
        let held = Data("held.png".utf8)
        func refuse() {
            finish(stopped: false)
            finished(clean)
            reply(tab, document, operation, 10, 0, 0, 0, 0, 0, nil)
        }
        guard tab == 1, (1...3).contains(document),
              let name = BrokerPipe.read(input, count: length, limit: page.count,
                                         deadline: lease.deadline, live: { lease.check() == .live })
        else { refuse(); return }
        do {
            if operation == 2, role == 2, document == 2, name == held, let tool {
                try tool.exchange(packet(3, held, operation), expected: Data("BR".utf8), lease: lease)
                let stopped = tool.awaitStop(lease)
                finish(stopped: stopped)
                guard stopped else { _exit(1) }
                refuse()
                return
            }
            guard operation == 1, role == 0, name == page, tool == nil,
                  let file = Bundle.main.resourceURL?.appendingPathComponent("color.html"),
                  let body = try? Data(contentsOf: file), body.count == 1734,
                  Self.slot.wait(timeout: .now()) == .success else { refuse(); return }
            let child = Tool()
            tool = child
            try child.launch(document, lease: lease)
            // The complete wire 3 HTML receipt includes the unrestricted
            // style code and the exact final URL and signed fixture bytes.
            let expected = packet(0x40 | 21, Data([UInt8(page.count), 0]) + page + body, operation)
            try child.exchange(packet(1, page, operation), expected: expected, lease: lease)
            guard lease.check() == .live,
                  let source = BrokerPipe.send(page + body, deadline: lease.deadline),
                  lease.check() == .live else { refuse(); return }
            finished(true)
            reply(tab, document, operation, 0, 0, 1, 0, page.count, body.count, source)
        } catch {
            refuse()
        }
    }

    // This is a golden packet for fixed inputs, never a general wire reader.
    private func packet(_ tag: UInt8, _ bytes: Data, _ operation: UInt64) -> Data {
        var result = Data([0x42, 0x52, 3, tag])
        for field in [tab, document, operation] {
            withUnsafeBytes(of: field.littleEndian) { result.append(contentsOf: $0) }
        }
        withUnsafeBytes(of: UInt32(bytes.count).littleEndian) { result.append(contentsOf: $0) }
        return result + bytes
    }
}
