import AppKit

final class ReaderPage: NSView {
    private let bridge = ReaderBridge()
    private let navigation: ReaderQueue
    private(set) var lastDelivery: DispatchGroup?
    #if NAVIGATION_PROBE
    var nextReply: FixtureReply?
    var probeCounts: ReaderCounts { reader_probe_counts(bridge.handle) }
    #endif

    init(navigation: ReaderQueue) {
        self.navigation = navigation
        super.init(frame: .zero)
    }

    required init?(coder: NSCoder) { nil }

    #if PAGE_STUDY
    var studyReload: TabReload?
    private var checked: StudyFrame?

    func finishReload(_ job: ReaderJobHandle, pixels: Data?) throws -> Bool {
        guard acceptsStudyFrame, let studyReload,
              let frame = try studyReload.finish(job, pixels: pixels, bridge: bridge) else { return false }
        present(frame)
        return true
    }

    private var acceptsStudyFrame = true

    func retireStudyDelivery() {
        acceptsStudyFrame = false
        studyReload = nil
    }

    func admit(_ frame: StudyFrame, generation: UInt64) -> Bool {
        guard acceptsStudyFrame, let current, checked == nil, current.pending == nil,
              current.generation == generation, generation < UInt64.max else { return false }
        checked = frame
        present(frame.snapshot(generation: generation + 1, viewport: bounds.size, y: 0, replacing: true))
        return true
    }
    #endif

    #if PACKAGED_RENDERER
    var packaged: PackagedTab?
    #endif
    #if LIVE_PATH
    // Only the trial app of ADR 244 has a second source of pages.
    private(set) lazy var live = LiveTab(self)

    /// Show a frame that the live session already joined with this reader.
    func install(_ frame: ReaderSnapshot) { show(frame) }

