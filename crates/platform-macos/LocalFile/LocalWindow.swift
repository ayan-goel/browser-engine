import AppKit

private final class LocalRoot: Plate {
    var resized: (CGFloat) -> Void = { _ in }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        resized(newSize.width)
    }
}

/// A window outside the tab model, so a local file has no route to history,
/// bookmarks, saved tabs or reopening. Native views label its origin.
@MainActor
final class LocalWindow: NSObject, NSWindowDelegate {
    // One page without tabs, at a width that keeps a line of text readable.
    let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 820, height: 781),
                          styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
                          backing: .buffered, defer: false)
    let surface = LocalSurface()
    let notice = ReaderNotice()
    private(set) lazy var header = LocalHeader(name: name, owner: self)
    private let name: String
    var onClose: () -> Void = {}
    private(set) var run: LocalRun?

    init(name: String) {
        self.name = name
        super.init()
        window.prepareChrome()
        window.isExcludedFromWindowsMenu = true
        window.delegate = self
        window.title = "Local File"
        surface.setAccessibilityRole(.image)
        surface.setAccessibilityLabel("Local page")
        surface.clipsToBounds = true
        assemble()
    }

    private func assemble() {
        let root = LocalRoot(Tone.bar)
        root.resized = { [weak header, weak notice] width in
            header?.adapt(width: width)
            notice?.indent = width < 720 ? 20 : 104
        }
        for view in [header, notice, surface] as [NSView] {
            root.addSubview(view)
            view.translatesAutoresizingMaskIntoConstraints = false
            view.leadingAnchor.constraint(equalTo: root.leadingAnchor).isActive = true
            view.trailingAnchor.constraint(equalTo: root.trailingAnchor).isActive = true
        }
        // INVARIANT: page pixels begin below the trusted rows and are clipped
        // there, so a page can never cover its own origin or a stop reason.
        NSLayoutConstraint.activate([
            header.topAnchor.constraint(equalTo: root.topAnchor),
            notice.topAnchor.constraint(equalTo: header.bottomAnchor),
            surface.topAnchor.constraint(equalTo: notice.bottomAnchor),
            surface.bottomAnchor.constraint(equalTo: root.bottomAnchor),
        ])
        window.contentView = root
        root.layoutSubtreeIfNeeded()
    }

    func open(_ text: Data, service: LocalService) {
        let run = LocalRun(text: text, service: service)
        self.run = run
        surface.run = run
        run.onChange = { [weak self] in self?.refresh() }
        begin()
    }

    /// The file itself was refused, so there is nothing to run again.
    func refuse(_ message: String) {
        header.show("Not opened, offline", running: false)
        notice.show(message)
    }

    private func begin() {
        guard let run else { return }
        surface.reset()
        // Take the stop reason away before measuring. The first frame would
        // otherwise be short by the height of a notice that is about to go.
        notice.show(nil)
        window.contentView?.layoutSubtreeIfNeeded()
        window.makeFirstResponder(surface)
        let view = surface.view
        Task { await run.start(view: view) }
    }

    @objc func stop() { run?.stop() }
    @objc func runAgain() { if run?.isActive == false { begin() } }

    private func refresh() {
        guard let run else { return }
        surface.update()
        let errors = run.errors == 0 ? "" : ", \(run.errors) script error\(run.errors == 1 ? "" : "s")"
        switch run.state {
        case .idle, .starting:
            header.show("Local file, starting, offline", running: true)
        case .live:
            header.show("Local file, scripts on, offline" + errors, running: true)
        case .stopping:
            header.show("Local file, stopping, offline", running: true, canStop: false)
        case .stopped, .failed:
            header.show("Local file, scripts off, offline" + errors, running: false, canRun: true)
        }
        switch run.state {
        case .stopped: notice.show("You stopped this page. It no longer responds.")
        case .failed(let reason): notice.show(reason)
        default: notice.show(nil)
        }
    }

    // MARK: Window delegate

    func window(_ window: NSWindow, willUseFullScreenPresentationOptions options: NSApplication.PresentationOptions)
        -> NSApplication.PresentationOptions {
        // As in the main window, the empty toolbar must not cover the header.
        [.fullScreen, .autoHideMenuBar, .autoHideToolbar, .autoHideDock]
    }

    func windowWillClose(_ notification: Notification) {
        // Dropping the run also drops the page text and its last frame.
        run?.onChange = {}
        run?.stop()
        run = nil
        surface.run = nil
        surface.reset()
        onClose()
    }
}
