import AppKit

/// The bundled pages in reading order. A page number identifies one of them
/// without asking any site for an icon.
enum Chapter: Int, CaseIterable {
    case index, guide, color

    init?(_ address: String) {
        let page = address.prefix { $0 != "#" && $0 != "?" }
        guard let match = Self.allCases.first(where: { $0.url == page }) else { return nil }
        self = match
    }

    var url: String { "fixture://reader/" + key }
    var number: String { "0\(rawValue + 1)" }

    var key: String {
        switch self {
        case .index: return "index.html"
        case .guide: return "guide.html"
        case .color: return "color.html"
        }
    }

    var title: String {
        switch self {
        case .index: return "Reading the web"
        case .guide: return "Where the line breaks"
        case .color: return "The color of a pixel"
        }
    }

    fileprivate var paper: NSColor {
        switch self {
        case .index: return Tone.fixed(0xc6ddcb)
        case .guide: return Tone.fixed(0xf0d39c)
        case .color: return Tone.fixed(0xeeb28b)
        }
    }
}

/// Marks a tab that has not opened a page yet.
enum Compass {
    static func draw(at origin: NSPoint, _ color: NSColor) {
        let ring = NSBezierPath(ovalIn: NSRect(x: origin.x + 0.75, y: origin.y + 0.75, width: 16.5, height: 16.5))
        ring.lineWidth = 1.5
        color.setStroke()
        ring.stroke()
        let needle = NSBezierPath()
        for (index, point) in [(13.0, 5.0), (10.4, 10.4), (5.0, 13.0), (7.6, 7.6)].enumerated() {
            let spot = NSPoint(x: origin.x + point.0, y: origin.y + point.1)
            if index == 0 { needle.move(to: spot) } else { needle.line(to: spot) }
        }
        needle.close()
        color.setFill()
        needle.fill()
    }
}

/// A small sheet with its corner turned down.
enum PageMark {
    static let size = NSSize(width: 23, height: 26)

    /// Draw into a flipped view. A page outside the bundled set has no number.
    static func draw(_ chapter: Chapter?, at origin: NSPoint) {
        let fold: CGFloat = 7
        let box = NSRect(origin: origin, size: size)
        let paper = chapter?.paper ?? Tone.fixed(0xdfe2d6)
        let sheet = NSBezierPath()
        sheet.move(to: NSPoint(x: box.minX + 3, y: box.minY))
        sheet.line(to: NSPoint(x: box.maxX - fold, y: box.minY))
        sheet.line(to: NSPoint(x: box.maxX, y: box.minY + fold))
        sheet.appendArc(from: NSPoint(x: box.maxX, y: box.maxY), to: NSPoint(x: box.minX, y: box.maxY), radius: 3)
        sheet.appendArc(from: NSPoint(x: box.minX, y: box.maxY), to: NSPoint(x: box.minX, y: box.minY), radius: 3)
        sheet.appendArc(from: NSPoint(x: box.minX, y: box.minY), to: NSPoint(x: box.maxX, y: box.minY), radius: 3)
        sheet.close()
        paper.setFill()
        sheet.fill()
        let corner = NSBezierPath()
        corner.move(to: NSPoint(x: box.maxX - fold, y: box.minY))
        corner.line(to: NSPoint(x: box.maxX - fold, y: box.minY + fold))
        corner.line(to: NSPoint(x: box.maxX, y: box.minY + fold))
        corner.close()
        (paper.blended(withFraction: 0.35, of: Tone.rail) ?? paper).setFill()
        corner.fill()
        guard let chapter else {
            Tone.rail.withAlphaComponent(0.55).setFill()
            for row in 0..<3 {
                NSRect(x: box.minX + 5, y: box.minY + 10 + CGFloat(row) * 4, width: row == 2 ? 8 : 13, height: 1.5).fill()
            }
            return
        }
        chapter.number.draw(in: NSRect(x: box.minX, y: box.minY + 5, width: box.width, height: 20),
                            Face.mono(11, .semibold), Tone.rail, .center)
    }
}
