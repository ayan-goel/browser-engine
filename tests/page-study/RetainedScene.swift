import AppKit

@MainActor
struct RetainedScene {
    private let before: ReaderSnapshot
    private let image: CGImage
    private let visible: Data
    private let delivery: DispatchGroup?

    init(_ page: ReaderPage, _ reload: TabReload, fullHeight: CGFloat) throws {
        // Hiding the loading line expands the viewport. Focus can scroll to
        // the bottom, so establish the final scroll limit before acting.
        page.window?.contentView?.layoutSubtreeIfNeeded()
        require(fullHeight > 0 && page.bounds.height == fullHeight, "unsettled tab viewport")
        page.send("next")
        page.send("scroll", 30)
        before = try page.snapshot()
        guard let current = reload.image, before.focus != nil, before.scroll > 0,
              before.canBack, before.canForward, before.error == nil, before.pending == nil else {
            throw ReaderChecks.Failure("No signed scene")
        }
        image = current
        visible = try Self.capture(page)
        delivery = page.lastDelivery
    }

    func verify(_ host: ReaderWindow, _ page: ReaderPage, _ reload: TabReload, error: String?) throws {
        host.window.contentView?.layoutSubtreeIfNeeded()
        let frame = try page.snapshot()
        require(host.page === page && host.visibleIssue == error && host.location.stringValue == frame.url &&
                host.back.isEnabled && host.forward.isEnabled && !host.window.isVisible, "wrong reader state")
        require(frame.url == TabReload.color && frame.title == before.title && frame.pending == nil &&
                frame.error == error, "document identity changed")
        require(frame.canBack && frame.canForward, "history changed")
        require(frame.scroll == before.scroll, "scroll changed")
        require(frame.scene.links == before.scene.links && frame.scene.height == before.scene.height,
                "document extent or links changed")
        require(frame.scene.runs.map(\.text) == before.scene.runs.map(\.text),
                "retained text changed")
        require(frame.scene.runs.map(\.bounds) == before.scene.runs.map(\.bounds),
                "retained geometry changed")
        require(page.lastDelivery === delivery && reload.pending == nil, "unexpected retry")
        if error != nil {
            require(reload.image === image && frame.focus == before.focus, "lost image or focus")
        } else {
            require(reload.image != nil && reload.image !== image, "missing fresh pixels")
        }
        require(try Self.capture(page) == visible, "displayed pixels changed")
    }

    private static func capture(_ page: ReaderPage) throws -> Data {
        // The existing issue label takes vertical space. Compare the same
        // 1024 × 400 pt region of page content in every offscreen state.
        let area = NSRect(x: 0, y: 0, width: 1024, height: 400)
        guard page.bounds.width == area.width, page.bounds.contains(area),
              let rep = page.bitmapImageRepForCachingDisplay(in: area) else {
            throw ReaderChecks.Failure("Unexpected tab viewport")
        }
        // A locally painted fallback could also match itself across two
        // captures. Require this draw to consume the exact signed image.
        guard let reload = page.studyReload, let image = reload.image else {
            throw ReaderChecks.Failure("Unsigned scene")
        }
        reload.drawn = nil
        page.cacheDisplay(in: area, to: rep)
        require(reload.drawn === image, "reader did not draw signed pixels")
        guard let bytes = rep.bitmapData else { throw ReaderChecks.Failure("Missing tab capture") }
        return Data(bytes: bytes, count: rep.bytesPerRow * rep.pixelsHigh)
    }
}
