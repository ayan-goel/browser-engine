import Darwin
import Foundation

// One implementation serves the signed host, the signed renderer and the
// unsandboxed control. A mistake in the probe therefore fails the control
// instead of passing as a sandbox denial.
enum AccessChecks {
    static let count = 6

    // Returns errno for each operation, or zero where access was granted.
    // INVARIANT: Only the harness's own empty files and listener are eligible.
    // Nothing is read, truncated or sent, even where an open succeeds.
    static func attempts(_ root: String, port: UInt16) -> [Int32]? {
        guard root.hasPrefix("/private/tmp/be-host."),
              URL(fileURLWithPath: root).deletingLastPathComponent().path == "/private/tmp",
              port > 1024 else { return nil }
        var results: [Int32] = []
        for path in [root + "/document", root + "/profile/history"] {
            for access in [O_RDONLY, O_WRONLY] {
                let fd = open(path, access | O_NOFOLLOW | O_NONBLOCK)
                results.append(fd < 0 ? errno : 0)
                if fd >= 0 { close(fd) }
            }
        }
        results.append(loopback(port: port, outbound: true))
        results.append(loopback(port: 0, outbound: false))
        return results
    }

    // A missing file or closed port is inconclusive, so only the two
    // permission errors count as enforcement.
    static func denied(_ results: [Int32]) -> Bool {
        results.count == count && results.allSatisfy { $0 == EPERM || $0 == EACCES }
    }

    private static func loopback(port: UInt16, outbound: Bool) -> Int32 {
        let sock = socket(AF_INET, SOCK_STREAM, 0)
        guard sock >= 0 else { return errno }
        defer { close(sock) }
        var addr = sockaddr_in()
        addr.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = port.bigEndian
        addr.sin_addr.s_addr = INADDR_LOOPBACK.bigEndian
        return withUnsafePointer(to: &addr) { ptr in
            ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) { address in
                let size = socklen_t(MemoryLayout<sockaddr_in>.size)
                let result = outbound ? connect(sock, address, size) : bind(sock, address, size)
                return result < 0 ? errno : 0
            }
        }
    }
}
