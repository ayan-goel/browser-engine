import AppKit

extension LibraryChecks {
    static func checkVisitRemoval(in parent: URL) async throws {
        let store = try await seededLibrary(in: parent, name: "remove")
        let other = try await seededLibrary(in: parent, name: "unrelated")
        let current = ReaderWindow(library: store)
        let back = ReaderWindow(library: store)
        let forward = ReaderWindow(library: store)
        let branch = ReaderWindow(library: store)
        let sibling = ReaderWindow(library: other)
        let matching = [current, back, forward]
        let windows = matching + [branch, sibling]
        defer { windows.forEach { $0.window.close() } }
        for host in windows {
            host.newTab()
            host.page.open(guide)
            await host.page.settle()
            var expected = guide
            if host === forward || host === branch {
                expected = home
                host.goBack()
                await host.page.settle()
            }
            if host === back || host === branch {
                expected = color
                host.page.open(color)
                await host.page.settle()
            }
            guard try host.page.snapshot().url == expected else { throw Failure("Wrong close page") }
            host.closeTab()
            guard host.canReopen else { throw Failure("No closed page") }
        }
        // Leave another guide open and close it in the same actor turn as
        // deletion. Its close must not replace the unrelated branch.
        branch.newTab()
        branch.page.open(guide)
        await branch.page.settle()
        current.page.open(guide)
        await current.page.settle()
        await waitForWrites(store)
        await waitForWrites(other)
        guard let recorded = store.state, store.apply(.tabs(recorded.tabs), at: recorded.revision),
              !store.apply(.removeVisit(guide), at: recorded.revision) else {
            throw Failure("Removal inherited an in-flight save")
        }
        await waitForWrites(store)
        guard let state = store.state, let independent = other.state,
              !store.apply(.removeVisit(guide), at: state.revision - 1),
              windows.allSatisfy({ $0.canReopen }) else { throw Failure("Stale removal changed reopen") }
        guard store.apply(.removeVisit(guide), at: state.revision) else {
            throw Failure("Current removal failed")
        }
        // Stay on this actor turn until every window tries to reopen.
        // Disk speed cannot decide which side of acknowledgement we test.
        branch.closeTab()
        store.visit(guide)
        store.visit(color)
        for host in matching {
            host.reopenTab()
            guard !host.canReopen, host.tabCount == 1 else { throw Failure("Reopened during removal") }
        }
        guard branch.canReopen, sibling.canReopen else { throw Failure("Blocked unrelated reopen") }
        await waitForWrites(store)
        guard let saved = store.state, saved.revision == state.revision + 2,
              saved.history == [color, home], saved.tabs == [home, color, home],
              saved.recording, saved.restoring, saved.bookmarks.first?.key == guide,
              matching.allSatisfy({ !$0.canReopen && $0.tabCount == 1 }),
              try current.page.snapshot().url == guide, current.back.isEnabled,
              other.state?.revision == independent.revision, other.state?.tabs == independent.tabs,
              other.state?.history == independent.history else {
            throw Failure("Removal lost unrelated data or restored a match")
        }
        branch.reopenTab()
        sibling.reopenTab()
        guard branch.tabCount == 2, try branch.page.snapshot().url == color,
              sibling.tabCount == 2, try sibling.page.snapshot().url == guide else {
            throw Failure("Removal crossed a profile or a discarded branch")
        }
        try await checkFailedRemoval(in: parent)
        print("Selective history removal passed.")
    }

    static func seededLibrary(in parent: URL, name: String) async throws -> LibraryStore {
        let root = parent.appendingPathComponent(name)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false,
                                                attributes: [.posixPermissions: 0o700])
        let store = LibraryStore { root }
        await waitForWrites(store)
        for edit in [ProfileClient.Edit.history(true), .restore(true), .confirm(guide),
                     .visit(home), .visit(guide), .visit(color), .tabs([guide, home, color, guide, home])] {
            guard let revision = store.state?.revision, store.apply(edit, at: revision) else {
                throw Failure("Could not seed history")
            }
            await waitForWrites(store)
        }
        return store
    }

    private static func checkFailedRemoval(in parent: URL) async throws {
        let seed = try await seededLibrary(in: parent, name: "competing")
        let root = parent.appendingPathComponent("competing")
        let stale = LibraryStore { root }
        await waitForWrites(stale)
        let host = ReaderWindow(library: stale)
        defer { host.window.close() }
        host.newTab()
        host.closeTab()
        guard let rev = stale.state?.revision, seed.apply(.history(false), at: rev) else {
            throw Failure("No competing edit")
        }
        await waitForWrites(seed)
        guard stale.apply(.removeVisit(home), at: rev) else { throw Failure("No stale edit") }
        await waitForWrites(stale)
        guard stale.failure == .stale, host.canReopen else { throw Failure("Stale disk edit lost reopen") }

        let uncertain = LibraryStore(uncertainSyncAt: rev + 1) { root }
        await waitForWrites(uncertain)
        let second = ReaderWindow(library: uncertain)
        defer { second.window.close() }
        second.newTab()
        second.closeTab()
        guard second.canReopen, uncertain.apply(.removeVisit(home), at: rev + 1) else {
            throw Failure("Missing uncertain removal")
        }
        await waitForWrites(uncertain)
        guard uncertain.failure == .durabilityUnknown, !second.canReopen else {
            throw Failure("Uncertain removal retained a matching page")
        }
        uncertain.reload()
        await waitForWrites(uncertain)
        guard uncertain.state?.history == [color, guide], uncertain.state?.tabs == [guide, color, guide],
              uncertain.state?.revision == rev + 2 else { throw Failure("Replayed uncertain removal") }
    }
}
