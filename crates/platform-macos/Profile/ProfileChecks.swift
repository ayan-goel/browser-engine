import AppKit

enum ProfileChecks {
    struct Failure: Error {
        let line: UInt
    }

    static func check(_ passed: Bool, line: UInt = #line) throws {
        if !passed { throw Failure(line: line) }
    }

    static func run() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        try storage(root)
        try privacy(root)
        try sessions(root)
        try recovery(root)
    }

    private static func storage(_ root: URL) throws {
        let directory = root.appendingPathComponent("profile")
        let store = try ProfileStore(directory: directory)
        let url = URL(string: "https://example.org/reading?q=private#sensitive")!
        let safe = URL(string: "https://example.org/reading")!
        try store.record(url, title: "secret search")
        let visits = try store.items(bookmarks: false, query: "")
        try check(visits.count == 1 && visits[0].url == safe)
        try check(!visits[0].title.contains("secret"))
        try store.record(safe, title: "History page title")
        let titled = try store.items(bookmarks: false, query: "PAGE TITLE")
        try check(titled.count == 1 && titled[0].url == safe)
        try store.bookmark(url, title: "It's 100% useful")
        let matches = try store.items(bookmarks: true, query: "100%")
        try check(matches.count == 1 && matches[0].url == url)
        try store.renameBookmark(id: matches[0].id, title: "Reference")
        try check(try store.items(bookmarks: true, query: "ref").count == 1)
        try store.clearHistory()
        try check(try store.items(bookmarks: false, query: "").isEmpty)
        try store.setSetting("search", value: "example")
        let reopened = try ProfileStore(directory: directory)
        try check(try reopened.setting("search") == "example")
        try check(try reopened.items(bookmarks: true, query: "example.org").count == 1)
        try reopened.clearPreferences()
        try check(try reopened.setting("search") == nil)
        try reopened.remove(id: matches[0].id, bookmarks: true)
        try check(try reopened.items(bookmarks: true, query: "").isEmpty)
    }
}

