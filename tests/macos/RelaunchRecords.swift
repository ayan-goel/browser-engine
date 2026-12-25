import Foundation

struct RelaunchRecords {
    typealias Failure = ReaderChecks.Failure
    let root: URL
    let nonce: String
    var marker: String { "private-" + nonce }
    private var label: String { "normal-" + nonce }
    private var client: ProfileClient { ProfileClient(directory: root, privateMode: false) }
    private var folder: URL { root.appendingPathComponent("OfflineReader") }
    private var pending: URL { folder.appendingPathComponent("pending") }
    private let home = ProfileWindows.home

    func optIn() throws {
        var state = try client.read()
        guard state.revision == 0, !state.recording, !state.restoring else {
            throw Failure("Expected a fresh profile with capture off")
        }
        for edit: ProfileClient.Edit in [.history(true), .restore(true), .confirm(home), .rename(home, label)] {
            state = try client.edit(edit, at: state.revision)
        }
    }

    func contents(staged: Bool = false) throws -> Data {
        let entries = try FileManager.default.contentsOfDirectory(atPath: folder.path).sorted()
        guard entries == (staged ? ["pending", "records"] : ["records"]) else {
            throw Failure("Unexpected profile files")
        }
        return try checkedBytes(folder.appendingPathComponent("records"))
    }

    private func checkedBytes(_ file: URL) throws -> Data {
        let bytes = try Data(contentsOf: file)
        // A matching ordinary label proves this is our run's real storage
        // and the byte scan can see labels even though URLs use numeric IDs.
        guard bytes.range(of: Data(label.utf8)) != nil, bytes.range(of: Data(marker.utf8)) == nil else {
            throw Failure("Profile marker check failed")
        }
        return bytes
    }

    func checkPrivateDenial(_ before: Data) throws {
        let isolated = ProfileClient(directory: root, privateMode: true)
        let revision = try client.read().revision
        do {
            _ = try isolated.edit(.rename(home, marker), at: revision)
            throw Failure("Private rename succeeded")
        } catch ProfileClient.Failure.privateMode {}
        guard try contents() == before else { throw Failure("Private activity changed ordinary records") }
    }

    func checkSaved() throws {
        _ = try contents()
        let state = try client.read()
        guard state.recording, state.restoring, state.history == [ProfileWindows.guide],
              state.tabs == ProfileWindows.saved, state.bookmarks.map(\.key) == [home],
              state.bookmarks.first?.label == label,
              Array(state.positions.keys) == [ProfileWindows.guide] else { throw Failure("Wrong saved profile") }
    }

    func checkClear(_ ticket: UInt64) throws {
        do {
            _ = try client.edit(.tabs(ProfileWindows.saved), at: ticket)
            throw Failure("Stale save survived clearing")
        } catch ProfileClient.Failure.stale {}
        let state = try client.read()
        guard state.revision == ticket + 2, state.history.isEmpty, state.tabs.isEmpty,
              state.positions.isEmpty else {
            throw Failure("Pending save or clear was lost")
        }
    }

    func interrupt(_ saved: Data) throws {
        // Recreate an abandoned full file without injecting a crash switch
        // into the app. Replaying these valid bytes would undo the clear.
        try InvalidProfiles.seed(in: root)
        _ = try contents()
        try writeFixture(saved, to: pending)
    }

    func recover() throws {
        let before = try contents(staged: true)
        guard try checkedBytes(pending) != before else { throw Failure("Missing distinct pending snapshot") }
        let state = try client.read()
        guard try contents() == before, state.recording, state.restoring,
              state.history.isEmpty, state.tabs.isEmpty, state.positions.isEmpty,
              state.bookmarks.map(\.key) == [home], state.bookmarks.first?.label == label else { throw Failure("Profile recovery failed") }
        try InvalidProfiles.check(in: root)
        print("Invalid profiles preserved")
    }
}

private enum InvalidProfiles {
    // A future version must fail at the header. A truncated payload
    // of either readable version reaches the damage check instead. Neither permits staging cleanup.
    static let cases: [(String, Data, ProfileClient.Failure)] = [
        ("future", Data("BEPR\u{03}".utf8), .version),
        ("broken", Data("BEPR\u{02}".utf8), .damaged),
        ("older", Data("BEPR\u{01}".utf8), .damaged),
    ]
    static let partial = Data("BEP".utf8)

    static func seed(in root: URL) throws {
        for (name, data, _) in cases {
            let parent = root.appendingPathComponent(name)
            try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: false,
                                                    attributes: [.posixPermissions: 0o700])
            let client = ProfileClient(directory: parent, privateMode: false)
            _ = try client.read()
            try writeFixture(data, to: parent.appendingPathComponent("OfflineReader/records"))
            try writeFixture(partial, to: parent.appendingPathComponent("OfflineReader/pending"))
        }
    }

    static func check(in root: URL) throws {
        for (name, data, reason) in cases {
            let parent = root.appendingPathComponent(name)
            let client = ProfileClient(directory: parent, privateMode: false)
            let folder = parent.appendingPathComponent("OfflineReader")
            for edit in [false, true] {
                do {
                    _ = try edit ? client.edit(.clearHistory, at: 0) : client.read()
                    throw ReaderChecks.Failure("Accepted invalid profile")
                } catch let error as ProfileClient.Failure where error == reason {}
                guard try Data(contentsOf: folder.appendingPathComponent("records")) == data,
                      try Data(contentsOf: folder.appendingPathComponent("pending")) == partial else {
                    throw ReaderChecks.Failure("Invalid profile changed")
                }
            }
        }
    }
}

private func writeFixture(_ data: Data, to url: URL) throws {
    // Use the store's private file mode from creation. Never replace an
    // existing file, including a stage left by an unexpected writer.
    let fd = open(url.path, O_WRONLY | O_CREAT | O_EXCL, 0o600)
    guard fd >= 0 else { throw ReaderChecks.Failure("Could not create profile fixture") }
    let handle = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
    try handle.write(contentsOf: data)
    try handle.synchronize()
    try handle.close()
}
