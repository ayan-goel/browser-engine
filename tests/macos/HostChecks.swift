import AppKit
import Darwin

// Only compiled in the dedicated host test bundle, with no new entitlements.
enum HostChecks {
    typealias Failure = ReaderChecks.Failure
    static let home = "fixture://reader/index.html"
    static let guide = "fixture://reader/guide.html"

    @MainActor
    static func setup() throws -> (URL, Bool) {
        let args = CommandLine.arguments
        guard Bundle.main.bundleIdentifier == "local.browser-engine.hostchecks",
              args.count == 6, args[1] == "--self-test", ["prepare", "recover"].contains(args[2]),
              args[3].count == 24, args[3].allSatisfy({ $0.isHexDigit }),
              args[4].hasPrefix("/private/tmp/be-host."),
              URL(fileURLWithPath: args[4]).deletingLastPathComponent().path == "/private/tmp",
              let port = UInt16(args[5]), port > 1024 else { throw Failure("Invalid test input") }
        let preparing = args[2] == "prepare"
        let manager = FileManager.default
        let base = manager.homeDirectoryForCurrentUser
        guard base.path.hasSuffix("/Library/Containers/local.browser-engine.hostchecks/Data") else {
            throw Failure("Missing test container")
        }
        let directory = base.appendingPathComponent("be-" + args[3])
        if preparing {
            try manager.createDirectory(at: directory, withIntermediateDirectories: false,
                                        attributes: [.posixPermissions: 0o700])
            try manager.createDirectory(at: directory.appendingPathComponent("target"),
                                        withIntermediateDirectories: false)
        }
        guard manager.changeCurrentDirectoryPath(directory.path) else { throw Failure("No capture path") }
        try denials(args[4], port: port)
        let host = ReaderWindow(privateMode: true)
        defer { host.window.close() }
        if preparing {
            host.page.open("guide.html#private-" + args[3])
            guard try host.page.snapshot().url.contains("#private-") else {
                throw Failure("Private marker not committed")
            }
        } else {
            host.reopenTab()
            guard host.tabCount == 1, !host.canReopen, try host.page.snapshot().url == home else {
                throw Failure("Private session reappeared")
            }
        }
        return (directory, preparing)
    }

    // Positive controls in the parent exclude missing files and closed ports.
    // These checks request no file contents, truncate nothing and send no payload.
    private static func denials(_ root: String, port: UInt16) throws {
        for path in [root + "/document", root + "/profile/history"] {
            for access in [O_RDONLY, O_WRONLY] {
                let fd = open(path, access | O_NOFOLLOW | O_NONBLOCK)
                if fd >= 0 { close(fd); throw Failure("Unexpected outside access") }
                guard errno == EPERM || errno == EACCES else { throw Failure("Inconclusive file check") }
            }
        }
        for outbound in [true, false] {
            let sock = socket(AF_INET, SOCK_STREAM, 0)
            if sock < 0 && (errno == EPERM || errno == EACCES) { continue }
            guard sock >= 0 else { throw Failure("No test socket") }
            defer { close(sock) }
            var addr = sockaddr_in()
            addr.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
            addr.sin_family = sa_family_t(AF_INET)
            addr.sin_port = outbound ? port.bigEndian : 0
            addr.sin_addr.s_addr = INADDR_LOOPBACK.bigEndian
            let result = withUnsafePointer(to: &addr) { ptr in
                ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) { address in
                    let size = socklen_t(MemoryLayout<sockaddr_in>.size)
                    return outbound ? connect(sock, address, size) : bind(sock, address, size)
                }
            }
            guard result < 0, errno == EPERM || errno == EACCES else {
                throw Failure("Inconclusive socket denial")
            }
        }
        print("Host denials passed")
    }

    static func restart(_ root: URL, preparing: Bool) throws {
        let client = ProfileClient(directory: root, privateMode: false)
        var state = try client.read()
        if preparing {
            state = try client.edit(.history(true), at: state.revision)
            state = try client.edit(.visit(guide), at: state.revision)
            state = try client.edit(.confirm(home), at: state.revision)
            state = try client.edit(.restore(true), at: state.revision)
            state = try client.edit(.tabs([guide]), at: state.revision)
            let stale = state.revision
            state = try client.edit(.clearHistory, at: stale)
            do {
                _ = try client.edit(.tabs([guide]), at: stale)
                throw Failure("Stale save survived clearing")
            } catch ProfileClient.Failure.stale {}
            // The second process sees only the committed clear. No app
            // delegate or orderly shutdown gets a chance to fix it up.
            print("Profile staged")
            fflush(stdout)
            _exit(77)
        }
        let data = try Data(contentsOf: root.appendingPathComponent("OfflineReader/records"))
        let marker = Data(("private-" + CommandLine.arguments[3]).utf8)
        guard data.range(of: marker) == nil, state.history.isEmpty, state.tabs.isEmpty,
              state.bookmarks.map(\.key) == [home] else { throw Failure("Profile recovery failed") }
        print("Restart checks passed")
    }
}
