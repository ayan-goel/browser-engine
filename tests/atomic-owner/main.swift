import Foundation
import Security

enum Failure: Error {
    case setup, acceptedMismatch, expired, badCheckpoint, ownerFailed, badReceipt
}

func reject(_ url: URL, _ role: String, _ key: String) throws {
    do {
        _ = try BoundHelper(url, identifier: role, key: key)
        throw Failure.acceptedMismatch
    } catch BoundHelper.Rejection.preflight(let status) where status == errSecCSReqFailed {}
}

func checkpoint(_ fd: Int32, until deadline: DispatchTime) throws {
    var byte: UInt8 = 0
    while DispatchTime.now() < deadline {
        let count = read(fd, &byte, 1)
        if count == 1 && byte == 0x52 { return }
        guard count == -1, errno == EAGAIN || errno == EINTR else {
            throw Failure.badCheckpoint
        }
        usleep(1000)
    }
    throw Failure.expired
}

func run(_ url: URL, _ role: String, _ mode: String) throws {
    let deadline = DispatchTime.now() + .seconds(5)
    let helper = try BoundHelper(url, identifier: role, key: "OwnerPin")
    let lease = Pipe()
    let receipt = Pipe()
    let fd = receipt.fileHandleForReading.fileDescriptor
    let done = DispatchSemaphore(value: 0)
    let owner = Process()
    owner.arguments = [mode]
    owner.environment = [:]
    owner.currentDirectoryURL = URL(fileURLWithPath: "/")
    owner.standardInput = lease
    owner.standardOutput = receipt
    owner.standardError = FileHandle.nullDevice
    owner.terminationHandler = { _ in done.signal() }
    guard fcntl(fd, F_SETFL, O_NONBLOCK) == 0, DispatchTime.now() < deadline else {
        throw Failure.setup
    }
    try helper.run(owner)

    // Only Foundation waits for the owner. Closing this pipe cancels a
    // partial tile after the owner has checked four rows. It carries no work.
    var finished = false
    defer {
        if !finished {
            try? lease.fileHandleForWriting.close()
            _ = done.wait(timeout: .now() + .seconds(1))
        }
    }
    if mode != "full" {
        try checkpoint(fd, until: deadline)
        try lease.fileHandleForWriting.close()
    }
    guard done.wait(timeout: deadline) == .success else { throw Failure.expired }
    finished = true
    guard owner.terminationReason == .exit, owner.terminationStatus == 0 else {
        throw Failure.ownerFailed
    }

    // The owner emits one short line. Require EOF even after a clean exit
    // to catch a surviving copy of the receipt writer.
    var bytes = [UInt8](repeating: 0, count: 128)
    let count = read(fd, &bytes, bytes.count)
    var extra: UInt8 = 0
    guard count > 0, count < bytes.count, read(fd, &extra, 1) == 0,
          let line = String(bytes: bytes.prefix(count), encoding: .ascii),
          line.last == "\n", !line.dropLast().contains("\n"), DispatchTime.now() < deadline else {
        throw Failure.badReceipt
    }
    print(mode, line, terminator: "")
}

func check() throws {
    guard let main = Bundle.main.executableURL, let id = Bundle.main.bundleIdentifier else {
        throw Failure.setup
    }
    let url = main.deletingLastPathComponent().appendingPathComponent("Owner")
    let role = id + ".owner"
    try reject(url, role, "WrongPin")
    try reject(url, role + ".wrong", "OwnerPin")
    print("preflight rejected hash and role")
    for mode in ["full", "stop", "resistant"] {
        try run(url, role, mode)
    }
}

do {
    try check()
} catch {
    print("owner study failed", error)
    exit(EXIT_FAILURE)
}
