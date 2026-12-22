import AppKit

// Only compiled in the dedicated host test bundle, with no new entitlements.
enum HostChecks {
    typealias Failure = ReaderChecks.Failure
    static let home = "fixture://reader/index.html"
    static let guide = "fixture://reader/guide.html"

    @MainActor
    static func setup() async throws -> (URL, Bool) {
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
            await host.page.settle()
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

    // Setup validates both values before any check can use them.
    static var canary: (root: String, port: UInt16) {
        (CommandLine.arguments[4], UInt16(CommandLine.arguments[5]) ?? 0)
    }

    // Positive controls in the driver exclude missing files and closed ports.
    private static func denials(_ root: String, port: UInt16) throws {
        guard let results = AccessChecks.attempts(root, port: port), AccessChecks.denied(results) else {
            throw Failure("Host access check failed")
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
