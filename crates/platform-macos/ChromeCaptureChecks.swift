import AppKit

/// Reviewable pictures of an unordered window, including its native buttons.
@MainActor
enum ChromeCapture {
    typealias Failure = ReaderChecks.Failure

    /// The app always has records, so pictures need them too. A window without
    /// any hides Bookmark and Library, which no person will ever see.
    @MainActor
    final class Records {
        let store: LibraryStore
        private let root: URL

        init() async throws {
            root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false, attributes: [.posixPermissions: 0o700])
            store = LibraryStore { [root] in root }
            await LibraryChecks.waitForWrites(store)
        }

        func remove() { try? FileManager.default.removeItem(at: root) }
    }

    static func save(_ host: ReaderWindow, _ name: String, width: CGFloat, height: CGFloat,
                     dark: Bool = false) throws {
        // A private window keeps its own appearance in both.
        if !host.privateMode { host.window.appearance = NSAppearance(named: dark ? .darkAqua : .aqua) }
        host.window.setContentSize(NSSize(width: width, height: height))
        #if ACTIVE_CAPTURE
        let restore = ActiveWindow.adopt(host.window)
        defer { restore() }
        #endif
        guard let frame = host.window.contentView?.superview else { throw Failure("Missing window frame") }
        frame.layoutSubtreeIfNeeded()
        guard !host.window.isVisible, frame.bounds.size == NSSize(width: width, height: height) else {
            throw Failure("Chrome capture \(name) has the wrong size or appeared on screen")
        }
        try write(frame, name + (dark ? "-dark" : "-light"))
    }

    /// Wait for the pictures that a person would see in this window.
    static func pictures(_ host: ReaderWindow) async throws {
        host.window.contentView?.layoutSubtreeIfNeeded()
        try await until("pictures of open pages") {
            let tabs = host.privateMode || host.miniatures.idle && host.rail.rows.allSatisfy { $0.start || $0.sketch != nil && !$0.stale }
            let start = host.start.window == nil || host.start.rows.allSatisfy { $0.sketch != nil }
            return tabs && start
        }
        host.window.contentView?.layoutSubtreeIfNeeded()
    }

    static func until(_ what: String, _ done: () -> Bool) async throws {
        for _ in 0..<1000 {
            if done() { return }
            try await Task.sleep(nanoseconds: 10_000_000)
        }
        throw Failure("Timed out waiting for " + what)
    }

    static func write(_ view: NSView, _ name: String) throws {
        let folder = URL(fileURLWithPath: "target/chrome", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        guard let image = view.bitmapImageRepForCachingDisplay(in: view.bounds) else {
            throw Failure("Missing chrome surface")
        }
        view.cacheDisplay(in: view.bounds, to: image)
        guard let png = image.representation(using: .png, properties: [:]) else {
            throw Failure("Cannot encode chrome surface")
        }
        try png.write(to: folder.appendingPathComponent(name + ".png"), options: .atomic)
    }
}
