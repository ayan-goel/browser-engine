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
        broker.start { value in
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

    private func fetch(until deadline: UInt64) {
        // Refuse a stale envelope before Rust can advance to another
        // exchange. Every call, including a local 404, consumes one serial.
        serial += 1
        require(serial <= 6 && action > 0, "unexpected broker operation")
        let done = DispatchSemaphore(value: 0)
        var result: (Int32, Data, Data)?
        broker.exchange(2, 1, serial, action) { [serial, connection, pid] tab, document, id, status, urlSize, bodySize, source in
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
        guard let (status, url, body) = result, connection.processIdentifier == pid else {
            require(false, "broker identity changed")
            return
        }
        advance(status, url, body)
    }

    func packet(_ sequence: UInt64, until deadline: UInt64) -> Data {
        while action > 0 { fetch(until: deadline) }
        require(action == -Int32(sequence), "missing discovery or raster request")
        // This signed page has at most 4,137 request bytes. A larger reply
        // cannot select the allocation used for the next packet.
        var out = Data(count: 8192)
        let count = out.withUnsafeMutableBytes { bytes in
            page_packet(page, bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)
        }
        require(count > 0 && count <= out.count && Series.now < deadline, "packet preparation")
        return out.prefix(count)
    }

    func accept(_ sequence: UInt64, _ bytes: Data) {
        require(action == -Int32(sequence), "stale renderer reply")
        advance(0, Data(), bytes)
        if sequence == 3 {
            require(action == 0 && serial == 6, "incomplete signed page")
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
        let url = String(decoding: UnsafeBufferPointer(start: address, count: view.url_len), as: UTF8.self)
        return CheckedPixels(address: url, pixels: Data(bytes: pixels, count: view.rgba_len),
                             bottom: Double(view.painted_bottom),
                             link: Double(view.link_top)..<Double(view.link_bottom))
    }
}
