import AppKit
import WebKit

@MainActor
final class BrowserWindow: NSObject, NSWindowDelegate {
    let window = NSWindow(
        contentRect: NSRect(x: 0, y: 0, width: 1100, height: 760),
        styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false
    )
    let chrome: BrowserChrome
    let isPrivate: Bool
    private let store: WKWebsiteDataStore
    private(set) var tabs: [WebTab] = []
    private(set) var selectedIndex = -1
    private var deferred: [ObjectIdentifier: URL] = [:]
    private var closed: [URL] = []
    private var clearedGeneration: [ObjectIdentifier: UInt64] = [:]
    var drafts: [ObjectIdentifier: String] = [:]
    private(set) var switching = false
    var provider: URL?
    var onCommit: ((URL, String) -> Void)?
    var onDownload: ((WKDownload) -> Void)?
    var onClose: (() -> Void)?
    var onChange: (() -> Void)?
    var canRestore: ((URL) -> Bool)?
    var current: WebTab? { tabs.indices.contains(selectedIndex) ? tabs[selectedIndex] : nil }

    init(store: WKWebsiteDataStore, isPrivate: Bool) {
        self.isPrivate = isPrivate
        self.store = store
        chrome = BrowserChrome(isPrivate: isPrivate)
        super.init()
        window.contentView = chrome
        window.delegate = self
        window.isReleasedWhenClosed = false
        window.tabbingMode = .disallowed
        window.contentMinSize = NSSize(width: 620, height: 340)
        window.center()
        configureCommands()
    }

    func newTab(_ url: URL? = nil) {
        appendTab(deferredURL: url)
        select(tabs.count - 1)
    }

    private func appendTab(deferredURL: URL?) {
        let tab = WebTab(store: store)
        deferred[ObjectIdentifier(tab)] = deferredURL
        tabs.append(tab)
        configurePrompts(tab)
        tab.onChange = { [weak self, weak tab] in
            guard let self, let tab else { return }
            // Background updates can change a tab label but must never take
            // over the editor, page or loading indicator of the selected tab.
            if tab === self.current {
                if tab.loading && !self.chrome.find.isHidden { self.chrome.find.clear() }
                self.refresh()
            } else {
                self.updateStrip()
            }
            self.onChange?()
        }
        tab.onCommit = { [weak self, weak tab] url, title in
            guard let self, let tab else { return }
            if tab === self.current { self.chrome.find.clear() }
            let id = ObjectIdentifier(tab)
            if let generation = self.clearedGeneration[id], tab.generation <= generation { return }
            self.clearedGeneration[id] = nil
            if !self.isPrivate { self.onCommit?(url, title) }
        }
        tab.onNewTab = { [weak self, weak tab] url in
            guard let self, let tab, tab === self.current else { return }
            self.newTab(url)
        }
    }

    func select(_ index: Int) {
        guard tabs.indices.contains(index), index != selectedIndex else { return }
        current?.isActive = false
        switching = true
        window.makeFirstResponder(nil)
        switching = false
        chrome.find.clear()
        selectedIndex = index
        let tab = tabs[index]
        tab.isActive = true
        if let url = deferred.removeValue(forKey: ObjectIdentifier(tab)) {
            tab.load(url)
        }
        refresh()
        if drafts[ObjectIdentifier(tab)] != nil || (tab.url == nil && !tab.loading) {
            focusAddress()
        } else {
            focusPage()
        }
        onChange?()
    }

    func cycle(_ delta: Int) {
        guard !tabs.isEmpty else { return }
        select((selectedIndex + delta % tabs.count + tabs.count) % tabs.count)
    }

    func closeTab() { closeTab(at: selectedIndex) }

    func closeTab(at index: Int) {
        guard tabs.indices.contains(index) else { return }
        let tab = tabs[index]
        let key = ObjectIdentifier(tab)
        if let url = restorableURL(tab) { closed.append(url) }
        deferred[key] = nil
        drafts[key] = nil
        clearedGeneration[key] = nil
        tabs.remove(at: index).dispose()
        if index == selectedIndex {
            selectedIndex = -1
            if tabs.isEmpty { window.close() } else { select(min(index, tabs.count - 1)) }
        } else {
            if index < selectedIndex { selectedIndex -= 1 }
            updateStrip()
            onChange?()
        }
    }

    func windowWillClose(_ notification: Notification) {
        window.delegate = nil
        tabs.forEach { $0.dispose() }
        tabs.removeAll()
        deferred.removeAll()
        drafts.removeAll()
        clearReopen()
        onClose?()
    }

    func reopen() {
        while let url = closed.popLast() {
            if eligible(url) { newTab(url); return }
        }
    }

    func clearReopen() {
        closed.removeAll()
        // Unvisited restore targets are also history. A later tab selection
        // must not replay one after the user has cleared browsing data.
        deferred.removeAll()
        // Forget open documents as well as closed records until a fresh commit.
        // An in-flight callback from this generation cannot undo a clear.
        clearedGeneration = Dictionary(uniqueKeysWithValues: tabs.map { (ObjectIdentifier($0), $0.generation) })
        updateStrip()
    }

    private func eligible(_ url: URL) -> Bool {
        !isPrivate && canRestore?(url) == true
    }

    func restorableURL(_ tab: WebTab) -> URL? {
        guard clearedGeneration[ObjectIdentifier(tab)] == nil else { return nil }
        let candidate = deferred[ObjectIdentifier(tab)] ?? (tab.safeToRestore ? tab.url : nil)
        guard let candidate, eligible(candidate) else { return nil }
        return candidate
    }

    func restore(_ urls: [URL], active: Int) {
        guard tabs.isEmpty else { return }
        var index = 0
        for (offset, url) in urls.enumerated() where eligible(url) {
            if offset == active { index = tabs.count }
            appendTab(deferredURL: url)
        }
        if tabs.isEmpty { newTab() } else { select(index) }
    }

    private func label(_ tab: WebTab) -> String {
        let source = deferred[ObjectIdentifier(tab)]?.host
            ?? (tab.title.isEmpty ? tab.url?.host ?? "New tab" : tab.title)
        let safe = String(source.unicodeScalars.filter { !CharacterSet.controlCharacters.contains($0) })
        return String(safe.prefix(80))
    }

    private func updateStrip() {
        chrome.updateStrip(tabs.map(label), selected: selectedIndex)
    }

    func refresh() {
        guard let tab = current else { return }
        updateStrip()
        let title = label(tab)
        window.title = isPrivate ? "Private · \(title)" : title
        let location = drafts[ObjectIdentifier(tab)] ?? tab.url?.absoluteString ?? ""
        if chrome.address.stringValue != location { chrome.address.stringValue = location }
        chrome.back.isEnabled = tab.canBack
        chrome.forward.isEnabled = tab.canForward
        let action = tab.loading ? "Stop" : "Reload"
        chrome.refresh.toolTip = action
        chrome.refresh.setAccessibilityLabel(action)
        chrome.refresh.image = NSImage(
            systemSymbolName: tab.loading ? "xmark" : "arrow.clockwise",
            accessibilityDescription: action
        )
        chrome.notice(error: tab.error, pending: tab.pending)
        if tab.url == nil && !tab.loading { chrome.show(chrome.start) }
        else { chrome.show(tab.webView) }
    }
}
