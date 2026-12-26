import Foundation

private typealias Request = RawPeer.Request

/// Fields that no admitted request can carry, at and just past each limit.
private func fields() -> [(String, Request)] {
    let long = String(repeating: "a", count: BrokerLimits.url + 1)
    return [
        ("tab zero", Request(tab: 0)), ("document zero", Request(document: 0)),
        ("open as operation 0", Request(operation: 0)), ("open as operation 2", Request(operation: 2)),
        ("role 3", Request(operation: 2, role: 3)), ("role 255", Request(role: 255)),
        ("sheet as operation 1", Request(role: 1)), ("operation 66", Request(operation: 66, role: 1)),
        ("last operation", Request(operation: .max, role: 2)),
        ("no length", Request(length: 0)), ("negative length", Request(length: -1)),
        ("lowest length", Request(length: .min)), ("highest length", Request(length: .max)),
        ("address of 8,193 bytes", Request(text: Data(long.utf8))),
        ("name of 257 bytes", Request(operation: 2, role: 1, text: Data(long.utf8.prefix(257)))),
        ("no deadline", Request(deadline: 0)), ("past deadline", Request(deadline: BrokerPipe.now - 1)),
        ("deadline past 35 seconds", Request(deadline: BrokerPipe.now + 40_000_000_000)),
        ("endless deadline", Request(deadline: .max)),
    ]
}

private func unreadable() -> [(String, () -> FileHandle)] {
    let writer = Pipe()
    return [
        ("a device", { FileHandle(forReadingAtPath: "/dev/null")! }),
        ("a file", { FileHandle(forReadingAtPath: Bundle.main.executablePath!)! }),
        ("a pipe's writing end", { writer.fileHandleForWriting }),
        ("a socket", {
            var ends: [Int32] = [0, 0]
            require(socketpair(AF_UNIX, SOCK_STREAM, 0, &ends) == 0, "socket pair")
            Darwin.close(ends[1])
            return FileHandle(fileDescriptor: ends[0], closeOnDealloc: true)
        }),
    ]
}

/// The same document and operation must still load after every refusal. That
/// shows the service changed none of its records before it said no.
func checkMalformed() {
    let peer = RawPeer()
    for (label, request) in fields() { peer.refuse(request, label) }
    for (label, open) in unreadable() { peer.refuse(Request(caller: open()), "lease from \(label)") }
    peer.refuse(Request(caller: RawPeer.pipe(Data([1]))), "lease with a byte")
    let service = peer.connection.processIdentifier
    peer.load(Request(), 1, "color.html")

    let sheet = Request(operation: 2, role: 1, text: Data("color.css".utf8))
    func changed(_ change: (inout Request) -> Void) -> Request {
        var copy = sheet
        change(&copy)
        return copy
    }
    peer.refuse(changed { $0.tab = 2 }, "another tab's document")
    peer.refuse(changed { $0.document = 2 }, "an unopened document")
    peer.refuse(changed { $0.operation = 3 }, "a skipped operation")
    peer.refuse(Request(), "a repeated open")
    peer.refuse(Request(document: 9), "a second live document in one tab")
    require(!peer.cancel(2, 1), "cancel from another tab")
    require(!peer.cancel(1, 7), "cancel of an unopened document")
    require(!peer.cancel(1, 1, until: 0), "cancel without a deadline")
    peer.load(sheet, 2, "color.css")
    peer.refuse(sheet, "a finished operation")
    require(peer.cancel(1, 1) && !peer.cancel(1, 1), "one checked release")
    peer.refuse(Request(), "a released document")

    // These pass admission, so each spends its document. None may load, and
    // each must release cleanly before the next one opens.
    var document: UInt64 = 1
    func spend(_ label: String, _ request: Request) {
        document += 1
        var request = request
        request.document = document
        peer.refuse(request, label)
        request.operation = 2
        request.role = 1
        peer.refuse(request, "a fetch after \(label)")
        require(peer.cancel(1, document), "release after \(label)")
    }
    let text = Data(page.utf8)
    spend("a short address", Request(length: text.count + 1, deadline: BrokerPipe.now + 6_000_000_000))
    spend("a surplus byte", Request(length: text.count - 1))
    for (label, open) in unreadable() { spend("input from \(label)", Request(input: open())) }
    let closed = Pipe()
    try? closed.fileHandleForWriting.close()
    spend("a closed lease", Request(caller: closed.fileHandleForReading))

    for bytes in [Data([0xff, 0xfe]), Data("https://fixture.test/\0".utf8), Data("file:///etc/hosts".utf8),
                  Data("http://fixture.test/".utf8), Data("https://a:b@fixture.test/".utf8)] {
        document += 1
        let (answer, body) = peer.send(Request(document: document, text: bytes))
        require(answer.status != 0 && answer.url == 0 && answer.body == 0 && answer.media == 0 &&
                body.isEmpty, "address \(bytes as NSData)")
        _ = peer.cancel(1, document)
    }
    checkCeiling(peer, from: document + 1)
    require(peer.connection.processIdentifier == service, "one service throughout")
    print("Service refused \(peer.refused) malformed requests and kept its records")
}

/// Eight workers may serve one origin, and 32 documents may be open.
private func checkCeiling(_ peer: RawPeer, from first: UInt64) {
    let tab: UInt64 = 100
    for n in UInt64(0)..<8 { peer.load(Request(tab: tab + n, document: first + n), 1, "color.html") }
    // The ninth waits for a worker inside its own deadline and starts none.
    let ninth = Request(tab: tab + 8, document: first + 8, deadline: BrokerPipe.now + 600_000_000)
    let (late, body) = peer.send(ninth)
    require(late.status == 9 && late.url == 0 && late.body == 0 && body.isEmpty, "a ninth worker")
    for n in UInt64(0)..<9 { require(peer.cancel(tab + n, first + n), "release \(n)") }

    // A document that failed keeps its place until the caller releases it.
    let next = first + 9
    let short = Data(page.utf8).count + 1
    for n in UInt64(0)..<32 {
        peer.refuse(Request(tab: tab + n, document: next + n, length: short), "a short address")
    }
    let last = Request(tab: 200, document: next + 32)
    peer.refuse(last, "a thirty-third document")
    require(peer.cancel(tab, next), "release at the ceiling")
    peer.load(last, 1, "color.html")
    for n in UInt64(1)..<32 { require(peer.cancel(tab + n, next + n), "release \(n)") }
    require(peer.cancel(200, next + 32), "last release")
}
