import AppKit

final class ReaderFind: NSStackView {
    let field = NSTextField(string: "")
    let result = NSTextField(labelWithString: "")

    init(owner: ReaderWindow) {
        super.init(frame: .zero)
        field.placeholderString = "Find on Page"
        field.describe("Find on Page")
        field.usesSingleLineMode = true
        field.delegate = owner
        field.target = owner
        field.action = #selector(owner.findNext)
        field.cell?.sendsActionOnEndEditing = false
        field.setContentHuggingPriority(.defaultLow, for: .horizontal)
        field.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        result.describe("Find result")
        addArrangedSubview(field)
        addArrangedSubview(result)
        addArrangedSubview(SymbolButton("chevron.up", "Previous Match", owner, #selector(owner.findPrevious)))
        addArrangedSubview(SymbolButton("chevron.down", "Next Match", owner, #selector(owner.findNext)))
        addArrangedSubview(SymbolButton("xmark", "Done", owner, #selector(owner.dismissFind)))
        edgeInsets = NSEdgeInsets(top: 4, left: 16, bottom: 6, right: 12)
        isHidden = true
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
        window.makeFirstResponder(page)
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
