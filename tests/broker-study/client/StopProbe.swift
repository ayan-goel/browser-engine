import Foundation

// A one-way progress notice on the pinned connection releases only the
// matching writer. Retire the request before the service can observe EOF.
final class StopProbe: NSObject, BrokerProgress {
    private let lock = NSLock()
    private var pending: (UInt64, UInt64, FileHandle)?
    private var retired: UInt64?

    func arm(_ document: UInt64, serial: UInt64, writer: FileHandle) {
        lock.withLock {
            require(pending == nil && retired == nil, "repeated active stop")
            pending = (document, serial, writer)
        }
    }

    func partialReply(_ document: UInt64, serial: UInt64) {
        lock.withLock {
            guard let (generation, id, writer) = pending, generation == document, id == serial else {
                require(false, "stale partial reply notice")
                return
            }
            retired = document
            pending = nil
            do { try writer.close() } catch { require(false, "caller pipe close failed") }
        }
    }

    func permits(_ document: UInt64, _ status: Int32) -> Bool {
        lock.withLock {
            if retired == document {
                return status == Status.stopped.rawValue || status == Status.stale.rawValue
            }
            return status != Status.stopped.rawValue
        }
    }
}

func checkLeaseAdmission(_ proxy: BrokerStudy, pid: Int32, connection: NSXPCConnection, serial: UInt64) {
    let tick: UInt64 = 10
    let cap = tick + 5_000_000_000
    require(!BrokerDeadline.valid(tick, now: tick) && !BrokerDeadline.valid(tick - 1, now: tick) &&
            BrokerDeadline.valid(tick + 1, now: tick) && BrokerDeadline.valid(cap, now: tick) &&
            !BrokerDeadline.valid(cap + 1, now: tick), "lease boundary")
    require(BrokerPayload.read(Status.cancelled.rawValue, 0, 0, nil, now()) == nil,
            "late empty cancellation")

    let deadline = now() + 5_000_000_000
    func refuse(_ limit: UInt64, _ caller: FileHandle) {
        let ready = DispatchSemaphore(value: 0)
        proxy.exchange(7, 1, serial, Action.sheet.rawValue, until: limit, caller: caller) {
            tab, document, number, status, url, body, source in
            require(connection.processIdentifier == pid && tab == 7 && document == 1 && number == serial &&
                    status == Status.refused.rawValue && url == 0 && body == 0 && source == nil,
                    "invalid lease admitted")
            ready.signal()
        }
        waitForReply(ready, deadline)
    }
    // Keep the same live pipe for both bad deadlines. An EOF cannot
    // satisfy either test. No invalid control may consume this serial.
    let pipe = Pipe()
    refuse(now(), pipe.fileHandleForReading)
    refuse(UInt64.max, pipe.fileHandleForReading)
    refuse(deadline, pipe.fileHandleForWriting)
    // Foundation's abstract null handle has no XPC encoding. Use a real fd.
    guard let device = FileHandle(forReadingAtPath: "/dev/null") else { exit(1) }
    refuse(deadline, device)
    do {
        try pipe.fileHandleForWriting.write(contentsOf: Data([1]))
        refuse(deadline, pipe.fileHandleForReading)
        try pipe.fileHandleForWriting.close()
        refuse(deadline, pipe.fileHandleForReading)
    } catch {
        require(false, "lease control setup failed")
    }
}
