import AppKit

extension NSColor {
    static func ink(_ hex: UInt32) -> NSColor {
        NSColor(srgbRed: CGFloat((hex >> 16) & 255) / 255,
                green: CGFloat((hex >> 8) & 255) / 255,
                blue: CGFloat(hex & 255) / 255, alpha: 1)
    }
}

struct Ink {
    let dark: Bool
    let rail = NSColor.ink(0x163933)
    let paper = NSColor.ink(0xf5f2e8)
    let railText = NSColor.ink(0xe4efe6)
    let muted = NSColor.ink(0xb2c9bf)
    var bar: NSColor { .ink(dark ? 0x1a2828 : 0xefefe9) }
    var field: NSColor { .ink(dark ? 0x2b3f3e : 0xfcfcf9) }
    var line: NSColor { .ink(dark ? 0x435b56 : 0xd1d6cc) }
    var text: NSColor { .ink(dark ? 0xf4f6eb : 0x213d39) }
    var detail: NSColor { .ink(dark ? 0xc1d1cc : 0x52635b) }
    var warning: NSColor { .ink(dark ? 0xffcd96 : 0x81431d) }
    var notice: NSColor { .ink(dark ? 0x43362e : 0xf9e9d4) }
}

@MainActor
class Plate: NSView {
    var fill: NSColor = .clear { didSet { needsDisplay = true } }
    var radius: CGFloat = 0
    var edge: NSColor?
    override var isFlipped: Bool { true }

    override func draw(_ dirtyRect: NSRect) {
        let rect = edge == nil ? bounds : bounds.insetBy(dx: 0.5, dy: 0.5)
        let path = NSBezierPath(roundedRect: rect, xRadius: radius, yRadius: radius)
        fill.setFill()
        path.fill()
        if let edge {
            edge.setStroke()
            path.stroke()
        }
    }

    @discardableResult
    func plate(_ rect: NSRect, _ color: NSColor, _ rounding: CGFloat = 0) -> Plate {
        let view = Plate(frame: rect)
        view.radius = rounding
        view.fill = color
        addSubview(view)
        return view
    }

    @discardableResult
    func label(_ title: String, _ rect: NSRect, _ color: NSColor, _ size: CGFloat = 13,
               _ weight: NSFont.Weight = .regular, mono: Bool = false) -> NSTextField {
        let label = NSTextField(labelWithString: title)
        label.textColor = color
        label.font = mono ? .monospacedSystemFont(ofSize: size, weight: weight)
                          : .systemFont(ofSize: size, weight: weight)
        label.lineBreakMode = .byTruncatingTail
        label.frame = rect
        addSubview(label)
        return label
    }

    @discardableResult
    func symbol(_ name: String, _ description: String, _ x: CGFloat, _ y: CGFloat,
                _ color: NSColor, size: CGFloat = 15) -> NSButton {
        let button = NSButton(frame: NSRect(x: x, y: y, width: 32, height: 32))
        button.isBordered = false
        button.imagePosition = .imageOnly
        let config = NSImage.SymbolConfiguration(pointSize: size, weight: .regular)
        let image = NSImage(systemSymbolName: name, accessibilityDescription: description)
        precondition(image != nil, "Missing study symbol")
        button.image = image?.withSymbolConfiguration(config)
        button.contentTintColor = color
        button.setAccessibilityLabel(description)
        button.cell?.setAccessibilityLabel(description)
        addSubview(button)
        return button
    }

    func lights(_ x: CGFloat, _ y: CGFloat) {
        // These model the reserved title bar space in an unordered window.
        // Production window buttons remain owned by AppKit.
        for (i, color) in [0xff625a, 0xffc14c, 0x32c95c].enumerated() {
            plate(.init(x: x + 20 * CGFloat(i), y: y, width: 12, height: 12),
                  .ink(UInt32(color)), 6)
        }
    }
}
