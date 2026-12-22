import AppKit

private final class DecisionButton: NSButton {
    var perform: () -> Void = {}
    @objc func choose() { perform() }
}

final class DecisionView: NSView {
    let origin = NSTextField(labelWithString: "")
    let mode = NSTextField(labelWithString: "")
    let heading = NSTextField(labelWithString: "")
    let detail = NSTextField(labelWithString: "")
    private let rule = NSBox()
    private(set) var buttons: [NSButton] = []

    override var isFlipped: Bool { true }

    override func draw(_ dirtyRect: NSRect) {
        NSColor.windowBackgroundColor.setFill()
        dirtyRect.fill()
    }

    func configure() {
        origin.font = .monospacedSystemFont(ofSize: 13, weight: .semibold)
        heading.font = .systemFont(ofSize: 17, weight: .semibold)
        mode.textColor = .secondaryLabelColor
        detail.textColor = .secondaryLabelColor
        rule.boxType = .separator
        for item in [origin, mode, rule, heading, detail] { addSubview(item) }
    }

    func display(_ title: String, _ explanation: String, _ choices: [(String, String)],
                 respond: @escaping (String) -> Void) {
        heading.stringValue = title
        detail.stringValue = explanation
        buttons.forEach { $0.removeFromSuperview() }
        buttons = choices.map { label, event in
            let button = DecisionButton(title: label, target: nil, action: #selector(DecisionButton.choose))
            button.target = button
            button.perform = { respond(event) }
            if label == "Cancel" || label == "Deny" { button.keyEquivalent = "\u{1b}" }
            addSubview(button)
            return button
        }
        needsLayout = true
    }

    override func layout() {
        super.layout()
        let inset: CGFloat = 20
        let end = bounds.width - inset
        for label in [origin, mode, heading, detail] { label.sizeToFit() }
        origin.setFrameOrigin(NSPoint(x: inset, y: 20))
        mode.setFrameOrigin(NSPoint(x: end - mode.frame.width, y: 20))
        rule.frame = NSRect(x: inset, y: 48, width: end - inset, height: 1)
        heading.setFrameOrigin(NSPoint(x: inset, y: 60))
        detail.setFrameOrigin(NSPoint(x: inset, y: 88))
        var right = end
        for button in buttons.reversed() {
            button.sizeToFit()
            right -= button.frame.width
            button.setFrameOrigin(NSPoint(x: right, y: 120))
            right -= 8
        }
    }
}
