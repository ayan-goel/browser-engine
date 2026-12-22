import Foundation

// A single serial owner retains the frame ticket while two independently
// signed services work. Only the fixed test client links this adapter.
final class PageDriver {
    private let connection: NSXPCConnection
    private let broker: BrokerStudy
    private let page: OpaquePointer
    private var serial: UInt64 = 0
    private var action: Int32 = 1
    private let started = Series.now
    let pid: Int32
    let report = PageReport()

    init(until deadline: UInt64) throws {
        guard let requirement = Identity.nestedRequirement(Pins.service, key: "BrokerCDHash") else {
            throw ReaderChecks.Failure("Missing broker pin")
        }
        let connection = NSXPCConnection(serviceName: Pins.service)
        connection.setCodeSigningRequirement(requirement)
        connection.remoteObjectInterface = NSXPCInterface(with: BrokerStudy.self)
        connection.interruptionHandler = { require(false, "broker interrupted") }
        connection.resume()
        let broker = connection.remoteObjectProxyWithErrorHandler { _ in
            require(false, "broker channel failed")
        } as! BrokerStudy
        let ready = DispatchSemaphore(value: 0)
        var owner: Int32 = 0
        broker.start(until: deadline) { value in
            owner = value
            ready.signal()
        }
        waitForReply(ready, until: deadline, "broker handshake timed out")
        require(owner > 0 && owner == connection.processIdentifier, "wrong broker")
        self.connection = connection
        self.broker = broker
        pid = owner
        page = page_new()
    }

    deinit {
        connection.invalidate()
        page_free(page)
    }

    private func usage(until deadline: UInt64) -> (@escaping PageUsageReply) -> Void {
        { [broker] reply in broker.pageUsage(until: deadline, reply: reply) }
    }

    private func advance(_ status: Int32, _ url: Data, _ body: Data) {
        let previous = action
        action = url.withUnsafeBytes { address in
            body.withUnsafeBytes { bytes in
                page_step(page, previous, status, address.bindMemory(to: UInt8.self).baseAddress,
                          address.count, bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)
            }
        }
        require(action != Int32.min, "page receipt rejected at \(previous)")
    }

    private func exchange(_ operation: Int32, until deadline: UInt64) -> (Int32, Data, Data) {
        // Refuse a stale envelope before Rust can advance to another
        // exchange. Every call, including a local 404, consumes one serial.
        serial += 1
        require(serial <= 6 && action > 0, "unexpected broker operation")
        let done = DispatchSemaphore(value: 0)
        var result: (Int32, Data, Data)?
        // Only the caller retains the writer. A failed wait or process
        // exit must revoke this exchange without waiting for invalidation.
        let caller = Pipe()
        defer { try? caller.fileHandleForWriting.close() }
        broker.exchange(2, 1, serial, operation, until: deadline,
                        caller: caller.fileHandleForReading) { [serial, connection, pid] tab, document, id, status, urlSize, bodySize, source in
            require(connection.processIdentifier == pid && tab == 2 && document == 1 && id == serial,
                    "stale broker reply")
            guard let (url, body) = BrokerPayload.read(status, urlSize, bodySize, source, deadline) else {
                require(false, "invalid broker reply stream")
                return
            }
            result = (status, url, body)
            done.signal()
        }
        waitForReply(done, until: deadline, "broker reply timed out")
        guard let (status, url, body) = result, connection.processIdentifier == pid, Series.now < deadline else {
            require(false, "broker identity changed")
            return (0, Data(), Data())
        }
        require(report.traffic.delivery(url: url.count, body: body.count), "broker byte limit")
        return (status, url, body)
    }

    private func fetch(until deadline: UInt64) {
        let (status, url, body) = exchange(action, until: deadline)
        advance(status, url, body)
        report.host.sampleHeap()
    }

    func packet(_ sequence: UInt64, until deadline: UInt64) -> Data {
        while action > 0 { fetch(until: deadline) }
        require(action == -Int32(sequence), "missing discovery or raster request")
        // This signed page has at most 4,137 request bytes. A larger reply
        // cannot select the allocation used for the next packet.
        var out = Data(count: PageTraffic.staging)
        let count = out.withUnsafeMutableBytes { bytes in
            page_packet(page, bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)
        }
        require(count > 0 && count <= out.count && Series.now < deadline, "packet preparation")
        require(report.traffic.request(count), "request byte limit")
        return out.prefix(count)
    }

