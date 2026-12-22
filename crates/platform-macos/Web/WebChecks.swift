import AppKit
import WebKit

@MainActor
enum WebChecks {
    struct Failure: Error, CustomStringConvertible {
        let description: String
        init(_ reason: String) { description = reason }
    }

    static func policy() throws {
        let provider = URL(string: "https://search.invalid/find?lang=en&q=old")!
        let inputs = [
            ("  example.org/path  ", "https://example.org/path"),
            ("localhost:8080/", "https://localhost:8080/"),
            ("[::1]:8080/", "https://[::1]:8080/"),
            ("http://example.org", "http://example.org"),
            ("https://example.org/@name", "https://example.org/@name"),
            ("C++ and Rust", "https://search.invalid/find?lang=en&q=C%2B%2B%20and%20Rust"),
        ]
        for (text, expected) in inputs {
            guard let value = try? WebPolicy.address(text, provider: provider) else {
                throw Failure("Rejected valid input: \(text)")
            }
            guard value.absoluteString == expected else { throw Failure("Unexpected address for \(text)") }
        }
        for text in ["", "http:foo", "https://", "https://a b", "https://host:99999",
                     "https://user:pwd@host", "me@host.invalid", "https://bad..host",
                     "file:///private", "javascript:alert(1)", "data:text/html,hi",
                     "not.web://example", "https://host:", "bad.invalid:xyz", "https://host/%zz", "//other.invalid"] {
            if (try? WebPolicy.address(text, provider: provider)) != nil {
                throw Failure("Unsafe input accepted or leaked to search: \(text)")
            }
        }
        for provider in [nil, URL(string: "http://insecure.invalid"), URL(string: "file:///tmp/")] {
            if (try? WebPolicy.address("a query", provider: provider)) != nil {
                throw Failure("Search without a configured HTTPS provider")
            }
        }
    }

    static func run() throws {
        try policy()
        try WebWorkflowChecks.run()
        try WebDecisionChecks.run()
        let tab = WebTab(store: .nonPersistent())
        tab.isActive = true
        defer { tab.dispose() }
        if #available(macOS 27, *) {
            let location = #selector(WKUIDelegate.webView(_:requestGeolocationPermissionFor:initiatedByFrame:decisionHandler:))
            guard tab.responds(to: location) else { throw Failure("No geolocation permission policy") }
        }
        tab.submit("file:///tmp/never", provider: nil)
        guard tab.error != nil, tab.pending == nil, tab.url == nil else {
            throw Failure("Unsupported address started a load")
        }
        var confirm: ((Bool) -> Void)?
        tab.onHTTP = { _, completion in confirm = completion }
        tab.submit("http://first.invalid/", provider: nil)
        guard confirm != nil, tab.pending == nil else { throw Failure("Missing HTTP prompt") }
        tab.stop()
        confirm?(true)
        guard !tab.loading else { throw Failure("An obsolete request survived Stop") }

        // Synthetic HTTPS navigation exercises real delegate callbacks. The page
        // cannot pull in subresources or depend on an external network service.
        let first = URL(string: "https://first.invalid/")!
        let second = URL(string: "https://second.invalid/")!
        let html = #"<meta http-equiv='Content-Security-Policy' content="default-src 'none'"><title>Fixture</title>Read"#
        var visits: [String] = []
        tab.onCommit = { _, title in visits.append(title) }
        let stale = tab.webView.loadSimulatedRequest(URLRequest(url: first), responseHTML: html)
        try wait("first HTTPS visit") { tab.url == first && !tab.loading && visits.count == 1 }
        tab.webView.loadSimulatedRequest(URLRequest(url: second), responseHTML: html)
        try wait("second HTTPS visit") { tab.url == second && !tab.loading && visits.count == 2 }
        guard tab.title == "Fixture", tab.canBack else {
            throw Failure("Unexpected title \(tab.title), back \(tab.canBack), visits \(visits)")
        }
        guard visits == ["Fixture", "Fixture"] else {
            throw Failure("WebKit did not persist completed page titles: \(visits)")
        }
        tab.webView(tab.webView, didFail: stale, withError: URLError(.timedOut))
        guard tab.url == second, tab.error == nil else { throw Failure("Late failure replaced active tab") }
        tab.webViewWebContentProcessDidTerminate(tab.webView)
        guard tab.error != nil, !tab.loading else { throw Failure("Missing manual recovery") }
        tab.dispose()
        tab.load(first)
        guard tab.webView.navigationDelegate == nil, !tab.loading else { throw Failure("Closed tab revived") }
        print("WebKit policy and navigation checks passed")
    }

    static func wait(_ phase: String = "navigation", _ ready: () -> Bool) throws {
        // Keep pumping the UI loop. A host with unavailable WebKit processes
        // must fail the check rather than hang the test bundle.
        let deadline = ProcessInfo.processInfo.systemUptime + 10
        while !ready() {
            guard ProcessInfo.processInfo.systemUptime < deadline else {
                throw Failure("WebKit fixture timed out during \(phase)")
            }
            RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.01))
        }
    }
}
