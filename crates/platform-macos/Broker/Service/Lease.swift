import Darwin
import Foundation

// The Rust owner polls synchronously on its document queue. Only the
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

    init?(_ reader: FileHandle, until deadline: UInt64) {
        guard BrokerLimits.valid(deadline), BrokerPipe.acceptsCaller(reader) else { return nil }
        self.reader = reader
        self.deadline = deadline
        // Stop may already have closed the writer before XPC dispatch.
        // Retain a slot for its queued release receipt. The first check
        // before reading any input prevents launch on that closed lease.
        guard check() != .invalid else { return nil }
    }

    func check(partial: Bool = false) -> State {
        guard state == .live else { return state }
        // Check readiness without waiting on a caller-supplied descriptor.
        // A byte or a failed descriptor must never certify caller Stop.
        var event = pollfd(fd: reader.fileDescriptor, events: Int16(POLLIN | POLLHUP), revents: 0)
        // A signal is neither Stop nor a bad pipe. Retry within the deadline
        // as the renderer launcher does.
        var ready: Int32
        repeat {
            ready = Darwin.poll(&event, 1, 0)
        } while ready < 0 && errno == EINTR && BrokerPipe.now < deadline
        if ready != 0 {
            var byte: UInt8 = 0
            let closed = ready > 0 && event.revents & Int16(POLLERR | POLLNVAL) == 0 &&
                event.revents & Int16(POLLIN | POLLHUP) != 0 && Darwin.read(event.fd, &byte, 1) == 0
            state = closed ? .stopped : .invalid
        } else if BrokerPipe.now >= deadline {
            state = .expired
        } else if partial, let onPartial, !notified {
            notified = true
            onPartial()
        }
        return state
    }

    func exchange(_ handle: OpaquePointer, operation: UInt64, role: UInt8,
                  name: Data, output: inout Data) -> BrokerResult {
        let context = Unmanaged.passUnretained(self).toOpaque()
        // Both buffers and the callback context stay borrowed through the
        // synchronous Rust exchange on this document's only owner queue.
        return withExtendedLifetime(self) {
            name.withUnsafeBytes { input in
                output.withUnsafeMutableBytes { bytes in
                    broker_exchange(handle, operation, role,
                                    input.bindMemory(to: UInt8.self).baseAddress, input.count,
                                    bytes.bindMemory(to: UInt8.self).baseAddress, { pointer, partial in
                        guard let pointer else { return State.invalid.rawValue }
                        let lease = Unmanaged<BrokerLease>.fromOpaque(pointer).takeUnretainedValue()
                        return lease.check(partial: partial).rawValue
                    }, context)
                }
            }
        }
    }
}
