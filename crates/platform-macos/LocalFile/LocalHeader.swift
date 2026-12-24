import AppKit

/// The one trusted row of a local file window. It follows the compact Field
/// Notes header, since this window has no tabs and so no rail.
final class LocalHeader: Plate {
    let origin = NSTextField(labelWithString: "")
    let mode = ModeLabel(privateMode: false)
    let stop, again: PlateButton
    private lazy var height = heightAnchor.constraint(equalToConstant: ChromeLayout.header)
    private var compact = false
    /// The native window buttons end at 79 points.
    private let start: CGFloat = 100

    init(name: String, owner: LocalWindow) {
        stop = PlateButton("Stop", owner, #selector(owner.stop))
        again = PlateButton("Run Again", owner, #selector(owner.runAgain))
        super.init(frame: .zero)
        fill = Tone.bar
        movesWindow = true
        height.isActive = true
        again.look = .filled
        // Style the origin like a committed address, but without a field
        // around it. This text can be neither edited nor submitted.
        let style = NSMutableParagraphStyle()
        style.lineBreakMode = .byTruncatingMiddle
        let text = NSMutableAttributedString(string: "file:// " + name, attributes: [
            .font: Face.mono(), .foregroundColor: Tone.detail, .paragraphStyle: style])
        text.addAttributes([.font: Face.mono(12, .semibold), .foregroundColor: Tone.text],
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
        PageMark.draw(nil, at: NSPoint(x: compact ? 16 : start, y: compact ? 59 : 13))
        Tone.line.setFill()
        NSRect(x: 0, y: bounds.height - 1, width: bounds.width, height: 1).fill()
    }

    override func layout() {
        super.layout()
        var end = bounds.width - 16
        for button in [stop, again] where !button.isHidden {
            let width = button.intrinsicContentSize.width
            button.frame = NSRect(x: end - width, y: 4, width: width, height: 44)
            end -= width + 16
        }
        let label = min(mode.intrinsicContentSize.width, end - start)
        mode.frame = NSRect(x: end - label, y: 4, width: label, height: 44)
        let left = (compact ? 16 : start) + PageMark.size.width + 12
        let right = compact ? bounds.width - 16 : mode.frame.minX - 16
        origin.frame = NSRect(x: left, y: (compact ? 72 : 26) - 8, width: max(0, right - left), height: 16)
        needsDisplay = true
    }
}
