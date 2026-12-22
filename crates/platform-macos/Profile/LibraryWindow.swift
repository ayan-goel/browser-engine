import AppKit

@MainActor
final class LibraryWindow: NSObject, NSTableViewDataSource, NSTableViewDelegate, NSSearchFieldDelegate {
    private let store: ProfileStore
    private let window = NSWindow(
        contentRect: NSRect(x: 0, y: 0, width: 740, height: 460),
        styleMask: [.titled, .closable, .resizable, .miniaturizable], backing: .buffered, defer: false)
    private var items: [ProfileItem] = []
    private var bookmarks = false
    private lazy var open = NSButton(title: "Open", target: self, action: #selector(openSelection))
    private lazy var rename = NSButton(title: "Rename…", target: self, action: #selector(promptRename))
    private lazy var remove = NSButton(title: "Remove", target: self, action: #selector(removeSelection))
    private lazy var clear = NSButton(title: "Clear All History…", target: self, action: #selector(confirmClear))
    private let count = NSTextField(labelWithString: "")
    let search = NSSearchField()
    let table = NSTableView()
    var onOpen: ((URL) -> Void)?
    var onHistoryDeletion: (() -> Void)?

    init(store: ProfileStore) {
        self.store = store
        super.init()
        window.isReleasedWhenClosed = false
        window.contentMinSize = NSSize(width: 480, height: 280)
        window.center()
        search.delegate = self
        search.placeholderString = "Search title or address"
        search.setAccessibilityLabel("Search title or address")
        for heading in ["Title", "Address"] {
            let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier(heading))
            column.title = heading
            column.width = heading == "Title" ? 270 : 420
            table.addTableColumn(column)
        }
        table.delegate = self
        table.dataSource = self
        table.target = self
        table.doubleAction = #selector(openSelection)
        table.usesAlternatingRowBackgroundColors = true
        table.columnAutoresizingStyle = .lastColumnOnlyAutoresizingStyle
        table.rowHeight = 26
        let scroll = NSScrollView()
        scroll.hasVerticalScroller = true
        scroll.documentView = table
        scroll.borderType = .bezelBorder
        count.textColor = .secondaryLabelColor
        open.keyEquivalent = "\r"
        let actions = NSStackView(views: [count, NSView(), clear, rename, remove, open])
        let content = NSStackView(views: [search, scroll, actions])
        content.orientation = .vertical
        content.alignment = .leading
        content.spacing = 12
        content.edgeInsets = NSEdgeInsets(top: 16, left: 16, bottom: 16, right: 16)
        for child in [search, scroll, actions] {
            child.widthAnchor.constraint(equalTo: content.widthAnchor, constant: -32).isActive = true
        }
        window.contentView = content
    }

    func show(bookmarks: Bool) {
        load(bookmarks: bookmarks)
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(search)
    }

    func load(bookmarks: Bool) {
        self.bookmarks = bookmarks
        window.title = bookmarks ? "Bookmarks" : "History"
        table.setAccessibilityLabel(window.title)
        rename.isHidden = !bookmarks
        clear.isHidden = bookmarks
        search.stringValue = ""
        reload()
    }

    private var selection: ProfileItem? {
        items.indices.contains(table.selectedRow) ? items[table.selectedRow] : nil
    }

    func numberOfRows(in tableView: NSTableView) -> Int { items.count }

    func tableView(_ tableView: NSTableView, viewFor column: NSTableColumn?, row: Int) -> NSView? {
        guard items.indices.contains(row), let column else { return nil }
        let item = items[row]
        let value = column.title == "Title" ? item.title : item.url.absoluteString
        let cell = NSTextField(labelWithString: value)
        cell.lineBreakMode = .byTruncatingTail
        cell.toolTip = value
        return cell
    }

    func controlTextDidChange(_ notification: Notification) { reload() }
    func tableViewSelectionDidChange(_ notification: Notification) { updateActions() }

    private func updateActions() {
        open.isEnabled = selection != nil
        remove.isEnabled = selection != nil
        rename.isEnabled = bookmarks && selection != nil
    }

    func reload() {
        // A filtered result can reuse a row index for a different URL. Never
        // transfer a pending selection to an item the user has not selected.
        table.deselectAll(nil)
        items = []
        do { items = try store.items(bookmarks: bookmarks, query: search.stringValue) }
        catch { presentFailure() }
        table.reloadData()
        count.stringValue = items.count == 1 ? "1 item" : "\(items.count) items"
        updateActions()
    }

    @objc func openSelection() {
        guard let item = selection else { return }
        window.orderOut(nil)
        onOpen?(item.url)
    }

    @objc func removeSelection() {
        guard let item = selection else { return }
        do {
            try store.remove(id: item.id, bookmarks: bookmarks)
            if !bookmarks { onHistoryDeletion?() }
            reload()
        } catch { presentFailure() }
    }

    @objc private func promptRename() {
        guard let item = selection, bookmarks else { return }
        let alert = NSAlert()
        alert.messageText = "Rename bookmark"
        let field = NSTextField(frame: NSRect(x: 0, y: 0, width: 320, height: 24))
        field.stringValue = item.title
        alert.accessoryView = field
        alert.window.initialFirstResponder = field
        alert.addButton(withTitle: "Save")
        alert.addButton(withTitle: "Cancel")
        if alert.runModal() == .alertFirstButtonReturn { renameSelection(field.stringValue) }
    }

    func renameSelection(_ title: String) {
        guard bookmarks, let item = selection else { return }
        do {
            try store.renameBookmark(id: item.id, title: title)
            reload()
        } catch { presentFailure() }
    }

    @objc private func confirmClear() {
        let alert = NSAlert()
        alert.messageText = "Clear all history?"
        alert.informativeText = "This also removes saved session and reopen entries. Bookmarks remain."
        alert.addButton(withTitle: "Clear History").hasDestructiveAction = true
        alert.addButton(withTitle: "Cancel")
        if alert.runModal() == .alertFirstButtonReturn { clearAll() }
    }

    func clearAll() {
        guard !bookmarks else { return }
        do {
            try store.clearHistory()
            onHistoryDeletion?()
            reload()
        } catch { presentFailure() }
    }

    private func presentFailure() {
        let alert = NSAlert()
        alert.messageText = "Couldn’t access the local profile"
        alert.informativeText = "The operation failed. Check available disk space and try again."
        alert.runModal()
    }
}
