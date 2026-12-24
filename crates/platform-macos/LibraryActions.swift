import AppKit

enum LibraryPrompt {
    case bookmark(String), rename(String, String), remove(String)
    case removeVisit(String)
    case clear, reset, disable, save([String])

    var title: String {
        switch self {
        case .bookmark: return "Save Bookmark"
        case .rename: return "Rename Bookmark"
        case .remove: return "Remove Bookmark"
        case .removeVisit: return "Remove from History"
        case .clear: return "Clear History"
        case .reset: return "Reset Preferences"
        case .disable: return "Stop Saving Tabs"
        case .save: return "Save This Window"
        }
    }
}

extension LibrarySheet {
    func showRows(_ state: ProfileClient.State) {
        let message: String
        switch section {
        case .bookmarks:
            message = "Use ⌘D to bookmark a bundled page."
            for (key, label) in state.bookmarks {
                let rename = bookmarkButton("Rename", .rename(key, label))
                let remove = bookmarkButton("Remove", .remove(key))
                rename.describe("Rename " + key)
                remove.describe("Remove " + key)
                let open = openButton(key)
                if state.bookmarks.count == 1 {
                    open.keyEquivalent = "\r"
                    open.keyEquivalentModifierMask = .command
                }
                content.row([content.address(key, label: label), open, rename, remove])
            }
        case .history:
            message = state.recording ? "Pages you open will appear here." : "Turn on Record history to keep future visits."
            for key in state.history {
                let remove = content.button("Remove…") { [weak self, rows = searchID] in
                    guard let self, owner?.library === store, searchID == rows else { return }
                    prompt(.removeVisit(key))
                }
                remove.describe("Remove " + key + " from history")
                // A shortcut must never guess between multiple results.
                if state.history.count == 1 {
                    remove.keyEquivalent = "R"
                    remove.keyEquivalentModifierMask = [.command, .shift]
                }
                content.row([content.address(key), openButton(key), remove])
            }
        case .tabs:
            message = state.restoring ? "Choose Save This Window to keep up to 16 tabs."
                : "Allow saving tabs to keep a window for later review."
            for (index, key) in state.tabs.enumerated() {
                content.row([content.address(key, label: "Tab \(index + 1)"), openButton(key)])
            }
        }
        let empty = section == .bookmarks ? state.bookmarks.isEmpty
            : section == .history ? state.history.isEmpty : state.tabs.isEmpty
        if empty {
            let marks: [(String, String)] = [("bookmark", "No bookmarks yet"), ("clock.arrow.circlepath", "No visits yet"),
                                             ("rectangle.on.rectangle", "No saved tabs")]
            let mark = marks[section.rawValue]
            content.empty(mark.0, content.search.stringValue.isEmpty ? mark.1 : "Nothing found")
            content.note(content.search.stringValue.isEmpty ? message : "No matches.")
        } else if section == .bookmarks && state.bookmarks.count == 1 {
            content.note("Press ⌘Return to open this bookmark in a new tab.")
        } else if section == .history && state.history.count == 1 {
            content.note("Press ⇧⌘R to review this visit for removal.")
        } else {
            content.note("Open a page in a new tab.")
        }
    }

    private func openButton(_ key: String) -> NSButton {
        let open = content.button("Open") { [weak self, rows = searchID, query = content.search.stringValue] in
            guard let self, let owner, owner.library === store, owner.tabCount > 0,
                  searchID == rows, content.search.stringValue == query, pending == nil else { return }
            guard !store.busy, revision == store.state?.revision else {
                content.note("Library is updating. Review the list before opening a page.")
                return
            }
            // Only this specific selection goes through the reader's normal
            // resolver. No saved key can replace the active tab or its draft.
            dismiss()
            owner.newDocument()
            owner.page.open(key)
        }
        open.describe("Open \(key) in a new tab")
        return open
    }

    private func bookmarkButton(_ title: String, _ intent: LibraryPrompt) -> NSButton {
        // Search can replace the list without advancing the profile revision.
        // Neither a detached row nor an out-of-date search may start an edit.
        content.button(title) { [weak self, rows = searchID, query = content.search.stringValue] in
            guard let self, owner?.library === store, searchID == rows, pending == nil,
                  query == content.search.stringValue, !store.busy, revision == store.state?.revision else { return }
            prompt(intent)
        }
    }

    func requestBookmark() {
        guard let owner, !owner.currentTab.showsStart, let frame = try? owner.page.snapshot(), frame.error == nil,
              LibraryStore.canOffer(frame.url) else {
            content.note("Open a bundled page without a fragment before bookmarking.")
            return
        }
        if let existing = store.state?.bookmarks.first(where: { $0.key == frame.url }) {
            prompt(.rename(existing.key, existing.label))
            return
        }
        prompt(.bookmark(frame.url))
    }

