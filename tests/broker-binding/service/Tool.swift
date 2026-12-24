import Darwin
import Foundation

// A single serial document queue owns both pipe ends and every Process
// operation. Foundation alone consumes the wait status, even on failure.
final class Tool {
    private let task = Process()
    private let input = Pipe()
    private let output = Pipe()
    private let exited = DispatchSemaphore(value: 0)
    private var started = false

    func launch(_ document: UInt64, lease: BrokerLease) throws {
        let url = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Controlled")
        let helper = try BoundHelper(url, identifier: BrokerPins.child, key: "NestedCDHash")
        let sink = try FileHandle(forWritingTo: URL(fileURLWithPath: "/dev/null"))
        defer { try? sink.close() }
        task.arguments = ["--child", "1", String(document)]
        task.environment = [:]
        task.currentDirectoryURL = URL(fileURLWithPath: "/", isDirectory: true)
        task.standardInput = input
        task.standardOutput = output
        task.standardError = sink
        task.terminationHandler = { [exited] _ in exited.signal() }

        let marker = Pipe()
        let reader = marker.fileHandleForReading
        let writer = marker.fileHandleForWriting
        var byte: UInt8 = 0
        // An inheritable, unrelated writer must disappear before the
        // first request, while the very same child still owes its reply.
        let sources = [input.fileHandleForReading, output.fileHandleForWriting, sink]
        guard sources.allSatisfy({ $0.fileDescriptor > 2 }),
              fcntl(writer.fileDescriptor, F_SETFD, 0) == 0,
              fcntl(writer.fileDescriptor, F_GETFD) == 0, BrokerPipe.acceptsCaller(reader),
              Darwin.read(reader.fileDescriptor, &byte, 1) == -1, errno == EAGAIN,
              configurePipes(), lease.check() == .live else { throw Failure.setup }
        try helper.run(task)
        started = true
        try writer.close()
        guard Darwin.read(reader.fileDescriptor, &byte, 1) == 0 else { throw Failure.inheritance }
    }

    enum Failure: Error { case setup, inheritance, transfer }

    private func configurePipes() -> Bool {
        let fd = input.fileHandleForWriting.fileDescriptor
        let flags = fcntl(fd, F_GETFL)
        return fd > 2 && flags >= 0 && flags & O_ACCMODE == O_WRONLY &&
            fcntl(fd, F_SETFL, flags | O_NONBLOCK) == 0 && fcntl(fd, F_SETNOSIGPIPE, 1) == 0 &&
            BrokerPipe.acceptsCaller(output.fileHandleForReading)
    }

    // One fixed request fits in PIPE_BUF. Partial writes are fatal. Match
    // every reply byte against the local fixture, never a child-supplied size.
    func exchange(_ request: Data, expected: Data, lease: BrokerLease) throws {
        let fd = input.fileHandleForWriting.fileDescriptor
        guard request.count <= PIPE_BUF, lease.check() == .live,
              request.withUnsafeBytes({ Darwin.write(fd, $0.baseAddress, $0.count) }) == request.count
        else { throw Failure.transfer }
        var event = pollfd(fd: output.fileHandleForReading.fileDescriptor, events: Int16(POLLIN), revents: 0)
        var bytes = Data(count: expected.count)
        var used = 0
        while used < expected.count && lease.check() == .live {
            let ready = poll(&event, 1, 5)
            if ready == 0 || (ready < 0 && errno == EINTR) { continue }
            guard ready > 0, lease.check() == .live else { throw Failure.transfer }
            let n = bytes.withUnsafeMutableBytes { raw in
                Darwin.read(event.fd, raw.baseAddress!.advanced(by: used), raw.count - used)
            }
            if n < 0 && (errno == EINTR || errno == EAGAIN) { continue }
            guard n > 0 else { throw Failure.transfer }
            used += n
        }
        guard used == expected.count, bytes == expected, lease.check() == .live else { throw Failure.transfer }
    }

    func awaitStop(_ lease: BrokerLease) -> Bool {
        // Require an actual incomplete header with no buffered suffix.
        // Keep the five-millisecond lease checks while the caller decides.
        var byte: UInt8 = 0
        let fd = output.fileHandleForReading.fileDescriptor
        guard Darwin.read(fd, &byte, 1) == -1 && errno == EAGAIN else { return false }
        while lease.check(partial: true) == .live {
            var event = pollfd(fd: fd, events: Int16(POLLIN), revents: 0)
            let ready = poll(&event, 1, 5)
            if ready != 0 && !(ready < 0 && errno == EINTR) { return false }
        }
        return lease.check() == .stopped
    }

    private func closeInput() {
        do { try input.fileHandleForWriting.close() } catch { _exit(1) }
    }

    func finish(stopped: Bool, resistant: Bool) -> Bool {
        guard started else { return true }
        // Only this study accepts SIGTERM for its cooperative control.
        // Never use kill(processIdentifier, ...). Foundation can reap at
        // any time, freeing that PID for another process.
        let grace = DispatchTime.now() + .milliseconds(250)
        // End a normal child by closing its input. After Stop, keep that end
        // open until the child is gone, as the Rust owner does. The child
        // takes a hangup there as the loss of its parent and leaves, which
        // would hide whether it ignored SIGTERM.
        if stopped { task.terminate() } else { closeInput() }
        let timely = exited.wait(timeout: grace) == .success
        // A delayed callback alone is inconclusive. Require the negative
        // control still running at the first deadline, never as a signal target.
        if stopped && resistant && (timely || !task.isRunning) { _exit(1) }
        // Observe late disposition separately for the bounded self-exiting
        // fixture. This cannot restore a missed cleanup or permit slot reuse.
        if !timely && exited.wait(timeout: .now() + 6) != .success { _exit(1) }
        if stopped { closeInput() }
        let fd = output.fileHandleForReading.fileDescriptor
        var byte: UInt8 = 0
        guard Darwin.read(fd, &byte, 1) == 0 else { _exit(1) }
        do { try output.fileHandleForReading.close() } catch { _exit(1) }
        if stopped && resistant {
            guard task.terminationReason == .exit, task.terminationStatus == 1 else { _exit(1) }
            return false
        }
        guard timely, DispatchTime.now() < grace else { return false }
        if stopped {
            return task.terminationReason == .uncaughtSignal && task.terminationStatus == SIGTERM
        }
        return task.terminationReason == .exit && task.terminationStatus == 0
    }
}
