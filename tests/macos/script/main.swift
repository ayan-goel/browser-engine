import AppKit

let selfTest = true

// ReaderMenu names these selectors. This program has no menu or launch path.
final class ReaderApp: NSObject {
    @MainActor @objc func newWindow() { preconditionFailure() }
    @MainActor @objc func newPrivateWindow() { preconditionFailure() }
}

guard CommandLine.arguments.count == 2 else { exit(EXIT_FAILURE) }
let application = NSApplication.shared
application.setActivationPolicy(.accessory)
Task { @MainActor in
    do {
        try await ScriptChecks(worker: CommandLine.arguments[1]).run()
        exit(EXIT_SUCCESS)
    } catch {
        let detail = (error as? ScriptFailure)?.description ?? "Unexpected error"
        require(false, detail)
    }
}
application.run()
