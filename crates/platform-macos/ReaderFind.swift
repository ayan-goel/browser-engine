import AppKit

final class ReaderFind: NSStackView {
    let field = ChromeField(string: "")
    private lazy var plate = FieldPlate(field, symbol: "magnifyingglass")
    let result = NSTextField(labelWithString: "")

    init(owner: ReaderWindow) {
        super.init(frame: .zero)
        field.configure("Find on Page", font: Face.text(), placeholder: "Find on Page")
        field.delegate = owner
        field.target = owner
        field.action = #selector(owner.findNext)
        field.focusChanged = { [weak self] focused in self?.plate.show(focus: focused) }
        result.font = Face.mono()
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
        setCustomSpacing(12, after: plate)
        setCustomSpacing(8, after: result)
        edgeInsets = NSEdgeInsets(top: 0, left: 12, bottom: 0, right: 4)
        heightAnchor.constraint(equalToConstant: 48).isActive = true
        isHidden = true
    }

    override func draw(_ dirtyRect: NSRect) {
        Tone.canvas.setFill()
        bounds.fill()
        Tone.line.setFill()
        NSRect(x: 0, y: 0, width: bounds.width, height: 1).fill()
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
