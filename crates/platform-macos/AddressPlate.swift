import AppKit

/// The committed address, or its draft while editing.
final class AddressPlate: FieldPlate {
    private let location: ChromeField

    init(_ location: ChromeField) {
        self.location = location
        super.init(location, quiet: true)
        location.focusChanged = { [weak self] focused in self?.show(focus: focused) }
    }

    required init?(coder: NSCoder) { nil }

    /// Emphasize where the page comes from. Only a committed address may use
    /// this style. A draft stays plain so it cannot pass for one.
    func show(committed address: String) {
        guard !address.isEmpty else { location.stringValue = ""; return }
        let style = NSMutableParagraphStyle()
        // Preserve the scheme and host when a narrow field cannot show
        // the entire path. Editing still exposes the full value.
        style.lineBreakMode = .byTruncatingTail
        let text = NSMutableAttributedString(string: address, attributes: [
            .font: Face.text(), .foregroundColor: Tone.detail, .paragraphStyle: style])
        text.addAttribute(.foregroundColor, value: Tone.text,
                          range: NSRange(location: 0, length: Self.origin(address).utf16.count))
        location.attributedStringValue = text
    }

    /// The scheme and host of an address, without parsing it a second time.
    static func origin(_ address: String) -> Substring {
        guard let scheme = address.range(of: "://") else { return address.prefix(0) }
        let end = address[scheme.upperBound...].firstIndex { "/?#".contains($0) } ?? address.endIndex
        return address[..<end]
    }
}
