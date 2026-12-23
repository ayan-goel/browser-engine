import Foundation

private final class PaintNotice: NSObject, PageProgress {
    let checkpoint = DispatchSemaphore(value: 0)

    func inputSent(_ operation: UInt64) {
        require(operation == 32, "Ordinary delivery cannot prove paint")
        checkpoint.signal()
    }
}

// The disposable writer exits without sending Stop or closing its lease
// explicitly. Only the separate XPC witness can examine the receipt.
func holdLease() -> Never {
    var marker: UInt8 = 0
    require(read(STDIN_FILENO, &marker, 1) == 1 && marker == 32)
    _exit(73)
}

func paint(loss: Bool, bound: Bool) {
    let notice = PaintNotice()
    let connection = NSXPCConnection(serviceName: Identity.launcher)
    connection.setCodeSigningRequirement(Identity.nestedRequirement(Identity.launcher)!)
    connection.remoteObjectInterface = NSXPCInterface(with: PageRenderer.self)
    connection.exportedInterface = NSXPCInterface(with: PageProgress.self)
    connection.exportedObject = notice
    connection.resume()
    defer { connection.invalidate() }
    let renderer = connection.remoteObjectProxyWithErrorHandler { _ in exit(2) } as! PageRenderer
    let window = PageWindow(width: 320, height: 240, offset: 0)
    let html = "<body style='margin:0;background:#112233;height:240px'>" +
        "<a href='guide.html' style='display:block;background:#174e56;width:64px;height:32px'></a>"
    var service: Int32?
    var children = Set<Int32>()

    func issue(_ number: UInt64, _ expected: PageReceipt) -> Data? {
        let id = PageOperation(tab: 1, document: 32, operation: number)
        let call = PageCall(id: id, mode: 3, window: window)
        let packet = call.fixture(html)
        let deadline = MessagePipe.now + PageChannel.duration
        let life = Pipe()
        defer { withExtendedLifetime(life) {} }
        let caller = number == 32 && loss ? FileHandle.standardInput : life.fileHandleForReading
        let done = DispatchSemaphore(value: 0)
        var data: Data?
        renderer.render(tab: id.tab, document: id.document, operation: number, mode: call.mode,
                        request: MessagePipe.send(packet)!, count: packet.count,
                        until: deadline, caller: caller) { code, pid, source, length in
            require(code == expected.rawValue, "Unexpected paint receipt \(code) for \(number)")
            if expected == .refused {
                require(pid == 0)
            } else {
                require(pid > 0 && children.insert(pid).inserted)
            }
            if expected == .complete {
                data = MessagePipe.read(source, count: length, limit: call.limit, deadline: deadline)
                require(data != nil && call.validate(data!) == .accepted)
            } else {
                require(source == nil && length == 0)
            }
            done.signal()
        }
        if number == 32 {
            require(notice.checkpoint.wait(timeout: .now() + 5) == .success)
            if loss {
                var marker: UInt8 = 32
                require(write(STDOUT_FILENO, &marker, 1) == 1)
            } else {
                try! life.fileHandleForWriting.close()
            }
        }
        require(done.wait(timeout: .now() + 5) == .success && MessagePipe.now < deadline)
        let pid = connection.processIdentifier
        require(pid > 0 && (service == nil || service == pid))
        service = pid
        return data
    }

    let first = issue(31, .complete)!
    _ = issue(32, bound ? .unconfirmed : .stopped)
    if bound {
        _ = issue(33, .refused)
    } else {
        let recovery = issue(33, .complete)!
        // Only the operation number may change in the recovered packet.
        require(first.prefix(20) == recovery.prefix(20) && first.dropFirst(28) == recovery.dropFirst(28))
    }
}
