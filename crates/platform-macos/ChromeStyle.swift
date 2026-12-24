import AppKit

/// Field Notes colors. The rail keeps its pine in both appearances so the
/// browser stays recognizable. The page beside it never uses these values.
enum Tone {
    static let rail = fixed(0x163933)
    static let paper = fixed(0xf5f2e8)
    static let railText = fixed(0xe4efe6)
    static let railDetail = strong(0xb2c9bf, 0xb2c9bf, 0xe4efe6, 0xe4efe6)
    static let railLine = strong(0x416059, 0x416059, 0xb2c9bf, 0xb2c9bf)
    static let railHover = fixed(0x234b43)
    static let mountain = fixed(0xf4ad72)
    static let lantern = fixed(0xebd1a1)

    static let bar = pair(0xefefe9, 0x1a2828)
    static let canvas = pair(0xf8f6ef, 0x182b29)
    static let field = pair(0xfcfcf9, 0x2b3f3e)
    static let hover = pair(0xe0e3da, 0x2b3f3e)
    static let text = pair(0x213d39, 0xf4f6eb)
    static let notice = pair(0xf9e9d4, 0x43362e)
    static let warning = pair(0x81431d, 0xffcd96)
    static let privacy = pair(0x704121, 0xebd1a1)
    static let rust = pair(0x835031, 0xf1b57e)
    static let focus = pair(0x257262, 0x80cbb3)
    static let action = pair(0x163933, 0xf5f2e8)
    static let onAction = pair(0xf5f2e8, 0x163933)
    static let line = strong(0xd1d6cc, 0x435b56, 0x52635b, 0xc1d1cc)
    static let detail = strong(0x52635b, 0xc1d1cc, 0x213d39, 0xf4f6eb)
    static let disabled = strong(0x8d9890, 0x6d847f, 0x52635b, 0xa9bbb5)

    static func fixed(_ hex: UInt32) -> NSColor {
        NSColor(srgbRed: CGFloat((hex >> 16) & 255) / 255, green: CGFloat((hex >> 8) & 255) / 255,
                blue: CGFloat(hex & 255) / 255, alpha: 1)
    }

    private static func pair(_ light: UInt32, _ dark: UInt32) -> NSColor {
        strong(light, dark, light, dark)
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
    static func text(_ size: CGFloat = 13, _ weight: NSFont.Weight = .regular) -> NSFont {
        .systemFont(ofSize: size, weight: weight)
    }

    static func mono(_ size: CGFloat = 12, _ weight: NSFont.Weight = .regular) -> NSFont {
        .monospacedSystemFont(ofSize: size, weight: weight)
    }

    static func title(_ size: CGFloat) -> NSFont {
        NSFont(name: "Georgia", size: size) ?? .systemFont(ofSize: size, weight: .medium)
    }
}

extension String {
    /// Draw one line, centered in the rectangle and cut at its trailing edge.
    func draw(in rect: NSRect, _ font: NSFont, _ color: NSColor, _ alignment: NSTextAlignment = .left) {
        let style = NSMutableParagraphStyle()
        style.lineBreakMode = .byTruncatingTail
        style.alignment = alignment
        let height = ceil(font.ascender - font.descender)
        let line = NSRect(x: rect.minX, y: rect.minY + floor((rect.height - height) / 2),
                          width: rect.width, height: height)
        (self as NSString).draw(with: line, options: [.usesLineFragmentOrigin, .truncatesLastVisibleLine],
                                attributes: [.font: font, .foregroundColor: color, .paragraphStyle: style])
    }

    func width(_ font: NSFont) -> CGFloat {
        ceil((self as NSString).size(withAttributes: [.font: font]).width)
    }
}

enum Symbol {
    static func draw(_ name: String, in rect: NSRect, _ color: NSColor, size: CGFloat = 15) {
        let style = NSImage.SymbolConfiguration(pointSize: size, weight: .regular)
            .applying(.init(paletteColors: [color]))
        guard let image = NSImage(systemSymbolName: name, accessibilityDescription: nil)?
            .withSymbolConfiguration(style) else { return }
        let box = NSRect(x: rect.midX - image.size.width / 2, y: rect.midY - image.size.height / 2,
                         width: image.size.width, height: image.size.height)
        image.draw(in: box, from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
    }
}
