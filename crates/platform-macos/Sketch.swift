import AppKit

/// Owns the engine's allocation. An image can outlive its view, so the last
/// of the two frees it.
private final class SketchHold: @unchecked Sendable {
    let pointer: OpaquePointer
    init(_ pointer: OpaquePointer) { self.pointer = pointer }
    deinit { sketch_free(pointer) }
}

/// Checked page pixels that a tab holds already, at a row of its page.
struct SketchBand: @unchecked Sendable {
    let offset: CGFloat
    let size: NSSize
    let image: CGImage
}

/// One picture of a whole page, or of the band of a long page around the
/// reader's place. The engine's own memory backs the image without a copy.
final class Sketch: @unchecked Sendable {
    // INVARIANT: The worker finishes before the main actor reads any field,
    // and nothing changes them afterwards.
    private let hold: SketchHold?
    private let bands: [SketchBand]
    private let paper: CGColor
    private(set) var image: CGImage?
    /// The layout's size in CSS pixels, and the first row in the picture.
    private(set) var page = NSSize.zero
    private(set) var top: CGFloat = 0
    private(set) var bytes = 0

    private init(_ pointer: OpaquePointer) {
        hold = SketchHold(pointer)
        bands = []
        paper = .white
    }

    /// Shrink page pixels that are already here. A page drawn in another
    /// process has no layout on this side to copy, and asking for one would
    /// be another request. Rows that never arrived show the page's paper.
    init(bands: [SketchBand], page: NSSize, top: CGFloat, paper: CGColor) {
        self.paper = paper
        hold = nil
        self.bands = bands
        self.page = page
        self.top = top
    }

    @MainActor
    static func copy(_ reader: ReaderPage, width: Int, height: Int, top: CGFloat) -> Sketch? {
        #if LIVE_PATH
        // INVARIANT: The bundled reader still holds another document below a
        // live page. Its layout must never stand in for that page.
        if let live = reader.live.sketch(top: top) { return live }
        #endif
        return reader.sketch(width, height, top).map { Sketch($0) }
    }

    static func bundled(_ page: GalleyPage, layout: CGFloat, width: Int, height: Int) -> Sketch? {
        sketch_bundled(page.rawValue, layout, width, height).map { Sketch($0) }
    }

    func place(_ row: CGFloat) -> SketchPlace { hold.map { sketch_place($0.pointer, row) } ?? SketchPlace() }

    private func paint() {
        precondition(!Thread.isMainThread)
        guard let hold else { shrink(); return }
        sketch_paint(hold.pointer)
        var picture = SketchPicture()
        guard sketch_picture(hold.pointer, &picture), let pixels = picture.pixels,
              let space = CGColorSpace(name: CGColorSpace.sRGB) else { return }
        bytes = picture.width * picture.height * 4
        page = NSSize(width: picture.page_width, height: picture.page_height)
        top = picture.top
        let keep = Unmanaged.passRetained(hold)
        guard let provider = CGDataProvider(dataInfo: keep.toOpaque(), data: pixels, size: bytes, releaseData: { info, _, _ in
            info.map { Unmanaged<SketchHold>.fromOpaque($0).release() }
        }) else { keep.release(); return }
        image = CGImage(width: picture.width, height: picture.height, bitsPerComponent: 8, bitsPerPixel: 32,
                        bytesPerRow: picture.width * 4, space: space,
                        bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
                        provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    }

    private func shrink() {
        let width = Int(Miniatures.width) * 2
        guard page.width > 0, page.height > top, let space = CGColorSpace(name: CGColorSpace.sRGB) else { return }
        let scale = CGFloat(width) / page.width
        // A tab never shows less than 28 points, even for a shorter page.
        let height = min(Int(Miniatures.tallest) * 4, max(top == 0 ? 56 : 1, Int(((page.height - top) * scale).rounded(.up))))
        guard let context = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
                                      space: space, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue) else { return }
        context.setFillColor(paper)
        context.fill(CGRect(x: 0, y: 0, width: width, height: height))
        context.interpolationQuality = .high
        for band in bands where band.size.width > 0 {
            let ratio = CGFloat(width) / band.size.width
            let box = CGRect(x: 0, y: CGFloat(height) - (band.offset - top) * scale - band.size.height * ratio,
                             width: CGFloat(width), height: band.size.height * ratio)
            context.draw(band.image, in: box)
        }
        image = context.makeImage()
        bytes = width * height * 4
    }

    /// Draw the part of the page that starts at a CSS row, scaled to a width.
    func draw(from row: CGFloat, in rect: NSRect, alpha: CGFloat = 1) {
        guard let image, page.width > 0, let context = NSGraphicsContext.current?.cgContext else { return }
        let scale = rect.width / page.width
        let height = CGFloat(image.height) * rect.width / CGFloat(image.width)
        context.saveGState()
        context.clip(to: rect)
        context.setAlpha(alpha)
        // The engine paints from the top. Undo only the flipped view.
        context.translateBy(x: rect.minX, y: rect.minY + (top - row) * scale + height)
        context.scaleBy(x: 1, y: -1)
        context.interpolationQuality = .high
        context.draw(image, in: NSRect(x: 0, y: 0, width: rect.width, height: height))
        context.restoreGState()
    }

    // MARK: Worker

    /// One background worker for the whole app, below the priority of loading
    /// and input. Sixteen restored tabs then paint in turn, not all at once.
    private static let worker = DispatchQueue(label: "local.browser-engine.sketch", qos: .utility)

    /// The result has no image when the page could not be painted.
    func paint(_ delivery: @escaping @MainActor (Sketch) -> Void) {
        Self.worker.async { [self] in
            paint()
            Task { @MainActor in delivery(self) }
        }
    }

    /// Self-tests wait for every earlier picture without sleeping.
    static func settle() async {
        await withCheckedContinuation { next in worker.async { next.resume() } }
        await Task.yield()
        await MainActor.run {}
    }
}
