import AppKit

/// A flat surface that belongs to the browser. An empty part of the top row
/// still moves the window, as the hidden title bar would have.
class Plate: NSView {
    var fill: NSColor? { didSet { needsDisplay = true } }
    var movesWindow = false
    override var isFlipped: Bool { true }

    convenience init(_ fill: NSColor) {
        self.init(frame: .zero)
        self.fill = fill
    }

    override func draw(_ dirtyRect: NSRect) {
        guard let fill else { return }
        fill.setFill()
        bounds.fill()
    }

    override func mouseDown(with event: NSEvent) {
        guard movesWindow, let window else { super.mouseDown(with: event); return }
        guard event.clickCount == 2 else { window.performDrag(with: event); return }
        switch UserDefaults.standard.string(forKey: "AppleActionOnDoubleClick") {
        case "None": break
        case "Minimize": window.performMiniaturize(nil)
        default: window.performZoom(nil)
        }
    }
}

/// Shared pointer, keyboard and focus behavior. Subclasses only draw.
class ChromeButton: NSButton {
    private(set) var hovered = false { didSet { needsDisplay = true } }
    /// The painted shape inside a larger pointer target.
    var plate: NSRect { bounds }
    var rounding: CGFloat { 4 }
    override var isFlipped: Bool { true }

    init(_ title: String, _ target: AnyObject?, _ action: Selector?) {
        super.init(frame: .zero)
        self.title = title
        self.target = target
        self.action = action
        isBordered = false
        focusRingType = .exterior
    }

    required init?(coder: NSCoder) { nil }

    func paintPlate(_ color: NSColor) {
        color.setFill()
        NSBezierPath(roundedRect: plate, xRadius: rounding, yRadius: rounding).fill()
    }

    override var focusRingMaskBounds: NSRect { plate }
    override func drawFocusRingMask() {
        NSBezierPath(roundedRect: plate, xRadius: rounding, yRadius: rounding).fill()
    }

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        trackingAreas.filter { $0.owner === self }.forEach(removeTrackingArea)
        addTrackingArea(NSTrackingArea(rect: .zero, options: [.mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect],
                                       owner: self))
    }

    override func mouseEntered(with event: NSEvent) { hovered = true }
    override func mouseExited(with event: NSEvent) { hovered = false }
}

/// A row reached with Tab and the arrow keys. AppKit skips buttons unless the
/// person enables full keyboard access, which would hide tabs and chapters.
class RowButton: ChromeButton {
    override var acceptsFirstResponder: Bool { isEnabled }
    override var canBecomeKeyView: Bool { isEnabled && !isHiddenOrHasHiddenAncestor }

    override func keyDown(with event: NSEvent) {
        switch event.keyCode {
        case 36, 76: performClick(nil)
        case 125: move(1)
        case 126: move(-1)
        case 53: doCommand(by: #selector(cancelOperation(_:)))
        default: super.keyDown(with: event)
        }
    }

    private func move(_ step: Int) {
        let rows = (superview?.subviews ?? []).compactMap { $0 as? RowButton }.filter(\.canBecomeKeyView)
        guard let index = rows.firstIndex(of: self), rows.indices.contains(index + step) else { return }
        window?.makeFirstResponder(rows[index + step])
        rows[index + step].scrollToVisible(rows[index + step].bounds)
    }
}

/// One symbol in a 44 pt target, with a smaller plate under the pointer.
final class SymbolButton: ChromeButton {
    var tint: NSColor { didSet { needsDisplay = true } }
    private let glow: NSColor
    var symbol: String { didSet { needsDisplay = true } }
    var size: CGFloat = 15
    /// Where the symbol sits when it lines up with something other than the
    /// middle of its target. The target itself never shrinks.
    var center: CGFloat? { didSet { needsDisplay = true } }
    private var middle: CGFloat { center ?? bounds.midY }

    init(_ symbol: String, _ title: String, _ target: AnyObject?, _ action: Selector?,
         tint: NSColor = Tone.text, glow: NSColor = Tone.hover) {
        self.symbol = symbol
        self.tint = tint
        self.glow = glow
        super.init(title, target, action)
        toolTip = title
        describe(title)
        setFrameSize(NSSize(width: 44, height: 44))
    }

    required init?(coder: NSCoder) { nil }
    override var intrinsicContentSize: NSSize { NSSize(width: 44, height: 44) }
    override var plate: NSRect {
        let half = min(16, middle, bounds.height - middle)
        return NSRect(x: bounds.midX - half, y: middle - half, width: 2 * half, height: 2 * half)
    }

    override func draw(_ dirtyRect: NSRect) {
        if isEnabled && (hovered || isHighlighted) { paintPlate(glow) }
        Symbol.draw(symbol, in: NSRect(x: 0, y: middle - 22, width: bounds.width, height: 44), isEnabled ? tint : Tone.disabled, size: size)
    }
}
