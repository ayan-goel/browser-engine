import AppKit
import WebKit

@MainActor
final class WebTab: NSObject {
    let webView: WKWebView
    var onChange: (() -> Void)?
    var onCommit: ((URL, String) -> Void)?
    var onNewTab: ((URL) -> Void)?
    var onHTTP: ((URL, @escaping (Bool) -> Void) -> Void)?
    var onExternal: ((URL) -> Void)?
    var onDownload: ((WKDownload) -> Void)?

    var isActive = false
    var title = "New Tab"
    var url: URL?
    var pending: URL?
    var error: String?
    var canBack: Bool { webView.canGoBack }
    var canForward: Bool { webView.canGoForward }
    var loading: Bool { current != nil }
    var safeToRestore: Bool {
        guard let url, committedRead, url.scheme == "https" else { return false }
        return url.query == nil && url.fragment == nil
    }

    private(set) var closed = false
    private(set) var generation: UInt64 = 0
    private(set) var current: WKNavigation?
    private let retired = NSHashTable<WKNavigation>.weakObjects()
    private var observations: [NSKeyValueObservation] = []
    var approvedHTTP: URL?
    var requestedRead = false
    var committedRead = false
    var recordVisit = false
    var pendingVisit: URL?
    var mayDownload = false

    init(store: WKWebsiteDataStore) {
        let config = WKWebViewConfiguration()
        config.websiteDataStore = store
        config.preferences.javaScriptCanOpenWindowsAutomatically = false
        webView = WKWebView(frame: .zero, configuration: config)
        super.init()
        webView.navigationDelegate = self
        webView.uiDelegate = self
        observations = [
            webView.observe(\.url) { [weak self] _, _ in
                Task { @MainActor in self?.syncDocument() }
            },
            webView.observe(\.title) { [weak self] _, _ in
                Task { @MainActor in self?.syncDocument() }
            },
        ]
    }

    private func syncDocument() {
        // WebKit can change a fragment or push state without a new load. KVO
        // also reports provisional URLs, which cannot replace a committed origin.
        guard !closed, !loading, !webView.isLoading, let prior = url,
              let next = webView.url, WebPolicy.permits(next),
              prior.scheme == next.scheme, prior.host == next.host, prior.port == next.port
        else { return }
        url = next
        title = displayTitle(next)
        if webView.title?.isEmpty == false { persistVisit() }
        onChange?()
    }

    func displayTitle(_ address: URL) -> String {
        let text = (webView.title ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        return text.isEmpty ? (address.host ?? "Page") : String(text.prefix(160))
    }

    func submit(_ text: String, provider: URL?) {
        guard !closed else { return }
        do { load(try WebPolicy.address(text, provider: provider)) }
        catch {
            stop()
            self.error = error.localizedDescription
            onChange?()
        }
    }

    func load(_ destination: URL) {
        guard !closed else { return }
        stop()
        guard WebPolicy.permits(destination) else {
            error = WebPolicy.Failure.invalid.localizedDescription
            onChange?()
            return
        }
        if destination.scheme?.lowercased() == "http" {
            guard isActive, let onHTTP else {
                error = "Insecure address blocked. Try HTTPS."
                onChange?()
                return
            }
            let intent = generation
            onHTTP(destination) { [weak self] accepted in
                guard let self, accepted, !self.closed, self.isActive, self.generation == intent else { return }
                self.approvedHTTP = destination
                self.start(self.webView.load(URLRequest(url: destination)), destination)
            }
        } else {
            start(webView.load(URLRequest(url: destination)), destination)
        }
    }

    func stop() {
        guard !closed else { return }
        invalidate()
        webView.stopLoading()
        onChange?()
    }

    func reload() {
        guard !closed, let url else { return }
        guard committedRead else {
            error = "Reload blocked to avoid resubmitting a form."
            onChange?()
            return
        }
        if url.scheme == "http" { load(url); return }
        start(webView.reload(), url)
    }

    func back() {
        guard !closed, let item = webView.backForwardList.backItem else { return }
        start(webView.goBack(), item.url)
    }

    func forward() {
        guard !closed, let item = webView.backForwardList.forwardItem else { return }
        start(webView.goForward(), item.url)
    }

    func start(_ navigation: WKNavigation?, _ destination: URL?) {
        guard !closed, let navigation, !retired.contains(navigation) else { return }
        if navigation !== current {
            pendingVisit = nil
            if let current { retired.add(current) }
            generation += 1
            current = navigation
        }
        pending = destination
        error = nil
        onChange?()
    }

    func invalidate() {
        // Retire the token before stopping WebKit. A delayed cancellation must
        // never replace the next commit, even if both URLs are identical.
        if let current { retired.add(current) }
        generation += 1
        current = nil
        pending = nil
        approvedHTTP = nil
        mayDownload = false
        requestedRead = false
        recordVisit = false
        pendingVisit = nil
    }

    func dispose() {
        guard !closed else { return }
        closed = true
        invalidate()
        observations.removeAll()
        webView.navigationDelegate = nil
        webView.uiDelegate = nil
        webView.stopLoading()
        onChange = nil
        onCommit = nil
        onNewTab = nil
        onHTTP = nil
        onExternal = nil
        onDownload = nil
    }
}
