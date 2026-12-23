import Foundation

func require(_ condition: Bool, _ label: String) {
    guard condition else {
        fputs("Broker binding failed at \(label)\n", stderr)
        exit(1)
    }
}

final class Progress: NSObject, BrokerNotice {
    let stalled = DispatchSemaphore(value: 0)
    func partial(_ document: UInt64) {
        require(document == 2, "unexpected partial reply")
        stalled.signal()
    }
}

let resistant = CommandLine.arguments.dropFirst().first == "resistant"
let progress = Progress()
let peer = NSXPCConnection(serviceName: BrokerPins.service)
guard let pin = Identity.nestedRequirement(BrokerPins.service, key: "BrokerCDHash") else { exit(1) }
peer.setCodeSigningRequirement(pin)
peer.remoteObjectInterface = NSXPCInterface(with: BrokerChannel.self)
peer.exportedInterface = NSXPCInterface(with: BrokerNotice.self)
peer.exportedObject = progress
peer.resume()

// Use actual callbacks for negative evidence. Interruption, expiry or a
// local client failure must never count as the service refusing release.
let broker = peer.remoteObjectProxyWithErrorHandler { _ in
    require(false, "XPC error")
} as! BrokerChannel
let fixture = try Data(contentsOf: Bundle.main.resourceURL!.appendingPathComponent("color.html"))
let address = Data("https://fixture.test/color.html".utf8)

func send(_ document: UInt64, held: Bool = false, rejected: Bool = false) {
    let sequence: UInt64 = held ? 2 : 1
    let name = held ? Data("held.png".utf8) : address
    let lease = Pipe()
    let deadline = BrokerPipe.now + 8_000_000_000
    let done = DispatchSemaphore(value: 0)
    let input = BrokerPipe.send(name, deadline: deadline)!
    broker.exchange(1, document: document, operation: sequence, role: held ? 2 : 0,
                    length: name.count, input: input, until: deadline, caller: lease.fileHandleForReading) {
        tab, doc, op, status, http, media, mask, url, body, source in
        require(tab == 1 && doc == document && op == sequence && http == 0 && mask == 0, "ticket")
        if held || rejected {
            require(status == 10 && media == 0 && url == 0 && body == 0 && source == nil, "retired")
        } else {
            require(status == 0 && media == 1 && url == address.count && body == fixture.count, "fields")
            let packet = BrokerPipe.read(source, count: url + body, limit: 8192 + 65536, deadline: deadline)
            require(packet == address + fixture, "exact delivery")
        }
        done.signal()
    }
    if held {
        require(progress.stalled.wait(timeout: .now() + 3) == .success, "partial reply")
        try! lease.fileHandleForWriting.close()
    }
    withExtendedLifetime(lease) {
        require(done.wait(timeout: .now() + 8) == .success && BrokerPipe.now < deadline, "reply")
    }
}

func release(_ document: UInt64, clean: Bool) {
    let done = DispatchSemaphore(value: 0)
    let deadline = BrokerPipe.now + 5_000_000_000
    broker.cancel(1, document: document, until: deadline) { tab, doc, result in
        require(tab == 1 && doc == document && result == clean && BrokerPipe.now < deadline, "release")
        done.signal()
    }
    require(done.wait(timeout: .now() + 5) == .success, "release deadline")
}

send(1)
let service = peer.processIdentifier
require(service > 0 && service != getpid(), "service identity")
release(1, clean: true)
send(2)
send(2, held: true)
release(2, clean: !resistant)
send(2, rejected: true)
send(3, rejected: resistant)
if !resistant { release(3, clean: true) }
require(peer.processIdentifier == service, "service continuity")
peer.invalidate()
print(resistant ? "Ignored TERM, late exit and failed release blocked replacement"
                : "Exact delivery, partial TERM, checked release and explicit recovery passed")
