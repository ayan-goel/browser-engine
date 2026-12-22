import AppKit

private final class DecisionButton: NSButton {
    var perform: () -> Void = {}
    #if ACTION_SHELL
    private var clicking = false

    // Only the synchronous test click may reach this control's target once.
    // A direct selector invocation or a recursive click carries no intent.
    override func performClick(_ sender: Any?) {
        guard !clicking, isEnabled, !isHiddenOrHasHiddenAncestor,
              let view = superview as? DecisionView, view.acceptsInput() else { return }
        clicking = true
        defer { clicking = false }
        super.performClick(sender)
    }

    @objc func choose() {
        guard clicking, let view = superview as? DecisionView else { return }
        view.dispatch(self, perform)
    }
    #else
    @objc func choose() { perform() }
    #endif
}

final class DecisionView: NSView {
    let origin = NSTextField(labelWithString: "")
    let mode = NSTextField(labelWithString: "")
    let heading = NSTextField(labelWithString: "")
    let detail = NSTextField(labelWithString: "")
    private let rule = NSBox()
    private(set) var buttons: [NSButton] = []

    #if ACTION_SHELL
    var acceptsInput: () -> Bool = { false }
    private var dispatching = false
    private var unused = false

    fileprivate func dispatch(_ button: NSButton, _ action: () -> Void) {
        guard !dispatching, acceptsInput(), buttons.contains(button) else { return }
        dispatching = true
        unused = true
        defer { dispatching = false; unused = false }
        action()
    }

    func consumeInput() -> Bool {
        guard unused, acceptsInput() else { return false }
        unused = false
        return true
    }
    #endif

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
