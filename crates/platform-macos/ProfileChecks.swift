import Foundation

enum ProfileChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() throws {
        let manager = FileManager.default
        let root = manager.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try manager.createDirectory(at: root, withIntermediateDirectories: false,
                                    attributes: [.posixPermissions: 0o700])
        defer { try? manager.removeItem(at: root) }

        let normal = ProfileClient(directory: root, privateMode: false)
        let isolated = ProfileClient(directory: root, privateMode: true)
        let home = "fixture://reader/index.html"
        let guide = "fixture://reader/guide.html"
        let color = "fixture://reader/color.html"
        try expect(.privateMode) { try isolated.read() }
        guard try manager.contentsOfDirectory(atPath: root.path).isEmpty else {
            throw Failure("Private read created profile data")
        }
        var state = try normal.read()
        guard state.revision == 0, !state.recording, !state.restoring else {
            throw Failure("Profile did not start with capture off")
        }
        try expect(.disabled) { try normal.edit(.visit(home), at: 0) }
        state = try normal.edit(.history(true), at: 0)
        state = try normal.edit(.visit(home), at: state.revision)
        state = try normal.edit(.confirm(guide), at: state.revision)
        state = try normal.edit(.rename(guide, "Café"), at: state.revision)
        state = try normal.edit(.restore(true), at: state.revision)
        state = try normal.edit(.tabs([guide, home, guide]), at: state.revision)
        let ticket = state.revision
        let committed = root.appendingPathComponent("OfflineReader/records")
        let before = try Data(contentsOf: committed)
        try expect(.privateMode) { try isolated.edit(.visit(color), at: ticket) }
        try expect(.privateMode) { try isolated.edit(.removeVisit(home), at: ticket) }
        try expect(.privateMode) { try isolated.edit(.confirm(color), at: ticket) }
        try expect(.privateMode) { try isolated.edit(.tabs([color]), at: ticket) }
        try expect(.invalid) { try normal.edit(.visit(color + "#sensitive"), at: ticket) }
        try expect(.invalid) { try normal.edit(.confirm(color + "?q=secret"), at: ticket) }
        try expect(.invalid) { try normal.edit(.confirm(color + "\0tail"), at: ticket) }
        try expect(.limit) {
            try normal.edit(.tabs(Array(repeating: color, count: 17)), at: ticket)
        }
        let names = try normal.read(search: "CAFÉ")
        guard names.bookmarks.first?.key == guide, names.history.isEmpty, names.tabs.isEmpty,
              try normal.read(search: "INDEX").history == [home],
              try Data(contentsOf: committed) == before else {
            throw Failure("Profile search or rejection changed committed state")
        }
        let reopened = ProfileClient(directory: root, privateMode: false)
        let prior = try reopened.read()
        guard prior.tabs == [guide, home, guide], prior.history == [home],
              prior.bookmarks.first?.label == "Café", prior.recording, prior.restoring else {
            throw Failure("Profile lost records after reopen")
        }
        state = try reopened.edit(.clearHistory, at: ticket)
        try expect(.stale) { try normal.edit(.visit(home), at: ticket) }
        guard state.history.isEmpty, state.tabs.isEmpty, state.bookmarks.count == 1 else {
            throw Failure("History clearing damaged bookmarks or kept saved tabs")
        }
        state = try reopened.edit(.remove(guide), at: state.revision)
        state = try reopened.edit(.history(false), at: state.revision)
        state = try reopened.edit(.tabs(Array(repeating: guide, count: 16)), at: state.revision)
        guard !state.recording, state.tabs.count == 16 else {
            throw Failure("Disabling history changed opt-in tab capture")
        }
        state = try reopened.edit(.restore(false), at: state.revision)
        guard state.tabs.isEmpty else { throw Failure("Disabling restore retained tabs") }
        state = try reopened.edit(.restore(true), at: state.revision)
        state = try reopened.edit(.clearPreferences, at: state.revision)
        guard state.bookmarks.isEmpty, !state.recording, !state.restoring,
              try normal.read().history.isEmpty else {
            throw Failure("Cleared records returned after reopening")
        }
        print("Profile checks passed.")
    }

    private static func expect(_ reason: ProfileClient.Failure,
                               operation: () throws -> ProfileClient.State) throws {
        do {
            _ = try operation()
            throw Failure("Unexpected profile success")
        } catch let error as ProfileClient.Failure where error == reason {}
    }
}
