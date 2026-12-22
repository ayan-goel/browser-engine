import Foundation

// A small independent v2 wire client for a trusted, fixed fixture. Nothing
// from a document can select the helper, operation, viewport or launch flags.
final class RenderClient {
    typealias Failure = ReaderChecks.Failure

    struct Reply {
        let frame: Data
        let instance: String
        let pid: Int32
        let peer: Int32
        let attempts: [Int32]
    }

    // Written once before the signal and read only after waiting for it.
    final class Call {
        fileprivate let done = DispatchSemaphore(value: 0)
        fileprivate var reply: Reply?
    }

    private let connection = NSXPCConnection(serviceName: "local.browser-engine.hostchecks.renderer")
    private let interrupted = DispatchSemaphore(value: 0)

    init() {
        connection.remoteObjectInterface = NSXPCInterface(with: RenderService.self)
        connection.interruptionHandler = { [interrupted] in interrupted.signal() }
        connection.resume()
    }

    deinit { connection.invalidate() }

    func send(_ id: UInt64, interrupt: Bool = false) throws -> Call {
        let call = Call()
        let proxy = connection.remoteObjectProxyWithErrorHandler { _ in call.done.signal() }
        guard let service = proxy as? RenderService else { throw Failure("Missing child interface") }
        let (root, port) = HostChecks.canary
        service.render(FixtureFrame.request(id), operation: id, root: root, port: port,
                       interrupt: interrupt) { [weak connection] frame, instance, pid, attempts in
            call.reply = Reply(frame: frame, instance: instance, pid: pid,
                               peer: connection?.processIdentifier ?? 0, attempts: attempts)
            call.done.signal()
        }
        return call
    }

    func stop() throws {
        guard let service = connection.remoteObjectProxy as? RenderService else {
            throw Failure("Missing child interface")
        }
        service.retire()
    }

    // Returns nil only after the connection reports a definite failure.
    // Launch services can throttle consecutive exits. A timeout must fail
    // even in the interrupted case because silence cannot prove retirement.
    func reply(to call: Call) throws -> Reply? {
        guard call.done.wait(timeout: .now() + 15) == .success else {
            throw Failure("Child frame check failed (no XPC reply)")
        }
        return call.reply
    }

    static func validate(_ reply: Reply?, for id: UInt64) throws -> Reply {
        guard let reply else { throw Failure("Child frame check failed (lost frame)") }
        guard FixtureFrame.accepts(reply.frame, for: id) else {
            throw Failure("Child frame check failed (header or placement)")
        }
        // The connection supplies the peer ID, so a service cannot
        // claim freshness by reporting a process it does not occupy.
        guard reply.pid > 0, reply.pid != getpid(), reply.pid == reply.peer else {
            throw Failure("Child frame check failed (process identity)")
        }
        guard AccessChecks.denied(reply.attempts) else {
            throw Failure("Child frame check failed (renderer access)")
        }
        return reply
    }

    func awaitExit() throws {
        guard interrupted.wait(timeout: .now() + 3) == .success else {
            throw Failure("Child frame check failed (missing interruption)")
        }
    }
}
