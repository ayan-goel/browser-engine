import AppKit

/// Keep edits in a sheet owned by this window. A field painted by the
/// page cannot read characters, label the recipient or trigger Return.
@MainActor
final class LiveSearch: NSObject, NSTextFieldDelegate {
    let panel: NSPanel
    let field = ChromeField(string: "")
    let send = PlateButton("Search", nil, nil)
    let cancel = PlateButton("Cancel", nil, nil)
    private let message = NSTextField(labelWithString: "")
    private var submitted: String?
    private var finished = false

    init(origin: String, width: CGFloat) {
        let size = min(432, max(300, width - 16))
        let line = NSTextField(wrappingLabelWithString: origin)
        line.font = Face.text(14, bold: true)
        line.textColor = Tone.signal
        line.lineBreakMode = .byCharWrapping
        line.maximumNumberOfLines = 0
        line.preferredMaxLayoutWidth = size - 48
        let height = ceil(line.cell?.cellSize(forBounds: NSRect(x: 0, y: 0, width: size - 48, height: 500)).height ?? 22) + 4
        let area = NSRect(x: 0, y: 0, width: size, height: 166 + height)
        panel = NSPanel(contentRect: area, styleMask: [.titled], backing: .buffered, defer: false)
        super.init()
        panel.title = "Site search"
        panel.titleVisibility = .hidden
        panel.isReleasedWhenClosed = false
        panel.isRestorable = false
        let body = Plate(Tone.bar)
        body.frame = area
        panel.contentView = body
        let heading = NSTextField(labelWithString: "Send a search to")
        heading.font = Face.text(12)
        heading.textColor = Tone.detail
        heading.frame = NSRect(x: 24, y: 13, width: size - 48, height: 18)
        line.frame = NSRect(x: 24, y: 34, width: size - 48, height: height)
        field.configure("Search on \(origin)", font: Face.text(15), placeholder: "Search terms")
        field.delegate = self
        let plate = FieldPlate(field)
        plate.frame = NSRect(x: 24, y: 40 + height, width: size - 48, height: 44)
        field.focusChanged = { [weak plate] focused in plate?.show(focus: focused) }
        message.frame = NSRect(x: 24, y: 84 + height, width: size - 48, height: 19)
        message.textColor = Tone.detail
        message.font = Face.text(11)
        send.look = .filled
        send.target = self
        send.action = #selector(confirm)
        send.keyEquivalent = "\r"
        cancel.target = self
        cancel.action = #selector(dismiss)
        cancel.keyEquivalent = "\u{1b}"
        send.frame = NSRect(x: size - 112, y: 108 + height, width: 88, height: 44)
        cancel.frame = NSRect(x: size - 204, y: 108 + height, width: 80, height: 44)
        for view: NSView in [heading, line, plate, message, cancel, send] { body.addSubview(view) }
        panel.initialFirstResponder = field
        validate()
    }

    func present(on owner: NSWindow, commit: @escaping (String) -> Void) {
        guard owner.attachedSheet == nil else { return }
        owner.beginSheet(panel) { [self] result in
            // Never send on focus loss, dismissal or window teardown.
            if result == .OK, let text = submitted { commit(text) }
            submitted = nil
            field.stringValue = ""
        }
        panel.makeFirstResponder(field)
        if let input = field.currentEditor() as? NSTextView {
            input.isContinuousSpellCheckingEnabled = false
            input.isAutomaticTextReplacementEnabled = false
            input.isAutomaticSpellingCorrectionEnabled = false
        }
    }

    func controlTextDidChange(_ notification: Notification) { validate() }

    func control(_ control: NSControl, textView: NSTextView, doCommandBy command: Selector) -> Bool {
        switch command {
        case #selector(NSResponder.cancelOperation(_:)): dismiss()
        case #selector(NSResponder.insertNewline(_:)): confirm()
        default: return false
        }
        return true
    }

    private func validate() {
        // Reject empty, multiline and oversized drafts locally. The Rust
        // session checks the UTF-8 byte count again at the boundary.
        let text = field.stringValue
        let tooLong = text.utf8.count > 512
        let multiline = text.unicodeScalars.contains { CharacterSet.controlCharacters.contains($0) }
        message.stringValue = tooLong ? "Shorten your search." : multiline ? "Use one line." : ""
        send.isEnabled = !tooLong && !multiline && !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    @objc private func confirm() {
        validate()
        guard !finished, send.isEnabled, let owner = panel.sheetParent else { return }
        finished = true
        submitted = field.stringValue
        owner.endSheet(panel, returnCode: .OK)
    }

    @objc private func dismiss() {
        guard !finished else { return }
        finished = true
        panel.sheetParent?.endSheet(panel, returnCode: .cancel)
    }
}
