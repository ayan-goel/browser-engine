import AppKit

final class ReaderApp: NSObject, NSApplicationDelegate {
    private var readers: [ReaderWindow] = []

    func applicationDidFinishLaunching(_ notification: Notification) {
        let host = ReaderWindow()
        NSApp.mainMenu = host.menu()
        if CommandLine.arguments.contains("--self-test") {
            do {
                #if HOST_PROBE
                let (root, preparing) = try HostChecks.setup()
                #endif
                try ReaderChecks.run(host)
                try ShellChecks.run()
                try TextChecks.run()
                try ShortcutChecks.run()
                // Finish storage checks off the UI thread without ordering a window.
                DispatchQueue.global(qos: .utility).async {
                    do {
                        #if HOST_PROBE
                        try HostChecks.restart(root, preparing: preparing)
                        try ChildChecks.run()
                        #endif
                        try ProfileChecks.run()
                        #if HOST_PROBE
                        _ = FileManager.default.changeCurrentDirectoryPath("/")
                        try FileManager.default.removeItem(at: root)
                        #endif
                        exit(EXIT_SUCCESS)
                    } catch {
                        // Only test-authored messages are safe to print. Foundation
                        // errors can include paths into the temporary directory.
                        let detail = (error as? ReaderChecks.Failure)?.description ?? "Storage error"
                        FileHandle.standardError.write(Data("Profile checks failed: \(detail)\n".utf8))
                        exit(EXIT_FAILURE)
                    }
                }
                return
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
        if let test = NSApp as? ShellTestApplication {
            test.testWindow = host.window
        } else {
            host.window.makeKeyAndOrderFront(nil)
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }
}

let selfTest = CommandLine.arguments.contains("--self-test")
let app = selfTest ? ShellTestApplication.shared : NSApplication.shared
let delegate = ReaderApp()
app.delegate = delegate
app.setActivationPolicy(selfTest ? .accessory : .regular)
app.run()
