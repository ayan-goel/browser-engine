import AppKit

extension LibraryControlChecks {
    static func checkHistory(in parent: URL) async throws {
        guard let app = NSApp as? ShellTestApplication else { throw Failure("Missing keyboard host") }
        let previous = app.testWindow
        defer { app.testWindow = previous }
        for width in [440, 520] {
            let store = try await LibraryChecks.seededLibrary(in: parent, name: "history-\(width)")
            let window = ReaderWindow(library: store)
            defer { window.window.close() }
            window.window.setContentSize(NSSize(width: width, height: 460))
            app.testWindow = window.window
            try ShortcutChecks.press("L", 37, shift: true)
            guard let sheet = window.librarySheet, let initial = store.state else {
                throw Failure("Missing history sheet")
            }
            app.testWindow = sheet.panel
            try key(sheet, "2", 19, .command)
            guard sheet.section == .history, sheet.content.search.currentEditor() != nil else {
                throw Failure("History shortcut missed search")
            }
            let name = "remove-\(width)"
            try review(sheet, name)
            guard buttons(sheet.content, "Remove…").count == 3 else {
                throw Failure("Missing per-visit action")
            }
            try key(sheet, "R", 15, [.command, .shift], required: false)
            guard sheet.pending == nil else { throw Failure("Ambiguous history shortcut") }
            try click(sheet, "Remove…", index: 1)
            try key(sheet, "\r", 36, [], required: false)
            guard case .removeVisit(guide) = sheet.pending, !store.busy else {
                throw Failure("Return confirmed or changed the selected visit")
            }
            try review(sheet, name + "-confirm")
            guard sheet.content.status.stringValue.contains("recently closed tabs"),
                  sheet.content.status.visibleRect.height >= 30 else {
                throw Failure("Unclear history consequence")
            }
            guard let oldConfirm = buttons(sheet.content, "Remove from History").first else {
                throw Failure("Missing confirmation")
            }
            try key(sheet, "\u{1b}", 53, [])
            guard sheet.pending == nil, store.state?.revision == initial.revision, !store.busy else {
                throw Failure("Cancel removed a visit")
            }
            try await search(sheet, "GUIDE", hits: 1)
            try key(sheet, "R", 15, [.command, .shift])
            guard store.apply(.history(false), at: initial.revision) else {
                throw Failure("Missing competing preference change")
            }
            await LibraryChecks.waitForWrites(store)
            try review(sheet, name + "-stale")
            guard buttons(sheet.content, "Remove from History").first?.isEnabled == false else {
                throw Failure("Stale confirmation remained enabled")
            }
            // A delayed action must fail even if it bypasses disabled UI.
            sheet.confirm()
            guard !store.busy, store.state?.history == initial.history,
                  store.state?.tabs == initial.tabs else { throw Failure("Stale prompt removed a visit") }
            // Refusal refreshes the active filter. Fence that read before
            // inspecting the refreshed row, without sending another query.
            await withCheckedContinuation { continuation in
                store.search("") { _ in continuation.resume() }
            }
            guard buttons(sheet.content, "Remove…").first?.cell?.accessibilityLabel()?.contains(guide) == true else {
                throw Failure("Missing exact key on history action")
            }
            try key(sheet, "R", 15, [.command, .shift])
            try key(sheet, "\r", 36, .command)
            await LibraryChecks.waitForWrites(store)
            guard let saved = store.state, saved.history == [color, home],
                  saved.tabs == [home, color, home], saved.bookmarks.first?.key == guide,
                  saved.restoring, !saved.recording, saved.revision == initial.revision + 2 else {
                throw Failure("Keyboard removal changed unrelated data")
            }
            try await search(sheet, "guide", hits: 0)
            try review(sheet, name + "-empty")
            guard buttons(sheet.content, "Remove…").isEmpty else { throw Failure("Stale removal action") }
            try await search(sheet, "", hits: 2)
            try click(sheet, "Remove…")
            // A detached control cannot authorize a different review.
            oldConfirm.sendAction(oldConfirm.action, to: oldConfirm.target)
            guard !store.busy, case .removeVisit(color) = sheet.pending else {
                throw Failure("Canceled control confirmed a newer visit")
            }
            try click(sheet, "Remove from History")
            await LibraryChecks.waitForWrites(store)
            guard store.state?.history == [home], store.state?.tabs == [home, home] else {
                throw Failure("Pointer confirmation missed the selected key")
            }
            try click(sheet, "Remove…")
            sheet.dismiss()
            sheet.confirm()
            guard !store.busy, store.state?.history == [home] else {
                throw Failure("Dismissed sheet removed a visit")
            }
        }
        print("History controls passed.")
    }

    private static func key(_ sheet: LibrarySheet, _ text: String, _ code: UInt16,
                            _ flags: NSEvent.ModifierFlags, required: Bool = true) throws {
        guard let event = NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: flags, timestamp: 0,
            windowNumber: sheet.panel.windowNumber, context: nil, characters: text,
            charactersIgnoringModifiers: text, isARepeat: false, keyCode: code
        ) else { throw Failure("Cannot form Library key event") }
        if !sheet.panel.performKeyEquivalent(with: event), required {
            throw Failure("History shortcut rejected at key code \(code)")
        }
    }

    private static func review(_ sheet: LibrarySheet, _ name: String) throws {
        for (style, suffix) in [(NSAppearance.Name.aqua, "light"), (.darkAqua, "dark")] {
            try capture(sheet, name + "-" + suffix, style)
            for title in ["Remove…", "Remove from History", "Cancel"] {
                for button in buttons(sheet.content, title) {
                    guard button.visibleRect.width > 0, button.visibleRect.width >= button.bounds.width - 1,
                          button.visibleRect.height >= button.bounds.height - 1 else {
                        throw Failure("Clipped history action in \(name)")
                    }
                }
            }
        }
    }
}
