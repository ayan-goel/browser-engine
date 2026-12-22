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
