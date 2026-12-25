import AppKit

/// Repaints the current find result in white on the signal color. A tint
/// would keep the page's own text color and could leave the one word being
/// looked for as the hardest to read.
enum FindMark {
    static func draw(_ pixels: CGImage?, in rect: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        Tone.mark.setFill()
        rect.fill()
        guard let pixels, let image = recolor(pixels) else { return }
        context.saveGState()
        context.translateBy(x: rect.minX, y: rect.maxY)
        context.scaleBy(x: 1, y: -1)
        context.interpolationQuality = .none
        context.draw(image, in: NSRect(origin: .zero, size: rect.size))
        context.restoreGState()
    }

    /// Keep each letter's shape and soft edge, and replace both colors. The
    /// corner is the page's background, and the pixel farthest from it is ink.
    static func recolor(_ source: CGImage) -> CGImage? {
        let width = source.width, height = source.height
        guard width > 0, height > 0, width <= 4_194_304 / height, let space = CGColorSpace(name: CGColorSpace.sRGB),
              let context = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
                                      space: space, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue) else { return nil }
        context.draw(source, in: CGRect(x: 0, y: 0, width: width, height: height))
        guard let bytes = context.data?.bindMemory(to: UInt8.self, capacity: width * height * 4) else { return nil }
        func color(_ index: Int) -> [Int] { (0..<3).map { Int(bytes[index * 4 + $0]) } }
        let ground = color(0)
        var ink = ground, reach = 0
        for index in 0..<(width * height) {
            let distance = zip(color(index), ground).reduce(0) { $0 + abs($1.0 - $1.1) }
            if distance > reach { (ink, reach) = (color(index), distance) }
        }
        let axis = zip(ink, ground).map { $0 - $1 }
        let length = max(1, axis.reduce(0) { $0 + $1 * $1 })
        guard let back = Tone.mark.usingColorSpace(.sRGB), let front = Tone.onMark.usingColorSpace(.sRGB) else { return nil }
        let from = [back.redComponent, back.greenComponent, back.blueComponent]
        let to = [front.redComponent, front.greenComponent, front.blueComponent]
        for index in 0..<(width * height) {
            let along = zip(zip(color(index), ground).map { $0 - $1 }, axis).reduce(0) { $0 + $1.0 * $1.1 }
            // A word on one flat color has no ink. It stays plain background.
            let share = reach < 40 ? 0 : min(1, max(0, CGFloat(along) / CGFloat(length)))
            for part in 0..<3 { bytes[index * 4 + part] = UInt8((255 * (from[part] + (to[part] - from[part]) * share)).rounded()) }
        }
        return context.makeImage()
    }
}
