import Foundation
import Security

enum Failure: Error {
    case setup, deadline, unexpectedLaunch, refusal, marker, status
}

let role = "local.browser-engine.launch-binding.helper"

func observe(_ helper: BoundHelper, tool: String, deadline: DispatchTime, expecting marker: String?) throws {
    let output = Pipe()
    let finished = DispatchSemaphore(value: 0)
    let child = Process()
    child.environment = [:]
    child.currentDirectoryURL = URL(fileURLWithPath: "/")
    child.standardInput = FileHandle.nullDevice
    child.standardError = FileHandle.nullDevice
    child.standardOutput = output
    child.terminationHandler = { _ in finished.signal() }
    guard DispatchTime.now() < deadline else { throw Failure.deadline }
    let launched: Bool
    do {
        try helper.run(child)
        launched = true
    } catch let error as NSError {
        // Record only the error codes. An arbitrary failure such as ENOENT
        // cannot establish that launch policy refused an executable.
        let cause = error.userInfo[NSUnderlyingErrorKey] as? NSError ?? error
        print("launch error", error.domain, error.code, cause.domain, cause.code)
        guard marker == nil, cause.domain == NSPOSIXErrorDomain, cause.code == Int(EPERM) else {
            throw Failure.refusal
        }
        launched = false
        try output.fileHandleForWriting.close()
    }
    if launched {
        guard finished.wait(timeout: deadline) == .success else { throw Failure.deadline }
        if marker == nil {
            guard child.terminationReason == .uncaughtSignal, child.terminationStatus == SIGKILL,
                  SignatureExit.confirmed(tool, pid: child.processIdentifier, deadline: deadline)
            else { throw Failure.unexpectedLaunch }
            print("Signing termination confirmed for the replacement")
        } else {
            guard child.terminationReason == .exit, child.terminationStatus == 0 else {
                throw Failure.status
            }
        }
    }

    // A stray writer or extra byte fails the check instead of blocking past expiry.
    let fd = output.fileHandleForReading.fileDescriptor
    var bytes = [UInt8](repeating: 0, count: 2)
    let expected = Array((marker ?? "").utf8)
    guard fcntl(fd, F_SETFL, O_NONBLOCK) == 0,
          read(fd, &bytes, 2) == expected.count, bytes.prefix(expected.count).elementsEqual(expected),
          read(fd, &bytes, 1) == 0 else { throw Failure.marker }
    guard DispatchTime.now() < deadline else { throw Failure.deadline }
}

func check() throws {
    guard let directory = Bundle.main.executableURL?.deletingLastPathComponent() else {
        throw Failure.setup
    }
    let files = FileManager.default
    let scratch = URL(fileURLWithPath: files.currentDirectoryPath).appendingPathComponent(UUID().uuidString)
    try files.createDirectory(at: scratch, withIntermediateDirectories: false)
    let name = "BECheck" + UUID().uuidString.prefix(8)
    let tool = scratch.appendingPathComponent(name)
    let other = scratch.appendingPathComponent("Replacement")
    try files.copyItem(at: directory.appendingPathComponent("A"), to: tool)
    try files.copyItem(at: directory.appendingPathComponent("B"), to: other)

    for key in ["Missing", "Malformed"] {
        do {
            _ = try BoundHelper(tool, identifier: role, key: key)
            throw Failure.setup
        } catch BoundHelper.Rejection.invalidPin {}
    }
    do {
        _ = try BoundHelper(other, identifier: role, key: "PinA")
        throw Failure.setup
    } catch BoundHelper.Rejection.preflight(let status) where status == errSecCSReqFailed {}
    print("missing pin, malformed pin and static mismatch refused")

    var deadline = DispatchTime.now() + .seconds(5)
    let first = try BoundHelper(tool, identifier: role, key: "PinA")
    try observe(first, tool: name, deadline: deadline, expecting: "A")
    print("A passed")

    // Force the exact interval under review. Both names are private fixture copies.
    deadline = .now() + .seconds(5)
    let approved = try BoundHelper(tool, identifier: role, key: "PinA")
    guard rename(other.path, tool.path) == 0 else { throw Failure.setup }
    try observe(approved, tool: name, deadline: deadline, expecting: nil)
    print("B refused under A pin")

    deadline = .now() + .seconds(5)
    let second = try BoundHelper(tool, identifier: role, key: "PinB")
    try observe(second, tool: name, deadline: deadline, expecting: "B")
    print("B passed")
}

do {
    try check()
} catch {
    print("launch binding failed", error)
    exit(EXIT_FAILURE)
}
