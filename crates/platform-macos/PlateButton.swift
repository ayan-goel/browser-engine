import AppKit

/// A titled command. Filled marks the row's main action, outlined another
/// action, and plain a quiet one. The pointer target stays 44 pt high.
class PlateButton: ChromeButton {
    enum Look { case filled, outlined, plain }
    var look = Look.outlined { didSet { needsDisplay = true } }
    override var rounding: CGFloat { 6 }
    override var plate: NSRect { bounds.insetBy(dx: 0, dy: max(0, (bounds.height - 32) / 2)) }

    private var face: NSFont { Face.text(13, .semibold) }
    override var title: String { didSet { invalidateIntrinsicContentSize() } }
    override var intrinsicContentSize: NSSize {
        NSSize(width: title.width(face) + (look == .plain ? 16 : 28), height: 44)
    }

    override init(_ title: String, _ target: AnyObject?, _ action: Selector?) {
        super.init(title, target, action)
        setContentHuggingPriority(.required, for: .horizontal)
        setContentCompressionResistancePriority(.required, for: .horizontal)
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        let pressed = hovered || isHighlighted
        var ink = hasDestructiveAction ? Tone.warning : Tone.text
        switch look {
        case .filled:
            // A destructive commitment uses the warning color as its plate.
            paintPlate(isEnabled ? (hasDestructiveAction ? Tone.warning : Tone.action) : Tone.hover)
            ink = Tone.onAction
        case .outlined:
            if pressed && isEnabled { paintPlate(Tone.hover) }
            Tone.line.setStroke()
            NSBezierPath(roundedRect: plate.insetBy(dx: 0.5, dy: 0.5), xRadius: rounding, yRadius: rounding).stroke()
        case .plain:
            if pressed && isEnabled { paintPlate(Tone.hover) }
        }
        title.draw(in: bounds, face, isEnabled ? ink : Tone.disabled, .center)
    }
}

/// A preference that is on or off, with an optional line about its effect.
final class ToggleButton: ChromeButton {
    var effect: String? { didSet { invalidateIntrinsicContentSize() } }
    var symbol: String?
    override var rounding: CGFloat { 6 }

    override init(_ title: String, _ target: AnyObject?, _ action: Selector?) {
        super.init(title, target, action)
        setButtonType(.switch)
    }

    required init?(coder: NSCoder) { nil }

    override var intrinsicContentSize: NSSize {
        NSSize(width: 52 + title.width(Face.text(13, .medium)), height: effect == nil ? 44 : 68)
    }

    override func draw(_ dirtyRect: NSRect) {
        if hovered { paintPlate(Tone.hover.withAlphaComponent(0.6)) }
        let on = state == .on
        let track = effect == nil ? NSRect(x: 4, y: bounds.midY - 10, width: 34, height: 20)
            : NSRect(x: bounds.maxX - 42, y: bounds.midY - 10, width: 34, height: 20)
        let shape = NSBezierPath(roundedRect: track.insetBy(dx: 0.5, dy: 0.5), xRadius: 9.5, yRadius: 9.5)
        // The knob's side carries the state, so color is never its only sign.
        if on { Tone.focus.setFill(); shape.fill() } else { Tone.detail.setStroke(); shape.stroke() }
        (on ? Tone.field : Tone.detail).setFill()
        NSBezierPath(ovalIn: NSRect(x: on ? track.maxX - 17 : track.minX + 3, y: track.minY + 3,
                                    width: 14, height: 14)).fill()
        guard let effect else {
            title.draw(in: NSRect(x: 46, y: 0, width: bounds.width - 46, height: bounds.height),
                       Face.text(13, .medium), Tone.text)
            return
        }
        if let symbol { Symbol.draw(symbol, in: NSRect(x: 0, y: 0, width: 28, height: bounds.height), Tone.rust) }
        let width = bounds.width - 88
        title.draw(in: NSRect(x: 36, y: 14, width: width, height: 20), Face.text(13, .semibold), Tone.text)
        effect.draw(in: NSRect(x: 36, y: 34, width: width, height: 18), Face.text(12), Tone.detail)
    }
}
