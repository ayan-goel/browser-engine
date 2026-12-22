import AppKit

private let wake: ScriptWake = { context, event in
    let stage = Unmanaged<ScriptStage>.fromOpaque(context!).takeUnretainedValue()
    // The reading thread owns no tab state. The event waits on the same
    // queue as native input, so navigation can always overtake it.
    let value = Int(bitPattern: event)
    DispatchQueue.main.async { MainActor.assumeIsolated { stage.receive(value) } }
}

/// Displays script frames beside the reader. Each document of the native
/// page owns one worker, and its commit retires the previous one.
@MainActor
final class ScriptStage: NSView {
    static let size = NSSize(width: 320, height: 100)
    let tab: OpaquePointer
    var fixtures: [String: String] = [:]
    var holding = false
    private(set) var held: [Int] = []
    private(set) var refused = 0
    private(set) var phase: UInt8 = 0
    private(set) var image: CGImage?
    private var observing = false

    override var isFlipped: Bool { true }

    init(worker: String) {
        tab = script_tab_new(worker)
        super.init(frame: NSRect(origin: .zero, size: Self.size))
    }

    required init?(coder: NSCoder) { nil }

    func follow(_ page: ReaderPage) {
        let present = page.onPresent
        page.onPresent = { [weak self] frame in
            present?(frame)
            guard let self, frame.replacedDocument else { return }
            // Bind to the native commit, not the request. A stopped or
            // failed navigation must keep the displayed document running.
            if let name = fixtures[frame.url] {
                phase = 0
                script_tab_open(tab, name, Unmanaged.passUnretained(self).toOpaque(), wake)
                update()
            } else {
                retire()
            }
        }
    }

    func retire() {
        script_tab_retire(tab)
        update()
    }

    func send(turn: Bool) -> Bool {
        phase = 0
        return script_tab_send(tab, turn)
    }

    fileprivate func receive(_ event: Int) {
        if holding { held.append(event) } else { deliver(event) }
    }

    func releaseHeld() {
        holding = false
        let events = held
        held = []
        events.forEach(deliver)
    }

    private func deliver(_ value: Int) {
        let event = OpaquePointer(bitPattern: value)!
        let kind = script_event_kind(event)
        guard script_tab_deliver(tab, event) else {
            refused += 1
            return
        }
        phase = kind
        update()
    }

    private func update() {
        image = script_tab_pixels(tab).flatMap { pixels in
            let bytes = Data(bytes: pixels, count: 320 * 100 * 4)
            return ReaderBridge.image(bytes: bytes, width: 320, height: 100)
        }
        needsDisplay = true
    }

    override func draw(_ dirtyRect: NSRect) {
        NSColor.white.setFill()
        dirtyRect.fill()
        guard let image, let context = NSGraphicsContext.current?.cgContext else { return }
        // Core Graphics images start at the bottom. Flip within this view.
        context.translateBy(x: 0, y: bounds.height)
        context.scaleBy(x: 1, y: -1)
        context.draw(image, in: bounds)
    }

    /// Bytes AppKit draws for this view, taken without ordering a window.
    func capture() -> Data {
        let bitmap = bitmapImageRepForCachingDisplay(in: bounds)!
        cacheDisplay(in: bounds, to: bitmap)
        return Data(bytes: bitmap.bitmapData!, count: bitmap.bytesPerRow * bitmap.pixelsHigh)
    }

    func save(_ name: String) throws {
        let bitmap = bitmapImageRepForCachingDisplay(in: bounds)!
        cacheDisplay(in: bounds, to: bitmap)
        let data = bitmap.representation(using: .png, properties: [:])!
        try data.write(to: URL(fileURLWithPath: "target/script-shell/\(name).png"), options: .atomic)
    }
}
