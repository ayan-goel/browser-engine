import AppKit

/// Galley colors. Cool grays carry the chrome, and one signal color marks a
/// position, a measurement or a link's destination and nothing else.
enum Tone {
    static let rail = strong(0xd9dcdd, 0x212526, 0xd9dcdd, 0x121415)
    static let bar = strong(0xeceeee, 0x2f3435, 0xf6f7f7, 0x1d2021)
    static let text = strong(0x17191a, 0xf1f3f3, 0x000000, 0xffffff)
    static let detail = strong(0x565c5e, 0xb3b9bb, 0x2d3132, 0xe4e7e8)
    static let railDetail = strong(0x3f4446, 0xc3c8ca, 0x17191a, 0xf1f3f3)
    static let line = strong(0x7f8587, 0x7e8688, 0x3f4446, 0xc3c8ca)
    static let hover = strong(0xd9dcdd, 0x424849, 0xc6cacb, 0x424849)
    static let disabled = strong(0x9aa0a2, 0x737a7c, 0x6c7375, 0xaab0b2)
    static let signal = strong(0xb3005e, 0xff7ab8, 0x8a0048, 0xffa6cf)
    /// The current find result, drawn on the page. A page can be any color,
    /// so this pair never depends on the appearance or on what lies below.
    static let mark = fixed(0xb3005e)
    static let onMark = fixed(0xffffff)
    /// Something failed. The row trades places with its surroundings, which
    /// stays visible without a hue and in either appearance.
    static let inverse = strong(0x17191a, 0xe4e7e8, 0x000000, 0xffffff)
    static let onInverse = strong(0xffffff, 0x17191a, 0xffffff, 0x000000)
    static let inverseDetail = strong(0xc3c8ca, 0x3f4446, 0xe4e7e8, 0x212526)

    /// A private window is darker than the dark appearance, so the two are
    /// never mistaken for each other. Its text uses the dark values above.
    static let privateRail = fixed(0x0c0d0d)
    static let privateBar = fixed(0x1d2021)

    static func fixed(_ hex: UInt32) -> NSColor {
        NSColor(srgbRed: CGFloat((hex >> 16) & 255) / 255, green: CGFloat((hex >> 8) & 255) / 255,
                blue: CGFloat(hex & 255) / 255, alpha: 1)
    }

    /// Increase Contrast selects the last two values. AppKit resolves them
    /// again on every draw, so no view observes the setting itself.
    private static func strong(_ light: UInt32, _ dark: UInt32, _ clear: UInt32, _ clearDark: UInt32) -> NSColor {
        NSColor(name: nil) { appearance in
            switch appearance.bestMatch(from: [.aqua, .darkAqua, .accessibilityHighContrastAqua,
                                               .accessibilityHighContrastDarkAqua]) {
            case .darkAqua: return fixed(dark)
            case .accessibilityHighContrastAqua: return fixed(clear)
            case .accessibilityHighContrastDarkAqua: return fixed(clearDark)
            default: return fixed(light)
            }
        }
    }
}

enum Face {
    /// Lucida Grande has two weights and figures of equal width, so numbers
    /// in the rulers never shift. macOS has shipped it since the first release.
    static func text(_ size: CGFloat = 13, bold: Bool = false) -> NSFont {
        NSFont(name: bold ? "LucidaGrande-Bold" : "LucidaGrande", size: size)
            ?? .systemFont(ofSize: size, weight: bold ? .bold : .regular)
    }
}

extension String {
    /// Draw one line, centered in the rectangle and cut at its trailing edge.
    func draw(in rect: NSRect, _ font: NSFont, _ color: NSColor, _ alignment: NSTextAlignment = .left) {
        let height = ceil(font.ascender - font.descender)
        let line = NSRect(x: rect.minX, y: rect.minY + floor((rect.height - height) / 2),
                          width: rect.width, height: height)
        (self as NSString).draw(with: line, options: [.usesLineFragmentOrigin, .truncatesLastVisibleLine],
                                attributes: Self.style(font, color, alignment, wraps: false))
    }

    /// Wrap into the rectangle from its top and cut only the last line.
    func fill(_ rect: NSRect, _ font: NSFont, _ color: NSColor, line: CGFloat) {
        (self as NSString).draw(with: rect, options: [.usesLineFragmentOrigin, .truncatesLastVisibleLine],
                                attributes: Self.style(font, color, .left, wraps: true, line: line))
    }

    /// Lines needed at a width, from one up to the limit.
    func lines(_ font: NSFont, width: CGFloat, limit: Int) -> Int {
        let box = (self as NSString).boundingRect(with: NSSize(width: width, height: 10_000), options: .usesLineFragmentOrigin,
                                                  attributes: Self.style(font, .black, .left, wraps: true, line: 14))
        return min(limit, max(1, Int((box.height / 14).rounded())))
    }

    func width(_ font: NSFont) -> CGFloat {
        ceil((self as NSString).size(withAttributes: [.font: font]).width)
    }

    private static func style(_ font: NSFont, _ color: NSColor, _ alignment: NSTextAlignment, wraps: Bool,
                              line: CGFloat = 0) -> [NSAttributedString.Key: Any] {
        let style = NSMutableParagraphStyle()
        style.lineBreakMode = wraps ? .byWordWrapping : .byTruncatingTail
        style.alignment = alignment
        style.minimumLineHeight = line
        style.maximumLineHeight = line
        return [.font: font, .foregroundColor: color, .paragraphStyle: style]
    }
}

enum Symbol {
    static func draw(_ name: String, in rect: NSRect, _ color: NSColor, size: CGFloat = 15) {
        let style = NSImage.SymbolConfiguration(pointSize: size, weight: .medium)
            .applying(.init(paletteColors: [color]))
        guard let image = NSImage(systemSymbolName: name, accessibilityDescription: nil)?
            .withSymbolConfiguration(style) else { return }
        let box = NSRect(x: rect.midX - image.size.width / 2, y: rect.midY - image.size.height / 2,
                         width: image.size.width, height: image.size.height)
        image.draw(in: box, from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
    }
}
