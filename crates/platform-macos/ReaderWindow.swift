import AppKit

@MainActor
final class ReaderWindow: NSObject, NSWindowDelegate {
    let window = NSWindow(
        contentRect: NSRect(x: 0, y: 0, width: 1052, height: 781),
        styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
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
    private var closedStart = false
    private(set) lazy var start = StartPage(owner: self)
    let layout = ChromeLayout()
    private(set) lazy var rail = TabRail(owner: self)
    private(set) lazy var rulers = Rulers(privateMode: privateMode)
    private(set) lazy var matches = MatchList(owner: self)
    private(set) lazy var miniatures = Miniatures(owner: self)
    var tabCount: Int { tabs.count }
    var page: ReaderPage { tabs[selected].page }
    var canReopen: Bool { closedPage.map(canRetain) ?? false }

    private func canRetain(_ page: ReaderPage) -> Bool {
        guard !privateMode, library?.clearing != true, let frame = try? page.snapshot() else {
            return false
        }
        #if LIVE_PATH
        // A web page's session ended with its tab. Nothing is left to reopen.
        guard frame.url.hasPrefix("fixture://reader/") else { return false }
        #endif
        // The current address alone misses hidden Back and Forward entries.
        // Block matching closes and reopens until the disk result is known.
        guard let key = library?.removingVisit else { return true }
        return frame.canKeepClosed(key)
    }

    let location = ChromeField(string: "")
    var currentTab: ReaderTab { tabs[selected] }
    let issue = ReaderNotice()
    private(set) lazy var toolbar = makeToolbar()
    var tabsControl: TabChip { toolbar.tabs }
    var back: NSButton { toolbar.back }
    var forward: NSButton { toolbar.forward }

    init(privateMode: Bool = false, library: LibraryStore? = nil, navigation: ReaderQueue? = nil,
         start: Bool = false) {
        self.navigation = navigation ?? ReaderQueue()
        self.library = privateMode ? nil : library
        self.privateMode = privateMode
        super.init()
        if let library = self.library {
            NotificationCenter.default.addObserver(self, selector: #selector(discardClosedPage(_:)),
                name: LibraryStore.clearingHistory, object: library)
            NotificationCenter.default.addObserver(self, selector: #selector(showRecords),
                name: LibraryStore.changed, object: library)
        }
        NotificationCenter.default.addObserver(self, selector: #selector(rulersChanged), name: Rulers.changed, object: nil)
        text.hitsChanged = { [weak self] rows in
            guard let self, tabCount > 0 else { return }
            currentTab.button.marks = rows
        }
        prepareWindow()
        assemble([toolbar, find], notice: issue, viewport: viewport)
        if start { newTab() } else { newDocument() }
    }

    /// The person's own new tab begins at the start page, ready for an address.
    @objc func newTab() {
        append(ReaderPage(navigation: navigation), start: true)
        window.makeFirstResponder(location)
    }

    /// A tab that shows its document at once, such as an opened bookmark.
    func newDocument() { append(ReaderPage(navigation: navigation), start: false) }

    private func append(_ page: ReaderPage, start: Bool) {
        let tab = ReaderTab(page: page, owner: self, start: start)
        tabs.append(tab)
        rail.add(tab.button)
        select(tabs.count - 1)
    }

    func holds(_ tab: ReaderTab) -> Bool { tabs.contains { $0 === tab } }

    /// Records changed in this or another window of the same profile.
    @objc private func showRecords() {
        showBookmark()
        start.recall()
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
        viewport.subviews.forEach { $0.removeFromSuperview() }
        window.makeFirstResponder(nil)
        matches.dismiss()
        if tabs.indices.contains(selected), tabs[selected] !== tabs[index] { tabs[selected].leave() }
        selected = index
        let tab = tabs[index]
        for item in tabs { item.button.state = item === tab ? .on : .off }
        updateTabs()
        rail.reveal(tab.button)
        viewport.addSubview(page)
        page.autoresizingMask = [.width, .height]
        text.attach(to: page)
        adaptChrome()
        viewport.superview?.layoutSubtreeIfNeeded()
        page.frame = viewport.bounds
        tab.resume()
        miniatures.refresh(tab)
        if let frame = try? page.snapshot() { present(frame) }
        else { showIssue(ReaderBridge.Failure.unavailable.localizedDescription) }
        closeDrawer()
        focusContent()
    }

    func focusContent() { window.makeFirstResponder(currentTab.showsStart ? start : page) }

    func present(_ snapshot: ReaderSnapshot) {
        // Input can target the displayed page while a reload is in flight.
        // Retire those actions on commit even when the URL is unchanged.
        if snapshot.replacedDocument { text.invalidateDocument() }
        if text.address != snapshot.url { resetFind() }
        if let result = text.present(snapshot) { find.result.stringValue = result }
        showStart(snapshot)
        let title = currentTab.name
        window.title = privateMode ? "Private · " + title : title
        if location.currentEditor() == nil { showCommittedAddress() }
        back.isEnabled = snapshot.canBack
        forward.isEnabled = snapshot.canForward
        toolbar.reload.isEnabled = !currentTab.showsStart || snapshot.pending != nil
        toolbar.show(loading: snapshot.pending != nil, owner: self)
        #if LIVE_PATH
        let detail = currentTab.showsStart ? nil : page.live.detail
        #else
        let detail: String? = nil
        #endif
        toolbar.show(destination: currentTab.showsStart ? nil : snapshot.focus.flatMap { index in
            snapshot.scene.links.indices.contains(index) ? snapshot.scene.links[index] : nil
        }, detail: detail)
        if !rulers.isHidden { rulers.show(snapshot, width: page.bounds.width) }
        issue.show(snapshot.error, pending: snapshot.pending, failed: snapshot.failedAddress,
                   retry: snapshot.retry, page: page)
    }

    /// The app is quitting with this window still open.
    func leavePages() { tabs.forEach { $0.leave() } }

    func updateTabs() {
        rail.update()
        toolbar.tabs.count = tabs.count
        if !tabs.isEmpty { toolbar.tabs.page = currentTab.name }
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
        #elseif LIVE_PATH
        // A live page is never kept for reopening. Release its services now.
        page.live.close()
        #endif
        let removed = tabs.remove(at: selected)
        removed.leave()
        miniatures.forget(removed)
        rail.remove(removed.button)
        // Retain one ordinary fixture reader in RAM. Never retain private pages
        // or fragments, which can carry user-entered data.
        if !removed.visitedFragment, canRetain(removed.page) {
            closedPage = removed.page
            closedStart = removed.showsStart
        }
        select(min(selected, tabs.count - 1))
    }

    @objc private func discardClosedPage(_ notification: Notification) {
        if !canReopen { closedPage = nil }
    }

    @objc func reopenTab() {
        guard let closedPage, canRetain(closedPage) else { return }
        self.closedPage = nil
        append(closedPage, start: closedStart)
    }

    func windowWillClose(_ notification: Notification) {
        NotificationCenter.default.removeObserver(self, name: LibraryStore.clearingHistory, object: library)
        NotificationCenter.default.removeObserver(self, name: LibraryStore.changed, object: library)
        NotificationCenter.default.removeObserver(self, name: Rulers.changed, object: nil)
        matches.dismiss()
        for tab in tabs {
            tab.leave()
            miniatures.forget(tab)
            tab.page.stopLoading()
            #if PAGE_STUDY
            tab.page.retireStudyDelivery()
            #elseif LIVE_PATH
            tab.page.live.close()
            #endif
        }
        librarySheet?.dismiss()
        text.detach()
        resetFind()
        viewport.subviews.forEach { $0.removeFromSuperview() }
        window.makeFirstResponder(nil)
        location.stringValue = ""
        tabs.removeAll()
        closedPage = nil
        onClose?()
    }

    var visibleLoading: String? { issue.visibleLoading }
    var visibleIssue: String? { issue.visibleIssue }
    var failedDestination: String? { issue.failedDestination }
    var retryButton: NSButton? { issue.retryButton }

    func showIssue(_ message: String?) { issue.show(message) }
}
