import AppKit

// Usage: Browser <private /private/tmp/be-host.* directory> <loopback port>
//        Browser --refused | --off | --probe | --trace <marker>
// Windows stay unordered, so nothing appears or takes focus.
final class ReaderApp: NSObject, NSApplicationDelegate {
    @MainActor @objc func newWindow() {}
    @MainActor @objc func newPrivateWindow() {}
}

// The Library and focus code read this global from the program entry point.
let selfTest = true
let app = ShellTestApplication.shared
let delegate = ReaderApp()
app.delegate = delegate
app.setActivationPolicy(.prohibited)
let arguments = Array(CommandLine.arguments.dropFirst())
Task { @MainActor in
    do {
        if arguments == ["--refused"] {
            try await LocalFileChecks().helperRefused()
        } else if arguments.count == 2, arguments[0] == "--trace" {
            // Accept only the shape a run prints, never a chosen word.
            guard arguments[1].count == 14, arguments[1].hasPrefix("Marker") else { throw CheckFailure("usage") }
            try TraceScan(marker: arguments[1]).requireClean()
        } else if arguments == ["--off"] {
            try LocalFileChecks().staysOff()
        } else if arguments == ["--probe"] {
            try await LocalFileChecks().probe()
        } else {
            guard arguments.count == 2, let port = UInt16(arguments[1]) else {
                throw CheckFailure("usage")
            }
            try ReadChecks(outside: arguments[0], port: port).run()
            try await LocalFileChecks().run()
        }
        print("Local file checks passed.")
        exit(EXIT_SUCCESS)
    } catch {
        FileHandle.standardError.write(Data("Local file checks failed: \(error)\n".utf8))
        exit(EXIT_FAILURE)
    }
}
app.run()
