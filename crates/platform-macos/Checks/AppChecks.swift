import AppKit
import WebKit

@MainActor
enum AppChecks {
    static func run() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: directory) }
        let store = try ProfileStore(directory: directory)
        let app = BrowserApp()
        app.profile = store
        let regular = app.openWindow()
        let secret = app.openWindow(privateMode: true)
        let other = app.openWindow(privateMode: true)
        defer { regular.window.close() }
        guard let tab = regular.current, let hidden = secret.current, let sibling = other.current else {
            throw CheckFailure("Missing tab.")
        }
        let ephemeral = hidden.webView.configuration.websiteDataStore
        guard !ephemeral.isPersistent, tab.webView.configuration.websiteDataStore.isPersistent,
              sibling.webView.configuration.websiteDataStore === ephemeral else {
            throw CheckFailure("Invalid normal or private session.")
        }
        let url = URL(string: "https://example.invalid/notes")!
        hidden.onCommit?(url, "Private")
        guard try store.items(bookmarks: false, query: "").isEmpty else {
            throw CheckFailure("Private visit persisted.")
        }
        tab.onCommit?(url, "Public")
        guard try store.items(bookmarks: false, query: "notes").count == 1 else {
            throw CheckFailure("Missing normal visit.")
        }
        secret.window.close()
        other.window.close()
        let replacement = app.openWindow(privateMode: true)
        defer { replacement.window.close() }
        guard let fresh = replacement.current,
              fresh.webView.configuration.websiteDataStore !== ephemeral else {
            throw CheckFailure("Last private close did not release the session.")
        }
        try store.setSetting("restore", value: "1")
        tab.url = url
        tab.committedRead = true
        tab.webView.pageZoom = 1.25
        fresh.url = URL(string: "https://private.invalid/")
        fresh.committedRead = true
        app.save(generation: store.sessionGeneration)
        let restarted = try ProfileStore(directory: directory)
        let snapshot = try restarted.session()
        guard snapshot.count == 1, snapshot[0].tabs == [SavedTab(url: url, zoom: 1.25)] else {
            throw CheckFailure("Session lost normal data or persisted a private page.")
        }
        try store.clearHistory()
        app.historyDeleted()
        app.save(generation: store.sessionGeneration)
        guard try restarted.session().isEmpty else { throw CheckFailure("Deleted session reappeared.") }
        let invalid = URL(string: "file:///private/test.html")!
        tab.submit(invalid.absoluteString, provider: nil)
        guard tab.error != nil, tab.pending == nil else {
            throw CheckFailure("Disallowed address started navigation.")
        }
        print("App window ownership, profile dispatch and private teardown passed.")
    }
}
