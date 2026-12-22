import AppKit

MainActor.assumeIsolated {
    let app = NSApplication.shared
    let delegate = BrowserApp()
    app.delegate = delegate
    app.setActivationPolicy(.regular)
    withExtendedLifetime(delegate) { app.run() }
}
