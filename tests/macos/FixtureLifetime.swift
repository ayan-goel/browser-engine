import Foundation

// One signed helper per attached request. Only the profile driver can
// release it. The queue observes exit independently of that command.
final class FixtureLifetime: Sendable {
    enum Phase: String { case loading = "L", idle = "I" }
    private let phase: Phase
    private let ready = DispatchSemaphore(value: 0)
    private let exited = DispatchSemaphore(value: 0)

    init(_ phase: Phase) { self.phase = phase }

    private func send(_ message: String) -> Bool {
        // Accept only the inherited driver pipe in the dedicated test build.
        // Never interpret a descriptor as a filename or a process identifier.
        guard let value = ProcessInfo.processInfo.environment["BE_FIXTURE_PIPE"],
              let fd = Int32(value), fd > STDERR_FILENO else { return false }
        var info = stat()
        guard fstat(fd, &info) == 0, info.st_mode & S_IFMT == S_IFIFO else { return false }
        return message.withCString { write(fd, $0, 1) == 1 }
    }

    private func receive(_ expected: String) -> Bool {
        FileHandle.standardInput.readData(ofLength: 1) == Data(expected.utf8)
    }

    func admit() async -> Bool {
        // A child can stall. Keep the cooperative executor available for
        // sibling preparations even on a single-worker configuration.
        await withCheckedContinuation { continuation in
            DispatchQueue.global().async { continuation.resume(returning: self.begin()) }
        }
    }

    private func begin() -> Bool {
        guard send(phase.rawValue), receive("R") else { return false }
        ready.signal()
        if phase == .idle { return true }
        // Exit before delivery leaves no usable result. The Rust bridge
        // consumes this ticket only if it is still current after the wait.
        if receive("E") { exited.signal() }
        return false
    }

    @MainActor
    func watch(_ page: ReaderPage?, delivery: DispatchGroup) {
        guard phase == .idle else { return }
        DispatchQueue.global().async { [weak page, self] in
            guard receive("E") else { return }
            DispatchQueue.main.async { [weak page, self] in
                // A scroll changes the frame, and a reload can keep the URL.
                // Only the originating page's exact delivery may report loss.
                if let page, page.lastDelivery === delivery,
                   let frame = try? page.snapshot(), frame.pending == nil, frame.error == nil {
                    page.send("renderer-failed")
                }
                exited.signal()
            }
        }
    }

    func waitForReady() throws {
        guard ready.wait(timeout: .now() + 5) == .success else {
            throw ReaderChecks.Failure("Fixture did not reach its checkpoint")
        }
    }

    func end() throws {
        guard send("X"), exited.wait(timeout: .now() + 5) == .success else {
            throw ReaderChecks.Failure("Fixture exit was not observed")
        }
    }
}
