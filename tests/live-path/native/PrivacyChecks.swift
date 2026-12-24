import AppKit

/// Nothing about a live page reaches the records, with or without consent.
@MainActor
final class PrivacyChecks {
    func run() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("live-path-" + UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false,
                                                attributes: [.posixPermissions: 0o700])
        defer { try? FileManager.default.removeItem(at: root) }
        let library = LibraryStore { root }
        try await idle(library)
        guard let revision = library.state?.revision, library.apply(.history(true), at: revision) else {
            throw LiveFault("no consent")
        }
        try await idle(library)
        let ordinary = LiveCase(library: library)
        try await ordinary.load("/")
        ordinary.submit("https://fixture.test/status")
        try await ordinary.until("failure") { try ordinary.frame.pending == nil }
        try await idle(library)
        try LiveCase.require(library.failure == nil && library.state?.recording == true, "records failed")
        try LiveCase.require(library.state?.history == [], "a live page was recorded")
        try LiveCase.require(!LibraryStore.canOffer("https://fixture.test/"), "a live page can be saved")
        // Consent still covers the bundled pages of the same window.
        ordinary.submit("guide.html")
        await ordinary.host.page.settle()
        try await idle(library)
        try LiveCase.require(library.state?.history == ["fixture://reader/guide.html"], "bundled visit lost")

        let hidden = LiveCase(privateMode: true, library: library)
        try LiveCase.require(hidden.host.library == nil, "a private window has records")
        try await hidden.load("/")
        try LiveCase.require(hidden.host.window.title == "Private · " + LiveCase.title, "private title")
        hidden.host.window.close()
        ordinary.host.window.close()
        try await LiveCase.settled()
        try await idle(library)
        try LiveCase.require(library.state?.history == ["fixture://reader/guide.html"], "private visit recorded")
        try trace(root)
        print("No live address, title or part in the records or the container")
    }

    private func idle(_ library: LibraryStore) async throws {
        try await LiveCase.until("records") { !library.busy }
    }

    /// Search this app's own container, the only place it can write.
    private func trace(_ root: URL) throws {
        let needles = [Data("fixture.test".utf8), Data(LiveCase.title.utf8),
                       LiveCase.title.data(using: .utf16LittleEndian)!]
        var seen = 0
        for place in [URL(fileURLWithPath: NSHomeDirectory()), root] {
            let walk = FileManager.default.enumerator(at: place, includingPropertiesForKeys: [.isRegularFileKey])
            while let url = walk?.nextObject() as? URL {
                guard (try? url.resourceValues(forKeys: [.isRegularFileKey]))?.isRegularFile == true,
                      let data = try? Data(contentsOf: url) else { continue }
                seen += 1
                try LiveCase.require(!needles.contains { data.range(of: $0) != nil }, "kept in " + url.lastPathComponent)
            }
        }
        try LiveCase.require(seen > 0, "searched nothing")
    }
}
