import AppKit

// One destination in the profile-free diagnostic. The ordinary reader
// never receives this owner. Rust still validates the navigation ticket.
@MainActor
final class PackagedTab {
    static let color = "fixture://reader/color.html"
    let lease: RenderLease
    init(_ lease: RenderLease) { self.lease = lease }
    private var image: CGImage?
    private weak var drawn: CGImage?

    func commit(_ job: ReaderJobHandle, _ frame: ReaderSnapshot) {
        image = job.lease === lease && frame.url == Self.color ? job.verifiedImage : nil
        drawn = nil
    }

    func draw(_ frame: ReaderSnapshot, in bounds: NSRect) -> Bool {
        guard frame.url == Self.color else { return false }
        // Never paint native fallback pixels for the isolated document.
        guard let image, let context = NSGraphicsContext.current?.cgContext,
              bounds.width == 1024, frame.zoom == 1 else { return true }
        context.saveGState()
        context.clip(to: bounds)
        context.translateBy(x: 0, y: CGFloat(image.height) - frame.scroll)
        context.scaleBy(x: 1, y: -1)
        context.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        context.restoreGState()
        drawn = image
        return true
    }

    enum Mode: String {
        case open = "--verify-renderer-tab"
        case active = "--verify-renderer-active"
        case stop = "--verify-renderer-stop"
        case close = "--verify-renderer-close"
    }

    static func verify(_ mode: Mode) async throws {
        let queue = ReaderQueue()
        let host = ReaderWindow(navigation: queue)
        defer { host.window.close() }
        // The isolated raster is exactly 1024 pixels wide, beside the rail.
        host.window.setContentSize(NSSize(width: 1024 + TabRail.width, height: 640))
        host.window.contentView?.layoutSubtreeIfNeeded()
        // Compare a visible document. A start page would show no address.
        host.newDocument()
        let page = host.page
        let owner = PackagedTab(RenderLease { [weak page] in
            // The launcher has already closed the request pipe. Stop on
            // the reader actor while it is waiting for the raster reply.
            if mode == .active { page?.stopLoading() }
        })
        page.packaged = owner
        let before = try page.snapshot()
        let gate = DeliveryGate()
        queue.beforeDelivery = { await gate.hold() }
        page.open("color.html")
        queue.beforeDelivery = nil
        guard try page.snapshot().pending == color else { throw ReaderBridge.Failure.unavailable }
        // Start a real second read while the isolated tab owns the first
        // queue slot. Hold only its main-actor delivery, never a timed sleep.
        host.previousTab()
        let sibling = host.page
        sibling.open("guide.html")
        await sibling.settle()
        await gate.ready()
        let guide = "fixture://reader/guide.html"
        guard host.page === sibling, host.location.stringValue == guide,
              try page.snapshot().url == before.url, owner.image == nil,
              host.library == nil, !host.window.isVisible else { throw ReaderBridge.Failure.unavailable }
        switch mode {
        case .open: break
        case .active:
            guard owner.lease.wasReaped else { throw ReaderBridge.Failure.unavailable }
        case .stop: page.stopLoading()
        case .close:
            // A retained page outlives a close. Reopen the same object
            // before releasing its retired, already verified delivery.
            host.nextTab()
            host.closeTab()
            host.reopenTab()
            guard host.page === page else { throw ReaderBridge.Failure.unavailable }
            host.previousTab()
        }
        let held = try page.snapshot().generation
        gate.release()
        await page.settle()
        guard host.page === sibling, host.location.stringValue == guide else {
            throw ReaderBridge.Failure.unavailable
        }
        host.nextTab()
        host.window.contentView?.layoutSubtreeIfNeeded()
        let after = try page.snapshot()
        guard page === host.page, after.pending == nil, host.location.stringValue == after.url else {
            throw ReaderBridge.Failure.unavailable
        }
        if mode != .open || after.error != nil {
            guard owner.image == nil, after.url == before.url, after.title == before.title,
                  after.canBack == before.canBack, after.canForward == before.canForward,
                  after.error == (mode == .open ? "Page loading failed." : nil),
                  mode == .open || after.generation == held else {
                throw ReaderBridge.Failure.unavailable
            }
            switch mode {
            case .open: print("Packaged tab retained its original document")
            case .active:
                print("Active renderer stopped and reaped")
                try await owner.recover(page, host)
            case .stop: print("Packaged tab discarded late pixels")
            case .close: print("Reopened tab discarded late pixels")
            }
            return
        }
        guard after.url == color, after.canBack, !after.canForward, let image = owner.image else {
            throw ReaderBridge.Failure.unavailable
        }
        try owner.checkDraw(page, image, "top")
        page.send("scroll", 1800)
        let end = try page.snapshot()
        guard end.scroll > 0, let run = end.scene.runs.first(where: { $0.link != nil }),
              page.bounds.contains(end.viewRect(run.bounds)) else { throw ReaderBridge.Failure.unavailable }
        try owner.checkDraw(page, image, "end")
        host.goBack()
        await page.settle()
        guard try page.snapshot().url == before.url, owner.image == nil else {
            throw ReaderBridge.Failure.unavailable
        }
        print("Packaged tab committed and drew the isolated page")
    }

    private func recover(_ page: ReaderPage, _ host: ReaderWindow) async throws {
        let fresh = PackagedTab(RenderLease(session: lease.session))
        page.packaged = fresh
        page.open("color.html")
        await page.settle()
        let frame = try page.snapshot()
        guard frame.url == Self.color, frame.error == nil, frame.pending == nil,
              host.location.stringValue == Self.color, frame.canBack, !frame.canForward,
              let image = fresh.image else { throw ReaderBridge.Failure.unavailable }
        try fresh.checkDraw(page, image, nil)
        host.goBack()
        await page.settle()
        let home = try page.snapshot()
        guard !home.canBack, home.canForward, home.url == "fixture://reader/index.html",
              fresh.image == nil else { throw ReaderBridge.Failure.unavailable }
        print("Explicit recovery drew a fresh frame on the same launcher")
    }

    private func checkDraw(_ page: ReaderPage, _ expected: CGImage, _ label: String?) throws {
        drawn = nil
        guard let surface = page.bitmapImageRepForCachingDisplay(in: page.bounds) else {
            throw ReaderBridge.Failure.unavailable
        }
        page.cacheDisplay(in: page.bounds, to: surface)
        guard drawn === expected else { throw ReaderBridge.Failure.unavailable }
        guard let label else { return }
        guard let png = surface.representation(using: .png, properties: [:]),
              png.count <= 8 << 20 else { throw ReaderBridge.Failure.unavailable }
        // Only this immutable, synthetic document is eligible. The
        // unsandboxed verifier owns both fixed capture destinations.
        print("packaged-" + label + " " + png.base64EncodedString())
    }
}
