import AppKit

/// A titled command. Most are words alone. A filled one commits a reviewed
/// change, an outlined one acts on the row around it, and a quiet one stays
/// below the title beside it. The pointer target stays 44 pt high.
class PlateButton: ChromeButton {
    enum Look { case filled, outlined, plain, quiet }
    var look = Look.plain { didSet { invalidateIntrinsicContentSize(); needsDisplay = true } }
    /// Set only by a row whose own background is not the ordinary one.
    var ink: NSColor = Tone.text { didSet { needsDisplay = true } }
    /// Lines the title up with the window buttons in a first row.
    var center: CGFloat? { didSet { needsDisplay = true } }
    private var middle: CGFloat { center ?? bounds.midY }
    override var rounding: CGFloat { 2 }
    override var plate: NSRect { NSRect(x: 0, y: middle - 14, width: bounds.width, height: 28).intersection(bounds) }

    private var face: NSFont { Face.text(look == .quiet ? 11 : 13) }
    override var title: String { didSet { invalidateIntrinsicContentSize() } }
    override var intrinsicContentSize: NSSize {
        NSSize(width: title.width(face) + (look == .plain || look == .quiet ? 12 : 28), height: 44)
    }

    override init(_ title: String, _ target: AnyObject?, _ action: Selector?) {
        super.init(title, target, action)
        setContentHuggingPriority(.required, for: .horizontal)
        setContentCompressionResistancePriority(.required, for: .horizontal)
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        let pressed = isEnabled && (hovered || isHighlighted)
        var color = isEnabled ? ink : Tone.disabled
        switch look {
        case .filled:
            paintPlate(isEnabled ? Tone.inverse : Tone.hover)
            if isEnabled { color = Tone.onInverse }
        case .outlined:
            color.setStroke()
            NSBezierPath(rect: plate.insetBy(dx: 0.5, dy: 0.5)).stroke()
        case .plain, .quiet:
            if pressed { paintPlate(Tone.hover) } else if look == .quiet, isEnabled { color = Tone.detail }
        }
        title.draw(in: NSRect(x: 0, y: middle - 22, width: bounds.width, height: 44), face, color, .center)
    }
}

/// A preference that is on or off, with an optional line about its effect.
final class CheckButton: ChromeButton {
    var effect: String? { didSet { invalidateIntrinsicContentSize() } }
    override var rounding: CGFloat { 2 }

    override init(_ title: String, _ target: AnyObject?, _ action: Selector?) {
        super.init(title, target, action)
        setButtonType(.switch)
    }

    required init?(coder: NSCoder) { nil }

    override var intrinsicContentSize: NSSize {
        NSSize(width: 34 + title.width(Face.text()), height: effect == nil ? 44 : 68)
    }

    override func draw(_ dirtyRect: NSRect) {
        let box = NSRect(x: 0, y: effect == nil ? bounds.midY - 7 : 11, width: 14, height: 14)
        // A tick carries the state, so it never depends on the fill.
        if state == .on {
            Tone.text.setFill()
            box.fill()
            let tick = NSBezierPath()
            tick.move(to: NSPoint(x: box.minX + 3, y: box.minY + 7.2))
            tick.line(to: NSPoint(x: box.minX + 6, y: box.minY + 10.2))
            tick.line(to: NSPoint(x: box.minX + 11, y: box.minY + 3.8))
            tick.lineWidth = 2
            Tone.bar.setStroke()
            tick.stroke()
        } else {
            let edge = NSBezierPath(rect: box.insetBy(dx: 0.75, dy: 0.75))
            edge.lineWidth = 1.5
            (hovered ? Tone.text : Tone.detail).setStroke()
            edge.stroke()
        }
        guard let effect else {
            title.draw(in: NSRect(x: 24, y: 0, width: bounds.width - 24, height: bounds.height), Face.text(), Tone.text)
            return
        }
        title.draw(in: NSRect(x: 24, y: 9, width: bounds.width - 24, height: 18), Face.text(), Tone.text)
        effect.fill(NSRect(x: 24, y: 30, width: bounds.width - 24, height: 30), Face.text(11), Tone.detail, line: 14)
    }
}
