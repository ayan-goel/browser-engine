import AppKit
import WebKit

@MainActor
final class Transfers {
    private let window = NSWindow(
        contentRect: NSRect(x: 0, y: 0, width: 480, height: 350),
        styleMask: [.titled, .closable, .resizable], backing: .buffered, defer: true
    )
    private var jobs: [Transfer] = []
    private let stack = NSStackView()
    private let empty = NSTextField(labelWithString: "No recent downloads")

    init(isPrivate: Bool) {
        window.title = isPrivate ? "Private Downloads" : "Downloads"
        window.isReleasedWhenClosed = false
        window.center()
        let scroll = NSScrollView()
        scroll.hasVerticalScroller = true
        scroll.drawsBackground = false
        window.contentView = scroll
        stack.orientation = .vertical
        stack.spacing = 14
        stack.edgeInsets = NSEdgeInsets(top: 18, left: 16, bottom: 18, right: 16)
        stack.translatesAutoresizingMaskIntoConstraints = false
        scroll.documentView = stack
        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: scroll.contentView.topAnchor),
            stack.leadingAnchor.constraint(equalTo: scroll.contentView.leadingAnchor),
            stack.widthAnchor.constraint(equalTo: scroll.contentView.widthAnchor),
        ])
        stack.addArrangedSubview(empty)
    }

    func show() { window.makeKeyAndOrderFront(nil) }

    func accept(_ download: WKDownload, from owner: NSWindow) {
        // INVARIANT: Production downloads must use a user-confirmed Save panel.
        // Page content can suggest a name but can never authorize a path.
        let transfer = Transfer(download, owner: owner, choose: Self.confirmDestination)
        jobs.append(transfer)
        empty.isHidden = true
        stack.insertArrangedSubview(transfer.row, at: 0)
        transfer.row.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -32).isActive = true
        transfer.onStart = { [weak self] _ in self?.show() }
    }

    private static func confirmDestination(
        _ owner: NSWindow, _ suggestion: String, _ reply: @escaping (URL?) -> Void
    ) {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = suggestion
        panel.message = "Choose a new filename. Saved files remain on disk even in private browsing."
        panel.beginSheetModal(for: owner) { result in
            reply(result == .OK ? panel.url : nil)
        }
    }

    func clearFinished() {
        jobs.removeAll {
            guard $0.finished else { return false }
            $0.row.removeFromSuperview()
            return true
        }
        empty.isHidden = !jobs.isEmpty
    }

    func shutdown() {
        for job in jobs where !job.finished { job.cancel() }
        jobs.removeAll()
        window.close()
    }
}

@MainActor
final class Transfer: NSObject, WKDownloadDelegate {
    typealias DestinationChooser = (NSWindow, String, @escaping (URL?) -> Void) -> Void
    private let choose: DestinationChooser
    private weak var owner: NSWindow?
    private var download: WKDownload?
    private var file: DownloadFile?
    private var cancelling = false
    private let label = NSTextField(labelWithString: "Waiting for destination")
    private let progress = NSProgressIndicator()
    private let button = NSButton()
    let row = NSStackView()
    var onStart: ((URL) -> Void)?
    var finished: Bool { download == nil }

    init(_ download: WKDownload, owner: NSWindow, choose: @escaping DestinationChooser) {
        self.choose = choose
        self.owner = owner
        self.download = download
        super.init()
        download.delegate = self
        label.lineBreakMode = .byTruncatingMiddle
        label.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        button.title = "Cancel"
        button.target = self
        button.action = #selector(cancel)
        progress.observedProgress = download.progress
        progress.widthAnchor.constraint(equalToConstant: 100).isActive = true
        for view in [label, progress, button] { row.addArrangedSubview(view) }
    }

    func download(_ download: WKDownload, decideDestinationUsing response: URLResponse,
                  suggestedFilename: String, completionHandler: @escaping (URL?) -> Void) {
        guard let owner, !finished, !cancelling else { completionHandler(nil); cancel(); return }
        choose(owner, DownloadFile.suggestion(suggestedFilename)) { [weak self] target in
            guard let self, self.owner != nil, !self.finished, !self.cancelling, let target else {
                completionHandler(nil)
                self?.end("Cancelled")
                return
            }
            do {
                guard !FileManager.default.fileExists(atPath: target.path) else {
                    completionHandler(nil)
                    self.end("Name in use. Choose another name.")
                    return
                }
                let file = try DownloadFile(destination: target)
                self.file = file
                self.label.stringValue = target.lastPathComponent
                completionHandler(file.staging)
                self.onStart?(file.staging)
            } catch {
                completionHandler(nil)
                self.end("Could not prepare download")
            }
        }
    }

    func download(_ download: WKDownload, willPerformHTTPRedirection response: HTTPURLResponse,
                  newRequest request: URLRequest, decisionHandler: @escaping (WKDownload.RedirectPolicy) -> Void) {
        // Do not forward a transfer to a different authority or insecure scheme.
        guard let url = request.url, url.scheme == "https", url.user == nil, url.password == nil,
              url.host == response.url?.host, url.port == response.url?.port else {
            decisionHandler(.cancel)
            return
        }
        decisionHandler(.allow)
    }

    func downloadDidFinish(_ download: WKDownload) {
        guard let file, !finished, !cancelling else { return }
        do {
            try file.finish()
            end(file.destination.lastPathComponent, success: true)
        } catch {
            end("Save failed. Check the destination.")
        }
    }

    func download(_ download: WKDownload, didFailWithError error: Error, resumeData: Data?) {
        if !cancelling { end("Download failed") }
    }

    @objc func cancel() {
        guard let download, !cancelling else { return }
        cancelling = true
        button.isEnabled = false
        // Retain this job until WebKit releases its writer, even after the
        // window closes. Earlier cleanup can race the creation of a partial file.
        download.cancel { [self] _ in end("Cancelled") }
    }

    private func end(_ message: String, success: Bool = false) {
        guard !finished else { return }
        download = nil
        progress.observedProgress = nil
        progress.isHidden = true
        label.stringValue = message
        if success {
            button.title = "Reveal"
            button.action = #selector(reveal)
        } else {
            file?.discard()
            button.isHidden = true
        }
    }

    @objc private func reveal() {
        if let file { NSWorkspace.shared.activateFileViewerSelecting([file.destination]) }
    }
}
