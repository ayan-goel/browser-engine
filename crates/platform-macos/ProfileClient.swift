import Foundation

// Give only the trusted shell this client. The mode is fixed for the
// window's lifetime and every operation uses the same private directory.
struct ProfileClient {
    let directory: URL
    let privateMode: Bool

    enum Failure: UInt32, Error {
        case privateMode = 1, invalid, limit, disabled, missing, stale, version
        case damaged, busy, unsafePath, io, durabilityUnknown, mainThread
    }

    struct State {
        let revision: UInt64
        let recording: Bool
        let restoring: Bool
        var history: [String] = []
        /// Thousandths of each visited page that were read, by address.
        var positions: [String: Int] = [:]
        var bookmarks: [(key: String, label: String)] = []
        var tabs: [String] = []
    }

    enum Edit {
        case history(Bool), visit(String), confirm(String), rename(String, String), remove(String)
        case restore(Bool), tabs([String]), removeVisit(String), position(String, Int), clearHistory, clearPreferences
    }

    func read(search: String? = nil) throws -> State {
        if let search { return try perform(PROFILE_SEARCH, [search], 0) }
        return try perform(PROFILE_READ, [], 0)
    }

    func edit(_ change: Edit, at revision: UInt64) throws -> State {
        // Forward the revision from the original intent. Refreshing it here
        // could resurrect records cleared while the operation was queued.
        switch change {
        case .history(let enabled):
            return try perform(enabled ? PROFILE_HISTORY_ON : PROFILE_HISTORY_OFF, [], revision)
        case .visit(let key): return try perform(PROFILE_VISIT, [key], revision)
        case .confirm(let key): return try perform(PROFILE_CONFIRM, [key], revision)
        case .rename(let key, let name): return try perform(PROFILE_RENAME, [key, name], revision)
        case .remove(let key): return try perform(PROFILE_REMOVE, [key], revision)
        case .restore(let enabled):
            return try perform(enabled ? PROFILE_RESTORE_ON : PROFILE_RESTORE_OFF, [], revision)
        case .tabs(let keys): return try perform(PROFILE_TABS, keys, revision)
        case .removeVisit(let key): return try perform(PROFILE_REMOVE_VISIT, [key], revision)
        case .position(let key, let read): return try perform(PROFILE_POSITION, [key, String(read)], revision)
        case .clearHistory: return try perform(PROFILE_CLEAR_HISTORY, [], revision)
        case .clearPreferences: return try perform(PROFILE_CLEAR_PREFERENCES, [], revision)
        }
    }

    private func perform(_ action: UInt32, _ values: [String], _ revision: UInt64) throws -> State {
        // File locking and sync are blocking. Bound recursion and byte copies
        // on this side as well as checking all inputs in Rust.
        guard !Thread.isMainThread else { throw Failure.mainThread }
        guard directory.isFileURL else { throw Failure.unsafePath }
        guard values.count <= 16, values.allSatisfy({ $0.utf8.count <= 128 }),
              directory.path.utf8.count <= 4096 else { throw Failure.limit }
        var fields: [ProfileBytes] = []
        func borrow(_ index: Int) throws -> State {
            if index < values.count {
                // Nest the bounded borrows so every earlier span remains live
                // until Rust has finished reading the complete field list.
                return try withBytes(values[index]) { span in
                    fields.append(span)
                    return try borrow(index + 1)
                }
            }
            return try withBytes(directory.path) { path in
                try fields.withUnsafeBufferPointer { args in
                    var request = ProfileRequest(
                        version: 1, mode: privateMode ? PROFILE_PRIVATE : PROFILE_NORMAL,
                        action: action, expected: revision, directory: path,
                        fields: args.baseAddress, count: args.count
                    )
                    guard let result = profile_run(&request) else { throw Failure.invalid }
                    defer { profile_release(result) }
                    return try copy(result.pointee)
                }
            }
        }
        return try borrow(0)
    }

    private func withBytes(_ value: String, _ body: (ProfileBytes) throws -> State) throws -> State {
        var text = value
        return try text.withUTF8 { raw in
            try body(ProfileBytes(data: raw.baseAddress, length: raw.count))
        }
    }

    private func copy(_ reply: ProfileReply) throws -> State {
        guard reply.version == 2 else { throw Failure.version }
        guard reply.status == 0 else { throw Failure(rawValue: reply.status) ?? .invalid }
        // Three visits, three bookmarks and at most sixteen lazy tabs.
        guard (0...22).contains(reply.count), reply.count == 0 || reply.rows != nil else {
            throw Failure.invalid
        }
        var state = State(revision: reply.revision, recording: reply.recording, restoring: reply.restoring)
        for row in UnsafeBufferPointer(start: reply.rows, count: reply.count) {
            let key = try string(row.key)
            switch row.kind {
            case 1:
                state.history.append(key)
                guard (-1...1000).contains(row.position) else { throw Failure.invalid }
                if row.position >= 0 { state.positions[key] = Int(row.position) }
            case 2: state.bookmarks.append((key, try string(row.label)))
            case 3: state.tabs.append(key)
            default: throw Failure.invalid
            }
        }
        return state
    }

    private func string(_ bytes: ProfileBytes) throws -> String {
        guard (0...128).contains(bytes.length), bytes.length == 0 || bytes.data != nil,
              let text = String(bytes: UnsafeBufferPointer(start: bytes.data, count: bytes.length),
                                encoding: .utf8) else { throw Failure.invalid }
        return text
    }
}
