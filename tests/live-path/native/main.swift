import AppKit

// Usage: Browser --pages | --pan | --search | --refusals | --limits | --stops | --records | --release | --control
//        Browser --sockets | --access
//        Browser --scripts
//        Browser --lose | --leave-idle | --leave-held | --recover
//        Browser --single-ok | --single-error | --single-stop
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
        switch arguments {
        case ["--single-ok"]: try await SingleChecks().run("/")
        case ["--single-error"]: try await SingleChecks().run("/status")
        case ["--single-stop"]: try await SingleChecks().run("/held")
        case ["--lose"]: try await RestartChecks().lose()
        case ["--leave-idle"]: try await RestartChecks().leave(holding: false)
        case ["--leave-held"]: try await RestartChecks().leave(holding: true)
        case ["--recover"]: try await RestartChecks().recover()
        case ["--release"]: try await ReleaseChecks().run()
        case ["--pan"]: try await PanChecks().run()
        case ["--search"]: try SearchChecks.run()
        case ["--pages"]: try await PageChecks().run()
        case ["--refusals"]: try await RefusalChecks().run()
        case ["--limits"]: try await LimitChecks().run()
        case ["--stops"]: try await StopChecks().run()
        case ["--records"]: try await PrivacyChecks().run()
        case ["--control"]: try await RefusalChecks().control()
        case ["--sockets"]: try await RefusalChecks().withoutPermission()
        case ["--access"]: try await PageChecks().probed()
        #if PAGE_SCRIPTS
        case ["--scripts"]: try await ScriptChecks().run()
        #endif
        default: throw LiveFault("usage")
        }
        try await LiveCase.settled()
        print("Live path checks passed.")
        exit(EXIT_SUCCESS)
    } catch {
        FileHandle.standardError.write(Data("Live path checks failed: \(error)\n".utf8))
        exit(EXIT_FAILURE)
    }
}
app.run()
