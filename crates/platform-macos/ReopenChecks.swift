import AppKit

extension LibraryChecks {
    static func checkReopenClear(in parent: URL) async throws {
        let root = parent.appendingPathComponent("shared")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false,
                                                attributes: [.posixPermissions: 0o700])
        let store = LibraryStore { root }
        await waitForWrites(store)
        let first = ReaderWindow(library: store)
        let second = ReaderWindow(library: store)
        let independent = ReaderWindow()
        defer {
            for host in [first, second, independent] { host.window.close() }
        }
        for host in [first, second, independent] {
            host.newTab()
            host.closeTab()
            guard host.canReopen else { throw Failure("Missing initial reopen entry") }
        }
        guard let revision = store.state?.revision,
              !store.apply(.clearHistory, at: revision + 1), first.canReopen, second.canReopen else {
            throw Failure("Stale clear changed a window")
        }
        // Hold the preceding edit's acknowledgement behind this main-actor
        // turn. A queued clear must revoke reopen immediately, even when
        // history was empty and recording was never enabled.
        guard store.apply(.confirm(home), at: revision), store.busy,
              store.apply(.clearHistory, at: revision) else { throw Failure("Clear not accepted") }
        for host in [first, second] {
            host.reopenTab()
            guard host.tabCount == 1, !host.canReopen else { throw Failure("Reopened a cleared tab") }
            host.newTab()
            host.closeTab()
            guard !host.canReopen else { throw Failure("Close during clear left an entry") }
        }
        await waitForWrites(store)
        guard store.failure == nil, store.state?.bookmarks.count == 1,
              !first.canReopen, !second.canReopen, independent.canReopen else {
            throw Failure("Clear crossed a profile boundary or restored an entry")
        }
        first.newTab()
        first.closeTab()
        first.reopenTab()
        guard first.tabCount == 2 else { throw Failure("Fresh close was not eligible") }
        first.closeTab()
        try await checkRecordedClear(store, windows: [first, second])
        print("Cross-window history clear passed.")
    }

    private static func checkRecordedClear(_ store: LibraryStore, windows: [ReaderWindow]) async throws {
        guard let app = NSApp as? ShellTestApplication, let menu = app.mainMenu else {
            throw Failure("Missing shortcut host")
        }
        let previous = app.testWindow
        defer { app.testWindow = previous }
        for edit in [ProfileClient.Edit.history(true), .restore(true)] {
            guard let rev = store.state?.revision, store.apply(edit, at: rev) else {
                throw Failure("Missing opt-in")
            }
            await waitForWrites(store)
        }
        for window in windows {
            app.testWindow = window.window
            try ShortcutChecks.press("t", 17)
            window.page.open(guide)
            await window.page.settle()
            guard try window.page.snapshot().url == guide else { throw Failure("Guide failed") }
            try ShortcutChecks.press("w", 13)
            guard window.canReopen else { throw Failure("No guide to clear") }
        }
        await waitForWrites(store)
        guard let old = store.state, old.history.contains(guide),
              store.apply(.tabs([home, guide]), at: old.revision),
              store.apply(.clearHistory, at: old.revision) else {
            throw Failure("Missing recorded clear")
        }
        await waitForWrites(store)
        guard let cleared = store.state, cleared.revision == old.revision + 2,
              cleared.history.isEmpty, cleared.tabs.isEmpty, cleared.bookmarks.first?.key == home else {
            throw Failure("Clear lost a record or retained a visit")
        }
        for window in windows {
            app.testWindow = window.window
            // A disabled command may be rejected by AppKit before dispatch.
            // Only the resulting tab state proves no page was restored.
            guard let event = NSEvent.keyEvent(
                with: .keyDown, location: .zero, modifierFlags: [.command, .shift],
                timestamp: 0, windowNumber: window.window.windowNumber, context: nil,
                characters: "T", charactersIgnoringModifiers: "T", isARepeat: false, keyCode: 17
            ) else { throw Failure("Cannot form reopen shortcut") }
            _ = menu.performKeyEquivalent(with: event)
            guard !window.canReopen, window.tabCount == 1, try window.page.snapshot().url == home else {
                throw Failure("Cleared guide reopened")
            }
            try ShortcutChecks.press("t", 17)
            try ShortcutChecks.press("w", 13)
            try ShortcutChecks.press("T", 17, shift: true)
            guard window.tabCount == 2 else { throw Failure("Fresh reopen failed") }
        }
    }
}
