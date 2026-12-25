import AppKit

/// Owns the engine's allocation. An image can outlive its view, so the last
/// of the two frees it.
private final class SketchHold: @unchecked Sendable {
    let pointer: OpaquePointer
    init(_ pointer: OpaquePointer) { self.pointer = pointer }
    deinit { sketch_free(pointer) }
}

/// One picture of a whole page, or of the band of a long page around the
/// reader's place. The engine's own memory backs the image without a copy.
final class Sketch: @unchecked Sendable {
    // INVARIANT: The worker finishes before the main actor reads any field,
    // and nothing changes them afterwards.
    private let hold: SketchHold
    private(set) var image: CGImage?
    /// The layout's size in CSS pixels, and the first row in the picture.
    private(set) var page = NSSize.zero
    private(set) var top: CGFloat = 0
    private(set) var bytes = 0

    private init(_ pointer: OpaquePointer) { hold = SketchHold(pointer) }

    @MainActor
    static func copy(_ reader: ReaderPage, width: Int, height: Int, top: CGFloat) -> Sketch? {
        reader.sketch(width, height, top).map { Sketch($0) }
    }

    static func bundled(_ page: BundledPage, layout: CGFloat, width: Int, height: Int) -> Sketch? {
        sketch_bundled(page.rawValue, layout, width, height).map { Sketch($0) }
    }

    func place(_ row: CGFloat) -> SketchPlace { sketch_place(hold.pointer, row) }

    private func paint() {
        precondition(!Thread.isMainThread)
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
