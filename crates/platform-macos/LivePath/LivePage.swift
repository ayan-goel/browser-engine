import AppKit

/// The committed page of one session: trusted labels and checked pixels.
/// There is no text or DOM here, so find and selection have nothing to use.
struct LivePage {
    private struct Band {
        let offset, width, height: Int
        let image: CGImage
    }

    let document: UInt64
    private(set) var address: String
    let title: String
    private(set) var height: Double
    private(set) var scroll: Double
    private var bands = [UInt64: Band]()

    init?(_ effect: PageEffect) {
        document = effect.record.document
        address = String(decoding: effect.text, as: UTF8.self)
        title = String(decoding: effect.title, as: UTF8.self)
        height = Double(effect.record.content_height)
        scroll = Double(effect.record.scroll)
        guard show(effect) else { return nil }
    }

    /// The session has checked these bytes against its own request.
    mutating func show(_ effect: PageEffect) -> Bool {
        let step = effect.record
        let width = Int(step.width), height = Int(step.height)
        guard let image = ReaderBridge.image(bytes: effect.bytes, width: width, height: height) else { return false }
        bands[step.operation] = Band(offset: Int(step.offset), width: width, height: height, image: image)
        self.height = Double(step.content_height)
        scroll = Double(step.scroll)
        return true
    }

    /// Held frames in page pixels, for a miniature.
    var pictures: [SketchBand] {
        bands.values.map { SketchBand(offset: CGFloat($0.offset), size: NSSize(width: $0.width, height: $0.height), image: $0.image) }
    }

    mutating func discard(_ operation: UInt64) { bands[operation] = nil }

    mutating func move(_ effect: PageEffect) {
        address = String(decoding: effect.text, as: UTF8.self)
        scroll = Double(effect.record.scroll)
    }

    /// Keep fractions of a page pixel, or a slow wheel would never move.
    mutating func scroll(by distance: Double, view: Double) -> UInt32 {
        scroll = min(max(0, height - view), max(0, scroll + distance))
        return UInt32(scroll)
    }

    /// The frame under a point of the page, in that frame's own pixels.
    func hit(_ x: Double, _ y: Double) -> (operation: UInt64, x: UInt16, y: UInt16)? {
        for (operation, band) in bands {
            let row = Int(y) - band.offset
            if (0..<band.height).contains(row), (0..<band.width).contains(Int(x)) {
                return (operation, UInt16(Int(x)), UInt16(row))
            }
        }
        return nil
    }

    func draw(in bounds: NSRect, backing: CGFloat) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        context.saveGState()
        defer { context.restoreGState() }
        // INVARIANT: Page pixels never reach past the page's own view.
        context.clip(to: bounds)
        for band in bands.values {
            // A frame of an earlier size stays, stretched, until a new one
            // arrives. Blanking the page on each step of a resize would flash.
            let scale = bounds.width / CGFloat(band.width)
            let top = (CGFloat(band.offset) - CGFloat(scroll)) * scale
            let size = NSSize(width: bounds.width, height: CGFloat(band.height) * scale)
            context.saveGState()
            context.translateBy(x: 0, y: top + size.height)
            context.scaleBy(x: 1, y: -1)
            context.interpolationQuality = scale * backing == 1 ? .none : .high
            context.draw(band.image, in: NSRect(origin: .zero, size: size))
            context.restoreGState()
        }
    }
}
