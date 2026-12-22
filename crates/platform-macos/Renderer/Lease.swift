import Foundation

// One job owns the only write end. Closing it signals the XPC launcher
// without waiting for its request handler to return or touching a PID.
final class RenderLease: NSObject, RendererProgress, @unchecked Sendable {
    private let pipe = Pipe()
    private let lock = NSLock()
    private var stopped = false
    private var confirmed = false
    private let onRaster: @MainActor () -> Void

    init(onRaster: @escaping @MainActor () -> Void = {}) {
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
        Task { @MainActor in self.onRaster() }
    }

    func confirm() {
        lock.withLock {
            if stopped { confirmed = true }
        }
    }
}
