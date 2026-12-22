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
    let library: LibraryStore?
    var librarySheet: LibrarySheet?
    var savedAddresses: [String]? {
        // Never silently omit a missing, decorated or excess tab.
        guard (1...16).contains(tabs.count) else { return nil }
        return try? tabs.map { try $0.page.snapshot().url }
    }
    var onClose: (() -> Void)?
    private let viewport = NSView()
    let text = ReaderText()
    lazy var find = ReaderFind(owner: self)
    private let navigation: ReaderQueue
    private var tabs: [ReaderTab] = []
    private var selected = 0
    private var closedPage: ReaderPage?
    private lazy var strip = TabStrip(owner: self)
    var tabCount: Int { tabs.count }
    var page: ReaderPage { tabs[selected].page }
    var canReopen: Bool { closedPage.map(canRetain) ?? false }

    private func canRetain(_ page: ReaderPage) -> Bool {
        guard !privateMode, library?.clearing != true, let frame = try? page.snapshot() else {
            return false
        }
        // The current address alone misses hidden Back and Forward entries.
        // Block matching closes and reopens until the disk result is known.
        guard let key = library?.removingVisit else { return true }
        return frame.canKeepClosed(key)
    }

    let location = NSTextField(string: "")
    var currentTab: ReaderTab { tabs[selected] }
    private let issue = NSTextField(labelWithString: "")
    private lazy var issueHeight = issue.heightAnchor.constraint(equalToConstant: 0)
    private(set) lazy var back = button("chevron.left", "Back", #selector(goBack))
    private(set) lazy var forward = button("chevron.right", "Forward", #selector(goForward))

    init(privateMode: Bool = false, library: LibraryStore? = nil, navigation: ReaderQueue? = nil) {
        self.navigation = navigation ?? ReaderQueue()
        self.library = privateMode ? nil : library
        self.privateMode = privateMode
        super.init()
        if let library = self.library {
            NotificationCenter.default.addObserver(self, selector: #selector(discardClosedPage(_:)),
                name: LibraryStore.clearingHistory, object: library)
        }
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

        let chrome = NSStackView(views: [strip, toolbar, find])
        chrome.orientation = .vertical
        chrome.alignment = .width
        chrome.spacing = 0
        for view in [chrome, issue, divider, viewport] {
            root.addSubview(view)
            view.translatesAutoresizingMaskIntoConstraints = false
            view.leadingAnchor.constraint(equalTo: root.leadingAnchor).isActive = true
            view.trailingAnchor.constraint(equalTo: root.trailingAnchor).isActive = true
        }
        NSLayoutConstraint.activate([
            chrome.topAnchor.constraint(equalTo: root.topAnchor),
            strip.heightAnchor.constraint(equalToConstant: 36),
            toolbar.heightAnchor.constraint(equalToConstant: 48),
            issue.topAnchor.constraint(equalTo: chrome.bottomAnchor),
            issueHeight,
            divider.topAnchor.constraint(equalTo: issue.bottomAnchor),
            divider.heightAnchor.constraint(equalToConstant: 1),
            viewport.topAnchor.constraint(equalTo: divider.bottomAnchor),
            viewport.bottomAnchor.constraint(equalTo: root.bottomAnchor),
        ])
        root.layoutSubtreeIfNeeded()
        newTab()
    }

    @objc func newTab() { append(ReaderPage(navigation: navigation)) }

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
        text.detach()
        resetFind()
        viewport.subviews.first?.removeFromSuperview()
        window.makeFirstResponder(nil)
        selected = index
        let tab = tabs[index]
        for item in tabs { item.button.state = item === tab ? .on : .off }
        strip.reveal(tab.button)
        viewport.addSubview(page)
        page.autoresizingMask = [.width, .height]
        text.attach(to: page)
        page.frame = viewport.bounds
        if let frame = try? page.snapshot() { present(frame) }
        else { showIssue(ReaderBridge.Failure.unavailable.localizedDescription) }
        window.makeFirstResponder(page)
    }

    func present(_ snapshot: ReaderSnapshot) {
        // Input can target the displayed page while a reload is in flight.
        // Retire those actions on commit even when the URL is unchanged.
        if snapshot.replacedDocument { text.invalidateDocument() }
        if text.address != snapshot.url { resetFind() }
        text.present(snapshot)
        let title = snapshot.title.isEmpty ? "Offline Reader" : snapshot.title
        window.title = privateMode ? "Private · " + title : title
        if location.currentEditor() == nil { location.stringValue = snapshot.url }
        back.isEnabled = snapshot.canBack
        forward.isEnabled = snapshot.canForward
        showIssue(snapshot.error, pending: snapshot.pending)
    }

    @objc func closeTab() {
        guard tabs.count > 1 else { window.close(); return }
        window.makeFirstResponder(nil)
        // Reopening can preserve this very session. Revoke its ticket before
        // removing the selected tab, while callbacks still have a valid owner.
        page.stopLoading()
        #if PAGE_STUDY
        // A retained tab can outlive a close and be reopened without a new
        // local snapshot. Retire its old delivery independently of the view.
        page.retireStudyDelivery()
        #endif
        let removed = tabs.remove(at: selected)
        strip.remove(removed.button)
        // Retain one ordinary fixture reader in RAM. Never retain private pages
        // or fragments, which can carry user-entered data.
        if !removed.visitedFragment, canRetain(removed.page) {
            closedPage = removed.page
        }
        select(min(selected, tabs.count - 1))
    }

    @objc private func discardClosedPage(_ notification: Notification) {
        if !canReopen { closedPage = nil }
    }

    @objc func reopenTab() {
        guard let closedPage, canRetain(closedPage) else { return }
        self.closedPage = nil
        append(closedPage)
    }

    func windowWillClose(_ notification: Notification) {
        NotificationCenter.default.removeObserver(self, name: LibraryStore.clearingHistory, object: library)
        for tab in tabs {
            tab.page.stopLoading()
            #if PAGE_STUDY
            tab.page.retireStudyDelivery()
            #endif
        }
        librarySheet?.dismiss()
        text.detach()
        resetFind()
        viewport.subviews.first?.removeFromSuperview()
        window.makeFirstResponder(nil)
        location.stringValue = ""
        tabs.removeAll()
        closedPage = nil
        onClose?()
    }

    private var loading = false
    var visibleLoading: String? { loading ? visibleStatus : nil }
    var visibleIssue: String? { loading ? nil : visibleStatus }

    private var visibleStatus: String? {
        guard issue.superview != nil, !issue.isHiddenOrHasHiddenAncestor, !issue.bounds.isEmpty else {
            return nil
        }
        return issue.stringValue
    }

    func showIssue(_ message: String?, pending: String? = nil) {
        // Keep provisional destinations out of the address field and tab
        // title. A fragment or query can carry user input, even in fixtures.
        let destination = pending.map { $0.prefix { $0 != "#" && $0 != "?" } }
        let text = message ?? destination.map { "Loading " + $0 }
        let provisional = message == nil && destination != nil
        guard issue.stringValue != text ?? "" || provisional != loading else { return }
        loading = provisional
        issue.stringValue = text ?? ""
        issue.textColor = provisional ? .secondaryLabelColor : .systemRed
        issue.setAccessibilityLabel(provisional ? "Pending destination" : "Page error")
        // Keep both states outside page coordinates so neither hides a link.
        issue.isHidden = text == nil
        issueHeight.constant = text == nil ? 0 : 26
    }
}
