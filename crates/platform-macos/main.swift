import AppKit

final class ReaderApp: NSObject, NSApplicationDelegate {
    private var readers: [ReaderWindow] = []

    func applicationDidFinishLaunching(_ notification: Notification) {
        let host = ReaderWindow()
        NSApp.mainMenu = host.menu()
        if CommandLine.arguments.contains("--self-test") {
            do {
                try ReaderChecks.run(host)
                try ShellChecks.run()
                exit(EXIT_SUCCESS)
            } catch {
                FileHandle.standardError.write(Data("Reader checks failed: \(error)\n".utf8))
                exit(EXIT_FAILURE)
            }
        }

        show(host)
        NSApp.activate()
    }

    @MainActor @objc func newWindow() { show(ReaderWindow()) }
    @MainActor @objc func newPrivateWindow() { show(ReaderWindow(privateMode: true)) }

    @MainActor
    private func show(_ host: ReaderWindow) {
        if let key = NSApp.keyWindow {
            host.window.cascadeTopLeft(from: NSPoint(x: key.frame.minX + 20, y: key.frame.maxY - 20))
        }
        readers.append(host)
        host.onClose = { [weak self, weak host] in
            self?.readers.removeAll { $0 === host }
        }
        host.window.makeKeyAndOrderFront(nil)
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
