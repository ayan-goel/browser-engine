import AppKit

private final class ReaderSurface: NSView {
    override func draw(_ dirtyRect: NSRect) {
        // Offscreen captures omit the NSWindow backdrop behind native controls.
        NSColor.windowBackgroundColor.setFill()
        dirtyRect.fill()
    }
}

@MainActor
final class ReaderWindow: NSObject {
    let window = NSWindow(
        contentRect: NSRect(x: 0, y: 0, width: 940, height: 730),
        styleMask: [.titled, .closable, .miniaturizable, .resizable],
        backing: .buffered, defer: false
    )
    let page = ReaderPage()
    private let location = NSTextField(labelWithString: "")
    private let issue = NSTextField(labelWithString: "")
    private lazy var issueHeight = issue.heightAnchor.constraint(equalToConstant: 0)
    private(set) lazy var back = button("chevron.left", "Back", #selector(goBack))
    private(set) lazy var forward = button("chevron.right", "Forward", #selector(goForward))

    override init() {
        super.init()
        window.isReleasedWhenClosed = false
        window.contentMinSize = NSSize(width: 440, height: 300)
        window.title = "Offline Reader"
        window.center()
        let root = ReaderSurface()
        window.contentView = root

        // INVARIANT: The document must never paint over trusted controls.
        // AppKit can supply a dirty rect extending beyond the page during capture.
        page.clipsToBounds = true
        let toolbar = makeToolbar()
        let divider = NSBox()
        divider.boxType = .separator
        issue.textColor = .systemRed
        issue.alignment = .center
        issue.lineBreakMode = .byTruncatingTail
        issue.isHidden = true

        for view in [toolbar, issue, divider, page] {
            root.addSubview(view)
            view.translatesAutoresizingMaskIntoConstraints = false
            view.leadingAnchor.constraint(equalTo: root.leadingAnchor).isActive = true
            view.trailingAnchor.constraint(equalTo: root.trailingAnchor).isActive = true
        }
        NSLayoutConstraint.activate([
            toolbar.topAnchor.constraint(equalTo: root.topAnchor),
            toolbar.heightAnchor.constraint(equalToConstant: 48),
            issue.topAnchor.constraint(equalTo: toolbar.bottomAnchor),
            issueHeight,
            divider.topAnchor.constraint(equalTo: issue.bottomAnchor),
            divider.heightAnchor.constraint(equalToConstant: 1),
            page.topAnchor.constraint(equalTo: divider.bottomAnchor),
            page.bottomAnchor.constraint(equalTo: root.bottomAnchor),
        ])
        page.onPresent = { [weak self] in self?.present($0) }
        page.onFailure = { [weak self] in self?.showIssue($0.localizedDescription) }
        root.layoutSubtreeIfNeeded()
        window.makeFirstResponder(page)
    }

    private func makeToolbar() -> NSStackView {
        let home = button("house", "Home", #selector(goHome))
        let reload = button("arrow.clockwise", "Reload", #selector(refresh))
        location.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        location.textColor = .secondaryLabelColor
        location.lineBreakMode = .byTruncatingMiddle
        location.setAccessibilityLabel("Document address")
        location.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        location.setContentHuggingPriority(.defaultLow, for: .horizontal)

        let engine = NSTextField(labelWithString: "Rust  ·  Offline")
        engine.font = .systemFont(ofSize: 12, weight: .semibold)
        engine.textColor = .systemTeal
        engine.setContentHuggingPriority(.required, for: .horizontal)
        let bar = NSStackView(views: [back, forward, home, location, reload, engine])
        bar.distribution = .fill
        bar.edgeInsets = NSEdgeInsets(top: 0, left: 14, bottom: 0, right: 18)
        bar.spacing = 6
        bar.setCustomSpacing(16, after: home)
        bar.setCustomSpacing(16, after: reload)
        return bar
    }

    private func button(_ symbol: String, _ title: String, _ action: Selector) -> NSButton {
        let image = NSImage(systemSymbolName: symbol, accessibilityDescription: title)
        let button = NSButton(title: title, target: self, action: action)
        if let image {
            button.image = image
            button.imagePosition = .imageOnly
        }
        // Keep extra width in the address field on large windows.
        button.widthAnchor.constraint(equalToConstant: 36).isActive = true
        button.setAccessibilityLabel(title)
        button.bezelStyle = .accessoryBarAction
        button.toolTip = title
        return button
    }

    private func present(_ snapshot: ReaderSnapshot) {
        let title = snapshot.title.isEmpty ? "Offline Reader" : snapshot.title
        if window.title != title { window.title = title }
        if location.stringValue != snapshot.url { location.stringValue = snapshot.url }
        back.isEnabled = snapshot.canBack
        forward.isEnabled = snapshot.canForward
        showIssue(snapshot.error)
    }

    var visibleIssue: String? {
        guard issue.superview != nil, !issue.isHiddenOrHasHiddenAncestor, !issue.bounds.isEmpty else {
            return nil
        }
        return issue.stringValue
    }

    private func showIssue(_ message: String?) {
        guard issue.stringValue != message ?? "" else { return }
        issue.stringValue = message ?? ""
        // Reserve space outside page coordinates so error UI never obscures a link.
        issue.isHidden = message == nil
        issueHeight.constant = message == nil ? 0 : 26
    }

    @objc private func goBack() { page.send("back") }
    @objc private func goForward() { page.send("forward") }
    @objc private func goHome() { page.send("home") }
    @objc private func refresh() { page.send("reload") }

    @objc private func larger() { page.send("zoom-in") }
    @objc private func smaller() { page.send("zoom-out") }
    @objc private func actualSize() { page.send("zoom-reset") }

    func menu() -> NSMenu {
        let bar = NSMenu()
        let app = NSMenu()
        bar.addItem(withTitle: "Reader", action: nil, keyEquivalent: "").submenu = app
        app.addItem(withTitle: "Quit Reader", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        let document = NSMenu(title: "Document")
        bar.addItem(withTitle: "Document", action: nil, keyEquivalent: "").submenu = document
        for (title, action, key) in [
            ("Back", #selector(goBack), "["),
            ("Forward", #selector(goForward), "]"),
            ("Reload", #selector(refresh), "r"),
            ("Zoom In", #selector(larger), "+"),
            ("Zoom Out", #selector(smaller), "-"),
            ("Actual Size", #selector(actualSize), "0"),
            ("Home", #selector(goHome), ""),
        ] {
            document.addItem(withTitle: title, action: action, keyEquivalent: key).target = self
        }
        document.addItem(.separator())
        document.addItem(withTitle: "Close", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w")
        return bar
    }
}
