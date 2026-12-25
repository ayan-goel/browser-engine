import AppKit

/// One page whose name or address contains the typed text.
final class MatchRow: RowButton {
    let address: String
    private let query: String
    override var rounding: CGFloat { 0 }

    init(_ name: String, _ address: String, query: String, _ target: MatchList) {
        self.address = address
        self.query = query
        super.init(name, target, #selector(MatchList.choose(_:)))
        describe(name + ", " + address)
    }

    required init?(coder: NSCoder) { nil }

    override func resignFirstResponder() -> Bool {
        (target as? MatchList)?.leaving()
        return super.resignFirstResponder()
    }

    override func draw(_ dirtyRect: NSRect) {
        let focused = window?.firstResponder === self
        if focused || hovered || isHighlighted { Tone.hover.setFill(); bounds.fill() }
        let key = min(bounds.width * 0.55, address.width(Face.text(11)))
        let room = NSRect(x: 8, y: 0, width: bounds.width - key - 32, height: bounds.height)
        let text = NSMutableAttributedString(string: title, attributes: [.font: Face.text(), .foregroundColor: Tone.text])
        let found = (title as NSString).range(of: query, options: .caseInsensitive)
        if found.location != NSNotFound { text.addAttribute(.font, value: Face.text(bold: true), range: found) }
        text.draw(with: NSRect(x: room.minX, y: floor(bounds.midY - 8), width: room.width, height: 17),
                  options: [.usesLineFragmentOrigin, .truncatesLastVisibleLine])
        address.draw(in: NSRect(x: bounds.width - key - 12, y: 1, width: key, height: bounds.height), Face.text(11), Tone.detail)
    }
}

/// Pages that match the address being typed. The list comes from the bundled
/// pages and, in an ordinary window, bookmark names already in memory. No
/// draft leaves this process, and Return in the field still opens only what
/// was typed.
final class MatchList: Plate {
    private weak var owner: ReaderWindow?
    private(set) var rows: [MatchRow] = []

    init(owner: ReaderWindow) {
        self.owner = owner
        super.init(frame: .zero)
        fill = owner.privateMode ? Tone.privateBar : Tone.bar
        isHidden = true
        setAccessibilityElement(true)
        setAccessibilityRole(.list)
        setAccessibilityLabel("Matching pages")
    }

    required init?(coder: NSCoder) { nil }

    static func find(_ text: String, bookmarks: [(key: String, label: String)]) -> [(name: String, address: String)] {
        let query = text.trimmingCharacters(in: .whitespaces)
        guard !query.isEmpty, query.utf8.count <= 128 else { return [] }
        // A bookmark's own name wins, so each page appears once.
        let names = Dictionary(bookmarks.filter { !$0.label.isEmpty }.map { ($0.key, $0.label) }, uniquingKeysWith: { first, _ in first })
        return BundledPage.allCases.compactMap { page in
            let name = names[page.url] ?? page.title
            let fits = [name, page.title, page.url].contains { $0.range(of: query, options: .caseInsensitive) != nil }
            return fits ? (name, page.url) : nil
        }
    }

    func show(_ text: String) {
        rows.forEach { $0.removeFromSuperview() }
        let found = Self.find(text, bookmarks: owner?.library?.state?.bookmarks ?? [])
        rows = found.map { MatchRow($0.name, $0.address, query: text.trimmingCharacters(in: .whitespaces), self) }
        rows.forEach(addSubview)
        isHidden = rows.isEmpty
        place()
    }

    func dismiss() {
        rows.forEach { $0.removeFromSuperview() }
        rows = []
        isHidden = true
    }

    /// Hang from the address row, over the page. The page keeps its size, so
    /// typing never reflows it.
    func place() {
        guard !isHidden, let owner, let root = superview else { return }
        let field = owner.toolbar.address
        let box = field.convert(field.bounds, to: root)
        let height = CGFloat(rows.count) * 44 + 1
        // A narrow window gives the whole row to complete addresses.
        let left = owner.compactChrome ? 0 : max(0, box.minX - 8)
        let width = owner.compactChrome ? root.bounds.width : min(root.bounds.width - left - 8, box.width + 16)
        frame = NSRect(x: left, y: root.isFlipped ? box.maxY : box.minY - height,
                       width: width, height: height)
        for (index, row) in rows.enumerated() {
            row.frame = NSRect(x: 1, y: CGFloat(index) * 44, width: bounds.width - 2, height: 44)
        }
    }

    override func draw(_ dirtyRect: NSRect) {
        super.draw(dirtyRect)
        Tone.line.setFill()
        for edge in [NSRect(x: 0, y: 0, width: 1, height: bounds.height),
                     NSRect(x: bounds.width - 1, y: 0, width: 1, height: bounds.height),
                     NSRect(x: 0, y: bounds.height - 1, width: bounds.width, height: 1)] { edge.fill() }
    }

    /// Moving into the list ends editing. The draft waits, and the address
    /// shows the open page again, so nothing typed can pass for a commit.
    func enter() -> Bool {
        guard let first = rows.first else { return false }
        return window?.makeFirstResponder(first) == true
    }

    /// Close once focus has settled somewhere other than the list or field.
    fileprivate func leaving() {
        DispatchQueue.main.async { [weak self] in self?.settle() }
    }

    func settle() {
        guard let owner, !isHidden else { return }
        let focus = owner.window.firstResponder as? NSView
        if owner.location.currentEditor() == nil, focus?.isDescendant(of: self) != true { dismiss() }
    }

    override func cancelOperation(_ sender: Any?) { owner?.editAddress() }

    @objc func choose(_ row: MatchRow) {
        // A retained row can fire after its list was replaced.
        guard rows.contains(where: { $0 === row }), let owner, owner.tabCount > 0 else { return }
        let address = row.address
        dismiss()
        owner.location.stringValue = address
        owner.submitAddress()
    }
}
