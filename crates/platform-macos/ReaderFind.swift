import AppKit

final class ReaderFind: NSStackView {
    let field = ChromeField(string: "")
    private lazy var plate = FieldPlate(field)
    let result = NSTextField(labelWithString: "")
    private let fill: NSColor

    init(owner: ReaderWindow) {
        fill = owner.privateMode ? Tone.privateBar : Tone.bar
        super.init(frame: .zero)
        field.configure("Find on Page", font: Face.text(), placeholder: "Find on Page")
        field.delegate = owner
        field.target = owner
        field.action = #selector(owner.findNext)
        field.focusChanged = { [weak self] focused in self?.plate.show(focus: focused) }
        result.font = Face.text(11)
        result.textColor = Tone.detail
        result.setContentHuggingPriority(.required, for: .horizontal)
        result.setContentCompressionResistancePriority(.required, for: .horizontal)
        result.describe("Find result")
        addArrangedSubview(plate)
        addArrangedSubview(result)
        addArrangedSubview(SymbolButton("chevron.up", "Previous Match", owner, #selector(owner.findPrevious)))
        addArrangedSubview(SymbolButton("chevron.down", "Next Match", owner, #selector(owner.findNext)))
        addArrangedSubview(SymbolButton("xmark", "Done", owner, #selector(owner.dismissFind)))
        spacing = 0
        setCustomSpacing(16, after: plate)
        setCustomSpacing(8, after: result)
        heightAnchor.constraint(equalToConstant: 44).isActive = true
        isHidden = true
        arrange(compact: false)
    }

    /// Lines up with the address in either arrangement.
    func arrange(compact: Bool) {
        edgeInsets = NSEdgeInsets(top: 0, left: compact ? 20 : Toolbar.indent, bottom: 0, right: 0)
    }

    override func draw(_ dirtyRect: NSRect) {
        fill.setFill()
        bounds.fill()
        Tone.line.setFill()
        NSRect(x: 0, y: isFlipped ? bounds.height - 1 : 0, width: bounds.width, height: 1).fill()
    }

    required init?(coder: NSCoder) { nil }
}

extension ReaderWindow {
    @objc func showFind() {
        find.isHidden = false
        window.contentView?.layoutSubtreeIfNeeded()
        window.makeFirstResponder(find.field)
        find.field.currentEditor()?.selectAll(nil)
    }

    @objc func findNext() { search(backwards: false) }
    @objc func findPrevious() { search(backwards: true) }

    private func search(backwards: Bool) {
        guard !find.isHidden else { showFind(); return }
        let query = find.field.currentEditor()?.string ?? find.field.stringValue
        find.result.stringValue = text.find(query, backwards: backwards)
    }

    @objc func dismissFind() {
        focusContent()
        resetFind()
    }

    func resetFind() {
        if find.field.currentEditor() != nil { window.makeFirstResponder(text.page) }
        find.isHidden = true
        find.field.stringValue = ""
        find.result.stringValue = ""
        text.clear()
    }

    @objc func selectAll(_ sender: Any?) { text.selectDocument() }
    @objc func copy(_ sender: Any?) { text.copySelection(to: .general) }
}
