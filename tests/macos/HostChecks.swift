import AppKit

// Only compiled in the dedicated host test bundle, with no new entitlements.
enum HostChecks {
    typealias Failure = ReaderChecks.Failure

    @MainActor
    static func setup() throws -> (URL, Bool) {
        let args = CommandLine.arguments
        guard Bundle.main.bundleIdentifier == "local.browser-engine.hostchecks",
              args.count == 6, args[1] == "--self-test", ["prepare", "review", "recover"].contains(args[2]),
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
        let records = RelaunchRecords(root: root, nonce: CommandLine.arguments[3])
        if preparing {
            try ProfileWindows.save(records)
            try RecoveryChecks.run()
            finish("Private isolation and save passed", status: 76)
        }
        if CommandLine.arguments[2] == "review" {
            let saved = try records.contents()
            try ProfileWindows.reviewAndClear(records)
            try records.interrupt(saved)
            finish("Lazy selection and queued clear passed", status: 77)
        }
        try records.recover()
        try DispatchQueue.main.sync { try ProfileWindows.checkFreshPrivateWindow() }
        print("Restart checks passed")
    }

    private static func finish(_ message: String, status: Int32) -> Never {
        // Bypass the app delegate and destructors. Only the next signed
        // process may inspect or clean up this launch's profile.
        print(message)
        fflush(stdout)
        _exit(status)
    }
}
