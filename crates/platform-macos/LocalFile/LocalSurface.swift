import AppKit

/// Draws the worker's pixels and forwards input. The page can never draw
/// outside this view or send it anything but a frame.
final class LocalSurface: NSView {
    var run: LocalRun?
    private var image: CGImage?
    private var size = NSSize.zero
    private var scroll = 0

    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }

    var view: LocalRequest.View {
        let limit = CGFloat(LocalRequest.maxAxis)
        let backing = min(2, max(1, (window?.backingScaleFactor ?? 1).rounded()))
        // Give up sharpness before layout width on a very large window.
        let fits = max(bounds.width, bounds.height) * backing <= limit
        let scale = fits ? backing : 1
        func axis(_ points: CGFloat) -> Int { Int(min(limit, max(1, (points * scale).rounded(.down)))) }
        return .init(width: axis(bounds.width), height: axis(bounds.height), scale: Int(scale), scroll: scroll)
    }

    func reset() {
        scroll = 0
        image = nil
        needsDisplay = true
    }

    func update() {
        if let frame = run?.frame {
            image = LocalSurface.image(frame.pixels, frame.view)
            let scale = CGFloat(frame.view.scale)
            size = NSSize(width: CGFloat(frame.view.width) / scale, height: CGFloat(frame.view.height) / scale)
        }
        needsDisplay = true
    }

    private static func image(_ pixels: Data, _ view: LocalRequest.View) -> CGImage? {
        // Skip alpha entirely. A hostile frame could otherwise show whatever
        // lies behind this view.
        guard pixels.count == view.pixels, let space = CGColorSpace(name: CGColorSpace.sRGB),
              let provider = CGDataProvider(data: pixels as CFData) else { return nil }
        return CGImage(width: view.width, height: view.height, bitsPerComponent: 8, bitsPerPixel: 32,
                       bytesPerRow: view.width * 4, space: space,
                       bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
                       provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }

    override func draw(_ dirtyRect: NSRect) {
        NSColor.textBackgroundColor.setFill()
        dirtyRect.fill()
        guard let image, let context = NSGraphicsContext.current?.cgContext else { return }
        context.saveGState()
        context.translateBy(x: 0, y: size.height)
        context.scaleBy(x: 1, y: -1)
        context.interpolationQuality = .none
        context.draw(image, in: NSRect(origin: .zero, size: size))
        context.restoreGState()
    }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        run?.show(view)
    }

    override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        run?.show(view)
    }

    override func scrollWheel(with event: NSEvent) {
        move(-event.scrollingDeltaY * (event.hasPreciseScrollingDeltas ? 1 : 24))
    }

    private func move(_ distance: CGFloat) {
        guard let run else { return }
        let end = max(0, run.content - Int(bounds.height))
        scroll = Int(min(CGFloat(end), max(0, CGFloat(scroll) + distance)).rounded())
        run.show(view)
    }

    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(self)
        let point = convert(event.locationInWindow, from: nil)
        guard bounds.contains(point), point.x < size.width, point.y < size.height else { return }
        run?.send(LocalRequest(action: .click, x: Int(point.x), y: Int(point.y)))
    }

    override func keyDown(with event: NSEvent) {
        let page = max(1, bounds.height - 40)
        switch event.keyCode {
        case 53: run?.stop()
        case 51 where run?.editing == true: run?.send(LocalRequest(action: .erase))
        case 125: move(40)
        case 126: move(-40)
        case 116: move(-page)
        case 121: move(page)
        case 115: move(-CGFloat(LocalRequest.maxOffset))
        case 119: move(CGFloat(LocalRequest.maxOffset))
        case 49 where run?.editing != true: move(event.modifierFlags.contains(.shift) ? -page : page)
        default:
            guard run?.editing == true, !event.modifierFlags.contains(.command),
                  let text = event.characters, LocalSurface.isText(text) else { return super.keyDown(with: event) }
            run?.send(LocalRequest(action: .type, body: Data(text.utf8)))
        }
    }

    private static func isText(_ text: String) -> Bool {
        // Function keys arrive as private-use scalars, never as page input.
        !text.isEmpty && text.utf8.count <= LocalRequest.maxTyped && text.unicodeScalars.allSatisfy {
            $0.value >= 32 && $0.value != 127 && !(0xF700...0xF8FF).contains($0.value)
        }
    }
}
