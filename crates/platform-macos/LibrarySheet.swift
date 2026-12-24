import AppKit

extension ReaderWindow {
    @objc func showLibrary() { presentLibrary(.bookmarks) }
    @objc func showHistory() { presentLibrary(.history) }
    @objc func showSavedTabs() { presentLibrary(.tabs) }
    @objc func bookmarkPage() { presentLibrary(.bookmarks, bookmark: true) }

    private func presentLibrary(_ section: LibrarySheet.Section, bookmark: Bool = false) {
        guard let library, librarySheet == nil, tabCount > 0 else { return }
        closeDrawer()
        // End editing without submitting. The tab still owns its suspended draft.
        window.makeFirstResponder(page)
        let sheet = LibrarySheet(owner: self, store: library)
        sheet.content.sections.selectedSegment = section.rawValue
        librarySheet = sheet
        if !selfTest { window.beginSheet(sheet.panel) }
        sheet.display()
        if bookmark { sheet.requestBookmark() }
    }
}

@MainActor
final class LibrarySheet: NSObject, NSSearchFieldDelegate {
    enum Section: Int { case bookmarks, history, tabs }
    private static let listHeight: CGFloat = 392
    let panel: NSPanel
    weak var owner: ReaderWindow?
    let store: LibraryStore
    let content = LibraryView()
    var section: Section { Section(rawValue: content.sections.selectedSegment) ?? .bookmarks }
    var revision: UInt64?
    var pending: LibraryPrompt?
    var searchID = UUID()
    private var readInFlight = false
    private var repeatSearch = false

    init(owner: ReaderWindow, store: LibraryStore) {
        self.owner = owner
        self.store = store
        let width = min(520, owner.window.contentView?.bounds.width ?? 520)
        panel = NSPanel(contentRect: NSRect(x: 0, y: 0, width: width, height: Self.listHeight),
                        styleMask: [.titled], backing: .buffered, defer: false)
        super.init()
        panel.title = "Library"
        panel.isRestorable = false
        panel.isReleasedWhenClosed = false
        panel.contentView = content
        content.connect(self)
        NotificationCenter.default.addObserver(self, selector: #selector(changed),
                                                name: LibraryStore.changed, object: store)
    }

    @objc func dismiss() {
        NotificationCenter.default.removeObserver(self)
        if let parent = panel.sheetParent { parent.endSheet(panel) }
        // A retained AppKit button can send its action after the sheet
        // disappears. Retire both the row set and the pending revision.
        searchID = UUID()
        revision = nil
        pending = nil
        owner?.librarySheet = nil
        owner = nil
    }

    @objc func switchSection() {
        content.search.stringValue = ""
        pending = nil
        display()
    }

    @objc func changed() {
        guard owner != nil else { return }
        if pending != nil, store.failure == nil {
            // An open confirmation belongs to the snapshot the user saw.
            // Keep typed names, but require a new review after another edit.
            content.disableConfirmation()
            content.note("Library changed. Cancel and review the current list.")
            return
        }
        display()
    }

    @objc func display() {
        if content.bounds.height != Self.listHeight {
            panel.setContentSize(NSSize(width: content.bounds.width, height: Self.listHeight))
        }
        searchID = UUID()
        repeatSearch = false
        pending = nil
        revision = store.state?.revision
        content.reset()
        guard let state = store.state else {
            if let failure = store.failure {
                content.note(failure.libraryMessage)
                content.row([content.button("Reload Library") { [weak self] in
                    self?.store.reload()
                    self?.display()
                }])
            } else {
                content.note("Loading Library…")
            }
            return
        }
        content.search.isHidden = section == .tabs
        switch section {
        case .bookmarks:
            content.search.placeholderString = "Search bookmarks"
            content.search.describe("Search bookmarks")
            content.action("Bookmark This Page…") { [weak self] in self?.requestBookmark() }
        case .history:
            content.search.placeholderString = "Search history"
            content.search.describe("Search history")
            content.action("Clear History…") { [weak self] in self?.prompt(.clear) }
            content.option("Record history", state.recording) { [weak self] on in
                self?.apply(.history(on))
            }
            content.optionBar.addArrangedSubview(content.button("Reset Preferences…") { [weak self] in
                self?.prompt(.reset)
            })
        case .tabs:
            content.option("Allow saving tabs", state.restoring) { [weak self] on in
                if on { self?.apply(.restore(true)) } else { self?.prompt(.disable) }
            }
            if state.restoring {
                content.action("Save This Window…") { [weak self] in self?.requestTabs() }
            }
        }
        if !content.search.isHidden {
            panel.makeFirstResponder(content.search)
        } else { panel.makeFirstResponder(content.sections) }
        search()
    }

    @objc func search() {
        guard pending == nil, let state = store.state else { return }
        let id = UUID()
        searchID = id
        content.clearRows()
        let query = content.search.stringValue
        repeatSearch = false
        if section == .tabs || query.isEmpty { showRows(state); return }
        guard query.utf8.count <= 128 else {
            content.note("Search text must fit in 128 UTF-8 bytes.")
            return
        }
        // One read per sheet at a time. Revisit only the newest text when
        // input changes mid-read, never display a previous section's result.
        content.note("Searching…")
        if readInFlight {
            repeatSearch = true
            return
        }
        readInFlight = true
        store.search(query) { [weak self] result in
            guard let self else { return }
            readInFlight = false
            guard owner != nil, pending == nil else { return }
            if repeatSearch { search(); return }
            guard id == searchID else { return }
            do {
                let matches = try result.get()
                guard matches.revision == revision else { throw ProfileClient.Failure.stale }
                showRows(matches)
            } catch {
                content.note("Search failed. Reload Library to check your records.")
                content.row([content.button("Reload Library") { [weak self] in self?.store.reload() }])
            }
        }
    }

    func control(_ control: NSControl, textView: NSTextView,
                 doCommandBy commandSelector: Selector) -> Bool {
        guard commandSelector == #selector(NSResponder.cancelOperation(_:)) else { return false }
        cancel()
        return true
    }

    func controlTextDidBeginEditing(_ notification: Notification) {
        guard let field = notification.object as? NSTextField,
              let editor = field.currentEditor() as? NSTextView else { return }
        editor.isAutomaticTextCompletionEnabled = false
        editor.isAutomaticSpellingCorrectionEnabled = false
        editor.isContinuousSpellCheckingEnabled = false
        editor.isAutomaticTextReplacementEnabled = false
        editor.isAutomaticQuoteSubstitutionEnabled = false
        editor.isAutomaticDashSubstitutionEnabled = false
    }

    @objc func cancel() {
        if pending != nil { display() } else { dismiss() }
    }
}
