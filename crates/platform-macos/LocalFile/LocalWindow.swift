import AppKit

private final class LocalBackdrop: NSView {
    override func draw(_ dirtyRect: NSRect) {
        // Offscreen captures omit the window's own backdrop behind controls.
        NSColor.windowBackgroundColor.setFill()
        dirtyRect.fill()
    }
}

/// A window outside the tab model, so a local file has no route to history,
/// bookmarks, saved tabs or reopening. Native views label its origin.
@MainActor
final class LocalWindow: NSObject, NSWindowDelegate {
    let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 900, height: 680),
                          styleMask: [.titled, .closable, .miniaturizable, .resizable],
                          backing: .buffered, defer: false)
    let surface = LocalSurface()
    let origin = NSTextField(labelWithString: "")
    let status = NSTextField(labelWithString: "")
    lazy var stopButton = button("Stop", #selector(stop))
    lazy var againButton = button("Run Again", #selector(runAgain))
    var onClose: () -> Void = {}
    private(set) var run: LocalRun?

    init(name: String) {
        super.init()
        window.isReleasedWhenClosed = false
        window.tabbingMode = .disallowed
        window.isRestorable = false
        window.isExcludedFromWindowsMenu = true
        window.delegate = self
        window.title = "Local File"
        window.contentMinSize = NSSize(width: 440, height: 300)
        window.center()
        origin.stringValue = "file://  " + name
        origin.font = .monospacedSystemFont(ofSize: 12, weight: .medium)
        origin.setAccessibilityLabel("Page origin, local file " + name)
        status.font = .systemFont(ofSize: 11)
        surface.setAccessibilityRole(.image)
        surface.setAccessibilityLabel("Local page")
        surface.clipsToBounds = true
        layout()
    }

    private func button(_ title: String, _ action: Selector) -> NSButton {
        let button = NSButton(title: title, target: self, action: action)
        button.setContentHuggingPriority(.required, for: .horizontal)
        button.setContentCompressionResistancePriority(.required, for: .horizontal)
        return button
    }

    private func layout() {
        let labels = NSStackView(views: [origin, status])
        labels.orientation = .vertical
        labels.alignment = .leading
        labels.spacing = 2
        // Let the labels take the spare width and keep the buttons at the edge.
        labels.setHuggingPriority(.init(1), for: .horizontal)
        for label in [origin, status] {
            label.lineBreakMode = .byTruncatingMiddle
            label.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        }
        let bar = NSStackView(views: [labels, stopButton, againButton])
        bar.distribution = .fill
        bar.spacing = 12
        bar.edgeInsets = NSEdgeInsets(top: 0, left: 16, bottom: 0, right: 16)
        let divider = NSBox()
        divider.boxType = .separator
        let root = LocalBackdrop()
        window.contentView = root
        for view in [bar, divider, surface] {
            root.addSubview(view)
            view.translatesAutoresizingMaskIntoConstraints = false
            view.leadingAnchor.constraint(equalTo: root.leadingAnchor).isActive = true
            view.trailingAnchor.constraint(equalTo: root.trailingAnchor).isActive = true
        }
        // INVARIANT: page pixels begin below the label and can never cover it.
        NSLayoutConstraint.activate([
            bar.topAnchor.constraint(equalTo: root.topAnchor),
            bar.heightAnchor.constraint(equalToConstant: 48),
            divider.topAnchor.constraint(equalTo: bar.bottomAnchor),
            divider.heightAnchor.constraint(equalToConstant: 1),
            surface.topAnchor.constraint(equalTo: divider.bottomAnchor),
            surface.bottomAnchor.constraint(equalTo: root.bottomAnchor),
        ])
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
    func refuse(_ message: String) { say(message, failed: true) }

    private func begin() {
        guard let run else { return }
        surface.reset()
        window.makeFirstResponder(surface)
        Task { await run.start(view: surface.view) }
    }

    @objc func stop() { run?.stop() }
    @objc func runAgain() { if run?.isActive == false { begin() } }

    private func refresh() {
        guard let run else { return }
        surface.update()
        let errors = run.errors == 0 ? "" : " \(run.errors) script error\(run.errors == 1 ? "" : "s")."
        switch run.state {
        case .idle, .starting: say("Starting an isolated page…")
        case .live: say("Local file. No network and no other files." + errors)
        case .stopping: say("Stopping…")
        case .stopped: say("Stopped. The page no longer responds." + errors)
        case .failed(let reason): say(reason + " Run Again starts over.", failed: true)
        }
    }

    private func say(_ message: String, failed: Bool = false) {
        let active = run?.isActive == true
        stopButton.isHidden = !active
        stopButton.isEnabled = run?.state != .stopping
        againButton.isHidden = active || run == nil
        guard status.stringValue != message else { return }
        status.stringValue = message
        status.textColor = failed ? .systemRed : .secondaryLabelColor
        status.setAccessibilityLabel("Page status, " + message)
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
