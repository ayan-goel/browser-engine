import AppKit

/// The committed page of one session: trusted labels and checked pixels.
/// There is no text or DOM here, so find and selection have nothing to use.
///
/// Scroll and height count pixels of `view`, as the session does. A frame
/// counts its own, since one from before a resize or one drawn less densely
/// can stand beside another.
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
    private(set) var view: LiveView
    /// The page did not fit the renderer's limits at the view's density.
    private(set) var lowered = false
    /// The last color at the page's left edge, for space no frame covers yet.
    private(set) var backdrop = CGColor(srgbRed: 1, green: 1, blue: 1, alpha: 1)
    private var bands = [UInt64: Band]()
    private var fraction = 0.0

    /// Keep a fraction across precise wheel events. The session owns the
    /// actual horizontal position and clamps it to the renderer's extent.
    mutating func horizontal(_ distance: Double) -> Int32 {
        guard distance.isFinite else { return 0 }
        let total = min(1_048_576, max(-1_048_576, fraction + distance))
        let whole = Int32(total)
        fraction = total - Double(whole)
        return whole
    }

    init?(_ effect: PageEffect, in view: LiveView) {
        document = effect.record.document
        address = String(decoding: effect.text, as: UTF8.self)
        title = String(decoding: effect.title, as: UTF8.self)
        height = Double(effect.record.content_height)
        scroll = Double(effect.record.scroll)
        self.view = view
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
        lowered = view.isLowered(step.width)
        let corner = effect.bytes.startIndex + (height - 1) * width * 4
        let color = effect.bytes[corner..<(corner + 3)].map { CGFloat($0) / 255 }
        backdrop = CGColor(srgbRed: color[0], green: color[1], blue: color[2], alpha: 1)
        return true
    }

    /// The session converts its place at the same moment (ADR 249).
    mutating func resize(_ next: LiveView) {
        let ratio = Double(next.tenths) / Double(view.tenths)
        (scroll, height, view) = ((scroll * ratio).rounded(.down), height * ratio, next)
    }

    /// Held frames in CSS pixels, for a miniature.
    var pictures: [SketchBand] {
        bands.values.map { band in
            let css = view.columns / CGFloat(band.width)
            return SketchBand(offset: CGFloat(band.offset) * css,
                              size: NSSize(width: view.columns, height: CGFloat(band.height) * css), image: band.image)
        }
    }

    #if LIVE_PATH_CHECKS
    var frames: [NSSize] { bands.values.map { NSSize(width: $0.width, height: $0.height) } }
    #endif

    /// A page without a title goes by its site, as in any browser. Its tab
    /// must never take the name of the bundled reader.
    var name: String { title.isEmpty ? URL(string: address)?.host ?? address : title }

    mutating func discard(_ operation: UInt64) { bands[operation] = nil }

    mutating func move(_ effect: PageEffect) {
        address = String(decoding: effect.text, as: UTF8.self)
        scroll = Double(effect.record.scroll)
    }

    /// Keep fractions of a pixel, or a slow wheel would never move.
    mutating func scroll(by distance: Double) -> UInt32 {
        scroll = min(max(0, height - Double(view.height)), max(0, scroll + distance))
        return UInt32(scroll)
    }

    /// The frame under a point of the view, in that frame's own pixels.
    func hit(_ x: Double, _ y: Double) -> (operation: UInt64, x: UInt16, y: UInt16)? {
        for (operation, band) in bands {
            let ratio = Double(band.width) / Double(view.width)
            let row = Int((y + scroll) * ratio) - band.offset, column = Int(x * ratio)
            if (0..<band.height).contains(row), (0..<band.width).contains(column) {
                return (operation, UInt16(column), UInt16(row))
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
        context.setFillColor(backdrop)
        context.fill(bounds)
        // Whole rows keep every page pixel on one device pixel.
        let start = CGFloat(scroll.rounded(.down)) * bounds.width / CGFloat(view.width)
        for band in bands.values {
            // A frame of an earlier size stays, stretched, until a new one
            // arrives. Blanking the page on each step of a resize would flash.
            let scale = bounds.width / CGFloat(band.width)
            let top = CGFloat(band.offset) * scale - start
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
