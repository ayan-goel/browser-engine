import AppKit

/// The committed address, its draft while editing, and the page's bookmark.
final class AddressPlate: FieldPlate {
    let bookmark: SymbolButton?
    private let location: ChromeField

    init(_ location: ChromeField, bookmark: SymbolButton?) {
        self.location = location
        self.bookmark = bookmark
        super.init(location, symbol: "doc.text")
        if let bookmark {
            bookmark.size = 13
            addSubview(bookmark)
        }
        location.focusChanged = { [weak self] focused in self?.show(focus: focused) }
    }

    required init?(coder: NSCoder) { nil }
    override var trailing: CGFloat { bookmark?.isHidden == false ? 40 : 10 }

    /// The mark says whether the text is a commit, a draft or an invitation.
    var resting = "doc.text" { didSet { show(focus: focused) } }

    override func show(focus: Bool) {
        super.show(focus: focus)
        symbol = focus && resting == "doc.text" ? "pencil" : resting
    }

    /// A filled mark means this exact address is already bookmarked.
    func setBookmark(saved: Bool) {
        bookmark?.symbol = saved ? "bookmark.fill" : "bookmark"
        bookmark?.describe(saved ? "Edit Bookmark" : "Bookmark This Page")
        bookmark?.toolTip = saved ? "Edit Bookmark" : "Bookmark This Page"
    }

    func setBookmark(hidden: Bool) {
        guard let bookmark, bookmark.isHidden != hidden else { return }
        bookmark.isHidden = hidden
        needsLayout = true
    }

    /// Emphasize where the page comes from. Only a committed address may use
    /// this style. A draft stays plain so it cannot pass for one.
    func show(committed address: String) {
        guard !address.isEmpty else { location.stringValue = ""; return }
        let style = NSMutableParagraphStyle()
        // Preserve the scheme and host when a narrow field cannot show
        // the entire path. Editing still exposes the full value.
        style.lineBreakMode = .byTruncatingTail
        let text = NSMutableAttributedString(string: address, attributes: [
            .font: Face.mono(), .foregroundColor: Tone.detail, .paragraphStyle: style])
        text.addAttributes([.font: Face.mono(12, .semibold), .foregroundColor: Tone.text],
                           range: NSRange(location: 0, length: Self.origin(address).utf16.count))
        location.attributedStringValue = text
    }

    /// The scheme and host of an address, without parsing it a second time.
    static func origin(_ address: String) -> Substring {
        guard let scheme = address.range(of: "://") else { return address.prefix(0) }
        let end = address[scheme.upperBound...].firstIndex { "/?#".contains($0) } ?? address.endIndex
        return address[..<end]
    }

    override func layout() {
        super.layout()
        bookmark?.frame = NSRect(x: bounds.width - 40, y: 0, width: 40, height: bounds.height)
    }
}
