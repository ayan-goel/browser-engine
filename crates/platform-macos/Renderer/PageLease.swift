import Foundation

// Each call consumes one lease. Stop can run from another thread even
// while the owner waits for XPC. No caller ever signals a child PID.
final class PageLease: @unchecked Sendable {
    private let pipe = Pipe()
    private let lock = NSLock()
    private var spent = false
    private var stopped = false
    private let onSent: ((PageLease) -> Void)?

    init(onSent: ((PageLease) -> Void)? = nil) { self.onSent = onSent }

    var isStopped: Bool { lock.withLock { stopped } }

    func take() -> FileHandle? {
        lock.withLock {
            guard !spent && !stopped else { return nil }
            spent = true
            return pipe.fileHandleForReading
        }
    }

    func stop() {
        lock.withLock {
            stopped = true
            try? pipe.fileHandleForWriting.close()
        }
    }

    func finish() {
        lock.withLock { try? pipe.fileHandleForWriting.close() }
    }

    fileprivate func notify() {
        if !isStopped { onSent?(self) }
    }
}

final class PageNotice: NSObject, PageProgress {
    private let lock = NSLock()
    private weak var lease: PageLease?
    private var current: UInt64 = 0

    func watch(_ lease: PageLease?, operation: UInt64) {
        lock.withLock {
            self.lease = lease
            current = operation
        }
    }

    func inputSent(_ operation: UInt64) {
        // A late progress notice must never stop a newer operation.
        let target = lock.withLock { current == operation ? lease : nil }
        target?.notify()
    }
}
