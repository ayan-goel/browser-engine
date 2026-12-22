import WebKit

extension WebTab: WKNavigationDelegate {
    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                 decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        guard !closed, let target = action.request.url else { decisionHandler(.cancel); return }
        let intent = WebIntent(kind: action.navigationType, method: action.request.httpMethod,
                               active: isActive, mainSource: action.sourceFrame.isMainFrame)
        let link = intent.link
        let mainFrame = action.targetFrame?.isMainFrame == true
        // A target-less navigation would create another window. Only forward
        // explicit link reads through the owner's existing privacy context.
        guard WebPolicy.permits(target) else {
            decisionHandler(.cancel)
            if link && target.scheme == "mailto" { onExternal?(target) }
            else if mainFrame { complete("This address is blocked.") }
            return
        }
        if action.targetFrame == nil {
            decisionHandler(.cancel)
            if link { onNewTab?(target) }
            return
        }
        guard target.scheme?.lowercased() == "https" ||
                (mainFrame && intent.restorableRead && approvedHTTP == target) else {
            decisionHandler(.cancel)
            if mainFrame && link { load(target) }
            else if mainFrame { complete("Insecure navigation blocked. Try HTTPS.") }
            return
        }
        guard intent.allowsNavigation else {
            decisionHandler(.cancel)
            if mainFrame { complete("Resubmitting a form is blocked.") }
            return
        }
        if action.shouldPerformDownload {
            decisionHandler(intent.download(enabled: onDownload != nil))
            return
        }
        if mainFrame {
            requestedRead = intent.restorableRead
            recordVisit = requestedRead && action.navigationType != .reload && action.navigationType != .backForward
            mayDownload = link
        }
        decisionHandler(.allow)
    }

    func webView(_ webView: WKWebView, decidePolicyFor response: WKNavigationResponse,
                 decisionHandler: @escaping (WKNavigationResponsePolicy) -> Void) {
        guard !closed, let target = response.response.url, WebPolicy.permits(target),
              target.scheme?.lowercased() == "https" || (response.isForMainFrame && approvedHTTP == target)
        else {
            decisionHandler(.cancel)
            if response.isForMainFrame { complete("Blocked the final destination.") }
            return
        }
        let disposition = (response.response as? HTTPURLResponse)?
            .value(forHTTPHeaderField: "Content-Disposition")?.lowercased() ?? ""
        if !response.canShowMIMEType || disposition.hasPrefix("attachment") {
            let allow = isActive && response.isForMainFrame && mayDownload && onDownload != nil
            decisionHandler(allow ? .download : .cancel)
            if response.isForMainFrame { complete(allow ? nil : "Download requires an explicit link.") }
            return
        }
        decisionHandler(.allow)
    }

    private func complete(_ reason: String?) {
        guard !closed else { return }
        invalidate()
        error = reason
        onChange?()
    }

    func webView(_ webView: WKWebView, didStartProvisionalNavigation navigation: WKNavigation!) {
        start(navigation, webView.url ?? pending)
    }

    func webView(_ webView: WKWebView, didReceiveServerRedirectForProvisionalNavigation navigation: WKNavigation!) {
        guard !closed, let navigation, current === navigation else { return }
        guard let destination = webView.url, WebPolicy.permits(destination), destination.scheme == "https" else {
            complete("Insecure redirect blocked.")
            webView.stopLoading()
            return
        }
        pending = destination
        onChange?()
    }

    func webView(_ webView: WKWebView, didCommit navigation: WKNavigation!) {
        guard !closed, let navigation, current === navigation, let destination = webView.url else { return }
        // This is the first point at which the content and trusted location
        // can change together. History excludes submissions and traversals.
        url = destination
        pending = nil
        committedRead = requestedRead
        title = destination.host ?? "Page"
        onChange?()
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        guard !closed, let navigation, current === navigation else { return }
        // The page title is not available at didCommit. Persist only a finished
        // navigation to avoid stale names and history entries for partial loads.
        let visit = recordVisit ? url : nil
        if let url { title = displayTitle(url) }
        complete(nil)
        guard let visit else { return }
        pendingVisit = visit
        // WebKit may post the title after didFinish. Prefer its observer, but
        // do not wait indefinitely for a document with no title element.
        let completed = generation
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
            guard let self, self.generation == completed else { return }
            self.persistVisit()
        }
    }

    func persistVisit() {
        guard !closed, let visit = pendingVisit, url == visit else { return }
        pendingVisit = nil
        title = displayTitle(visit)
        onCommit?(visit, title)
        onChange?()
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!,
                 withError error: Error) {
        failure(navigation, error)
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        failure(navigation, error)
    }

    private func failure(_ navigation: WKNavigation?, _ error: Error) {
        guard !closed, let navigation, current === navigation else { return }
        let host = pending?.host ?? url?.host ?? "page"
        let code = (error as? URLError)?.code
        switch code {
        case .cancelled: complete(nil)
        case .serverCertificateUntrusted, .serverCertificateHasBadDate, .serverCertificateNotYetValid,
             .serverCertificateHasUnknownRoot, .secureConnectionFailed:
            complete("Could not verify the secure connection to \(host).")
        case .timedOut: complete("The request to \(host) timed out.")
        default: complete("Could not load \(host). Check the connection or enter another address.")
        }
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        complete("Page process stopped. Reload to try again.")
    }

    func webView(_ webView: WKWebView, navigationAction: WKNavigationAction, didBecome download: WKDownload) {
        handle(download)
    }

    func webView(_ webView: WKWebView, navigationResponse: WKNavigationResponse, didBecome download: WKDownload) {
        handle(download)
    }

    private func handle(_ download: WKDownload) {
        guard !closed, isActive, let onDownload else { download.cancel { _ in }; return }
        onDownload(download)
    }
}
