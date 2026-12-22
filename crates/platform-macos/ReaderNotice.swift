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

    init() {
        super.init(frame: .zero)
        clipsToBounds = true
        isHidden = true
        address.alignment = .left
        address.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        address.textColor = .secondaryLabelColor
        address.setAccessibilityLabel("Failed destination")
        labels.orientation = .vertical
        labels.alignment = .leading
        labels.spacing = 2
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
            labels.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 16),
            labels.centerYAnchor.constraint(equalTo: centerYAnchor),
            height
        ])
        setTrailing(nil)
    }

    required init?(coder: NSCoder) { nil }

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
        reason.textColor = loading ? .secondaryLabelColor : .systemRed
        reason.alignment = key == nil ? .center : .left
        reason.setAccessibilityLabel(loading ? "Pending destination" : "Page error")
        address.stringValue = key ?? ""
        address.isHidden = key == nil
        isHidden = text == nil
        height.constant = text == nil ? 0 : (key == nil ? 26 : 52)
    }

    private func setTrailing(_ page: ReaderPage?) {
        trailing?.isActive = false
        retryButton?.removeFromSuperview()
        retryButton = nil
        if page != nil {
            let button = NSButton(title: "Retry", target: self, action: #selector(retry(_:)))
            button.setContentHuggingPriority(.required, for: .horizontal)
            button.setContentCompressionResistancePriority(.required, for: .horizontal)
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