    func requestTabs() {
        guard let keys = owner?.savedAddresses, keys.allSatisfy(LibraryStore.canOffer) else {
            content.note("Save up to 16 bundled pages without fragments. Nothing changed.")
            return
        }
        prompt(.save(keys))
    }

    func prompt(_ intent: LibraryPrompt) {
        guard revision != nil else { return }
        pending = intent
        searchID = UUID()
        content.reset(prompt: intent.title)
        switch intent {
        case .bookmark(let key), .remove(let key):
            content.row([content.address(key)])
        case .rename(let key, let label):
            content.name.stringValue = label
            content.row([content.address(key)])
            content.row([content.namePlate])
            content.note("Use letters, numbers, spaces, hyphens or apostrophes. Limit 64 UTF-8 bytes.")
        case .removeVisit(let key):
            content.row([content.address(key)])
            content.note("Also remove matching saved tabs and recently closed tabs that include this page. Keep open tabs and bookmarks.")
        case .clear:
            content.note("Remove visits, saved tabs and recently closed tabs from all windows. Keep bookmarks and preferences.")
        case .reset:
            content.note("Turn off history and tab saving and remove saved tabs. Keep visits and bookmarks.")
        case .disable:
            content.note("This also removes all saved tabs.")
        case .save(let keys):
            content.note("Replace the saved list with these tabs. Nothing opens automatically.")
            for (i, key) in keys.enumerated() {
                content.row([content.address(key, label: "Tab \(i + 1)")])
            }
        }
        // A detached button must not approve a later prompt, even when
        // both prompts reviewed the same profile revision.
        let confirm = content.button(intent.title) { [weak self, review = searchID] in
            guard let self, searchID == review else { return }
            self.confirm()
        }
        content.confirmation(confirm)
        // Fit the reviewed address and consequences above the action.
        // Plain Return in search must never authorize a deletion.
        switch intent {
        case .bookmark, .remove, .rename:
            var height: CGFloat = 216
            if case .rename = intent { height = 292 }
            panel.setContentSize(NSSize(width: content.bounds.width, height: height))
        case .removeVisit:
            confirm.hasDestructiveAction = true
            confirm.keyEquivalent = "\r"
            confirm.keyEquivalentModifierMask = .command
            panel.setContentSize(NSSize(width: content.bounds.width, height: 256))
        case .clear, .reset, .disable:
            confirm.hasDestructiveAction = true
            panel.setContentSize(NSSize(width: content.bounds.width, height: 196))
        default: break
        }
        if case .rename = intent {
            panel.makeFirstResponder(content.name)
            content.name.currentEditor()?.selectAll(nil)
        } else { panel.makeFirstResponder(nil) }
    }

    func confirm() {
        guard owner?.library === store else { return }
        switch pending {
        case .bookmark(let key):
            guard let frame = try? owner?.page.snapshot(), frame.url == key, frame.error == nil else {
                content.note("The page changed. Cancel and review the address again.")
                return
            }
            apply(.confirm(key))
        case .rename(let key, _):
            let name = content.name.stringValue
            guard !name.isEmpty, name.utf8.count <= 64,
                  name == name.trimmingCharacters(in: .whitespacesAndNewlines),
                  name.unicodeScalars.allSatisfy({ CharacterSet.alphanumerics.contains($0)
                      || " -'".unicodeScalars.contains($0) }) else {
                content.note("Invalid name. Use 1–64 UTF-8 bytes with no outer spaces or URL punctuation.")
                return
            }
            apply(.rename(key, name))
        case .remove(let key): apply(.remove(key))
        case .removeVisit(let key):
            guard owner?.library === store else { return }
            apply(.removeVisit(key))
        case .clear: apply(.clearHistory)
        case .reset: apply(.clearPreferences)
        case .disable: apply(.restore(false))
        case .save(let keys):
            guard owner?.savedAddresses == keys else {
                content.note("Tabs changed. Cancel and review them again.")
                return
            }
            apply(.tabs(keys))
        case nil: break
        }
    }

    func apply(_ edit: ProfileClient.Edit) {
        guard let revision, store.apply(edit, at: revision) else {
            display()
            content.note("Library changed or is busy. Review the list before trying again.")
            return
        }
        pending = nil
        searchID = UUID()
        content.search.stringValue = ""
        content.reset(settings ? "Settings" : "Library")
        content.note("Saving…")
    }
}

extension ProfileClient.Failure {
    var libraryMessage: String {
        switch self {
        case .damaged, .version: return "This library is damaged or uses an unsupported version. It was left untouched."
        case .stale: return "Another window changed the library. Reload and review before trying again."
        case .durabilityUnknown: return "The save could not be verified. Reload before editing."
        case .invalid, .limit: return "Invalid name or address. Reload and check the entry."
        default: return "Library unavailable. Reload to check the latest saved records."
        }
    }
}
