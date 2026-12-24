import Foundation

/// The host's only route to a worker. One run exists at a time.
@MainActor
final class LocalService {
    private var connection: NSXPCConnection?
    private var active: (document: UInt32, ended: (Int32) -> Void)?
    private var waiters: [CheckedContinuation<Void, Never>] = []
    private static var last: UInt32 = 0

    static var url: URL { Bundle.main.bundleURL.appendingPathComponent("Contents/XPCServices/LocalPages.xpc") }

    private static var requirement: String? {
        let info = Bundle.main
        return LocalIdentity.requirement(
            identifier: info.object(forInfoDictionaryKey: "PagesIdentifier") as? String,
            hash: info.object(forInfoDictionaryKey: "PagesCDHash") as? String)
    }

    /// Without the exact signed service the feature is off. The worker still
    /// proves its own sandbox on every run.
    static let isPresent: Bool = requirement.map { LocalIdentity.matches(url, $0) } ?? false

    var isRunning: Bool { active != nil }

    private func connect() -> NSXPCConnection? {
        if let connection { return connection }
        guard LocalService.isPresent, let rule = LocalService.requirement,
              let name = Bundle.main.object(forInfoDictionaryKey: "PagesIdentifier") as? String else { return nil }
        let made = NSXPCConnection(serviceName: name)
        made.setCodeSigningRequirement(rule)
        made.remoteObjectInterface = NSXPCInterface(with: LocalPages.self)
        let identity = ObjectIdentifier(made)
        let lost: @Sendable () -> Void = { [weak self] in
            Task { @MainActor in self?.lose(identity) }
        }
        made.interruptionHandler = lost
        made.invalidationHandler = lost
        made.resume()
        connection = made
        return made
    }

    private func lose(_ gone: ObjectIdentifier) {
        guard let connection, ObjectIdentifier(connection) == gone else { return }
        self.connection = nil
        connection.invalidate()
        // A lost service has already killed its worker or will on exit.
        if let active { finish(active.document, LocalStatus.refused) }
    }

    /// End any earlier run and wait for its reap before starting another.
    func start(ended: @escaping (Int32) -> Void) async -> WorkerPipe? {
        while let active {
            stop(active.document)
            await withCheckedContinuation { waiters.append($0) }
        }
        // INVARIANT: run numbers never repeat, so no late reply can match.
        guard LocalService.last < .max, let connection = connect() else { return nil }
        LocalService.last += 1
        let document = LocalService.last
        guard let pipe = WorkerPipe(document: document) else { return nil }
        active = (document, ended)
        let proxy = connection.remoteObjectProxyWithErrorHandler { [weak self] _ in
            Task { @MainActor in self?.finish(document, LocalStatus.refused) }
        } as? LocalPages
        guard let proxy else {
            finish(document, LocalStatus.refused)
            return nil
        }
        proxy.run(document, input: pipe.workerInput, output: pipe.workerOutput) { [weak self] status in
            Task { @MainActor in self?.finish(document, status) }
        }
        return pipe
    }

    func stop(_ document: UInt32) {
        guard active?.document == document else { return }
        (connection?.remoteObjectProxy as? LocalPages)?.stop(document)
    }

    private func finish(_ document: UInt32, _ status: Int32) {
        guard let run = active, run.document == document else { return }
        active = nil
        run.ended(status)
        let ready = waiters
        waiters = []
        for waiter in ready { waiter.resume() }
    }
}
