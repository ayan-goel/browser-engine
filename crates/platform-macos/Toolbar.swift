import AppKit

/// The address row. A wide window has one row beside the rail. A compact
/// window adds a row above it for the window buttons, tabs and privacy.
final class Toolbar: Plate {
    static let compactHeight: CGFloat = 98
    let back, forward, reload, home, more, newTab, toggle: SymbolButton
    let tabs: TabChip
    let address: AddressPlate
    let mode: ModeLabel
    private lazy var height = heightAnchor.constraint(equalToConstant: ChromeLayout.header)
    private(set) var compact = false

    init(owner: ReaderWindow) {
        back = SymbolButton("arrow.left", "Back", owner, #selector(owner.goBack))
        forward = SymbolButton("arrow.right", "Forward", owner, #selector(owner.goForward))
        reload = SymbolButton("arrow.clockwise", "Reload", owner, #selector(owner.refresh))
        home = SymbolButton("house", "Home", owner, #selector(owner.goHome))
        more = SymbolButton("ellipsis", "More", owner, #selector(owner.showMore(_:)))
        newTab = SymbolButton("plus", "New Tab", owner, #selector(owner.newTab))
        toggle = SymbolButton("sidebar.left", "Keep Tabs Open", owner, #selector(owner.toggleRail))
        tabs = TabChip(owner: owner)
        address = AddressPlate(owner.location, bookmark: owner.library == nil ? nil
            : SymbolButton("bookmark", "Bookmark This Page", owner, #selector(owner.bookmarkPage)))
        mode = ModeLabel(privateMode: owner.privateMode)
        super.init(frame: .zero)
        fill = Tone.bar
        movesWindow = true
        height.isActive = true
        // Subview order is the reading order in both arrangements.
        for view in [toggle, tabs, mode, newTab, back, forward, reload, home, address, more] as [NSView] {
            addSubview(view)
        }
    }

    required init?(coder: NSCoder) { nil }

    func arrange(compact: Bool, canPin: Bool) {
        self.compact = compact
        height.constant = compact ? Self.compactHeight : ChromeLayout.header
        for view in [tabs, newTab] as [NSView] { view.isHidden = !compact }
        toggle.isHidden = !compact || !canPin
        home.isHidden = compact
        needsLayout = true
    }

    /// Reload and Stop share one place. Only one of them applies at a time.
    func show(loading: Bool, owner: ReaderWindow) {
        reload.symbol = loading ? "xmark" : "arrow.clockwise"
        reload.action = loading ? #selector(owner.stopPage) : #selector(owner.refresh)
        reload.toolTip = loading ? "Stop" : "Reload"
        reload.describe(loading ? "Stop" : "Reload")
    }

    override func draw(_ dirtyRect: NSRect) {
        super.draw(dirtyRect)
        Tone.line.setFill()
        NSRect(x: 0, y: bounds.height - 1, width: bounds.width, height: 1).fill()
    }

    override func layout() {
        super.layout()
        let width = bounds.width
        let row: CGFloat = compact ? 50 : 4
        var x: CGFloat = compact ? 4 : 8
        for button in compact ? [back, forward] : [back, forward, reload, home] {
            button.frame = NSRect(x: x, y: row, width: 44, height: 44)
            x += 44
        }
        more.frame = NSRect(x: width - 48, y: row, width: 44, height: 44)
        let label = mode.intrinsicContentSize.width
        mode.frame = NSRect(x: width - 52 - label, y: 4, width: label, height: 44)
        var end = mode.frame.minX - 12
        if compact {
            reload.frame = NSRect(x: width - 92, y: row, width: 44, height: 44)
            end = reload.frame.minX - 4
            newTab.frame = NSRect(x: width - 48, y: 4, width: 44, height: 44)
            // The native window buttons end at 79 points.
            toggle.frame = NSRect(x: 84, y: 4, width: 44, height: 44)
            tabs.frame = NSRect(x: toggle.isHidden ? 92 : 130, y: 4, width: tabs.intrinsicContentSize.width, height: 44)
        }
        address.frame = NSRect(x: x + (compact ? 4 : 8), y: row, width: max(0, end - x - (compact ? 4 : 8)), height: 44)
    }
}

/// Says that nothing loads from a network, and whether the window is private.
final class ModeLabel: NSTextField {
    private var privateMode = false

    convenience init(privateMode: Bool) {
        #if LIVE_TRIAL
        let reach = "One-page trial"
        #else
        let reach = "Offline"
        #endif
        self.init(labelWithString: privateMode ? "Private · " + reach : reach)
        self.privateMode = privateMode
        font = Face.text(12, .medium)
        textColor = color
    }

    private var color: NSColor { privateMode ? Tone.privacy : Tone.detail }
    override var isFlipped: Bool { true }
    override var intrinsicContentSize: NSSize {
        NSSize(width: stringValue.width(Face.text(12, .medium)) + 29, height: 44)
    }

    override func draw(_ dirtyRect: NSRect) {
        Symbol.draw(privateMode ? "eyeglasses" : "wifi.slash",
                    in: NSRect(x: 0, y: 0, width: 22, height: bounds.height), color, size: 13)
        stringValue.draw(in: NSRect(x: 27, y: 0, width: bounds.width - 27, height: bounds.height),
                         Face.text(12, .medium), color)
    }
}

/// Counts the tabs in a compact window and opens the rail over the page.
final class TabChip: ChromeButton {
    var count = 0 {
        didSet {
            title = count == 1 ? "1 tab" : "\(count) tabs"
            describe("Show Tabs, \(count) open")
            invalidateIntrinsicContentSize()
            superview?.needsLayout = true
        }
    }

    init(owner: ReaderWindow) {
        super.init("", owner, #selector(owner.openDrawer))
        toolTip = "Show Tabs"
    }

    required init?(coder: NSCoder) { nil }
    override var plate: NSRect { bounds.insetBy(dx: 0, dy: 7) }
    override var rounding: CGFloat { 6 }
    override var intrinsicContentSize: NSSize {
        NSSize(width: title.width(Face.text(12, .semibold)) + 42, height: 44)
    }

    override func draw(_ dirtyRect: NSRect) {
        paintPlate(hovered || isHighlighted ? Tone.hover : Tone.field)
        Tone.line.setStroke()
        NSBezierPath(roundedRect: plate.insetBy(dx: 0.5, dy: 0.5), xRadius: 6, yRadius: 6).stroke()
        title.draw(in: NSRect(x: 11, y: 0, width: bounds.width - 30, height: bounds.height),
                   Face.text(12, .semibold), Tone.text)
        Symbol.draw("chevron.down", in: NSRect(x: bounds.width - 25, y: 0, width: 16, height: bounds.height),
                    Tone.text, size: 10)
    }
}
