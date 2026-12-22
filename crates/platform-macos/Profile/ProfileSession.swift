import Foundation

struct SavedTab: Codable, Equatable {
    let url: URL
    let zoom: Double
    let scroll: Double

    init(url: URL, zoom: Double = 1, scroll: Double = 0) {
        self.url = url
        self.zoom = zoom
        self.scroll = scroll
    }
}

struct SavedWindow: Codable, Equatable {
    let tabs: [SavedTab]
    let active: Int

    func filtered(excluding urls: Set<URL>) -> SavedWindow? {
        // Recompute the selection by original position so dropping a redacted
        // background tab cannot silently select a different visible document.
        var kept: [SavedTab] = []
        var before = 0
        for (index, tab) in tabs.enumerated() {
            guard ProfileStore.restorable(tab.url), !urls.contains(tab.url),
                  tab.zoom.isFinite, tab.zoom > 0, tab.scroll.isFinite else { continue }
            if index < active { before += 1 }
            kept.append(SavedTab(url: tab.url, zoom: tab.zoom, scroll: max(0, tab.scroll)))
        }
        if kept.isEmpty { return nil }
        return SavedWindow(tabs: kept, active: min(before, kept.count - 1))
    }
}

private struct Snapshot: Codable {
    let version: Int
    let windows: [SavedWindow]
}

extension ProfileStore {
    func session() throws -> [SavedWindow] {
        guard try setting("restore") == "1" else { return [] }
        return try readSnapshot()
    }

    func readSnapshot() throws -> [SavedWindow] {
        guard let payload = try database.scalar("SELECT payload FROM sessions WHERE id=1") else {
            return []
        }
        let snapshot = try JSONDecoder().decode(Snapshot.self, from: Data(payload.utf8))
        guard snapshot.version == 1 else { throw ProfileError.incompatibleProfile }
        return snapshot.windows.compactMap { $0.filtered(excluding: []) }
    }

    func saveSession(_ windows: [SavedWindow], generation: UInt64) throws {
        // A delayed save created before history deletion has lost authority to
        // write. Session state is opt-in even for an otherwise normal profile.
        guard generation == sessionGeneration, try setting("restore") == "1" else { return }
        try replaceSession(windows.compactMap { $0.filtered(excluding: []) })
    }

    func replaceSession(_ windows: [SavedWindow]) throws {
        // One SQLite statement commits the entire window set or none of it.
        if windows.isEmpty {
            try database.execute("DELETE FROM sessions")
        } else {
            let bytes = try JSONEncoder().encode(Snapshot(version: 1, windows: windows))
            try database.execute("INSERT OR REPLACE INTO sessions VALUES(1,?)",
                                 [String(decoding: bytes, as: UTF8.self)])
        }
    }

    func clearSession() throws {
        try replaceSession([])
        sessionGeneration += 1
    }
}
