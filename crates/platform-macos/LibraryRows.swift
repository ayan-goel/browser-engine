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

/// One saved page: its number, a name, and always its complete address.
final class AddressCell: NSView {
    private let address: String
    private let name: String
    override var isFlipped: Bool { true }

    init(_ address: String, label: String) {
        self.address = address
        name = label.isEmpty ? Chapter(address)?.title ?? "Page" : label
        super.init(frame: .zero)
        toolTip = name
        setAccessibilityElement(true)
        setAccessibilityRole(.staticText)
        setAccessibilityValue(name + ", " + address)
        setContentHuggingPriority(.defaultLow, for: .horizontal)
        // The address decides the width. A long name is cut before any key.
        setContentCompressionResistancePriority(.required, for: .horizontal)
    }

    required init?(coder: NSCoder) { nil }
    override var intrinsicContentSize: NSSize { NSSize(width: address.width(Face.mono(11)) + 37, height: 44) }

    override func draw(_ dirtyRect: NSRect) {
        PageMark.draw(Chapter(address), at: NSPoint(x: 1, y: 9))
        name.draw(in: NSRect(x: 36, y: 5, width: bounds.width - 36, height: 19), Face.text(13, .semibold), Tone.text)
        address.draw(in: NSRect(x: 36, y: 23, width: bounds.width - 36, height: 16), Face.mono(11), Tone.detail)
    }
}

/// An empty section says so where its rows would be. The line below still
/// explains how to fill it.
private final class EmptyMark: NSView {
    private let symbol: String
    private let title: String
    override var isFlipped: Bool { true }

    init(_ symbol: String, _ title: String) {
        self.symbol = symbol
        self.title = title
        super.init(frame: .zero)
        setAccessibilityElement(true)
        setAccessibilityRole(.staticText)
        setAccessibilityValue(title)
    }

    required init?(coder: NSCoder) { nil }
    override var intrinsicContentSize: NSSize { NSSize(width: NSView.noIntrinsicMetric, height: 116) }

    override func draw(_ dirtyRect: NSRect) {
        Symbol.draw(symbol, in: NSRect(x: 0, y: 24, width: bounds.width, height: 40), Tone.rust, size: 26)
        title.draw(in: NSRect(x: 0, y: 72, width: bounds.width, height: 24), Face.title(17), Tone.text, .center)
    }
}

extension LibraryView {
    func empty(_ symbol: String, _ title: String) {
        let mark = EmptyMark(symbol, title)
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
    func option(_ title: String, _ enabled: Bool, effect: String? = nil, symbol: String? = nil,
                _ handler: @escaping (Bool) -> Void) -> NSButton {
        let owner = LibraryToggle { handler(!enabled) }
        let check = ToggleButton(title, owner, #selector(LibraryToggle.choose))
        // Controls hold their target weakly. Tie its life to the control.
        objc_setAssociatedObject(check, &toggleOwner, owner, .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
        check.state = enabled ? .on : .off
        check.effect = effect
        check.symbol = symbol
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
            for (index, button) in actions.arrangedSubviews.compactMap({ $0 as? PlateButton }).enumerated() {
                button.look = index == 0 ? .filled : .plain
            }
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
        let divider = Plate(Tone.line)
        divider.heightAnchor.constraint(equalToConstant: 1).isActive = true
        list.addArrangedSubview(divider)
        for view in [line, divider] {
            view.widthAnchor.constraint(equalTo: list.widthAnchor).isActive = true
        }
        if views.count == 1, let only = views.first, only is FieldPlate || only is ToggleButton {
            only.widthAnchor.constraint(equalTo: line.widthAnchor).isActive = true
        }
    }

    func address(_ address: String, label: String = "") -> NSView { AddressCell(address, label: label) }
}

private var toggleOwner: UInt8 = 0
