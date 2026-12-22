import AppKit
import WebKit

@MainActor
enum DownloadChecks {
    static func run() throws {
        for unsafe in ["..", ".ssh", "/tmp/test", "ab\\cd", "a:b", "bad\u{202e}txt", ""] {
            guard DownloadFile.suggestion(unsafe) == "Download" else {
                throw CheckFailure("Unsafe filename was accepted.")
            }
        }
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let destination = directory.appendingPathComponent("readme.txt")
        let file = try DownloadFile(destination: destination)
        try Data("original".utf8).write(to: destination)
        try Data("new".utf8).write(to: file.staging)
        do {
            try file.finish()
            throw CheckFailure("Existing file replaced.")
        } catch is CocoaError {}
        file.discard()
        guard try Data(contentsOf: destination) == Data("original".utf8),
              !FileManager.default.fileExists(atPath: file.staging.path) else {
            throw CheckFailure("Collision or cancel removed user data.")
        }
        let copy = try DownloadFile(destination: directory.appendingPathComponent("second.txt"))
        try Data("safe".utf8).write(to: copy.staging)
        try copy.finish()
        guard try Data(contentsOf: copy.destination) == Data("safe".utf8),
              !FileManager.default.fileExists(atPath: copy.staging.path)
        else { throw CheckFailure("Confirmed transfer failed.") }
        try webDownload(in: directory)
        print("Download filename, cancellation, collision and completion checks passed.")
    }

    private static func webDownload(in directory: URL) throws {
        let config = WKWebViewConfiguration()
        config.websiteDataStore = .nonPersistent()
        let webView = WKWebView(frame: .zero, configuration: config)
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 600, height: 400),
                              styleMask: .titled, backing: .buffered, defer: true)
        window.isReleasedWhenClosed = false
        defer { window.close() }

        // This synthetic request exercises WebKit's real download delegate.
        // Only the destination chooser is replaced. No production URL policy changes.
        let request = URLRequest(url: URL(string: "data:text/plain;charset=utf-8,Reader%20fixture")!)
        let destination = directory.appendingPathComponent("fixture.txt")
        var job: Transfer?
        var suggested: String?
        var scratch: URL?
        webView.startDownload(using: request) { download in
            job = Transfer(download, owner: window) { _, name, reply in
                suggested = name
                reply(destination)
            }
            job?.onStart = { staging in scratch = staging.deletingLastPathComponent() }
        }
        try wait { job?.finished == true }
        guard let suggested, !suggested.isEmpty, let scratch,
              !FileManager.default.fileExists(atPath: scratch.path),
              try Data(contentsOf: destination) == Data("Reader fixture".utf8) else {
            throw CheckFailure("WebKit download did not reach the confirmed destination cleanly.")
        }

        let properties = try destination.resourceValues(forKeys: [.quarantinePropertiesKey])
        guard Bundle.main.object(forInfoDictionaryKey: "LSFileQuarantineEnabled") as? Bool == true,
              let quarantine = properties.quarantineProperties, !quarantine.isEmpty else {
            throw CheckFailure("Downloaded file is missing platform quarantine metadata.")
        }

        var cancelled: Transfer?
        var declined = false
        webView.startDownload(using: request) { download in
            cancelled = Transfer(download, owner: window) { _, _, reply in
                declined = true
                reply(nil)
            }
        }
        try wait { cancelled?.finished == true }
        guard declined, try Data(contentsOf: destination) == Data("Reader fixture".utf8) else {
            throw CheckFailure("Cancelling a download altered a saved file.")
        }
        let interrupted = directory.appendingPathComponent("partial.txt")
        var active: Transfer?
        var partial: URL?
        webView.startDownload(using: request) { download in
            let task = Transfer(download, owner: window) { _, _, reply in reply(interrupted) }
            active = task
            task.onStart = { [weak task] staging in
                partial = staging.deletingLastPathComponent()
                task?.cancel()
            }
        }
        try wait { active?.finished == true }
        guard let partial, !FileManager.default.fileExists(atPath: partial.path),
              !FileManager.default.fileExists(atPath: interrupted.path) else {
            throw CheckFailure("Interrupted transfer retained a partial file.")
        }
        print("WebKit download, quarantine, destination refusal and active cancellation passed.")
    }

    private static func wait(_ done: () -> Bool) throws {
        let deadline = ProcessInfo.processInfo.systemUptime + 15
        while !done() {
            guard ProcessInfo.processInfo.systemUptime < deadline else {
                throw CheckFailure("No terminal event from the synthetic WebKit download.")
            }
            RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.01))
        }
    }
}
