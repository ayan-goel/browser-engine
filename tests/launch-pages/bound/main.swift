import Darwin
import Foundation

func check(_ condition: Bool, line: Int = #line) {
    if !condition {
        fputs("Bound control failed at line \(line)\n", stderr)
        exit(1)
    }
}

// A large earlier child must never mask a later high-water violation.
// Use exact counters so scheduling cannot move a sample across a boundary.
var before = rusage()
before.ru_maxrss = 250 << 20
before.ru_utime.tv_sec = 1
var after = before
after.ru_maxrss = 256 << 20
after.ru_utime.tv_sec = 4
check(BoundRaster.acceptsUsage(before, after))
after.ru_maxrss += 1
check(!BoundRaster.acceptsUsage(before, after))
after.ru_maxrss -= 1
after.ru_stime.tv_usec = 1
check(!BoundRaster.acceptsUsage(before, after))
check(!BoundRaster.acceptsUsage(before, before))
check(!BoundRaster.acceptsUsage(after, before))

let tool = Bundle.main.executableURL!.deletingLastPathComponent().appendingPathComponent("Raster")
let job = RenderJob(tab: 1, document: 2, request: 3, mode: 1)
let sentinel = Pipe()
let writer = fcntl(sentinel.fileHandleForWriting.fileDescriptor, F_DUPFD, 100)
check(writer >= 100 && fcntl(writer, F_GETFD) == 0)
defer { close(writer) }

let scratch = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
let substitute = CommandLine.arguments.last == "substitute"
for code: UInt8 in substitute ? [0, 5] : [0, 1, 2, 3, 4, 0, 6] {
    // Only substitute private copies after the real owner has preflighted A.
    let path = scratch.appendingPathComponent(UUID().uuidString)
    try FileManager.default.copyItem(at: tool, to: path)
    let owner = try BoundRaster(tool: path)
    if code == 5 {
        let replacement = tool.deletingLastPathComponent().appendingPathComponent("Other")
        let copy = scratch.appendingPathComponent(UUID().uuidString)
        try FileManager.default.copyItem(at: replacement, to: copy)
        check(rename(copy.path, path.path) == 0)
    }
    let lease = Pipe()
    var packet = [UInt8](repeating: 0, count: 45)
    packet[0...4] = [66, 69, 4, 1, 1]
    packet[12] = 2
    packet[20] = 3
    packet[28] = 13
    packet[44] = code
    let deadline = MessagePipe.now + (code == 2 ? 250_000_000 : 5_000_000_000)
    let result = owner.launch(job, packet, packet.count, deadline, lease.fileHandleForReading.fileDescriptor) {
        if code == 1 { try! lease.fileHandleForWriting.close() }
    }
    withExtendedLifetime(lease) {}
    if code == 6 {
        check(result.pid > 0 && result.receipt == PageReceipt.unconfirmed.rawValue)
        check(result.bytes == nil && result.count == 0)
        let terminal = DispatchSemaphore(value: 0)
        owner.whenTerminated { terminal.signal() }
        check(terminal.wait(timeout: .now() + .seconds(3)) == .success)
        check(waitpid(result.pid, nil, WNOHANG) == -1 && errno == ECHILD)
        continue
    }
    if code == 5 {
        check(result.bytes == nil && result.count == 0)
        check((result.pid == 0 && result.receipt == PageReceipt.untrusted.rawValue) ||
            (result.pid > 0 && result.receipt == PageReceipt.unconfirmed.rawValue))
        print("Substitution withheld the reply with a terminal refusal, receipt \(result.receipt)")
        continue
    }
    // Only check ECHILD after the owner's completion callback. A competing
    // wait during launch could steal Foundation's termination status.
    check(result.pid > 0 && result.receipt != PageReceipt.unconfirmed.rawValue)
    check(waitpid(result.pid, nil, WNOHANG) == -1 && errno == ECHILD)
    if code == 0 {
        check(result.receipt == PageReceipt.complete.rawValue && result.count == 32 && result.bytes?[3] == 4)
        free(result.bytes)
    } else {
        let expected: PageReceipt = code == 1 ? .stopped : .failed
        check(result.receipt == expected.rawValue && result.count == 0 && result.bytes == nil)
    }
    if code == 2 { check(MessagePipe.now >= deadline) }
}
if !substitute {
    print("Verified bound descriptors, environment, arguments, EOF, Stop, expiry, recovery and ignored SIGTERM")
}
