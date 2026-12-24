import AppKit

// Keep transient destinations and failure details in browser-owned space.
// Neither the previous document nor the editor supplies a retry address.
final class ReaderNotice: NSView {
    private let reason = NSTextField(labelWithString: "")
    private let address = NSTextField(labelWithString: "")
    private let labels = NSStackView()
    private var loading = false
    private weak var owner: ReaderPage?
    private var token: UInt64 = 0
    private(set) var retryButton: NSButton?
    private lazy var height = heightAnchor.constraint(equalToConstant: 0)
    private var trailing: NSLayoutConstraint?
    override var isFlipped: Bool { true }

    init() {
        super.init(frame: .zero)
        clipsToBounds = true
        isHidden = true
        address.alignment = .left
        address.font = Face.mono()
        address.textColor = Tone.warning
        address.describe("Failed destination")
        labels.orientation = .vertical
        labels.alignment = .leading
        labels.spacing = 3
        for label in [reason, address] {
            label.lineBreakMode = .byTruncatingTail
            label.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
            labels.addArrangedSubview(label)
            label.widthAnchor.constraint(equalTo: labels.widthAnchor).isActive = true
        }
        address.isHidden = true
        addSubview(labels)
        labels.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([
            labels.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 48),
            labels.centerYAnchor.constraint(equalTo: centerYAnchor),
            height
        ])
        setTrailing(nil)
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        (loading ? Tone.bar : Tone.notice).setFill()
        bounds.fill()
        Symbol.draw(loading ? "hourglass" : "exclamationmark.circle",
                    in: NSRect(x: 14, y: 0, width: 24, height: bounds.height),
                    loading ? Tone.detail : Tone.warning, size: loading ? 12 : 16)
        Tone.line.setFill()
        NSRect(x: 0, y: bounds.height - 1, width: bounds.width, height: 1).fill()
    }

    var visibleIssue: String? { loading ? nil : visibleStatus }
    var visibleLoading: String? { loading ? visibleStatus : nil }
    var failedDestination: String? {
        guard visibleIssue != nil, !address.isHidden else { return nil }
        return address.stringValue
    }

    private var visibleStatus: String? {
        guard superview != nil, !isHiddenOrHasHiddenAncestor, !bounds.isEmpty else { return nil }
        return reason.stringValue
    }

    func show(_ message: String?, pending: String? = nil, failed: String? = nil,
              retry: UInt64 = 0, page: ReaderPage? = nil) {
        // A query or fragment may contain user input. Only the reader can
        // vouch for the failed key, even while the field contains a draft.
        let target = pending.map { $0.prefix { $0 != "#" && $0 != "?" } }
        let text = message ?? target.map { "Loading " + $0 }
        loading = message == nil && target != nil
        let key = message == nil ? nil : failed
        let ticket = key == nil ? 0 : retry
        let next = ticket == 0 ? nil : page
        if token != ticket || owner !== next {
            token = ticket
            owner = next
            setTrailing(next)
        }
        guard reason.stringValue != text ?? "" || address.stringValue != key ?? "" else { return }
        reason.stringValue = text ?? ""
        reason.textColor = loading ? Tone.detail : Tone.text
        reason.font = loading ? Face.text(12) : Face.text(13, .semibold)
        reason.describe(loading ? "Pending destination" : "Page error")
        address.stringValue = key ?? ""
        address.isHidden = key == nil
        isHidden = text == nil
        needsDisplay = true
        height.constant = text == nil ? 0 : (loading ? 32 : (key == nil ? 48 : 72))
    }

    private func setTrailing(_ page: ReaderPage?) {
        trailing?.isActive = false
        retryButton?.removeFromSuperview()
        retryButton = nil
        if page != nil {
            let button = PlateButton("Retry", self, #selector(retry(_:)))
            button.look = .filled
            addSubview(button)
            button.translatesAutoresizingMaskIntoConstraints = false
            button.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -16).isActive = true
            button.centerYAnchor.constraint(equalTo: centerYAnchor).isActive = true
            trailing = labels.trailingAnchor.constraint(equalTo: button.leadingAnchor, constant: -12)
            retryButton = button
        } else {
            trailing = labels.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -16)
        }
        trailing?.isActive = true
    }

    @objc private func retry(_ sender: NSButton) {
        // Each offer has its own button. A delayed click cannot select a
        // newer ticket or a different tab with the same local generation.
        guard sender === retryButton, let owner, let window, owner.window === window,
              token != 0, (try? owner.snapshot().retry) == token else { return }
        window.makeFirstResponder(owner)
        owner.send("retry:\(token)")
    }
}
