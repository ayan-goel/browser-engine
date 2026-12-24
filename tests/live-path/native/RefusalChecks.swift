import AppKit

/// Each bad answer keeps the old page and causes exactly one request.
@MainActor
final class RefusalChecks: LiveCase {
    init() { super.init() }

    private static let refused = "The site's answer was refused."
    private static let certificate = "Certificate verification failed."

    func run() async throws {
        try await load("/")
        let cases: [(path: String, message: String, retry: Bool)] = [
            // Redirects to another site, to plain HTTP and past the limit.
            ("/away", Self.refused, false), ("/plain", Self.refused, false), ("/loop", Self.refused, false),
            // A private address in the answer, and another peer than checked.
            ("/private", Self.refused, false), ("/peer", Self.refused, false),
            ("/certificate", Self.certificate, false), ("/expired", Self.certificate, false),
            ("/large", "The page is too large.", false),
            ("/refresh", Self.refused, false), ("/unknown", Self.refused, false), ("/partial", Self.refused, false),
            ("/status", "HTTP error 503.", true),
            ("/trickle", "The site took too long to answer.", true)
        ]
        let page = try pixels()
        for item in cases {
            let opens = hub.opened, parts = hub.fetched, start = Date()
            submit(Self.site + item.path)
            try require(try frame.pending == Self.site + item.path && frame.url == Self.site + "/", "pending " + item.path)
            try await until(item.path) { try frame.pending == nil }
            let shown = try frame
            try require(shown.error == item.message, "\(item.path) said \(shown.error ?? "nothing")")
            try require(shown.url == Self.site + "/" && shown.title == Self.title, "\(item.path) changed the page")
            try require(host.location.stringValue == Self.site + "/", "\(item.path) changed the address")
            try require(issue == item.message, "\(item.path) hidden message")
            try require(destination == Self.site + item.path, "\(item.path) destination")
            try require((host.retryButton != nil) == item.retry, "\(item.path) retry")
            if item.path == "/trickle" {
                let took = Date().timeIntervalSince(start)
                try require((9..<14).contains(took), "header limit took \(took) s")
            }
            try await Self.settled()
            // Time for a repeat that must not come.
            try await Task.sleep(nanoseconds: 150_000_000)
            try require(hub.opened == opens + [Self.site + item.path] && hub.fetched == parts, "\(item.path) asked twice")
            if item.path == "/status" { try await retry(item.path) }
        }
        try capture("live-refused")
        host.window.appearance = nil
        host.stopPage()
        try require(issue == nil, "stop kept the error")
        host.window.contentView?.layoutSubtreeIfNeeded()
        // The notice row changed the page's height, so it is drawn again.
        try await until("the kept page's own pixels") { try pixels() == page }
        // The services survived all of that.
        try await load("/moved")
        try require(hub.unclean == 0, "a child ended badly")
        host.window.close()
        try await Self.settled()
        print("Refused \(cases.count) bad answers with one request each")
    }

    private func retry(_ path: String) async throws {
        let opens = hub.opened.count
        guard let button = host.retryButton else { throw LiveFault("no retry") }
        button.performClick(nil)
        try require(try frame.pending == Self.site + path && frame.error == nil, "retry did not start")
        // A second click on the spent offer does nothing.
        button.performClick(nil)
        try await until("retry") { try frame.pending == nil }
        try require(try frame.error == "HTTP error 503.", "retry result")
        try await Self.settled()
        try require(hub.opened.count == opens + 1, "one retry sent more than one request")
    }

    /// The ledger must notice one request too many, or nothing above counts.
    func control() async throws {
        try await load("/")
        submit(Self.site + "/extra")
        try await until("control") { try frame.pending == nil }
        let stopped = "A browser service stopped. Reopen the browser to load pages."
        try require(try frame.error == stopped && frame.url == Self.site + "/", "control not noticed")
        submit(Self.site + "/")
        try await until("closed service") { try frame.pending == nil }
        try require(try frame.error == stopped, "a service came back")
        try await Self.settled()
        host.window.close()
        print("One unplanned request stopped every later load")
    }

    /// The real child, in this sandbox, without a network permission. The
    /// name is reserved and belongs to nobody.
    func withoutPermission() async throws {
        let address = "https://browser-engine-check.invalid/"
        for attempt in 1...2 {
            if attempt == 1 { submit(address) } else { host.retryButton?.performClick(nil) }
            try await until("refused lookup", seconds: 20) { try frame.pending == nil }
            try require(try frame.error == "The site's address could not be found.", "said \(try frame.error ?? "nothing")")
            try require(try frame.url == "fixture://reader/index.html", "something committed")
            try await Self.settled()
            try require(hub.opened == Array(repeating: address, count: attempt) && hub.fetched.isEmpty, "requests")
        }
        // A clean end needs the child's own status and usage (ADR 236).
        try require(hub.unclean == 0, "the child was not accounted for")
        host.window.close()
        print("The real network child could not look up a name")
    }
}
