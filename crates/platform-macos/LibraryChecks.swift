import AppKit

@MainActor
enum LibraryChecks {
    typealias Failure = ReaderChecks.Failure
    static let home = "fixture://reader/index.html"
    static let guide = "fixture://reader/guide.html"
    static let color = "fixture://reader/color.html"

    static func waitForWrites(_ library: LibraryStore) async {
        await withCheckedContinuation { continuation in
            library.whenIdle { continuation.resume() }
        }
    }

    static func run() async throws {
        let manager = FileManager.default
        let parent = manager.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try manager.createDirectory(at: parent, withIntermediateDirectories: false,
                                    attributes: [.posixPermissions: 0o700])
        defer { try? manager.removeItem(at: parent) }
        let root = try LibraryStore.profileDirectory(in: parent)
        let library = LibraryStore { try LibraryStore.profileDirectory(in: parent) }
        await waitForWrites(library)
        guard let initial = library.state, !initial.recording, !initial.restoring,
              library.apply(.history(true), at: initial.revision) else {
            throw Failure("Unexpected initial library preferences")
        }
        await waitForWrites(library)
        library.visit(home)
        library.visit(guide)
        library.visit(home)
        library.visit(color + "#private")
        await waitForWrites(library)
        guard let prior = library.state, prior.history == [home, guide],
              library.apply(.restore(true), at: prior.revision) else {
            throw Failure("Library reordered commits or accepted a fragment")
        }
        await waitForWrites(library)
        // These intents share a main-actor turn. The save cannot finish
        // before Clear, regardless of filesystem timing.
        guard let revision = library.state?.revision,
              library.apply(.tabs([home, guide]), at: revision),
              library.apply(.clearHistory, at: revision) else {
            throw Failure("Could not queue a clear during a save")
        }
        await waitForWrites(library)
        let reopened = LibraryStore { root }
        await waitForWrites(reopened)
        guard let clear = reopened.state, clear.history.isEmpty, clear.tabs.isEmpty,
              clear.revision == revision + 2, clear.restoring, clear.recording,
              !reopened.apply(.confirm(home), at: revision) else {
            throw Failure("Clear lost a race to a pending save")
        }
        reopened.visit(color)
        await waitForWrites(reopened)
        library.visit(guide)
        await waitForWrites(library)
        guard library.failure == .stale, library.state == nil else {
            throw Failure("Competing writer was overwritten")
        }
        library.reload()
        await waitForWrites(library)
        guard library.state?.history == [color] else { throw Failure("Replayed a stale visit") }
        print("Library storage checks passed.")
        try await checkRecovery(in: parent)
        try await checkReopenClear(in: parent)
        try await checkVisitRemoval(in: parent)
        try await PlaceChecks.run(in: parent)
        try await LibraryControlChecks.checkHistory(in: parent)
        try await LibraryControlChecks.checkBookmarks(in: parent)
        try await SettingsChecks.run(in: parent)
        try await LibraryControlChecks.run(root)
    }
}
