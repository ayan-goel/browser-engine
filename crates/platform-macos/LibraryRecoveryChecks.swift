import Foundation

extension LibraryChecks {
    static func checkRecovery(in parent: URL) async throws {
        let root = parent.appendingPathComponent("recovery")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false,
                                                attributes: [.posixPermissions: 0o700])
        let seed = LibraryStore { root }
        await waitForWrites(seed)
        for edit in [ProfileClient.Edit.history(true), .restore(true), .confirm(home), .visit(home)] {
            guard let revision = seed.state?.revision, seed.apply(edit, at: revision) else {
                throw Failure("Could not prepare recovery records")
            }
            await waitForWrites(seed)
        }
        guard let before = seed.state, before.history == [home], before.tabs.isEmpty else {
            throw Failure("Missing initial recovery records")
        }

        // Queue on the same main-actor turn so the worker cannot acknowledge
        // the save before both visits are waiting. Replaying even an identical
        // save would consume another revision.
        let tabs = [guide, home, guide]
        let saved = try await uncertainEdit(in: root, at: before.revision, edit: .tabs(tabs)) { store in
            store.visit(guide)
            store.visit(color)
        }
        guard saved.tabs == tabs, saved.history == [home] else {
            throw Failure("Lost the replacement or replayed queued visits")
        }

        // A pending clear must be abandoned when its predecessor is uncertain.
        // The subsequent explicit clear exercises failure of the clear itself.
        let visited = try await uncertainEdit(in: root, at: saved.revision, edit: .visit(guide)) { store in
            guard store.apply(.clearHistory, at: saved.revision) else {
                throw Failure("Could not queue clear behind visit")
            }
        }
        guard visited.history == [guide, home], visited.tabs == tabs else {
            throw Failure("Lost the visit or replayed a queued clear")
        }
        let cleared = try await uncertainEdit(in: root, at: visited.revision, edit: .clearHistory) { store in
            store.visit(color)
        }
        guard cleared.history.isEmpty, cleared.tabs.isEmpty else {
            throw Failure("Records returned after an uncertain clear")
        }
        print("Library recovery checks passed.")
    }

    private static func uncertainEdit(
        in root: URL, at revision: UInt64, edit: ProfileClient.Edit,
        queue: (LibraryStore) throws -> Void
    ) async throws -> ProfileClient.State {
        let store = LibraryStore(uncertainSyncAt: revision) { root }
        await waitForWrites(store)
        guard store.apply(edit, at: revision), store.busy else {
            throw Failure("Could not start recovery edit")
        }
        try queue(store)
        await waitForWrites(store)
        let stale = ProfileClient.Edit.tabs([color])
        store.visit(color)
        guard store.failure == .durabilityUnknown, store.state == nil, !store.busy,
              !store.apply(stale, at: revision), !store.apply(stale, at: revision + 1) else {
            throw Failure("Unverified save did not retire the active revision")
        }
        store.reload()
        guard store.busy, store.state == nil, !store.apply(stale, at: revision + 1) else {
            throw Failure("Accepted an edit before reload completed")
        }
        await waitForWrites(store)
        guard store.failure == nil, let current = store.state, current.revision == revision + 1,
              current.recording, current.restoring, current.bookmarks.count == 1,
              current.bookmarks.first?.key == home, !store.apply(stale, at: revision) else {
            throw Failure("Reload replayed an intent or changed unrelated records")
        }
        // Only a new decision made against the reloaded snapshot can write.
        let label = "Review \(current.revision)"
        guard store.apply(.rename(home, label), at: current.revision) else {
            throw Failure("Fresh intent refused after reload")
        }
        await waitForWrites(store)
        let reopened = LibraryStore { root }
        await waitForWrites(reopened)
        guard let next = reopened.state, next.revision == current.revision + 1,
              next.bookmarks.first?.label == label, next.history == current.history,
              next.tabs == current.tabs else {
            throw Failure("Fresh intent lost or stale work returned on reopen")
        }
        return next
    }
}
