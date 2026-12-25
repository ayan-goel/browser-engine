import AppKit

struct LiveFault: Error, CustomStringConvertible {
    let description: String
    init(_ reason: String) { description = reason }
}

/// One unordered window driven through its real address field and controls.
@MainActor
class LiveCase {
    nonisolated static let site = "https://fixture.test"
    nonisolated static let title = "Certificate check page"
    let host: ReaderWindow
    var hub: LiveHub { .shared }

    init(privateMode: Bool = false, library: LibraryStore? = nil, start: Bool = false) {
        host = ReaderWindow(privateMode: privateMode, library: library, start: start)
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        host.window.contentView?.layoutSubtreeIfNeeded()
    }

    static func require(_ passed: Bool, _ reason: String, line: Int = #line) throws {
        if !passed { throw LiveFault("\(reason) (line \(line))") }
    }

    func require(_ passed: Bool, _ reason: String, line: Int = #line) throws {
        try Self.require(passed, reason, line: line)
    }

    static func until(_ reason: String, seconds: Double = 15, _ done: () throws -> Bool) async throws {
        let end = Date().addingTimeInterval(seconds)
        while try !done() {
            guard Date() < end else { throw LiveFault("timed out: " + reason) }
            try await Task.sleep(nanoseconds: 5_000_000)
        }
    }

    func until(_ reason: String, seconds: Double = 15, _ done: () throws -> Bool) async throws {
        try await Self.until(reason, seconds: seconds, done)
    }

    /// Every broker child has a confirmed end and no renderer call is left.
    static func settled() async throws {
        try await until("both services idle", seconds: 8) { LiveHub.shared.idle }
    }

    // Only text that a person could see counts, so lay the rows out first.
    private func settledRows() { host.window.contentView?.layoutSubtreeIfNeeded() }
    var loading: String? { settledRows(); return host.visibleLoading }
    var issue: String? { settledRows(); return host.visibleIssue }
    var destination: String? { settledRows(); return host.failedDestination }

    var frame: ReaderSnapshot { get throws { try host.page.snapshot() } }

    /// Type and submit as a person does. Nothing here calls the session.
    func submit(_ address: String) {
        host.location.stringValue = address
        host.submitAddress()
    }

    func load(_ path: String, title: String = LiveCase.title) async throws {
        submit(Self.site + path)
        try await until("load of " + path) {
            if let reason = try frame.error { throw LiveFault("\(path): \(reason)") }
            return try frame.pending == nil && frame.title == title
        }
        // The loading row is gone now, which makes the page taller. Let the
        // view follow, so its new frame is part of what settles here.
        settledRows()
        try await Self.settled()
    }

    func pixels() throws -> Data {
        host.window.contentView?.layoutSubtreeIfNeeded()
        guard let image = host.page.bitmapImageRepForCachingDisplay(in: host.page.bounds) else {
            throw LiveFault("no surface")
        }
        host.page.cacheDisplay(in: host.page.bounds, to: image)
        guard let bytes = image.bitmapData else { throw LiveFault("no pixels") }
        return Data(bytes: bytes, count: image.bytesPerRow * image.pixelsHigh)
    }

    /// Draw the page's view into an sRGB bitmap. A capture made for the screen
    /// passes through the display's profile, which moves colors by any amount.
    func drawn() throws -> NSBitmapImageRep {
        host.window.contentView?.layoutSubtreeIfNeeded()
        let area = host.page.bounds
        guard let plain = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(area.width), pixelsHigh: Int(area.height),
                                           bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                                           colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0),
              let image = plain.retagging(with: .sRGB), let context = NSGraphicsContext(bitmapImageRep: image) else {
            throw LiveFault("no sRGB surface")
        }
        host.page.displayIgnoringOpacity(area, in: context)
        context.flushGraphics()
        return image
    }

    func color(_ image: NSBitmapImageRep, _ x: Int, _ y: Int) -> [Int]? {
        guard let color = image.colorAt(x: x, y: y) else { return nil }
        return [color.redComponent, color.greenComponent, color.blueComponent].map { Int(($0 * 255).rounded()) }
    }

    func capture(_ name: String, dark: Bool = false, width: CGFloat = 1052) throws {
        host.window.appearance = NSAppearance(named: dark ? .darkAqua : .aqua)
        host.window.setContentSize(NSSize(width: width, height: 781))
        guard let surface = host.window.contentView?.superview else { throw LiveFault("no window frame") }
        surface.layoutSubtreeIfNeeded()
        try require(!host.window.isVisible, "a test window appeared")
        try require(host.window.contentView?.frame == surface.bounds, """
            \(name) content \(host.window.contentView?.frame ?? .zero) in \(surface.bounds)
            """)
        guard let image = surface.bitmapImageRepForCachingDisplay(in: surface.bounds) else { throw LiveFault("surface") }
        surface.cacheDisplay(in: surface.bounds, to: image)
        guard let png = image.representation(using: .png, properties: [:]) else { throw LiveFault("png") }
        print("capture \(name) \(png.base64EncodedString())")
    }
}
