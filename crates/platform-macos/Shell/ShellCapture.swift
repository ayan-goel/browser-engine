import AppKit
import WebKit

@MainActor
enum ShellCapture {
    static func run(_ host: BrowserWindow) throws {
        let chrome = host.chrome
        chrome.layoutSubtreeIfNeeded()
        guard let tab = host.current,
              let image = chrome.bitmapImageRepForCachingDisplay(in: chrome.bounds) else {
            throw ShellChecks.Failure("Missing browser surface")
        }
        chrome.cacheDisplay(in: chrome.bounds, to: image)
        try save(image, name: "new-tab")

        let url = URL(string: "https://fixture.invalid/article")!
        let html = """
            <meta http-equiv="Content-Security-Policy" content="default-src 'none'">
            <title>Field Notes</title>
            <h1>Where the line breaks</h1>
            <p>Read the first line and change the window width. Follow the same word.</p>
            <p>Look for a word in the next line.</p>
            """
        tab.webView.loadSimulatedRequest(URLRequest(url: url), responseHTML: html)
        try wait { !tab.loading && tab.url == url && tab.title == "Field Notes" }
        chrome.layoutSubtreeIfNeeded()
        guard chrome.address.stringValue == url.absoluteString, tab.webView.superview != nil,
              !tab.webView.bounds.isEmpty else {
            throw ShellChecks.Failure("Committed URL and page did not become visible together")
        }

        // AppKit's view cache omits the content process's separate backing layer.
        // Ask WebKit for that bitmap directly, after the simulated page commits.
        var snapshot: NSImage?
        var failed = false
        tab.webView.takeSnapshot(with: nil) { result, error in
            snapshot = result
            failed = error != nil || result == nil
        }
        try wait { failed || snapshot != nil }
        guard let data = snapshot?.tiffRepresentation, let page = NSBitmapImageRep(data: data) else {
            throw ShellChecks.Failure("No WebKit snapshot")
        }
        try save(page, name: "web-page")
        host.toggleFind()
        let find = chrome.find
        for (term, backward, expected) in [
            ("Read", false, true), ("Read", false, true), ("Read", true, true),
            ("No occurrence here", true, false),
        ] {
            find.search(term, backward: backward)
            try wait { find.matchFound != nil }
            guard find.matchFound == expected else {
                throw ShellChecks.Failure("Forward, reverse or wrapped find returned the wrong result")
            }
        }
        host.toggleFind()
        guard find.isHidden, find.matchFound == nil else {
            throw ShellChecks.Failure("Closing find retained a match")
        }
    }

    private static func wait(_ ready: () -> Bool) throws {
        let deadline = ProcessInfo.processInfo.systemUptime + 15
        while !ready() {
            guard ProcessInfo.processInfo.systemUptime < deadline else {
                throw ShellChecks.Failure("Timed out waiting for the local WebKit fixture")
            }
            RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.01))
        }
    }

    private static func save(_ image: NSBitmapImageRep, name: String) throws {
        guard let png = image.representation(using: .png, properties: [:]) else {
            throw ShellChecks.Failure("Unable to encode \(name) bitmap")
        }
        // Restrict test captures to synthetic documents inside the test sandbox.
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("\(name).png")
        try png.write(to: url, options: .atomic)
        print("Browser check snapshot \(url.path)")
        let background = image.colorAt(x: 0, y: 0)
        // Ignore toolbar pixels. The middle band contains the native start label,
        // while the synthetic document starts at its top margin.
        let start = name == "new-tab" ? image.pixelsHigh / 3 : 0
        for y in stride(from: start, to: image.pixelsHigh, by: 3) {
            for x in stride(from: 0, to: image.pixelsWide, by: 3) {
                if image.colorAt(x: x, y: y) != background { return }
            }
        }
        throw ShellChecks.Failure("Blank \(name) surface")
    }
}
