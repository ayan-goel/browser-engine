import AppKit

@MainActor
enum LibraryControlChecks {
    typealias Failure = ReaderChecks.Failure
    static let home = LibraryChecks.home
    static let guide = LibraryChecks.guide
    static let color = LibraryChecks.color

    static func run(_ root: URL) async throws {
        let store = LibraryStore { root }
        await LibraryChecks.waitForWrites(store)
        let normal = ReaderWindow(library: store)
        let other = ReaderWindow(privateMode: true, library: store)
        defer {
            normal.window.close()
            other.window.close()
        }
        let revision = store.state?.revision
        other.page.open(guide)
        await other.page.settle()
        other.bookmarkPage()
        guard other.library == nil, other.librarySheet == nil, store.state?.revision == revision,
              !store.busy else { throw Failure("Private activity reached the library") }
        normal.page.open(guide)
        await normal.page.settle()
        normal.page.open(guide + "#omitted")
        normal.bookmarkPage()
        guard normal.librarySheet?.pending == nil else { throw Failure("Offered a decorated bookmark") }
        normal.librarySheet?.dismiss()
        normal.page.open("invalid.html")
        normal.page.send("scroll", 1)
        normal.page.open(home)
        await normal.page.settle()
        await LibraryChecks.waitForWrites(store)
        guard store.state?.history == [home, guide, color], store.state?.revision == revision.map({ $0 + 3 }),
              // Two visits and the guide's place, saved once on leaving it.
              store.state?.positions.keys.sorted() == [guide] else {
            throw Failure("Failed or decorated navigation updated history")
        }
        normal.editAddress()
        guard let editor = normal.location.currentEditor() as? NSTextView else {
            throw Failure("No address editor")
        }
        editor.insertText("unsubmitted", replacementRange: editor.selectedRange())
        guard let app = NSApp as? ShellTestApplication else { throw Failure("Missing test application") }
        app.testWindow = normal.window
        defer { app.testWindow = nil }
        try ShortcutChecks.press("d", 2)
        guard let sheet = normal.librarySheet, case .bookmark(home) = sheet.pending,
              normal.location.stringValue == home else { throw Failure("Bookmark used a draft") }
        try click(sheet, "Cancel")
        guard store.state?.bookmarks.isEmpty == true, !store.busy else { throw Failure("Cancel saved a key") }
        try click(sheet, "Bookmark This Page…")
        try capture(sheet, "confirm", .aqua)
        try click(sheet, "Save Bookmark")
        await LibraryChecks.waitForWrites(store)
        try click(sheet, "Rename")
        sheet.content.name.stringValue = "bad/name"
        try click(sheet, "Rename Bookmark")
        try capture(sheet, "error", .darkAqua)
        guard !store.busy, sheet.pending != nil else { throw Failure("Accepted invalid name") }
        sheet.content.name.stringValue = "Field notes"
        try click(sheet, "Rename Bookmark")
        await LibraryChecks.waitForWrites(store)
        guard store.state?.bookmarks.first?.label == "Field notes" else { throw Failure("Rename failed") }
        try capture(sheet, "bookmarks", .aqua)
        try await search(sheet, "FIELD", hits: 1)
        try await search(sheet, "missing", hits: 0)
        select(sheet, .history)
        try await search(sheet, "GUIDE", hits: 1)
        try await search(sheet, "", hits: 3)
        try capture(sheet, "history", .darkAqua)
        try click(sheet, "Record history")
        await LibraryChecks.waitForWrites(store)
        sheet.dismiss()
        normal.newTab()
        normal.page.open(guide)
        await normal.page.settle()
        normal.newTab()
        try ShortcutChecks.press("L", 37, shift: true)
        guard let tabs = normal.librarySheet, !store.busy, store.state?.recording == false else {
            throw Failure("History opt-out failed")
        }
        select(tabs, .tabs)
        normal.page.open(guide + "#omit")
        await normal.page.settle()
        try click(tabs, "Save This Window…")
        guard tabs.pending == nil else { throw Failure("Offered a partial session") }
        normal.goBack()
        await normal.page.settle()
        try click(tabs, "Save This Window…")
        try click(tabs, "Save This Window")
        await LibraryChecks.waitForWrites(store)
        try capture(tabs, "tabs", .darkAqua)
        tabs.dismiss()
        normal.selectRelative(1)
        normal.editAddress()
        guard normal.location.stringValue == "unsubmitted" else { throw Failure("Library discarded draft") }
        try await recover(root)
        print("Library controls passed.")
    }

