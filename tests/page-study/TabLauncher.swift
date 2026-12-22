import Foundation

// All five fixed operations run on the serial test driver. AppKit work
// stays on the main actor while the driver waits for each bounded result.
struct TabLauncher {
    let connection: NSXPCConnection
    let remote: Study
    let pid: Int32

    static func replacement(until deadline: UInt64, seen: inout Set<Int32>) throws -> Self {
        guard let pin = Identity.nestedRequirement(TabRaster.spare, key: "ReplacementCDHash") else {
            throw ReaderChecks.Failure("Missing replacement pin")
        }
        let connection = NSXPCConnection(serviceName: TabRaster.spare)
        connection.setCodeSigningRequirement(pin)
        connection.remoteObjectInterface = NSXPCInterface(with: Study.self)
        connection.interruptionHandler = { require(false, "replacement interrupted") }
        connection.resume()
        let remote = connection.remoteObjectProxyWithErrorHandler { _ in
            require(false, "replacement channel failed")
        } as! Study
        let ready = DispatchSemaphore(value: 0)
        var pid: Int32 = 0
        remote.start { owner in
            pid = owner
            ready.signal()
        }
        waitForReply(ready, until: deadline, "replacement handshake")
        require(pid > 0 && pid == connection.processIdentifier && seen.insert(pid).inserted,
                "replacement identity")
        return Self(connection: connection, remote: remote, pid: pid)
    }

    func expectRefusal(_ row: TabRaster) {
        let done = DispatchSemaphore(value: 0)
        let deadline = Series.now + 5_000_000_000
        remote.reloadTab(row.rawValue) { source, count, child, spawn, elapsed in
            require(source == nil && count == 0 && child == 0 && spawn == 0 && elapsed == 0,
                    "wrong tab operation reached a child")
            done.signal()
        }
        waitForReply(done, until: deadline, "missing tab refusal")
    }

    func raster(_ row: TabRaster, until deadline: UInt64, seen: inout Set<Int32>,
                during: () throws -> Void) throws -> Data? {
        let done = DispatchSemaphore(value: 0)
        let start = Series.now
        var result: (Data, Int32, UInt64, UInt64)?
        remote.reloadTab(row.rawValue) { source, count, child, spawn, elapsed in
            guard let data = MessagePipe.read(source, count: count, limit: Series.maxReply,
                                               deadline: deadline) else {
                require(false, "invalid signed raster pipe")
                return
            }
            result = (data, child, spawn, elapsed)
            done.signal()
        }
        try during()
        waitForReply(done, until: deadline, "tab raster timeout")
        guard let (bytes, child, spawn, elapsed) = result, child > 0, seen.insert(child).inserted,
              connection.processIdentifier == pid, spawn > 0, spawn <= elapsed,
              elapsed <= Series.now - start else { throw ReaderChecks.Failure("Invalid child receipt") }
        fputs("Tab operation \(row.rawValue) launcher=\(pid) child=\(child) child_ns=\(elapsed)\n", stderr)
        if row == .loadingExit {
            require(bytes.isEmpty, "premature exit published pixels")
            return nil
        }
        // Validate the complete v2 envelope, pixel plane and hits. Copy the
        // plane from the worker's reply, never from the signed oracle.
        guard bytes == row.packet("reply"), bytes.count >= 36 + 1024 * 1800 * 4 else {
            throw ReaderChecks.Failure("Wrong tab generation or raster")
        }
        return bytes.subdata(in: 36..<(36 + 1024 * 1800 * 4))
    }

    func loseIdleOwner() {
        let lost = DispatchSemaphore(value: 0)
        let deadline = Series.now + 5_000_000_000
        require(connection.processIdentifier == pid, "idle launcher changed")
        connection.interruptionHandler = { lost.signal() }
        remote.retireIdleLauncher()
        // A local invalidate or missing reply does not prove interruption.
        waitForReply(lost, until: deadline, "idle launcher did not interrupt")
        connection.invalidate()
    }
}
