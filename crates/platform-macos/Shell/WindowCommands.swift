import AppKit
import WebKit

extension BrowserWindow: NSTextFieldDelegate {
    func configureCommands() {
        chrome.address.delegate = self
        chrome.address.target = self
        chrome.address.action = #selector(submit)
        chrome.find.onDismiss = { [weak self] in self?.focusPage() }
        chrome.onClose = { [weak self] in self?.closeTab(at: $0) }
        chrome.onSelect = { [weak self] in self?.select($0) }
        for (button, selector) in [
            (chrome.add, #selector(addTab)),
            (chrome.back, #selector(back)), (chrome.forward, #selector(forward)),
            (chrome.refresh, #selector(reloadOrStop)),
        ] {
            button.target = self
            button.action = selector
        }
    }

    @objc private func addTab() { newTab() }
    @objc private func back() { current?.back() }
    @objc private func forward() { current?.forward() }

    @objc private func reloadOrStop() {
        guard let current else { return }
        if current.loading { current.stop() } else { current.reload() }
    }

    @objc private func submit() {
        guard let current else { return }
        let input = chrome.address.stringValue
        drafts.removeValue(forKey: ObjectIdentifier(current))
        current.submit(input, provider: provider)
        focusPage()
    }

    func focusAddress() {
        // Asking the field itself to reselect can end and restart editing,
        // which would discard the draft just restored from a background tab.
        if chrome.address.currentEditor() == nil { window.makeFirstResponder(chrome.address) }
        chrome.address.currentEditor()?.selectAll(nil)
    }

    func focusPage() {
        guard let current else { return }
        window.makeFirstResponder(current.webView.superview == nil ? nil : current.webView)
    }

    func controlTextDidChange(_ obj: Notification) {
        guard let current else { return }
        drafts[ObjectIdentifier(current)] = chrome.address.stringValue
    }

    func controlTextDidEndEditing(_ obj: Notification) {
        // A preserved tab edit is private to its field editor. After focus leaves
        // for page content, the trusted location must show the committed origin.
        guard !switching, let current else { return }
        drafts.removeValue(forKey: ObjectIdentifier(current))
        refresh()
    }

    func control(_ control: NSControl, textView: NSTextView, doCommandBy selector: Selector) -> Bool {
        if selector == #selector(NSResponder.insertNewline(_:)) {
            submit()
            return true
        }
        guard selector == #selector(NSResponder.cancelOperation(_:)) else { return false }
        escape()
        return true
    }

    func escape() {
        guard let current else { return }
        if chrome.address.currentEditor() != nil {
            drafts.removeValue(forKey: ObjectIdentifier(current))
            refresh()
            focusPage()
        } else if !chrome.find.isHidden {
            toggleFind()
        } else {
            current.stop()
        }
    }

    func toggleFind() {
        guard let current else { return }
        if chrome.find.isHidden {
            chrome.find.open(current.webView)
        } else {
            chrome.find.clear()
            focusPage()
        }
    }

    func zoom(_ delta: Double) {
        guard let page = current?.webView else { return }
        // Keep both tiny and oversized pages recoverable through keyboard input.
        page.pageZoom = delta == 0 ? 1 : min(5, max(0.25, page.pageZoom + delta))
        onChange?()
    }
}
