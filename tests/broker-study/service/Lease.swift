import Darwin
import Foundation

// The Rust owner polls synchronously under the service lock. Only the
// client's writer can signal Stop, independently of XPC dispatch order.
final class BrokerLease {
    enum State: Int32 {
        case live, stopped, expired, invalid
    }

    private let reader: FileHandle
    let deadline: UInt64
    private var state = State.live
    var onPartial: (() -> Void)?
    private var notified = false
    var stoppedAfterNotice: Bool { notified && state == .stopped }

    init?(_ reader: FileHandle, until deadline: UInt64) {
        guard BrokerDeadline.valid(deadline), MessagePipe.acceptsCaller(reader) else { return nil }
        self.reader = reader
        self.deadline = deadline
        guard check() == .live else { return nil }
    }

    func check(partial: Bool = false) -> State {
        guard state == .live else { return state }
        // Check readiness without waiting on a caller-supplied descriptor.
        // A byte or a failed descriptor must never certify caller Stop.
        var event = pollfd(fd: reader.fileDescriptor, events: Int16(POLLIN), revents: 0)
        // A signal is neither Stop nor a bad pipe. Retry within the deadline
        // as the renderer launcher does.
        var ready: Int32
        repeat {
            ready = Darwin.poll(&event, 1, 0)
        } while ready < 0 && errno == EINTR && MessagePipe.now < deadline
        if ready != 0 {
            var byte: UInt8 = 0
            let closed = ready > 0 && event.revents & Int16(POLLERR | POLLNVAL) == 0 &&
                event.revents & Int16(POLLIN | POLLHUP) != 0 && Darwin.read(event.fd, &byte, 1) == 0
            state = closed ? .stopped : .invalid
        } else if MessagePipe.now >= deadline {
            state = .expired
        } else if partial, let onPartial, !notified {
            notified = true
            onPartial()
        }
        return state
    }

    func exchange(_ tab: OpaquePointer, _ document: UInt64, _ operation: Int32) -> StudyReply {
        // The callback and context are borrowed only inside this call.
        // Use the original monotonic clock even when Rust Instant differs.
        let context = Unmanaged.passUnretained(self).toOpaque()
        return withExtendedLifetime(self) {
            study_exchange(tab, document, operation, { pointer, partial in
                guard let pointer else { return State.invalid.rawValue }
                let lease = Unmanaged<BrokerLease>.fromOpaque(pointer).takeUnretainedValue()
                return lease.check(partial: partial).rawValue
            }, context)
        }
    }
}
