import AppKit

extension ReaderWindow: NSTextFieldDelegate {
    func makeToolbar() -> NSStackView {
        let home = button("house", "Home", #selector(goHome))
        let reload = button("arrow.clockwise", "Reload", #selector(refresh))
        location.target = self
        location.action = #selector(submitAddress)
        location.delegate = self
        location.cell?.sendsActionOnEndEditing = false
        location.usesSingleLineMode = true
        location.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        location.textColor = .secondaryLabelColor
        // Preserve the scheme and host when a narrow field cannot show
        // the entire path. Editing still exposes the full value.
        location.lineBreakMode = .byTruncatingTail
        location.setAccessibilityLabel("Document address")
        location.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        location.setContentHuggingPriority(.defaultLow, for: .horizontal)

        let engine = NSTextField(labelWithString: privateMode ? "Private · Offline" : "Rust · Offline")
        engine.font = .systemFont(ofSize: 12, weight: .semibold)
        engine.textColor = .systemTeal
        engine.setContentHuggingPriority(.required, for: .horizontal)
        let bar = NSStackView(views: [back, forward, home, location, reload, engine])
        bar.distribution = .fill
        bar.edgeInsets = NSEdgeInsets(top: 0, left: 14, bottom: 0, right: 18)
        bar.spacing = 6
        bar.setCustomSpacing(8, after: home)
        bar.setCustomSpacing(8, after: reload)
        return bar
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
        window.makeFirstResponder(page)
        resetFind()
        page.open(address)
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
        location.stringValue = (try? page.snapshot().url) ?? ""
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
        window.makeFirstResponder(page)
        location.stringValue = (try? page.snapshot().url) ?? ""
    }
}
