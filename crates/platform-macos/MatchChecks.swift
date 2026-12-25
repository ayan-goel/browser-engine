import AppKit

/// Pages offered under the address while a draft is being typed.
@MainActor
enum MatchChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() async throws {
        let records = try await ChromeCapture.Records()
        defer { records.remove() }
        let host = ReaderWindow(library: records.store)
        defer { host.window.close() }
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        try await checkList(host)
        try await checkReturn(host)
        let named = [(key: LibraryChecks.color, label: "Trip")]
        guard MatchList.find("trip", bookmarks: named).map(\.address) == [LibraryChecks.color],
              MatchList.find("pixel", bookmarks: named).map(\.name) == ["Trip"],
              MatchList.find("  ", bookmarks: named).isEmpty, MatchList.find("trip", bookmarks: []).isEmpty,
              MatchList.find(String(repeating: "e", count: 129), bookmarks: named).isEmpty else {
            throw Failure("Matches are wrong or unbounded")
        }
        print("Address match checks passed.")
    }

    private static func type(_ host: ReaderWindow, _ text: String) throws -> NSTextView {
        host.editAddress()
        guard let editor = host.location.currentEditor() as? NSTextView else { throw Failure("Missing address editor") }
        editor.insertText(text, replacementRange: NSRange(location: 0, length: editor.string.utf16.count))
        host.window.contentView?.layoutSubtreeIfNeeded()
        return editor
    }

    private static func checkList(_ host: ReaderWindow) async throws {
        host.page.open(LibraryChecks.guide)
        await host.page.settle()
        let page = host.page.frame
        let editor = try type(host, "the")
        guard !host.matches.isHidden, host.matches.rows.map(\.address) == [LibraryChecks.home, LibraryChecks.guide, LibraryChecks.color],
              host.matches.rows.allSatisfy({ $0.frame.height >= 44 }), host.page.frame == page else {
            throw Failure("Matches are missing or moved the page")
        }
        try await ChromeCapture.pictures(host)
        for dark in [false, true] { try ChromeCapture.save(host, "matches", width: 1052, height: 781, dark: dark) }
        try ChromeCapture.save(host, "matches-compact", width: 440, height: 744)
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        editor.doCommand(by: #selector(NSResponder.moveDown(_:)))
        await Task.yield()
        guard host.window.firstResponder === host.matches.rows.first, host.location.stringValue == LibraryChecks.guide,
              host.currentTab.draft == "the" else { throw Failure("Down did not enter the list or lost the draft") }
        // Escape goes back to the same draft. A second one leaves editing.
        try FocusChecks.key(host.window, 53, "\u{1b}")
        guard host.location.currentEditor()?.string == "the" else { throw Failure("Escape lost the draft") }
        host.cancelEditing()
        guard host.matches.isHidden, host.location.stringValue == LibraryChecks.guide else { throw Failure("Matches outlived editing") }
    }

    private static func checkReturn(_ host: ReaderWindow) async throws {
        // Return submits the typed text, never the first match.
        let editor = try type(host, "the")
        editor.insertNewline(nil)
        await host.page.settle()
        host.window.contentView?.layoutSubtreeIfNeeded()
        guard host.visibleIssue != nil, try host.page.snapshot().url == LibraryChecks.guide, host.matches.isHidden else {
            throw Failure("Return opened a match that was not chosen")
        }
        _ = try type(host, "pixel")
        let row = host.matches.rows.first
        row?.performClick(nil)
        await host.page.settle()
        guard try host.page.snapshot().url == LibraryChecks.color, host.currentTab.draft == nil else {
            throw Failure("Chosen match did not open")
        }
        // The same retained row can no longer navigate.
        host.page.open(LibraryChecks.guide)
        await host.page.settle()
        row?.performClick(nil)
        guard try host.page.snapshot().pending == nil else { throw Failure("Retired match navigated") }
    }
}
