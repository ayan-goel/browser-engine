import AppKit

/// How far a page was read: saved on leaving it, and only with consent.
@MainActor
enum PlaceChecks {
    typealias Failure = ReaderChecks.Failure

    static func run(in parent: URL) async throws {
        let root = parent.appendingPathComponent("places")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false, attributes: [.posixPermissions: 0o700])
        let store = LibraryStore { root }
        await LibraryChecks.waitForWrites(store)
        try await checkConsent(store)
        try await checkSaving(store)
        try await checkRemoval(store)
        try await checkQuickLeave(store)
        print("Reading position checks passed.")
    }

    private static func open(_ host: ReaderWindow, _ address: String) async {
        host.page.open(address)
        await host.page.settle()
    }

    private static func checkConsent(_ store: LibraryStore) async throws {
        let host = ReaderWindow(library: store)
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        await open(host, LibraryChecks.color)
        await open(host, LibraryChecks.guide)
        host.window.close()
        await LibraryChecks.waitForWrites(store)
        guard let state = store.state, state.revision == 0, state.positions.isEmpty,
              store.apply(.history(true), at: state.revision) else { throw Failure("A place was saved without consent") }
        await LibraryChecks.waitForWrites(store)
    }

    private static func checkSaving(_ store: LibraryStore) async throws {
        let host = ReaderWindow(library: store)
        defer { host.window.close() }
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        host.window.contentView?.layoutSubtreeIfNeeded()
        await open(host, LibraryChecks.color)
        await LibraryChecks.waitForWrites(store)
        let revision = store.state?.revision
        for _ in 0..<5 { host.page.send("scroll", 40) }
        guard !store.busy, store.state?.revision == revision, store.state?.positions.isEmpty == true else {
            throw Failure("Scrolling wrote to disk")
        }
        let frame = try host.page.snapshot()
        let read = Int(((frame.scroll + host.page.bounds.height) / frame.scene.height * 1000).rounded())
        await open(host, LibraryChecks.guide)
        await LibraryChecks.waitForWrites(store)
        guard store.state?.positions == [LibraryChecks.color: read], store.state?.history == [LibraryChecks.guide, LibraryChecks.color] else {
            throw Failure("Leaving a page lost its place")
        }
        // The short guide is on screen to its end. A new tab leaves it.
        host.newTab()
        await LibraryChecks.waitForWrites(store)
        guard store.state?.positions[LibraryChecks.guide] == 1000 else { throw Failure("Switching tabs lost the place") }
        try await checkStart(host, read)
        try checkLibrary(host, read)
        // A private window beside it shares no record.
        let hidden = ReaderWindow(privateMode: true)
        let before = store.state?.revision
        await open(hidden, LibraryChecks.home)
        hidden.page.send("scroll", 300)
        hidden.newTab()
        guard hidden.start.rows.allSatisfy({ $0.read == nil }) else { throw Failure("A private window showed a saved place") }
        hidden.window.close()
        await LibraryChecks.waitForWrites(store)
        guard store.state?.revision == before else { throw Failure("A private window saved a place") }
    }

    private static func checkStart(_ host: ReaderWindow, _ read: Int) async throws {
        try await ChromeCapture.pictures(host)
        let rows = host.start.rows
        guard rows.map(\.read) == [nil, store(host, LibraryChecks.guide), read], rows[0].caption == "index.html",
              rows[2].caption == GalleyButton.describe(read) else { throw Failure("New tab shows the wrong places") }
        for dark in [false, true] { try ChromeCapture.save(host, "start-read", width: 1052, height: 781, dark: dark) }
        // Click a paragraph low on the page. It opens there at another width.
        let button = rows[0]
        guard let sketch = button.sketch else { throw Failure("Missing picture") }
        host.currentTab.destination = (LibraryChecks.home, Int(sketch.place(425).characters))
        host.openFromStart(LibraryChecks.home)
        var frame = try host.page.snapshot()
        guard !host.currentTab.showsStart, let heading = frame.scene.runs.first(where: { $0.text.hasPrefix("From bytes") }),
              abs(heading.y - 24 - frame.scroll) < 1 else { throw Failure("The picked paragraph did not open") }
        // Near the end the page stops at its last row, with the text in view.
        host.newTab()
        host.currentTab.destination = (LibraryChecks.home, Int(sketch.place(1060).characters))
        host.openFromStart(LibraryChecks.home)
        frame = try host.page.snapshot()
        let view = host.page.bounds.height
        guard let last = frame.scene.runs.first(where: { $0.text.hasPrefix("Navigation experiment") }),
              abs(frame.scroll + view - frame.scene.height) < 1, last.y > frame.scroll, last.y < frame.scroll + view else {
            throw Failure("A paragraph near the end opened out of view")
        }
    }

    private static func checkLibrary(_ host: ReaderWindow, _ read: Int) throws {
        host.showHistory()
        guard let sheet = host.librarySheet else { throw Failure("Missing history") }
        let spoken = sheet.content.descendants.compactMap { ($0 as? AddressCell)?.accessibilityValue() as? String }
        // The narrow sheet speaks the note and keeps the address whole.
        let cells = sheet.content.descendants.compactMap { $0 as? AddressCell }
        guard sheet.content.bounds.width < 500 || cells.contains(where: \.showsNote) else { throw Failure("The place has no room") }
        guard spoken.contains(where: { $0.hasSuffix(LibraryChecks.color + ", " + GalleyButton.describe(read)) }) else {
            throw Failure("History does not say how far a page was read: \(spoken)")
        }
        for (name, style) in [("light", NSAppearance.Name.aqua), ("dark", .darkAqua)] {
            sheet.panel.appearance = NSAppearance(named: style)
            sheet.content.layoutSubtreeIfNeeded()
            try ChromeCapture.write(sheet.content, "library-" + name)
        }
        sheet.dismiss()
    }

    private static func store(_ host: ReaderWindow, _ key: String) -> Int? { host.library?.state?.positions[key] }

    /// These calls share one main-actor turn, so the first visit is always
    /// still being written when its page is left.
    private static func checkQuickLeave(_ store: LibraryStore) async throws {
        store.visit(LibraryChecks.guide)
        guard store.busy else { throw Failure("The visit was not being saved") }
        store.leave(LibraryChecks.guide, at: 410)
        store.visit(LibraryChecks.home)
        store.leave(LibraryChecks.home, at: 220)
        store.leave(LibraryChecks.color, at: 990)
        await LibraryChecks.waitForWrites(store)
        guard store.state?.positions == [LibraryChecks.guide: 410, LibraryChecks.home: 220] else {
            throw Failure("Leaving quickly lost a place or kept one without a visit")
        }
        // Clearing in the same turn wins over a place that is still queued.
        store.visit(LibraryChecks.color)
        store.leave(LibraryChecks.color, at: 500)
        guard let revision = store.state?.revision, store.apply(.clearHistory, at: revision) else { throw Failure("Clear was refused") }
        await LibraryChecks.waitForWrites(store)
        guard store.state?.positions.isEmpty == true, store.state?.history.isEmpty == true else {
            throw Failure("A queued place came back after a clear")
        }
    }

    private static func checkRemoval(_ store: LibraryStore) async throws {
        let host = ReaderWindow(library: store)
        defer { host.window.close() }
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        await open(host, LibraryChecks.color)
        await LibraryChecks.waitForWrites(store)
        guard let state = store.state, store.apply(.removeVisit(LibraryChecks.color), at: state.revision) else {
            throw Failure("Could not remove a visit")
        }
        // The page is still open. Leaving it must not restore its place.
        await open(host, LibraryChecks.guide)
        await LibraryChecks.waitForWrites(store)
        guard store.state?.positions[LibraryChecks.color] == nil, store.state?.history.contains(LibraryChecks.color) == false,
              let revision = store.state?.revision, store.apply(.clearHistory, at: revision) else {
            throw Failure("A removed visit kept its place")
        }
        host.newTab()
        await LibraryChecks.waitForWrites(store)
        guard store.state?.positions.isEmpty == true, store.state?.history.isEmpty == true else {
            throw Failure("Clear left a place behind")
        }
    }
}
