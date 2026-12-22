import WebKit

@MainActor
enum NetworkChecks {
    static func run() throws {
        // Explicit smoke target only. A fresh ephemeral store keeps the live
        // request independent of normal profiles and offline regression tests.
        let window = BrowserWindow(store: .nonPersistent(), isPrivate: true)
        defer { window.window.close() }
        window.newTab()
        window.window.makeKeyAndOrderFront(nil)
        guard let tab = window.current else { throw CheckFailure("No live tab.") }
        window.window.contentView?.layoutSubtreeIfNeeded()
        tab.submit("example.com", provider: nil)
        try WebsiteChecks.wait({ !tab.loading }, "Public HTTPS smoke load timed out.")
        guard tab.url?.scheme == "https", tab.url?.host == "example.com",
              tab.title == "Example Domain", tab.error == nil else {
            throw CheckFailure(tab.error ?? "Unexpected live destination or title.")
        }
        window.window.contentView?.layoutSubtreeIfNeeded()
        guard !tab.webView.bounds.isEmpty, tab.webView.window === window.window else {
            throw CheckFailure("WebKit page has no visible frame.")
        }
        // The HTML title is metadata. Verify visible body text separately
        // without assuming the site's heading structure matches its title.
        var hasText: Bool?
        tab.webView.evaluateJavaScript("document.body.innerText.includes('documentation')") { value, _ in
            hasText = value as? Bool ?? false
        }
        try WebsiteChecks.wait({ hasText != nil }, "Missing document callback.")
        guard hasText == true else { throw CheckFailure("No expected visible body text.") }
        print("HTTPS commit, title and document body passed.")
        var matched: Bool?
        tab.webView.find("documentation") { matched = $0.matchFound }
        try WebsiteChecks.wait({ matched != nil }, "Missing live find callback.")
        guard matched == true else { throw CheckFailure("Live page find returned no match.") }
        print("Public HTTPS address, commit, title and page find passed.")
    }
}
