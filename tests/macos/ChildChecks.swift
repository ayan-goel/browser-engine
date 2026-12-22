import AppKit

// A small independent v2 wire client for a trusted, fixed fixture. Nothing
// from a document can select the helper, operation, viewport or launch flags.
enum ChildChecks {
    typealias Failure = ReaderChecks.Failure

    private enum Action { case retireIdle, interruptBeforeDelivery, reload }

    static func run() throws {
        let host = DispatchQueue.main.sync { ReaderWindow() }
        defer { DispatchQueue.main.sync { host.window.close() } }
        let initial = try render(id: 1, action: .retireIdle)
        try checkSibling(host)
        let lost = try render(id: 2, action: .interruptBeforeDelivery)
        guard lost == nil else { throw Failure("Child frame check failed (late frame)") }
        try checkSibling(host)
        let recovered = try render(id: 3, action: .reload)
        guard let initial, let recovered, initial.0 == recovered.0, initial.1 != recovered.1 else {
            throw Failure("Child frame check failed (manual recovery)")
        }
        print("Signed child checks passed")
    }

    private static func checkSibling(_ host: ReaderWindow) throws {
        try DispatchQueue.main.sync {
            let original = host.page
            let before = try original.snapshot()
            host.newTab()
            host.page.open("guide.html")
            let guide = try host.page.snapshot()
            host.closeTab()
            guard guide.title == "Where the line breaks", host.page === original,
                  try original.snapshot().url == before.url else {
                throw Failure("Child frame check failed (sibling navigation)")
            }
        }
    }

    private static func render(id: UInt64, action: Action) throws -> (Data, Int32)? {
        let request = packet(id)
        let connection = NSXPCConnection(serviceName: "local.browser-engine.hostchecks.renderer")
        connection.remoteObjectInterface = NSXPCInterface(with: RenderService.self)
        let interrupted = DispatchSemaphore(value: 0)
        connection.interruptionHandler = { interrupted.signal() }
        connection.resume()
        defer { connection.invalidate() }
        let done = DispatchSemaphore(value: 0)
        var result: (Data, Int32)?
        let proxy = connection.remoteObjectProxyWithErrorHandler { _ in done.signal() }
        guard let service = proxy as? RenderService else { throw Failure("Missing child interface") }
        service.render(request, operation: id, interrupt: action == .interruptBeforeDelivery) { bytes, pid in
            result = (bytes, pid)
            done.signal()
        }
        // Launch services can throttle consecutive exits. A timeout must fail
        // even in the interrupted case because silence cannot prove retirement.
        guard done.wait(timeout: .now() + 15) == .success else {
            throw Failure("Child frame check failed (no XPC reply)")
        }
        if action == .interruptBeforeDelivery {
            guard result == nil, interrupted.wait(timeout: .now() + 3) == .success else {
                throw Failure("Child frame check failed (missing interruption)")
            }
            return nil
        }
        guard let (bytes, pid) = result, pid > 0, pid != getpid(),
              bytes.count >= 36 + 320 * 240 * 4, bytes.count <= 36 + 320 * 240 * 4 + 65536,
              bytes.prefix(4) == Data([66, 69, 2, 2]),
              bytes[4..<28] == request[4..<28],
              bytes[32..<36] == request[32..<36],
              bytes[36..<40] == Data([23, 78, 86, 255]) else {
            throw Failure("Child frame check failed (header or placement)")
        }
        if action == .retireIdle {
            service.retire()
            guard interrupted.wait(timeout: .now() + 3) == .success else {
                throw Failure("Child frame check failed (idle interruption)")
            }
        }
        return (bytes.dropFirst(32), pid)
    }

    private static func packet(_ id: UInt64) -> Data {
        let html = Data("<body style='margin:0;background:#174e56;height:240px'>".utf8)
        var data = Data([66, 69, 2, 1])
        func append<T: FixedWidthInteger>(_ raw: T) {
            var value = raw.littleEndian
            withUnsafeBytes(of: &value) { data.append(contentsOf: $0) }
        }
        append(UInt64(1))
        append(id)
        append(id)
        append(UInt32(html.count + 6))
        append(UInt16(320))
        append(UInt16(240))
        append(UInt16(html.count))
        data.append(html)
        return data
    }
}