    /// Stop the bundled half without showing its frame.
    func stopBundled() {
        guard let frame = try? bridge.send("stop", 0, 0) else { return }
        navigation.removeWaiting(for: self)
        live.settled(frame)
    }
    #endif
    private var bitmap: CGImage?
    private var current: ReaderSnapshot?
    var onPresent: ((ReaderSnapshot) -> Void)?
    var onFailure: ((Error) -> Void)?

    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }

    func snapshot() throws -> ReaderSnapshot {
        guard let current else { throw ReaderBridge.Failure.unavailable }
        return current
    }

    /// Page pixels under a rectangle of this view, as last drawn.
    func pixels(in rect: NSRect) -> CGImage? {
        guard let bitmap, bounds.width > 0 else { return nil }
        let scale = CGFloat(bitmap.width) / bounds.width
        let box = CGRect(x: rect.minX * scale, y: rect.minY * scale, width: rect.width * scale, height: rect.height * scale)
        return bitmap.cropping(to: box.integral)
    }

    /// The bundled reader always has its whole layout.
    var drawn: Int {
        #if LIVE_PATH
        return live.drawn
        #else
        return 0
        #endif
    }

    /// Copy the layout on screen for a picture. The page is left untouched.
    func sketch(_ width: Int, _ height: Int, _ top: CGFloat) -> OpaquePointer? {
        guard let handle = bridge.handle, let current else { return nil }
        return reader_sketch(handle, current.generation, width, height, top)
    }

    func open(_ address: String) {
        // The C boundary truncates at NUL. Reject the entire input through
        // the normal invalid-address path instead of opening a valid prefix.
        let invalid = address.utf8.count > 4096 || address.utf8.contains(0)
        send(invalid ? "open:" : "open:" + address)
    }

    func send(_ action: String, _ a: Double = 0, _ b: Double = 0) {
        #if LIVE_PATH
        if live.takes(action, a, b) { return }
        #endif
        #if PAGE_STUDY
        // The fixed raster has no local DOM. Never dispatch input against
        // the home document that occupied this tab before delivery.
        if let checked, let current {
            guard action == "scroll" || action == "resize" else { return }
            let y = current.scroll + (action == "scroll" ? a / current.zoom : 0)
            present(checked.snapshot(generation: current.generation, viewport: bounds.size,
                                     y: y, replacing: false))
            return
        }
        #endif
        do {
            let frame = try bridge.send(action, a, b)
            if frame.pending == nil {
                navigation.removeWaiting(for: self)
                #if PAGE_STUDY
                studyReload?.retirePending()
                #endif
            }
            present(frame)
            if let job = bridge.dispatch() {
                #if PAGE_STUDY
                if (action == "reload" || action.hasPrefix("retry:")), let studyReload {
                    studyReload.begin(job)
                    return
                }
                #endif
                #if NAVIGATION_PROBE
                job.reply = nextReply
                nextReply = nil
                #endif
                #if PACKAGED_RENDERER
                if frame.pending == PackagedTab.color { job.lease = packaged?.lease }
                #endif
                lastDelivery = navigation.submit(job, for: self)
            }
        } catch {
            onFailure?(error)
        }
    }

    func stopLoading() {
        // A retained tab must not reopen with the failed destination of
        // an earlier read, even when that error never offered a retry.
        if current?.pending != nil || current?.failedAddress != nil { send("stop") }
        #if PACKAGED_RENDERER
        packaged?.lease.stop()
        #endif
    }

    private func present(_ frame: ReaderSnapshot) {
        #if LIVE_PATH
        show(live.compose(frame))
        #else
        show(frame)
        #endif
    }

    private func show(_ frame: ReaderSnapshot) {
        bitmap = nil
        current = frame
        onPresent?(frame)
        needsDisplay = true
        window?.invalidateCursorRects(for: self)
    }

    func deliver(_ job: ReaderJobHandle) {
        do {
            #if NAVIGATION_PROBE
            // Attempt normal delivery even after a synthetic reply retires
            // this job. The original result must fail the Rust ticket check.
            if let reply = job.reply, let (frame, next) = try bridge.respond(reply, to: job) {
                present(frame)
                if let next { lastDelivery = navigation.submit(next, for: self) }
            }
            #endif
            // A retired result cannot even invalidate the displayed bitmap.
            if let frame = try bridge.deliver(job) {
                #if PAGE_STUDY
                if frame.replacedDocument { studyReload = nil }
                #elseif PACKAGED_RENDERER
                if frame.replacedDocument { packaged?.commit(job, frame) }
                #endif
                present(frame)
            }
        } catch {
            onFailure?(error)
        }
    }

    override func setFrameSize(_ newSize: NSSize) {
        let changed = newSize != frame.size
        super.setFrameSize(newSize)
        if changed && newSize.width > 0 && newSize.height > 0 {
            send("resize", newSize.width, newSize.height)
        }
    }

    override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        bitmap = nil
        needsDisplay = true
        #if LIVE_PATH
        // Another display can need another density at the same size.
        if bounds.width > 0, bounds.height > 0 { send("resize", bounds.width, bounds.height) }
        #endif
    }

    override func draw(_ dirtyRect: NSRect) {
        NSColor.textBackgroundColor.setFill()
        dirtyRect.fill()
        guard let current else { return }
        #if PAGE_STUDY
        if let image = studyReload?.image ?? checked?.image {
            StudyFrame.draw(image, current, in: bounds)
            studyReload?.drawn = image
            return
        }
        #elseif PACKAGED_RENDERER
        if packaged?.draw(current, in: bounds) == true { return }
        #elseif LIVE_PATH
        if live.draw(current, in: bounds, backing: window?.backingScaleFactor ?? 1) { return }
        #endif
        if bitmap == nil {
            bitmap = bridge.bitmap(for: current, size: bounds.size,
                                   scale: window?.backingScaleFactor ?? 1)
        }
        current.draw(bitmap, in: bounds)
    }

    override func resetCursorRects() {
        guard let current else { return }
        for item in current.scene.items where item.link != nil && !item.visible.isEmpty {
            let box = current.viewRect(item.projected).intersection(visibleRect)
            if !box.isEmpty { addCursorRect(box, cursor: .pointingHand) }
        }
    }

    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(self)
        // The engine applies its scroll offset during hit testing. Sending
        // document positions here would map each click twice after scrolling.
        let point = convert(event.locationInWindow, from: nil)
        send("click", point.x, point.y)
    }

    override func scrollWheel(with event: NSEvent) {
        let pointsPerUnit: CGFloat = event.hasPreciseScrollingDeltas ? 1 : 24
        #if LIVE_PATH
        if live.shown != nil {
            send("scroll", -event.scrollingDeltaY * pointsPerUnit, -event.scrollingDeltaX * pointsPerUnit)
            return
        }
        #endif
        send("scroll", -event.scrollingDeltaY * pointsPerUnit)
    }

    override func keyDown(with event: NSEvent) {
        #if LIVE_PATH
        if live.shown != nil, (event.keyCode == 123 || event.keyCode == 124),
           event.modifierFlags.intersection([.command, .option, .control, .shift]).isEmpty {
            send("scroll", 0, event.keyCode == 123 ? -40 : 40)
            return
        }
        #endif
        let page = max(1, bounds.height - 40)
        switch event.keyCode {
        case 53: stopLoading()
        case 48: send(event.modifierFlags.contains(.shift) ? "previous" : "next")
        case 36, 76: send("activate")
        case 125: send("scroll", 40)
        case 126: send("scroll", -40)
        case 116: send("scroll", -page)
        case 121: send("scroll", page)
        case 49: send("scroll", event.modifierFlags.contains(.shift) ? -page : page)
        case 115: send("scroll", -(current?.scroll ?? 0) * (current?.zoom ?? 1))
        case 119: send("scroll", (current?.scene.height ?? 0) * (current?.zoom ?? 1))
        default: super.keyDown(with: event)
        }
    }
}
