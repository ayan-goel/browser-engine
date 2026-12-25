import AppKit

private final class LibraryButton: PlateButton {
    var chosen: () -> Void = {}
    @objc func choose() { chosen() }
}

private final class LibraryToggle: NSObject {
    let changed: () -> Void
    init(_ changed: @escaping () -> Void) { self.changed = changed }
    @objc func choose() { changed() }
}

/// One saved page: a name, its complete address and, for a visit, how far
/// it was read.
final class AddressCell: NSView {
    private let address: String
    private let name: String
    private let note: String
    let showsNote: Bool
    override var isFlipped: Bool { true }

    /// A narrow sheet needs the width for the address and speaks the note only.
    init(_ address: String, label: String, note: String = "", showsNote: Bool = true) {
        self.showsNote = showsNote && !note.isEmpty
        self.address = address
        self.note = note
        name = label.isEmpty ? BundledPage(address)?.title ?? "Page" : label
        super.init(frame: .zero)
        toolTip = name
        setAccessibilityElement(true)
        setAccessibilityRole(.staticText)
        setAccessibilityValue(name + ", " + address + (note.isEmpty ? "" : ", " + note))
        setContentHuggingPriority(.defaultLow, for: .horizontal)
        // The address decides the width. A long name is cut before any key.
        setContentCompressionResistancePriority(.required, for: .horizontal)
    }

    required init?(coder: NSCoder) { nil }
    private var keyWidth: CGFloat { address.width(Face.text(11)) }
    override var intrinsicContentSize: NSSize { NSSize(width: keyWidth + 1 + (showsNote ? 16 + note.width(Face.text(11)) : 0), height: 44) }

    override func draw(_ dirtyRect: NSRect) {
        name.draw(in: NSRect(x: 0, y: 4, width: bounds.width, height: 18), Face.text(bold: true), Tone.text)
        address.draw(in: NSRect(x: 0, y: 23, width: bounds.width, height: 16), Face.text(11), Tone.detail)
        guard showsNote else { return }
        note.draw(in: NSRect(x: keyWidth + 16, y: 23, width: bounds.width - keyWidth - 16, height: 16), Face.text(11), Tone.signal)
    }
}

/// An empty section says so where its rows would begin.
private final class EmptyMark: NSView {
    private let title: String
    override var isFlipped: Bool { true }

    init(_ title: String) {
        self.title = title
        super.init(frame: .zero)
        setAccessibilityElement(true)
        setAccessibilityRole(.staticText)
        setAccessibilityValue(title)
    }

    required init?(coder: NSCoder) { nil }
    override var intrinsicContentSize: NSSize { NSSize(width: NSView.noIntrinsicMetric, height: 44) }

    override func draw(_ dirtyRect: NSRect) { title.draw(in: bounds, Face.text(bold: true), Tone.text) }
}

extension LibraryView {
    func empty(_ title: String) {
        let mark = EmptyMark(title)
        list.addArrangedSubview(mark)
        mark.widthAnchor.constraint(equalTo: list.widthAnchor).isActive = true
    }

    func action(_ title: String, _ handler: @escaping () -> Void) {
        let command = button(title, handler)
        if searchPlate.isHidden {
            optionBar.isHidden = false
            optionBar.addArrangedSubview(command)
        } else {
            tools.isHidden = false
            tools.addArrangedSubview(command)
        }
    }

    func button(_ title: String, _ handler: @escaping () -> Void) -> NSButton {
        let item = LibraryButton(title, nil, #selector(LibraryButton.choose))
        item.target = item
        item.chosen = handler
        return item
    }

    @discardableResult
    func option(_ title: String, _ enabled: Bool, effect: String? = nil,
                _ handler: @escaping (Bool) -> Void) -> NSButton {
        let owner = LibraryToggle { handler(!enabled) }
        let check = CheckButton(title, owner, #selector(LibraryToggle.choose))
        // Controls hold their target weakly. Tie its life to the control.
        objc_setAssociatedObject(check, &toggleOwner, owner, .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
        check.state = enabled ? .on : .off
        check.effect = effect
        check.setAccessibilityHelp(effect)
        check.cell?.setAccessibilityHelp(effect)
        check.describe(title)
        if effect == nil {
            optionBar.isHidden = false
            optionBar.addArrangedSubview(check)
            optionBar.addArrangedSubview(NSView())
        }
        return check
    }

    func row(_ views: [NSView]) {
        let line = NSStackView()
        if views.count > 1 {
            let actions = NSStackView(views: Array(views.dropFirst()))
            actions.spacing = 2
            if views[0] is AddressCell { actions.arrangedSubviews.forEach { ($0 as? PlateButton)?.look = .quiet } }
            // Keep the full key readable alongside the controls at 440 pt.
            if bounds.width < 500 && views.count > 3 {
                line.orientation = .vertical
                line.alignment = .leading
                line.spacing = 0
            }
            line.addArrangedSubview(views[0])
            if line.orientation == .horizontal { line.addArrangedSubview(NSView()) }
            line.addArrangedSubview(actions)
        } else if let only = views.first {
            line.addArrangedSubview(only)
        }
        list.addArrangedSubview(line)
        line.widthAnchor.constraint(equalTo: list.widthAnchor).isActive = true
        if views.count == 1, let only = views.first, only is FieldPlate || only is CheckButton {
            only.widthAnchor.constraint(equalTo: line.widthAnchor).isActive = true
        }
    }

    func address(_ address: String, label: String = "", note: String = "") -> NSView {
        AddressCell(address, label: label, note: note, showsNote: bounds.width >= 500)
    }
}

private var toggleOwner: UInt8 = 0
