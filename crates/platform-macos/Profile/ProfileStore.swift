import Foundation

struct ProfileItem {
    let id: Int64
    let url: URL
    let title: String
}

// One store per normal profile, serialized by its main-thread owner. Private
// windows have no database reference and cannot persist records through it.
final class ProfileStore {
    let database: ProfileDatabase
    var sessionGeneration: UInt64 = 0

    init(directory: URL) throws {
        database = try ProfileDatabase(directory: directory)
        // Validate even when restore is off. A corrupt or future snapshot must
        // survive for recovery instead of being overwritten by a new session.
        _ = try readSnapshot()
    }

    func record(_ url: URL, title: String) throws {
        guard let cleaned = Self.historyURL(url) else { return }
        // A search title can repeat private terms removed from the URL.
        let label = cleaned == url ? title : cleaned.host ?? ""
        try database.execute(
            "INSERT INTO items(bookmark,url,title,saved) VALUES(0,?,?,?)",
            [cleaned.absoluteString, Self.label(label), String(Date().timeIntervalSince1970)])
    }

    func bookmark(_ url: URL, title: String) throws {
        // A bookmark is an explicit save of the reviewed URL. Never transform
        // it silently into a different resource or store embedded credentials.
        guard WebPolicy.permits(url) else { throw ProfileError.unsupportedURL }
        try database.execute("""
            INSERT INTO items(bookmark,url,title,saved) VALUES(1,?,?,?)
            ON CONFLICT(url) WHERE bookmark=1 DO UPDATE SET title=excluded.title
            """, [url.absoluteString, Self.label(title), String(Date().timeIntervalSince1970)])
    }

    func renameBookmark(id: Int64, title: String) throws {
        try database.execute("UPDATE items SET title=? WHERE id=? AND bookmark=1",
                             [Self.label(title), String(id)])
    }

    func items(bookmarks: Bool, query: String) throws -> [ProfileItem] {
        let rows = try database.rows("""
            SELECT id,url,title FROM items
            WHERE bookmark=? AND (instr(lower(title),lower(?)) OR instr(lower(url),lower(?)))
            ORDER BY id DESC
            """, [bookmarks ? "1" : "0", query, query])
        return try rows.map { row in
            guard let id = Int64(row[0]), let url = URL(string: row[1]),
                  WebPolicy.permits(url), bookmarks || Self.historyURL(url) == url else {
                throw ProfileError.invalidData
            }
            return ProfileItem(id: id, url: url, title: Self.label(row[2]))
        }
    }

    func remove(id: Int64, bookmarks: Bool) throws {
        if bookmarks {
            try database.execute("DELETE FROM items WHERE id=? AND bookmark=1", [String(id)])
            return
        }
        try database.transaction {
            if let address = try database.scalar(
                "SELECT url FROM items WHERE bookmark=0 AND id=?", [String(id)]),
               let url = URL(string: address) {
                let kept = try readSnapshot().compactMap { $0.filtered(excluding: [url]) }
                try replaceSession(kept)
            }
            try database.execute("DELETE FROM items WHERE id=? AND bookmark=0", [String(id)])
        }
        sessionGeneration += 1
    }

    func clearHistory() throws {
        // Delete both representations together to prevent history resurrection
        // through restore after a crash between the two operations.
        try database.transaction {
            try database.execute("DELETE FROM items WHERE bookmark=0")
            try replaceSession([])
        }
        sessionGeneration += 1
    }

    func setting(_ key: String) throws -> String? {
        try database.scalar("SELECT value FROM preferences WHERE key=?", [key])
    }

    func setSetting(_ key: String, value: String?) throws {
        let disableRestore = key == "restore" && value != "1"
        try database.transaction {
            if let value {
                try database.execute("INSERT OR REPLACE INTO preferences VALUES(?,?)", [key, value])
            } else {
                try database.execute("DELETE FROM preferences WHERE key=?", [key])
            }
            if disableRestore { try replaceSession([]) }
        }
        if disableRestore { sessionGeneration += 1 }
    }

    func clearPreferences() throws {
        try database.transaction {
            try database.execute("DELETE FROM preferences")
            try replaceSession([])
        }
        sessionGeneration += 1
    }
}

extension ProfileStore {
    static func restorable(_ url: URL) -> Bool {
        url.scheme?.lowercased() == "https" && historyURL(url) == url
    }

    private static func historyURL(_ url: URL) -> URL? {
        guard WebPolicy.permits(url), var parts = URLComponents(url: url, resolvingAgainstBaseURL: true) else {
            return nil
        }
        // Omit authentication routes and opaque path tokens entirely. Stripping
        // their queries alone could still put a credential into the history.
        let sensitive: Set<String> = [
            "auth", "oauth", "oauth2", "callback", "signin", "login", "token", "access_token",
            "id_token", "password", "reset", "code", "session", "secret", "sso", "saml", "apikey"
        ]
        let segments = parts.path.lowercased().split { !$0.isLetter && !$0.isNumber }
        guard !segments.contains(where: { sensitive.contains(String($0)) || $0.count >= 32 }),
              !parts.path.contains("%") else { return nil }
        for field in parts.queryItems ?? [] where sensitive.contains(field.name.lowercased()) {
            return nil
        }
        parts.query = nil
        parts.fragment = nil
        return parts.url
    }

    private static func label(_ title: String) -> String {
        // Keep page-controlled titles on one line and bound stored UI metadata.
        String(title.unicodeScalars.filter { !CharacterSet.controlCharacters.contains($0) }.prefix(512))
    }
}
