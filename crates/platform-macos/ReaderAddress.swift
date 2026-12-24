import AppKit

extension ReaderWindow: NSTextFieldDelegate {
    func makeToolbar() -> Toolbar {
        location.target = self
        location.action = #selector(submitAddress)
        location.delegate = self
        #if LIVE_PATH
        let hint = "Enter an address"
        #else
        let hint = "Open a local page"
        #endif
        location.configure("Document address", font: Face.mono(), placeholder: hint)
        return Toolbar(owner: self)
    }

    func adaptControls() { toolbar.arrange(compact: compactChrome, canPin: fitsRail) }

    /// The address row always repeats the last commit unless it is being edited.
    func showCommittedAddress() {
        // The start page is browser content. It never borrows an address.
        let shown = currentTab.showsStart ? "" : (try? page.snapshot().url) ?? ""
        toolbar.address.show(committed: shown)
        toolbar.address.resting = currentTab.showsStart ? "magnifyingglass" : "doc.text"
        toolbar.address.setBookmark(hidden: currentTab.showsStart)
        showBookmark()
    }

    @objc func showBookmark() {
        guard tabCount > 0, let key = try? page.snapshot().url else { return }
        toolbar.address.setBookmark(saved: library?.state?.bookmarks.contains { $0.key == key } == true)
    }

    @objc func editAddress() {
        window.makeFirstResponder(location)
        if let draft = currentTab.draft { location.stringValue = draft }
        location.currentEditor()?.selectAll(nil)
    }

    @objc func submitAddress() {
        // INVARIANT: Only an explicit submission reaches the Rust resolver.
        // Leave editing first so the next snapshot always shows the committed URL.
        let address = location.currentEditor()?.string ?? location.stringValue
        currentTab.draft = nil
        focusContent()
        resetFind()
        if currentTab.showsStart { openFromStart(address) } else { page.open(address) }
    }

    func controlTextDidBeginEditing(_ notification: Notification) {
        guard let field = notification.object as? NSTextField,
              let editor = field.currentEditor() as? NSTextView else { return }
        // A draft may contain sensitive text. Never offer system corrections or completion.
        editor.isAutomaticTextCompletionEnabled = false
        editor.isAutomaticSpellingCorrectionEnabled = false
        editor.isContinuousSpellCheckingEnabled = false
        editor.isAutomaticTextReplacementEnabled = false
        editor.isAutomaticQuoteSubstitutionEnabled = false
        editor.isAutomaticDashSubstitutionEnabled = false
    }

    func controlTextDidChange(_ notification: Notification) {
        if notification.object as? NSTextField === find.field {
            text.clear()
            findNext()
            return
        }
        currentTab.draft = location.currentEditor()?.string ?? location.stringValue
    }

    func controlTextDidEndEditing(_ notification: Notification) {
        guard notification.object as? NSTextField === location else { return }
        // A suspended draft must never masquerade as the address of the current page.
        // AppKit sends end-editing before the Return action. Keep its input until submission.
        let movement = notification.userInfo?["NSTextMovement"] as? Int
        guard tabCount > 0, movement != NSTextMovement.return.rawValue else { return }
        showCommittedAddress()
    }

    func control(
        _ control: NSControl, textView: NSTextView, doCommandBy commandSelector: Selector
    ) -> Bool {
        guard commandSelector == #selector(NSResponder.cancelOperation(_:)) else { return false }
        if control === find.field { dismissFind() } else { cancelEditing() }
        return true
    }

    @objc func cancelEditing() {
        currentTab.draft = nil
        focusContent()
        showCommittedAddress()
    }
}
