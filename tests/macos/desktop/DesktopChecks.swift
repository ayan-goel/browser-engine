import AppKit

@MainActor
struct DesktopChecks {
    typealias Failure = ReaderChecks.Failure
    let root: URL
    let mode: String

    func run() async throws {
        switch mode {
        case "--rehearse":
            try DisplayChecks.rehearse()
            try await everything()
        case "--desktop", "--attended":
            DesktopGuard.begin(attended: mode == "--attended")
            let previous = NSWorkspace.shared.frontmostApplication
            defer { previous?.activate() }
            try await everything()
        case "--displays", "--move":
            DesktopGuard.begin(attended: true)
            let previous = NSWorkspace.shared.frontmostApplication
            defer { previous?.activate() }
            try await DisplayChecks(focus: Self.focus).run(allowEqual: mode == "--move")
        case "--hold":
            DesktopGuard.begin(attended: true)
            try await hold()
        default: throw Failure("Unknown desktop check")
        }
    }

    private func everything() async throws {
        try await FocusChecks(focus: Self.focus).run()
        let library = try await openLibrary()
        try await presentLibrary(library)
        if mode == "--desktop" || mode == "--attended" {
            try await copyAndPaste()
        } else {
            try Clipboard.rehearse()
        }
    }

    /// Give a window real key status, or the simulated one when rehearsing.
    static func focus(_ window: NSWindow) async throws {
        DesktopGuard.check()
        if let test = NSApp as? ShellTestApplication, selfTest {
            test.testWindow = window
            return
        }
        NSApp.activate()
        window.makeKeyAndOrderFront(nil)
        try await until("a visible key window") {
            NSApp.keyWindow === window && window.isKeyWindow && window.isVisible
                && window.occlusionState.contains(.visible)
        }
    }

    static func until(_ name: String, _ ready: () -> Bool) async throws {
        for _ in 0..<400 {
            if ready() { return }
            try await Task.sleep(for: .milliseconds(5))
        }
        throw Failure("Timed out waiting for \(name)")
    }

    private func openLibrary() async throws -> LibraryStore {
        let profile = try LibraryStore.profileDirectory(in: root)
        let store = LibraryStore { profile }
        await LibraryChecks.waitForWrites(store)
        guard store.state != nil else { throw Failure("Temporary Library did not open") }
        return store
    }

    private func presentLibrary(_ store: LibraryStore) async throws {
        let host = ReaderWindow(library: store)
        defer { host.window.close() }
        try await Self.focus(host.window)
        try ShortcutChecks.press("L", 37, shift: true)
        guard let sheet = host.librarySheet else { throw Failure("Library did not open") }
        if !selfTest {
            try await Self.until("a visible Library sheet") {
                host.window.attachedSheet === sheet.panel && NSApp.keyWindow === sheet.panel
                    && sheet.panel.occlusionState.contains(.visible)
            }
            guard host.window.frame.contains(NSPoint(x: sheet.panel.frame.midX, y: sheet.panel.frame.midY)) else {
                throw Failure("Library sheet is away from its window")
            }
        }
        guard (sheet.panel.firstResponder as? NSTextView)?.delegate === sheet.content.search else {
            throw Failure("Library did not focus its search field")
        }
        try FocusChecks.key(sheet.panel, 53, "\u{1b}")
        guard host.librarySheet == nil else { throw Failure("Escape did not close Library") }
        if !selfTest { try await Self.until("focus to return") { NSApp.keyWindow === host.window } }

        try ShortcutChecks.press("d", 2)
        guard let bookmark = host.librarySheet, case .bookmark(LibraryChecks.home) = bookmark.pending else {
            throw Failure("Bookmark did not ask for confirmation")
        }
        try Self.click("Save Bookmark", in: bookmark.content)
        await LibraryChecks.waitForWrites(store)
        guard store.state?.bookmarks.count == 1 else { throw Failure("Visible bookmark was not saved") }
        bookmark.dismiss()
        print("Library presentation passed.")
    }

    static func click(_ title: String, in view: NSView) throws {
        func find(_ view: NSView) -> NSButton? {
            if let button = view as? NSButton, button.title == title, button.isEnabled,
               !button.isHiddenOrHasHiddenAncestor { return button }
            return view.subviews.lazy.compactMap(find).first
        }
        guard let button = find(view) else { throw Failure("Missing button \(title)") }
        button.performClick(nil)
    }

    /// Only the visible, guarded mode reaches the general pasteboard.
    private func copyAndPaste() async throws {
        let host = ReaderWindow()
        defer { host.window.close() }
        try await Self.focus(host.window)
        try ShortcutChecks.press("a", 0)
        guard let copied = host.text.selectedText else { throw Failure("Nothing selected") }
        DesktopGuard.check()
        let board = NSPasteboard.general
        guard let original = Clipboard(board) else {
            print("Skipped clipboard check. The pasteboard could not be preserved.")
            return
        }
        let address = try host.page.snapshot().url
        DesktopGuard.check()
        guard original.unchanged else { throw Failure("Clipboard changed before copy") }
        try ShortcutChecks.press("c", 8)
        let copy = board.changeCount
        guard !original.unchanged, board.string(forType: .string) == copied else {
            throw Failure("Copy missed the clipboard")
        }
        do {
            try ShortcutChecks.press("l", 37)
            guard board.changeCount == copy else { throw Failure("Clipboard changed before paste") }
            try ShortcutChecks.press("v", 9)
            guard let editor = host.location.currentEditor() as? NSTextView, editor.string == copied else {
                throw Failure("Paste did not reach the address field")
            }
            editor.doCommand(by: #selector(NSResponder.cancelOperation(_:)))
            guard host.location.stringValue == address, try host.page.snapshot().url == address,
                  host.currentTab.draft == nil else { throw Failure("Escape kept pasted text") }
        } catch {
            try original.restore(after: copy)
            throw error
        }
        try original.restore(after: copy)
        print("Copy and paste passed.")
    }

    /// Leave two windows open for an external accessibility client.
    private func hold() async throws {
        guard let seconds = CommandLine.arguments.dropFirst(2).first.flatMap(Int.init),
              (1...600).contains(seconds) else { throw Failure("Hold between 1 and 600 seconds") }
        ReaderApp.library = try await openLibrary()
        ReaderApp.show(ReaderWindow(library: ReaderApp.library))
        ReaderApp.show(ReaderWindow(privateMode: true))
        try await Task.sleep(for: .seconds(seconds))
    }
}
