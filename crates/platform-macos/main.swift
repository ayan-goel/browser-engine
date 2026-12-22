import AppKit

final class ReaderApp: NSObject, NSApplicationDelegate {
    private var reader: ReaderWindow?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let host = ReaderWindow()
        reader = host
        NSApp.mainMenu = host.menu()
        if CommandLine.arguments.contains("--self-test") {
            do {
                try ReaderChecks.run(host)
                exit(EXIT_SUCCESS)
            } catch {
                FileHandle.standardError.write(Data("Reader checks failed: \(error)\n".utf8))
                exit(EXIT_FAILURE)
            }
        }

        host.window.makeKeyAndOrderFront(nil)
        NSApp.activate()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }
}

let app = NSApplication.shared
let delegate = ReaderApp()
app.delegate = delegate
app.setActivationPolicy(CommandLine.arguments.contains("--self-test") ? .accessory : .regular)
app.run()
