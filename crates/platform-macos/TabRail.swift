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

/// Stops only where a tab begins, so none is ever cut under the window buttons.
private final class RowClip: NSClipView {
    var stops: [CGFloat] = [0]

    override func constrainBoundsRect(_ proposed: NSRect) -> NSRect {
        let y = stops.first { $0 >= proposed.minY - 0.5 } ?? stops.last ?? 0
        return NSRect(x: 0, y: y, width: proposed.width, height: proposed.height)
    }
}

/// Turns the wheel into whole tabs.
private final class RowScroll: NSScrollView {
    private var travel: CGFloat = 0

    override func scrollWheel(with event: NSEvent) {
        guard let clip = contentView as? RowClip else { return }
        if event.phase == .began { travel = 0 }
        travel -= event.scrollingDeltaY * (event.hasPreciseScrollingDeltas ? 1 : 24)
        while abs(travel) >= 24 {
            let now = clip.bounds.minY
            let next = travel > 0 ? clip.stops.first { $0 > now + 0.5 } : clip.stops.last { $0 < now - 0.5 }
            travel -= travel > 0 ? 24 : -24
            if let next { clip.scroll(to: NSPoint(x: 0, y: next)) }
        }
        reflectScrolledClipView(clip)
    }
}

/// Every open page, in one column. Beside a page it is part of the window. In
/// a narrow window the same column opens over the page, so tabs have a
/// single owner.
final class TabRail: Plate {
    static let width: CGFloat = 148
    private static let row: CGFloat = 44
    /// Height of the count of tabs above or below the ones in view.
    private static let edge: CGFloat = 20

    private weak var owner: ReaderWindow?
    private let privateMode: Bool
    let toggle: SymbolButton
    let newTab: RailRow
    let close: SymbolButton
    let scroll: NSScrollView = RowScroll()
    private let clip = RowClip()
    let above = TabRail.count(), below = TabRail.count()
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
        clip.drawsBackground = false
        scroll.contentView = clip
        clip.postsBoundsChangedNotifications = true
        NotificationCenter.default.addObserver(self, selector: #selector(moved), name: NSView.boundsDidChangeNotification, object: clip)
        scroll.documentView = list
        scroll.setAccessibilityLabel("Tabs")
        list.addSubview(close)
        // Subview order is the reading order for assistive clients.
        for view in [toggle, heading, note, above, scroll, below, newTab] as [NSView] { addSubview(view) }
        for label in [heading, note] { label.isHidden = !privateMode }
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        setAccessibilityLabel(privateMode ? "Private tabs" : "Tabs")
    }

    required init?(coder: NSCoder) { nil }

    private static func count() -> NSTextField {
        let label = NSTextField(labelWithString: "")
        label.font = Face.text(11)
        label.textColor = Tone.detail
        label.isHidden = true
        return label
    }

    @objc private func moved() { needsLayout = true }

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
        let chosen = rows.firstIndex { $0.state == .on }
        // Leave the selected page room for its title and the two counts.
        let sheets = rows.enumerated().map { index, row -> CGFloat in
            guard index == chosen, row.whole > 0 else { return row.whole }
            let room = space - 2 * Self.edge - row.height(sheet: 0)
            return room < 40 ? 0 : min(row.whole, room.rounded(.down))
        }
        func total(_ cap: CGFloat) -> CGFloat {
            rows.indices.reduce(0) { sum, index in
                let sheet = index == chosen ? sheets[index] : min(sheets[index], cap)
                return sum + (sheet == 0 ? rows[index].titleHeight : rows[index].height(sheet: sheet))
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
            let height = sheet == 0 ? row.titleHeight : row.height(sheet: sheet)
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
        let shown = selected.map { $0.bounds.height > 0 && $0.visibleRect.contains($0.bounds) } ?? false
        let content = arrange(in: space)
        list.frame = NSRect(x: 0, y: 0, width: bounds.width, height: content)
        if let selected {
            let place = selected.closing
            close.frame = place.frame.offsetBy(dx: 0, dy: selected.frame.minY)
            close.center = place.center
        }
        fit(top, space, content)
        if shown, let selected, content > space {
            list.scrollToVisible(selected.frame)
            fit(top, space, content)
        }
    }

    /// Show whole tabs only, and say how many are out of view on each side.
    private func fit(_ top: CGFloat, _ space: CGFloat, _ content: CGFloat) {
        let crowded = content > space
        // The first count uses the gap under the window buttons.
        let start = crowded ? top + Self.edge - 8 : top
        let room = crowded ? space - 2 * Self.edge + 8 : space
        let tops = rows.map(\.frame.minY)
        let last = tops.first { content - $0 <= room } ?? tops.last ?? 0
        clip.stops = crowded ? tops.filter { $0 <= last } : [0]
        let origin = clip.constrainBoundsRect(clip.bounds).minY
        let end = rows.map(\.frame.maxY).last { $0 <= origin + room + 0.5 } ?? min(content, origin + room)
        scroll.frame = NSRect(x: 0, y: start, width: bounds.width, height: crowded ? end - origin : content)
        if clip.bounds.minY != origin { clip.scroll(to: NSPoint(x: 0, y: origin)) }
        for (label, hidden, word) in [(above, rows.filter { $0.frame.maxY <= origin + 0.5 }.count, "above"),
                                      (below, rows.filter { $0.frame.minY >= end - 0.5 }.count, "below")] {
            label.isHidden = !crowded || hidden == 0
            label.stringValue = "\(hidden) more \(word)"
        }
        above.frame = NSRect(x: 14, y: start - Self.edge + 2, width: bounds.width - 20, height: 15)
        below.frame = NSRect(x: 14, y: bounds.height - Self.row - Self.edge + 3, width: bounds.width - 20, height: 15)
        newTab.frame = NSRect(x: 0, y: crowded ? bounds.height - Self.row : scroll.frame.maxY, width: bounds.width, height: Self.row)
    }
}
