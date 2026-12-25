import AppKit

extension ReaderWindow: NSTextFieldDelegate {
    func makeToolbar() -> Toolbar {
        location.target = self
        location.action = #selector(submitAddress)
        location.delegate = self
        location.configure("Document address", font: Face.text(), placeholder: "Address or page name")
        return Toolbar(owner: self)
    }

    func adaptControls() {
        toolbar.arrange(compact: compactChrome, canPin: fitsRail, center: window.buttonCenter)
        find.arrange(compact: compactChrome)
        issue.indent = compactChrome ? 20 : Toolbar.indent
        matches.place()
    }

    /// The address row always repeats the last commit unless it is being edited.
    func showCommittedAddress() {
        // The start page is browser content. It never borrows an address.
        let shown = currentTab.showsStart ? "" : (try? page.snapshot().url) ?? ""
        toolbar.address.show(committed: shown)
        showBookmark()
    }

    @objc func showBookmark() {
        guard tabCount > 0, let key = try? page.snapshot().url else { return }
        let saved = library?.state?.bookmarks.contains { $0.key == key } == true
        toolbar.setBookmark(saved: saved && !currentTab.showsStart)
        toolbar.bookmark?.isEnabled = !currentTab.showsStart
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
        matches.dismiss()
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
        let draft = location.currentEditor()?.string ?? location.stringValue
        currentTab.draft = draft
        matches.show(draft)
    }

    func controlTextDidEndEditing(_ notification: Notification) {
        guard notification.object as? NSTextField === location else { return }
        // A suspended draft must never masquerade as the address of the current page.
        // AppKit sends end-editing before the Return action. Keep its input until submission.
        let movement = notification.userInfo?["NSTextMovement"] as? Int
        guard tabCount > 0, movement != NSTextMovement.return.rawValue else { return }
        showCommittedAddress()
        // Focus is still moving. It may be entering the list below the field.
        DispatchQueue.main.async { [weak self] in self?.matches.settle() }
    }

    func control(
        _ control: NSControl, textView: NSTextView, doCommandBy commandSelector: Selector
    ) -> Bool {
        if control === location, commandSelector == #selector(NSResponder.moveDown(_:)) { return matches.enter() }
        guard commandSelector == #selector(NSResponder.cancelOperation(_:)) else { return false }
        if control === find.field { dismissFind() } else { cancelEditing() }
        return true
    }

    @objc func cancelEditing() {
        currentTab.draft = nil
        matches.dismiss()
        focusContent()
        showCommittedAddress()
    }
}
