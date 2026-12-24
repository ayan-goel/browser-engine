import AppKit

/// A text field whose surrounding plate shows focus instead of the field.
final class ChromeField: NSTextField {
    var focusChanged: (Bool) -> Void = { _ in }

    /// Name the field and leave the plate to paint its background.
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

/// The rounded plate around a field. Its whole height accepts the pointer.
class FieldPlate: NSView {
    static let height: CGFloat = 34
    private(set) var focused = false
    let field: NSTextField
    var symbol: String? { didSet { needsDisplay = true } }
    override var isFlipped: Bool { true }

    init(_ field: NSTextField, symbol: String? = nil) {
        self.field = field
        self.symbol = symbol
        super.init(frame: .zero)
        addSubview(field)
    }

    required init?(coder: NSCoder) { nil }
    override var intrinsicContentSize: NSSize { NSSize(width: NSView.noIntrinsicMetric, height: 44) }

    var plate: NSRect {
        NSRect(x: 0, y: (bounds.height - Self.height) / 2, width: bounds.width, height: Self.height)
    }

    /// Space kept clear at the trailing edge for a control inside the plate.
    var trailing: CGFloat { 10 }

    func show(focus: Bool) {
        focused = focus
        needsDisplay = true
    }

    override func draw(_ dirtyRect: NSRect) {
        // Two points and a different color, so focus does not rest on hue alone.
        let width: CGFloat = focused ? 2 : 1
        let path = NSBezierPath(roundedRect: plate.insetBy(dx: width / 2, dy: width / 2), xRadius: 8, yRadius: 8)
        path.lineWidth = width
        Tone.field.setFill()
        path.fill()
        (focused ? Tone.focus : Tone.line).setStroke()
        path.stroke()
        if let symbol {
            Symbol.draw(symbol, in: NSRect(x: 8, y: plate.minY, width: 20, height: plate.height),
                        focused ? Tone.focus : Tone.detail, size: 13)
        }
    }

    override func layout() {
        super.layout()
        let start: CGFloat = symbol == nil ? 8 : 32
        let height = field.intrinsicContentSize.height
        field.frame = NSRect(x: start, y: floor((bounds.height - height) / 2),
                             width: max(0, bounds.width - start - trailing), height: height)
    }

    override func resetCursorRects() { addCursorRect(plate, cursor: .iBeam) }
    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(field)
        field.currentEditor()?.selectAll(nil)
    }
}
