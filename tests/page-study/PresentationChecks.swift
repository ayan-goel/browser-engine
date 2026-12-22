import AppKit

@MainActor
final class PresentationChecks {
    private let host = ReaderWindow()
    private let destination: ReaderPage
    private let before: ReaderSnapshot

    init() throws {
        host.newTab()
        destination = host.page
        before = try host.page.snapshot()
        // Keep the first tab selected while the second one loads. No late
        // result may repoint an unrelated address field or steal its focus.
        host.previousTab()
    }

    func finish(_ result: CheckedPixels) throws {
        defer { host.window.close() }
        let old = try host.page.snapshot()
        let frame = try StudyFrame(result)
        require(!destination.admit(frame, generation: before.generation + 1), "wrong generation")
        require(try destination.snapshot().url == before.url, "premature address")
        require(destination.admit(frame, generation: before.generation), "delivery refused")
        require(!destination.admit(frame, generation: before.generation), "duplicate delivery")
        require(host.page !== destination && host.location.stringValue == old.url &&
                host.window.title == old.title, "background commit changed selection")
        host.nextTab()
        require(host.page === destination && host.location.stringValue == frame.address &&
                host.window.title == "The color of a pixel", "address and content diverged")
        try capture("top")
        host.page.send("scroll", 1800)
        let end = try host.page.snapshot()
        let visibleBottom = end.scroll + host.page.bounds.height / end.zoom
        require(end.scroll > 0 && end.scroll <= result.link.lowerBound &&
                visibleBottom >= result.link.upperBound &&
                abs(visibleBottom - result.bottom) < 0.01, "return link clipped at final scroll")
        try capture("end")
        host.closeTab()
        require(host.tabCount == 1 && host.location.stringValue == old.url, "lost original tab")
        host.newTab()
        let closed = host.page
        let retired = try closed.snapshot().generation
        host.closeTab()
        host.reopenTab()
        require(host.page === closed && !closed.admit(frame, generation: retired),
                "late pixels reached a reopened reader")
        fputs("Native tab presented checked pixels and final URL, scrolled and closed\n", stderr)
    }

    private func capture(_ label: String) throws {
        guard let root = host.window.contentView else { throw ReaderChecks.Failure("No window") }
        root.layoutSubtreeIfNeeded()
        guard let bitmap = root.bitmapImageRepForCachingDisplay(in: root.bounds) else {
            throw ReaderChecks.Failure("Cannot capture window")
        }
        root.cacheDisplay(in: root.bounds, to: bitmap)
        guard let png = bitmap.representation(using: .png, properties: [:]), png.count <= 8 << 20 else {
            throw ReaderChecks.Failure("Invalid capture")
        }
        // The signed test client never needs permission to write outside
        // its container. The driver retains only these two fixture captures.
        print("capture-\(label) " + png.base64EncodedString())
    }
}
