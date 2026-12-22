import AppKit

final class ReaderApp: NSObject, NSApplicationDelegate {
    private var library: LibraryStore?
    private var readers: [ReaderWindow] = []

    func applicationDidFinishLaunching(_ notification: Notification) {
        if !selfTest { library = LibraryStore(directory: LibraryStore.applicationDirectory) }
        let host = ReaderWindow(library: library)
        NSApp.mainMenu = host.menu()
        if selfTest {
            do {
                #if HOST_PROBE
                let (root, preparing) = try HostChecks.setup()
                #endif
                try ReaderChecks.run(host)
                try ShellChecks.run()
                try TextChecks.run()
                try ShortcutChecks.run()
                Task { @MainActor in
                    do {
                        try await LibraryChecks.run()
                        finishChecks()
                    } catch {
                        let detail = (error as? ReaderChecks.Failure)?.description ?? "Storage error"
                        FileHandle.standardError.write(Data("Library checks failed: \(detail)\n".utf8))
                        exit(EXIT_FAILURE)
                    }
                }
                func finishChecks() {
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
                }
                return
            } catch {
                FileHandle.standardError.write(Data("Reader checks failed: \(error)\n".utf8))
                exit(EXIT_FAILURE)
            }
        }

        library?.whenIdle { [self] in
            show(host)
            NSApp.activate()
        }
    }

    @MainActor @objc func newWindow() { show(ReaderWindow(library: library)) }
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

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        // Closing the final window must not race a pending save or clear.
        guard let library, library.busy else { return .terminateNow }
        library.whenIdle { sender.reply(toApplicationShouldTerminate: true) }
        return .terminateLater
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
