import AppKit

/// Let the real child finish, then withhold only the confirmation. No
/// service, timing or process failure has to be simulated in the broker.
@MainActor
final class ReleaseChecks: LiveCase {
    init() { super.init() }

    func run() async throws {
        try await load("/")
        let before = try frame
        let opens = hub.opened
        try require(hub.receiptCount == 1 && hub.refusedRasters == 0, "initial page receipt")
        hub.withholdNextRelease = true
        submit(Self.site + "/foreign")
        try await until("unconfirmed release") { try frame.pending == nil }
        try await Self.settled()
        try require(hub.withheldReleases == 1 && hub.unclean == 1, "missing release control")
        try require(hub.opened == opens + [Self.site + "/foreign"], "unexpected request count")
        try require(try frame.url == before.url && frame.title == before.title,
                    "unconfirmed release replaced the page")
        try require(hub.refusedRasters == 1 && hub.receiptCount == 1, "wrong raster or receipt count")
        let stopped = "A browser service stopped. Reopen the browser to load pages."
        try require(try frame.error == stopped && issue != nil, "lost release not reported")
        try require(try frame.canBack == before.canBack && frame.canForward == before.canForward,
                    "history changed on failed release")
        submit(Self.site + "/")
        try await until("retired broker") { try frame.pending == nil }
        try require(try frame.error == stopped && frame.url == before.url, "retired broker admitted a page")
        try await Self.settled()
        host.stopPage()
        try await Self.settled()
        try require(try frame.url == before.url && frame.error == nil, "failed to retain earlier page")
        host.window.close()
        try await Self.settled()
        try require(hub.receiptCount == 0, "closed page kept a release result")
        print("Unconfirmed release kept the previous page and retired the broker")
    }
}
