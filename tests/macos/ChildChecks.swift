import AppKit

// Each case waits for the previous process to exit. A new request sent
// earlier could reach a retiring service, which refuses it by design.
enum ChildChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() throws {
        try FixtureFrame.checkRejections()
        let host = DispatchQueue.main.sync { ReaderWindow() }
        defer { DispatchQueue.main.sync { host.window.close() } }
        var painted = [try single(1)]
        try checkSibling(host)
        try lossBeforeDelivery(2)
        try checkSibling(host)
        painted.append(try repeatedCall(3))
        painted.append(try competingConnection(4))
        try stopWhilePainting(6)
        try checkSibling(host)
        painted.append(try single(7))
        guard Set(painted.map(\.instance)).count == painted.count,
              Set(painted.map(\.pid)).count == painted.count,
              painted.first?.frame.dropFirst(32) == painted.last?.frame.dropFirst(32) else {
            throw Failure("Child frame check failed (freshness)")
        }
        // The unsandboxed driver confirms independently that these are gone.
        print("Renderer processes:", painted.map { String($0.pid) }.joined(separator: " "))
        print("Signed child checks passed")
    }

    // No stop request here. The service must retire on its own.
    private static func single(_ id: UInt64) throws -> RenderClient.Reply {
        let client = RenderClient()
        let reply = try RenderClient.validate(client.reply(to: client.send(id)), for: id)
        try client.awaitExit()
        return reply
    }

    private static func lossBeforeDelivery(_ id: UInt64) throws {
        let client = RenderClient()
        guard try client.reply(to: client.send(id, interrupt: true)) == nil else {
            throw Failure("Child frame check failed (late frame)")
        }
        try client.awaitExit()
    }

    private static func repeatedCall(_ id: UInt64) throws -> RenderClient.Reply {
        let client = RenderClient()
        let first = try client.send(id)
        let second = try client.send(id)
        let refusal = try client.reply(to: second)
        let reply = try RenderClient.validate(client.reply(to: first), for: id)
        // Require an explicit refusal by the same process. A lost reply
        // would not show that the second request went unpainted.
        guard let refusal, refusal.frame.isEmpty, refusal.attempts.isEmpty,
              refusal.instance == reply.instance else {
            throw Failure("Child frame check failed (repeated call)")
        }
        try client.awaitExit()
        return reply
    }

    // Either connection may arrive first, but only one can own the process.
    private static func competingConnection(_ id: UInt64) throws -> RenderClient.Reply {
        let clients = [RenderClient(), RenderClient()]
        let calls = [try clients[0].send(id), try clients[1].send(id + 1)]
        let replies = [try clients[0].reply(to: calls[0]), try clients[1].reply(to: calls[1])]
        guard let owner = replies.firstIndex(where: { $0 != nil }), replies[1 - owner] == nil else {
            throw Failure("Child frame check failed (competing connection)")
        }
        let reply = try RenderClient.validate(replies[owner], for: id + UInt64(owner))
        try clients[owner].awaitExit()
        return reply
    }

    private static func stopWhilePainting(_ id: UInt64) throws {
        let client = RenderClient()
        let call = try client.send(id)
        try client.stop()
        guard try client.reply(to: call) == nil else {
            throw Failure("Child frame check failed (stopped frame)")
        }
        try client.awaitExit()
    }

    private static func checkSibling(_ host: ReaderWindow) throws {
        let (original, before, delivery) = try DispatchQueue.main.sync {
            let original = host.page
            let before = try original.snapshot()
            host.newTab()
            host.page.open("guide.html")
            return (original, before, host.page.lastDelivery)
        }
        // This harness runs off-main. Let AppKit deliver the real replacement
        // before checking its title and restoring the original tab.
        guard delivery?.wait(timeout: .now() + 5) == .success else {
            throw Failure("Child frame check failed (sibling timeout)")
        }
        try DispatchQueue.main.sync {
            let guide = try host.page.snapshot()
            host.closeTab()
            guard guide.title == "Where the line breaks", host.page === original,
                  try original.snapshot().url == before.url else {
                throw Failure("Child frame check failed (sibling navigation)")
            }
        }
    }
}
