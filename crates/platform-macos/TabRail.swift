import AppKit

/// A command below the tabs.
final class RailRow: RowButton {
    private let symbol: String

    init(_ symbol: String, _ title: String, _ target: AnyObject?, _ action: Selector?) {
        self.symbol = symbol
        super.init(title, target, action)
        describe(title)
    }

    required init?(coder: NSCoder) { nil }
    override var rounding: CGFloat { 0 }

    override func draw(_ dirtyRect: NSRect) {
        if isEnabled && (hovered || isHighlighted) { paintPlate(Tone.hover.withAlphaComponent(0.6)) }
        Symbol.draw(symbol, in: NSRect(x: 14, y: 0, width: 14, height: bounds.height), Tone.railDetail, size: 11)
        title.draw(in: NSRect(x: 38, y: 0, width: bounds.width - 46, height: bounds.height), Face.text(11), Tone.railDetail)
    }
}

/// Every open page, in one column. Beside a page it is part of the window. In
/// a narrow window the same column opens over the page, so tabs have a
/// single owner.
final class TabRail: Plate {
    static let width: CGFloat = 148
    private static let row: CGFloat = 44

    private weak var owner: ReaderWindow?
    private let privateMode: Bool
    let toggle: SymbolButton
    let newTab: RailRow
    let close: SymbolButton
    let scroll = NSScrollView()
    private let list = Plate()
    let heading = NSTextField(labelWithString: "Private")
    private let note = NSTextField(wrappingLabelWithString: "Visits, closed tabs and page pictures are not kept.")
    private(set) var rows: [TabRow] = []

    init(owner: ReaderWindow) {
        self.owner = owner
        privateMode = owner.privateMode
        toggle = SymbolButton("xmark", "Close Tabs", owner, #selector(owner.toggleRail))
        toggle.size = 11
        newTab = RailRow("plus", "New Tab", owner, #selector(owner.newTab))
        newTab.toolTip = "New Tab (⌘T)"
        close = SymbolButton("xmark", "Close Tab", owner, #selector(owner.closeTab))
        close.size = 9
        super.init(frame: .zero)
        fill = privateMode ? Tone.privateRail : Tone.rail
        movesWindow = true
        heading.font = Face.text(22)
        heading.textColor = Tone.text
        note.font = Face.text(11)
        note.textColor = Tone.detail
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.scrollerStyle = .overlay
        scroll.documentView = list
        scroll.setAccessibilityLabel("Tabs")
        list.addSubview(close)
        // Subview order is the reading order for assistive clients.
        for view in [toggle, heading, note, scroll, newTab] as [NSView] { addSubview(view) }
        for label in [heading, note] { label.isHidden = !privateMode }
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        setAccessibilityLabel(privateMode ? "Private tabs" : "Tabs")
    }

    required init?(coder: NSCoder) { nil }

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
        let titles = Dictionary(grouping: rows, by: \.title).mapValues(\.count)
        for row in rows {
            row.detail = !row.start && titles[row.title, default: 0] > 1 ? row.pageKey : nil
            row.toolTip = row.title
        }
        needsLayout = true
    }

    func reveal(_ row: TabRow) {
        layoutSubtreeIfNeeded()
        list.scrollToVisible(row.frame)
    }

    // MARK: Crowding

    /// Whole pages while they fit, then page tops of one height, then titles.
    /// The selected tab keeps its own picture in every form.
    private func arrange(in space: CGFloat) -> CGFloat {
        let sheets = rows.map(\.whole)
        let chosen = rows.firstIndex { $0.state == .on }
        func total(_ cap: CGFloat) -> CGFloat {
            zip(rows, sheets).reduce(0) { sum, item in
                let (row, sheet) = item
                if sheet == 0 { return sum + Self.row }
                return sum + row.height(sheet: row.state == .on ? sheet : min(sheet, cap))
            }
        }
        var cap = Miniatures.tallest
        if total(cap) > space {
            // Give every background page the same height, down to the point
            // where its heading would no longer show.
            cap = 28
            if total(cap) <= space {
                while cap < Miniatures.tallest, total(cap + 4) <= space { cap += 4 }
            } else { cap = 0 }
        }
        var y: CGFloat = 0
        for (index, row) in rows.enumerated() {
            let sheet = index == chosen ? sheets[index] : min(sheets[index], cap)
            row.form = sheet == 0 ? .title : .picture(sheet)
            let height = sheet == 0 ? Self.row : row.height(sheet: sheet)
            row.frame = NSRect(x: 0, y: y, width: Self.width, height: height)
            y += height
        }
        return y
    }

    override func layout() {
        super.layout()
        toggle.setFrameOrigin(NSPoint(x: bounds.width - 44, y: 0))
        var top: CGFloat = 52
        if privateMode {
            heading.frame = NSRect(x: 14, y: 56, width: bounds.width - 20, height: 28)
            // A short window keeps the word and gives the rest to its tabs.
            note.isHidden = bounds.height < 420
            note.frame = NSRect(x: 14, y: 90, width: bounds.width - 22, height: 44)
            top = note.isHidden ? 92 : 144
        }
        let space = max(Self.row, bounds.height - top - Self.row)
        // A picture can arrive after its tab was brought into view. Growing
        // rows must not then push the selected tab back out.
        let selected = rows.first { $0.state == .on }
        let shown = selected.map { $0.bounds.height > 0 && $0.visibleRect.height >= $0.bounds.height - 1 } ?? false
        let content = arrange(in: space)
        scroll.frame = NSRect(x: 0, y: top, width: bounds.width, height: min(content, space))
        list.frame = NSRect(x: 0, y: 0, width: bounds.width, height: content)
        if let selected {
            close.frame = NSRect(x: bounds.width - 44, y: selected.frame.maxY - 44, width: 44, height: 44)
            if shown { list.scrollToVisible(selected.frame) }
        }
        newTab.frame = NSRect(x: 0, y: scroll.frame.maxY, width: bounds.width, height: Self.row)
    }
}
