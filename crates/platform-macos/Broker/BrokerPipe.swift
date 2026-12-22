import Foundation
import Darwin

// NSXPCConnection decodes object arguments before dispatch. Keep bulk bytes
// out of its archive and transfer a single read end with a scalar count.
enum BrokerPipe {
    static var now: UInt64 { clock_gettime_nsec_np(CLOCK_MONOTONIC) }
    // Each admitted document can transfer independently. Limit retained
    // writers even if the peer never drains an earlier response.
    private static let slots = DispatchSemaphore(value: 16)

    static func send(_ bytes: Data, deadline: UInt64) -> FileHandle? {
        guard now < deadline, !bytes.isEmpty, slots.wait(timeout: .now()) == .success else { return nil }
        let pipe = Pipe()
        let output = pipe.fileHandleForWriting
        // A synchronous write could deadlock before XPC transmits the read
        // end. On failure the receiver must see a short packet or no EOF.
        DispatchQueue.global(qos: .userInitiated).async {
            defer {
                slots.signal()
                try? output.close()
            }
            let fd = output.fileDescriptor
            guard configure(fd, O_WRONLY), fcntl(fd, F_SETNOSIGPIPE, 1) == 0 else { return }
            bytes.withUnsafeBytes { raw in
                guard let start = raw.baseAddress else { return }
                var used = 0
                while used < raw.count && ready(fd, POLLOUT, deadline) {
                    let n = Darwin.write(fd, start.advanced(by: used), raw.count - used)
                    if n < 0 && (errno == EAGAIN || errno == EINTR) { continue }
                    guard n > 0 else { return }
                    used += n
                }
            }
        }
        return pipe.fileHandleForReading
    }

    static func read(_ source: FileHandle?, count: Int, limit: Int,
                     deadline: UInt64, live: () -> Bool = { true }) -> Data? {
        guard live() else { return nil }
        guard count > 0 else { return count == 0 && source == nil ? Data() : nil }
        // INVARIANT: Only the receiver sets the ceiling. Require a read-only
        // pipe before allocating or touching bytes supplied by another process.
        guard count <= limit, now < deadline, let source else { return nil }
        let fd = source.fileDescriptor
        defer { withExtendedLifetime(source) {} }
        guard fd >= 3, configure(fd, O_RDONLY), live() else { return nil }
        var data = Data(count: count)
        let complete = data.withUnsafeMutableBytes { raw -> Bool in
            guard let start = raw.baseAddress else { return false }
            var used = 0
            while ready(fd, POLLIN, deadline, live) {
                // Read past the claimed boundary without growing the packet.
                // A valid prefix followed by a second message is invalid.
                var extra: UInt8 = 0
                let n = used == count ? Darwin.read(fd, &extra, 1)
                    : Darwin.read(fd, start.advanced(by: used), count - used)
                if n == 0 { return used == count && now < deadline }
                if n < 0 && (errno == EAGAIN || errno == EINTR) { continue }
                guard n > 0, used < count else { return false }
                used += n
            }
            return false
        }
        return complete ? data : nil
    }

    static func acceptsCaller(_ file: FileHandle) -> Bool {
        let fd = file.fileDescriptor
        return fd >= 3 && configure(fd, O_RDONLY)
    }

    private static func configure(_ fd: Int32, _ direction: Int32) -> Bool {
        var info = stat()
        let flags = fcntl(fd, F_GETFL)
        return flags >= 0 && flags & O_ACCMODE == direction &&
            fstat(fd, &info) == 0 && info.st_mode & S_IFMT == S_IFIFO &&
            fcntl(fd, F_SETFL, flags | O_NONBLOCK) == 0
    }

    private static func ready(_ fd: Int32, _ event: Int32, _ deadline: UInt64, _ live: () -> Bool = { true }) -> Bool {
        var item = pollfd(fd: fd, events: Int16(event | POLLHUP), revents: 0)
        while now < deadline && live() {
            let n = poll(&item, 1, 5)
            // Stop can arrive while poll sleeps. Recheck before touching
            // any bytes that became readable during that interval.
            if n > 0 { return now < deadline && live() }
            if n < 0 && errno != EINTR { return false }
        }
        return false
    }
}
