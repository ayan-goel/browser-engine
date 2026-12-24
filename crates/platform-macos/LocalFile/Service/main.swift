import Foundation

/// Owns at most one page worker and the only wait on it.
final class PageOwner: NSObject, NSXPCListenerDelegate, LocalPages {
    private let lock = NSCondition()
    private var client: NSXPCConnection?
    private var child: (document: UInt32, pid: pid_t)?
    private var last: UInt32 = 0
    private let worker = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/LocalPage")

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        guard client == nil, let rule = LocalIdentity.client(of: .main) else { return false }
        connection.setCodeSigningRequirement(rule)
        client = connection
        connection.exportedInterface = NSXPCInterface(with: LocalPages.self)
        connection.exportedObject = self
        // The browser quit or crashed. No page may outlive its window.
        connection.invalidationHandler = { [self] in
            end { _ in true }
            lock.lock()
            let limit = Date(timeIntervalSinceNow: 1)
            while child != nil, lock.wait(until: limit) {}
            _exit(0)
        }
        connection.resume()
        return true
    }

    func run(_ document: UInt32, input: FileHandle, output: FileHandle, reply: @escaping (Int32) -> Void) {
        defer { withExtendedLifetime((input, output)) {} }
        lock.lock()
        defer { lock.unlock() }
        // Run numbers only rise. A late stop for an old run then never
        // reaches a newer one.
        guard child == nil, document > last,
              PageOwner.pipe(input, O_RDONLY), PageOwner.pipe(output, O_WRONLY) else {
            return reply(LocalStatus.refused)
        }
        last = document
        guard let rule = LocalIdentity.requirement(
            identifier: Bundle.main.object(forInfoDictionaryKey: "WorkerIdentifier") as? String,
            hash: Bundle.main.object(forInfoDictionaryKey: "WorkerCDHash") as? String),
              LocalIdentity.matches(worker, rule) else { return reply(LocalStatus.untrusted) }
        var pid: pid_t = 0
        guard local_spawn(worker.path, document, input.fileDescriptor, output.fileDescriptor, &pid) == 0,
              pid > 0 else { return reply(LocalStatus.refused) }
        child = (document, pid)
        Thread.detachNewThread { [self] in
            // INVARIANT: wait without reaping, then reap under the lock. A
            // stop can signal only a PID that this process still owns.
            let waited = local_await(pid)
            lock.lock()
            if waited != 0 { kill(pid, SIGKILL) }
            let status = local_reap(pid)
            child = nil
            lock.broadcast()
            lock.unlock()
            reply(status)
        }
    }

    func stop(_ document: UInt32) { end { $0 == document } }

    private func end(_ chosen: (UInt32) -> Bool) {
        lock.lock()
        if let child, chosen(child.document) { kill(child.pid, SIGKILL) }
        lock.unlock()
    }

    private static func pipe(_ file: FileHandle, _ direction: Int32) -> Bool {
        var info = stat()
        let flags = fcntl(file.fileDescriptor, F_GETFL)
        return file.fileDescriptor >= 3 && flags >= 0 && flags & O_ACCMODE == direction &&
            fstat(file.fileDescriptor, &info) == 0 && info.st_mode & S_IFMT == S_IFIFO
    }
}

let owner = PageOwner()
let listener = NSXPCListener.service()
listener.delegate = owner
listener.resume()
