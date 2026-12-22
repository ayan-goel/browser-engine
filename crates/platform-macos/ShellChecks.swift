import AppKit

@MainActor
enum ShellChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() async throws {
        // Use unordered windows so checks neither activate the app nor change desktop focus.
        let normal = ReaderWindow()
        let other = ReaderWindow(privateMode: true)
        let first = normal.page
        first.send("zoom-in")
        first.send("scroll", 120)
        let original = try first.snapshot()
        normal.newTab()
        let second = normal.page
        second.send("next")
        second.send("activate")
        await second.settle()
        let guide = try second.snapshot()
        guard second !== first, guide.url != original.url, guide.zoom == 1,
              normal.back.isEnabled, normal.window.firstResponder === second,
              try other.page.snapshot().url == original.url, !other.back.isEnabled,
              other.window.title.contains("Private") else {
            throw Failure("A new tab or window shared its page, controls or focus")
        }

        first.send("scroll", 10)
        guard normal.window.title == guide.title, normal.window.firstResponder === second,
              normal.back.isEnabled, first.window == nil else {
            throw Failure("A detached page updated the selected tab")
        }
        normal.selectRelative(-1)
        let restored = try normal.page.snapshot()
        guard normal.page === first, restored.zoom == original.zoom,
              restored.scroll > original.scroll, !normal.back.isEnabled else {
            throw Failure("Tab switch lost the original viewport")
        }
        normal.selectRelative(1)
        normal.closeTab()
        guard normal.canReopen, normal.page === first else {
            throw Failure("Close did not select the remaining tab")
        }
        normal.reopenTab()
        guard !normal.canReopen, try normal.page.snapshot().url == guide.url,
              normal.back.isEnabled else { throw Failure("Normal tab did not reopen") }
        normal.page.send("next")
        normal.page.send("activate")
        await normal.page.settle()
        guard try normal.page.snapshot().url.contains("#") else {
            throw Failure("Expected a fragment before closing")
        }
        normal.goBack()
        await normal.page.settle()
        normal.closeTab()
        guard !normal.canReopen else { throw Failure("Reopened a tab containing fragment history") }

        normal.newTab()
        normal.page.open("fixture://reader/index.html#navigation")
        guard try normal.page.snapshot().url.hasSuffix("#navigation") else {
            throw Failure("Missing address fragment")
        }
        normal.closeTab()
        guard !normal.canReopen else { throw Failure("Reopened a fragment") }

        weak var closed: ReaderPage?
        autoreleasepool {
            other.newTab()
            closed = other.page
            other.closeTab()
        }
        other.reopenTab()
        guard closed == nil, other.tabCount == 1, !other.canReopen else {
            throw Failure("Private window retained a closed tab")
        }
        var didClose = false
        other.onClose = { didClose = true }
        other.closeTab()
        guard didClose, other.tabCount == 0 else { throw Failure("Last tab left a window open") }
        for _ in 0..<8 { normal.newTab() }
        normal.window.contentView?.layoutSubtreeIfNeeded()
        guard let chrome = normal.window.contentView?.subviews.first,
              let strip = chrome.subviews.compactMap({ $0 as? TabStrip }).first,
              let scroll = strip.arrangedSubviews.first as? NSScrollView,
              let buttons = scroll.documentView as? NSStackView,
              let last = buttons.arrangedSubviews.last as? NSButton,
              last.state == .on, !last.visibleRect.isEmpty,
              last.accessibilityLabel()?.contains("Reading the web") == true else {
            throw Failure("Selected tab is inaccessible after overflow")
        }
        try await checkAddress(normal)
        normal.window.close()
        print("Shell checks passed.")
    }

    private static func checkAddress(_ host: ReaderWindow) async throws {
        let start = try host.page.snapshot().url
        let guide = "fixture://reader/guide.html"
        host.editAddress()
        guard let editor = host.location.currentEditor() as? NSTextView else {
            throw Failure("Address field did not take focus")
        }
        editor.insertText(guide, replacementRange: editor.selectedRange())
        host.page.send("zoom-in")
        guard editor.string == guide else { throw Failure("Reflow replaced a draft") }
        host.newTab()
        host.editAddress()
        guard host.location.stringValue == start else { throw Failure("Draft leaked between tabs") }
        host.previousTab()
        guard host.location.stringValue == start else { throw Failure("Draft spoofed a commit") }
        host.editAddress()
        guard host.location.stringValue == guide else { throw Failure("Tab lost its draft") }
        host.location.currentEditor()?.doCommand(by: #selector(NSResponder.cancelOperation(_:)))
        host.editAddress()
        guard host.location.stringValue == start else { throw Failure("Escape retained a draft") }
        guard let address = host.location.currentEditor() as? NSTextView else {
            throw Failure("Missing address editor")
        }
        address.insertText(guide, replacementRange: address.selectedRange())
        address.insertNewline(nil)
        await host.page.settle()
        guard try host.page.snapshot().url == guide, host.window.firstResponder === host.page else {
            throw Failure("Bundled address was not committed")
        }
        host.goBack()
        await host.page.settle()
        host.location.stringValue = "https://example.invalid/"
        host.submitAddress()
        host.window.contentView?.layoutSubtreeIfNeeded()
        guard host.visibleIssue != nil, host.location.stringValue == start,
              try host.page.snapshot().url == start, host.forward.isEnabled else {
            throw Failure("Denied address changed the commit or lost forward history")
        }
    }
}
