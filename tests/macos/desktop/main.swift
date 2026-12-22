import AppKit

// Usage: DesktopChecks --rehearse | --desktop | --attended | --move | --displays | --hold <seconds>
// Every mode uses bundled pages and a temporary Library. No mode wakes or
// unlocks a screen, and none opens the profile of Browser.app.
let mode = CommandLine.arguments.dropFirst().first ?? ""
let selfTest = mode == "--rehearse"

final class ReaderApp: NSObject {
    @MainActor static var readers: [ReaderWindow] = []
    @MainActor static var library: LibraryStore?

    @MainActor static func show(_ host: ReaderWindow) {
        readers.append(host)
        host.onClose = { [weak host] in readers.removeAll { $0 === host } }
        if let test = NSApp as? ShellTestApplication, selfTest { test.testWindow = host.window }
        else { host.window.orderFront(nil) }
    }

    @MainActor @objc func newWindow() { Self.show(ReaderWindow(library: Self.library)) }
    @MainActor @objc func newPrivateWindow() { Self.show(ReaderWindow(privateMode: true)) }
}

let application = selfTest ? ShellTestApplication.shared : NSApplication.shared
let delegate = ReaderApp()
application.setActivationPolicy(selfTest ? .accessory : .regular)

Task { @MainActor in
    // Menu actions with no window target resolve through the delegate.
    let router = MenuRouter(delegate)
    application.delegate = router
    let template = ReaderWindow()
    application.mainMenu = template.menu()
    template.window.close()
    let root = FileManager.default.temporaryDirectory
        .appendingPathComponent("be-desktop-" + UUID().uuidString)
    var failure: String?
    do {
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false,
                                                attributes: [.posixPermissions: 0o700])
        try await DesktopChecks(root: root, mode: mode).run()
    } catch {
        failure = (error as? ReaderChecks.Failure)?.description ?? "Unexpected error"
    }
    try? FileManager.default.removeItem(at: root)
    if let failure { finish("Desktop checks failed: \(failure)", EXIT_FAILURE) }
    finish("Desktop checks finished: \(mode)", EXIT_SUCCESS)
}
application.run()

/// Forward the two application-wide commands without a launch delegate.
final class MenuRouter: NSObject, NSApplicationDelegate {
    let target: ReaderApp
    init(_ target: ReaderApp) { self.target = target }
    @MainActor @objc func newWindow() { target.newWindow() }
    @MainActor @objc func newPrivateWindow() { target.newPrivateWindow() }
}
