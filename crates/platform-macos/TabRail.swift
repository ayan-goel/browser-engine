import AppKit

/// The pine rail. Beside a wide page it is part of the window. In a compact
/// window the same rail opens over the page, so tabs have a single owner.
final class TabRail: Plate {
    static let width: CGFloat = 232
    static let drawerWidth: CGFloat = 264
    private static let pitch: CGFloat = 46
    private static let listTop: CGFloat = 142

    private weak var owner: ReaderWindow?
    let toggle: SymbolButton
    let newTab: RailRow
    let close: SymbolButton
    let scroll = NSScrollView()
    private let list = Plate()
    private let heading = TabRail.caption("TABS")
    private let count = TabRail.caption("0")
    private let extras: RailExtras
    private let footer: RailFooter
    private(set) var rows: [TabRow] = []

    init(owner: ReaderWindow) {
        self.owner = owner
        toggle = SymbolButton("sidebar.left", "Hide Tabs", owner, #selector(owner.toggleRail),
                              tint: Tone.railText, glow: Tone.railHover)
        newTab = RailRow("plus", "New Tab", owner, #selector(owner.newTab), hint: "⌘T")
        close = SymbolButton("xmark", "Close Tab", owner, #selector(owner.closeTab),
                             tint: Tone.rail, glow: Tone.fixed(0xdedbcd))
        close.size = 11
        extras = RailExtras(owner: owner)
        footer = RailFooter(owner: owner)
        super.init(frame: .zero)
        fill = Tone.rail
        movesWindow = true
        // Native focus rings and scrollers must suit the pine in both modes.
        appearance = NSAppearance(named: .darkAqua)
        count.alignment = .right
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.scrollerStyle = .overlay
        scroll.scrollerKnobStyle = .light
        scroll.documentView = list
        scroll.setAccessibilityLabel("Tabs")
        list.addSubview(close)
        // Subview order is the reading order for assistive clients.
        for view in [toggle, newTab, heading, count, scroll, extras, footer] as [NSView] { addSubview(view) }
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        setAccessibilityLabel("Tabs and Library")
    }

    required init?(coder: NSCoder) { nil }

    static func caption(_ text: String) -> NSTextField {
        let label = NSTextField(labelWithString: text)
        label.font = Face.text(11, .semibold)
        label.textColor = Tone.railDetail
        return label
    }

    func add(_ row: TabRow) {
        rows.append(row)
        list.addSubview(row, positioned: .below, relativeTo: close)
    }

    func remove(_ row: TabRow) {
        rows.removeAll { $0 === row }
        row.removeFromSuperview()
    }

    override func cancelOperation(_ sender: Any?) { owner?.closeDrawer() }

    /// Refresh labels and positions after a tab opens, closes or commits.
    func update() {
        count.stringValue = String(rows.count)
        count.setAccessibilityLabel("\(rows.count) open")
        let titles = Dictionary(grouping: rows, by: \.title).mapValues(\.count)
        for row in rows {
            row.detail = !row.start && titles[row.title, default: 0] > 1 ? row.pageKey : nil
            row.toolTip = row.title
        }
        needsLayout = true
    }

    func reveal(_ row: TabRow) {
        layoutSubtreeIfNeeded()
        list.scrollToVisible(row.frame.insetBy(dx: 0, dy: -8))
    }

    override func layout() {
        super.layout()
        let width = bounds.width - 24
        toggle.setFrameOrigin(NSPoint(x: bounds.width - 52, y: 4))
        newTab.frame = NSRect(x: 12, y: 58, width: width, height: 44)
        heading.frame = NSRect(x: 20, y: 118, width: 80, height: 15)
        count.frame = NSRect(x: bounds.width - 62, y: 118, width: 40, height: 15)
        footer.frame = NSRect(x: 12, y: bounds.height - 48, width: width, height: 44)
        // Keep at least two tabs in view. Everything below them is also in a menu.
        let free = bounds.height - Self.listTop - 56
        extras.isHidden = free - extras.height - 12 < 2 * Self.pitch
        let content = max(0, CGFloat(rows.count) * Self.pitch - 2)
        let height = min(content, extras.isHidden ? free : free - extras.height - 12)
        scroll.frame = NSRect(x: 12, y: Self.listTop, width: width, height: height)
        list.frame = NSRect(x: 0, y: 0, width: width, height: content)
        for (index, row) in rows.enumerated() {
            row.frame = NSRect(x: 0, y: CGFloat(index) * Self.pitch, width: width, height: 44)
            if row.state == .on { close.frame = NSRect(x: width - 38, y: row.frame.minY, width: 38, height: 44) }
        }
        extras.frame = NSRect(x: 12, y: Self.listTop + height + 12, width: width, height: extras.height)
    }
}
