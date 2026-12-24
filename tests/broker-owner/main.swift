import Foundation

func require(_ condition: Bool, _ step: String) {
    guard condition else {
        fputs("Rust broker check failed at \(step)\n", stderr)
        exit(1)
    }
}

final class Progress: NSObject, BrokerNotice {
    private let lock = NSLock()
    private var partials = Set<UInt64>()
    let blocked = DispatchSemaphore(value: 0)

    func partial(_ document: UInt64) {
        require(lock.withLock { partials.insert(document).inserted }, "duplicate notice")
        blocked.signal()
    }

    func awaitPrefix(_ document: UInt64) {
        require(blocked.wait(timeout: .now() + 3) == .success &&
                lock.withLock { partials.contains(document) }, "blocked prefix")
    }
}

let progress = Progress()
let peer = NSXPCConnection(serviceName: BrokerPins.service)
guard let pin = Identity.nestedRequirement(BrokerPins.service, key: "BrokerCDHash") else { exit(1) }
peer.setCodeSigningRequirement(pin)
peer.remoteObjectInterface = NSXPCInterface(with: BrokerChannel.self)
peer.exportedInterface = NSXPCInterface(with: BrokerNotice.self)
peer.exportedObject = progress
peer.resume()

// Require actual remote replies even for refusals. A locally retired
// BrokerClient callback would hide whether the service saw lease EOF.
let remote = peer.remoteObjectProxyWithErrorHandler { _ in
    require(false, "XPC interruption")
} as! BrokerChannel
let address = Data("https://fixture.test/color.html".utf8)
let fixture = try Data(contentsOf: Bundle.main.resourceURL!.appendingPathComponent("color.html"))

func release(_ document: UInt64, clean: Bool) {
    let reply = DispatchSemaphore(value: 0)
    let deadline = BrokerPipe.now + 5_000_000_000
    remote.cancel(1, document: document, until: deadline) { tab, doc, result in
        require(tab == 1 && doc == document && result == clean && BrokerPipe.now < deadline,
                "release \(document)")
        reply.signal()
    }
    require(reply.wait(timeout: .now() + 5) == .success, "release deadline")
}

enum Trial { case open, stop, lostLease, failedExit, refused }

func exchange(_ document: UInt64, _ trial: Trial, tab: UInt64 = 1) {
    let held = [.stop, .lostLease, .failedExit].contains(trial)
    let op: UInt64 = held ? 2 : 1
    let bytes = held ? Data("held.png".utf8) : address
    let lease = Pipe()
    let reply = DispatchSemaphore(value: 0)
    let deadline = BrokerPipe.now + 9_000_000_000
    let input = BrokerPipe.send(bytes, deadline: deadline)!
    remote.exchange(tab, document: document, operation: op, role: held ? 2 : 0,
                    length: bytes.count, input: input, until: deadline,
                    caller: lease.fileHandleForReading) { t, d, seq, status, http, media, mask, url, body, source in
        require(t == tab && d == document && seq == op && http == 0 && mask == 0, "identity")
        if trial == .open {
            require(status == 0 && media == 1 && url == address.count && body == fixture.count, "HTML")
            let packet = BrokerPipe.read(source, count: url + body, limit: 8192 + 65536, deadline: deadline)
            require(packet == address + fixture, "exact wire 3 delivery")
        } else {
            require(status == 10 && media == 0 && url == 0 && body == 0 && source == nil,
                    "empty refusal for \(document)")
        }
        reply.signal()
    }
    if held {
        progress.awaitPrefix(document)
        if trial != .failedExit { try! lease.fileHandleForWriting.close() }
        if trial == .stop { release(document, clean: true) }
    }
    withExtendedLifetime(lease) {
        require(reply.wait(timeout: .now() + 9) == .success && BrokerPipe.now < deadline, "reply deadline")
    }
}

exchange(1, .open)
let service = peer.processIdentifier
require(service > 0 && service != getpid(), "service")
exchange(1, .stop)
exchange(1, .refused)
exchange(2, .open)
exchange(2, .lostLease)
release(2, clean: true)
exchange(3, .open)
release(3, clean: true)

// Leave the writer open until the fixture exits 1. A different tab used
// to slip through after that failure and before explicit release.
exchange(4, .open)
exchange(4, .failedExit)
exchange(5, .refused, tab: 2)
release(4, clean: false)
exchange(6, .refused, tab: 2)
require(service == peer.processIdentifier, "service continuity")
peer.invalidate()
print("Active Stop, lease loss, recovery and immediate failed-cleanup refusal passed")
