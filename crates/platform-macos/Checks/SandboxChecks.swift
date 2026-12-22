import Foundation
import WebKit

struct CheckFailure: Error, CustomStringConvertible {
    let description: String
    init(_ message: String) { description = message }
}

@MainActor
enum SandboxChecks {
    static func run() throws {
        guard let path = ProcessInfo.processInfo.environment["OUTSIDE_FIXTURE"] else {
            throw CheckFailure("Supply an outside sentinel using make web-test.")
        }

        // A nonexistent path also fails to open, but proves nothing about isolation.
        let fd = open(path, O_RDONLY)
        if fd >= 0 {
            close(fd)
            throw CheckFailure("A non-selected file outside the app container was readable.")
        }
        guard errno == EACCES || errno == EPERM else {
            throw CheckFailure("Expected a sandbox denial, got errno \(errno).")
        }
        let scratch = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try Data("inside".utf8).write(to: scratch)
        try FileManager.default.removeItem(at: scratch)
        print("Sandbox denied outside reads and permitted temporary storage.")
    }
}
