import Foundation

// One job owns the only write end. Closing it signals the XPC launcher
// without waiting for its request handler to return or touching a PID.
final class RenderLease: @unchecked Sendable {
    let session: RendererCheck
    private let pipe = Pipe()
    private let lock = NSLock()
    private var stopped = false
    private var confirmed = false
    private let onRaster: @MainActor () -> Void

    init(session: RendererCheck = RendererCheck(), onRaster: @escaping @MainActor () -> Void = {}) {
        self.session = session
        self.onRaster = onRaster
    }

    var reader: FileHandle { pipe.fileHandleForReading }
    var wasStopped: Bool { lock.withLock { stopped } }
    var wasReaped: Bool { lock.withLock { confirmed } }

    func stop() {
        lock.withLock {
            if stopped { return }
            stopped = true
            try? pipe.fileHandleForWriting.close()
        }
    }

    func rasterSent() {
        Task { @MainActor in if !self.wasStopped { self.onRaster() } }
    }

    func confirm() {
        lock.withLock {
            if stopped { confirmed = true }
        }
    }
}

// XPC retains its exported object. A weak first-job reference breaks
// the connection cycle and scopes late callbacks to their original job.
final class RasterNotice: NSObject, RendererProgress {
    private weak var first: RenderLease?

    init(_ lease: RenderLease) { first = lease }

    func rasterSent(_ operation: UInt64) {
        if operation == 3 { first?.rasterSent() }
    }
}
