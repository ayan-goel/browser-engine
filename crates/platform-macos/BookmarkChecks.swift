import AppKit

extension LibraryControlChecks {
    static func checkBookmarks(in parent: URL) async throws {
        guard let app = NSApp as? ShellTestApplication else { throw Failure("No test application") }
        let previous = app.testWindow
        defer { app.testWindow = previous }
        for width in [440, 520] {
            let store = try await LibraryChecks.seededLibrary(in: parent, name: "marks-\(width)")
            guard let revision = store.state?.revision, store.apply(.history(false), at: revision) else {
                throw Failure("Missing local store")
            }
            await LibraryChecks.waitForWrites(store)
            let host = ReaderWindow(library: store)
            defer { host.window.close() }
            host.window.setContentSize(NSSize(width: width, height: 420))
            app.testWindow = host.window
            try ShortcutChecks.press("d", 2)
            guard let sheet = host.librarySheet, case .bookmark(home) = sheet.pending else {
                throw Failure("Expected exact home bookmark")
            }
            try click(sheet, "Save Bookmark")
            await LibraryChecks.waitForWrites(store)
            sheet.dismiss()
            try ShortcutChecks.press("d", 2)
            guard let edit = host.librarySheet, case .rename(home, "") = edit.pending else {
                throw Failure("Command-D did not offer the existing bookmark")
            }
            edit.content.name.stringValue = "Read later"
            try click(edit, "Rename Bookmark")
            await LibraryChecks.waitForWrites(store)
            guard let saved = store.state, saved.bookmarks.count == 2,
                  saved.bookmarks.last?.label == "Read later" else {
                throw Failure("Editing duplicated a bookmark or lost the label")
            }
            app.testWindow = edit.panel
            try key(edit, "3", 20, .command)
            guard edit.section == .tabs else { throw Failure("Missing Saved Tabs shortcut") }
            try key(edit, "1", 18, .command)
            guard edit.section == .bookmarks, edit.content.search.currentEditor() != nil else {
                throw Failure("Missing bookmark search focus")
            }
            try key(edit, "\r", 36, .command, required: false)
            guard host.tabCount == 1 else { throw Failure("Ambiguous results opened") }
            try await search(edit, "later", hits: 1)
            let oldRows = ["Open", "Rename", "Remove"].compactMap { buttons(edit.content, $0).first }
            guard oldRows.count == 3 else { throw Failure("Incomplete bookmark actions") }
            try await search(edit, "guide", hits: 1)
            for button in oldRows { button.sendAction(button.action, to: button.target) }
            try key(edit, "\r", 36, [], required: false)
            guard edit.pending == nil, host.tabCount == 1, !store.busy else {
                throw Failure("Stale row or plain Return activated a bookmark")
            }
            try key(edit, "\r", 36, .command)
            await host.page.settle()
            guard host.librarySheet == nil, host.tabCount == 2, try host.page.snapshot().url == guide,
                  store.state?.revision == saved.revision else {
                throw Failure("Bookmark shortcut missed the only result or wrote to storage")
            }
            app.testWindow = host.window
            host.showLibrary()
            guard let closing = host.librarySheet else { throw Failure("Missing bookmark list") }
            try click(closing, "Remove")
            guard let button = buttons(closing.content, "Remove Bookmark").first else {
                throw Failure("Missing bookmark review")
            }
            closing.dismiss()
            button.sendAction(button.action, to: button.target)
            closing.confirm()
            guard !store.busy, store.state?.revision == saved.revision else {
                throw Failure("Dismissed bookmark review wrote a change")
            }
        }
        print("Bookmark keyboard and stale-action checks passed.")
    }
}
