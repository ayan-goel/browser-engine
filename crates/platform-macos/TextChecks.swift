import AppKit

@MainActor
enum TextChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() async throws {
        let host = ReaderWindow()
        defer { host.window.close() }
        let page = host.page
        let text = host.text
        let start = try page.snapshot()
        try await checkDrag(host)
        host.showFind()
        host.window.contentView?.layoutSubtreeIfNeeded()
        host.find.field.stringValue = "navigation"
        host.findNext()
        let first = text.selection
        guard text.selectedText?.lowercased() == "navigation", first != nil,
              try page.snapshot().scroll > 0 else {
            throw Failure("Find did not select and reveal a match")
        }
        host.findNext()
        guard text.selection != first else { throw Failure("Find did not advance") }
        let ordinal = host.find.result.stringValue
        host.larger()
        guard text.selectedText?.lowercased() == "navigation",
              host.find.result.stringValue == ordinal else {
            throw Failure("Zoom lost the active Find result")
        }
        host.actualSize()
        host.findPrevious()
        guard text.selection == first else { throw Failure("Reverse find did not return") }
        host.find.field.stringValue = "absent-123"
        host.findNext()
        guard text.selection == nil, host.find.result.stringValue == "No matches" else {
            throw Failure("Missing text left a stale match")
        }
        host.find.field.stringValue = "the"
        host.findNext()
        host.refresh()
        await page.settle()
        guard text.selection == nil else { throw Failure("Reload kept a stale match") }
        host.dismissFind()
        host.selectAll(nil)
        host.goHome()
        guard text.selection == nil else { throw Failure("Home kept a stale selection") }
        host.selectAll(nil)
        guard let all = text.selectedText, all.contains("Reading the web"),
              !all.contains("unrendered-script-marker") else {
            throw Failure("Select All exposed hidden content or lost visible text")
        }
        // Never replace the user's clipboard in a self-test.
        let board = NSPasteboard.withUniqueName()
        defer { board.releaseGlobally() }
        text.copySelection(to: board)
        guard board.string(forType: .string) == all else { throw Failure("Copy changed the text") }

        guard let elements = page.accessibilityChildren() as? [NSAccessibilityElement],
              let link = elements.first(where: { $0.accessibilityRole() == .link }),
              link.accessibilityLabel()?.contains("Turn the page") == true,
              link.accessibilityPerformPress() else { throw Failure("Accessible link failed") }
        await page.settle()
        guard try page.snapshot().url != start.url, text.selection == nil,
              !link.accessibilityPerformPress() else {
            throw Failure("Accessible link activation or stale link rejection failed")
        }
        try await checkRestoredActions(host, oldLink: link)
        print("Text interaction checks passed.")
    }

    private static func checkRestoredActions(_ host: ReaderWindow, oldLink: NSAccessibilityElement) async throws {
        let page = host.page
        let guide = try page.snapshot()
        guard let old = guide.scene.runs.first(where: { $0.link != nil }),
              old.width(ofPrefix: 2) > 0 else { throw Failure("Missing guide prefix") }
        host.showFind()
        host.find.field.stringValue = "leading"
        host.findNext()
        guard host.text.selectedText == "leading" else { throw Failure("Guide search failed") }
        host.goBack()
        await page.settle()
        // The same URL and geometry can return. Neither makes the prior
        // generation's measurement callback or action current again.
        guard try page.snapshot().url == LibraryChecks.home, host.text.selection == nil,
              host.find.isHidden, oldLink.accessibilityFrame() == .zero,
              !oldLink.accessibilityPerformPress(), old.width(ofPrefix: 2) == 0,
              let nodes = page.accessibilityChildren() as? [NSAccessibilityElement],
              let restored = nodes.first(where: { $0.accessibilityRole() == .link }),
              restored !== oldLink, !restored.accessibilityFrame().isEmpty else {
            throw Failure("Back reused stale Find state or accessible link identity")
        }
        host.goForward()
        await page.settle()
        let next = try page.snapshot()
        guard next.url == guide.url, next.generation > guide.generation,
              !restored.accessibilityPerformPress(), old.width(ofPrefix: 2) == 0,
              next.scene.runs.first(where: { $0.link != nil })?.text == old.text else {
            throw Failure("Forward retained a previous action or lost guide text")
        }
        host.showFind()
        host.find.field.stringValue = "leading"
        host.findPrevious()
        guard host.text.selectedText == "leading" else { throw Failure("Restored reverse Find failed") }
        host.dismissFind()
        print("Restored reader actions passed.")
    }

    private static func checkDrag(_ host: ReaderWindow) async throws {
        let text = host.text
        let page = host.page
        page.send("scroll", 1)
        let frame = try page.snapshot()
        guard let run = frame.scene.runs.first(where: { $0.link == 0 }) else {
            throw Failure("Missing drag target")
        }
        let rect = frame.viewRect(run.bounds)
        func mouse(_ kind: NSEvent.EventType, _ x: CGFloat, count: Int = 1) throws -> NSEvent {
            let point = text.convert(NSPoint(x: x, y: rect.midY), to: nil)
            guard let event = NSEvent.mouseEvent(
                with: kind, location: point, modifierFlags: [], timestamp: 0,
                windowNumber: host.window.windowNumber, context: nil, eventNumber: 1,
                clickCount: count, pressure: 1
            ) else { throw Failure("Could not create pointer event") }
            return event
        }
        let center = page.convert(NSPoint(x: rect.midX, y: rect.midY), to: page.superview)
        guard page.hitTest(center) === text else { throw Failure("Selection missed the page") }
        let word = rect.minX + 2
        text.mouseDown(with: try mouse(.leftMouseDown, word, count: 2))
        text.mouseUp(with: try mouse(.leftMouseUp, word, count: 2))
        guard text.selectedText == "Turn", try page.snapshot().pending == nil else {
            throw Failure("Word selection followed a link or selected the wrong text")
        }
        text.mouseDown(with: try mouse(.leftMouseDown, rect.minX))
        text.mouseDragged(with: try mouse(.leftMouseDragged, rect.maxX))
        text.mouseUp(with: try mouse(.leftMouseUp, rect.maxX))
        guard text.selectedText == run.text, try page.snapshot().url == frame.url else {
            throw Failure("Dragging a link navigated or lost text")
        }
        // Hold actions from the displayed document across a same-URL commit.
        // Neither the mouse release nor the old accessibility node may navigate.
        host.refresh()
        guard let nodes = page.accessibilityChildren() as? [NSAccessibilityElement],
              let prior = nodes.first(where: { $0.accessibilityRole() == .link }) else {
            throw Failure("Missing link during replacement")
        }
        text.mouseDown(with: try mouse(.leftMouseDown, rect.midX))
        await page.settle()
        text.mouseUp(with: try mouse(.leftMouseUp, rect.midX))
        guard try page.snapshot().pending == nil, !prior.accessibilityPerformPress(),
              prior.accessibilityFrame() == .zero else {
            throw Failure("An old action crossed the reload commit")
        }
        text.mouseDown(with: try mouse(.leftMouseDown, rect.midX))
        text.mouseUp(with: try mouse(.leftMouseUp, rect.midX))
        await page.settle()
        guard try page.snapshot().url != frame.url else { throw Failure("Overlay blocked a click") }
        host.goBack()
        await page.settle()
    }
}
