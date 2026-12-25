import AppKit

final class ReaderApp: NSObject, NSApplicationDelegate {
    private var library: LibraryStore?
    @MainActor private lazy var navigation = ReaderQueue()
    private var readers: [ReaderWindow] = []

    func applicationDidFinishLaunching(_ notification: Notification) {
        if !selfTest { library = LibraryStore(directory: LibraryStore.applicationDirectory) }
        let host = ReaderWindow(library: library, navigation: navigation, start: !selfTest)
        NSApp.mainMenu = host.menu()
        if selfTest {
            Task { @MainActor in
                do {
                    #if HOST_PROBE
                    let (root, preparing) = try HostChecks.setup()
                    #endif
                    try await ReaderChecks.run(host)
                    try await ShellChecks.run()
                    try await ChromeChecks.run()
                    try await StartPageChecks.run()
                    try await MiniatureChecks.run()
                    try await RulerChecks.run()
                    try await MatchChecks.run()
                    try await WindowStateChecks.run()
                    try await NoticeChecks.run()
                    try await TextChecks.run()
                    try TextProjectionChecks.run()
                    try ShortcutChecks.run()
                    try await FocusChecks { window in
                        (NSApp as? ShellTestApplication)?.testWindow = window
                    }.run()
                    try await NavigationChecks.run()
                    try await LibraryChecks.run()
                    finishChecks()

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
                } catch {
                    let detail = (error as? ReaderChecks.Failure)?.description ?? "Storage error"
                    FileHandle.standardError.write(Data("Reader checks failed: \(detail)\n".utf8))
                    exit(EXIT_FAILURE)
                }
            }
            return
        }

        library?.whenIdle { [self] in
            show(host)
            NSApp.activate()
        }
    }

    @MainActor @objc func newWindow() { show(ReaderWindow(library: library, navigation: navigation, start: true)) }
    @MainActor @objc func newPrivateWindow() { show(ReaderWindow(privateMode: true, navigation: navigation, start: true)) }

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
        readers.forEach { $0.leavePages() }
        guard let library, library.busy else { return .terminateNow }
        library.whenIdle { sender.reply(toApplicationShouldTerminate: true) }
        return .terminateLater
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }
}

#if PACKAGED_RENDERER
// Run before AppKit or Library initialization. No user profile, file
// argument, address or clipboard is needed to verify the sealed page.
if CommandLine.arguments.dropFirst().elementsEqual(["--verify-renderer"]) {
    let lease = RenderLease()
    exit(lease.session.read(lease) != nil ? EXIT_SUCCESS : EXIT_FAILURE)
}
if CommandLine.arguments.count == 2,
   let mode = PackagedTab.Mode(rawValue: CommandLine.arguments[1]) {
    let application = NSApplication.shared
    application.setActivationPolicy(.accessory)
    Task { @MainActor in
        do {
            try await PackagedTab.verify(mode)
            exit(EXIT_SUCCESS)
        } catch {
            fputs("Packaged delivery failed\n", stderr)
            exit(EXIT_FAILURE)
        }
    }
    application.run()
    exit(EXIT_FAILURE)
}
#endif

let selfTest = CommandLine.arguments.contains("--self-test")
let app = selfTest ? ShellTestApplication.shared : NSApplication.shared
let delegate = ReaderApp()
app.delegate = delegate
app.setActivationPolicy(selfTest ? .accessory : .regular)
app.run()
