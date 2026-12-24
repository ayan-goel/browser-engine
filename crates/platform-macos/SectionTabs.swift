import AppKit

/// The Library's three sections under one rule. Each is a radio button to an
/// assistive client, and ⌘1 to ⌘3 choose them in the sheet.
final class SectionTabs: NSView {
    weak var target: AnyObject?
    var action: Selector?
    private var buttons: [SectionButton] = []
    var selectedSegment = 0 { didSet { mark() } }
    var selected: NSButton { buttons[selectedSegment] }
    override var isFlipped: Bool { true }

    init(_ labels: [String]) {
        super.init(frame: .zero)
        buttons = labels.map { SectionButton($0, self, #selector(choose(_:))) }
        buttons.forEach(addSubview)
        mark()
        setAccessibilityElement(true)
        setAccessibilityRole(.radioGroup)
        setAccessibilityLabel("Library sections")
    }

    required init?(coder: NSCoder) { nil }
    override var intrinsicContentSize: NSSize { NSSize(width: NSView.noIntrinsicMetric, height: 44) }

    private func mark() {
        for (index, button) in buttons.enumerated() { button.state = index == selectedSegment ? .on : .off }
    }

    @objc private func choose(_ sender: SectionButton) {
        guard let index = buttons.firstIndex(of: sender) else { return }
        selectedSegment = index
        sendAction(action, to: target)
    }

    @discardableResult
    func sendAction(_ action: Selector?, to target: Any?) -> Bool {
        guard let action else { return false }
        return NSApp.sendAction(action, to: target, from: self)
    }

    override func draw(_ dirtyRect: NSRect) {
        Tone.line.setFill()
        NSRect(x: 0, y: bounds.height - 1, width: bounds.width, height: 1).fill()
    }

    override func layout() {
        super.layout()
        var x: CGFloat = -8
        for button in buttons {
            let width = button.title.width(Face.text(13, .semibold)) + 20
            button.frame = NSRect(x: x, y: 0, width: width, height: bounds.height)
            x += width + 4
        }
    }
}

private final class SectionButton: ChromeButton {
    override var plate: NSRect { bounds.insetBy(dx: 2, dy: 6) }
    override var acceptsFirstResponder: Bool { true }

    override init(_ title: String, _ target: AnyObject?, _ action: Selector?) {
        super.init(title, target, action)
        setButtonType(.pushOnPushOff)
        cell?.setAccessibilityRole(.radioButton)
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        let on = state == .on
        if hovered && !on { paintPlate(Tone.hover) }
        title.draw(in: bounds, Face.text(13, on ? .semibold : .medium), on ? Tone.text : Tone.detail, .center)
        guard on else { return }
        Tone.rust.setFill()
        NSRect(x: 10, y: bounds.height - 3, width: bounds.width - 20, height: 3).fill()
    }
}
