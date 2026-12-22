import AppKit
import WebKit

extension WebTab: WKUIDelegate {
    func webView(_ webView: WKWebView, requestMediaCapturePermissionFor origin: WKSecurityOrigin,
                 initiatedByFrame frame: WKFrameInfo, type: WKMediaCaptureType,
                 decisionHandler: @escaping (WKPermissionDecision) -> Void) {
        decisionHandler(WebIntent.permission(type))
    }

    @available(macOS 27, *)
    func webView(_ webView: WKWebView, requestGeolocationPermissionFor origin: WKSecurityOrigin,
                 initiatedByFrame frame: WKFrameInfo,
                 decisionHandler: @escaping (WKPermissionDecision) -> Void) {
        decisionHandler(.deny)
    }

    func webView(_ webView: WKWebView, runOpenPanelWith parameters: WKOpenPanelParameters,
                 initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping ([URL]?) -> Void) {
        let origin = frame.securityOrigin
        guard !closed, isActive, pending == nil, frame.isMainFrame, let window = webView.window,
              window.isKeyWindow, let host = WebIntent.uploadOrigin(
                url, scheme: origin.protocol, host: origin.host, port: origin.port
              ) else { completionHandler(nil); return }
        let chooser = NSOpenPanel()
        chooser.message = "Choose files to share with \(host)"
        chooser.allowsMultipleSelection = parameters.allowsMultipleSelection
        chooser.canChooseDirectories = false
        let request = generation
        chooser.beginSheetModal(for: window) { [weak self] result in
            // Never hand the selected files to a new document or background tab.
            guard let self, !self.closed, self.isActive, self.generation == request, result == .OK
            else { completionHandler(nil); return }
            completionHandler(chooser.urls)
        }
    }
}
