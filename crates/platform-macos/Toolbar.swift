import AppKit

/// The address row. A wide window has one row beside the tabs. A narrow
/// window adds a row above it for the window buttons, the tabs and privacy.
final class Toolbar: Plate {
    static let compactHeight: CGFloat = 88
    /// Text in the trusted rows starts here, above the page's own text.
    static let indent: CGFloat = 136
    static let compactIndent: CGFloat = 132
    let back, forward, reload, more, newTab, toggle: SymbolButton
    let bookmark, library: SymbolButton?
    let tabs: TabChip
    let address: AddressPlate
    let mode: ModeLabel
    let destination = NSTextField(labelWithString: "")
    private let privateMode: Bool
    /// Named only while it holds. This package may ask a network for one page.
    #if LIVE_TRIAL
    private static let trial: String? = "One-page trial"
    #else
    private static let trial: String? = nil
    #endif
    private lazy var height = heightAnchor.constraint(equalToConstant: ChromeLayout.header)
    private(set) var compact = false

    init(owner: ReaderWindow) {
        privateMode = owner.privateMode
        back = SymbolButton("chevron.left", "Back", owner, #selector(owner.goBack))
        forward = SymbolButton("chevron.right", "Forward", owner, #selector(owner.goForward))
        reload = SymbolButton("arrow.clockwise", "Reload", owner, #selector(owner.refresh))
        more = SymbolButton("ellipsis", "More", owner, #selector(owner.showMore(_:)))
        newTab = SymbolButton("plus", "New Tab", owner, #selector(owner.newTab))
        toggle = SymbolButton("sidebar.left", "Keep Tabs Open", owner, #selector(owner.toggleRail))
        let records = owner.library != nil
        bookmark = records ? SymbolButton("bookmark", "Bookmark This Page", owner, #selector(owner.bookmarkPage)) : nil
        library = records ? SymbolButton("books.vertical", "Library", owner, #selector(owner.showLibrary)) : nil
        tabs = TabChip(owner: owner)
        address = AddressPlate(owner.location)
        mode = ModeLabel(Self.trial ?? "Private")
        super.init(frame: .zero)
        fill = privateMode ? Tone.privateBar : Tone.bar
        movesWindow = true
        height.isActive = true
        destination.font = Face.text(11)
        destination.textColor = privateMode ? Tone.text : Tone.signal
        destination.alignment = .right
        destination.lineBreakMode = .byTruncatingTail
        destination.isHidden = true
        // Subview order is the reading order in both arrangements.
        let views: [NSView?] = [toggle, mode, tabs, newTab, back, forward, reload, address, destination, bookmark, library, more]
        views.compactMap { $0 }.forEach(addSubview)
    }

    required init?(coder: NSCoder) { nil }

    /// The first row lines up with the native window buttons.
    private var center: CGFloat = 22

    func arrange(compact: Bool, canPin: Bool, center: CGFloat) {
        self.compact = compact
        self.center = center
        for button in [back, forward, reload, more, bookmark, library] { button?.center = compact ? 22 : center }
        for button in [newTab, toggle] { button.center = center }
        address.center = compact ? 22 : center
        tabs.center = center
        height.constant = compact ? Self.compactHeight : ChromeLayout.header
        for view in [tabs, newTab, more] as [NSView] { view.isHidden = !compact }
        // Beside the tab column, that column names the private window. The
        // trial is named in every arrangement.
        let named = [compact && privateMode ? "Private" : nil, Self.trial].compactMap { $0 }
        mode.stringValue = named.joined(separator: ", ")
        mode.isHidden = named.isEmpty
        toggle.isHidden = !compact || !canPin
        needsLayout = true
    }

    /// Reload and Stop share one place. Only one of them applies at a time.
    func show(loading: Bool, owner: ReaderWindow) {
        reload.symbol = loading ? "xmark" : "arrow.clockwise"
        reload.action = loading ? #selector(owner.stopPage) : #selector(owner.refresh)
        reload.toolTip = loading ? "Stop" : "Reload"
        reload.describe(loading ? "Stop" : "Reload")
    }

    /// Where the focused link leads. It sits away from the address and begins
    /// with a verb, so it cannot pass for the page that is open.
    /// The same quiet place can say what a page lacks while no link has focus.
    func show(destination link: String?, detail: String? = nil) {
        // A link's own text keeps every part except a leading "./", which says
        // nothing about where it goes.
        let text = link.map { "Opens " + ($0.hasPrefix("./") ? $0.dropFirst(2) : $0[...]).prefix(256) } ?? detail ?? ""
        guard destination.stringValue != text else { return }
        destination.stringValue = text
        destination.describe(text)
        destination.isHidden = text.isEmpty
        // Only a link's target has the signal color.
        destination.textColor = link == nil ? Tone.detail : (privateMode ? Tone.text : Tone.signal)
        needsLayout = true
    }

    /// A filled mark means this exact address is already bookmarked.
    func setBookmark(saved: Bool) {
        let name = saved ? "Edit Bookmark" : "Bookmark This Page"
        bookmark?.symbol = saved ? "bookmark.fill" : "bookmark"
        bookmark?.describe(name)
        bookmark?.toolTip = name
    }

    override func draw(_ dirtyRect: NSRect) {
        super.draw(dirtyRect)
        Tone.line.setFill()
        NSRect(x: 0, y: bounds.height - 1, width: bounds.width, height: 1).fill()
    }

    override func layout() {
        super.layout()
        let width = bounds.width
        let row: CGFloat = compact ? 44 : 0
        for (index, button) in [back, forward, reload].enumerated() {
            button.frame = NSRect(x: CGFloat(index) * 44, y: row, width: 44, height: 44)
        }
        var end = width
        for button in (compact ? [more] : [library, bookmark]).compactMap({ $0 }) {
            end -= 44
            button.frame = NSRect(x: end, y: row, width: 44, height: 44)
        }
        for button in [library, bookmark] { button?.isHidden = compact }
        let start = compact ? Self.compactIndent : Self.indent
        // Text keeps a wider margin from the window's edge than a button does.
        end -= end == width ? 16 : 8
        let lift = compact ? 0 : center - 22
        if !compact, !mode.isHidden {
            let label = mode.intrinsicContentSize.width
            mode.frame = NSRect(x: end - label, y: 0, width: label, height: 2 * center)
            end -= label + 16
        }
        if !destination.isHidden {
            // The address always keeps most of the row.
            let room = floor((end - start) * 0.4)
            let label = min(room, destination.stringValue.width(Face.text(11)) + 6)
            destination.frame = NSRect(x: end - label, y: row + 15 + lift, width: label, height: 15)
            end -= label + 16
        }
        address.frame = NSRect(x: start, y: row, width: max(0, end - start), height: 44)
        guard compact else { return }
        newTab.frame = NSRect(x: width - 44, y: 0, width: 44, height: 44)
        // The native window buttons end at 79 points.
        toggle.frame = NSRect(x: 84, y: 0, width: 44, height: 44)
        var left: CGFloat = toggle.isHidden ? 96 : 132
        if !mode.isHidden {
            let label = mode.intrinsicContentSize.width
            mode.frame = NSRect(x: left, y: 0, width: label, height: 2 * center)
            left += label + 12
        }
        tabs.frame = NSRect(x: left, y: 0, width: max(0, width - 48 - left), height: 44)
    }
}

/// A short trusted status in the first row.
final class ModeLabel: NSTextField {
    convenience init(_ text: String) {
        self.init(labelWithString: text)
        font = Face.text(bold: true)
    }

    override var isFlipped: Bool { true }
    override var intrinsicContentSize: NSSize {
        NSSize(width: stringValue.width(font ?? Face.text()) + 2, height: 44)
    }

    override func draw(_ dirtyRect: NSRect) {
        stringValue.draw(in: bounds, font ?? Face.text(), textColor ?? Tone.text)
    }
}

/// Names the open page in a narrow window and opens the tabs over it.
final class TabChip: ChromeButton {
    var count = 0 { didSet { rename() } }
    var page = "" { didSet { needsDisplay = true } }
    var center: CGFloat = 22 { didSet { needsDisplay = true } }

    init(owner: ReaderWindow) {
        super.init("", owner, #selector(owner.openDrawer))
        toolTip = "Show Tabs"
    }

    required init?(coder: NSCoder) { nil }
    private var line: CGFloat { center - 22 }
    override var plate: NSRect { NSRect(x: 0, y: line + 7, width: bounds.width, height: 30) }

    private func rename() {
        title = count == 1 ? "1 tab" : "\(count) tabs"
        describe("Show Tabs, \(count) open")
        needsDisplay = true
    }

    override func draw(_ dirtyRect: NSRect) {
        if hovered || isHighlighted { paintPlate(Tone.hover) }
        let label = title.width(Face.text(11))
        page.draw(in: NSRect(x: 4, y: line, width: bounds.width - label - 40, height: bounds.height),
                  Face.text(bold: true), Tone.text)
        title.draw(in: NSRect(x: bounds.width - label - 24, y: line + 1, width: label, height: bounds.height),
                   Face.text(11), Tone.detail)
        Symbol.draw("chevron.down", in: NSRect(x: bounds.width - 20, y: line + 1, width: 14, height: bounds.height),
                    Tone.detail, size: 8)
    }
}
