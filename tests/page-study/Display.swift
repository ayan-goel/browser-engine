import AppKit

// Keep this fixed page separate from the normal reader's DOM and local
// history. The renderer supplies pixels but cannot choose a toolbar label.
struct CheckedPixels {
    let address: String
    let pixels: Data
    let bottom: Double
    let link: Range<Double>
}

struct StudyFrame {
    let address: String
    let image: CGImage
    let bottom: Double

    @MainActor init(_ checked: CheckedPixels) throws {
        guard checked.address == "https://fixture.test/color.html", checked.pixels.count == 1024 * 1800 * 4,
              let image = ReaderBridge.image(bytes: checked.pixels, width: 1024, height: 1800) else {
            throw ReaderChecks.Failure("Invalid display payload")
        }
        address = checked.address
        bottom = checked.bottom
        self.image = image
    }

    func snapshot(generation: UInt64, viewport: NSSize, y: Double, replacing: Bool) -> ReaderSnapshot {
        let zoom = max(1, viewport.width) / Double(image.width)
        let height = bottom
        let end = max(0, height - viewport.height / zoom)
        return ReaderSnapshot(
            generation: generation, replacedDocument: replacing, url: address,
            title: "The color of a pixel", canBack: false, canForward: false,
            scroll: min(end, max(0, y)), zoom: zoom, focus: nil, error: nil, pending: nil, failedAddress: nil, retry: 0,
            scene: .init(height: height, links: [], items: [], runs: []))
    }

    static func draw(_ image: CGImage, _ frame: ReaderSnapshot, in bounds: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        // Map the top of the checked frame into a flipped AppKit viewport.
        // Never stretch the page to the viewport height or draw over chrome.
        context.saveGState()
        context.clip(to: bounds)
        context.translateBy(x: 0, y: (Double(image.height) - frame.scroll) * frame.zoom)
        context.scaleBy(x: frame.zoom, y: -frame.zoom)
        context.interpolationQuality = .high
        context.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        context.restoreGState()
    }
}