    func accept(_ sequence: UInt64, _ bytes: Data, launcher: Study, until deadline: UInt64) {
        require(action == -Int32(sequence), "stale renderer reply")
        require(report.traffic.reply(bytes.count), "reply byte limit")
        advance(0, Data(), bytes)
        report.host.sampleHeap()
        // Neither service may issue a partial report or reuse the page
        // after reporting. Keep these controls inside their row deadlines.
        if sequence == 1 {
            report.expectRefusal(until: deadline, request: usage(until: deadline))
            report.expectRefusal(until: deadline, request: launcher.pageUsage)
        }
        if sequence == 3 {
            require(action == 0 && serial == 6, "incomplete signed page")
            report.collect("Broker", until: deadline, request: usage(until: deadline))
            report.collect("Launcher", until: deadline, request: launcher.pageUsage)
            report.expectRefusal(until: deadline, request: usage(until: deadline))
            report.expectRefusal(until: deadline, request: launcher.pageUsage)
            require(connection.processIdentifier == pid, "broker changed during measurement")
            fputs("Signed page matched six deliveries and three renderer replies in \(Series.now - started) ns\n", stderr)
        }
    }
}

extension PageDriver {
    func presentation() throws -> CheckedPixels {
        var view = PageDisplay()
        guard page_display(page, &view), view.width == 1024, view.height == 1800,
              view.link_top < view.link_bottom, view.link_bottom <= view.painted_bottom,
              view.painted_bottom <= view.height, view.rgba_len == 1024 * 1800 * 4, (1...64).contains(view.url_len),
              let address = view.url, let pixels = view.rgba else {
            throw ReaderChecks.Failure("No committed page")
        }
        // Rust owns the page until the next call. Copy both slices before
        // crossing onto the main actor and releasing the process driver.
        require(report.traffic.pixels(view.rgba_len), "presentation byte limit")
        let url = String(decoding: UnsafeBufferPointer(start: address, count: view.url_len), as: UTF8.self)
        return CheckedPixels(address: url, pixels: Data(bytes: pixels, count: view.rgba_len),
                             bottom: Double(view.painted_bottom),
                             link: Double(view.link_top)..<Double(view.link_bottom))
    }
}

#if PAGE_PRESSURE
extension PageDriver {
    func reachBarrier(until deadline: UInt64) {
        // The final image fault must still traverse the original broker
        // pipe. A prior cancellation or a replacement child cannot pass.
        for image in [Action.png, .jpeg, .gif] {
            require(action == image.rawValue, "unexpected image")
            fetch(until: deadline)
        }
        require(serial == 5 && action == Action.missing.rawValue, "wrong barrier")
    }

    func cancelRead(_ launcher: Study, until deadline: UInt64) {
        let (status, url, body) = exchange(Action.cancelRead.rawValue, until: deadline)
        require(serial == 6 && status == Status.cancelled.rawValue && url.isEmpty && body.isEmpty,
                "missing controlled read cancellation")
        // Deliver the empty failure to the pending image slot. A local 404
        // would advance to raster and cannot satisfy cancellation.
        var view = PageDisplay()
        require(page_step(page, action, status, nil, 0, nil, 0) == Int32.min &&
                !page_display(page, &view), "cancelled page advanced")
        require(page_step(page, action, Status.missing.rawValue, nil, 0, nil, 0) == Int32.min &&
                !page_display(page, &view), "late 404 revived cancelled page")
        report.host.sampleHeap()
        report.collect("Broker", until: deadline, request: usage(until: deadline))
        report.collect("Stopped launcher", until: deadline, request: launcher.stopScans)
        report.expectRefusal(until: deadline, request: usage(until: deadline))
        report.expectRefusal(until: deadline, request: launcher.stopScans)
        require(connection.processIdentifier == pid, "cancelled broker changed")
        report.finishCancellation()
    }
}
#endif