    static func recover(_ root: URL) async throws {
        let store = LibraryStore { root }
        await LibraryChecks.waitForWrites(store)
        let host = ReaderWindow(library: store)
        defer { host.window.close() }
        host.window.setContentSize(NSSize(width: 440, height: 420))
        host.showLibrary()
        guard let sheet = host.librarySheet else { throw Failure("Missing narrow sheet") }
        try capture(sheet, "narrow", .darkAqua)
        guard let remove = buttons(sheet.content, "Remove").first,
              remove.visibleRect.width >= remove.bounds.width - 1,
              sheet.content.bounds.width <= 440 else {
            throw Failure("Bookmark controls clipped at minimum width")
        }
        select(sheet, .tabs)
        guard store.state?.tabs == [home, guide, home], host.tabCount == 1,
              try host.page.snapshot().url == home else { throw Failure("Automatic restore or lost order") }
        try click(sheet, "Open", index: 1)
        await host.page.settle()
        guard host.tabCount == 2, try host.page.snapshot().url == guide, host.librarySheet == nil else {
            throw Failure("Selection opened the wrong tabs")
        }
        host.showLibrary()
        guard let second = host.librarySheet else { throw Failure("Missing second sheet") }
        select(second, .history)
        try click(second, "Clear History…")
        try capture(second, "clear", .aqua)
        guard second.content.bounds.height < 200, second.content.status.visibleRect.height >= 30,
              second.content.status.stringValue.contains("recently closed tabs") else {
            throw Failure("Clear confirmation did not explain the reopen effect")
        }
        try click(second, "Clear History")
        await LibraryChecks.waitForWrites(store)
        guard store.state?.tabs.isEmpty == true, store.state?.history.isEmpty == true else {
            throw Failure("Clear retained saved records")
        }
        try capture(second, "empty", .aqua)
        // Resetting both preferences belongs to Settings alone.
        guard buttons(second.content, "Reset Preferences…").isEmpty else { throw Failure("History offers a reset") }
        second.dismiss()
        host.showSettings()
        guard let settings = host.librarySheet, settings.settings else { throw Failure("Missing Settings") }
        try click(settings, "Reset Preferences…")
        try click(settings, "Reset Preferences")
        await LibraryChecks.waitForWrites(store)
        guard store.state?.recording == false, store.state?.restoring == false else {
            throw Failure("Preferences did not reset")
        }
        settings.dismiss()
        host.showLibrary()
        guard let third = host.librarySheet else { throw Failure("Missing third sheet") }
        select(third, .history)
        try click(third, "Record history")
        await LibraryChecks.waitForWrites(store)
        select(third, .tabs)
        try click(third, "Allow saving tabs")
        await LibraryChecks.waitForWrites(store)
        guard store.state?.recording == true, store.state?.restoring == true else {
            throw Failure("Opt-in controls did not update both settings")
        }
        try click(third, "Allow saving tabs")
        try click(third, "Stop Saving Tabs")
        await LibraryChecks.waitForWrites(store)
        select(third, .bookmarks)
        try click(third, "Remove")
        try click(third, "Remove Bookmark")
        await LibraryChecks.waitForWrites(store)
        guard store.state?.bookmarks.isEmpty == true, store.state?.restoring == false else {
            throw Failure("Removal or reset failed")
        }
    }

    static func select(_ sheet: LibrarySheet, _ section: LibrarySheet.Section) {
        let tabs = sheet.content.sections
        tabs.selectedSegment = section.rawValue
        tabs.sendAction(tabs.action, to: tabs.target)
    }

    static func search(_ sheet: LibrarySheet, _ text: String, hits: Int) async throws {
        let field = sheet.content.search
        field.stringValue = text
        field.sendAction(field.action, to: field.target)
        // A second read on the same serial worker fences the search reply.
        await withCheckedContinuation { continuation in
            sheet.store.search("") { _ in continuation.resume() }
        }
        guard buttons(sheet.content, "Open").count == hits else {
            throw Failure("Incorrect library results for \(text)")
        }
    }

    static func buttons(_ view: NSView, _ title: String) -> [NSButton] {
        if let button = view as? NSButton, button.title == title { return [button] }
        return view.subviews.flatMap { buttons($0, title) }
    }

    static func click(_ sheet: LibrarySheet, _ title: String, index: Int = 0) throws {
        sheet.content.layoutSubtreeIfNeeded()
        let matches = buttons(sheet.content, title)
        guard matches.indices.contains(index), !matches[index].isHiddenOrHasHiddenAncestor,
              matches[index].isEnabled else { throw Failure("Missing control: \(title)") }
        matches[index].performClick(nil)
    }

    static func capture(_ sheet: LibrarySheet, _ name: String, _ appearance: NSAppearance.Name) throws {
        sheet.panel.appearance = NSAppearance(named: appearance)
        let view = sheet.content
        view.layoutSubtreeIfNeeded()
        guard let image = view.bitmapImageRepForCachingDisplay(in: view.bounds) else {
            throw Failure("No Library surface")
        }
        view.cacheDisplay(in: view.bounds, to: image)
        guard let png = image.representation(using: .png, properties: [:]) else {
            throw Failure("Cannot encode Library surface")
        }
        try png.write(to: URL(fileURLWithPath: "target/library-\(name).png"), options: .atomic)
    }
}