extension ProfileChecks {
    static func privacy(_ root: URL) throws {
        let store = try ProfileStore(directory: root.appendingPathComponent("privacy"))
        let rejected = [
            "file:///tmp/file", "https://user:password@example.org", "https://example.org/oauth/callback",
            "https://example.org/abc?access_token=token", "https://example.org/%63allback",
            "https://example.org/reset/897438", "https://example.org/path/12345678901234567890123456789012"
        ]
        for raw in rejected {
            let url = URL(string: raw)!
            try check(!ProfileStore.restorable(url))
            try store.record(url, title: "sensitive")
        }
        try check(try store.items(bookmarks: false, query: "").isEmpty)
        try check(!ProfileStore.restorable(URL(string: "http://example.org")!))
        for raw in ["https://bad..example.org/", "https://example.org:70000/"] {
            let invalid = URL(string: raw)!
            try check(!WebPolicy.permits(invalid))
            try check(!ProfileStore.restorable(invalid))
            try store.record(invalid, title: "invalid")
            do {
                try store.bookmark(invalid, title: "invalid")
                throw Failure(line: #line)
            } catch ProfileError.unsupportedURL {}
        }
        try check(try store.items(bookmarks: false, query: "").isEmpty)
        do {
            try store.bookmark(URL(string: rejected[1])!, title: "credential")
            throw Failure(line: #line)
        } catch ProfileError.unsupportedURL {}
    }

    static func sessions(_ root: URL) throws {
        let directory = root.appendingPathComponent("sessions")
        let store = try ProfileStore(directory: directory)
        let first = SavedTab(url: URL(string: "https://example.org/first")!)
        let second = SavedTab(url: URL(string: "https://example.org/second")!, zoom: 1.5, scroll: 120)
        let redacted = SavedTab(url: URL(string: "https://example.org/search?q=private")!)
        let windows = [SavedWindow(tabs: [first, redacted, second], active: 2)]
        try store.saveSession(windows, generation: store.sessionGeneration)
        try check(try store.session().isEmpty)
        try store.setSetting("restore", value: "1")
        let generation = store.sessionGeneration
        try store.saveSession(windows, generation: generation)
        let reopened = try ProfileStore(directory: directory)
        try check(try reopened.session() == [SavedWindow(tabs: [first, second], active: 1)])
        try store.record(first.url, title: "First")
        let visits = try store.items(bookmarks: false, query: "")
        try check(visits.count == 1)
        try store.remove(id: visits[0].id, bookmarks: false)
        try store.saveSession(windows, generation: generation)
        try check(try store.session() == [SavedWindow(tabs: [second], active: 0)])
        let stale = store.sessionGeneration
        try store.clearHistory()
        try store.saveSession(windows, generation: stale)
        try check(try store.session().isEmpty)
        try store.saveSession(windows, generation: store.sessionGeneration)
        try store.clearPreferences()
        try check(try store.session().isEmpty)
        try store.setSetting("restore", value: "1")
        try check(try store.session().isEmpty)
    }
}

extension ProfileChecks {
    private enum Interrupted: Error { case stop }

    static func recovery(_ root: URL) throws {
        let directory = root.appendingPathComponent("recovery")
        let store = try ProfileStore(directory: directory)
        let db = store.database
        let tab = SavedTab(url: URL(string: "https://example.org/restore")!)
        let previous = [SavedWindow(tabs: [tab], active: 0)]
        try store.setSetting("restore", value: "1")
        try store.saveSession(previous, generation: store.sessionGeneration)

        // Simulate interruption after writes but before COMMIT. Reopen through
        // a separate connection to verify durable state, not a cached object.
        do {
            try db.transaction {
                try db.execute("PRAGMA user_version = 2")
                try db.execute("DELETE FROM sessions")
                throw Interrupted.stop
            }
        } catch Interrupted.stop {}
        let recovered = try ProfileStore(directory: directory)
        try check(try recovered.session() == previous)

        try db.execute("PRAGMA user_version = 2")
        do {
            _ = try ProfileStore(directory: directory)
            throw Failure(line: #line)
        } catch ProfileError.incompatibleProfile {}
        try check(try db.scalar("PRAGMA user_version") == "2")

        try db.execute("PRAGMA user_version = 1")
        try db.execute("UPDATE sessions SET payload = 'malformed'")
        do {
            _ = try ProfileStore(directory: directory)
            throw Failure(line: #line)
        } catch is DecodingError {}
        try check(try db.scalar("SELECT payload FROM sessions") == "malformed")
    }
}

extension ProfileChecks {
    @MainActor static func library() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        let store = try ProfileStore(directory: root)
        let first = URL(string: "https://example.org/first")!
        let second = URL(string: "https://example.org/second")!
        try store.bookmark(first, title: "First")
        try store.record(first, title: "First")
        try store.record(second, title: "Second")
        let library = LibraryWindow(store: store)
        var opened: URL?
        var deletions = 0
        library.onOpen = { opened = $0 }
        library.onHistoryDeletion = { deletions += 1 }
        library.load(bookmarks: true)
        library.table.selectRowIndexes([0], byExtendingSelection: false)
        library.renameSelection("New name")
        try check(try store.items(bookmarks: true, query: "New name").count == 1)
        library.load(bookmarks: false)
        try check(library.table.numberOfRows == 2)
        library.search.stringValue = "second"
        library.reload()
        try check(library.table.numberOfRows == 1)
        library.table.selectRowIndexes([0], byExtendingSelection: false)
        library.openSelection()
        try check(opened == second)
        library.load(bookmarks: false)
        library.table.selectRowIndexes([0], byExtendingSelection: false)
        library.removeSelection()
        try check(deletions == 1 && library.table.numberOfRows == 1)
        library.clearAll()
        try check(deletions == 2 && library.table.numberOfRows == 0)
        try store.record(first, title: "Restart")
        library.reload()
        library.table.selectRowIndexes([0], byExtendingSelection: false)
        try store.clearHistory()
        library.reload()
        try check(library.table.numberOfRows == 0 && library.table.selectedRow == -1)
        try check(try store.items(bookmarks: true, query: "").count == 1)
    }
}
