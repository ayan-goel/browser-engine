import Foundation

@MainActor
final class LibraryStore: NSObject {
    typealias State = ProfileClient.State
    typealias Edit = ProfileClient.Edit
    typealias Failure = ProfileClient.Failure
    static let clearingHistory = Notification.Name("LibraryStoreClearingHistory")
    static let changed = Notification.Name("LibraryStoreChanged")

    private let worker = DispatchQueue(label: "local.browser-engine.library", qos: .userInitiated)
    private let directory: () throws -> URL
    private let uncertainSyncAt: UInt64?
    private(set) var state: State?
    private(set) var failure: Failure?
    private(set) var busy = false
    private var visits: [String] = []
    /// The latest place for each page left while a write is in flight. The
    /// three bundled keys bound it.
    private var places: [String: Int] = [:]
    /// A visit on its way to disk. A quick reader can leave that page before
    /// the write returns, and its place still belongs to the visit.
    private var savingVisit: String?
    private(set) var clearing = false
    private(set) var removingVisit: String?
    private var idle: [() -> Void] = []

    init(uncertainSyncAt revision: UInt64? = nil, directory: @escaping () throws -> URL) {
        self.directory = directory
        uncertainSyncAt = selfTest ? revision : nil
        super.init()
        reload()
    }

    // Only ordinary application launch chooses this directory. Self-tests
    // inject an owner-only temporary root, even when opening more windows.
    nonisolated static func applicationDirectory() throws -> URL {
        let manager = FileManager.default
        let base = try manager.url(for: .applicationSupportDirectory, in: .userDomainMask,
                                   appropriateFor: nil, create: true)
        return try profileDirectory(in: base)
    }

    nonisolated static func profileDirectory(in base: URL) throws -> URL {
        let root = base.appendingPathComponent("local.browser-engine.rust", isDirectory: true)
        do {
            try FileManager.default.createDirectory(
                at: root, withIntermediateDirectories: false, attributes: [.posixPermissions: 0o700]
            )
        } catch CocoaError.fileWriteFileExists {
            // Rust verifies the existing directory's owner, mode and type.
        }
        return root
    }

    func whenIdle(_ action: @escaping () -> Void) {
        if busy { idle.append(action) } else { action() }
    }

    func reload() {
        guard !busy else { return }
        // No edit may inherit a new revision while a reload is in flight.
        state = nil
        failure = nil
        start(nil)
    }

    func search(_ query: String, completion: @escaping (Result<State, Failure>) -> Void) {
        run({ try $0.read(search: query) }, completion: completion)
    }

    func visit(_ address: String) {
        guard state?.recording == true, !clearing, removingVisit != address, failure == nil,
              Self.canOffer(address) else { return }
        // Only the last occurrence of each of the three keys affects recency.
        // Retain no unbounded queue while disk sync is in flight.
        if busy {
            visits.removeAll { $0 == address }
            if visits.count < 3 { visits.append(address) }
        } else {
            start(.visit(address))
        }
    }

    /// Keep how far a visited page was read, in thousandths. Without consent,
    /// or without a visit to belong to, the number is dropped here.
    func leave(_ address: String, at read: Int) {
        let key = String(address.prefix { $0 != "#" && $0 != "?" })
        guard let state, state.recording, !clearing, removingVisit != key, failure == nil, Self.canOffer(key),
              (0...1000).contains(read), state.history.contains(key) || visits.contains(key) || savingVisit == key else { return }
        if busy { places[key] = read } else if state.positions[key] != read { start(.position(key, read)) }
    }

    /// The next place that is still wanted once the visits before it are saved.
    private func nextPlace(_ state: State) -> Edit? {
        while let (key, read) = places.popFirst() {
            if state.recording, state.history.contains(key), state.positions[key] != read { return .position(key, read) }
        }
        return nil
    }

    static func canOffer(_ address: String) -> Bool {
        // The offline reader can commit only bundled pages. Exclude decorations
        // before review or queueing. Rust still validates exact membership.
        #if LIVE_PATH
        // The records hold bundled pages only. Offering another address would
        // fail the write, and no live address may be stored in any case.
        guard address.hasPrefix("fixture://reader/") else { return false }
        #endif
        return !address.contains("#") && !address.contains("?") && address.utf8.count <= 128
    }

    func apply(_ edit: Edit, at revision: UInt64) -> Bool {
        guard failure == nil, state?.revision == revision, !clearing else { return false }
        if case .clearHistory = edit {
            // Supersede queued visits. If a write has already left the main
            // actor, clear its acknowledged successor before accepting more.
            visits.removeAll()
            places.removeAll()
            clearing = true
            // A closed tab is an independent copy of browsing history.
            // Revoke on acceptance, even if disk acknowledgement is lost.
            NotificationCenter.default.post(name: Self.clearingHistory, object: self)
            if busy { return true }
        } else if busy {
            return false
        } else if case .removeVisit(let key) = edit {
            // Never advance a row confirmation to a newer revision. Unlike
            // Clear History, this edit requires an idle, still-visible visit.
            guard state?.history.contains(key) == true else { return false }
            removingVisit = key
            places[key] = nil
        }
        start(edit)
        return true
    }

    private func start(_ edit: Edit?) {
        busy = true
        if case .visit(let key) = edit { savingVisit = key } else { savingVisit = nil }
        let revision = state?.revision
        run({ [uncertainSyncAt] client in
            guard let edit, let revision else { return try client.read() }
            let committed = try client.edit(edit, at: revision)
            // Only a self-test can withhold one successful edit acknowledgment.
            // The real rename and sync completed. Preserve every actual error.
            if revision == uncertainSyncAt { throw Failure.durabilityUnknown }
            return committed
        }) { [self] result in
            if removingVisit != nil {
                // A failed directory sync follows rename. Retire matches
                // even then, but release the temporary block on stale edits.
                switch result {
                case .success, .failure(.durabilityUnknown):
                    NotificationCenter.default.post(name: Self.clearingHistory, object: self)
                case .failure: break
                }
                removingVisit = nil
            }
            switch result {
            case .success(let snapshot):
                state = snapshot
                if case .clearHistory = edit { clearing = false }
                if clearing { start(.clearHistory); return }
                if !snapshot.recording { visits.removeAll() }
                if !visits.isEmpty { start(.visit(visits.removeFirst())); return }
                if let place = nextPlace(snapshot) { start(place); return }
            case .failure(let error):
                // Never refresh a ticket and replay an intent after a competing
                // edit or uncertain sync. Require a deliberate reload instead.
                visits.removeAll()
                places.removeAll()
                clearing = false
                failure = error
                state = nil
            }
            busy = false
            savingVisit = nil
            let callbacks = idle
            idle.removeAll()
            NotificationCenter.default.post(name: Self.changed, object: self)
            callbacks.forEach { $0() }
        }
    }

    private func run(_ operation: @escaping (ProfileClient) throws -> State,
                     completion: @escaping (Result<State, Failure>) -> Void) {
        worker.async { [directory] in
            let result: Result<State, Failure>
            do {
                let client = ProfileClient(directory: try directory(), privateMode: false)
                result = .success(try operation(client))
            } catch {
                result = .failure(error as? Failure ?? .io)
            }
            DispatchQueue.main.async { completion(result) }
        }
    }
}
