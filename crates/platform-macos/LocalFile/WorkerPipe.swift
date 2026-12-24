import Darwin
import Foundation

/// The host's ends of one run. Only its own serial queue performs I/O.
final class WorkerPipe: @unchecked Sendable {
    enum Failure: Error { case closed, late, malformed }

    let document: UInt32
    private let input = Pipe(), output = Pipe()
    private let queue = DispatchQueue(label: "local.browser-engine.local-page", qos: .userInitiated)
    private var operation: UInt32 = 0
    /// Touched only on the queue, like both handles after launch.
    private var closed = false

    init?(document: UInt32) {
        self.document = document
        // Ignore SIGPIPE for this descriptor only. A worker may exit at any time.
        guard fcntl(input.fileHandleForWriting.fileDescriptor, F_SETNOSIGPIPE, 1) == 0,
              WorkerPipe.nonblocking(input.fileHandleForWriting),
              WorkerPipe.nonblocking(output.fileHandleForReading) else { return nil }
    }

    var workerInput: FileHandle { input.fileHandleForReading }
    var workerOutput: FileHandle { output.fileHandleForWriting }

    /// Drop the worker's ends here, or this process would never see EOF.
    private func release() {
        try? workerInput.close()
        try? workerOutput.close()
    }

    func close() {
        queue.async { [self] in
            closed = true
            release()
            try? input.fileHandleForWriting.close()
            try? output.fileHandleForReading.close()
        }
    }

    /// The first launch also covers signature checks by the system.
    func awaitReady(seconds: Double = 10) async throws {
        try await perform { [self] in
            let header = try read(LocalReply.size, WorkerPipe.deadline(seconds))
            guard LocalReply.isReady(header, document: document) else { throw Failure.malformed }
            release()
        }
    }

    /// Allow one second beyond the worker's own limit, so its exit status
    /// normally names the reason before the host has to kill it.
    func exchange(_ request: LocalRequest, view: LocalRequest.View, clock: UInt32,
                  seconds: Double = 3) async throws -> (LocalReply, Data?) {
        try await perform { [self] in
            operation += 1
            let end = WorkerPipe.deadline(seconds)
            try write(request.encode(document: document, operation: operation, view: view, clock: clock), end)
            guard let reply = LocalReply(try read(LocalReply.size, end), document: document,
                                         operation: operation, view: view) else { throw Failure.malformed }
            return (reply, reply.painted ? try read(view.pixels, end) : nil)
        }
    }

    private func perform<T>(_ work: @escaping () throws -> T) async throws -> T {
        try await withCheckedThrowingContinuation { done in
            queue.async { [self] in
                // INVARIANT: check on the queue before any descriptor use. A
                // run can end while its next operation is on the way here,
                // and a closed FileHandle raises an exception that Swift
                // cannot catch. It would take the whole browser down.
                done.resume(with: Result { if closed { throw Failure.closed } else { return try work() } })
            }
        }
    }

    private static func nonblocking(_ file: FileHandle) -> Bool {
        let flags = fcntl(file.fileDescriptor, F_GETFL)
        return flags >= 0 && fcntl(file.fileDescriptor, F_SETFL, flags | O_NONBLOCK) == 0
    }

    private static func deadline(_ seconds: Double) -> UInt64 {
        clock_gettime_nsec_np(CLOCK_MONOTONIC) + UInt64(seconds * 1e9)
    }

    private func wait(_ fd: Int32, _ event: Int32, _ end: UInt64) throws {
        while true {
            let now = clock_gettime_nsec_np(CLOCK_MONOTONIC)
            guard now < end else { throw Failure.late }
            var item = pollfd(fd: fd, events: Int16(event), revents: 0)
            let count = poll(&item, 1, Int32(min((end - now) / 1_000_000 + 1, 1000)))
            if count > 0 { return }
            if count < 0 && errno != EINTR { throw Failure.closed }
        }
    }

    private func write(_ data: Data, _ end: UInt64) throws {
        let fd = input.fileHandleForWriting.fileDescriptor
        var used = 0
        while used < data.count {
            try wait(fd, POLLOUT, end)
            let count = data.withUnsafeBytes { Darwin.write(fd, $0.baseAddress! + used, data.count - used) }
            if count < 0 && (errno == EAGAIN || errno == EINTR) { continue }
            guard count > 0 else { throw Failure.closed }
            used += count
        }
    }

    private func read(_ size: Int, _ end: UInt64) throws -> Data {
        let fd = output.fileHandleForReading.fileDescriptor
        var data = Data(count: size)
        var used = 0
        while used < size {
            try wait(fd, POLLIN, end)
            let count = data.withUnsafeMutableBytes { Darwin.read(fd, $0.baseAddress! + used, size - used) }
            if count < 0 && (errno == EAGAIN || errno == EINTR) { continue }
            guard count > 0 else { throw Failure.closed }
            used += count
        }
        return data
    }
}
