import AppKit

/// A text field whose surrounding plate shows focus instead of the field.
final class ChromeField: NSTextField {
    var focusChanged: (Bool) -> Void = { _ in }

    /// Name the field and leave the plate to paint its edge.
    func configure(_ name: String, font: NSFont, placeholder: String? = nil) {
        isBordered = false
        drawsBackground = false
        focusRingType = .none
        usesSingleLineMode = true
        lineBreakMode = .byTruncatingTail
        cell?.sendsActionOnEndEditing = false
        self.font = font
        textColor = Tone.text
        if let placeholder {
            placeholderAttributedString = NSAttributedString(string: placeholder, attributes: [
                .font: Face.text(), .foregroundColor: Tone.detail])
        }
        describe(name)
        setContentHuggingPriority(.defaultLow, for: .horizontal)
        setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
    }

    override func becomeFirstResponder() -> Bool {
        let accepted = super.becomeFirstResponder()
        if accepted { focusChanged(true) }
        return accepted
    }

    override func textDidEndEditing(_ notification: Notification) {
        super.textDidEndEditing(notification)
        focusChanged(false)
    }
}

/// A line under a field instead of a box around it. The line appears or
/// doubles with focus, so focus never rests on color. The whole height
/// accepts the pointer.
class FieldPlate: NSView {
    private(set) var focused = false
    let field: NSTextField
    /// The address reads as plain text until it is edited.
    private let quiet: Bool
    /// Text lines up with the controls beside it, not always the middle.
    var center: CGFloat? { didSet { needsLayout = true; needsDisplay = true } }
    private var middle: CGFloat { center ?? bounds.midY }
    override var isFlipped: Bool { true }

    init(_ field: NSTextField, quiet: Bool = false) {
        self.field = field
        self.quiet = quiet
        super.init(frame: .zero)
        addSubview(field)
    }

    required init?(coder: NSCoder) { nil }
    override var intrinsicContentSize: NSSize { NSSize(width: NSView.noIntrinsicMetric, height: 44) }

    func show(focus: Bool) {
        focused = focus
        needsDisplay = true
    }

    override func draw(_ dirtyRect: NSRect) {
        guard focused || !quiet else { return }
        (focused ? Tone.text : Tone.line).setFill()
        NSRect(x: 0, y: middle + 13, width: bounds.width, height: focused ? 2 : 1).fill()
    }

    override func layout() {
        super.layout()
        let height = field.intrinsicContentSize.height
        // A borderless field insets its text by two points. Pull it back so
        // that the words, not the frame, line up with the page.
        field.frame = NSRect(x: -2, y: floor(middle - height / 2), width: bounds.width + 2, height: height)
    }

    override func resetCursorRects() { addCursorRect(bounds, cursor: .iBeam) }
    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(field)
        field.currentEditor()?.selectAll(nil)
    }
}
