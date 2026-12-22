import AppKit

// The host invokes these checks on its storage worker. Only window and
// coordinator operations run on the main actor, as in the ordinary shell.
enum ProfileWindows {
    typealias Failure = ReaderChecks.Failure
    typealias Controls = LibraryControlChecks
    static let home = "fixture://reader/index.html"
    static let guide = "fixture://reader/guide.html"
    static let saved = [home, guide, home]

    static func save(_ records: RelaunchRecords) throws {
        try records.optIn()
        let store = DispatchQueue.main.sync { LibraryStore { records.root } }
        try drain(store)
        let ordinary = try DispatchQueue.main.sync {
            let window = ReaderWindow(library: store)
            window.newTab()
            window.page.open(guide)
            guard try window.page.snapshot().url == guide else { throw Failure("Ordinary visit failed") }
            return window
        }
        defer { DispatchQueue.main.sync { ordinary.window.close() } }
        try drain(store)
        let before = try records.contents()
        try DispatchQueue.main.sync {
            try exercisePrivateWindow(store, marker: records.marker)
            try checkFreshPrivateWindow()
        }
        try drain(store)
        try records.checkPrivateDenial(before)
        try DispatchQueue.main.sync {
            ordinary.newTab()
            let sheet = try savedTabs(ordinary)
            try Controls.click(sheet, "Save This Window…")
            try Controls.click(sheet, "Save This Window")
        }
        try drain(store)
        try records.checkSaved()
    }

    @MainActor
    private static func exercisePrivateWindow(_ store: LibraryStore, marker: String) throws {
        let window = ReaderWindow(privateMode: true, library: store)
        window.page.open(guide)
        let frame = try window.page.snapshot()
        window.page.open(guide + "#" + marker)
        window.bookmarkPage()
        guard frame.url == guide, frame.error == nil, frame.canBack,
              try window.page.snapshot().url == guide + "#" + marker,
              window.library == nil, window.librarySheet == nil else {
            throw Failure("Private activity reached Library or failed to commit")
        }
        // An undecorated tab is eligible for ordinary reopen. A fragment
        // alone would mask a missing private-mode check on that path.
        window.newTab()
        window.page.open("color.html")
        guard try window.page.snapshot().url == LibraryChecks.color else {
            throw Failure("Private control visit failed")
        }
        window.closeTab()
        window.reopenTab()
        guard window.tabCount == 1, !window.canReopen else { throw Failure("Reopened private tab") }
        window.window.close()
        guard window.tabCount == 0, !window.canReopen else { throw Failure("Private close kept tabs") }
    }

    @MainActor
    static func checkFreshPrivateWindow() throws {
        let window = ReaderWindow(privateMode: true)
        defer { window.window.close() }
        window.reopenTab()
        let frame = try window.page.snapshot()
        guard window.tabCount == 1, !window.canReopen, frame.url == home,
              !frame.canBack, !frame.canForward, frame.error == nil else {
            throw Failure("Private session reappeared")
        }
    }

    static func reviewAndClear(_ records: RelaunchRecords) throws {
        try records.checkSaved()
        let store = DispatchQueue.main.sync { LibraryStore { records.root } }
        try drain(store)
        let ordinary = try DispatchQueue.main.sync {
            try checkFreshPrivateWindow()
            let window = ReaderWindow(library: store)
            let sheet = try savedTabs(window)
            guard store.state?.tabs == saved, window.savedAddresses == [home] else {
                throw Failure("Relaunch changed saved order or opened tabs automatically")
            }
            try Controls.click(sheet, "Open", index: 1)
            guard window.savedAddresses == [home, guide], window.librarySheet == nil else {
                throw Failure("Saved selection did not open just the chosen page")
            }
            return window
        }
        defer { DispatchQueue.main.sync { ordinary.window.close() } }
        try drain(store)
        let ticket = try DispatchQueue.main.sync {
            // A single main-actor turn keeps completion of the replacement
            // behind Clear even if the worker has already synced its file.
            guard let state = store.state, state.tabs == saved,
                  store.apply(.tabs([home, guide]), at: state.revision), store.busy,
                  store.apply(.clearHistory, at: state.revision) else {
                throw Failure("Could not clear during pending replacement")
            }
            return state.revision
        }
        try drain(store)
        try records.checkClear(ticket)
    }

    @MainActor
    private static func savedTabs(_ window: ReaderWindow) throws -> LibrarySheet {
        window.showLibrary()
        guard let sheet = window.librarySheet else { throw Failure("Missing ordinary Library") }
        Controls.select(sheet, .tabs)
        return sheet
    }

    private static func drain(_ store: LibraryStore) throws {
        let done = DispatchSemaphore(value: 0)
        DispatchQueue.main.async { store.whenIdle { done.signal() } }
        // Only the off-main driver waits. Bound a lost completion separately
        // from the longer process timeout needed by the XPC tests.
        guard done.wait(timeout: .now() + 10) == .success,
              DispatchQueue.main.sync(execute: { store.state != nil && store.failure == nil }) else {
            throw Failure("Library did not acknowledge profile work")
        }
    }
}
