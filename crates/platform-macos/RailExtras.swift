import AppKit

/// A command in the rail, with an optional shortcut at its trailing edge.
final class RailRow: RowButton {
    private let symbol: String
    private let hint: String

    init(_ symbol: String, _ title: String, _ target: AnyObject?, _ action: Selector?, hint: String = "") {
        self.symbol = symbol
        self.hint = hint
        super.init(title, target, action)
        describe(title)
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        if isEnabled && (hovered || isHighlighted) { paintPlate(Tone.railHover) }
        let color = isEnabled ? Tone.railText : Tone.railDetail
        Symbol.draw(symbol, in: NSRect(x: 8, y: 0, width: 23, height: bounds.height), color)
        title.draw(in: NSRect(x: 39, y: 0, width: bounds.width - 87, height: bounds.height), Face.text(), color)
        hint.draw(in: NSRect(x: bounds.width - 48, y: 0, width: 38, height: bounds.height),
                  Face.text(12), Tone.railDetail, .right)
    }
}

/// The Library in an ordinary window. A private window says what it leaves
/// out, in the same place, so the difference is visible before any typing.
final class RailExtras: Plate {
    private let line = Plate(Tone.railLine)
    private let heading: NSTextField
    private let note = NSTextField(wrappingLabelWithString: "No visits, bookmarks or closed tabs are kept from here.")
    private var rows: [RailRow] = []
    private let privateMode: Bool
    let height: CGFloat

    init(owner: ReaderWindow) {
        privateMode = owner.privateMode
        height = owner.privateMode ? 92 : (owner.library == nil ? 0 : 174)
        heading = TabRail.caption(privateMode ? "Private window" : "LIBRARY")
        super.init(frame: .zero)
        clipsToBounds = true
        guard height > 0 else { return }
        addSubview(line)
        addSubview(heading)
        if privateMode {
            heading.font = Face.text(13, .semibold)
            heading.textColor = Tone.lantern
            note.font = Face.text(12)
            note.textColor = Tone.railDetail
            addSubview(note)
        } else {
            rows = [RailRow("bookmark", "Bookmarks", owner, #selector(owner.showLibrary)),
                    RailRow("clock.arrow.circlepath", "History", owner, #selector(owner.showHistory)),
                    RailRow("rectangle.on.rectangle", "Saved Tabs", owner, #selector(owner.showSavedTabs))]
            rows.forEach(addSubview)
        }
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        if privateMode { Symbol.draw("eyeglasses", in: NSRect(x: 8, y: 14, width: 23, height: 20), Tone.lantern) }
    }

    override func layout() {
        super.layout()
        line.frame = NSRect(x: 0, y: 0, width: bounds.width, height: 1)
        if privateMode {
            heading.frame = NSRect(x: 39, y: 15, width: bounds.width - 47, height: 18)
            note.frame = NSRect(x: 8, y: 40, width: bounds.width - 16, height: 48)
            return
        }
        heading.frame = NSRect(x: 8, y: 16, width: bounds.width - 16, height: 15)
        for (index, row) in rows.enumerated() {
            row.frame = NSRect(x: 0, y: 40 + CGFloat(index) * 44, width: bounds.width, height: 44)
        }
    }
}

/// Names the browser at the foot of the rail.
final class RailFooter: Plate {
    private let name = NSTextField(labelWithString: "Offline Reader")
    private let settings: SymbolButton?

    init(owner: ReaderWindow) {
        settings = owner.library == nil ? nil : SymbolButton("slider.horizontal.3", "Settings", owner,
            #selector(owner.showSettings), tint: Tone.railText, glow: Tone.railHover)
        super.init(frame: .zero)
        name.font = Face.text(13, .medium)
        name.textColor = Tone.railText
        addSubview(name)
        if let settings { addSubview(settings) }
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        Symbol.draw("mountain.2.fill", in: NSRect(x: 6, y: 0, width: 27, height: bounds.height), Tone.mountain, size: 16)
    }

    override func layout() {
        super.layout()
        name.frame = NSRect(x: 39, y: 13, width: bounds.width - 87, height: 18)
        settings?.frame = NSRect(x: bounds.width - 40, y: 0, width: 40, height: 44)
    }
}
