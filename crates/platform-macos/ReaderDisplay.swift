import AppKit

extension ReaderBridge {
    func bitmap(for frame: ReaderSnapshot, size: NSSize, scale: CGFloat) -> CGImage? {
        let width = Int(ceil(size.width * scale))
        let height = Int(ceil(size.height * scale))
        guard let handle, width > 0, height > 0, width <= 33_554_432 / height,
              let pixels = reader_pixels(handle, frame.generation, width, height, scale) else { return nil }
        // Rust checked dimensions and allocated this exact stride. Copy now
        // because Core Graphics may retain its provider beyond the next event.
        let bytes = Data(bytes: pixels, count: width * height * 4)
        return Self.image(bytes: bytes, width: width, height: height)
    }

    nonisolated static func image(bytes: Data, width: Int, height: Int) -> CGImage? {
        // A provider can outlive the delivery. Only an exact, bounded RGBA
        // buffer may be retained by Core Graphics.
        guard width > 0, height > 0, width <= 33_554_432 / height,
              bytes.count == width * height * 4,
              let space = CGColorSpace(name: CGColorSpace.sRGB),
              let provider = CGDataProvider(data: bytes as CFData) else { return nil }
        return CGImage(width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32,
                       bytesPerRow: width * 4, space: space,
                       bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
                       provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }
}

extension ReaderSnapshot {
    func viewRect(_ rect: NSRect) -> NSRect {
        NSRect(x: rect.minX * zoom, y: (rect.minY - scroll) * zoom,
               width: rect.width * zoom, height: rect.height * zoom)
    }

    @MainActor
    func draw(_ bitmap: CGImage?, in bounds: NSRect) {
        guard let bitmap, let context = NSGraphicsContext.current?.cgContext else {
            let message = "Unable to draw this page. Try a smaller window or reset zoom."
            (message as NSString).draw(at: NSPoint(x: 12, y: 12), withAttributes: [.foregroundColor: NSColor.labelColor])
            return
        }
        // The engine emits top-down pixels. Undo only the view orientation.
        // Zoom, backing scale and scroll are already in the bitmap.
        context.saveGState()
        context.translateBy(x: 0, y: bounds.height)
        context.scaleBy(x: 1, y: -1)
        context.interpolationQuality = .none
        context.draw(bitmap, in: bounds)
        context.restoreGState()
        drawThumb(in: bounds)
    }

    @MainActor
    func drawThumb(in bounds: NSRect) {
        let height = scene.height * zoom
        if height > bounds.height {
            let thumb = max(25, bounds.height * bounds.height / height)
            let top = (bounds.height - thumb) * scroll * zoom / (height - bounds.height)
            let rect = NSRect(x: bounds.maxX - 8, y: top, width: 5, height: thumb)
            NSColor.tertiaryLabelColor.setFill()
            NSBezierPath(roundedRect: rect, xRadius: 2.5, yRadius: 2.5).fill()
        }
    }
}
