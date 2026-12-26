import Foundation

// Speak the private protocol without the ordinary client, whose own checks
// would stop these messages. The peer is still this signed app.
final class RawPeer: @unchecked Sendable {
    struct Answer: Equatable {
        var tab: UInt64 = 0, document: UInt64 = 0, operation: UInt64 = 0
        var status: UInt32 = 0
        var http: UInt16 = 0, media: UInt16 = 0
        var blocks: UInt8 = 0
        var url = 0, body = 0
    }

    struct Request {
        var tab: UInt64 = 1, document: UInt64 = 1, operation: UInt64 = 1
        var role: UInt8 = 0
        var text = Data(page.utf8)
        var length: Int?
        var deadline: UInt64?
        var input: FileHandle?
        var caller: FileHandle?
    }

    let connection = NSXPCConnection(serviceName: BrokerPins.service)

    init() {
        guard let pin = Identity.nestedRequirement(BrokerPins.service, key: "BrokerCDHash") else { exit(1) }
        connection.setCodeSigningRequirement(pin)
        connection.remoteObjectInterface = NSXPCInterface(with: BrokerChannel.self)
        connection.resume()
    }

    private func remote() -> BrokerChannel {
        connection.remoteObjectProxyWithErrorHandler { error in
            require(false, "raw connection \((error as NSError).code)")
        } as! BrokerChannel
    }

    func send(_ request: Request) -> (Answer, Data) {
        let until = request.deadline ?? BrokerPipe.now + 7_000_000_000
        let lease = Pipe()
        let input = request.input ?? RawPeer.pipe(request.text)
        let ready = DispatchSemaphore(value: 0)
        var answer = Answer()
        var bytes = Data()
        remote().exchange(request.tab, document: request.document, operation: request.operation,
                          role: request.role, length: request.length ?? request.text.count, input: input,
                          until: until, caller: request.caller ?? lease.fileHandleForReading) {
            tab, document, operation, status, http, media, blocks, url, body, source in
            answer = Answer(tab: tab, document: document, operation: operation, status: status,
                            http: http, media: media, blocks: blocks, url: url, body: body)
            // The service writes while this side drains, so read here.
            bytes = (try? source?.readToEnd()) ?? Data()
            ready.signal()
        }
        require(ready.wait(timeout: .now() + 9) == .success, "raw reply")
        // Closing earlier would mean Stop instead of a malformed request.
        withExtendedLifetime(lease) {}
        return (answer, bytes)
    }

    func cancel(_ tab: UInt64, _ document: UInt64, until: UInt64? = nil) -> Bool {
        let ready = DispatchSemaphore(value: 0)
        var result = false
        remote().cancel(tab, document: document, until: until ?? BrokerPipe.now + 5_000_000_000) {
            t, d, clean in
            require(t == tab && d == document, "cancel identity")
            result = clean
            ready.signal()
        }
        require(ready.wait(timeout: .now() + 6) == .success, "raw cancel")
        return result
    }

    /// Every refusal echoes the caller's numbers and carries nothing else.
    func refuse(_ request: Request, _ label: String) {
        let (answer, bytes) = send(request)
        let empty = Answer(tab: request.tab, document: request.document,
                           operation: request.operation, status: 10)
        require(answer == empty && bytes.isEmpty, "refusal of \(label)")
        refused += 1
    }

    func load(_ request: Request, _ media: UInt16, _ name: String) {
        guard let file = Bundle.main.resourceURL?.appendingPathComponent(name),
              let expected = try? Data(contentsOf: file) else { exit(1) }
        let (answer, bytes) = send(request)
        let url = Data("https://fixture.test/\(name)".utf8)
        require(answer.status == 0 && answer.media == media && answer.url == url.count &&
                answer.body == expected.count && bytes == url + expected,
                "raw load of \(name): \(answer), \(bytes.count) bytes")
    }

    private(set) var refused = 0

    static func pipe(_ bytes: Data) -> FileHandle {
        let pipe = Pipe()
        require(bytes.count <= 16 * 1024, "pipe capacity")
        pipe.fileHandleForWriting.write(bytes)
        try? pipe.fileHandleForWriting.close()
        return pipe.fileHandleForReading
    }
}
