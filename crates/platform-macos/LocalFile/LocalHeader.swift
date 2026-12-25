import AppKit

/// The one trusted row of a local file window. It follows the
/// reader's address row, since this window has no tabs.
final class LocalHeader: Plate {
    let origin = NSTextField(labelWithString: "")
    let mode = ModeLabel("")
    let stop, again: PlateButton
    private lazy var height = heightAnchor.constraint(equalToConstant: ChromeLayout.header)
    private var compact = false
    /// The native window buttons end at 79 points.
    private let start: CGFloat = 104

    init(name: String, owner: LocalWindow) {
        stop = PlateButton("Stop", owner, #selector(owner.stop))
        again = PlateButton("Run Again", owner, #selector(owner.runAgain))
        super.init(frame: .zero)
        fill = Tone.bar
        movesWindow = true
        height.isActive = true
        mode.font = Face.text(11)
        mode.textColor = Tone.detail
        // Style the origin like a committed address, but without a field
        // around it. This text can be neither edited nor submitted.
        let style = NSMutableParagraphStyle()
        style.lineBreakMode = .byTruncatingMiddle
        let text = NSMutableAttributedString(string: "file:// " + name, attributes: [
            .font: Face.text(), .foregroundColor: Tone.text, .paragraphStyle: style])
        text.addAttribute(.foregroundColor, value: Tone.detail,
                          range: NSRange(location: 0, length: 7))
        origin.attributedStringValue = text
        origin.toolTip = name
        origin.describe("Page origin, local file " + name)
        for view in [origin, mode, stop, again] as [NSView] { addSubview(view) }
        show("Starting", running: true)
    }

    required init?(coder: NSCoder) { nil }

    /// Stop and Run Again share one place. Only one applies at a time.
    func show(_ text: String, running: Bool, canStop: Bool = true, canRun: Bool = false) {
        mode.stringValue = text
        mode.describe("Page status, " + text)
        mode.invalidateIntrinsicContentSize()
        mode.needsDisplay = true
        stop.isHidden = !running
        stop.isEnabled = canStop
        again.isHidden = running || !canRun
        needsLayout = true
    }

    /// The window calls this before layout. Deciding during layout would
    /// clip the origin for one pass after a resize.
    func adapt(width: CGFloat) {
        compact = width < 720
        height.constant = compact ? Toolbar.compactHeight : ChromeLayout.header
        needsLayout = true
    }

    override func draw(_ dirtyRect: NSRect) {
        super.draw(dirtyRect)
        Tone.line.setFill()
        NSRect(x: 0, y: bounds.height - 1, width: bounds.width, height: 1).fill()
    }

    override func layout() {
        super.layout()
        let center = window?.buttonCenter ?? 22
        for button in [stop, again] { button.center = center }
        var end = bounds.width - 16
        for button in [stop, again] where !button.isHidden {
            let width = button.intrinsicContentSize.width
            button.frame = NSRect(x: end - width, y: 0, width: width, height: 44)
            end -= width + 16
        }
        let label = min(mode.intrinsicContentSize.width, end - start)
        mode.frame = NSRect(x: end - label, y: 0, width: label, height: 2 * center)
        let left = compact ? 20 : start
        let right = compact ? bounds.width - 16 : mode.frame.minX - 16
        origin.frame = NSRect(x: left, y: (compact ? 66 : center) - 8, width: max(0, right - left), height: 16)
        needsDisplay = true
    }
}
