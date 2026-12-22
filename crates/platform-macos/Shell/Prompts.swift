import AppKit
import WebKit

extension BrowserWindow {
    func configurePrompts(_ tab: WebTab) {
        tab.onHTTP = { [weak self, weak tab] url, reply in
            guard let self, let tab, self.current === tab else { reply(false); return }
            let intent = tab.generation
            let sheet = NSAlert()
            sheet.messageText = "Use a secure connection?"
            sheet.informativeText = "An HTTP connection to \(url.host ?? "") would be unencrypted."
            sheet.addButton(withTitle: "Try HTTPS")
            sheet.addButton(withTitle: "Cancel")
            sheet.addButton(withTitle: "Continue with HTTP")
            sheet.beginSheetModal(for: self.window) { [weak self, weak tab] result in
                // A delayed approval must never navigate a replacement document.
                guard let self, let tab, self.current === tab, tab.generation == intent else {
                    reply(false)
                    return
                }
                reply(result == .alertThirdButtonReturn)
                if result == .alertFirstButtonReturn {
                    var parts = URLComponents(url: url, resolvingAgainstBaseURL: false)
                    parts?.scheme = "https"
                    if parts?.port == 80 { parts?.port = nil }
                    if let secure = parts?.url { tab.load(secure) }
                }
            }
        }
        tab.onExternal = { [weak self, weak tab] url in
            // Only a deliberate approval from the active page can leave the sandbox.
            guard let self, let tab, self.current === tab, url.scheme == "mailto" else { return }
            let intent = tab.generation
            let sheet = NSAlert()
            sheet.messageText = "Open your mail app?"
            sheet.informativeText = url.absoluteString
            sheet.addButton(withTitle: "Cancel")
            sheet.addButton(withTitle: "Open Mail")
            sheet.beginSheetModal(for: self.window) { [weak self, weak tab] result in
                guard let self, let tab, self.current === tab, tab.generation == intent,
                      result == .alertSecondButtonReturn else { return }
                NSWorkspace.shared.open(url)
            }
        }
        tab.onDownload = { [weak self, weak tab] download in
            guard let self, let tab, self.current === tab, let forward = self.onDownload else {
                download.cancel { _ in }
                return
            }
            forward(download)
        }
    }
}
