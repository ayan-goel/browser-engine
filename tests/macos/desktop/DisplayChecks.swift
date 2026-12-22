import AppKit

/// Move one focused page between displays with different backing scales.
@MainActor
struct DisplayChecks {
    typealias Failure = ReaderChecks.Failure
    let focus: @MainActor (NSWindow) async throws -> Void

    func run() async throws {
        let screens = NSScreen.screens
        guard let first = screens.first,
              let second = screens.first(where: { $0.backingScaleFactor != first.backingScaleFactor }) else {
            let scales = screens.map { "\($0.backingScaleFactor)" }.joined(separator: ", ")
            finish("Waiting: connect a display with another scale. Found \(scales).", 3)
        }
        let host = ReaderWindow()
        defer { host.window.close() }
        place(host.window, on: first)
        try await focus(host.window)
        for _ in 0..<3 { try ShortcutChecks.press("+", 24, shift: true) }
        try FocusChecks.key(host.window, 48, "\t")
        try await move(host, to: second)
        try await activate(host)
        try FocusChecks.key(host.window, 48, "\t")
        try await move(host, to: first)
        try await activate(host)
        print("Display move passed: \(first.backingScaleFactor)x to \(second.backingScaleFactor)x and back.")
    }

    private func place(_ window: NSWindow, on screen: NSScreen) {
        let area = screen.visibleFrame
        window.setContentSize(NSSize(width: min(900, area.width - 40), height: min(600, area.height - 60)))
        window.setFrameOrigin(NSPoint(x: area.minX + 20, y: area.minY + 20))
    }

    private func move(_ host: ReaderWindow, to screen: NSScreen) async throws {
        let before = try host.page.snapshot()
        let area = screen.visibleFrame
        // Keep the size so only the backing scale can cause a repaint.
        host.window.setFrameOrigin(NSPoint(x: area.minX + 20, y: area.minY + 20))
        try await DesktopChecks.until("the new backing scale") {
            host.window.backingScaleFactor == screen.backingScaleFactor
        }
        let after = try host.page.snapshot()
        guard after.url == before.url, after.focus == before.focus, after.focus != nil,
              after.zoom == before.zoom, after.scroll == before.scroll,
              host.window.firstResponder === host.page else {
            throw Failure("Changing displays lost the page state")
        }
        let shown = try FocusChecks.pixels(host.page)
        guard Double(shown.pixelsWide) == host.page.bounds.width * screen.backingScaleFactor else {
            throw Failure("Page kept the old pixel size")
        }
        // A window opened on this display has no older bitmap to stretch.
        // Matching it shows that the moved page was painted again.
        let fresh = ReaderWindow()
        defer { fresh.window.close() }
        fresh.window.setContentSize(host.window.contentView!.bounds.size)
        fresh.window.setFrameOrigin(host.window.frame.origin)
        fresh.window.orderFront(nil)
        fresh.page.open(before.url)
        await fresh.page.settle()
        for _ in 0..<3 { fresh.larger() }
        fresh.page.send("next")
        try await focus(fresh.window)
        let expected = try FocusChecks.pixels(fresh.page)
        try await focus(host.window)
        guard try fresh.page.snapshot().focus == after.focus,
              shown.bytesPerRow == expected.bytesPerRow, shown.pixelsHigh == expected.pixelsHigh,
              let a = shown.bitmapData, let b = expected.bitmapData,
              memcmp(a, b, shown.bytesPerRow * shown.pixelsHigh) == 0 else {
            throw Failure("Moved page differs from one painted on this display")
        }
    }

    private func activate(_ host: ReaderWindow) async throws {
        try FocusChecks.key(host.window, 36, "\r")
        await host.page.settle()
        guard try host.page.snapshot().url == LibraryChecks.guide else {
            throw Failure("Return missed the focused link on this display")
        }
        host.goBack()
        await host.page.settle()
        host.page.send("scroll", -10_000)
    }
}
