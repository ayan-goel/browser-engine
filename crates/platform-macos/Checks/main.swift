import AppKit
import WebKit

MainActor.assumeIsolated {
    let app = NSApplication.shared
    app.setActivationPolicy(.accessory)
    app.finishLaunching()
    do {
        try SandboxChecks.run()
        if let token = ProcessInfo.processInfo.environment["RESTART_ID"], let id = UUID(uuidString: token) {
            try RestartChecks.run(id: id, preparing: CommandLine.arguments.contains("--prepare"))
            return
        }
        if CommandLine.arguments.contains("--network-smoke") {
            try NetworkChecks.run()
            return
        }
        try WebsiteChecks.run()
        try DownloadChecks.run()
        try ProfileChecks.run()
        try ProfileChecks.library()
        try AppChecks.run()
        try ScrollChecks.run()
        try ShellChecks.run()
        try WebChecks.run()
        try WebWorkflowChecks.playback()
        print("All integrated browser checks passed.")
    } catch {
        FileHandle.standardError.write(Data("Browser checks failed: \(error)\n".utf8))
        exit(EXIT_FAILURE)
    }
}
