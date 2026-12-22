import WebKit

struct WebIntent {
    let kind: WKNavigationType
    let method: String?
    let active: Bool
    let mainSource: Bool

    var allowsNavigation: Bool { kind != .formResubmitted }
    var restorableRead: Bool { allowsNavigation && method == "GET" && kind != .formSubmitted }
    var link: Bool { kind == .linkActivated && restorableRead && active && mainSource }

    func download(enabled: Bool) -> WKNavigationActionPolicy {
        // Script-initiated actions and background tabs cannot open a save panel.
        link && enabled ? .download : .cancel
    }

    static func uploadOrigin(_ url: URL?, scheme: String, host: String, port: Int) -> String? {
        // Only the visible HTTPS origin can request local files. A different
        // port is a different recipient, even on the same hostname.
        guard let url, WebPolicy.permits(url), url.scheme == "https", scheme == "https",
              host == url.host, (port == 0 ? 443 : port) == (url.port ?? 443),
              var origin = URLComponents(url: url, resolvingAgainstBaseURL: false) else { return nil }
        origin.path = ""
        origin.query = nil
        origin.fragment = nil
        return origin.string
    }

    static func permission(_ type: WKMediaCaptureType) -> WKPermissionDecision {
        // WebKit's default prompts for capture. No grants are supported, so
        // even future device types must fail closed.
        switch type {
        case .camera, .microphone, .cameraAndMicrophone: return .deny
        @unknown default: return .deny
        }
    }
}
