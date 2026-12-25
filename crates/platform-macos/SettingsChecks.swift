import AppKit

/// Settings, the menu bar and the More menu against one temporary store.
@MainActor
enum SettingsChecks {
    typealias Failure = ReaderChecks.Failure

    static func run(in parent: URL) async throws {
        let store = try await LibraryChecks.seededLibrary(in: parent, name: "settings")
        let host = ReaderWindow(library: store)
        defer { host.window.close() }
        guard let app = NSApp as? ShellTestApplication else { throw Failure("Missing test application") }
        let previous = app.testWindow
        defer { app.testWindow = previous }
        app.testWindow = host.window
        try await checkPreferences(host, store)
        try await checkBookmark(host, store)
        try checkMenus(host)
        print("Settings and menu checks passed.")
    }

    private static func checkPreferences(_ host: ReaderWindow, _ store: LibraryStore) async throws {
        try ShortcutChecks.press(",", 43)
        guard let sheet = host.librarySheet, sheet.settings, let start = store.state else {
            throw Failure("Settings shortcut failed")
        }
        for (name, style) in [("light", NSAppearance.Name.aqua), ("dark", .darkAqua)] {
            sheet.panel.appearance = NSAppearance(named: style)
            sheet.content.layoutSubtreeIfNeeded()
            try ChromeCapture.write(sheet.content, "settings-" + name)
        }
        try LibraryControlChecks.click(sheet, "Record history")
        await LibraryChecks.waitForWrites(store)
        guard store.state?.recording == !start.recording, store.state?.history == start.history,
              host.librarySheet === sheet else { throw Failure("History preference changed other records") }
        let restoring = store.state?.restoring == true
        try LibraryControlChecks.click(sheet, "Allow saving tabs")
        if restoring {
            guard case .disable = sheet.pending, store.state?.restoring == true else {
                throw Failure("Stopping saved tabs skipped its review")
            }
            try LibraryControlChecks.click(sheet, "Cancel")
        }
        await LibraryChecks.waitForWrites(store)
        let before = store.state?.revision
        try LibraryControlChecks.click(sheet, "Reset Preferences…")
        try LibraryControlChecks.click(sheet, "Cancel")
        guard store.state?.revision == before, sheet.pending == nil,
              !LibraryControlChecks.buttons(sheet.content, "Record history").isEmpty else {
            throw Failure("Cancel left Settings or wrote a change")
        }
        sheet.dismiss()
    }

    private static func checkBookmark(_ host: ReaderWindow, _ store: LibraryStore) async throws {
        guard let mark = host.toolbar.bookmark, let key = store.state?.bookmarks.first?.key else {
            throw Failure("Missing bookmark control")
        }
        host.page.open(key == LibraryChecks.color ? LibraryChecks.guide : LibraryChecks.color)
        await host.page.settle()
        guard mark.symbol == "bookmark" else { throw Failure("Unsaved page looked bookmarked") }
        host.page.open(key)
        await host.page.settle()
        await LibraryChecks.waitForWrites(store)
        guard mark.symbol == "bookmark.fill", mark.accessibilityLabel() == "Edit Bookmark" else {
            throw Failure("Saved page looked unsaved")
        }
        mark.performClick(nil)
        guard let sheet = host.librarySheet, case .rename(key, _) = sheet.pending else {
            throw Failure("Bookmark control skipped its review")
        }
        sheet.dismiss()
        try await ChromeCapture.pictures(host)
        try ChromeCapture.save(host, "bookmarked", width: 1052, height: 781)
        try ChromeCapture.save(host, "bookmarked", width: 1052, height: 781, dark: true)
        guard let button = host.toolbar.library, !button.isHiddenOrHasHiddenAncestor else { throw Failure("Missing Library control") }
        button.performClick(nil)
        guard host.librarySheet?.section == .bookmarks else { throw Failure("Library control opened another section") }
        host.librarySheet?.dismiss()
        for (action, section) in [(#selector(host.showHistory), LibrarySheet.Section.history),
                                  (#selector(host.showSavedTabs), .tabs), (#selector(host.showLibrary), .bookmarks)] {
            guard NSApp.sendAction(action, to: host, from: nil), host.librarySheet?.section == section else {
                throw Failure("\(action) opened another section")
            }
            host.librarySheet?.dismiss()
        }
    }

    private static func checkMenus(_ host: ReaderWindow) throws {
        guard let bar = NSApp.mainMenu else { throw Failure("Missing menu bar") }
        let groups = bar.items.compactMap(\.submenu)
        guard groups.map(\.title) == ["Browser", "File", "Edit", "Document", "View", "Library", "Window"] else {
            throw Failure("Menu order changed: \(groups.map(\.title))")
        }
        var keys = Set<String>()
        // AppKit adds entries of its own, such as Close All and Start Dictation.
        for item in groups.flatMap(\.items) where !item.keyEquivalent.isEmpty
            && item.action.map({ host.responds(to: $0) || NSApp.delegate?.responds(to: $0) == true }) == true {
            let key = "\(item.keyEquivalentModifierMask.rawValue) \(item.keyEquivalent)"
            guard item.target == nil, keys.insert(key).inserted else {
                throw Failure("\(item.title) shares a shortcut or ignores the key window")
            }
        }
        // More offers nothing that the menu bar lacks, with the same shortcut.
        let known = Set(groups.flatMap(\.items).compactMap { item in item.action.map { "\($0) \(item.keyEquivalent)" } })
        for item in host.moreMenu().items where item.action != nil {
            guard item.target === host, let action = item.action, known.contains("\(action) \(item.keyEquivalent)") else {
                throw Failure("More has its own version of \(item.title)")
            }
        }
        let hide = NSMenuItem(title: "", action: #selector(host.toggleRail), keyEquivalent: "")
        _ = host.validateMenuItem(hide)
        guard hide.title == "Hide Tabs" else { throw Failure("Rail command has the wrong name") }
        host.toggleRail()
        _ = host.validateMenuItem(hide)
        guard hide.title == "Show Tabs" else { throw Failure("Hidden rail command has the wrong name") }
        host.toggleRail()
    }
}
