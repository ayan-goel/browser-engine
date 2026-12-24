import AppKit

/// Draws the start page's lake. The scene is browser artwork, so it uses
/// AppKit paths directly and never passes through the page renderer.
final class Stillwater: NSView {
    static let sheet = NSSize(width: 820, height: 267)
    private static let paths: [String: NSBezierPath] = {
        let all = [StillwaterArt.glints, StillwaterArt.birds, StillwaterArt.hull, StillwaterArt.sail,
                   StillwaterArt.wake, StillwaterArt.spruce]
            + (StillwaterArt.land + StillwaterArt.banks).map(\.1)
        return Dictionary(uniqueKeysWithValues: all.map { ($0, NSBezierPath(outline: $0)) })
    }()

    override var isFlipped: Bool { true }

    init() {
        super.init(frame: .zero)
        clipsToBounds = true
        // The picture carries no information that the page does not say.
        setAccessibilityElement(false)
    }

    required init?(coder: NSCoder) { nil }

    /// Keep the scene in dark mode, an hour after sunset.
    private func color(_ ink: StillwaterArt.Ink, dark: Bool) -> NSColor {
        let pair: (UInt32, UInt32)
        switch ink {
        case .sky: pair = (0xe6e7d7, 0x48635f)
        case .sun: pair = (0xe4774b, 0xd9784f)
        case .haze: pair = (0xb0c5af, 0x3f5a55)
        case .far: pair = (0x729d8d, 0x335049)
        case .near: pair = (0x43766a, 0x26443d)
        case .lake: pair = (0xa9c9ba, 0x4a6b66)
        case .shore: pair = (0x244e43, 0x1a352f)
        case .pine: pair = (0x163933, 0x102622)
        case .glint: pair = (0xf7ebcf, 0xb9a98a)
        case .sail: pair = (0xfff0cf, 0xf1ddb4)
        }
        return Tone.fixed(dark ? pair.1 : pair.0)
    }

    override func draw(_ dirtyRect: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        let dark = effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
        func fill(_ ink: StillwaterArt.Ink, _ path: String) {
            color(ink, dark: dark).setFill()
            Self.paths[path]?.fill()
        }
        func stroke(_ ink: StillwaterArt.Ink, _ path: String, _ width: CGFloat) {
            guard let line = Self.paths[path] else { return }
            color(ink, dark: dark).setStroke()
            line.lineWidth = width
            line.lineCapStyle = .round
            line.stroke()
        }
        color(.sky, dark: dark).setFill()
        bounds.fill()
        // Fill the width and crop the sky first, so the lake meets the page.
        let scale = max(bounds.width / Self.sheet.width, bounds.height / Self.sheet.height)
        context.saveGState()
        context.translateBy(x: (bounds.width - Self.sheet.width * scale) / 2,
                            y: bounds.height - Self.sheet.height * scale)
        context.scaleBy(x: scale, y: scale)
        color(.sun, dark: dark).setFill()
        NSBezierPath(ovalIn: NSRect(x: 500, y: 42, width: 106, height: 106)).fill()
        for (ink, path) in StillwaterArt.land.prefix(4) { fill(ink, path) }
        stroke(.glint, StillwaterArt.glints, 1.5)
        for (ink, path) in StillwaterArt.land.dropFirst(4) { fill(ink, path) }
        for tree in StillwaterArt.grove {
            context.saveGState()
            context.translateBy(x: tree.x, y: tree.y)
            context.scaleBy(x: tree.scale, y: tree.scale)
            fill(tree.ink, StillwaterArt.spruce)
            context.restoreGState()
        }
        for (ink, path) in StillwaterArt.banks { fill(ink, path) }
        fill(.pine, StillwaterArt.hull)
        fill(.sail, StillwaterArt.sail)
        stroke(.near, StillwaterArt.wake, 1.4)
        stroke(dark ? .glint : .shore, StillwaterArt.birds, 1.7)
        context.restoreGState()
    }
}

extension NSBezierPath {
    /// Read the small SVG path subset used by the bundled drawing. Input is a
    /// source literal, so an unknown command is a programming error.
    convenience init(outline: String) {
        self.init()
        var scan = PathScanner(outline)
        var at = NSPoint.zero
        while let step = scan.next() {
            let relative = step.command.isLowercase
            func point(_ index: Int) -> NSPoint {
                NSPoint(x: step.values[index] + (relative ? at.x : 0),
                        y: step.values[index + 1] + (relative ? at.y : 0))
            }
            switch step.command.lowercased() {
            case "m": at = point(0); move(to: at)
            case "l": at = point(0); line(to: at)
            case "h": at.x = step.values[0] + (relative ? at.x : 0); line(to: at)
            case "v": at.y = step.values[0] + (relative ? at.y : 0); line(to: at)
            case "q":
                let control = point(0), end = point(2)
                curve(to: end, controlPoint1: at.toward(control), controlPoint2: end.toward(control))
                at = end
            case "z": close(); if elementCount > 0 { at = currentPoint }
            default: preconditionFailure("Unsupported path command")
            }
        }
    }
}

private extension NSPoint {
    /// A quadratic control point expressed for a cubic curve.
    func toward(_ control: NSPoint) -> NSPoint {
        NSPoint(x: x + (control.x - x) * 2 / 3, y: y + (control.y - y) * 2 / 3)
    }
}

private struct PathScanner {
    private let scanner: Scanner
    private var command: Character = "M"

    init(_ text: String) {
        scanner = Scanner(string: text)
        scanner.charactersToBeSkipped = CharacterSet(charactersIn: " ,\n")
    }

    /// Return one command with its numbers. A repeated set of numbers reuses
    /// the last command, and a repeated move draws a line.
    mutating func next() -> (command: Character, values: [CGFloat])? {
        guard !scanner.isAtEnd else { return nil }
        let letters = CharacterSet(charactersIn: "MmLlHhVvQqZz")
        if scanner.scanCharacters(from: letters).map({ command = $0.first!; return true }) == nil {
            if command == "M" { command = "L" } else if command == "m" { command = "l" }
        }
        let count = ["h": 1, "v": 1, "q": 4, "z": 0][command.lowercased()] ?? 2
        return (command, (0..<count).map { _ in CGFloat(scanner.scanDouble() ?? 0) })
    }
}
