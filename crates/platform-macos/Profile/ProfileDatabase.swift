import Foundation
import SQLite3

enum ProfileError: Error {
    case database(Int32)
    case incompatibleProfile
    case invalidData
    case unsupportedURL
}

final class ProfileDatabase {
    private let handle: OpaquePointer

    init(directory: URL) throws {
        try FileManager.default.createDirectory(
            at: directory, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
        // macOS exposes temporary directories through /var. Resolve only the
        // parent so NOFOLLOW can still reject a substituted database symlink.
        guard let parent = realpath(directory.path, nil) else { throw ProfileError.invalidData }
        defer { free(parent) }
        let path = String(cString: parent) + "/profile.sqlite"
        var connection: OpaquePointer?
        let result = sqlite3_open_v2(
            path, &connection, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_NOFOLLOW, nil)
        guard result == SQLITE_OK, let connection else {
            sqlite3_close(connection)
            throw ProfileError.database(result)
        }
        handle = connection
        try execute("PRAGMA trusted_schema = OFF")
        try execute("PRAGMA secure_delete = ON")
        try transaction {
            // INVARIANT: never initialize over unknown data. Reject a future schema,
            // corruption or a nonempty unversioned database before changing any row.
            guard try scalar("PRAGMA quick_check") == "ok" else {
                throw ProfileError.invalidData
            }
            switch try scalar("PRAGMA user_version") {
            case "0":
                guard try scalar("SELECT COUNT(*) FROM sqlite_schema") == "0" else {
                    throw ProfileError.incompatibleProfile
                }
                try createSchema()
            case "1":
                try execute("SELECT id, bookmark, url, title, saved, engine FROM items LIMIT 0")
                try execute("SELECT key, value FROM preferences LIMIT 0")
                try execute("SELECT id, payload FROM sessions LIMIT 0")
            default:
                throw ProfileError.incompatibleProfile
            }
        }
    }

    deinit { sqlite3_close(handle) }

    private func createSchema() throws {
        try execute("""
            CREATE TABLE items (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              bookmark INTEGER NOT NULL CHECK (bookmark IN (0,1)),
              url TEXT NOT NULL, title TEXT NOT NULL,
              saved REAL NOT NULL, engine TEXT NOT NULL DEFAULT 'WebKit'
            ) STRICT
            """)
        try execute("CREATE UNIQUE INDEX bookmarks ON items(url) WHERE bookmark=1")
        try execute("CREATE TABLE preferences (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT")
        try execute("CREATE TABLE sessions (id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL) STRICT")
        try execute("PRAGMA user_version = 1")
    }

    func transaction(_ body: () throws -> Void) throws {
        // Keep schema updates and snapshot replacement atomic across process loss.
        try execute("BEGIN IMMEDIATE")
        do {
            try body()
            try execute("COMMIT")
        } catch {
            try? execute("ROLLBACK")
            throw error
        }
    }

    func execute(_ sql: String, _ bindings: [String] = []) throws {
        _ = try rows(sql, bindings)
    }

    func scalar(_ sql: String, _ bindings: [String] = []) throws -> String? {
        try rows(sql, bindings).first?.first
    }

    func rows(_ sql: String, _ bindings: [String] = []) throws -> [[String]] {
        // Only static SQL enters this method. Bind every site-controlled string,
        // and surface SQLite status codes without leaking page data or paths.
        var statement: OpaquePointer?
        let result = sqlite3_prepare_v2(handle, sql, -1, &statement, nil)
        guard result == SQLITE_OK, let statement else { throw ProfileError.database(result) }
        defer { sqlite3_finalize(statement) }
        guard sqlite3_bind_parameter_count(statement) == bindings.count else {
            throw ProfileError.invalidData
        }
        for (index, value) in bindings.enumerated() {
            guard !value.utf8.contains(0) else { throw ProfileError.invalidData }
            // SAFETY: SQLite's SQLITE_TRANSIENT sentinel requests a private copy
            // before Swift releases the temporary C string. It is never called.
            let copy = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
            let code = sqlite3_bind_text(statement, Int32(index + 1), value, -1, copy)
            guard code == SQLITE_OK else { throw ProfileError.database(code) }
        }
        var output: [[String]] = []
        while true {
            let code = sqlite3_step(statement)
            if code == SQLITE_DONE { return output }
            guard code == SQLITE_ROW else { throw ProfileError.database(code) }
            var row: [String] = []
            for index in 0..<sqlite3_column_count(statement) {
                guard let bytes = sqlite3_column_text(statement, index) else {
                    throw ProfileError.invalidData
                }
                let count = Int(sqlite3_column_bytes(statement, index))
                guard let text = String(bytes: UnsafeBufferPointer(start: bytes, count: count), encoding: .utf8),
                      !text.utf8.contains(0) else { throw ProfileError.invalidData }
                row.append(text)
            }
            output.append(row)
        }
    }
}
