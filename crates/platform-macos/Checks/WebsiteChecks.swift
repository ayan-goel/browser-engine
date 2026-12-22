import WebKit

@MainActor
enum WebsiteChecks {
    static func wait(_ condition: () -> Bool, _ message: String) throws {
        // A stalled content process must fail the check without hanging the test app.
        let deadline = Date().addingTimeInterval(15)
        while !condition() {
            guard Date() < deadline else { throw CheckFailure(message) }
            RunLoop.current.run(until: Date().addingTimeInterval(0.01))
        }
    }

    static func run() throws {
        let first = WKWebsiteDataStore.nonPersistent()
        let second = WKWebsiteDataStore.nonPersistent()
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = first
        let view = WKWebView(frame: NSRect(x: 0, y: 0, width: 800, height: 500), configuration: configuration)
        let address = URL(string: "https://example.invalid/reading")!
        let html = """
            <meta http-equiv="Content-Security-Policy" content="default-src 'none'">
            <title>Field notes</title><p>Offline WebKit check</p>
            """
        view.loadSimulatedRequest(URLRequest(url: address), responseHTML: html)
        try wait({ view.url == address && view.title == "Field notes" && !view.isLoading },
                 "Synthetic HTTPS page did not commit.")

        // A positive control in one store makes an empty second store meaningful.
        var cookieCount: Int?
        guard let marker = HTTPCookie(properties: [
            .domain: "example.invalid", .path: "/", .name: "fixture", .value: "marker"
        ]) else { throw CheckFailure("Invalid cookie fixture.") }
        first.httpCookieStore.setCookie(marker) {
            first.httpCookieStore.getAllCookies { cookieCount = $0.count }
        }
        try wait({ cookieCount != nil }, "No cookie callback.")
        guard cookieCount == 1 else { throw CheckFailure("Control cookie missing.") }
        cookieCount = nil
        second.httpCookieStore.getAllCookies { cookieCount = $0.count }
        try wait({ cookieCount != nil }, "No private store callback.")
        guard cookieCount == 0 else { throw CheckFailure("Cookie crossed isolated stores.") }
        print("WebKit committed synthetic HTTPS content. Isolated cookie stores verified.")
    }
}
