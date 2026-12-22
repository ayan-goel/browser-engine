import AppKit

/// Focus, find and accessibility cases shared by the offscreen self-test
/// and the visible desktop run. The caller decides how a window becomes key,
/// so the same assertions cover a simulated and an actual key window.
@MainActor
struct FocusChecks {
    typealias Failure = ReaderChecks.Failure
    let focus: @MainActor (NSWindow) async throws -> Void

    func run() async throws {
        let first = ReaderWindow()
        let hidden = ReaderWindow(privateMode: true)
        defer {
            first.window.close()
            hidden.window.close()
        }
        try await refusePrivateReopen(first, hidden)
        try await commitInBackground(first, hidden)
        try await wrapFind(first)
        try await followZoomedLink(first)
        print("Focus checks passed.")
        try await AccessibilityChecks.run(first)
    }

    private func refusePrivateReopen(_ first: ReaderWindow, _ hidden: ReaderWindow) async throws {
        try await focus(first.window)
        try ShortcutChecks.press("t", 17)
        try ShortcutChecks.press("w", 13)
        guard first.tabCount == 1, first.canReopen else { throw Failure("No tab to reopen") }
        try await focus(hidden.window)
        try ShortcutChecks.press("t", 17)
        try ShortcutChecks.press("w", 13)
        // AppKit reports a disabled match as handled on some releases. Judge
        // the windows, not that result, and leave the ordinary entry intact.
        try? ShortcutChecks.press("T", 17, shift: true)
        guard hidden.tabCount == 1, !hidden.canReopen, first.tabCount == 1, first.canReopen else {
            throw Failure("Reopen crossed or entered a private window")
        }
        try await focus(first.window)
        try ShortcutChecks.press("T", 17, shift: true)
        guard first.tabCount == 2, hidden.tabCount == 1 else { throw Failure("Ordinary reopen failed") }
        try ShortcutChecks.press("w", 13)
    }

    private func commitInBackground(_ first: ReaderWindow, _ hidden: ReaderWindow) async throws {
        let title = first.window.title
        try ShortcutChecks.press("l", 37)
        guard let editor = first.location.currentEditor() as? NSTextView else {
            throw Failure("Missing address editor")
        }
        editor.insertText("draft", replacementRange: editor.selectedRange())
        hidden.page.open(LibraryChecks.guide)
        await hidden.page.settle()
        guard hidden.window.title == "Private · Where the line breaks" else {
            throw Failure("Background page did not commit")
        }
        guard NSApp.keyWindow === first.window, first.window.firstResponder === editor,
              editor.string == "draft", first.currentTab.draft == "draft", first.window.title == title,
              first.currentTab.button.state == .on, first.currentTab.button.title == title else {
            throw Failure("Background commit took focus, a draft or a title")
        }
        // The next key must still reach the same editor after that commit.
        editor.insertText("ed", replacementRange: editor.selectedRange())
        guard editor.string == "drafted" else { throw Failure("Typing moved after a background commit") }
        first.cancelEditing()
    }

    private func wrapFind(_ host: ReaderWindow) async throws {
        try ShortcutChecks.press("f", 3)
        guard let editor = host.find.field.currentEditor() as? NSTextView else {
            throw Failure("Missing find editor")
        }
        editor.insertText("navigation", replacementRange: editor.selectedRange())
        let first = host.text.selection
        guard let last = host.find.result.stringValue.split(separator: " ").last.flatMap({ Int($0) }),
              last > 1, first != nil, host.find.result.stringValue == "1 of \(last)" else {
            throw Failure("Expected several matches")
        }
        for index in Array(2...last) + [1] {
            try ShortcutChecks.press("g", 5)
            try expect(index, of: last, in: host)
        }
        guard host.text.selection == first else { throw Failure("Find did not wrap to the start") }
        try ShortcutChecks.press("G", 5, shift: true)
        try expect(last, of: last, in: host)
        try ShortcutChecks.press("g", 5)
        try expect(1, of: last, in: host)
        editor.doCommand(by: #selector(NSResponder.cancelOperation(_:)))
        host.page.send("scroll", -10_000)
    }

    private func expect(_ index: Int, of last: Int, in host: ReaderWindow) throws {
        guard host.find.result.stringValue == "\(index) of \(last)",
              host.text.selectedText?.lowercased() == "navigation",
              host.window.firstResponder === host.find.field.currentEditor() else {
            throw Failure("Expected match \(index) of \(last)")
        }
    }

    private func followZoomedLink(_ host: ReaderWindow) async throws {
        let page = host.page
        for _ in 0..<3 { try ShortcutChecks.press("+", 24, shift: true) }
        let before = try Self.pixels(page)
        try Self.key(host.window, 48, "\t")
        let frame = try page.snapshot()
        guard abs(frame.zoom - 1.3) < 0.001, frame.focus == 0,
              let run = frame.scene.runs.first(where: { $0.link == 0 }) else {
            throw Failure("Tab missed the first link after zoom")
        }
        let after = try Self.pixels(page)
        // Focus must be drawn at the zoomed link and nowhere above it.
        let changed = Self.changedRows(before, after)
        let link = frame.viewRect(run.bounds)
        let scale = Double(after.pixelsHigh) / page.bounds.height
        guard let top = changed.first, let bottom = changed.last,
              Double(top) / scale > link.minY - 8, Double(top) / scale < link.maxY,
              Double(bottom) / scale > link.minY else {
            throw Failure("Focus is not visible at the zoomed link")
        }
        try Self.key(host.window, 36, "\r")
        await page.settle()
        guard try page.snapshot().url == LibraryChecks.guide else {
            throw Failure("Return missed the zoomed link")
        }
        try ShortcutChecks.press("0", 29)
        host.goBack()
        await page.settle()
        try ShortcutChecks.press("0", 29)
        guard try page.snapshot().zoom == 1 else { throw Failure("Zoom did not reset") }
    }

    static func key(_ window: NSWindow, _ code: UInt16, _ text: String) throws {
        guard let event = NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0,
            windowNumber: window.windowNumber, context: nil, characters: text,
            charactersIgnoringModifiers: text, isARepeat: false, keyCode: code
        ) else { throw Failure("Could not create a key event") }
        window.sendEvent(event)
    }

    static func pixels(_ view: NSView) throws -> NSBitmapImageRep {
        guard let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds) else {
            throw Failure("Could not capture the page")
        }
        view.cacheDisplay(in: view.bounds, to: bitmap)
        return bitmap
    }

    private static func changedRows(_ old: NSBitmapImageRep, _ new: NSBitmapImageRep) -> [Int] {
        guard old.bytesPerRow == new.bytesPerRow, old.pixelsHigh == new.pixelsHigh,
              let a = old.bitmapData, let b = new.bitmapData else { return [] }
        return (0..<new.pixelsHigh).filter { row in
            memcmp(a + row * new.bytesPerRow, b + row * new.bytesPerRow, new.pixelsWide * 4) != 0
        }
    }
}
