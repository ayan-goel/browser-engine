import AppKit

private final class ReaderSurface: NSView {
    override func draw(_ dirtyRect: NSRect) {
        // Offscreen captures omit the NSWindow backdrop behind native controls.
        NSColor.windowBackgroundColor.setFill()
        dirtyRect.fill()
    }
}

@MainActor
final class ReaderWindow: NSObject, NSWindowDelegate {
    let window = NSWindow(
        contentRect: NSRect(x: 0, y: 0, width: 940, height: 730),
        styleMask: [.titled, .closable, .miniaturizable, .resizable],
        backing: .buffered, defer: false
    )

    let privateMode: Bool
    var onClose: (() -> Void)?
    private let viewport = NSView()
    private var tabs: [ReaderTab] = []
    private var selected = 0
    private var closedPage: ReaderPage?
    private lazy var strip = TabStrip(owner: self)
    var tabCount: Int { tabs.count }
    var page: ReaderPage { tabs[selected].page }
    var canReopen: Bool { closedPage != nil }

    let location = NSTextField(string: "")
    var currentTab: ReaderTab { tabs[selected] }
    private let issue = NSTextField(labelWithString: "")
    private lazy var issueHeight = issue.heightAnchor.constraint(equalToConstant: 0)
    private(set) lazy var back = button("chevron.left", "Back", #selector(goBack))
    private(set) lazy var forward = button("chevron.right", "Forward", #selector(goForward))

    init(privateMode: Bool = false) {
        self.privateMode = privateMode
        super.init()
        window.isReleasedWhenClosed = false
        // AppKit must not merge privacy contexts or restore a previous session.
        window.tabbingMode = .disallowed
        window.isRestorable = false
        window.delegate = self
        window.contentMinSize = NSSize(width: 440, height: 300)
        window.center()
        let root = ReaderSurface()
        window.contentView = root
        // INVARIANT: Page paint must never cover trusted controls, even during offscreen capture.
        viewport.clipsToBounds = true
        let toolbar = makeToolbar()
        let divider = NSBox()
        divider.boxType = .separator
        issue.textColor = .systemRed
        issue.alignment = .center
        issue.lineBreakMode = .byTruncatingTail
        issue.isHidden = true

        for view in [strip, toolbar, issue, divider, viewport] {
            root.addSubview(view)
            view.translatesAutoresizingMaskIntoConstraints = false
            view.leadingAnchor.constraint(equalTo: root.leadingAnchor).isActive = true
            view.trailingAnchor.constraint(equalTo: root.trailingAnchor).isActive = true
        }
        NSLayoutConstraint.activate([
            strip.topAnchor.constraint(equalTo: root.topAnchor),
            strip.heightAnchor.constraint(equalToConstant: 36),
            toolbar.topAnchor.constraint(equalTo: strip.bottomAnchor),
            toolbar.heightAnchor.constraint(equalToConstant: 48),
            issue.topAnchor.constraint(equalTo: toolbar.bottomAnchor),
            issueHeight,
            divider.topAnchor.constraint(equalTo: issue.bottomAnchor),
            divider.heightAnchor.constraint(equalToConstant: 1),
            viewport.topAnchor.constraint(equalTo: divider.bottomAnchor),
            viewport.bottomAnchor.constraint(equalTo: root.bottomAnchor),
        ])
        root.layoutSubtreeIfNeeded()
        newTab()
    }

    @objc func newTab() { append(ReaderPage()) }

    private func append(_ page: ReaderPage) {
        let tab = ReaderTab(page: page, owner: self)
        tabs.append(tab)
        strip.add(tab.button)
        select(tabs.count - 1)
    }

    @objc func selectButton(_ sender: NSButton) {
        if let index = tabs.firstIndex(where: { $0.button === sender }) { select(index) }
    }

    func selectRelative(_ offset: Int) {
        select((selected + offset + tabs.count) % tabs.count)
    }

    private func select(_ index: Int) {
        // Only the active view participates in focus, reflow and chrome updates.
        // Detaching inactive pages also keeps their links out of the accessibility tree.
        viewport.subviews.first?.removeFromSuperview()
        window.makeFirstResponder(nil)
        selected = index
        let tab = tabs[index]
        for item in tabs { item.button.state = item === tab ? .on : .off }
        strip.reveal(tab.button)
        viewport.addSubview(page)
        page.autoresizingMask = [.width, .height]
        page.frame = viewport.bounds
        if let frame = try? page.snapshot() { present(frame) }
        else { showIssue(ReaderBridge.Failure.unavailable.localizedDescription) }
        window.makeFirstResponder(page)
    }

    func present(_ snapshot: ReaderSnapshot) {
        let title = snapshot.title.isEmpty ? "Offline Reader" : snapshot.title
        window.title = privateMode ? "Private · " + title : title
        if location.currentEditor() == nil { location.stringValue = snapshot.url }
        back.isEnabled = snapshot.canBack
        forward.isEnabled = snapshot.canForward
        showIssue(snapshot.error)
    }

    @objc func closeTab() {
        guard tabs.count > 1 else { window.close(); return }
        window.makeFirstResponder(nil)
        let removed = tabs.remove(at: selected)
        strip.remove(removed.button)
        // Retain one ordinary fixture reader in RAM. Never retain private pages
        // or fragments, which can carry user-entered data.
        if !privateMode, let frame = try? removed.page.snapshot(), !frame.url.contains("#") {
            closedPage = removed.page
        }
        select(min(selected, tabs.count - 1))
    }

    @objc func reopenTab() {
        guard let closedPage else { return }
        self.closedPage = nil
        append(closedPage)
    }

    func windowWillClose(_ notification: Notification) {
        viewport.subviews.first?.removeFromSuperview()
        window.makeFirstResponder(nil)
        location.stringValue = ""
        tabs.removeAll()
        closedPage = nil
        onClose?()
    }

    private func makeToolbar() -> NSStackView {
        let home = button("house", "Home", #selector(goHome))
        let reload = button("arrow.clockwise", "Reload", #selector(refresh))
        location.target = self
        location.action = #selector(submitAddress)
        location.delegate = self
        location.cell?.sendsActionOnEndEditing = false
        location.usesSingleLineMode = true
        location.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        location.textColor = .secondaryLabelColor
        location.lineBreakMode = .byTruncatingMiddle
        location.setAccessibilityLabel("Document address")
        location.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        location.setContentHuggingPriority(.defaultLow, for: .horizontal)

        let engine = NSTextField(labelWithString: privateMode ? "Private · Offline" : "Rust · Offline")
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

    var visibleIssue: String? {
        guard issue.superview != nil, !issue.isHiddenOrHasHiddenAncestor, !issue.bounds.isEmpty else {
            return nil
        }
        return issue.stringValue
    }

    func showIssue(_ message: String?) {
        guard issue.stringValue != message ?? "" else { return }
        issue.stringValue = message ?? ""
        // Reserve space outside page coordinates so error UI never obscures a link.
        issue.isHidden = message == nil
        issueHeight.constant = message == nil ? 0 : 26
    }
}
