import AppKit
import WebKit

final class PageFind: NSStackView, NSTextFieldDelegate {
    private let input = NSTextField()
    private let status = NSTextField(labelWithString: "")
    private weak var page: WKWebView?
    private var pending: UUID?
    private(set) var matchFound: Bool?
    private lazy var barHeight = heightAnchor.constraint(equalToConstant: 0)
    var onDismiss: (() -> Void)?

    override init(frame frameRect: NSRect) {
        super.init(frame: frameRect)
        isHidden = true
        clipsToBounds = true
        barHeight.isActive = true
        alignment = .centerY
        spacing = 8
        edgeInsets = NSEdgeInsets(top: 0, left: 16, bottom: 0, right: 16)
        input.placeholderString = "Find on page"
        input.setAccessibilityLabel("Find on page")
        input.delegate = self
        input.target = self
        input.action = #selector(next)
        input.widthAnchor.constraint(equalToConstant: 230).isActive = true
        status.textColor = .secondaryLabelColor
        for view in [input, command("Previous", #selector(previous)), command("Next", #selector(next)),
                     command("Done", #selector(dismiss)), status] {
            addArrangedSubview(view)
        }
    }

    required init?(coder: NSCoder) { nil }

    private func command(_ title: String, _ action: Selector) -> NSButton {
        NSButton(title: title, target: self, action: action)
    }

    func open(_ view: WKWebView) {
        page = view
        isHidden = false
        barHeight.constant = 42
        window?.makeFirstResponder(input)
        input.selectText(nil)
    }

    func clear() {
        // Invalidate asynchronous matches before detaching the old document.
        // Otherwise an old completion could report a match in the new tab.
        pending = nil
        matchFound = nil
        if !input.stringValue.isEmpty { page?.find("", configuration: WKFindConfiguration()) { _ in } }
        page = nil
        input.stringValue = ""
        status.stringValue = ""
        isHidden = true
        barHeight.constant = 0
    }

    @objc private func dismiss() {
        clear()
        onDismiss?()
    }

    @objc private func next() { search(input.stringValue, backward: false) }
    @objc private func previous() { search(input.stringValue, backward: true) }

    func controlTextDidChange(_ obj: Notification) { search(input.stringValue, backward: false) }

    func control(_ control: NSControl, textView: NSTextView, doCommandBy selector: Selector) -> Bool {
        if selector == #selector(NSResponder.cancelOperation(_:)) {
            dismiss()
            return true
        }
        if selector == #selector(NSResponder.insertNewline(_:)) {
            search(input.stringValue, backward: NSApp.currentEvent?.modifierFlags.contains(.shift) == true)
            return true
        }
        return false
    }

    func search(_ text: String, backward: Bool) {
        guard let page else { return }
        let options = WKFindConfiguration()
        options.backwards = backward
        options.wraps = true
        let token = UUID()
        if input.stringValue != text { input.stringValue = text }
        matchFound = nil
        pending = token
        page.find(text, configuration: options) { [weak self] result in
            guard let self, self.pending == token else { return }
            self.matchFound = result.matchFound
            self.status.stringValue = text.isEmpty || result.matchFound ? "" : "No matches"
        }
    }
}
