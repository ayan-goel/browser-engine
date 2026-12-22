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
        print("Cross-window history clear passed.")
    }
}
