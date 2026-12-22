import AppKit

/// Verify the destination screen independently of any change of scale.
@MainActor
struct DisplayChecks {
    typealias Failure = ReaderChecks.Failure
    let focus: @MainActor (NSWindow) async throws -> Void

    private static func number(_ screen: NSScreen?) -> UInt32? {
        let key = NSDeviceDescriptionKey("NSScreenNumber")
        return (screen?.deviceDescription[key] as? NSNumber)?.uint32Value
    }

    static func destination(_ displays: [(UInt32, CGFloat)], allowEqual: Bool) -> Int? {
        guard let first = displays.first else { return nil }
        let choices = displays.indices.filter { displays[$0].0 != first.0 }
        // A different scale gives stronger evidence. Never count a
        // duplicated screen identity as a physical window transition.
        return choices.first { displays[$0].1 != first.1 } ?? (allowEqual ? choices.first : nil)
    }

    static func rehearse() throws {
        let a: (UInt32, CGFloat) = (1, 2)
        let b: (UInt32, CGFloat) = (2, 2)
        guard destination([a], allowEqual: true) == nil,
              destination([a, a], allowEqual: true) == nil,
              destination([a, b], allowEqual: false) == nil,
              destination([a, b], allowEqual: true) == 1,
              destination([a, b, (3, 1)], allowEqual: true) == 2 else {
            throw Failure("Incorrect second display choice")
        }
        print("Screen selection and scale classification passed.")
    }

    func run(allowEqual: Bool) async throws {
        let screens = NSScreen.screens
        let displays = try screens.map { screen -> (UInt32, CGFloat) in
            guard let id = Self.number(screen) else { throw Failure("No display identity") }
            return (id, screen.backingScaleFactor)
        }
        guard let first = screens.first,
              let index = Self.destination(displays, allowEqual: allowEqual) else {
            let scales = displays.map { "\($0.1)" }.joined(separator: ", ")
            finish("Waiting for a distinct extended display. Scales: \(scales).", 3)
        }
        let second = screens[index]
        let host = ReaderWindow()
        defer { host.window.close() }
        // A small second display must not force AppKit to resize the reader.
        let width = min(900, first.visibleFrame.width - 60, second.visibleFrame.width - 60)
        let height = min(600, first.visibleFrame.height - 90, second.visibleFrame.height - 90)
        guard width >= 440, height >= 300 else { throw Failure("Display cannot fit the reader") }
        host.window.setContentSize(NSSize(width: width, height: height))
        host.window.setFrameOrigin(NSPoint(x: first.visibleFrame.minX + 20, y: first.visibleFrame.minY + 20))
        try await focus(host.window)
        try await confirm(host.window, first)
        for _ in 0..<3 { try ShortcutChecks.press("+", 24, shift: true) }
        try FocusChecks.key(host.window, 48, "\t")
        try await move(host, to: second)
        try await activate(host)
        try FocusChecks.key(host.window, 48, "\t")
        try await move(host, to: first)
        try await activate(host)
        print("Display move passed: \(first.backingScaleFactor)x to \(second.backingScaleFactor)x and back.")
        if first.backingScaleFactor == second.backingScaleFactor {
            print("Different-scale verification remains open.")
        } else {
            print("Backing-scale transition passed.")
        }
    }

    private func confirm(_ window: NSWindow, _ screen: NSScreen) async throws {
        guard let id = Self.number(screen) else { throw Failure("Missing screen number") }
        try await DesktopChecks.until("the target screen and scale") {
            Self.number(window.screen) == id && window.backingScaleFactor == screen.backingScaleFactor
                && screen.frame.contains(NSPoint(x: window.frame.midX, y: window.frame.midY))
        }
    }

    private func move(_ host: ReaderWindow, to screen: NSScreen) async throws {
        let before = try host.page.snapshot()
        DesktopGuard.check()
        let area = screen.visibleFrame
        // Keep the size so only the backing scale can cause a repaint.
        host.window.setFrameOrigin(NSPoint(x: area.minX + 20, y: area.minY + 20))
        try await confirm(host.window, screen)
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
        try await confirm(fresh.window, screen)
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
